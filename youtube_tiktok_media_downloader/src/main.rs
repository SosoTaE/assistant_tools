use serde::Deserialize;
use std::env;
use std::fs;
use std::process::Command;

#[derive(Deserialize)]
struct Task {
    #[serde(alias = "url")]
    query: String,

    #[serde(default)]
    audio_only: bool,

    output_dir: Option<String>,

    // NEW: If Naoko provides this, we ONLY search and return a list.
    search_limit: Option<u32>,
}

// Helper struct to parse the metadata yt-dlp returns when searching
#[derive(Deserialize)]
struct YtDlpSearchResult {
    id: String,
    title: String,
    uploader: Option<String>,
    duration: Option<f64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: media_downloader <task.json>");
        std::process::exit(1);
    }

    let json_data = fs::read_to_string(&args[1])?;
    let task: Task = serde_json::from_str(&json_data)?;

    // ==========================================
    // MODE 1: SEARCH ONLY
    // ==========================================
    if let Some(limit) = task.search_limit {
        println!("🔍 Searching YouTube for top {} results: '{}'", limit, task.query);

        let search_target = format!("ytsearch{}:{}", limit, task.query);
        let output = Command::new("yt-dlp")
            .arg(&search_target)
            .arg("--dump-json")       // Get raw metadata instead of downloading
            .arg("--flat-playlist")   // Don't extract every single detail (faster)
            .arg("--no-download")     // CRITICAL: Don't download the videos
            .output()?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut formatted_results = Vec::new();

            // yt-dlp outputs one JSON object per line
            for line in stdout.lines() {
                if let Ok(video) = serde_json::from_str::<YtDlpSearchResult>(line) {
                    let minutes = video.duration.unwrap_or(0.0) / 60.0;
                    formatted_results.push(format!(
                        "Title: {}\nChannel: {}\nDuration: {:.2} mins\nURL: https://www.youtube.com/watch?v={}\n---",
                        video.title,
                        video.uploader.as_deref().unwrap_or("Unknown"),
                        minutes,
                        video.id
                    ));
                }
            }

            // Return the list to Naoko!
            println!("SUCCESS: Found the following videos:\n\n{}", formatted_results.join("\n"));
        } else {
            let err_text = String::from_utf8_lossy(&output.stderr);
            eprintln!("ERROR: Search failed. yt-dlp error: {}", err_text);
        }

        return Ok(());
    }

    // ==========================================
    // MODE 2: DOWNLOAD (Original Logic)
    // ==========================================
    let home_dir = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let target_dir = match task.output_dir {
        Some(dir) => dir.replace("~", &home_dir),
        None => format!("{}/Downloads", home_dir),
    };

    let output_template = format!("{}/%(title)s.%(ext)s", target_dir);
    let mut cmd = Command::new("yt-dlp");

    cmd.arg("-o").arg(&output_template);

    if task.audio_only {
        cmd.arg("--extract-audio")
            .arg("--audio-format").arg("mp3")
            .arg("--audio-quality").arg("0");
    } else {
        cmd.arg("-f").arg("bestvideo[ext=mp4]+bestaudio[ext=m4a]/best[ext=mp4]/best")
            .arg("--merge-output-format").arg("mp4");
    }

    let final_target = if task.query.starts_with("http://") || task.query.starts_with("https://") {
        task.query.clone()
    } else {
        format!("ytsearch1:{}", task.query)
    };

    cmd.arg(&final_target);

    println!("⬇️ Starting download for: {} -> {}", final_target, target_dir);
    let output = cmd.output()?;

    if output.status.success() {
        println!("SUCCESS: Media downloaded to {}.", target_dir);
    } else {
        let err_text = String::from_utf8_lossy(&output.stderr);
        eprintln!("ERROR: Failed to download media. yt-dlp error: {}", err_text);
    }

    Ok(())
}