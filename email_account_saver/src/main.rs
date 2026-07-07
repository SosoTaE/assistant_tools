use keyring::Entry;
use inquire::Password;

fn add_account(email: &str, password: &str) -> anyhow::Result<()> {
    let entry = Entry::new("naoko-nexus", email)?;
    entry.set_password(password)?;
    println!("✅ Secured password for {} in KWallet", email);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        panic!("Usage: ./add_account <email>");
    }

    let email = &args[1];

    // Securely prompt for the password so it doesn't stay in shell history
    let password = Password::new(&format!("Enter password for {}:", email))
        .without_confirmation()
        .prompt()
        .expect("Failed to read password");

    add_account(email, &password).unwrap();
}