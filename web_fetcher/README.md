# Web Fetcher

HTTP client for making web requests (GET, POST, PUT, DELETE) and returning response bodies. Designed for API interactions and web scraping with built-in safety limits.

## Features

- Multiple HTTP methods (GET, POST, PUT, DELETE, PATCH)
- JSON-based request configuration
- Custom User-Agent headers
- Request body support
- Response truncation (4KB limit)
- Error handling and debugging
- HTTPS support

## Prerequisites

- **Rust**: Latest stable version

## Installation

```bash
cargo build --release
```

## Usage

### Create Request Configuration

Create a JSON file (e.g., `task.json`):

```json
{
  "url": "https://api.example.com/data",
  "method": "GET"
}
```

### Execute Request

```bash
./target/release/web_fetcher task.json

# Or using cargo
cargo run --release task.json
```

## JSON Configuration Schema

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `url` | string | Yes | Full URL (https:// or http://) |
| `method` | string | No | HTTP method: GET, POST, PUT, DELETE, PATCH (default: GET) |
| `body` | string | No | Request body (for POST/PUT/PATCH) |

## HTTP Methods

### GET Request

Retrieve data from a URL.

```json
{
  "url": "https://jsonplaceholder.typicode.com/posts/1",
  "method": "GET"
}
```

**Response:**
```json
{
  "userId": 1,
  "id": 1,
  "title": "sunt aut facere...",
  "body": "quia et suscipit..."
}
```

### POST Request

Send data to create a resource.

```json
{
  "url": "https://jsonplaceholder.typicode.com/posts",
  "method": "POST",
  "body": "{\"title\":\"New Post\",\"body\":\"Content here\",\"userId\":1}"
}
```

### PUT Request

Update an existing resource.

```json
{
  "url": "https://jsonplaceholder.typicode.com/posts/1",
  "method": "PUT",
  "body": "{\"id\":1,\"title\":\"Updated\",\"body\":\"New content\",\"userId\":1}"
}
```

### DELETE Request

Remove a resource.

```json
{
  "url": "https://jsonplaceholder.typicode.com/posts/1",
  "method": "DELETE"
}
```

### PATCH Request

Partially update a resource.

```json
{
  "url": "https://jsonplaceholder.typicode.com/posts/1",
  "method": "PATCH",
  "body": "{\"title\":\"Patched Title\"}"
}
```

## Examples

### Fetch Weather Data

```json
{
  "url": "https://wttr.in/London?format=j1",
  "method": "GET"
}
```

### Search GitHub Repositories

```json
{
  "url": "https://api.github.com/search/repositories?q=rust&sort=stars",
  "method": "GET"
}
```

### Send Webhook

```json
{
  "url": "https://hooks.slack.com/services/YOUR/WEBHOOK/URL",
  "method": "POST",
  "body": "{\"text\":\"Hello from Naoko!\"}"
}
```

### Check Website Status

```json
{
  "url": "https://example.com",
  "method": "GET"
}
```

### API Authentication Example

For APIs requiring authentication, add headers in code:

```rust
let response = client
    .request(method, &task.url)
    .header("Authorization", "Bearer YOUR_TOKEN")
    .header("Content-Type", "application/json")
    .body(body)
    .send()
    .await?;
```

## User-Agent

Default User-Agent:
```
Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36
```

This mimics a standard browser to avoid bot detection.

## Safety Features

### Response Truncation
- Maximum 4KB response size
- Prevents memory overflow
- Protects against large responses

### Error Handling
- Connection timeouts
- Invalid URLs
- HTTP errors (4xx, 5xx)
- Network failures

## Dependencies

- `serde`: Serialization framework
- `reqwest`: HTTP client library
- `tokio`: Async runtime
- `serde_json`: JSON parsing

## Error Handling

### Invalid URL
```
Error: Invalid URL format
Solution: Ensure URL starts with http:// or https://
```

### Connection Refused
```
Error: Connection refused
Solution: Check URL is accessible, verify firewall rules
```

### Timeout
```
Error: Request timeout
Solution: Check internet connection, server may be slow
```

### SSL/TLS Error
```
Error: SSL error
Solution: Verify certificate is valid, check system time
```

## Use Cases

### API Testing

```json
{
  "url": "https://api.github.com/users/octocat",
  "method": "GET"
}
```

### Web Scraping

```json
{
  "url": "https://example.com/data",
  "method": "GET"
}
```

### Webhook Integration

```json
{
  "url": "http://localhost:8080/api/trigger",
  "method": "POST",
  "body": "Task completed"
}
```

### Health Checks

```json
{
  "url": "https://myservice.com/health",
  "method": "GET"
}
```

## Integration with Naoko

This tool is designed to be called by Naoko Core when:
- Making API requests
- Fetching external data
- Sending webhooks
- Checking service status

Example integration:
```bash
# Naoko generates request JSON dynamically
./web_fetcher /tmp/naoko_request_$$.json
```

## Advanced Usage

### Custom Headers

Modify `src/main.rs` to add custom headers:

```rust
let response = client
    .request(method, &task.url)
    .header("User-Agent", "Naoko/1.0")
    .header("Accept", "application/json")
    .header("Authorization", "Bearer token")
    .send()
    .await?;
```

### Timeout Configuration

```rust
let client = reqwest::Client::builder()
    .timeout(std::time::Duration::from_secs(30))
    .build()?;
```

### Follow Redirects

```rust
let client = reqwest::Client::builder()
    .redirect(reqwest::redirect::Policy::limited(10))
    .build()?;
```

### Proxy Support

```rust
let proxy = reqwest::Proxy::all("http://proxy.example.com:8080")?;
let client = reqwest::Client::builder()
    .proxy(proxy)
    .build()?;
```

## Testing

### Test GET Request

```bash
cat > test_get.json <<EOF
{
  "url": "https://jsonplaceholder.typicode.com/posts/1",
  "method": "GET"
}
EOF

./target/release/web_fetcher test_get.json
```

### Test POST Request

```bash
cat > test_post.json <<EOF
{
  "url": "https://httpbin.org/post",
  "method": "POST",
  "body": "{\"test\":\"data\"}"
}
EOF

./target/release/web_fetcher test_post.json
```

### Test Error Handling

```bash
cat > test_error.json <<EOF
{
  "url": "https://nonexistent.invalid",
  "method": "GET"
}
EOF

./target/release/web_fetcher test_error.json
```

## Troubleshooting

### SSL certificate errors
```bash
# Update CA certificates
sudo update-ca-certificates
```

### DNS resolution failures
```bash
# Check DNS settings
cat /etc/resolv.conf

# Test DNS
nslookup example.com
```

### Firewall blocking
```bash
# Check if port 443 is accessible
telnet example.com 443
```

## Performance

- **Execution Time**: 100ms - 2s (depending on network)
- **Memory Usage**: ~5-10MB
- **Concurrency**: Single request per execution
- **Response Limit**: 4KB

## Limitations

- Response size limited to 4KB
- No streaming support
- Single request per execution
- No cookie management
- No session persistence

## Security Considerations

- Validates URL format
- HTTPS support for encrypted communication
- Response size limits prevent DoS
- No credential storage (use environment variables)

## Future Enhancements

- Custom header support via JSON
- Response streaming for large files
- Cookie jar support
- Authentication helpers
- Retry logic with exponential backoff
- Request/response logging

## License

MIT License - see [LICENSE](../LICENSE) for details
