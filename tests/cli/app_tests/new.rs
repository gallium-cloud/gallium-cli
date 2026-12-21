use crate::harness::CliSandbox;
use crate::harness::replay::Recording;

#[tokio::test]
async fn file_is_sent_as_the_app_spec() {
    let recording = Recording::load("app_new_from_file");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    std::fs::write(
        sandbox.home().join("greeter.yaml"),
        recording.request_text(0),
    )
    .unwrap();

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains("cli-greeter"), "{outcome:#?}");
}

#[tokio::test]
async fn stdin_is_sent_as_the_app_spec() {
    let recording = Recording::load("app_new_from_file");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[4].to_string();

    let outcome = sandbox
        .run_with_stdin(
            &[
                "app",
                "new",
                "cli-greeter",
                "--engine",
                &engine,
                "--from-stdin",
            ],
            recording.request_text(0),
        )
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains("cli-greeter"), "{outcome:#?}");
}

#[tokio::test]
async fn image_becomes_an_app_spec() {
    let recording = Recording::load("app_new_image");
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains("cli-echo"), "{outcome:#?}");
}

#[tokio::test]
async fn missing_file_sends_nothing() {
    let sandbox = CliSandbox::start_logged_in().await;

    let outcome = sandbox
        .run(&[
            "app",
            "new",
            "greeter",
            "--engine",
            "e-1",
            "-f",
            "missing.yaml",
        ])
        .await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains("missing.yaml"), "{outcome:#?}");
}
