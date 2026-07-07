# Naoko Tools

A comprehensive collection of automation tools for system monitoring, communication, and task orchestration. Built with Rust and Go for performance, safety, and reliability.

## Overview

Naoko Tools is a modular automation framework consisting of 12 independent tools that integrate with system services, APIs, and external platforms. Each tool is designed to handle specific tasks while maintaining a consistent JSON-based interface for easy integration.

## Architecture

The framework follows a modular design where:
- **Core System**: Runs on `localhost:8080` with API trigger endpoints
- **Individual Tools**: Accept JSON configuration, process tasks, and return results
- **Integration**: Tools communicate via webhooks and JSON I/O
- **Security**: Credentials stored in system keyring (KWallet/Secret Service)

## Tools

### Communication & Monitoring

#### 📧 Email Listener (`email_listener`)
Continuous IMAP email monitor with SQLite-backed duplicate detection.
- Real-time email monitoring
- Multi-account support
- Webhook notifications
- Automatic reconnection

#### 📤 Email Sender (`email_sender`)
SMTP email client with keyring-secured credentials.
- JSON-based email configuration
- Secure password storage
- Custom headers support

#### 🔐 Email Account Saver (`email_account_saver`)
Interactive CLI for securely storing email passwords in system keyring.
- Hidden password prompts
- Linux Secret Service integration

### Audio & Voice

#### 🎤 Audio Trigger (`audio_trigger`)
Voice command system using Google Gemini for speech-to-text transcription.
- Microphone capture (ALSA/PulseAudio)
- Georgian language support
- Real-time transcription

#### 🔊 Play Audio (`play_audio`)
Text-to-speech generator using Google Gemini TTS API.
- Multiple voice options
- Georgian language support
- PCM audio output with mpv playback

### System Operations

#### 📊 System Stats (`system_stats`)
Real-time system information reporter.
- CPU and memory usage
- OS and kernel information
- Uptime tracking
- Colored terminal output

#### 📁 OS Operation (`os_operation`)
File system operations handler.
- Read/write/delete files
- Pattern-based search
- Safety limits to prevent overflow

#### 🔑 Password Manager (`password`)
Secure CLI password manager using system keyring.
- Hidden password input
- Multi-service support
- No history logging

#### 📢 Notificator (`notificator`)
Native Linux desktop notification sender.
- D-Bus integration
- Configurable timeouts
- Unicode support

### Development & Automation

#### 🐳 Automorphic (`automorphic`)
Safe code execution sandbox using Docker containers.
- Python, Node.js, Bash support
- Resource limits (256MB RAM, 1 CPU)
- 10-second timeout protection
- Memory-safe execution

#### 🌐 Web Fetcher (`web_fetcher`)
HTTP client for API interactions.
- GET/POST/PUT support
- Custom headers
- Response truncation

#### 🎥 YouTube/TikTok Media Downloader (`youtube_tiktok_media_downloader`)
Video/audio download wrapper around yt-dlp.
- Search without download
- Audio-only extraction
- Metadata retrieval

## Prerequisites

### System Requirements
- **OS**: Linux (tested on Arch Linux)
- **Rust**: Latest stable (for Rust modules)
- **Go**: 1.26+ (for Go modules)
- **Docker**: Latest (for automorphic)
- **System Tools**: ffmpeg, mpv, yt-dlp

### Services
- **Keyring**: KWallet or GNOME Keyring (Secret Service API)
- **D-Bus**: For desktop notifications

## Installation

### Build All Modules

```bash
# Rust modules
cd audio_trigger && cargo build --release
cd ../email_account_saver && cargo build --release
cd ../email_sender && cargo build --release
cd ../notificator && cargo build --release
cd ../os_operation && cargo build --release
cd ../play_audio && cargo build --release
cd ../system_stats && cargo build --release
cd ../web_fetcher && cargo build --release
cd ../youtube_tiktok_media_downloader && cargo build --release

# Go modules
cd ../automorphic && go build
cd ../email_listener && go build
cd ../password && go build
```

### Environment Setup

For modules requiring API keys, create `.env` files:

```bash
# audio_trigger/.env
GEMINI_API_KEY=your_api_key_here
MICROPHONE_DEVICE=default
AUDIO_BACKEND=alsa  # or pulseaudio

# play_audio/.env
GEMINI_API_KEY=your_api_key_here
```

**⚠️ SECURITY**: Never commit `.env` files to version control.

## Quick Start

### 1. Store Email Password
```bash
cd email_account_saver
cargo run your@email.com
# Enter password when prompted
```

### 2. Send Notification
```bash
cd notificator
echo '{"title":"Hello","message":"World","timeout_ms":5000}' > task.json
cargo run task.json
```

### 3. Get System Stats
```bash
cd system_stats
cargo run
```

### 4. Execute Code Safely
```bash
cd automorphic
echo '{"language":"python","code":"print(\"Hello from sandbox\")"}' > task.json
go run main.go task.json
```

### 5. Text-to-Speech
```bash
cd play_audio
echo '{"text":"Hello world","voice":"Puck"}' > task.json
cargo run task.json
```

## Configuration

Each tool accepts JSON configuration files with specific schemas. See individual module READMEs for detailed configuration options.

## Security Considerations

### Credential Management
- All passwords stored in system keyring (never in files)
- API keys via environment variables only
- No credentials in shell history

### Code Execution Sandbox
- Isolated Docker containers
- Resource limits enforced
- Network access disabled (optional)
- Timeout protection

### Data Protection
- Email database contains metadata only (no content)
- File operations have size limits
- Response truncation prevents memory overflow

## Development

### Project Structure
```
naoko_tools/
├── audio_trigger/          # Rust - Voice transcription
├── automorphic/            # Go - Code sandbox
├── email_account_saver/    # Rust - Password storage
├── email_listener/         # Go - IMAP monitor
├── email_sender/           # Rust - SMTP client
├── notificator/            # Rust - Notifications
├── os_operation/           # Rust - File operations
├── password/               # Go - Password manager
├── play_audio/             # Rust - TTS
├── system_stats/           # Rust - System info
├── web_fetcher/            # Rust - HTTP client
└── youtube_tiktok_media_downloader/  # Rust - Media downloader
```

### Adding New Tools
1. Create module directory
2. Implement JSON-based interface
3. Add README.md with usage examples
4. Update this root README

## Language Support

All tools support Unicode and have been tested with Georgian (ქართული) text. Many examples and test files include Georgian language content.

## Contributing

Contributions are welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Write tests for new functionality
4. Submit a pull request

See individual module READMEs for specific contribution guidelines.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Rust](https://www.rust-lang.org/) and [Go](https://go.dev/)
- Uses Google Gemini API for AI features
- Leverages yt-dlp for media downloads
- System integration via D-Bus and Secret Service

## Support

For issues, questions, or suggestions:
- Open an issue on GitHub
- Check individual module READMEs for specific tool documentation

---

**Note**: This is a personal automation toolkit. Use responsibly and ensure proper authorization before automating access to external services.
