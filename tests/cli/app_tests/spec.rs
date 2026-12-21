use crate::harness::CliSandbox;
use crate::harness::replay::Recording;

#[tokio::test]
async fn get_prints_the_working_app_spec() {
    let recording = Recording::load("app_spec_get");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(outcome.stdout, recording.response_text(0));
}

#[tokio::test]
async fn get_running_prints_the_deployed_app_spec() {
    let recording = Recording::load("app_spec_get_running");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_eq!(outcome.stdout, recording.response_text(1));
}

#[tokio::test]
async fn get_running_rejected_before_the_first_deploy() {
    let recording = Recording::load("app_get_not_deployed");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[4].to_string();

    let outcome = sandbox
        .run(&[
            "app",
            "spec",
            "get",
            "cli-echo",
            "--engine",
            &engine,
            "--running",
        ])
        .await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stdout.is_empty(), "{outcome:#?}");
    assert!(outcome.stderr.contains("not been deployed"), "{outcome:#?}");
}

async fn update(recording: &str) -> String {
    let recording = Recording::load(recording);
    let sandbox = CliSandbox::start_replaying(&recording).await;
    std::fs::write(
        sandbox.home().join("updated.yaml"),
        recording.request_text(0),
    )
    .unwrap();

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    outcome.stdout
}

#[tokio::test]
async fn update_sends_the_file() {
    let printed = update("app_spec_update").await;
    assert!(printed.contains("updated"), "{printed}");
}

#[tokio::test]
async fn update_says_when_nothing_changed() {
    let printed = update("app_spec_update_unchanged").await;
    assert!(printed.contains("no changes"), "{printed}");
}

#[tokio::test]
async fn update_reads_stdin() {
    let recording = Recording::load("app_spec_update");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[5].to_string();

    let outcome = sandbox
        .run_with_stdin(
            &[
                "app",
                "spec",
                "update",
                "cli-greeter",
                "--engine",
                &engine,
                "--from-stdin",
            ],
            recording.request_text(0),
        )
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
}
