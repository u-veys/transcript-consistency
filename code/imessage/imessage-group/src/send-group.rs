//! Interactive group-message sender.
//!
//! This binary sends the same text to every participant in the selected group,
//! optionally through the IPC listener to avoid logging in for every command.

#[path = "common.rs"]
mod common;

use chrono::{DateTime, Utc};
use common::{
    login, normalize_handle, send_group_message, send_ipc_request, IpcRequest, DEFAULT_IPC_SOCKET,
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
    if participants.len() < 2 {
        println!("At least two participants are required for a group chat.");
        return collect_group_participants(existing);
    }
    Ok(participants)
}

// Keep recent groups on disk so repeated PoC runs can reuse the same group UUID
// and participant set.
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

fn collect_message_text() -> Result<String, String> {
    loop {
        match prompt("Enter message text: ") {
            Ok(text) if !text.trim().is_empty() => return Ok(text),
            Ok(_) => println!("Message cannot be empty."),
            Err(err) => {
                eprintln!("Failed to read message: {err}");
                return Err("input error".to_string());
            }
        }
    }
}

fn print_usage(exe: &str) {
    eprintln!(
        "Usage: {exe} <bluebubbles_dir> [--ipc-socket <path>] [--no-ipc] [--group-uuid <uuid>] [--after-guid <uuid>]

Send a normal group message with interactive prompts. Defaults to using IPC at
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

    let mut idx = 2;
    while idx < args.len() {
        match args[idx].as_str() {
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

    println!(
        "Using group participants: {} (uuid: {})",
        group_participants.join(", "),
        group_uuid
    );
    if let Some(after_guid) = after_guid.as_deref() {
        println!("Using after-guid: {after_guid}");
    }

    let message_text = match collect_message_text() {
        Ok(text) => text,
        Err(_) => return,
    };

    if let Some(socket) = ipc_socket.as_ref() {
        match send_ipc_request(
            Path::new(socket),
            &IpcRequest::SendGroup {
                participants: group_participants.clone(),
                text: message_text.clone(),
                group_uuid: Some(group_uuid.clone()),
                after_guid: after_guid.clone(),
            },
        )
        .await
        {
            Ok(resp) if resp.ok => {
                println!("Group message sent via IPC.");
                record_history(
                    &history_file,
                    &mut history,
                    &group_participants,
                    &group_uuid,
                );
            }
            Ok(resp) => {
                eprintln!(
                    "IPC send failed{}",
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
        return;
    }

    let client = login(bluebubble_dir).await;
    match send_group_message(
        &client,
        group_participants.clone(),
        &message_text,
        Some(&group_uuid),
        after_guid.as_deref(),
    )
    .await
    {
        Ok(()) => {
            println!("Group message sent successfully.");
            record_history(
                &history_file,
                &mut history,
                &group_participants,
                &group_uuid,
            );
        }
        Err(err) => {
            eprintln!("Error sending group message: {err}");
        }
    }
}
