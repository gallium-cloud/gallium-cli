use crate::harness::CliSandbox;
use crate::harness::engine_key::EngineKey;
use crate::harness::replay::Recording;

const ROUTE: &str = "/applications/cli-reader/secrets/token";

#[tokio::test]
async fn file_is_encrypted_without_its_final_newline() {
    let mut recording = Recording::load("app_secret_set");
    let key = EngineKey::generate();
    recording.response_json_mut(1)["recipient"] = key.recipient().into();
    let sandbox = CliSandbox::start_replaying(&recording).await;
    std::fs::write(sandbox.home().join("value.txt"), "correct horse\n").unwrap();

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(!outcome.stdout.contains("correct horse"), "{outcome:#?}");
    assert_eq!(
        key.decrypt_payload(&sandbox.request_to(ROUTE).await),
        b"correct horse"
    );
}

#[tokio::test]
async fn stdin_is_encrypted() {
    let mut recording = Recording::load("app_secret_set");
    let key = EngineKey::generate();
    recording.response_json_mut(1)["recipient"] = key.recipient().into();
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[6].to_string();

    let outcome = sandbox
        .run_with_stdin(
            &[
                "app",
                "secret",
                "set",
                "cli-reader",
                "token",
                "--engine",
                &engine,
                "--from-stdin",
            ],
            "two\nlines",
        )
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(
        key.decrypt_payload(&sandbox.request_to(ROUTE).await),
        b"two\nlines"
    );
}

#[tokio::test]
async fn undeclared_secret_rejected() {
    let recording = Recording::load("app_secret_undeclared");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    std::fs::write(sandbox.home().join("value.txt"), "value").unwrap();

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(
        outcome.stderr.contains("does not declare secret"),
        "{outcome:#?}"
    );
}

#[tokio::test]
async fn value_required_without_a_terminal() {
    let mut recording = Recording::load("app_secret_undeclared");
    recording.argv[4] = "token".to_string();
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let args = recording.args();

    let outcome = sandbox.run(&args[..args.len() - 2]).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("--from-file"), "{outcome:#?}");
}
