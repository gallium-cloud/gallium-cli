use crate::task_common::error::{TaskError, TaskPanickedSnafu};
use snafu::ResultExt;

pub async fn blocking<T: Send + 'static>(
    task: &'static str,
    f: impl FnOnce() -> Result<T, TaskError> + Send + 'static,
) -> Result<T, TaskError> {
    tokio::task::spawn_blocking(f)
        .await
        .context(TaskPanickedSnafu { task })?
}
