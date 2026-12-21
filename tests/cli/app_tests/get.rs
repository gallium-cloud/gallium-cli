use crate::harness::CliSandbox;
use crate::harness::replay::Recording;
use crate::harness::text_table::{TextTable, field, section};
use serde_json::Value;

#[tokio::test]
async fn json_prints_the_app() {
    let recording = Recording::load("app_get");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    let printed: Value = serde_json::from_str(&outcome.stdout).unwrap();
    let app = recording.response_json(0);
    assert_eq!(printed["metadata"]["name"], app["metadata"]["name"]);
    assert_eq!(printed["status"]["phase"], app["status"]["phase"]);
    assert_eq!(
        printed["status"]["containers"][0]["current"]["state"],
        app["status"]["containers"][0]["current"]["state"]
    );
}

#[tokio::test]
async fn text_shows_the_app_and_its_containers() {
    let recording = Recording::load("app_get");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox
        .run(&recording.args()[..recording.argv.len() - 2])
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(field(&outcome.stdout, "Name"), "cli-greeter");
    assert_eq!(field(&outcome.stdout, "Phase"), "Running");
    assert_eq!(field(&outcome.stdout, "Staged changes"), "no");
    let containers = section(&outcome.stdout, "Containers")
        .parse::<TextTable>()
        .unwrap()
        .rows();
    assert_eq!(containers.len(), 1, "{outcome:#?}");
    assert_eq!(containers[0]["NAME"], "greeter");
    assert_eq!(containers[0]["STATE"], "running");
}

#[tokio::test]
async fn unknown_app_rejected() {
    let recording = Recording::load("app_get_not_found");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("not found"), "{outcome:#?}");
}

#[tokio::test]
async fn engine_is_found_from_the_app_name() {
    let recording = Recording::load("app_get_without_engine");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(field(&outcome.stdout, "Name"), "cli-echo");
    let engine = recording.response_json(0)["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|app| app["name"] == "cli-echo")
        .unwrap()["engineSlug"]
        .as_str()
        .unwrap();
    assert!(outcome.stderr.contains(engine), "{outcome:#?}");
}

#[tokio::test]
async fn json_needs_the_engine_named() {
    let sandbox = CliSandbox::start_logged_in().await;

    let outcome = sandbox.run(&["app", "get", "cli-echo", "-o", "json"]).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(
        outcome.stderr.contains("Engine must be specified"),
        "{outcome:#?}"
    );
}
