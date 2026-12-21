use crate::harness::CliSandbox;
use crate::harness::replay::Recording;
use crate::harness::text_table::TextTable;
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

#[tokio::test]
async fn text_shows_each_app() {
    let recording = Recording::load("app_list");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&["app", "list"]).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    let table: TextTable = outcome.stdout.parse().unwrap();
    let rows = table.rows();
    let app = &recording.response_json(0)["items"][0];
    let [row] = rows.as_slice() else {
        panic!("expected one app: {outcome:#?}");
    };
    assert_eq!(row["NAME"], app["name"].as_str().unwrap());
    assert_eq!(row["PHASE"], app["phase"].as_str().unwrap());
    assert_eq!(row["ENGINE"], app["engineName"].as_str().unwrap());
    assert_eq!(row["ENGINE ONLINE"], "yes");
    assert_eq!(row["ENGINE SLUG"], app["engineSlug"].as_str().unwrap());
}
