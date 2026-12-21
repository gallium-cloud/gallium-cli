use crate::harness::CliSandbox;
use crate::harness::replay::Recording;
use crate::harness::text_table::{TextTable, field, section};
use serde_json::Value;

#[tokio::test]
async fn json_prints_the_status_and_the_apps() {
    let recording = Recording::load("engine_status");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    let printed: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(&printed["status"], recording.response_json(0));
    assert_eq!(&printed["apps"], recording.response_json(1));
}

#[tokio::test]
async fn text_shows_the_status_and_the_apps() {
    let recording = Recording::load("engine_status");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox
        .run(&recording.args()[..recording.argv.len() - 2])
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(field(&outcome.stdout, "Online"), "yes");
    assert_eq!(field(&outcome.stdout, "Status"), "connected");
    let apps = section(&outcome.stdout, "Apps")
        .parse::<TextTable>()
        .unwrap()
        .rows();
    assert_eq!(apps.len(), 1, "{outcome:#?}");
    assert_eq!(apps[0]["NAME"], "cli-echo");
}
