use crate::harness::CliSandbox;
use crate::harness::replay::Recording;

const LINE: &str = "Echo server listening on port 8080.";

async fn logs(recording: &str) -> String {
    let recording = Recording::load(recording);
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    outcome.stdout
}

#[tokio::test]
async fn text_prints_each_line() {
    assert_eq!(logs("app_logs").await.trim_end(), LINE);
}

#[tokio::test]
async fn tail_is_sent() {
    assert_eq!(logs("app_logs_tail").await.trim_end(), LINE);
}

#[tokio::test]
async fn since_is_sent() {
    assert!(!logs("app_logs_since").await.contains(LINE));
}
