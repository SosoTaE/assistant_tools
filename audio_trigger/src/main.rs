use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::env;
use reqwest::Client; // Removed multipart
use serde_json::json;
use base64::prelude::*; // Required for Gemini audio encoding

async fn transcribe_georgian_audio_api(file_path: &str) -> anyhow::Result<String> {
    println!("☁️ Sending audio to Gemini API...");
    dotenv::dotenv().ok();

    let api_key = env::var("GEMINI_API_KEY").expect("Missing GEMINI_API_KEY environment variable");
    let client = Client::new();

    // Read the WAV file and convert it directly to a Base64 string
    let file_bytes = tokio::fs::read(file_path).await?;
    let b64_audio = BASE64_STANDARD.encode(&file_bytes);

    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}", api_key);

    // Build the multimodal JSON payload
    let payload = json!({
        "contents": [{
            "parts": [
                {
                    "text": "Transcribe the following audio exactly as spoken in Georgian. Output ONLY the raw transcribed text without any markdown formatting, quotes, or conversational commentary."
                },
                {
                    "inlineData": {
                        "mimeType": "audio/wav",
                        "data": b64_audio
                    }
                }
            ]
        }]
    });

    let res = client.post(&url)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await?;

    if res.status().is_success() {
        let json_res: serde_json::Value = res.json().await?;

        // Navigate Gemini's response tree to extract the raw text
        if let Some(text) = json_res["candidates"][0]["content"]["parts"][0]["text"].as_str() {
            Ok(text.trim().to_string())
        } else {
            Err(anyhow::anyhow!("Failed to parse transcription text from Gemini JSON"))
        }
    } else {
        let error_text = res.text().await?;
        Err(anyhow::anyhow!("Gemini API error: {}", error_text))
    }
}

async fn send_trigger_to_core(text: String) -> anyhow::Result<()> {
    let client = Client::new();

    let payload = json!({
        "source": "voice_trigger",
        "user_id": "SosoTaE",
        "message": text
    });

    println!("🚀 Sending to Naoko Core...");

    let res = client.post("http://127.0.0.1:8080/api/trigger")
    .header("X-API-Key", "sosotae")
        .json(&payload)
        .send()
        .await?;

    if res.status().is_success() {
        println!("✅ Successfully triggered Naoko!");
    } else {
        println!("⚠️ Core responded with error: {:?}", res.status());
    }

    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();
    let wav_file = "/tmp/naoko_live.wav";

    // Read microphone device and capture backend from environment.
    // AUDIO_BACKEND selects the ffmpeg input format: "alsa" (uses hw:X,Y
    // devices) or "pulse" (PulseAudio/PipeWire, more robust against device
    // sharing conflicts). ffmpeg reads the mic's native format and downmixes,
    // so no separate AUDIO_FORMAT setting is needed anymore.
    let mic_device = env::var("MICROPHONE_DEVICE").unwrap_or_else(|_| "default".to_string());
    let audio_backend = env::var("AUDIO_BACKEND").unwrap_or_else(|_| "alsa".to_string());

    println!("🎙️ Using microphone device: {} (backend: {})", mic_device, audio_backend);

    loop {
        let mut input = String::new();

        print!("\n🎤 Press [ENTER] to start recording...");
        io::stdout().flush()?;
        io::stdin().read_line(&mut input)?;

        // Capture straight from the mic with ffmpeg, downmixing to the
        // 16 kHz / mono / 16-bit PCM WAV the transcription API expects.
        // This replaces the old arecord + separate ffmpeg-convert step.
        let mut child = Command::new("ffmpeg")
            .args(&[
                "-hide_banner",
                "-loglevel", "error",
                "-y",
                "-f", &audio_backend, // "alsa" or "pulse"
                "-i", &mic_device,    // e.g. "hw:5,0" (alsa) or "default" (pulse)
                "-ar", "16000",       // sample rate
                "-ac", "1",           // mono
                "-acodec", "pcm_s16le", // 16-bit PCM
                wav_file,
            ])
            .stdin(Stdio::piped()) // so we can feed 'q' to stop gracefully
            .spawn()
            .map_err(|e| anyhow::anyhow!("Failed to start ffmpeg (is it installed?): {}", e))?;

        input.clear();
        io::stdin().read_line(&mut input)?;

        // Ask ffmpeg to quit gracefully so it finalizes the WAV header.
        // A hard kill (SIGKILL) would leave a truncated, unreadable file.
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"q");
            let _ = stdin.flush();
            // stdin drops here, closing the pipe
        }
        child.wait()?;
        println!("⏹️ Recording saved.");

        println!("📤 Transcribing via Gemini...");

        match transcribe_georgian_audio_api(wav_file).await {
            Ok(text) => {
                if text.is_empty() {
                    println!("🔇 No speech detected.");
                    continue;
                }
                println!("📝 Transcribed: {}", text);

                if let Err(e) = send_trigger_to_core(text).await {
                    println!("❌ Failed to send trigger: {}", e);
                }
            },
            Err(e) => println!("❌ Transcription error: {}", e),
        }
    }
}