# README

This repository contains the iMessage/Rustpush artifact used to reproduce the
group-message and poll-message proof-of-concept experiments. The code extends
Rustpush with binaries for sending group messages, per-recipient group messages,
polls, custom poll payloads, and custom poll votes.

The Rustpush code in this artifact is based on
https://github.com/OpenBubbles/rustpush. The experiment-specific changes are
primarily in `imessage-group/` and `PoC/`.

## Repository Layout

- `src/`: Rustpush library code and iMessage protocol support.
- `imessage-group/src/`: experiment binaries for group and poll messages.
- `PoC/`: scripted proof-of-concept scenarios used during evaluation.
- `PoC/automation.py`: helper that drives the interactive PoC scripts with
  values from a local `config.json`.
- `apple-private-apis/`, `open-absinthe/`, `cloudkit-*`: local Rust crates used
  by the Rustpush build.
- `docker/`: container files retained with the artifact.

## Requirements

The live PoCs send real iMessage traffic. Run them only with accounts and
participants that you control or have explicit permission to test with.

The build requires the Protocol Buffers compiler, `protoc`. On macOS, install it
with:

```sh
brew install protobuf
```

The binaries require an **OpenBubbles data directory** as their first argument.

To obtain one:

1. Install and configure the official OpenBubbles app or Linux client. OpenBubbles v1.15.0+205 is available from the [GitHub release page](https://github.com/OpenBubbles/openbubbles-app/releases/tag/v1.15.0%2B205).
2. Copy the generated BlueBubbles data directory.
3. Pass the path to that directory as the first argument when running a message-sending binary.
> **Note:** OpenBubbles requires hardware information from a Mac to authenticate.



## Build

From the current directory:

```sh
cargo build --release --features macos-validation-data --bins
```

The generated binaries are written under `target/release/`. The PoC scripts
expect the binaries to be available in the current directory, so either run the
scripts from `target/release/` or copy/symlink the relevant binaries into the
directory where the PoC commands are executed.

Relevant binaries:

- `imessage-send-group`
- `imessage-send-group-personalized`
- `imessage-send-poll`
- `imessage-send-poll-custom`
- `imessage-send-poll-vote`
- `imessage-send-poll-vote-custom`

## Configure PoC Automation

Create `PoC/config.json` with local test values:

```json
{
  "bluebubbles_dir": "/absolute/path/to/bluebubbles-or-rustpush-data",
  "participant_me": "mailto:your-address@example.com",
  "participants": [
    "mailto:participant-a@example.com",
    "mailto:participant-b@example.com"
  ]
}
```

Use handles in the same format expected by the binaries, for example
`mailto:address@example.com` for email-based iMessage handles or
`tel:+123456789` for phone-based iMessage handles.

## Run the PoCs

The eight PoC scripts are in `PoC/`:

1. `1_group_different.txt`: send different group-message text to different
   participants.
2. `2_group_skip.txt`: omit a participant from a personalized group send.
3. `3_poll_missing_option.txt`: send poll payloads with inconsistent options.
4. `4_poll_change_options.txt`: send poll payloads with changed option IDs.
5. `5_voter_not_send_vote_to_all.txt`: send a vote to only part of the group.
6. `6_voter_send_multiple_votes.txt`: send multiple votes in one vote payload.
7. `7_voter_send_other_handle.txt`: submit a vote for another handle.
8. `8_voter_send_different_votes_to_group.txt`: send different votes to
   different group members.

To run all scripted scenarios:

```sh
cd PoC
python3 automation.py -c config.json
```

To run one scenario:

```sh
cd PoC
python3 automation.py -c config.json 1_group_different.txt
```

The automation script substitutes placeholders such as `<bluebubbles_dir>`,
`<participant_me>`, and `<participants[0]>` from `config.json`. For poll
scenarios, it also captures generated `poll_guid`, `poll_session_id`, and
`poll_option_ids` values from earlier commands and reuses them in later steps.

## Manual Runs

The `.txt` files in `PoC/` can also be followed manually. Lines beginning with
`./` are commands, `O:` lines describe expected output prompts, and `I:` lines
are inputs to provide. Lines beginning with `%` are notes.

## Notes for Evaluators

- The artifact performs network communication with Apple services and depends on
  valid local credentials.
- The live results are easiest to inspect on the recipient iMessage clients.
- Some binaries default to using an IPC socket. Pass `--no-ipc` to send directly
  from the command when no IPC listener is running. Otherwise, run the IPC
  listener in parallel.
- `measurement.log` and `imessage.sqlite` may be created during runs, depending
  on which binary is used.
- If there are IDS errors, try running the artifact in the Docker container. We 
  experienced issues on other Linux versions, for example Ubuntu 22.04.
  All binaries and shared data can be placed in the docker  mount directory, 
  execute the docker shell `docker exec -it imessage-interactive bash` and run 
  experiments there.
