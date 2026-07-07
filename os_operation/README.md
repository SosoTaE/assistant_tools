# OS Operation

File system operations handler that provides read, write, delete, and search capabilities. Designed for safe file manipulation with built-in limits to prevent context overflow.

## Features

- File read with size limits (4KB truncation)
- File write (create or overwrite)
- File delete (files only, not recursive)
- File and directory search with pattern matching
- JSON-based task configuration
- Safety limits for LLM context protection
- Cross-platform path support

## Prerequisites

- **Rust**: Latest stable version

## Installation

```bash
cargo build --release
```

## Usage

### Create Task Configuration

Create a JSON file (e.g., `task.json`):

```json
{
  "action": "write",
  "path": "/path/to/file.txt",
  "content": "Hello, World!"
}
```

### Execute Operation

```bash
./target/release/os_operation task.json

# Or using cargo
cargo run --release task.json
```

## JSON Configuration Schema

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `action` | string | Yes | Operation: `read`, `write`, `delete`, or `search` |
| `path` | string | Yes* | File or directory path (*not for search) |
| `content` | string | No | Content to write (required for `write` action) |
| `query` | string | No | Search pattern (required for `search` action) |

## Actions

### 1. Read File

Reads file content up to 4KB (to prevent context overflow).

```json
{
  "action": "read",
  "path": "/home/user/document.txt"
}
```

**Output:**
```
File content here...
```

**Note**: Content is truncated at 4096 bytes if file is larger.

### 2. Write File

Creates new file or overwrites existing file.

```json
{
  "action": "write",
  "path": "/home/user/output.txt",
  "content": "This is the file content.\nMultiple lines supported."
}
```

**Output:**
```
File written successfully
```

### 3. Delete File

Deletes a file (not directories).

```json
{
  "action": "delete",
  "path": "/home/user/temp.txt"
}
```

**Output:**
```
File deleted successfully
```

**Safety**: Does not delete directories (use `rm -r` manually if needed).

### 4. Search Files

Searches for files and directories matching a pattern.

```json
{
  "action": "search",
  "path": "/home/user/projects",
  "query": "config"
}
```

**Output:**
```
/home/user/projects/app/config.json
/home/user/projects/app/config.toml
/home/user/projects/lib/config_parser.rs
```

**Search Algorithm:**
- Case-insensitive pattern matching
- Searches file and directory names
- Recursive directory traversal
- Returns absolute paths

## Examples

### Read Configuration File

```json
{
  "action": "read",
  "path": "/etc/hostname"
}
```

### Create Log File

```json
{
  "action": "write",
  "path": "/tmp/naoko.log",
  "content": "[2026-07-07] Application started\n"
}
```

### Delete Temporary File

```json
{
  "action": "delete",
  "path": "/tmp/temp_data.json"
}
```

### Find All Python Files

```json
{
  "action": "search",
  "path": "/home/user/code",
  "query": ".py"
}
```

### Find Configuration Files

```json
{
  "action": "search",
  "path": "/home/user",
  "query": ".config"
}
```

## Safety Features

### Read Limits
- Maximum 4KB per file read
- Prevents memory overflow
- Protects LLM context window

### Delete Restrictions
- Files only (not directories)
- No recursive deletion
- Prevents accidental data loss

### Path Validation
- Uses standard library path handling
- Cross-platform compatibility

## Error Handling

### File Not Found
```
Error: No such file or directory
```

### Permission Denied
```
Error: Permission denied
```

### Invalid Action
```
Error: Unknown action: <action>
```

### Missing Required Field
```
Error: Missing 'content' field for write action
Error: Missing 'query' field for search action
```

## Dependencies

- `serde`: Serialization framework
- `walkdir`: Directory traversal for search
- `serde_json`: JSON parsing

## Use Cases

### Configuration Management
```json
{
  "action": "read",
  "path": "/home/user/.config/app/settings.json"
}
```

### Log Aggregation
```json
{
  "action": "search",
  "path": "/var/log",
  "query": ".log"
}
```

### Temporary File Cleanup
```json
{
  "action": "delete",
  "path": "/tmp/naoko_temp_12345.json"
}
```

### Data Export
```json
{
  "action": "write",
  "path": "/home/user/exports/data.csv",
  "content": "Name,Email\nJohn,john@example.com\n"
}
```

## Integration with Naoko

This tool is designed to be called by Naoko Core for:
- Reading user configuration files
- Writing task results to disk
- Cleaning up temporary files
- Searching for resources

Example integration:
```bash
# Naoko generates task JSON dynamically
./os_operation /tmp/naoko_fs_task_$$.json
```

## Advanced Usage

### Batch Operations

```bash
#!/bin/bash
# Process multiple file operations
for task in task1.json task2.json task3.json; do
  ./target/release/os_operation "$task"
done
```

### Search and Process

```bash
#!/bin/bash
# Find all config files and read them
./os_operation search_task.json | while read -r file; do
  echo "{\"action\":\"read\",\"path\":\"$file\"}" > /tmp/read_task.json
  ./os_operation /tmp/read_task.json
done
```

## Security Considerations

- **Path Traversal**: Uses standard library to handle paths safely
- **Permissions**: Respects file system permissions
- **Size Limits**: 4KB read limit prevents resource exhaustion
- **No Recursive Delete**: Prevents accidental directory removal

## Limitations

- Read limit: 4KB per file
- Delete: Files only (not directories)
- No file copy or move operations
- No metadata operations (chmod, chown)
- Search is case-insensitive pattern only (not regex)

## Extending Functionality

To add new actions, modify `src/main.rs`:

```rust
match task.action.as_str() {
    "read" => { /* ... */ },
    "write" => { /* ... */ },
    "delete" => { /* ... */ },
    "search" => { /* ... */ },
    "copy" => { /* new action */ },
    _ => eprintln!("Unknown action"),
}
```

## Troubleshooting

### Read shows truncated content
- File is larger than 4KB
- Consider splitting into chunks or increasing limit

### Search returns too many results
- Narrow search path
- Use more specific query pattern

### Permission errors
- Check file ownership: `ls -l /path/to/file`
- Ensure user has appropriate permissions
- Consider using sudo (with caution)

## Performance

- Read: O(1) with 4KB limit
- Write: O(n) where n is content size
- Delete: O(1)
- Search: O(n) where n is number of files in directory tree

## License

MIT License - see [LICENSE](../LICENSE) for details
