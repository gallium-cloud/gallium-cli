use crate::harness::CliSandbox;

async fn complete(words: &[&str]) -> Vec<String> {
    let sandbox = CliSandbox::start().await;
    let index = (words.len() - 1).to_string();
    let args: Vec<&str> = ["--"].iter().chain(words).copied().collect();

    let outcome = sandbox
        .run_with_env(
            &args,
            &[
                ("COMPLETE", "bash"),
                ("_CLAP_COMPLETE_INDEX", &index),
                ("_CLAP_COMPLETE_COMP_TYPE", "9"),
                ("_CLAP_COMPLETE_SPACE", "true"),
                ("_CLAP_IFS", "\n"),
            ],
        )
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    outcome.stdout.lines().map(str::to_owned).collect()
}

#[tokio::test]
async fn top_level_subcommands_completed() {
    let candidates = complete(&["ga", ""]).await;

    for expected in ["app", "login", "org", "ssh", "status"] {
        assert!(candidates.iter().any(|c| c == expected), "{candidates:?}");
    }
}

#[tokio::test]
async fn hidden_subcommands_not_completed() {
    let candidates = complete(&["ga", ""]).await;

    for hidden in ["dl-qemu-img", "proxy"] {
        assert!(!candidates.iter().any(|c| c == hidden), "{candidates:?}");
    }
}

#[tokio::test]
async fn nested_subcommands_completed() {
    let candidates = complete(&["ga", "org", "u"]).await;

    assert_eq!(candidates, ["use"]);
}

#[tokio::test]
async fn bash_registration_script_printed() {
    let sandbox = CliSandbox::start().await;

    let outcome = sandbox.run_with_env(&[], &[("COMPLETE", "bash")]).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains("complete "), "{outcome:#?}");
}
