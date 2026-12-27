use crate::task_common::error::{FilesystemSnafu, StdinSnafu, TaskError};
use snafu::ResultExt;
use std::path::PathBuf;
use tokio::io::AsyncReadExt;

#[derive(clap::Args)]
#[group(id = "source", multiple = false)]
pub struct FileArg {
    /// Read from a file on disk
    #[arg(long, short = 'f', value_name = "PATH", alias = "file")]
    from_file: Option<PathBuf>,
    /// Read file content from stdin
    #[arg(long)]
    from_stdin: bool,
}

impl FileArg {
    pub const FROM_FILE: &str = "from_file";
    pub const FROM_STDIN: &str = "from_stdin";

    pub fn required() -> clap::ArgGroup {
        Self::required_with([])
    }

    pub fn required_with<const N: usize>(others: [&'static str; N]) -> clap::ArgGroup {
        clap::ArgGroup::new("required_source")
            .required(true)
            .multiple(false)
            .args(others)
            .args([Self::FROM_FILE, Self::FROM_STDIN])
    }

    pub fn help(text: &'static str) -> impl FnOnce(clap::Arg) -> clap::Arg {
        move |arg| arg.help(text)
    }

    pub fn is_given(&self) -> bool {
        self.from_file.is_some() || self.from_stdin
    }

    pub fn name(&self) -> String {
        match &self.from_file {
            Some(path) => path.display().to_string(),
            None => "<stdin>".to_string(),
        }
    }

    pub async fn read(&self) -> Result<Option<Vec<u8>>, TaskError> {
        if let Some(path) = &self.from_file {
            let contents = tokio::fs::read(path)
                .await
                .context(FilesystemSnafu { op: "read", path })?;
            return Ok(Some(contents));
        }
        if self.from_stdin {
            let mut contents = Vec::new();
            tokio::io::stdin()
                .read_to_end(&mut contents)
                .await
                .context(StdinSnafu)?;
            return Ok(Some(contents));
        }
        Ok(None)
    }

    pub async fn read_text(&self) -> Result<Option<String>, TaskError> {
        if let Some(path) = &self.from_file {
            let contents = tokio::fs::read_to_string(path)
                .await
                .context(FilesystemSnafu { op: "read", path })?;
            return Ok(Some(contents));
        }
        if self.from_stdin {
            let mut contents = String::new();
            tokio::io::stdin()
                .read_to_string(&mut contents)
                .await
                .context(StdinSnafu)?;
            return Ok(Some(contents));
        }
        Ok(None)
    }
}
