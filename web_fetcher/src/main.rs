use serde::Deserialize;
use std::env;
use std::fs;
use reqwest::Method;
use std::str::FromStr;


#[derive(Deserialize)]
struct Task {
    url: String,
    // Provide a default value so if Naoko forgets it, we assume GET
    #[serde(default = "default_method")]
    method: String,
    // Body is optional, only used for POST/PUT
    body: Option<String>,
}

fn default_method() -> String {
    "GET".to_string()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: web_fetcher <task.json>");
        std::process::exit(1);
    }

    let json_data = fs::read_to_string(&args[1])?;
    let task: Task = serde_json::from_str(&json_data)?;

    let client = reqwest::Client::new();

    // 1. Convert the string ("POST", "GET") to a reqwest::Method enum
    let http_method = Method::from_str(&task.method.to_uppercase()).unwrap_or(Method::GET);

    // 2. Build the request dynamically
    let mut request_builder = client.request(http_method, &task.url)
        .header("User-Agent", "Naoko-System-Agent/1.0");

    // 3. Attach the body if one was provided (e.g., for POST requests)
    if let Some(body_content) = task.body {
        // You might also want to add a Content-Type header here if sending JSON
        request_builder = request_builder
            .header("Content-Type", "application/json")
            .body(body_content);
    }

    // 4. Send the request
    let res = request_builder.send().await?;
    let body_response = res.text().await?;

    // 5. Truncate and print to stdout so the orchestrator can catch it
    let max_len = 4000;
    if body_response.len() > max_len {
        println!("{}... [CONTENT TRUNCATED]", &body_response[..max_len]);
    } else {
        println!("{}", body_response);
    }

    Ok(())
}