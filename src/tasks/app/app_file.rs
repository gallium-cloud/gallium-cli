use crate::args::GlobalArguments;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::encrypt::encrypt_for_engine;
use crate::helpers::engine::app_engine;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::{OutputArgs, render_result};
use crate::task_common::error::{
    FileNotDeclaredSnafu, FileTooLargeSnafu, RequiredParameterMissingSnafu, TaskError,
};
use digest_utils::sha256;
use gallium_api_client::apis::{applications_api, configuration_api};
use gallium_api_client::models::PutFileRequest;
use snafu::{OptionExt, ensure};

const MAX_FILE_BYTES: usize = 1024 * 1024;

#[derive(clap::Args)]
#[command(group(FileArg::required()))]
#[command(mut_arg(
    FileArg::FROM_FILE,
    FileArg::help("File on disk containing new file content")
))]
#[command(mut_arg(
    FileArg::FROM_STDIN,
    FileArg::help("Read new file contents from stdin")
))]
pub(crate) struct SetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Key of the file in the AppSpec
    key: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    source: FileArg,
    #[command(flatten)]
    output: OutputArgs,
}

pub(crate) async fn set(
    global_args: &GlobalArguments,
    args: SetArguments,
) -> Result<(), TaskError> {
    let contents = args
        .source
        .read()
        .await?
        .context(RequiredParameterMissingSnafu {
            reason: "--from-file or --from-stdin",
        })?;
    ensure!(contents.len() <= MAX_FILE_BYTES, FileTooLargeSnafu {});
    let sha256 = content_hash(&contents);

    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let engine_param = crate::api::path_param(&engine)?;
    let app_name = crate::api::path_param(&args.name)?;
    let key = crate::api::path_param(&args.key)?;

    let app =
        applications_api::get_application(api_client.config(), engine_param, app_name).await?;
    let file = app
        .configuration
        .files
        .get(key)
        .context(FileNotDeclaredSnafu {
            name: app_name,
            key,
        })?;
    let unchanged = format!("{engine}/{app_name}: File '{key}' already present on engine");
    if file.sha256.as_deref() == Some(sha256.as_str()) {
        return render_result(&serde_json::Value::Null, &unchanged, &args.output);
    }

    let encrypted = encrypt_for_engine(&api_client, &engine, &contents).await?;
    let request = PutFileRequest {
        key_id: encrypted.key_id,
        encrypted_payload_base64: encrypted.encrypted_payload_base64,
        sha256: Some(sha256),
    };
    let response =
        configuration_api::put_file(api_client.config(), engine_param, app_name, key, request)
            .await?;
    let Some(response) = response else {
        return render_result(&serde_json::Value::Null, &unchanged, &args.output);
    };
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!("{engine}/{app_name}: File '{key}' uploaded"),
        &args.output,
    )
}

fn content_hash(contents: &[u8]) -> String {
    sha256(contents).to_prefixed_hex()
}
