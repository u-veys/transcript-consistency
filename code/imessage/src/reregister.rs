use std::{
    env,
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use rustpush::findmy::MULTIPLEX_SERVICE;
use rustpush::macos::MacOSConfig;
use rustpush::{
    APSConnectionResource, APSState, IDSNGMIdentity, IDSUser, IMClient, MADRID_SERVICE,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
struct HwInfo {
    #[serde(rename = "os_config")]
    os_config: MacOSConfig,
    push: APSState,
    identity: IDSNGMIdentity,
}

fn usage(program: &str) {
    eprintln!("Usage: {program} [--no-backup] <bluebubbles_dir>");
}

fn backup_file(path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("invalid backup path")?;
    let backup = path.with_file_name(format!("{file_name}.before-reregister-{now}"));
    std::fs::copy(path, &backup)?;
    println!("Backed up {} to {}", path.display(), backup.display());
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    pretty_env_logger::try_init().ok();

    let mut no_backup = false;
    let mut dir_arg = None;
    for arg in env::args().skip(1) {
        if arg == "--no-backup" {
            no_backup = true;
        } else if dir_arg.is_none() {
            dir_arg = Some(arg);
        } else {
            usage(
                &env::args()
                    .next()
                    .unwrap_or_else(|| "rustpush-reregister".to_string()),
            );
            return Err("too many arguments".into());
        }
    }

    let Some(dir_arg) = dir_arg else {
        usage(
            &env::args()
                .next()
                .unwrap_or_else(|| "rustpush-reregister".to_string()),
        );
        return Err("missing bluebubbles directory".into());
    };

    let dir = PathBuf::from(dir_arg);
    let hw_path = dir.join("hw_info.plist");
    let id_path = dir.join("id.plist");
    let cache_path = dir.join("id_cache.plist");

    let mut hw_info: HwInfo = plist::from_file(&hw_path)?;
    let users: Vec<IDSUser> = plist::from_file(&id_path)?;

    if !no_backup {
        backup_file(&hw_path)?;
        backup_file(&id_path)?;
    }

    let config = Arc::new(hw_info.os_config.clone());
    let (connection, error) =
        APSConnectionResource::new(config.clone(), Some(hw_info.push.clone())).await;
    if let Some(error) = error {
        return Err(format!("failed to connect APS: {error}").into());
    }

    hw_info.push = connection.state.read().await.clone();
    plist::to_file_xml(&hw_path, &hw_info)?;

    let id_path_for_callback = id_path.clone();
    let client = IMClient::new(
        connection,
        users,
        hw_info.identity,
        &[&MADRID_SERVICE, &MULTIPLEX_SERVICE],
        cache_path,
        config,
        Box::new(move |updated_users| {
            if let Err(error) = plist::to_file_xml(&id_path_for_callback, &updated_users) {
                eprintln!("Failed to save updated id.plist: {error}");
            }
        }),
    )
    .await;

    println!("Forcing IDS re-registration...");
    client.identity.refresh_now().await?;

    let updated_users = client.identity.users.read().await.clone();
    plist::to_file_xml(&id_path, &updated_users)?;
    println!("Renewed IDS registration and saved {}", id_path.display());

    Ok(())
}
