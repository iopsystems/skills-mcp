//! Talks to the built server over stdio, the way an MCP client does.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

/// Sends each `(method, params)` in one session and returns the `result` of
/// each, in order.
pub fn requests(calls: &[(&str, Value)]) -> Vec<Value> {
    let mut server = Command::new(env!("CARGO_BIN_EXE_skills-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = server.stdin.take().unwrap();
    let stdout = server.stdout.take().unwrap();
    // Read on a thread so a server that never answers fails the test instead of
    // hanging it, and so a large response cannot block the writes below.
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
            .for_each(|message| {
                let _ = sender.send(message);
            });
    });

    let mut send = |message: Value| writeln!(stdin, "{message}").unwrap();
    send(
        json!({"jsonrpc": "2.0", "id": "init", "method": "initialize", "params": {
        "protocolVersion": "2025-03-26", "capabilities": {},
        "clientInfo": {"name": "skills-mcp-tests", "version": "0"}}}),
    );
    send(json!({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}}));
    for (id, (method, params)) in calls.iter().enumerate() {
        send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
    }

    // Requests run concurrently, so responses can arrive out of order.
    let mut results = vec![None; calls.len()];
    while results.iter().any(Option::is_none) {
        let message = receiver
            .recv_timeout(Duration::from_secs(30))
            .expect("server closed stdout or sent no response within 30 seconds");
        if let Some(id) = message["id"].as_u64() {
            assert!(
                message.get("error").is_none(),
                "{:?} failed: {message}",
                calls[id as usize]
            );
            results[id as usize] = Some(message["result"].clone());
        }
    }
    server.kill().unwrap();
    server.wait().unwrap();
    results.into_iter().map(Option::unwrap).collect()
}

/// Every tool the server lists.
pub fn listed_tools() -> Vec<Value> {
    let listing = requests(&[("tools/list", json!({}))]).remove(0);
    assert!(
        listing.get("nextCursor").is_none(),
        "tools/list is paginated"
    );
    listing["tools"].as_array().unwrap().clone()
}
