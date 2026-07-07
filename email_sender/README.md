# Email Sender

SMTP email client that sends emails using credentials stored in the system keyring. Accepts JSON configuration files for flexible email composition.

## Features

- SMTP client with TLS support
- Secure password retrieval from system keyring
- JSON-based email configuration
- Custom From and Reply-To headers
- Pretty debug output for troubleshooting
- Support for multiple SMTP servers

## Prerequisites

- **Rust**: Latest stable version
- **System Keyring**: KWallet or GNOME Keyring with saved passwords
- **SMTP Server**: Access to an SMTP server

## Installation

```bash
cargo build --release
```

## Configuration

### Save Email Password

First, save your email password to the system keyring:
```bash
cd ../email_account_saver
cargo run your@email.com
```

### Create Email Configuration

Create a JSON file (e.g., `mail_data.json`):

```json
{
  "sending_data": {
    "from": "your@email.com",
    "reply_to": "your@email.com",
    "to": "recipient@example.com",
    "subject": "Email Subject",
    "body": "Email body content here"
  },
  "smtp_server": {
    "address": "smtp.yourdomain.com:587",
    "credentials": {
      "email": "your@email.com"
    }
  }
}
```

## Usage

```bash
# Send email using configuration file
./target/release/email_sender mail_data.json

# Or using cargo
cargo run --release mail_data.json
```

## JSON Configuration Schema

### sending_data

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `from` | string | Yes | Sender email address |
| `reply_to` | string | Yes | Reply-to email address |
| `to` | string | Yes | Recipient email address |
| `subject` | string | Yes | Email subject line |
| `body` | string | Yes | Email body content |

### smtp_server

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `address` | string | Yes | SMTP server and port (e.g., `smtp.gmail.com:587`) |
| `credentials.email` | string | Yes | Email address for SMTP authentication |

**Note**: Password is retrieved from system keyring using `credentials.email` as the account name.

## Examples

### Send via Gmail

```json
{
  "sending_data": {
    "from": "you@gmail.com",
    "reply_to": "you@gmail.com",
    "to": "recipient@example.com",
    "subject": "Hello from Naoko",
    "body": "This is a test email sent via Gmail SMTP"
  },
  "smtp_server": {
    "address": "smtp.gmail.com:587",
    "credentials": {
      "email": "you@gmail.com"
    }
  }
}
```

**Note**: Gmail requires App Passwords if 2FA is enabled. Generate one at: https://myaccount.google.com/apppasswords

### Send via ProtonMail Bridge

```json
{
  "sending_data": {
    "from": "you@protonmail.com",
    "reply_to": "you@protonmail.com",
    "to": "recipient@example.com",
    "subject": "Secure Email",
    "body": "Sent via ProtonMail Bridge"
  },
  "smtp_server": {
    "address": "127.0.0.1:1025",
    "credentials": {
      "email": "you@protonmail.com"
    }
  }
}
```

### Send via Custom Server

```json
{
  "sending_data": {
    "from": "admin@company.com",
    "reply_to": "noreply@company.com",
    "to": "customer@example.com",
    "subject": "Account Notification",
    "body": "Your account has been updated."
  },
  "smtp_server": {
    "address": "mail.company.com:587",
    "credentials": {
      "email": "admin@company.com"
    }
  }
}
```

## How It Works

1. **Load Configuration**: Reads JSON file with email details
2. **Retrieve Password**: Fetches password from system keyring
3. **Build Email**: Constructs email with headers and body
4. **Connect to SMTP**: Establishes TLS connection to server
5. **Authenticate**: Logs in with credentials
6. **Send**: Transmits email
7. **Confirm**: Outputs success message

## SMTP Ports

| Port | Type | Description |
|------|------|-------------|
| 25 | Plain | Standard SMTP (usually blocked by ISPs) |
| 465 | SSL | SMTP over SSL (deprecated but still used) |
| 587 | TLS | SMTP with STARTTLS (recommended) |

**Recommended**: Use port 587 with STARTTLS for security.

## Dependencies

- `serde`: Serialization framework
- `serde_json`: JSON parsing
- `lettre`: SMTP client library
- `anyhow`: Error handling
- `keyring`: System keyring access

## Error Handling

### Password Not Found
```
Error: Password not found in keyring for: your@email.com
Solution: Run email_account_saver first
```

### SMTP Connection Failed
```
Error: Could not connect to SMTP server
Solution: Check server address and port, verify firewall rules
```

### Authentication Failed
```
Error: SMTP authentication failed
Solution: Verify password in keyring is correct, check SMTP credentials
```

### Invalid JSON
```
Error: Failed to parse JSON configuration
Solution: Validate JSON syntax using jsonlint or similar tool
```

## Testing SMTP Connection

```bash
# Test SMTP connection manually
openssl s_client -starttls smtp -connect smtp.gmail.com:587
```

## Security Features

- Passwords stored in system keyring (never in JSON files)
- TLS encryption for SMTP transmission
- No plaintext credentials in configuration files
- Memory-safe implementation (Rust)

## Advanced Usage

### Multiple Recipients

To send to multiple recipients, modify the code or create wrapper scripts:

```bash
#!/bin/bash
for recipient in alice@example.com bob@example.com charlie@example.com; do
  jq --arg to "$recipient" '.sending_data.to = $to' template.json > mail.json
  ./target/release/email_sender mail.json
done
```

### HTML Emails

The current implementation sends plain text. To support HTML, modify `src/main.rs` to use:

```rust
Message::builder()
    .from(...)
    .to(...)
    .subject(...)
    .singlepart(SinglePart::html(body))
```

### Attachments

Extend the JSON schema and code to support attachments using `lettre`'s multipart API.

## Troubleshooting

### Gmail "Less secure app" errors
- Enable 2FA on your Google Account
- Generate an App Password at: https://myaccount.google.com/apppasswords
- Use App Password instead of regular password

### Firewall blocking SMTP
```bash
# Test if port is reachable
telnet smtp.gmail.com 587
nc -zv smtp.gmail.com 587
```

### Rate limiting
- Some providers limit emails per hour/day
- Implement delays between sends if needed

### Keyring locked
- Ensure desktop session has unlocked the keyring
- KWallet and GNOME Keyring unlock automatically on login

## Integration with Naoko

This tool is designed to be called by Naoko Core when:
- Sending notifications via email
- Responding to email triggers
- Automated email workflows

Example integration:
```bash
# Naoko generates mail_data.json dynamically
./email_sender /tmp/naoko_mail_$$.json
```

## License

MIT License - see [LICENSE](../LICENSE) for details
