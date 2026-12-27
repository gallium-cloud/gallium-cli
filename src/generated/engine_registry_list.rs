// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::args::GlobalArguments;
use crate::helpers::output::{Column, Format, OutputArgs, Report, Section, View};
use crate::task_common::error::TaskError;
use gallium_api_client::apis::registry_credentials_api;

#[derive(clap::Args)]
pub struct Args {
    /// Slug of the container engine
    slug: String,
    #[command(flatten)]
    output: OutputArgs,
}

static SECTION: Section = Section {
    name: None,
    title: None,
    view: View::List {
        items: "/items",
        columns: &[
            Column {
                header: "REGISTRY",
                pointer: "/registry",
                format: Format::Text,
            },
            Column {
                header: "ISSUE",
                pointer: "/issue/message",
                format: Format::Text,
            },
        ],
    },
};

pub async fn run(global_args: &GlobalArguments, args: Args) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let mut report = Report::new(&args.output);
    let response = registry_credentials_api::list_registry_credentials(
        api_client.config(),
        crate::api::path_param(&args.slug)?,
        None,
    )
    .await?;
    report.add(&SECTION, &response)?;
    report.print()
}
