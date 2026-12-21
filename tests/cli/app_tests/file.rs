use crate::harness::CliSandbox;
use crate::harness::engine_key::EngineKey;
use crate::harness::replay::Recording;

const ROUTE: &str = "/applications/cli-reader/files/config";
const ABC_HASH: &str = "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[tokio::test]
async fn contents_are_encrypted_unchanged() {
    let mut recording = Recording::load("app_file_set");
    let key = EngineKey::generate();
    recording.response_json_mut(1)["recipient"] = key.recipient().into();
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let contents = b"not \xff text\n";
    std::fs::write(sandbox.home().join("config.bin"), contents).unwrap();
    let engine = recording.args()[6].to_string();

    let outcome = sandbox
        .run(&[
            "app",
            "file",
            "set",
            "cli-reader",
            "config",
            "--engine",
            &engine,
            "-f",
            "config.bin",
        ])
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(
        key.decrypt_payload(&sandbox.request_to(ROUTE).await),
        contents
    );
}

#[tokio::test]
async fn hash_of_the_contents_is_sent() {
    let recording = Recording::load("app_file_set");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run_with_stdin(&recording.args(), "abc").await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(sandbox.request_to(ROUTE).await["sha256"], ABC_HASH);
}

#[tokio::test]
async fn contents_the_engine_has_are_not_sent() {
    let mut recording = Recording::load("app_file_unchanged");
    recording.response_json_mut(0)["configuration"]["files"]["config"]["sha256"] = ABC_HASH.into();
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run_with_stdin(&recording.args(), "abc").await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains("already present"), "{outcome:#?}");
}

#[tokio::test]
async fn undeclared_file_rejected() {
    let recording = Recording::load("app_file_undeclared");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    std::fs::write(sandbox.home().join("value.txt"), "value").unwrap();

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(
        outcome.stderr.contains("does not declare file"),
        "{outcome:#?}"
    );
}

#[tokio::test]
async fn file_over_the_limit_rejected() {
    let sandbox = CliSandbox::start_logged_in().await;
    std::fs::write(sandbox.home().join("large"), vec![0; 1024 * 1024 + 1]).unwrap();

    let outcome = sandbox
        .run(&[
            "app", "file", "set", "reader", "config", "--engine", "e-1", "-f", "large",
        ])
        .await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("too large"), "{outcome:#?}");
}
