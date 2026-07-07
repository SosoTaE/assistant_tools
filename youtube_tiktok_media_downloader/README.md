# YouTube/TikTok Media Downloader

Video and audio download wrapper around yt-dlp. Downloads or searches YouTube and TikTok content with options for audio-only extraction.

## Features

- Search mode: Returns metadata without downloading
- Download mode: Full video or audio extraction
- Audio-only mode for music/podcast extraction
- Customizable output directory
- Search result limit control
- Support for YouTube, TikTok, and 1000+ other sites
- High-quality downloads

## Prerequisites

- **Rust**: Latest stable version
- **yt-dlp**: Video/audio download tool
- **ffmpeg**: For audio/video processing (optional but recommended)

### Install yt-dlp

```bash
# Arch Linux
sudo pacman -S yt-dlp

# Ubuntu/Debian
sudo apt install yt-dlp

# Or via pip
pip install yt-dlp

# Or download binary
sudo wget https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -O /usr/local/bin/yt-dlp
sudo chmod a+rx /usr/local/bin/yt-dlp
```

### Install ffmpeg (recommended)

```bash
# Arch Linux
sudo pacman -S ffmpeg

# Ubuntu/Debian
sudo apt install ffmpeg
```

## Installation

```bash
cargo build --release
```

## Usage

### Create Task Configuration

Create a JSON file (e.g., `task.json`):

```json
{
  "query": "rust programming tutorial",
  "audio_only": false,
  "output_dir": "/home/user/Downloads",
  "search_limit": 5
}
```

### Execute Download

```bash
./target/release/youtube_tiktok_media_downloader task.json

# Or using cargo
cargo run --release task.json
```

## JSON Configuration Schema

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `query` | string | Yes | Search query or direct URL |
| `audio_only` | boolean | Yes | `true` for audio-only, `false` for video |
| `output_dir` | string | Yes | Directory to save downloads |
| `search_limit` | integer | No | Number of search results (default: 5) |

## Modes

### Search Mode

Returns video metadata without downloading.

```json
{
  "query": "georgian polyphonic singing",
  "audio_only": false,
  "output_dir": "/tmp",
  "search_limit": 3
}
```

**Output:**
```
Title: Traditional Georgian Polyphonic Singing
URL: https://youtube.com/watch?v=...
Duration: 4:32

Title: Georgian Folk Music Ensemble
URL: https://youtube.com/watch?v=...
Duration: 6:15
```

### Download Mode (Video)

Downloads full video with audio.

```json
{
  "query": "https://youtube.com/watch?v=dQw4w9WgXcQ",
  "audio_only": false,
  "output_dir": "/home/user/Videos",
  "search_limit": 1
}
```

### Download Mode (Audio Only)

Extracts audio only (MP3/M4A).

```json
{
  "query": "https://youtube.com/watch?v=dQw4w9WgXcQ",
  "audio_only": true,
  "output_dir": "/home/user/Music",
  "search_limit": 1
}
```

## Examples

### Download YouTube Video

```json
{
  "query": "https://www.youtube.com/watch?v=jNQXAC9IVRw",
  "audio_only": false,
  "output_dir": "/home/user/Downloads/Videos"
}
```

### Extract Music from YouTube

```json
{
  "query": "https://www.youtube.com/watch?v=jNQXAC9IVRw",
  "audio_only": true,
  "output_dir": "/home/user/Music/YouTube"
}
```

### Download TikTok Video

```json
{
  "query": "https://www.tiktok.com/@user/video/1234567890",
  "audio_only": false,
  "output_dir": "/home/user/Downloads/TikTok"
}
```

### Search YouTube

```json
{
  "query": "linux tutorial 2026",
  "audio_only": false,
  "output_dir": "/tmp",
  "search_limit": 10
}
```

### Download Playlist (First 5 Videos)

```json
{
  "query": "https://www.youtube.com/playlist?list=PLrAXtmErZgOeiKm4sgNOknGvNjby9efdf",
  "audio_only": false,
  "output_dir": "/home/user/Playlists",
  "search_limit": 5
}
```

### Extract Podcast Episode

```json
{
  "query": "https://www.youtube.com/watch?v=podcast_episode",
  "audio_only": true,
  "output_dir": "/home/user/Podcasts"
}
```

## Supported Sites

yt-dlp supports **1000+ sites**, including:

- **Video**: YouTube, TikTok, Vimeo, Dailymotion, Twitch
- **Social**: Twitter, Instagram, Facebook, Reddit
- **Education**: Coursera, Khan Academy, Udemy
- **News**: BBC, CNN, NBC
- **More**: Check with `yt-dlp --list-extractors`

## Audio Formats

When `audio_only: true`, yt-dlp will:
1. Download best quality audio
2. Convert to MP3 or M4A
3. Embed metadata (title, artist, thumbnail)
4. Remove video data

## Video Quality

Default settings download:
- Best available video quality
- Best available audio quality
- Merged into single file (MP4/MKV)

## Dependencies

- `serde`: Serialization framework
- `serde_json`: JSON parsing
- `std::process`: For executing yt-dlp commands

## Error Handling

### yt-dlp Not Found
```
Error: yt-dlp command not found
Solution: Install yt-dlp (see Prerequisites)
```

### Invalid URL
```
Error: Unsupported URL
Solution: Check URL format, ensure site is supported
```

### Download Failed
```
Error: Download failed
Solution: Check internet connection, verify video is accessible
```

### Permission Denied
```
Error: Permission denied
Solution: Ensure output directory is writable
```

## Advanced Usage

### Custom yt-dlp Options

Modify `src/main.rs` to add custom options:

```rust
let output = Command::new("yt-dlp")
    .arg("--format").arg("bestvideo+bestaudio")
    .arg("--merge-output-format").arg("mkv")
    .arg("--embed-thumbnail")
    .arg("--add-metadata")
    .arg(&task.query)
    .arg("-o").arg(format!("{}/%(title)s.%(ext)s", task.output_dir))
    .output()?;
```

### Download with Subtitles

```rust
.arg("--write-subs")
.arg("--sub-lang").arg("en")
```

### Limit File Size

```rust
.arg("--max-filesize").arg("100M")
```

### Download Thumbnail

```rust
.arg("--write-thumbnail")
```

## Use Cases

### Music Library

```bash
# Download music videos as audio
cat > music.json <<EOF
{
  "query": "ytsearch10:best jazz 2026",
  "audio_only": true,
  "output_dir": "/home/user/Music/Jazz",
  "search_limit": 10
}
EOF

./youtube_tiktok_media_downloader music.json
```

### Video Archive

```bash
# Archive educational content
cat > archive.json <<EOF
{
  "query": "https://www.youtube.com/c/EducationChannel/videos",
  "audio_only": false,
  "output_dir": "/media/archive/Education",
  "search_limit": 100
}
EOF

./youtube_tiktok_media_downloader archive.json
```

### Podcast Extraction

```bash
# Extract podcast episodes
cat > podcast.json <<EOF
{
  "query": "https://www.youtube.com/playlist?list=PODCAST_PLAYLIST_ID",
  "audio_only": true,
  "output_dir": "/home/user/Podcasts",
  "search_limit": 50
}
EOF

./youtube_tiktok_media_downloader podcast.json
```

## Integration with Naoko

This tool is designed to be called by Naoko Core when:
- User requests media download
- Archiving content
- Extracting audio for processing

Example integration:
```bash
# Naoko generates download task JSON dynamically
./youtube_tiktok_media_downloader /tmp/naoko_download_$$.json
```

## Troubleshooting

### "Video unavailable" errors
- Video may be private or deleted
- Region restrictions may apply
- Use VPN if region-locked

### Slow downloads
- Server-side throttling
- Network congestion
- Use `--limit-rate` to avoid throttling

### Format errors
- Some sites have limited format options
- Try different quality settings
- Check yt-dlp output for available formats

### ffmpeg errors
- Install ffmpeg if missing
- Required for audio conversion and merging

## Performance

- **Download Speed**: Limited by network and server
- **CPU Usage**: Low (yt-dlp handles processing)
- **Disk Space**: Varies by video quality and length
- **Memory**: ~50-100MB during operation

## Legal Considerations

- Respect copyright laws
- Follow platform Terms of Service
- Only download content you have rights to
- Don't distribute copyrighted material

## Security

- Validates URL format
- No credential storage
- Downloads to specified directory only
- No execution of downloaded files

## Limitations

- Requires internet connection
- Subject to site availability and changes
- Some sites may block automated downloads
- Quality limited by source

## Future Enhancements

- Parallel downloads for playlists
- Progress bars for large downloads
- Resume interrupted downloads
- Automatic retry on failure
- Quality selection in JSON config

## License

MIT License - see [LICENSE](../LICENSE) for details
