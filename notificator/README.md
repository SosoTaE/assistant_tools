# Notificator

Native Linux desktop notification sender that displays system notifications via D-Bus. Accepts JSON configuration for flexible notification messages.

## Features

- Native desktop notifications (D-Bus integration)
- Configurable timeout duration
- JSON-based notification configuration
- Unicode support (tested with Georgian text)
- Graceful defaults
- Cross-desktop compatibility (GNOME, KDE, etc.)

## Prerequisites

- **Rust**: Latest stable version
- **D-Bus**: Message bus system
- **Notification Daemon**: Desktop environment notification service

## Installation

```bash
cargo build --release
```

## Usage

### Create Notification Configuration

Create a JSON file (e.g., `task.json`):

```json
{
  "title": "Task Complete",
  "message": "Your task has finished successfully!",
  "timeout_ms": 5000
}
```

### Send Notification

```bash
# Send notification using configuration file
./target/release/notificator task.json

# Or using cargo
cargo run --release task.json
```

## JSON Configuration Schema

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `title` | string | Yes | Notification title |
| `message` | string | Yes | Notification message body |
| `timeout_ms` | integer | No | Display duration in milliseconds (default: 5000) |

## Examples

### Basic Notification

```json
{
  "title": "Hello",
  "message": "World!",
  "timeout_ms": 3000
}
```

### Long-Duration Notification

```json
{
  "title": "Important Message",
  "message": "This notification will stay visible for 30 seconds",
  "timeout_ms": 30000
}
```

### Georgian Language Support

```json
{
  "title": "დავალება",
  "message": "გამარჯობა, დავალება დასრულებულია!",
  "timeout_ms": 5000
}
```

### Quick Alert (1 second)

```json
{
  "title": "Quick Alert",
  "message": "This will disappear quickly",
  "timeout_ms": 1000
}
```

## Timeout Values

| Milliseconds | Seconds | Use Case |
|--------------|---------|----------|
| 1000 | 1s | Quick alerts |
| 3000 | 3s | Standard notifications |
| 5000 | 5s | Default duration |
| 10000 | 10s | Important messages |
| 30000 | 30s | Critical alerts |
| -1 | Infinite | Requires user dismissal |

## How It Works

1. **Load Configuration**: Reads JSON file with notification details
2. **Build Notification**: Creates notification object with title, message, and timeout
3. **Send via D-Bus**: Transmits notification to desktop environment
4. **Display**: Desktop shows notification bubble/banner

## Desktop Environment Support

### GNOME
- Notifications appear in top-right corner
- Stacked when multiple notifications active
- Accessible via notification tray

### KDE Plasma
- Notifications appear in bottom-right corner
- Customizable via System Settings
- Grouped by application

### XFCE
- Notifications via `xfce4-notifyd`
- Configurable position and theme

### Other
- Any desktop with D-Bus notification support

## Dependencies

- `notify-rust`: Native desktop notification library
- `serde`: Serialization framework
- `serde_json`: JSON parsing

## Error Handling

### D-Bus Not Running
```
Error: Could not connect to D-Bus
Solution: Ensure D-Bus is running: systemctl --user status dbus
```

### Notification Daemon Not Available
```
Error: No notification daemon available
Solution: Install notification daemon for your desktop environment
```

### Invalid JSON
```
Error: Failed to parse JSON configuration
Solution: Validate JSON syntax
```

## Testing

### Test D-Bus Notifications

```bash
# Using notify-send (if installed)
notify-send "Test" "This is a test notification"

# Check D-Bus notification service
dbus-send --session --dest=org.freedesktop.Notifications \
  --type=method_call --print-reply \
  /org/freedesktop/Notifications \
  org.freedesktop.Notifications.GetCapabilities
```

## Advanced Usage

### Script Integration

```bash
#!/bin/bash
# Notify when long-running command completes
./long-running-command.sh && \
  echo '{"title":"Complete","message":"Command finished!","timeout_ms":5000}' | \
  ./target/release/notificator /dev/stdin
```

### Cron Job Notifications

```bash
# Add to crontab
0 * * * * echo '{"title":"Hourly Reminder","message":"Task reminder","timeout_ms":10000}' > /tmp/notif.json && /path/to/notificator /tmp/notif.json
```

### Dynamic Notifications

```bash
#!/bin/bash
# Generate notification based on command output
STATUS=$(systemctl is-active nginx)
cat > /tmp/notif.json <<EOF
{
  "title": "Service Status",
  "message": "Nginx is $STATUS",
  "timeout_ms": 5000
}
EOF
./target/release/notificator /tmp/notif.json
```

## Integration with Naoko

This tool is designed to be called by Naoko Core when:
- Tasks complete
- Errors occur
- User attention needed
- Status updates

Example integration:
```bash
# Naoko generates notification JSON dynamically
./notificator /tmp/naoko_notification_$$.json
```

## Customization

### Change Notification Icon

Modify `src/main.rs` to add icon support:

```rust
Notification::new()
    .summary(&task.title)
    .body(&task.message)
    .icon("dialog-information")  // Add this line
    .timeout(Timeout::Milliseconds(task.timeout_ms.unwrap_or(5000)))
    .show()?;
```

### Add Urgency Levels

```rust
use notify_rust::Urgency;

.urgency(Urgency::Critical)
```

### Add Action Buttons

```rust
.action("accept", "Accept")
.action("decline", "Decline")
```

## Troubleshooting

### Notifications don't appear
- Check notification settings in desktop environment
- Verify D-Bus is running: `ps aux | grep dbus`
- Test with `notify-send` to isolate issue

### Notifications appear then immediately disappear
- Check desktop notification settings
- Some environments have "Do Not Disturb" modes

### Unicode characters not displaying
- Ensure desktop environment supports Unicode
- Check font availability for specific scripts

## Performance

- Minimal memory usage (~5MB)
- Near-instant notification display
- No background process (runs and exits)

## Security

- Reads from local JSON files only
- No network access
- No sensitive data stored
- Safe for untrusted JSON input (parsing only)

## License

MIT License - see [LICENSE](../LICENSE) for details
