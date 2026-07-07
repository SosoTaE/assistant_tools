# Email Account Saver

Interactive CLI tool for securely storing email account passwords in your system keyring (KWallet/GNOME Keyring) using the Linux Secret Service API.

## Features

- Hidden password input (no echo to terminal)
- Secure system keyring integration
- No shell history logging of passwords
- Support for multiple email accounts
- Cross-desktop compatibility (KDE, GNOME)
- User-friendly prompts

## Prerequisites

- **Rust**: Latest stable version
- **System Keyring**: KWallet (KDE) or GNOME Keyring
- **D-Bus**: For Secret Service communication
- **libsecret**: Secret Service implementation

### Install Dependencies (Arch Linux)

```bash
sudo pacman -S libsecret
```

### Install Dependencies (Ubuntu/Debian)

```bash
sudo apt install libsecret-1-dev
```

## Installation

```bash
cargo build --release
```

## Usage

```bash
# Save password for an email account
./target/release/email_account_saver your@email.com

# Or using cargo
cargo run --release your@email.com
```

### Interactive Session

```
Enter password for your@email.com: [hidden input]
Retype password: [hidden input]
Password saved successfully!
```

## How It Works

1. **User Input**: Prompts for email address via command-line argument
2. **Password Entry**: Asks for password twice (hidden input)
3. **Validation**: Ensures both passwords match
4. **Storage**: Saves to system keyring with service name "naoko_email"
5. **Confirmation**: Displays success message

## Storage Details

### Keyring Service Name
```
Service: naoko_email
Account: your@email.com
Password: [encrypted by keyring]
```

### Accessing Stored Passwords

Other Naoko tools (like `email_listener`, `email_sender`) retrieve passwords using:
```rust
use keyring::Entry;

let entry = Entry::new("naoko_email", "your@email.com")?;
let password = entry.get_password()?;
```

## Security Features

- **No File Storage**: Passwords never written to disk by this tool
- **Encrypted Storage**: System keyring handles encryption
- **No History**: Hidden input prevents shell history logging
- **Memory Safety**: Rust prevents memory leaks
- **Validation**: Confirms password before saving

## Supported Keyrings

- **KWallet**: KDE Plasma desktop
- **GNOME Keyring**: GNOME desktop
- **Any Secret Service**: Compatible implementation

## Examples

### Save Single Account
```bash
./target/release/email_account_saver work@company.com
```

### Save Multiple Accounts
```bash
./target/release/email_account_saver personal@gmail.com
./target/release/email_account_saver work@company.com
./target/release/email_account_saver admin@domain.com
```

## Error Handling

### Passwords Don't Match
```
Error: Passwords do not match. Please try again.
```

### Keyring Not Available
```
Error: Could not access system keyring. Ensure D-Bus and Secret Service are running.
```

### Invalid Email Format
```
Error: No email address provided
Usage: email_account_saver <email>
```

## Viewing Stored Passwords

### KWallet (KDE)
```bash
kwalletmanager5
# Navigate to: naoko_email → Passwords
```

### GNOME Keyring
```bash
seahorse
# Navigate to: Login → Passwords → naoko_email
```

### CLI (using secret-tool)
```bash
secret-tool lookup service naoko_email account your@email.com
```

## Removing Passwords

### Using secret-tool
```bash
secret-tool clear service naoko_email account your@email.com
```

### Using keyring GUIs
Use KWallet Manager or Seahorse to delete entries manually.

## Dependencies

- `keyring`: System keyring integration with Secret Service backend
- `inquire`: Interactive password prompts
- `anyhow`: Error handling

## Troubleshooting

### Secret Service not running
```bash
# Check D-Bus status
systemctl --user status dbus

# Start GNOME Keyring (if using GNOME)
gnome-keyring-daemon --start --components=secrets

# KWallet is auto-started by KDE
```

### Permission issues
- Ensure your user session has a keyring unlocked
- Desktop environment should handle this automatically

### Build errors
- Install `libsecret` development files
- Check Rust toolchain is up to date: `rustup update`

## Integration with Other Tools

This tool is designed to work with:
- `email_listener`: Retrieves passwords to connect to IMAP
- `email_sender`: Retrieves passwords for SMTP authentication

All tools use the same service name (`naoko_email`) for consistency.

## License

MIT License - see [LICENSE](../LICENSE) for details
