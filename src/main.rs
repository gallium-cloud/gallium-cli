use crate::args::{Action, Invocation};
use crate::task_common::error::TaskError;
use clap::{CommandFactory, Parser};

mod api;
mod args;
mod generated;
pub mod helpers;
mod task_common;
mod tasks;
mod tasks_internal;

#[tokio::main(flavor = "current_thread")]
#[snafu::report]
async fn main() -> Result<(), TaskError> {
    clap_complete::CompleteEnv::with_factory(Invocation::command).complete();

    let invocation = Invocation::parse();

    match invocation.action {
        Some(Action::DlQemuImg) => crate::tasks_internal::qemu_img::dl_qemu_img().await,
        Some(Action::Proxy(args)) => crate::tasks_internal::proxy::proxy(&args).await,
        Some(Action::Generated(action)) => {
            crate::generated::run(&invocation.global_args, action).await
        }
        Some(Action::AppSpec(command)) => {
            crate::tasks::appspec::app_spec_main(&invocation.global_args, command).await
        }
        Some(Action::Export(args)) => {
            crate::tasks::export::export_main(&invocation.global_args, args).await
        }
        Some(Action::Import(args)) => {
            crate::tasks::import::import_main(&invocation.global_args, args).await
        }
        Some(Action::Login(args)) => crate::tasks::login::login(args).await,
        Some(Action::Logout) => crate::tasks::logout::logout(&invocation.global_args).await,
        Some(Action::Org(command)) => {
            crate::tasks::org::org(&invocation.global_args, command).await
        }
        Some(Action::Ssh(args)) => crate::tasks::ssh::ssh(&invocation.global_args, &args).await,
        Some(Action::Status) => crate::tasks::status::status(&invocation.global_args).await,
        Some(Action::Version) => crate::tasks::version::print_version_info(),
        None => {
            //TODO: on windows, double-clicking the EXE from the file browser will result in a console window that immediately closes
            crate::tasks::status::status(&invocation.global_args).await
        }
    }
}
