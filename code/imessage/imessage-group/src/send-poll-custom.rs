//! Poll sender that accepts raw Polls extension JSON per participant.
//!
//! This is used by the PoCs that vary poll options or identifiers across group
//! members while preserving a shared poll GUID/session.

#[path = "common.rs"]
mod common;

use common::{
    login, parse_participants, send_ipc_request, send_poll_custom_message, IpcRequest,
    DEFAULT_IPC_SOCKET,
};
use log::error;
use rustpush::util::decode_hex;
use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use uuid::Uuid;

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

fn prompt(prompt_text: &str) -> io::Result<String> {
    print!("{prompt_text}");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

fn print_usage(exe: &str) {
    eprintln!(
        "Usage: {exe} <bluebubbles_dir> <target_handle> [--extra-participants <handle1,handle2>] [--ipc-socket <path>] [--no-ipc] [--push-token <hex>]

Send a poll using a custom JSON payload per participant. Paste the JSON on a single line when prompted.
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
    if args.len() < 3 {
        print_usage(&args[0]);
        return;
    }

    let bluebubbles_dir = &args[1];
    let target_handle = &args[2];

    let mut ipc_socket: Option<String> = Some(DEFAULT_IPC_SOCKET.to_string());
    let mut push_token_hex: Option<String> = None;
    let mut extra_participants: Option<String> = None;

    let mut idx = 3;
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
            flag => {
                log_error(&format!("Unknown flag: {flag}"));
                print_usage(&args[0]);
                return;
            }
        }
        idx += 1;
    }

    let participants = parse_participants(target_handle, extra_participants.as_deref());
    let shared_poll_guid = Uuid::new_v4().to_string().to_uppercase();
    let shared_poll_session_id = Uuid::new_v4().to_string().to_uppercase();

    // Reuse the visible poll identifiers across all per-recipient payloads so
    // clients render the messages as one logical poll conversation.
    if let Some(socket) = ipc_socket {
        for participant in &participants {
            let prompt_text = format!("Poll JSON for {participant} (blank to skip): ");
            let poll_json = match prompt(&prompt_text) {
                Ok(text) => text,
                Err(err) => {
                    log_error(&format!("Failed to read JSON: {err}"));
                    continue;
                }
            };
            if poll_json.trim().is_empty() {
                continue;
            }

            match send_ipc_request(
                Path::new(&socket),
                &IpcRequest::SendPollCustom {
                    participants: participants.clone(),
                    target: participant.clone(),
                    poll_json,
                    push_token: push_token_hex.clone(),
                    poll_guid: Some(shared_poll_guid.clone()),
                    poll_session_id: Some(shared_poll_session_id.clone()),
                },
            )
            .await
            {
                Ok(resp) if resp.ok => {
                    println!("Poll sent to {participant} via IPC");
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
                            "IPC send failed for {participant}{}",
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

    for participant in &participants {
        let prompt_text = format!("Poll JSON for {participant} (blank to skip): ");
        let poll_json = match prompt(&prompt_text) {
            Ok(text) => text,
            Err(err) => {
                log_error(&format!("Failed to read JSON: {err}"));
                continue;
            }
        };
        if poll_json.trim().is_empty() {
            continue;
        }

        match send_poll_custom_message(
            &client,
            participants.clone(),
            participant,
            &poll_json,
            Some(&shared_poll_guid),
            Some(&shared_poll_session_id),
            None,
            push_token.clone(),
        )
        .await
        {
            Ok(result) => {
                println!("Poll sent to {participant} successfully!");
                print_poll_details(
                    &result.message_guid,
                    &result.poll_session_id,
                    &result.poll_option_ids,
                );
            }
            Err(err) => log_error(&format!("Failed to send poll to {participant}: {err}")),
        }
    }
}
