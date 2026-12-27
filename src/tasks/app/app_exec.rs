use crate::args::GlobalArguments;
use crate::helpers::engine::app_engine;
use crate::helpers::output::OutputArgs;
use crate::task_common::error::{
    ExecConnectSnafu, ExecFailedSnafu, ExecOutputSnafu, ExecSessionSnafu, TaskError, TerminalSnafu,
};
use futures_util::{SinkExt, StreamExt};
use gallium_api_client::apis::applications_api;
use gallium_api_client::models::ExecRequest;
use serde::Deserialize;
use snafu::ResultExt;
use std::io::{IsTerminal, Read};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

const END_OF_TRANSMISSION: u8 = 0x04;
const INPUT_CHUNK_BYTES: usize = 4096;

#[derive(clap::Args)]
pub(crate) struct ExecArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Name of the container
    container: String,
    /// Command to run, with its arguments
    #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
    command: Vec<String>,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
}

#[derive(Deserialize)]
struct ErrorFrame {
    error: ErrorBody,
}

#[derive(Deserialize)]
struct ErrorBody {
    message: String,
}

pub(crate) async fn exec(
    global_args: &GlobalArguments,
    args: ExecArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &OutputArgs::text(),
    )
    .await?;
    let session = applications_api::open_container_exec(
        api_client.config(),
        crate::api::path_param(&engine)?,
        crate::api::path_param(&args.name)?,
        crate::api::path_param(&args.container)?,
        ExecRequest::new(args.command),
    )
    .await?;
    let (socket, _) = tokio_tungstenite::connect_async(&session.ws_url)
        .await
        .context(ExecConnectSnafu)?;

    let _raw_mode = RawMode::enable_on_a_terminal()?;
    let (mut to_container, mut from_container) = socket.split();
    let mut input = Some(read_stdin());
    let mut stdout = tokio::io::stdout();
    loop {
        tokio::select! {
            chunk = next_chunk(&mut input) => {
                let bytes = match chunk {
                    Some(bytes) => bytes,
                    None => {
                        input = None;
                        vec![END_OF_TRANSMISSION]
                    }
                };
                if to_container.send(Message::binary(bytes)).await.is_err() {
                    input = None;
                }
            }
            message = from_container.next() => match message {
                Some(Ok(Message::Binary(bytes))) => {
                    stdout.write_all(&bytes).await.context(ExecOutputSnafu)?;
                    stdout.flush().await.context(ExecOutputSnafu)?;
                }
                Some(Ok(Message::Text(text))) => {
                    if let Ok(frame) = serde_json::from_str::<ErrorFrame>(text.as_str()) {
                        return ExecFailedSnafu { message: frame.error.message }.fail();
                    }
                }
                Some(Ok(Message::Close(_))) | None => return Ok(()),
                Some(Ok(_)) => {}
                Some(Err(source)) => return Err(source).context(ExecSessionSnafu),
            },
        }
    }
}

async fn next_chunk(input: &mut Option<mpsc::Receiver<Vec<u8>>>) -> Option<Vec<u8>> {
    match input {
        Some(input) => input.recv().await,
        None => std::future::pending().await,
    }
}

fn read_stdin() -> mpsc::Receiver<Vec<u8>> {
    let (sender, receiver) = mpsc::channel(16);
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buffer = [0; INPUT_CHUNK_BYTES];
        while let Ok(read) = stdin.read(&mut buffer) {
            if read == 0 || sender.blocking_send(buffer[..read].to_vec()).is_err() {
                break;
            }
        }
    });
    receiver
}

struct RawMode;

impl RawMode {
    fn enable_on_a_terminal() -> Result<Option<Self>, TaskError> {
        if !std::io::stdin().is_terminal() {
            return Ok(None);
        }
        crossterm::terminal::enable_raw_mode().context(TerminalSnafu)?;
        Ok(Some(Self))
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = crossterm::terminal::disable_raw_mode();
    }
}
