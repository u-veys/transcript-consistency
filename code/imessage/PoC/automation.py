#!/usr/bin/env python3
"""Automate interactive command sequences defined in 1_* .. 8_* text files."""

import argparse
import json
import os
import re
import sys
from glob import glob

try:
    import pexpect
except ImportError as exc:  # pragma: no cover
    print("pexpect is required to run this script. Install with: pip install pexpect", file=sys.stderr)
    raise

TOKEN_RE = re.compile(r"<([^>]+)>")
BARE_TOKEN_RE = re.compile(
    r"\b("
    r"participant_me|participant_[0-9]+|participants\[[0-9]+\]|"
    r"poll_guid|poll_message_guid|poll_session_id|poll_option_ids\[[0-9]+\]"
    r")\b"
)

OUTPUT_PREFIXES = ("poll_guid:", "poll_session_id:", "poll_option_ids:")


def build_expect_pattern(text: str) -> str:
    parts = TOKEN_RE.split(text)
    pattern = ""
    for i, part in enumerate(parts):
        if i % 2 == 0:
            pattern += re.escape(part)
        else:
            # Placeholder: match any non-newline content.
            pattern += r"[^\r\n]*"
    return pattern


def load_config(path: str) -> dict:
    with open(path, "r", encoding="utf-8") as f:
        cfg = json.load(f)
    # Normalize keys for easy lookup
    ctx = dict(cfg)
    ctx.setdefault("participants", [])
    # Aliases
    if len(ctx["participants"]) > 0:
        ctx["participant_0"] = ctx["participants"][0]
    if len(ctx["participants"]) > 1:
        ctx["participant_1"] = ctx["participants"][1]
    if len(ctx["participants"]) > 2:
        ctx["participant_2"] = ctx["participants"][2]
    return ctx


def _resolve_token(token: str, ctx: dict) -> str | None:
    if token in ctx:
        return str(ctx[token])

    # List indexing like participants[0], poll_option_ids[1]
    m = re.match(r"^(?P<name>[a-zA-Z0-9_]+)\[(?P<idx>\d+)\]$", token)
    if m:
        name = m.group("name")
        idx = int(m.group("idx"))
        if name in ctx and isinstance(ctx[name], list):
            # poll_option_ids are 1-based in the input files
            if name == "poll_option_ids":
                adj = idx - 1
                if 0 <= adj < len(ctx[name]):
                    return str(ctx[name][adj])
            if 0 <= idx < len(ctx[name]):
                return str(ctx[name][idx])
        return None

    return None


def substitute(text: str, ctx: dict) -> str:
    def repl(match: re.Match[str]) -> str:
        token = match.group(1).strip()
        val = _resolve_token(token, ctx)
        if val is None:
            print(f"[warn] Unresolved placeholder <{token}>", file=sys.stderr)
            return match.group(0)
        return val

    text = TOKEN_RE.sub(repl, text)

    def bare_repl(match: re.Match[str]) -> str:
        token = match.group(1).strip()
        val = _resolve_token(token, ctx)
        if val is None:
            return match.group(0)
        return val

    return BARE_TOKEN_RE.sub(bare_repl, text)


def substitute_json(text: str, ctx: dict) -> str:
    # Replace <token> with JSON-safe literals, respecting existing quotes.
    out = []
    last = 0
    for m in TOKEN_RE.finditer(text):
        start, end = m.span()
        out.append(text[last:start])
        token = m.group(1).strip()
        val = _resolve_token(token, ctx)
        if val is None:
            out.append(m.group(0))
        else:
            # If placeholder is already inside quotes, insert raw value.
            prev_char = text[start - 1] if start - 1 >= 0 else ""
            next_char = text[end] if end < len(text) else ""
            if prev_char == "\"" and next_char == "\"":
                out.append(str(val))
            else:
                out.append(json.dumps(str(val)))
        last = end
    out.append(text[last:])
    return "".join(out)


class OutputParser:
    def __init__(self, ctx: dict):
        self.ctx = ctx
        self._buf = ""

    def write(self, data: str) -> None:
        # Echo to stdout for visibility
        sys.stdout.write(data)
        sys.stdout.flush()
        self._buf += data
        while "\n" in self._buf:
            line, self._buf = self._buf.split("\n", 1)
            self._parse_line(line)

    def flush(self) -> None:
        sys.stdout.flush()

    def _parse_line(self, line: str) -> None:
        line = line.strip()
        if not line:
            return
        if line.startswith("poll_guid:"):
            value = line.split(":", 1)[1].strip()
            self.ctx["poll_guid"] = value
            # Some files reference poll_message_guid
            self.ctx["poll_message_guid"] = value
            return
        if line.startswith("poll_session_id:"):
            value = line.split(":", 1)[1].strip()
            self.ctx["poll_session_id"] = value
            return
        if line.startswith("poll_option_ids:"):
            value = line.split(":", 1)[1].strip()
            parts = [p.strip() for p in value.split(",") if p.strip()]
            self.ctx["poll_option_ids"] = parts
            return


def _is_command(line: str) -> bool:
    return line.startswith("./") or line.startswith("/")


def run_scenario(path: str, ctx: dict, timeout: int = 30) -> None:
    print(f"\n=== Running {os.path.basename(path)} ===")
    with open(path, "r", encoding="utf-8") as f:
        lines = [ln.rstrip("\n") for ln in f]

    child = None
    parser = OutputParser(ctx)

    def close_child() -> None:
        nonlocal child
        if child is None:
            return
        try:
            child.expect(pexpect.EOF, timeout=timeout)
        except pexpect.TIMEOUT:
            print("[warn] Command did not exit before timeout; terminating.", file=sys.stderr)
            child.terminate(force=True)
        child = None

    shell_path = "/bin/zsh" if os.path.exists("/bin/zsh") else "/bin/sh"
    for raw in lines:
        line = raw.strip()
        if not line or line.startswith("%"):
            continue

        if line.startswith(OUTPUT_PREFIXES):
            # Output annotations in PoC files; actual output is parsed from the child.
            continue

        if _is_command(line):
            close_child()
            cmd = substitute(line, ctx)
            print(f"[cmd] {cmd}")
            shell_args = ["-lc", cmd] if shell_path.endswith("zsh") else ["-c", cmd]
            child = pexpect.spawn(
                shell_path,
                shell_args,
                encoding="utf-8",
                timeout=timeout,
            )
            child.logfile_read = parser
            continue

        if child is None:
            raise RuntimeError(f"No active command for line: {raw}")

        if line.startswith("O:"):
            expected_raw = line[2:].strip()
            expected = build_expect_pattern(expected_raw)
            try:
                child.expect(expected, timeout=timeout)
            except pexpect.TIMEOUT as exc:
                raise TimeoutError(f"Timeout waiting for output: {expected_raw}") from exc
            except pexpect.EOF:
                # Allow EOF for placeholder-only annotations (common in poll_* files).
                if "<" in expected_raw or expected_raw.startswith(OUTPUT_PREFIXES):
                    print(f"[warn] EOF before expected output: {expected_raw}", file=sys.stderr)
                    continue
                raise
            continue

        if line.startswith("I:"):
            payload = line[2:].lstrip()
            if payload.lstrip().startswith(("{", "[")):
                data = substitute_json(payload, ctx)
            else:
                data = substitute(payload, ctx)
            child.sendline(data)
            continue

        # Plain input line
        if line.lstrip().startswith(("{", "[")):
            data = substitute_json(raw, ctx)
        else:
            data = substitute(raw, ctx)
        child.sendline(data)

    close_child()


def main() -> int:
    parser = argparse.ArgumentParser(description="Automate PoC interaction scripts.")
    parser.add_argument(
        "-c",
        "--config",
        default="config.json",
        help="Path to config.json (default: ./config.json)",
    )
    parser.add_argument(
        "files",
        nargs="*",
        help="PoC text files to run (default: [1-8]_*.txt)",
    )
    ns = parser.parse_args()

    cfg_path = ns.config
    if not os.path.exists(cfg_path):
        print(f"config.json not found at: {cfg_path}", file=sys.stderr)
        return 1

    ctx = load_config(cfg_path)

    if ns.files:
        files = ns.files
    else:
        files = sorted(glob("[1-8]_*.txt"))

    if not files:
        print("No input files found.", file=sys.stderr)
        return 1

    for path in files:
        run_scenario(path, ctx)

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
