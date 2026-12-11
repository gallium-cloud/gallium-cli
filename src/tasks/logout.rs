use crate::api::ApiClient;
use crate::args::{GlobalArguments, parse_url};
use crate::helpers::config::Config;
use crate::helpers::dotfile::{read_dotfile, write_dotfile};
use crate::task_common::error::TaskError;
use gallium_api_client::apis::user_api;
use gallium_api_client::models::InvalidateTokenRequest;

pub(crate) async fn logout(global_args: &GlobalArguments) -> Result<(), TaskError> {
    let mut config = Config::load().await?.ok_or(TaskError::NotLoggedIn)?;
    let (account, _) = config.find_known_account(global_args.gallium_org.as_deref())?;
    let api_url = account.api_url();

    let mut dotfile = read_dotfile().await?;

    if let Some(refresh_token) = dotfile.refresh_tokens.remove(api_url) {
        let api_client = ApiClient::new(&parse_url(api_url)?)?;
        let api_response = user_api::invalidate_refresh_token(
            api_client.config(),
            InvalidateTokenRequest {
                invalidate_all: false,
                refresh_token,
            },
        )
        .await?;

        println!(
            "Logout response: {}",
            api_response.message.as_deref().unwrap_or("")
        );

        write_dotfile(&dotfile).await?;

        println!("Credentials removed from dotfile");
    }

    config.remove_known_account(&account);
    config.save().await?;

    println!("Logged out {}", account.email);

    Ok(())
}
