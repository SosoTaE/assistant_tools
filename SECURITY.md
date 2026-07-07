# Security Policy

## Supported Versions

Currently, all modules are in version 0.1.0. Security updates will be applied to the latest version.

| Module | Version | Supported |
|--------|---------|-----------|
| All modules | 0.1.x | :white_check_mark: |

## Security Considerations

### Credential Management

#### System Keyring (KWallet/GNOME Keyring)
The following modules store credentials in the system keyring using the Linux Secret Service API:

- **email_account_saver**: Stores email passwords
- **email_sender**: Retrieves email passwords for SMTP
- **email_listener**: Retrieves email passwords for IMAP
- **password**: General-purpose password storage

**Security measures:**
- Passwords never stored in files or environment variables
- Encrypted at rest by the system keyring
- Requires desktop session authentication
- No shell history logging

**Best practices:**
- Ensure keyring is locked when system is unattended
- Use strong master password for keyring
- Regularly audit stored credentials using keyring GUI tools

#### API Keys (.env files)

The following modules require API keys in `.env` files:

- **audio_trigger**: `GEMINI_API_KEY`
- **play_audio**: `GEMINI_API_KEY`, `OPENAI_API_KEY`

**Security measures:**
- `.env` files excluded from version control via `.gitignore`
- `.env.example` files provided as templates
- API keys loaded only at runtime
- Never logged or transmitted except to authorized APIs

**Best practices:**
- Never commit `.env` files to version control
- Rotate API keys regularly
- Use separate API keys for development and production
- Monitor API usage for unauthorized access
- Set usage quotas where available

### Code Execution Sandbox (automorphic)

The **automorphic** module executes arbitrary code in Docker containers.

**Security measures:**
- Isolated Docker containers (no shared volumes)
- Memory limit: 256MB
- CPU limit: 1.0 core
- 10-second timeout protection
- Container auto-removal after execution
- Optional network isolation (commented out by default)

**Security concerns:**
- Code execution is inherently risky
- Docker daemon access required
- Input validation is minimal

**Best practices:**
- Only run code from trusted sources
- Enable network isolation: Uncomment `--network=none` in `main.go`
- Review code before execution
- Monitor Docker container creation
- Implement additional input validation for production use
- Consider adding allowlist/blocklist for dangerous operations

### Email Processing (email_listener)

**Potential risks:**
- Processes external email content
- Sends email data to webhook endpoint
- Stores message IDs in SQLite database

**Security measures:**
- Only extracts text/plain and text/html content
- Message IDs stored (no email bodies)
- Webhook endpoint hardcoded to localhost
- IMAP connection over TLS (port 993)

**Best practices:**
- Sanitize email content before processing
- Validate webhook endpoint is trusted
- Monitor database growth
- Use spam filtering on email server
- Implement rate limiting for webhook calls

### File System Operations (os_operation)

**Potential risks:**
- Read/write/delete file operations
- Pattern-based file search

**Security measures:**
- 4KB read limit per file
- No recursive directory deletion
- Standard library path handling
- Respects file system permissions

**Best practices:**
- Validate input paths
- Never run with elevated privileges unless necessary
- Implement path allowlist for production use
- Log all file operations for auditing
- Validate file paths against directory traversal attacks

### HTTP Requests (web_fetcher)

**Potential risks:**
- Arbitrary HTTP requests
- Server-Side Request Forgery (SSRF)

**Security measures:**
- 4KB response size limit
- HTTPS support
- Error handling for connection failures

**Best practices:**
- Validate URLs before requests
- Implement URL allowlist for production
- Never trust response content without validation
- Set appropriate timeouts
- Monitor for unusual request patterns
- Validate SSL/TLS certificates

### Media Downloads (youtube_tiktok_media_downloader)

**Potential risks:**
- Downloads from external sources
- Executes yt-dlp binary

**Security concerns:**
- Downloaded content could be malicious
- yt-dlp execution via shell

**Best practices:**
- Only download from trusted sources
- Scan downloaded files with antivirus
- Keep yt-dlp updated
- Validate URLs before processing
- Implement download size limits
- Review downloaded content before execution

## Reporting a Vulnerability

If you discover a security vulnerability, please follow these steps:

1. **DO NOT** open a public issue
2. Email security details to: [your-security-email@domain.com]
3. Include:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if available)

### Response Timeline

- **Initial Response**: Within 48 hours
- **Status Update**: Within 7 days
- **Fix Target**: Within 30 days for critical issues

### What to Expect

- Acknowledgment of your report
- Regular updates on fix progress
- Credit in release notes (if desired)
- Notification when fix is released

## Security Best Practices for Users

### General Guidelines

1. **Keep Dependencies Updated**
   ```bash
   # Rust modules
   cargo update

   # Go modules
   go get -u ./...
   ```

2. **Review Configurations**
   - Never commit sensitive data
   - Use strong passwords/API keys
   - Enable 2FA where available
   - Rotate credentials regularly

3. **Monitor System Activity**
   - Review keyring contents periodically
   - Check Docker containers: `docker ps -a`
   - Monitor email database: `sqlite3 naoko_emails.db`
   - Review API usage dashboards

4. **Principle of Least Privilege**
   - Run tools with minimal permissions
   - Use dedicated service accounts where possible
   - Avoid running as root

5. **Network Security**
   - Use firewall rules to restrict access
   - Enable network isolation in automorphic
   - Use VPN for sensitive operations
   - Monitor outbound connections

### Production Deployment

For production use, consider these additional measures:

1. **Input Validation**
   - Implement strict JSON schema validation
   - Sanitize all external inputs
   - Validate file paths against traversal attacks

2. **Rate Limiting**
   - Limit API requests per minute/hour
   - Implement backoff strategies
   - Monitor for abuse patterns

3. **Logging & Monitoring**
   - Log all security-relevant events
   - Monitor for suspicious activity
   - Set up alerts for anomalies
   - Rotate logs regularly

4. **Secrets Management**
   - Use dedicated secrets management (e.g., Vault, AWS Secrets Manager)
   - Avoid local keyring for production
   - Implement key rotation policies

5. **Code Review**
   - Review all third-party code
   - Audit dependencies regularly
   - Use security scanning tools
   - Follow OWASP guidelines

## Known Security Considerations

### Hardcoded Values

The following hardcoded values exist in the codebase:

- **email_listener/main.go**: Email address and IMAP server
  - **Recommendation**: Move to configuration file or environment variables

- **Webhook URLs**: `http://localhost:8080/api/trigger`
  - **Recommendation**: Make configurable, validate endpoint

### Third-Party Dependencies

Critical dependencies to monitor:

- **Gemini API**: Google's API terms and data privacy
- **yt-dlp**: Keep updated for security patches
- **Docker**: Ensure daemon is secured and updated
- **Keyring libraries**: Follow system security updates

### Platform-Specific Risks

**Linux-Specific:**
- System keyring requires desktop session
- D-Bus security depends on system configuration
- Docker requires proper socket permissions

**Recommendations:**
- Keep system updated
- Follow distribution security advisories
- Configure D-Bus access policies

## Security Checklist for Deployment

Before deploying to production:

- [ ] All `.env` files excluded from version control
- [ ] API keys rotated and stored securely
- [ ] System keyring properly configured and locked
- [ ] Docker network isolation enabled in automorphic
- [ ] Input validation implemented for all modules
- [ ] Rate limiting configured for APIs
- [ ] Logging and monitoring in place
- [ ] File operation paths validated
- [ ] URL allowlists configured for web_fetcher
- [ ] Dependencies updated to latest secure versions
- [ ] Security audit completed
- [ ] Incident response plan documented

## Security Updates

Security updates will be announced in:
- GitHub Security Advisories
- Release notes
- SECURITY.md updates

Subscribe to repository notifications to stay informed.

## Additional Resources

- [OWASP Top 10](https://owasp.org/www-project-top-ten/)
- [CWE Top 25](https://cwe.mitre.org/top25/)
- [Rust Security Guidelines](https://anssi-fr.github.io/rust-guide/)
- [Go Security Best Practices](https://golang.org/doc/security/)
- [Docker Security](https://docs.docker.com/engine/security/)

## License

This security policy is part of the Naoko Tools project, licensed under the MIT License.

---

**Last Updated**: 2026-07-07
