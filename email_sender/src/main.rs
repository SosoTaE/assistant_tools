use std::fs;
use lettre::{
    transport::smtp::authentication::Credentials,
    Message, SmtpTransport, Transport,
};
use std::env;
use serde::{Deserialize};
use keyring::Entry;

#[derive(Debug, Deserialize)]
struct Data {
    name: String,
    address: String,
}
#[derive(Debug, Deserialize)]
struct EmailSenderUserCredential {
    email: String,
}

#[derive(Debug, Deserialize)]
struct SmtpServerData {
    address: String,
    credentials: EmailSenderUserCredential
}

#[derive(Debug, Deserialize)]
struct Email {
    sending_data: EmailData,
    smtp_server: SmtpServerData
}

#[derive(Debug, Deserialize)]
struct EmailData {
    from: Data,
    reply_to: Data,
    to: String,
    subject: String,
    body: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        return Err("It is required to set json file path".into());
    }

    let json_file_path = std::path::Path::new(args[1].as_str());

    let json_string = fs::read_to_string(&json_file_path)?;

    let email_data = serde_json::from_str::<Email>(&json_string)?;


    println!("email_data: {:?}", email_data);

    // 1. Build the email message
    let email = Message::builder()
        .from(format!("{} <{}>", email_data.sending_data.from.name, email_data.sending_data.from.address).parse()?)
        .reply_to(format!("{} <{}>", email_data.sending_data.reply_to.name, email_data.sending_data.reply_to.address).parse()?)
        .to(email_data.sending_data.to.parse()?)
        .subject(email_data.sending_data.subject)
        .body(String::from(email_data.sending_data.body))?;


    let entry = Entry::new("naoko-nexus", email_data.smtp_server.credentials.email.as_str())?;

    let _secure_password = entry.get_password()?;

    match entry.get_password() {
        Ok(_) => println!("✅ Password found in vault!"),
        Err(e) => println!("❌ Not found: {}", e),
    }

    let mailer = SmtpTransport::relay(email_data.smtp_server.address.as_str())?
        .credentials(Credentials::new(
            email_data.smtp_server.credentials.email.to_owned(),
            _secure_password.to_owned()
        ))
        .build();

    // 3. Send the email
    mailer.send(&email)?;

    println!("Email sent successfully!");
    Ok(())
}