use crate::helpers::config::config_dir;
use crate::helpers::credentials::CredentialKey;
use crate::task_common::error::{CredentialsIoSnafu, CredentialsSerdeSnafu, TaskError};
use atomic_write_file::AtomicWriteFile;
use serde::{Deserialize, Serialize};
use snafu::ResultExt;
use std::io::Write;
use std::path::PathBuf;

const VERSION: u32 = 1;
const CREDENTIALS_FILE: &str = "credentials.json";

#[derive(Serialize, Deserialize)]
struct CredentialsFile {
    version: u32,
    credentials: Vec<StoredCredential>,
}

#[derive(Serialize, Deserialize)]
struct StoredCredential {
    email: String,
    api_url: String,
    refresh_token: String,
}

impl StoredCredential {
    fn matches(&self, key: &CredentialKey) -> bool {
        self.email == key.email && self.api_url == key.api_url
    }
}

pub fn get(key: &CredentialKey) -> Result<Option<String>, TaskError> {
    Ok(read()?
        .credentials
        .into_iter()
        .find(|credential| credential.matches(key))
        .map(|credential| credential.refresh_token))
}

pub fn set(key: &CredentialKey, refresh_token: String) -> Result<(), TaskError> {
    let mut file = read()?;
    file.credentials
        .retain(|credential| !credential.matches(key));
    file.credentials.push(StoredCredential {
        email: key.email.clone(),
        api_url: key.api_url.clone(),
        refresh_token,
    });
    write(&file)
}

pub fn delete(key: &CredentialKey) -> Result<(), TaskError> {
    let mut file = read()?;
    let stored = file.credentials.len();
    file.credentials
        .retain(|credential| !credential.matches(key));
    if file.credentials.len() != stored {
        write(&file)?;
    }
    Ok(())
}

pub fn path() -> Result<PathBuf, TaskError> {
    Ok(config_dir()?.join(CREDENTIALS_FILE))
}

fn read() -> Result<CredentialsFile, TaskError> {
    let bytes = match std::fs::read(path()?) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(CredentialsFile {
                version: VERSION,
                credentials: vec![],
            });
        }
        Err(e) => return Err(e).context(CredentialsIoSnafu),
    };
    let file = serde_json::from_slice::<CredentialsFile>(&bytes).context(CredentialsSerdeSnafu)?;
    if file.version != VERSION {
        return Err(TaskError::Configuration {
            description: format!("Unrecognised credentials file version: {}", file.version),
        });
    }
    Ok(file)
}

fn write(file: &CredentialsFile) -> Result<(), TaskError> {
    let path = path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).context(CredentialsIoSnafu)?;
    }
    let mut bytes = serde_json::to_vec_pretty(file).context(CredentialsSerdeSnafu)?;
    bytes.push(b'\n');

    let mut options = AtomicWriteFile::options();
    #[cfg(unix)]
    {
        use atomic_write_file::unix::OpenOptionsExt as _;
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600).preserve_mode(false);
    }
    let mut output = options.open(&path).context(CredentialsIoSnafu)?;
    output.write_all(&bytes).context(CredentialsIoSnafu)?;
    output.commit().context(CredentialsIoSnafu)
}
