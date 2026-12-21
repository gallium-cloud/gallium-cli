use crate::harness::CliSandbox;
use crate::harness::replay::Recording;

#[tokio::test]
async fn set_sends_the_values() {
    let recording = Recording::load("app_input_set");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains("cli-greeter"), "{outcome:#?}");
}

#[tokio::test]
async fn malformed_input_rejected() {
    let sandbox = CliSandbox::start_logged_in().await;

    let outcome = sandbox
        .run(&[
            "app", "input", "set", "greeter", "greeting", "--engine", "e-1",
        ])
        .await;

    assert_eq!(outcome.code, Some(2), "{outcome:#?}");
    assert!(outcome.stderr.contains("KEY=VALUE"), "{outcome:#?}");
}

#[tokio::test]
async fn repeated_input_rejected() {
    let sandbox = CliSandbox::start_logged_in().await;

    let outcome = sandbox
        .run(&[
            "app",
            "input",
            "set",
            "greeter",
            "greeting=a",
            "greeting=b",
            "--engine",
            "e-1",
        ])
        .await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("greeting"), "{outcome:#?}");
}
