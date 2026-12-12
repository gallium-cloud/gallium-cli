mod known_account;

use crate::task_common::error::{ConfigIoSnafu, ConfigSerdeSnafu, TaskError};
use atomic_write_file::AtomicWriteFile;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use snafu::ResultExt;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::helpers::async_util::blocking;
pub use known_account::{DEFAULT_API_URL, DEFAULT_CONSOLE_URL, KnownAccount};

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
        Self::load_from(&config_file_path()?).await
    }

    pub async fn load_from(config_file_path: &Path) -> Result<Option<Config>, TaskError> {
        if !tokio::fs::try_exists(config_file_path)
            .await
            .context(ConfigIoSnafu)?
        {
            return Ok(None);
        }

        let config_file_bytes = tokio::fs::read(config_file_path)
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
    ) -> Result<(KnownAccount, String), TaskError> {
        if self.accounts.is_empty() {
            return Err(TaskError::NotLoggedIn);
        }

        let org_slug = if let Some(requested_org) = requested_org {
            requested_org
        } else if let Some(active_org) = &self.active_org {
            active_org.as_str()
        } else {
            return Err(TaskError::NoActiveOrg {
                known_orgs: self.known_orgs(),
            });
        };

        for account in &self.accounts {
            if account.known_orgs.contains(org_slug) {
                return Ok((account.clone(), org_slug.to_string()));
            }
        }

        Err(TaskError::UnknownOrg {
            org_slug: org_slug.to_string(),
            known_orgs: self.known_orgs(),
        })
    }

    fn known_orgs(&self) -> Vec<String> {
        let known_orgs: BTreeSet<&String> = self
            .accounts
            .iter()
            .flat_map(|account| &account.known_orgs)
            .collect();
        known_orgs.into_iter().cloned().collect()
    }

    pub fn matching_account(&self, account: &KnownAccount) -> Option<&KnownAccount> {
        self.accounts
            .iter()
            .find(|existing| account.matches(existing))
    }

    pub fn update_known_account(&mut self, new: KnownAccount) {
        match self
            .accounts
            .iter_mut()
            .find(|existing| new.matches(existing))
        {
            Some(existing) => *existing = new,
            None => self.accounts.push(new),
        }
    }

    pub fn update_known_orgs(
        &mut self,
        account: &KnownAccount,
        known_orgs: BTreeSet<String>,
    ) -> bool {
        match self
            .accounts
            .iter_mut()
            .find(|existing| account.matches(existing))
        {
            Some(existing) if existing.known_orgs != known_orgs => {
                existing.known_orgs = known_orgs;
                true
            }
            _ => false,
        }
    }

    pub fn remove_known_account(&mut self, account: &KnownAccount) {
        self.accounts.retain(|existing| !account.matches(existing));
        if let Some(active_org) = &self.active_org
            && !self
                .accounts
                .iter()
                .any(|existing| existing.known_orgs.contains(active_org))
        {
            self.active_org = None;
        }
    }

    pub fn set_active_org(&mut self, org_slug: String) {
        self.active_org = Some(org_slug);
    }

    pub async fn save(&self) -> Result<(), TaskError> {
        self.save_to(config_file_path()?).await
    }

    pub async fn save_to(&self, config_file_path: PathBuf) -> Result<(), TaskError> {
        if let Some(config_dir) = config_file_path.parent() {
            tokio::fs::create_dir_all(config_dir)
                .await
                .whatever_context::<_, TaskError>("create config dir")?;
        }

        let mut config_bytes = serde_json::to_vec_pretty(self).context(ConfigSerdeSnafu)?;
        config_bytes.push(b'\n');
        blocking("write_config", move || {
            let mut f = AtomicWriteFile::open(&config_file_path).context(ConfigIoSnafu)?;
            f.write_all(config_bytes.as_slice())
                .context(ConfigIoSnafu)?;
            f.commit().context(ConfigIoSnafu)?;
            Ok(())
        })
        .await?;
        Ok(())
    }
}

pub fn config_dir() -> Result<PathBuf, TaskError> {
    ProjectDirs::from("com.galliumcloud", "Gallium Cloud Inc", "gallium-cli")
        .map(|dirs| dirs.config_dir().to_path_buf())
        .ok_or(TaskError::InvalidState {
            reason: "couldn't build config dir",
        })
}

fn config_file_path() -> Result<PathBuf, TaskError> {
    Ok(config_dir()?.join(CONFIG_FILE))
}
