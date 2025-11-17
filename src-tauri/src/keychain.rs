use keyring::Entry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credentials {
    pub auth_method: String, // "token" or "key"
    pub token: Option<String>,
    pub email: Option<String>,
    pub api_key: Option<String>,
}

const SERVICE_NAME: &str = "cf-manager";
const USERNAME: &str = "cloudflare";

/**
 * Save credentials to OS keychain
 */
pub fn save_credentials(creds: &Credentials) -> anyhow::Result<()> {
    let entry = Entry::new(SERVICE_NAME, USERNAME)?;
    let json = serde_json::to_string(creds)?;
    entry.set_password(&json)?;
    Ok(())
}

/**
 * Load credentials from OS keychain
 */
pub fn load_credentials() -> anyhow::Result<Option<Credentials>> {
    let entry = Entry::new(SERVICE_NAME, USERNAME)?;
    match entry.get_password() {
        Ok(json) => {
            let creds: Credentials = serde_json::from_str(&json)?;
            Ok(Some(creds))
        }
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(anyhow::anyhow!("Failed to load credentials: {}", e)),
    }
}

/**
 * Delete credentials from OS keychain
 */
pub fn delete_credentials() -> anyhow::Result<()> {
    let entry = Entry::new(SERVICE_NAME, USERNAME)?;
    match entry.delete_password() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()), // Already deleted
        Err(e) => Err(anyhow::anyhow!("Failed to delete credentials: {}", e)),
    }
}

