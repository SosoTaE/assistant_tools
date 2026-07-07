# Play Audio

Text-to-speech generator using Google Gemini API. Converts text to natural-sounding audio and plays it through your speakers.

## Features

- Google Gemini 2.5 Flash TTS integration
- Multiple voice options (Aoede, Charon, Fenrir, Kore, Puck)
- Georgian (ქართული) and English language support
- High-quality audio output (24kHz, 16-bit mono PCM)
- Silent playback via mpv
- JSON-based text configuration

## Prerequisites

- **Rust**: Latest stable version
- **mpv**: Media player for audio playback
- **Google Gemini API Key**: Get one from [Google AI Studio](https://makersuite.google.com/app/apikey)

### Install mpv

```bash
# Arch Linux
sudo pacman -S mpv

# Ubuntu/Debian
sudo apt install mpv
```

## Installation

```bash
cargo build --release
```

## Configuration

### Set Up Environment Variables

Create a `.env` file in the module directory:

```bash
cp .env.example .env
```

Edit `.env`:

```env
GEMINI_API_KEY=your_api_key_here
```

**⚠️ SECURITY**: Never commit `.env` to version control. The `.gitignore` already excludes it.

### Create Task Configuration

Create a JSON file (e.g., `task.json`):

```json
{
  "text": "Hello, this is a test of text to speech.",
  "voice": "Puck"
}
```

## Usage

```bash
# Play audio using configuration file
./target/release/play_audio task.json

# Or using cargo
cargo run --release task.json
```

## JSON Configuration Schema

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `text` | string | Yes | Text to convert to speech |
| `voice` | string | No | Voice name (default: `Puck`) |

## Available Voices

| Voice | Gender | Character | Best For |
|-------|--------|-----------|----------|
| `Aoede` | Female | Warm, friendly | Narration, storytelling |
| `Charon` | Male | Deep, authoritative | Announcements, serious content |
| `Fenrir` | Male | Strong, confident | News, professional content |
| `Kore` | Female | Clear, professional | Instructions, guides |
| `Puck` | Neutral | Playful, energetic | Casual content, notifications |

**Note**: Voice availability may vary by language and API version.

## Examples

### English Speech

```json
{
  "text": "Welcome to Naoko automation system. Your task has been completed successfully.",
  "voice": "Kore"
}
```

### Georgian Speech

```json
{
  "text": "გამარჯობა, დავალება დასრულებულია!",
  "voice": "Puck"
}
```

### Long Text

```json
{
  "text": "This is a longer text that will be converted to speech. The Google Gemini TTS API can handle multiple sentences and paragraphs. It will produce natural-sounding audio with proper intonation and pacing.",
  "voice": "Aoede"
}
```

### Different Voice

```json
{
  "text": "Testing the Charon voice for male narration.",
  "voice": "Charon"
}
```

## How It Works

1. **Load Configuration**: Reads JSON file with text and voice settings
2. **Build Request**: Creates Gemini API request with text and voice parameters
3. **Call API**: Sends request to Gemini 2.5 Flash endpoint
4. **Decode Audio**: Converts base64-encoded audio response to PCM
5. **Playback**: Pipes audio to mpv for playback
6. **Cleanup**: Removes temporary audio data

## Audio Specifications

- **Format**: PCM (Pulse Code Modulation)
- **Sample Rate**: 24kHz
- **Bit Depth**: 16-bit
- **Channels**: Mono (1 channel)
- **Encoding**: Linear PCM, little-endian

## API Details

### Endpoint
```
https://generativelanguage.googleapis.com/v1beta/models/gemini-2.0-flash-exp:generateContent
```

### Request Format
```json
{
  "contents": [{
    "parts": [
      {"text": "Your text here"}
    ]
  }],
  "generationConfig": {
    "speechConfig": {
      "voiceConfig": {
        "prebuiltVoiceConfig": {
          "voiceName": "Puck"
        }
      }
    }
  }
}
```

## Dependencies

- `tokio`: Async runtime
- `reqwest`: HTTP client for API calls
- `serde`: Serialization framework
- `serde_json`: JSON parsing
- `anyhow`: Error handling
- `dotenv`: Environment variable management
- `base64`: Audio data decoding

## Error Handling

### API Key Not Found
```
Error: GEMINI_API_KEY not found in .env
Solution: Create .env file with your API key
```

### API Request Failed
```
Error: Failed to generate audio
Solution: Check API key validity, internet connection, and API quota
```

### mpv Not Found
```
Error: mpv command not found
Solution: Install mpv: sudo pacman -S mpv
```

### Invalid Voice
```
Error: Invalid voice name
Solution: Use one of: Aoede, Charon, Fenrir, Kore, Puck
```

## Troubleshooting

### No audio output
- Check volume levels: `alsamixer` or `pavucontrol`
- Test mpv: `mpv /usr/share/sounds/alsa/Front_Center.wav`
- Verify audio device: `pactl list sinks short`

### Audio quality issues
- Check internet connection speed
- Verify API is returning audio (not error message)
- Test with different voices

### Rate limiting
- Gemini API has usage quotas
- Implement delays between requests if needed
- Check quota at [Google AI Studio](https://makersuite.google.com/)

## Advanced Usage

### Batch Text-to-Speech

```bash
#!/bin/bash
# Convert multiple texts to speech
for text in "Hello" "How are you?" "Goodbye"; do
  cat > /tmp/tts.json <<EOF
{
  "text": "$text",
  "voice": "Puck"
}
EOF
  ./target/release/play_audio /tmp/tts.json
  sleep 1
done
```

### Save Audio to File

Modify the code to save PCM output instead of piping to mpv:

```rust
std::fs::write("output.pcm", &audio_bytes)?;
```

Convert to WAV:
```bash
ffmpeg -f s16le -ar 24000 -ac 1 -i output.pcm output.wav
```

### Custom Voice Configuration

The API may support additional voice parameters. Check the [Gemini API documentation](https://ai.google.dev/docs) for updates.

## Integration with Naoko

This tool is designed to be called by Naoko Core when:
- Providing audio feedback to user
- Reading notifications aloud
- Text-based responses need audio output

Example integration:
```bash
# Naoko generates TTS task JSON dynamically
./play_audio /tmp/naoko_tts_$$.json
```

## Language Support

While the API supports multiple languages, this tool is primarily tested with:
- **English**: Full support
- **Georgian (ქართული)**: Full support

Other languages should work, but voice quality may vary.

## Security Considerations

- **API Keys**: Stored in `.env` file (never commit)
- **Input Validation**: Text is sent to external API (don't send sensitive data)
- **Network**: Requires internet connection to Google servers
- **Audio**: Played locally, no recording or transmission

## Performance

- **API Latency**: 1-3 seconds depending on text length
- **Playback**: Real-time (no buffering for short texts)
- **Memory**: ~10-20MB during operation
- **Caching**: No caching (each request generates fresh audio)

## Limitations

- Requires internet connection
- Subject to Gemini API quotas and rate limits
- Voice options may change with API updates
- No offline mode

## Future Enhancements

- Local TTS support (espeak, festival)
- Audio caching for repeated phrases
- Streaming audio for long texts
- SSML support for advanced speech control

## License

MIT License - see [LICENSE](../LICENSE) for details
