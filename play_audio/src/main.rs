use std::env;
use std::fs;
use std::process::Command;
use serde::Deserialize;
use tokio::io::AsyncWriteExt;
use base64::prelude::*; // Required to decode Gemini's audio response

// Define the exact JSON shape we expect Naoko/the Scheduler to provide
#[derive(Debug, Deserialize)]
struct AudioTask {
    text: String,
    voice: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        return Err(anyhow::anyhow!("❌ Usage error! Please provide the path to the task.json file."));
    }

    // 1. Read and parse the JSON file
    let json_file_path = std::path::Path::new(&args[1]);
    let json_string = fs::read_to_string(json_file_path)?;
    let task_data: AudioTask = serde_json::from_str(&json_string)?;

    let text_to_speak = task_data.text;

    // Default to a native Gemini voice (Aoede, Charon, Fenrir, Kore, or Puck)
    let voice_to_use = task_data.voice.unwrap_or_else(|| "Aoede".to_string());

    println!("🗣️ Generating speech using Gemini voice '{}': {}", voice_to_use, text_to_speak);

    // 2. Connect to the Gemini API
    let api_key = env::var("GEMINI_API_KEY").expect("❌ Missing GEMINI_API_KEY environment variable!");
    let client = reqwest::Client::new();
    let output_path = "/tmp/naoko_tool_speech.pcm"; // Saving as raw PCM

    // We use the 2.5-flash model, which natively supports audio generation
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash-preview-tts:generateContent?key={}", api_key);
    let payload = serde_json::json!({
        "contents": [{
            "parts": [{"text": text_to_speak}]
        }],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": {
                        "voiceName": voice_to_use
                    }
                }
            }
        }
    });

    let res = client.post(&url)
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await?;

    // 3. Extract, Decode, and Play
    if res.status().is_success() {
        let json_res: serde_json::Value = res.json().await?;

        // Navigate the JSON tree to get the base64 string
        let b64_audio = json_res["candidates"][0]["content"]["parts"][0]["inlineData"]["data"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Failed to extract audio data from Gemini response"))?;

        // Decode the Base64 string into raw audio bytes
        let audio_bytes = BASE64_STANDARD.decode(b64_audio)?;

        let mut file = tokio::fs::File::create(output_path).await?;
        file.write_all(&audio_bytes).await?;

        println!("🔊 Playing audio...");

        // Play the raw PCM audio invisibly using mpv
        Command::new("mpv")
            .arg("--no-video")
            .arg("--no-terminal")
            // Configure the demuxer to understand raw 24kHz 16-bit audio
            .arg("--demuxer=rawaudio")
            .arg("--demuxer-rawaudio-channels=1")
            .arg("--demuxer-rawaudio-rate=24000")
            .arg("--demuxer-rawaudio-format=s16le")
            .arg(output_path)
            .output()?;

        println!("✅ Playback complete.");
        Ok(())
    } else {
        let error_text = res.text().await?;
        Err(anyhow::anyhow!("Gemini TTS failed: {}", error_text))
    }
}