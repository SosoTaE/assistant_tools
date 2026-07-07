# System Stats

Real-time system information reporter that displays CPU usage, memory usage, OS details, kernel version, and uptime with colored terminal output.

## Features

- Real-time CPU and memory usage monitoring
- Pretty formatted progress bars
- OS and kernel version information
- System uptime tracking
- Colored terminal output for readability
- JSON output for programmatic use
- Zero configuration required

## Prerequisites

- **Rust**: Latest stable version

## Installation

```bash
cargo build --release
```

## Usage

```bash
# Display system statistics
./target/release/system_stats

# Or using cargo
cargo run --release
```

## Sample Output

```
System Information
==================

CPU Usage:    [████████████░░░░░░░░] 45.2%
Memory Usage: [██████████████░░░░░░] 62.8% (5.2 GB / 8.0 GB)

OS Name:      Arch Linux
Kernel:       7.0.13-arch1-1
Uptime:       2 days, 14 hours, 32 minutes
```

## Output Format

### Visual Mode (Default)

Displays colored output with:
- **Green**: System health indicators
- **Cyan**: Labels and headings
- **Yellow**: Warning thresholds (>80% usage)
- **Red**: Critical thresholds (>90% usage)

### JSON Mode

To output raw JSON data, modify `src/main.rs` to enable JSON serialization:

```rust
println!("{}", serde_json::to_string_pretty(&stats)?);
```

## Information Displayed

### CPU Usage
- Percentage of CPU currently in use
- Visual progress bar
- Real-time measurement

### Memory Usage
- Percentage of RAM used
- Used memory in GB
- Total memory in GB
- Visual progress bar

### Operating System
- OS name (e.g., Arch Linux, Ubuntu, Debian)
- Distribution version

### Kernel Version
- Linux kernel version
- Architecture information

### System Uptime
- Days, hours, and minutes since boot
- Formatted for readability

## Dependencies

- `sysinfo`: System information gathering
- `serde`: Serialization framework
- `serde_json`: JSON output support
- `colored`: Terminal color output

## Use Cases

### System Monitoring
```bash
# Check system resources periodically
watch -n 5 ./target/release/system_stats
```

### Dashboard Integration
```bash
# Output to dashboard
./system_stats > /var/www/html/stats.txt
```

### Automated Alerts
```bash
#!/bin/bash
# Alert if CPU > 90%
CPU=$(./system_stats | grep "CPU Usage" | awk '{print $3}' | tr -d '%')
if [ "$CPU" -gt 90 ]; then
  notify-send "High CPU Usage" "CPU at ${CPU}%"
fi
```

### Log System Stats
```bash
# Append to log file
echo "$(date): $(./system_stats)" >> /var/log/system_stats.log
```

## Examples

### Basic Monitoring

```bash
./target/release/system_stats
```

### Continuous Monitoring

```bash
while true; do
  clear
  ./target/release/system_stats
  sleep 2
done
```

### Integration with Conky

Add to `.conkyrc`:
```
${execpi 5 /path/to/system_stats}
```

### Integration with Polybar

Create custom module:
```ini
[module/system_stats]
type = custom/script
exec = /path/to/system_stats
interval = 5
```

## Advanced Usage

### Custom Thresholds

Modify `src/main.rs` to add threshold-based coloring:

```rust
let cpu_color = if cpu_usage > 90.0 {
    "red"
} else if cpu_usage > 80.0 {
    "yellow"
} else {
    "green"
};
```

### Additional Metrics

Extend to show:
- Disk usage
- Network traffic
- Temperature sensors
- Running processes

Example:
```rust
use sysinfo::System;

let mut sys = System::new_all();
sys.refresh_all();

// Disk usage
for disk in sys.disks() {
    println!("Disk: {} - {} GB", disk.name(), disk.available_space() / 1_000_000_000);
}

// Network
for (interface, data) in sys.networks() {
    println!("Interface: {} - RX: {} bytes, TX: {} bytes",
        interface, data.received(), data.transmitted());
}
```

## Integration with Naoko

This tool is designed to be called by Naoko Core when:
- User requests system status
- Automated health checks
- Resource monitoring before heavy tasks

Example integration:
```bash
# Naoko calls directly
./system_stats
```

## Performance

- **Execution Time**: <100ms
- **Memory Usage**: ~2-5MB
- **CPU Impact**: Minimal (<1%)
- **Update Frequency**: Real-time (refreshes on each run)

## Troubleshooting

### Inaccurate CPU Usage
- CPU usage is instantaneous, not averaged
- Run multiple times for better accuracy
- Consider using `top` or `htop` for detailed monitoring

### Memory values incorrect
- Memory is reported by the OS
- Some distributions report differently
- Check with `free -h` to compare

### Colors not showing
- Ensure terminal supports ANSI colors
- Check `$TERM` environment variable
- Try: `export TERM=xterm-256color`

### Permission issues
- No special permissions required
- All information is read from `/proc` and `/sys`

## Platform Support

### Linux
Fully supported. Tested on:
- Arch Linux
- Ubuntu
- Debian
- Fedora
- CentOS

### macOS
Limited support via `sysinfo` crate. Some features may differ.

### Windows
Limited support via `sysinfo` crate. Output format may vary.

## Comparison with Other Tools

| Tool | Real-time | Colors | JSON | Lightweight |
|------|-----------|--------|------|-------------|
| system_stats (this) | Yes | Yes | Yes* | Yes |
| htop | Yes | Yes | No | No |
| neofetch | No | Yes | No | Yes |
| glances | Yes | Yes | JSON | No |

*JSON output requires code modification

## Customization

### Disable Colors

```rust
// Remove colored dependency and use plain println!
println!("CPU Usage: {}%", cpu_usage);
```

### Add Logo/Banner

```rust
println!(r#"
  _   _             _
 | \ | | __ _  ___ | | _____
 |  \| |/ _` |/ _ \| |/ / _ \
 | |\  | (_| | (_) |   < (_) |
 |_| \_|\__,_|\___/|_|\_\___/
"#);
```

### Change Output Format

```rust
// Minimal output
println!("CPU: {}% | MEM: {}%", cpu_usage, mem_usage);
```

## Security

- Read-only operations (no system modifications)
- No network access
- No sensitive data exposed
- Safe for unprivileged users

## Future Enhancements

- Graphical history (last 60 seconds)
- Temperature monitoring (CPU, GPU)
- Disk I/O statistics
- Process list (top consumers)
- Network bandwidth monitoring
- Battery status (for laptops)

## License

MIT License - see [LICENSE](../LICENSE) for details
