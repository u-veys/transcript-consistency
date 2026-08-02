//! Sender for a normal iMessage Polls vote reaction.
//!
//! It targets an existing poll by message GUID and poll session ID, then votes
//! for one option as the supplied participant handle.

#[path = "common.rs"]
mod common;

use common::{
    login, normalize_handle, send_ipc_request, send_poll_vote_message, IpcRequest,
    DEFAULT_IPC_SOCKET,
};
use log::error;
use rustpush::util::decode_hex;
use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

fn log_error(msg: &str) {
    error!("{msg}");
    if let Err(err) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("measurement.log")
        .and_then(|mut file| writeln!(file, "{msg}"))
    {
        error!("Failed to write to measurement.log: {err}");
    }
}

fn print_usage(exe: &str) {
    eprintln!(
        "Usage: {exe} <bluebubbles_dir> <target_handle> <poll_message_guid> <poll_session_id> <participant_handle> <option_identifier> [--part-index <n>] [--no-part] [--ipc-socket <path>] [--no-ipc] [--push-token <hex>]

Send a vote for a poll option. poll_message_guid is the GUID of the poll message.
poll_session_id is the poll session UUID (from the poll balloon). participant_handle
should be the voting handle (email without mailto:). Defaults to using IPC at
{DEFAULT_IPC_SOCKET}; use --ipc-socket to override or --no-ipc to send directly."
    );
}

#[tokio::main]
async fn main() {
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", "info");
    }
    pretty_env_logger::try_init().unwrap();

    let args: Vec<String> = env::args().collect();
    if args.len() < 7 {
        print_usage(&args[0]);
        return;
    }

    let bluebubbles_dir = &args[1];
    let target_handle = normalize_handle(&args[2]);
    let poll_message_guid = &args[3];
    let poll_session_id = &args[4];
    let participant_handle = normalize_handle(&args[5]);
    let option_identifier = &args[6];

    let mut ipc_socket: Option<String> = Some(DEFAULT_IPC_SOCKET.to_string());
    let mut push_token_hex: Option<String> = None;
    let mut part_index: Option<u64> = None;

    let mut idx = 7;
    while idx < args.len() {
        match args[idx].as_str() {
            "--ipc-socket" => {
                if idx + 1 >= args.len() {
                    log_error("--ipc-socket requires a path");
                    print_usage(&args[0]);
                    return;
                }
                ipc_socket = Some(args[idx + 1].clone());
                idx += 1;
            }
            "--no-ipc" => {
                ipc_socket = None;
            }
            "--push-token" => {
                if idx + 1 >= args.len() {
                    log_error("--push-token requires a hex string");
                    print_usage(&args[0]);
                    return;
                }
                push_token_hex = Some(args[idx + 1].clone());
                idx += 1;
            }
            "--part-index" => {
                if idx + 1 >= args.len() {
                    log_error("--part-index requires a number");
                    print_usage(&args[0]);
                    return;
                }
                part_index = match args[idx + 1].parse::<u64>() {
                    Ok(value) => Some(value),
                    Err(err) => {
                        log_error(&format!("Invalid --part-index value: {err}"));
                        return;
                    }
                };
                idx += 1;
            }
            "--no-part" => {
                part_index = None;
            }
            "--help" | "-h" => {
                print_usage(&args[0]);
                return;
            }
            flag => {
                log_error(&format!("Unknown flag: {flag}"));
                print_usage(&args[0]);
                return;
            }
        }
        idx += 1;
    }

    if let Some(socket) = ipc_socket {
        match send_ipc_request(
            Path::new(&socket),
            &IpcRequest::SendPollVote {
                target: target_handle.clone(),
                poll_message_guid: poll_message_guid.to_string(),
                poll_session_id: poll_session_id.to_string(),
                participant_handle: participant_handle.clone(),
                option_identifier: option_identifier.to_string(),
                part_index,
                push_token: push_token_hex.clone(),
            },
        )
        .await
        {
            Ok(resp) if resp.ok => {
                println!("Poll vote sent to {target_handle} via IPC");
            }
            Ok(resp) => {
                log_error(
                    &format!(
                        "IPC send failed{}",
                        resp.error
                            .as_deref()
                            .map(|e| format!(": {e}"))
                            .unwrap_or_default()
                    ),
                );
            }
            Err(err) => {
                log_error(&format!("Failed to send IPC request to {socket}: {err}"));
            }
        }
        return;
    }

    let push_token = match push_token_hex {
        Some(hex) => match decode_hex(&hex) {
            Ok(bytes) => Some(bytes),
            Err(err) => {
                log_error(&format!("Invalid --push-token hex: {err}"));
                return;
            }
        },
        None => None,
    };

    let client = login(bluebubbles_dir).await;

    match send_poll_vote_message(
        &client,
        &target_handle,
        poll_message_guid,
        poll_session_id,
        &participant_handle,
        option_identifier,
        part_index,
        None,
        push_token,
    )
    .await
    {
        Ok(_) => println!("Poll vote sent successfully!"),
        Err(err) => log_error(&format!("Failed to send poll vote: {err}")),
    }
}
