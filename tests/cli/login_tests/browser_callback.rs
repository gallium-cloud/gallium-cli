use crate::harness::api_mock::{gallium_org, login_response};
use crate::harness::{CONSOLE_URL, CliSandbox};
use wiremock::ResponseTemplate;

#[tokio::test]
async fn browser_callback_login_success() {
    let sandbox = CliSandbox::start().await;
    sandbox
        .mock_cli_token(ResponseTemplate::new(200).set_body_json(login_response(gallium_org())))
        .await;

    let (login, printed, opened) = sandbox.start_auto_open_login().await;
    let location = opened.open_callback("callback-code", &opened.state).await;

    assert_eq!(location, format!("{CONSOLE_URL}/cli/done"));
    assert_eq!(
        login.finish().await,
        printed.auto_open_logged_in_outcome("Logged in to Gallium org: Gallium Cloud Inc")
    );
    opened
        .assert_code_exchanged(&sandbox, "callback-code")
        .await;
}

#[tokio::test]
async fn invalid_state_refused() {
    let sandbox = CliSandbox::start().await;
    sandbox
        .mock_cli_token(ResponseTemplate::new(200).set_body_json(login_response(gallium_org())))
        .await;

    let (login, printed, opened) = sandbox.start_auto_open_login().await;

    // send a forged code to the callback URL and assert that it's rejected
    let refused = opened.open_callback("forged-code", "another-state").await;
    assert_eq!(
        refused,
        format!("{CONSOLE_URL}/cli/done?error=state_mismatch")
    );

    // to be certain the above was valid, we also need o assert that the correct code is accepted
    let accepted = opened.open_callback("callback-code", &opened.state).await;
    assert_eq!(accepted, format!("{CONSOLE_URL}/cli/done"));
    assert_eq!(
        login.finish().await,
        printed.auto_open_logged_in_outcome("Logged in to Gallium org: Gallium Cloud Inc")
    );
    opened
        .assert_code_exchanged(&sandbox, "callback-code")
        .await;
}
