use crate::helpers::async_util::blocking;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::OutputArgs;
use crate::task_common::error::{SecretValueRequiredSnafu, TaskError, UserInputInvalidSnafu};
use snafu::{ResultExt, ensure};
use std::io::IsTerminal;

pub async fn read_secret(
    source: &FileArg,
    question: String,
    output: &OutputArgs,
) -> Result<String, TaskError> {
    match source.read_text().await? {
        Some(text) => Ok(trim_final_line_ending(text)),
        None => prompt(question, output).await,
    }
}

async fn prompt(question: String, output: &OutputArgs) -> Result<String, TaskError> {
    ensure!(
        !output.is_json() && std::io::stdin().is_terminal(),
        SecretValueRequiredSnafu
    );
    blocking("read secret", move || {
        dialoguer::Password::new()
            .with_prompt(question)
            .interact()
            .context(UserInputInvalidSnafu { field: "value" })
    })
    .await
}

fn trim_final_line_ending(mut text: String) -> String {
    if text.ends_with('\n') {
        text.pop();
        if text.ends_with('\r') {
            text.pop();
        }
    }
    text
}
