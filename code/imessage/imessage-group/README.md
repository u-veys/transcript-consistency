# imessage-group

This directory contains the experiment-specific binaries used by the artifact
evaluation. They build on the repository's Rustpush library and focus on group
iMessage delivery, Polls extension messages, and Polls vote reactions.

## Files

- `src/common.rs`: shared login, send, IPC, logging, attachment, group, and poll
  helpers.
- `src/messages.rs`: long-running listener. It can also host the Unix-socket IPC
  server used by the short-lived sender commands.
- `src/send-group.rs`: interactive sender for one group message delivered to all
  participants.
- `src/send-group-personalized.rs`: interactive sender for per-recipient group
  message bodies.
- `src/send-poll.rs`: sender for normal Polls extension messages. It prints the
  poll message GUID, poll session ID, and poll option IDs needed by vote PoCs.
- `src/send-poll-custom.rs`: sender for raw per-recipient Polls JSON payloads.
- `src/send-poll-vote.rs`: sender for a normal Polls vote reaction.
- `src/send-poll-vote-custom.rs`: sender for raw per-recipient Polls vote JSON.

## Shared Runtime Model

All commands expect the first argument to be a BlueBubbles/Rustpush data
directory containing `hw_info.plist` and `id.plist`. The shared `login` helper in
`common.rs` loads those files and creates a Rustpush `IMClient`.

Most sender commands support two execution modes:

- IPC mode, the default: the command sends a JSON request to the listener's Unix
  socket at `/tmp/rustpush.sock`. This keeps one authenticated client alive and
  avoids logging in for each PoC step.
- Direct mode: pass `--no-ipc` to make the command create its own client and
  send directly.

When using IPC mode, start the listener binary first. In the packaged artifact
this is commonly named `imessage-listen`; it is built from `src/messages.rs`:

```sh
./imessage-listen <bluebubbles_dir>
```

Then run sender commands in another terminal. Use `--ipc-socket <path>` on both
the listener and sender commands if you want a socket path other than
`/tmp/rustpush.sock`.

## Poll Identifiers

Poll creation commands return three values:

- `poll_guid`: the message GUID of the poll message.
- `poll_session_id`: the Polls extension session UUID.
- `poll_option_ids`: the option identifiers embedded in the poll payload.

The vote commands need these values to build reactions to the correct poll and
option. `PoC/automation.py` captures them automatically when running scripted
scenarios.

## Group and Participant Handles

Participant handles should use the formats accepted by Rustpush/iMessage, for
example:

- `mailto:address@example.com`
- `tel:+123456789`

The `--extra-participants` flag accepts a comma-separated list. `common.rs`
deduplicates the primary target and extra participants while preserving order.

