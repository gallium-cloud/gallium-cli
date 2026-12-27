// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::args::GlobalArguments;
use crate::helpers::engine::app_engine;
use crate::helpers::output::{Column, Format, OutputArgs, Report, Section, View};
use crate::task_common::error::TaskError;
use gallium_api_client::apis::applications_api;

#[derive(clap::Args)]
pub struct Args {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    output: OutputArgs,
}

static SECTION: Section = Section {
    name: None,
    title: None,
    view: View::Map {
        items: "/configuration/ingresses",
        key_header: "NAME",
        columns: &[
            Column {
                header: "PROTOCOL",
                pointer: "/rule/protocol",
                format: Format::Text,
            },
            Column {
                header: "HOSTNAME",
                pointer: "/rule/hostname",
                format: Format::Text,
            },
            Column {
                header: "PORT",
                pointer: "/rule/listenPort",
                format: Format::Text,
            },
            Column {
                header: "TLS",
                pointer: "/rule/tlsMode",
                format: Format::Text,
            },
            Column {
                header: "ALLOWED IPS",
                pointer: "/rule/access/ipAllowList",
                format: Format::List,
            },
            Column {
                header: "SET",
                pointer: "/set",
                format: Format::Boolean,
            },
            Column {
                header: "CHANGE",
                pointer: "/change",
                format: Format::Text,
            },
        ],
    },
};

pub async fn run(global_args: &GlobalArguments, args: Args) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let mut report = Report::new(&args.output);
    let response = applications_api::get_application(
        api_client.config(),
        crate::api::path_param(&engine)?,
        crate::api::path_param(&args.name)?,
    )
    .await?;
    report.add(&SECTION, &response)?;
    report.print()
}
