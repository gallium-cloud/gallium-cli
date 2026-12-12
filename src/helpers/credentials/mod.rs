mod file;
mod system;

use crate::helpers::config::KnownAccount;
use crate::task_common::error::{KeychainSnafu, TaskError};

use crate::helpers::async_util::blocking;
use serde::{Deserialize, Serialize};
use snafu::ResultExt;

#[derive(clap::Args, Copy, Clone)]
pub struct CredentialStoreArguments {
    /// Backing store to use for login credentials
    #[arg(
        long,
        value_enum,
        env = "GALLIUM_CLI_CREDENTIAL_STORE",
        default_value_t = CredentialStore::System
    )]
    pub credential_store: CredentialStore,

    /// Permit automatic fallback to file-backed credential store
    #[arg(
        long,
        env = "GALLIUM_CLI_PERMIT_CREDENTIAL_STORE_FILE_FALLBACK",
        action = clap::ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
        default_value_t = cfg!(target_os = "linux")
    )]
    pub permit_credential_store_file_fallback: bool,
}

#[derive(Serialize, Deserialize, clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CredentialStore {
    /// The operating system's credential store
    System,

    /// A file on disk
    File,
}

#[derive(Clone)]
pub struct CredentialKey {
    pub email: String,
    pub api_url: String,
}

impl CredentialKey {
    fn of(account: &KnownAccount) -> Self {
        Self {
            email: account.email.clone(),
            api_url: account.api_url().to_string(),
        }
    }
}

pub async fn get_refresh_token(account: &KnownAccount) -> Result<Option<String>, TaskError> {
    let Some(store) = account.credential_store else {
        return Ok(None);
    };
    let key = CredentialKey::of(account);
    blocking("read credential", move || match store {
        CredentialStore::System => system::get(&key).context(KeychainSnafu),
        CredentialStore::File => file::get(&key),
    })
    .await
}

pub async fn store_refresh_token(
    account: &mut KnownAccount,
    refresh_token: String,
    args: CredentialStoreArguments,
) -> Result<(), TaskError> {
    let key = CredentialKey::of(account);
    let store = blocking("store credential", move || match args.credential_store {
        CredentialStore::System => match system::set(&key, &refresh_token) {
            Ok(()) => Ok(CredentialStore::System),
            Err(e) => {
                if args.permit_credential_store_file_fallback {
                    eprintln!(
                        "WARN: System keychain unavailable, falling back to file storage: ({e})"
                    );
                    file::set(&key, refresh_token)?;
                    Ok(CredentialStore::File)
                } else {
                    Err(TaskError::Keychain { source: e })
                }
            }
        },
        CredentialStore::File => {
            file::set(&key, refresh_token)?;
            Ok(CredentialStore::File)
        }
    })
    .await?;
    account.credential_store = Some(store);
    Ok(())
}

pub async fn delete_refresh_token(account: &KnownAccount) -> Result<(), TaskError> {
    let Some(store) = account.credential_store else {
        return Ok(());
    };
    let key = CredentialKey::of(account);
    blocking("delete credential", move || match store {
        CredentialStore::System => system::delete(&key).context(KeychainSnafu),
        CredentialStore::File => file::delete(&key),
    })
    .await
}
