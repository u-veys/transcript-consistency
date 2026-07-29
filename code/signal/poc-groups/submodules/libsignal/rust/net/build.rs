//
// Copyright 2023 Signal Messenger, LLC.
// SPDX-License-Identifier: AGPL-3.0-only
//

use std::path::Path;
use std::{env, fs, io};

fn main() {
    let protos = [
        "src/proto/chat_websocket.proto",
        "src/proto/cds2.proto",
        "src/proto/chat_noise.proto",
    ];
    prost_build::Config::new()
        .bytes([".signal.proto.chat_noise", ".signal.proto.chat_websocket"])
        .compile_protos(&protos, &["src"])
        .expect("Protobufs in src are valid");
    for proto in &protos {
        println!("cargo:rerun-if-changed={proto}");
    }
    let res_path = "res";
    let proxy_file_name = "proxy.cer";
    let proxy_cert_path = format!("{}/{}", res_path, proxy_file_name);
    let use_default = !Path::new(&proxy_cert_path).is_file();

    let out_dir = env::var("OUT_DIR").unwrap();
    fs::create_dir_all(&format!("{}/{}", out_dir, res_path))
        .expect(&format!("Could not create {} subdirectory", res_path));
    let proxy_cert_out_path = format!("{}/{}", out_dir, proxy_cert_path);
    let mut proxy_cert_out_file = fs::OpenOptions::new()
        .write(true)
        .append(false)
        .create(true)
        .open(&proxy_cert_out_path)
        .expect("Could not open proxy cert file for writing");

    if let Ok(mut source_file) = fs::File::open(if use_default {
        let signal_cert_file_name = "signal.cer";
        format!("{}/{}", res_path, signal_cert_file_name)
    } else {
        proxy_cert_path.clone()
    }) {
        io::copy(&mut source_file, &mut proxy_cert_out_file)
            .expect("Failed to copy Signal cert to placeholder Proxy cert");
    }

    // Scan the entire `res` directory for changes since the proxy cert file may not even exist
    println!("cargo:rerun-if-changed={}", &res_path);
}
