use crate::harness::CliSandbox;

async fn acting_org(sandbox: &CliSandbox) -> String {
    let status = sandbox.run(&["status"]).await;
    assert_eq!(status.code, Some(0), "{status:#?}");
    sandbox
        .token_request_orgs()
        .await
        .pop()
        .flatten()
        .expect("status requested a token for an org")
}

#[tokio::test]
async fn use_updates_acting_org() {
    let sandbox = CliSandbox::start().await;
    sandbox.mock_token().await;
    sandbox.log_in().await;
    assert_eq!(acting_org(&sandbox).await, "gallium");

    let outcome = sandbox.run(&["org", "use", "gallium-demo"]).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(acting_org(&sandbox).await, "gallium-demo");
}

#[tokio::test]
async fn unknown_org_rejected() {
    let sandbox = CliSandbox::start().await;
    sandbox.mock_token().await;
    sandbox.log_in().await;

    let outcome = sandbox.run(&["org", "use", "another-org"]).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("another-org"), "{outcome:#?}");
    assert_eq!(acting_org(&sandbox).await, "gallium");
}

#[tokio::test]
async fn refused_org_rejected() {
    let sandbox = CliSandbox::start().await;
    sandbox.mock_token().await;
    sandbox.mock_token_refused_for("gallium-demo").await;
    sandbox.log_in().await;

    let outcome = sandbox.run(&["org", "use", "gallium-demo"]).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert_eq!(acting_org(&sandbox).await, "gallium");
}

#[tokio::test]
async fn login_required() {
    let sandbox = CliSandbox::start().await;

    let outcome = sandbox.run(&["org", "use", "gallium"]).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("login"), "{outcome:#?}");
}
