use serde::Deserialize;
use std::env;
use std::fs;
use walkdir::WalkDir;

#[derive(Deserialize)]
struct Task {
    action: String,
    path: String,
    content: Option<String>,
    query: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Read task.json
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: file_manager <task.json>");
        std::process::exit(1);
    }

    let json_data = fs::read_to_string(&args[1])?;
    let task: Task = serde_json::from_str(&json_data)?;

    let max_len = 4000; // LLM Context safety limit

    // 2. Route the action
    match task.action.as_str() {
        "read" => {
            match fs::read_to_string(&task.path) {
                Ok(text) => {
                    if text.len() > max_len {
                        println!("{}... [FILE TRUNCATED]", &text[..max_len]);
                    } else {
                        println!("{}", text);
                    }
                }
                Err(e) => println!("ERROR: Failed to read file: {}", e),
            }
        }

        "write" => {
            if let Some(content) = task.content {
                match fs::write(&task.path, content) {
                    Ok(_) => println!("SUCCESS: File written to {}", task.path),
                    Err(e) => println!("ERROR: Failed to write file: {}", e),
                }
            } else {
                println!("ERROR: 'content' field is required for the 'write' action.");
            }
        }

        "delete" => {
            // Using remove_file to prevent accidental recursive directory deletion
            match fs::remove_file(&task.path) {
                Ok(_) => println!("SUCCESS: File {} deleted.", task.path),
                Err(e) => println!("ERROR: Failed to delete file: {}", e),
            }
        }

        "search" => {
            if let Some(search_term) = task.query {
                let mut found_files = Vec::new();

                // Recursively search the directory provided in 'path'
                for entry in WalkDir::new(&task.path).into_iter().filter_map(|e| e.ok()) {
                    let file_name = entry.file_name().to_string_lossy();
                    if file_name.contains(&search_term) {
                        found_files.push(entry.path().display().to_string());
                    }
                }

                if found_files.is_empty() {
                    println!("No files found matching '{}' in {}", search_term, task.path);
                } else {
                    let result_str = found_files.join("\n");
                    if result_str.len() > max_len {
                        println!("{}... [SEARCH RESULTS TRUNCATED]", &result_str[..max_len]);
                    } else {
                        println!("{}", result_str);
                    }
                }
            } else {
                println!("ERROR: 'query' field is required for the 'search' action.");
            }
        }

        _ => {
            println!("ERROR: Unknown action '{}'. Valid actions are: read, write, delete, search.", task.action);
        }
    }

    Ok(())
}