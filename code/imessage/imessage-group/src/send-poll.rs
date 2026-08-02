//! Poll sender for normal, well-formed iMessage Polls payloads.
//!
//! The command prints the generated poll GUID, session ID, and option IDs so the
//! vote-sending PoCs can reference the newly created poll.

#[path = "common.rs"]
mod common;

use common::{
    login, normalize_handle, parse_participants, send_ipc_request, send_poll_message, IpcRequest,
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
        "Usage: {exe} <bluebubbles_dir> <target_handle> <creator_handle> <title> <option1> <option2> [optionN...] [--extra-participants <handle1,handle2>] [--ipc-socket <path>] [--no-ipc] [--push-token <hex>]

Send a poll to the target using the Polls extension balloon. Provide at least two poll options.
Defaults to using IPC at {DEFAULT_IPC_SOCKET}; use --ipc-socket to override or --no-ipc to send
directly. Use --push-token <hex> to target a specific device."
    );
}

fn print_poll_details(guid: &str, session_id: &str, option_ids: &[String]) {
    println!("poll_guid: {guid}");
    println!("poll_session_id: {session_id}");
    println!("poll_option_ids: {}", option_ids.join(","));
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
    let target_handle = &args[2];
    let creator_handle = normalize_handle(&args[3]);
    let title = &args[4];

    let mut ipc_socket: Option<String> = Some(DEFAULT_IPC_SOCKET.to_string());
    let mut push_token_hex: Option<String> = None;
    let mut extra_participants: Option<String> = None;
    let mut options: Vec<String> = Vec::new();

    let mut idx = 5;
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
            "--extra-participants" => {
                if idx + 1 >= args.len() {
                    log_error("--extra-participants requires a handle list");
                    print_usage(&args[0]);
                    return;
                }
                extra_participants = Some(args[idx + 1].clone());
                idx += 1;
            }
            "--help" | "-h" => {
                print_usage(&args[0]);
                return;
            }
            arg => {
                if arg.starts_with("--") {
                    log_error(&format!("Unknown flag: {arg}"));
                    print_usage(&args[0]);
                    return;
                }
                options.push(arg.to_string());
            }
        }
        idx += 1;
    }

    if options.len() < 2 {
        log_error("Please provide at least two poll options.");
        print_usage(&args[0]);
        return;
    }

    if let Some(socket) = ipc_socket {
        match send_ipc_request(
            Path::new(&socket),
            &IpcRequest::SendPoll {
                target: target_handle.to_string(),
                creator_handle: creator_handle.clone(),
                title: title.to_string(),
                options,
                push_token: push_token_hex.clone(),
                extra_participants,
            },
        )
        .await
        {
            Ok(resp) if resp.ok => {
                println!("Poll sent to {target_handle} via IPC");
                if let (Some(guid), Some(session_id), Some(option_ids)) = (
                    resp.poll_guid.as_deref(),
                    resp.poll_session_id.as_deref(),
                    resp.poll_option_ids.as_ref(),
                ) {
                    print_poll_details(guid, session_id, option_ids);
                }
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

    match send_poll_message(
        &client,
        parse_participants(target_handle, extra_participants.as_deref()),
        &creator_handle,
        title,
        options,
        None,
        push_token,
    )
    .await
    {
        Ok(result) => {
            println!("Poll sent successfully!");
            print_poll_details(
                &result.message_guid,
                &result.poll_session_id,
                &result.poll_option_ids,
            );
        }
        Err(err) => log_error(&format!("Failed to send poll: {err}")),
    }
}
