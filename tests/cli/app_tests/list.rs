use crate::harness::CliSandbox;
use crate::harness::replay::Recording;
use serde_json::Value;

#[tokio::test]
async fn json_prints_the_apps() {
    let recording = Recording::load("app_list");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    let printed: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(&printed, recording.response_json(0));
}
