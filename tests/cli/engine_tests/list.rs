use crate::harness::CliSandbox;
use crate::harness::replay::Recording;
use crate::harness::text_table::TextTable;

#[tokio::test]
async fn text_shows_each_engine() {
    let recording = Recording::load("engine_list");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&["engine", "list"]).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    let engine = &recording.response_json(0)[0];
    let rows = outcome.stdout.parse::<TextTable>().unwrap().rows();
    assert_eq!(rows.len(), 1, "{outcome:#?}");
    assert_eq!(rows[0]["NAME"], engine["name"].as_str().unwrap());
    assert_eq!(rows[0]["SLUG"], engine["slug"].as_str().unwrap());
    assert_eq!(rows[0]["ONLINE"], "yes");
}
