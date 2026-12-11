mod args;
mod browser;
mod password;

use crate::helpers::dotfile::{read_dotfile, write_dotfile};
use crate::task_common::error::TaskError;

use crate::helpers::config::{Config, KnownAccount};
use crate::tasks::login::args::LoginMethod;
use crate::tasks::login::browser::browser_login;
use crate::tasks::login::password::password_login;
pub use args::LoginArguments;

pub(crate) async fn login(args: LoginArguments) -> Result<(), TaskError> {
    let login_response = match args.method {
        LoginMethod::Browser => browser_login(&args).await?,
        LoginMethod::Password => password_login(&args).await?,
    };

    let known_account = KnownAccount::from_login(&login_response, &args)?;

    let refresh_token =
        login_response
            .refresh_token
            .ok_or_else(|| TaskError::ApiResponseMissingField {
                field: "refreshToken",
            })?;

    let mut dotfile = read_dotfile().await?;
    dotfile
        .refresh_tokens
        .insert(known_account.api_url().to_string(), refresh_token);
    write_dotfile(&dotfile).await?;

    let org = login_response.org;

    let mut config = Config::load_or_empty().await?;
    config.update_known_account(known_account);
    if let Some(org) = &org {
        config.set_active_org(org.slug.clone());
    }
    config.save().await?;

    match org {
        Some(org) => println!("Logged in to Gallium org: {}", org.name),
        None => println!("Logged in."),
    }
    Ok(())
}
