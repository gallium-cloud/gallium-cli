use crate::harness::replay::Recording;
use crate::harness::{CliSandbox, Outcome};

async fn validate(recording: &str) -> Outcome {
    let recording = Recording::load(recording);
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let file = recording.args()[3].to_string();
    std::fs::write(sandbox.home().join(file), recording.request_text(0)).unwrap();
    sandbox.run(&recording.args()).await
}

#[tokio::test]
async fn valid_app_spec_accepted() {
    let outcome = validate("app_spec_valid").await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
}

#[tokio::test]
async fn invalid_app_spec_rejected_with_each_issue() {
    let outcome = validate("app_spec_invalid").await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    let recording = Recording::load("app_spec_invalid");
    let issues = recording.response_json(0)["issues"].as_array().unwrap();
    assert_eq!(issues.len(), 2);
    for issue in issues {
        let message = issue["message"].as_str().unwrap();
        assert!(outcome.stdout.contains(message), "{message}: {outcome:#?}");
    }
    assert!(outcome.stdout.contains("invalid.yaml:6"), "{outcome:#?}");
}

#[tokio::test]
async fn app_spec_read_from_stdin() {
    let recording = Recording::load("app_spec_valid");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox
        .run_with_stdin(
            &["app-spec", "validate", "--from-stdin"],
            recording.request_text(0),
        )
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
}

#[tokio::test]
async fn app_spec_validate_is_an_alias() {
    let recording = Recording::load("app_spec_valid");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox
        .run_with_stdin(
            &["app", "spec", "validate", "--from-stdin"],
            recording.request_text(0),
        )
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
}

#[tokio::test]
async fn file_and_stdin_together_rejected() {
    let sandbox = CliSandbox::start_logged_in().await;

    let outcome = sandbox
        .run(&["app-spec", "validate", "-f", "app.yaml", "--from-stdin"])
        .await;

    assert_eq!(outcome.code, Some(2), "{outcome:#?}");
}
