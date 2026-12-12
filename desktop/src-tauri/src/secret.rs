//! The online translation API key lives in the operating system's credential
//! store (Windows Credential Manager, macOS Keychain, Secret Service on Linux)
//! instead of the webview's localStorage, which is a plain file on disk.

const SERVICE: &str = "com.cybergah.werger";
const ACCOUNT: &str = "online-api-key";

fn entry(account: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICE, account).map_err(|e| format!("Credential store: {e}"))
}

fn get(account: &str) -> Result<String, String> {
    match entry(account)?.get_password() {
        Ok(key) => Ok(key),
        Err(keyring::Error::NoEntry) => Ok(String::new()),
        Err(e) => Err(format!("Credential store: {e}")),
    }
}

fn set(account: &str, key: &str) -> Result<(), String> {
    let key = key.trim();
    let entry = entry(account)?;
    if key.is_empty() {
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("Credential store: {e}")),
        }
    } else {
        entry
            .set_password(key)
            .map_err(|e| format!("Credential store: {e}"))
    }
}

/// Returns the saved key, or an empty string when none is saved.
#[tauri::command]
pub fn api_key_get() -> Result<String, String> {
    get(ACCOUNT)
}

/// Saves the key; an empty key removes the saved one.
#[tauri::command]
pub fn api_key_set(key: String) -> Result<(), String> {
    set(ACCOUNT, &key)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn key_round_trip_and_removal() {
        let account = "werger-test-key";
        set(account, "").unwrap();
        assert_eq!(get(account).unwrap(), "");
        set(account, "  secret-123 ").unwrap();
        assert_eq!(get(account).unwrap(), "secret-123");
        set(account, "").unwrap();
        assert_eq!(get(account).unwrap(), "");
    }
}
