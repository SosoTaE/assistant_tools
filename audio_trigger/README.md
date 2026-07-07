# Audio Trigger

Voice command system that captures audio from your microphone and transcribes it using Google Gemini API, then sends the transcribed text to Naoko Core as a voice trigger command.

## Features

- Real-time microphone audio capture
- Support for ALSA and PulseAudio backends
- Georgian (ქართული) language transcription
- Integration with Google Gemini 2.5 Flash API
- Automatic webhook notifications to Naoko Core
- Configurable microphone device selection

## Prerequisites

- **Rust**: Latest stable version
- **ffmpeg**: For audio capture
- **ALSA or PulseAudio**: Audio system
- **Google Gemini API Key**: Get one from [Google AI Studio](https://makersuite.google.com/app/apikey)

## Installation

```bash
cargo build --release
```

## Configuration

Create a `.env` file in the module directory:

```bash
cp .env.example .env
```

Edit `.env` with your settings:

```env
GEMINI_API_KEY=your_api_key_here
MICROPHONE_DEVICE=default
AUDIO_BACKEND=alsa
```

### Finding Your Microphone Device

List available ALSA devices:
```bash
arecord -L
```

List PulseAudio sources:
```bash
pactl list sources short
```

## Usage

```bash
# Run with default configuration
./target/release/audio_trigger

# Or using cargo
cargo run --release
```

The application will:
1. Capture audio from the configured microphone
2. Convert to base64-encoded format
3. Send to Gemini API for transcription
4. POST the transcribed text to `http://127.0.0.1:8080/api/trigger`

## How It Works

1. **Audio Capture**: Uses ffmpeg to record from microphone device
2. **Encoding**: Converts audio to base64 for API transmission
3. **Transcription**: Sends to Gemini 2.5 Flash with Georgian language parameter
4. **Webhook**: POSTs transcribed text to Naoko Core API endpoint

## API Integration

The module sends transcribed text to:
```
POST http://127.0.0.1:8080/api/trigger
Content-Type: text/plain
Body: <transcribed_text>
```

## Dependencies

- `tokio`: Async runtime
- `reqwest`: HTTP client
- `serde_json`: JSON handling
- `dotenv`: Environment variable management
- `base64`: Audio encoding

## Supported Languages

Currently configured for Georgian (ქართული) language transcription. Modify the API request in `src/main.rs` to support other languages.

## Troubleshooting

### No audio captured
- Check microphone device name with `arecord -L`
- Verify microphone permissions
- Test with: `arecord -D default -d 5 test.wav`

### API errors
- Verify `GEMINI_API_KEY` is valid
- Check internet connection
- Ensure API quota is not exceeded

### Backend issues
- Try switching between `alsa` and `pulseaudio` in `.env`
- Check audio system is running: `systemctl --user status pulseaudio`

## Security

- Never commit `.env` files to version control
- Keep your API keys secure
- API keys are loaded from environment only

## License

MIT License - see [LICENSE](../LICENSE) for details
