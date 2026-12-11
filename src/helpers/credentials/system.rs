use crate::helpers::credentials::CredentialKey;
use keyring::{Entry, Error};

const SERVICE: &str = "gallium-cli";

fn entry(key: &CredentialKey) -> Result<Entry, Error> {
    if let Err(e) = Entry::store_status() {
        return Err(Error::NoStorageAccess(e.to_string().into()));
    }
    Entry::new(SERVICE, &format!("{} {}", key.email, key.api_url))
}

pub fn get(key: &CredentialKey) -> Result<Option<String>, Error> {
    match entry(key)?.get_password() {
        Ok(refresh_token) => Ok(Some(refresh_token)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn set(key: &CredentialKey, refresh_token: &str) -> Result<(), Error> {
    entry(key)?.set_password(refresh_token)
}

pub fn delete(key: &CredentialKey) -> Result<(), Error> {
    match entry(key)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(e),
    }
}
