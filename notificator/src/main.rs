use notify_rust::{Notification, Timeout};
use serde::Deserialize;
use std::env;
use std::fs;

// The strict JSON schema Naoko will use
#[derive(Deserialize, Debug)]
struct NotifyPayload {
    title: String,
    message: String,
    // Use Option so it defaults gracefully if Naoko forgets it
    timeout_ms: Option<u32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Get the JSON file path from the CLI argument
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("ERROR: Missing JSON file argument. Usage: desktop_notifier /path/to/task.json");
        std::process::exit(1);
    }

    // 2. Read and parse the JSON
    let file_path = &args[1];
    let json_data = fs::read_to_string(file_path)?;
    let payload: NotifyPayload = serde_json::from_str(&json_data)?;

    // 3. Send the native Linux desktop notification
    let timeout = payload.timeout_ms.unwrap_or(5000); // Default to 5 seconds

    Notification::new()
        .summary(&payload.title)
        .body(&payload.message)
        .timeout(Timeout::Milliseconds(timeout))
        .show()?;

    // 4. Return success to the Go Scheduler (and therefore back to Naoko!)
    println!("✅ Desktop notification sent: '{}'", payload.title);

    Ok(())
}