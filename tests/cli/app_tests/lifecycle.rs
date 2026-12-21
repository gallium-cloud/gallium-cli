use crate::harness::CliSandbox;
use crate::harness::replay::Recording;

async fn assert_succeeds(recording: &str, app: &str) {
    let recording = Recording::load(recording);
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains(app), "{outcome:#?}");
}

async fn assert_needs_confirmation(command: &str) {
    let sandbox = CliSandbox::start_logged_in().await;

    let outcome = sandbox
        .run(&["app", command, "greeter", "--engine", "e-1"])
        .await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("--yes"), "{outcome:#?}");
}

#[tokio::test]
async fn deploy() {
    assert_succeeds("app_deploy", "cli-greeter").await;
}

#[tokio::test]
async fn restart() {
    assert_succeeds("app_restart", "cli-echo").await;
}

#[tokio::test]
async fn stop() {
    assert_succeeds("app_stop", "cli-echo").await;
}

#[tokio::test]
async fn start() {
    assert_succeeds("app_start", "cli-echo").await;
}

#[tokio::test]
async fn discard() {
    assert_succeeds("app_discard", "cli-greeter").await;
}

#[tokio::test]
async fn delete() {
    assert_succeeds("app_delete", "cli-greeter").await;
}

#[tokio::test]
async fn discard_needs_confirmation() {
    assert_needs_confirmation("discard").await;
}

#[tokio::test]
async fn delete_needs_confirmation() {
    assert_needs_confirmation("delete").await;
}
