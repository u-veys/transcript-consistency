//! Interactive personalized group-message sender.
//!
//! This binary prompts for separate text per participant, allowing the artifact
//! to demonstrate group conversations where recipients see different payloads.

#[path = "common.rs"]
mod common;

use chrono::{DateTime, Utc};
use common::{
    login, normalize_handle, preferred_sender_handle, send_group_custom_message,
    send_ipc_request, IpcRequest, DEFAULT_IPC_SOCKET,
};
use std::cmp::Reverse;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct GroupHistoryEntry {
    participants: Vec<String>,
    #[serde(default)]
    uuid: Option<String>,
    #[serde(with = "chrono::serde::ts_seconds")]
    last_used: DateTime<Utc>,
}

fn history_path(bluebubble_dir: &str) -> PathBuf {
    PathBuf::from(format!("{bluebubble_dir}/group_history.json"))
}

fn load_history(path: &PathBuf) -> Vec<GroupHistoryEntry> {
    if let Ok(raw) = fs::read(path) {
        if raw.is_empty() {
            return Vec::new();
        }
        serde_json::from_slice(&raw).unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn save_history(path: &PathBuf, mut history: Vec<GroupHistoryEntry>) {
    history.sort_by_key(|entry| Reverse(entry.last_used));
    if let Ok(serialized) = serde_json::to_vec_pretty(&history) {
        if let Some(parent) = path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                eprintln!("Failed to create history directory: {err}");
                return;
            }
        }
        if let Err(err) = fs::write(path, serialized) {
            eprintln!("Failed to persist history: {err}");
        }
    }
}

fn prompt(prompt_text: &str) -> io::Result<String> {
    print!("{prompt_text}");
    io::stdout().flush()?;
    let mut input = String::new();
    if io::stdin().read_line(&mut input)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "standard input closed",
        ));
    }
    Ok(input.trim().to_string())
}

fn prompt_yes_no(prompt_text: &str) -> io::Result<bool> {
    loop {
        let response = prompt(prompt_text)?;
        match response.to_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Please answer y or n."),
        }
    }
}

fn suggest_group(history: &[GroupHistoryEntry]) -> io::Result<Option<GroupHistoryEntry>> {
    if history.is_empty() {
        return Ok(None);
    }

    let mut sorted = history.to_vec();
    sorted.sort_by_key(|entry| Reverse(entry.last_used));
    let mut primary = sorted[0].clone();
    let primary_uuid = primary
        .uuid
        .clone()
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    primary.uuid = Some(primary_uuid.clone());
    println!(
        "Most recent group: {} (uuid: {})",
        primary.participants.join(", "),
        primary_uuid
    );
    if prompt_yes_no("Use this group? (y/n): ")? {
        return Ok(Some(primary));
    }

    if sorted.len() > 1 && prompt_yes_no("Select another saved group? (y/n): ")? {
        for (idx, entry) in sorted.iter().enumerate() {
            let uuid_text = entry.uuid.as_deref().unwrap_or("unset");
            println!(
                "{idx}: {} (uuid: {})",
                entry.participants.join(", "),
                uuid_text
            );
        }
        loop {
            let selection = prompt("Enter group number or press Enter to skip: ")?;
            if selection.is_empty() {
                break;
            }
            if let Ok(index) = selection.parse::<usize>() {
                if let Some(entry) = sorted.get(index) {
                    let mut selected = entry.clone();
                    if selected.uuid.is_none() {
                        selected.uuid = Some(Uuid::new_v4().to_string());
                    }
                    return Ok(Some(selected));
                }
            }
            println!("Invalid selection; try again.");
        }
    }

    Ok(None)
}

fn collect_group_participants(existing: &[String]) -> io::Result<Vec<String>> {
    println!("Enter group participants one per line. Empty line to finish.");
    if !existing.is_empty() {
        println!("Current participants: {}", existing.join(", "));
    }
    let mut participants: Vec<String> = existing.to_vec();
    loop {
        let entry = prompt("Handle (blank to finish): ")?;
        if entry.is_empty() {
            break;
        }
        let entry = normalize_handle(&entry);
        if participants.contains(&entry) {
            println!("Handle already added.");
            continue;
        }
        participants.push(entry);
    }
    if participants.len() < 3 {
        println!("At least three participants (including you) are required for a group chat.");
        return collect_group_participants(existing);
    }
    Ok(participants)
}

fn ensure_self_handle(participants: &mut Vec<String>, handle: &str) {
    let handle = normalize_handle(handle);
    if !participants.contains(&handle) {
        participants.push(handle);
    }
}

// The short-lived sender process does not inspect the logged-in identity when
// it delegates through IPC, so the sender handle can be entered manually to keep
// the conversation participant list complete.
fn prompt_self_handle(participants: &mut Vec<String>) -> io::Result<()> {
    let input = prompt("Enter your own handle to ensure you're included (blank to skip): ")?;
    if !input.trim().is_empty() {
        ensure_self_handle(participants, &input);
    }
    Ok(())
}

fn record_history(
    path: &PathBuf,
    history: &mut Vec<GroupHistoryEntry>,
    participants: &[String],
    uuid: &str,
) {
    let mut normalized = participants.to_vec();
    normalized.sort();
    let now = Utc::now();

    if let Some(existing) = history.iter_mut().find(|entry| {
        let mut other = entry.participants.clone();
        other.sort();
        other == normalized
    }) {
        existing.last_used = now;
        existing.participants = participants.to_vec();
        existing.uuid = Some(uuid.to_string());
    } else {
        history.push(GroupHistoryEntry {
            participants: participants.to_vec(),
            uuid: Some(uuid.to_string()),
            last_used: now,
        });
    }

    save_history(path, history.clone());
}

fn print_usage(exe: &str) {
    eprintln!(
        "Usage: {exe} <bluebubbles_dir> [--participants <handle1,handle2,...>] [--ipc-socket <path>] [--no-ipc] [--group-uuid <uuid>] [--after-guid <uuid>]

Send a group message with per-participant text prompts. Defaults to using IPC at
{DEFAULT_IPC_SOCKET}; use --ipc-socket to override or --no-ipc to send directly."
    );
}

#[tokio::main]
async fn main() {
    if env::var("RUST_LOG").is_err() {
        env::set_var("RUST_LOG", "info");
    }
    pretty_env_logger::try_init().ok();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage(&args[0]);
        return;
    }
    let bluebubble_dir = &args[1];

    let mut ipc_socket: Option<String> = Some(DEFAULT_IPC_SOCKET.to_string());
    let mut forced_group_uuid: Option<String> = None;
    let mut forced_after_guid: Option<String> = None;
    let mut forced_participants: Option<Vec<String>> = None;

    let mut idx = 2;
    while idx < args.len() {
        match args[idx].as_str() {
            "--participants" => {
                if idx + 1 >= args.len() {
                    eprintln!("--participants requires a comma-separated handle list");
                    print_usage(&args[0]);
                    return;
                }
                let mut participants = Vec::new();
                for handle in args[idx + 1]
                    .split(',')
                    .map(normalize_handle)
                    .filter(|handle| !handle.is_empty())
                {
                    if !participants.contains(&handle) {
                        participants.push(handle);
                    }
                }
                forced_participants = Some(participants);
                idx += 1;
            }
            "--ipc-socket" => {
                if idx + 1 >= args.len() {
                    eprintln!("--ipc-socket requires a path");
                    print_usage(&args[0]);
                    return;
                }
                ipc_socket = Some(args[idx + 1].clone());
                idx += 1;
            }
            "--no-ipc" => {
                ipc_socket = None;
            }
            "--group-uuid" => {
                if idx + 1 >= args.len() {
                    eprintln!("--group-uuid requires a UUID value");
                    print_usage(&args[0]);
                    return;
                }
                match Uuid::parse_str(&args[idx + 1]) {
                    Ok(value) => forced_group_uuid = Some(value.to_string()),
                    Err(err) => {
                        eprintln!("Invalid --group-uuid value: {err}");
                        return;
                    }
                }
                idx += 1;
            }
            "--after-guid" => {
                if idx + 1 >= args.len() {
                    eprintln!("--after-guid requires a UUID value");
                    print_usage(&args[0]);
                    return;
                }
                match Uuid::parse_str(&args[idx + 1]) {
                    Ok(value) => forced_after_guid = Some(value.to_string()),
                    Err(err) => {
                        eprintln!("Invalid --after-guid value: {err}");
                        return;
                    }
                }
                idx += 1;
            }
            "--help" | "-h" => {
                print_usage(&args[0]);
                return;
            }
            flag => {
                eprintln!("Unknown flag: {flag}");
                print_usage(&args[0]);
                return;
            }
        }
        idx += 1;
    }

    let history_file = history_path(bluebubble_dir);
    let mut history = load_history(&history_file);

    let mut group_participants = Vec::new();
    let mut group_uuid: Option<String> = None;

    if let Some(participants) = forced_participants {
        group_participants = participants;
    } else {
        let selected_group = match suggest_group(&history) {
            Ok(Some(entry)) => Some(entry),
            Ok(None) => None,
            Err(err) => {
                eprintln!("Failed to load suggestions: {err}");
                None
            }
        };

        if let Some(entry) = selected_group {
            group_participants = entry
                .participants
                .iter()
                .map(|participant| normalize_handle(participant))
                .collect();
            group_uuid = entry.uuid;
        }
    }

    if group_participants.is_empty() {
        match collect_group_participants(&[]) {
            Ok(new_group) => group_participants = new_group,
            Err(err) => {
                eprintln!("Failed to collect group participants: {err}");
                return;
            }
        }
    }

    if forced_group_uuid.is_some() {
        group_uuid = forced_group_uuid;
    }

    let group_uuid = group_uuid.unwrap_or_else(|| Uuid::new_v4().to_string());
    let after_guid = forced_after_guid;

    let mut client = None;
    if ipc_socket.is_none() {
        let logged_in = login(bluebubble_dir).await;
        let handles = logged_in.identity.get_handles().await;
        if let Some(sender_handle) = preferred_sender_handle(&handles) {
            ensure_self_handle(&mut group_participants, sender_handle);
        }
        client = Some(logged_in);
    } else if let Err(err) = prompt_self_handle(&mut group_participants) {
        eprintln!("Failed to read handle: {err}");
        return;
    }

    if group_participants.len() < 3 {
        println!("Group has fewer than three participants.");
        match collect_group_participants(&group_participants) {
            Ok(updated_group) => group_participants = updated_group,
            Err(err) => {
                eprintln!("Failed to update group participants: {err}");
                return;
            }
        }
    }

    println!(
        "Using group participants: {} (uuid: {})",
        group_participants.join(", "),
        group_uuid
    );
    if let Some(after_guid) = after_guid.as_deref() {
        println!("Using after-guid: {after_guid}");
    }

    let mut sent_any = false;

    if let Some(socket) = ipc_socket.as_ref() {
        for participant in &group_participants {
            let prompt_text = format!("Message for {participant} (blank to skip): ");
            let message_text = match prompt(&prompt_text) {
                Ok(text) => text,
                Err(err) => {
                    eprintln!("Failed to read message: {err}");
                    continue;
                }
            };
            if message_text.trim().is_empty() {
                continue;
            }

            match send_ipc_request(
                Path::new(socket),
                &IpcRequest::SendGroupCustom {
                    participants: group_participants.clone(),
                    target: participant.clone(),
                    text: message_text,
                    group_uuid: Some(group_uuid.clone()),
                    after_guid: after_guid.clone(),
                },
            )
            .await
            {
                Ok(resp) if resp.ok => {
                    println!("Sent to {participant} via IPC.");
                    sent_any = true;
                }
                Ok(resp) => {
                    eprintln!(
                        "IPC send failed for {participant}{}",
                        resp.error
                            .as_deref()
                            .map(|err| format!(": {err}"))
                            .unwrap_or_default()
                    );
                }
                Err(err) => {
                    eprintln!("Failed to send IPC request to {socket}: {err}");
                }
            }
        }

        if sent_any {
            record_history(
                &history_file,
                &mut history,
                &group_participants,
                &group_uuid,
            );
        }
        return;
    }

    let Some(client) = client else {
        eprintln!("Missing IMClient; use --no-ipc to send directly.");
        return;
    };
    for participant in &group_participants {
        let prompt_text = format!("Message for {participant} (blank to skip): ");
        let message_text = match prompt(&prompt_text) {
            Ok(text) => text,
            Err(err) => {
                eprintln!("Failed to read message: {err}");
                continue;
            }
        };
        if message_text.trim().is_empty() {
            continue;
        }

        match send_group_custom_message(
            &client,
            group_participants.clone(),
            participant,
            &message_text,
            Some(&group_uuid),
            after_guid.as_deref(),
        )
        .await
        {
            Ok(()) => {
                println!("Sent to {participant}.");
                sent_any = true;
            }
            Err(err) => {
                eprintln!("Error sending to {participant}: {err}");
            }
        }
    }

    if sent_any {
        record_history(
            &history_file,
            &mut history,
            &group_participants,
            &group_uuid,
        );
    }
}
