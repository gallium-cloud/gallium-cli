use crate::args::GlobalArguments;
use crate::task_common::error::TaskError;

pub(crate) async fn status(global_args: &GlobalArguments) -> Result<(), TaskError> {
    let api_client = match global_args.build_authed_api_client().await {
        Ok(api_client) => api_client,
        Err(TaskError::NotLoggedIn) => {
            println!(
                "Oops, you're not logged-in. Try `{} login`",
                crate::helpers::cli::exe_display_name()
            );
            return Ok(());
        }
        Err(e) => return Err(e),
    };
    let login_resp = api_client.token_response().await?;
    if let Some(org) = login_resp.org {
        println!("Logged in to Gallium org: {}", org.name);
    }
    if let Some(avail_orgs) = login_resp.available_orgs
        && !avail_orgs.is_empty()
    {
        println!("{} orgs available.", avail_orgs.len());
    }
    Ok(())
}
