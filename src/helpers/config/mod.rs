mod known_account;

use crate::task_common::error::{ConfigIoSnafu, ConfigSerdeSnafu, TaskError};
use atomic_write_file::AtomicWriteFile;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use snafu::ResultExt;
use std::io::Write;
use std::path::PathBuf;

pub use known_account::KnownAccount;

const VERSION: u32 = 1;
const CONFIG_FILE: &str = "config.json";

#[derive(Deserialize, Serialize)]
pub struct Config {
    version: u32,
    accounts: Vec<KnownAccount>,
    active_org: Option<String>,
}

impl Config {
    pub async fn load() -> Result<Option<Config>, TaskError> {
        let config_file_path = config_dir().await?.join(CONFIG_FILE);
        if !tokio::fs::try_exists(&config_file_path)
            .await
            .context(ConfigIoSnafu)?
        {
            return Ok(None);
        }

        let config_file_bytes = tokio::fs::read(&config_file_path)
            .await
            .context(ConfigIoSnafu)?;
        let config =
            serde_json::from_slice::<Self>(&config_file_bytes).context(ConfigSerdeSnafu)?;
        if config.version != VERSION {
            return Err(TaskError::Configuration {
                description: format!(
                    "Unrecognised configuration file version: {}",
                    config.version
                ),
            });
        }
        Ok(Some(config))
    }

    pub async fn load_or_empty() -> Result<Config, TaskError> {
        if let Some(config) = Self::load().await? {
            Ok(config)
        } else {
            Ok(Config {
                version: 1,
                accounts: vec![],
                active_org: None,
            })
        }
    }

    pub fn find_known_account(
        &self,
        requested_org: Option<&str>,
    ) -> Option<(KnownAccount, String)> {
        let org_slug = if let Some(requested_org) = requested_org {
            requested_org
        } else if let Some(active_org) = &self.active_org {
            active_org.as_str()
        } else {
            return None;
        };

        for account in &self.accounts {
            if account.known_orgs.contains(org_slug) {
                return Some((account.clone(), org_slug.to_string()));
            }
        }

        None
    }

    pub async fn update_known_account(&mut self, new: KnownAccount) -> Result<(), TaskError> {
        let config_file_path = config_dir().await?.join(CONFIG_FILE);

        let mut new_account_list = vec![];
        for existing in &self.accounts {
            if new.matches(existing) {
                //TODO: check if known orgs match orgs from login response, and short circuit if so
            } else {
                new_account_list.push(existing.clone());
            }
        }

        new_account_list.push(new);

        self.accounts = new_account_list;

        let mut config_bytes = serde_json::to_vec_pretty(self).context(ConfigSerdeSnafu)?;
        config_bytes.push(b'\n');
        tokio::task::spawn_blocking(move || {
            let mut f = AtomicWriteFile::open(&config_file_path)?;
            f.write_all(config_bytes.as_slice())?;
            f.commit()?;
            Ok(())
        })
        .await
        .whatever_context::<_, TaskError>("update_known_account spawn_blocking")?
        .context(ConfigIoSnafu)?;
        Ok(())
    }
}

async fn config_dir() -> Result<PathBuf, TaskError> {
    let config_dir = ProjectDirs::from("com.galliumcloud", "Gallium Cloud Inc", "gallium-cli")
        .map(|dirs| dirs.config_dir().to_path_buf())
        .ok_or(TaskError::InvalidState {
            reason: "couldn't build config dir",
        })?;

    tokio::fs::create_dir_all(&config_dir)
        .await
        .whatever_context::<_, TaskError>("create config dir")?;

    Ok(config_dir)
}
