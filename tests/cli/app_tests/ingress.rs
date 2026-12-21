use crate::harness::CliSandbox;
use crate::harness::replay::Recording;
use crate::harness::text_table::{TextTable, section};
use std::collections::BTreeMap;

async fn assert_succeeds(recording: &str, printed: &str) {
    let recording = Recording::load(recording);
    let sandbox = CliSandbox::start_replaying(&recording).await;

    let outcome = sandbox.run(&recording.args()).await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert!(outcome.stdout.contains(printed), "{outcome:#?}");
}

#[tokio::test]
async fn set_http_with_an_allow_list() {
    assert_succeeds("app_ingress_set_http", "'web' set").await;
}

#[tokio::test]
async fn set_http_with_acme() {
    assert_succeeds("app_ingress_set_acme", "'web' set").await;
}

#[tokio::test]
async fn set_http_with_a_self_signed_certificate() {
    assert_succeeds("app_ingress_set_self_signed", "'secure' set").await;
}

#[tokio::test]
async fn set_tcp() {
    assert_succeeds("app_ingress_set_tcp", "'raw' set").await;
}

#[tokio::test]
async fn unset() {
    assert_succeeds("app_ingress_unset", "'raw' unset").await;
}

#[tokio::test]
async fn unset_without_a_rule_changes_nothing() {
    assert_succeeds("app_ingress_unset_without_rule", "no rule").await;
}

async fn assert_rejected(ingress: &str, options: &[&str], reason: &str) {
    let recording = Recording::load("app_ingress_rejected");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[5].to_string();
    let set = [
        "app",
        "ingress",
        "set",
        "cli-ingress",
        ingress,
        "--engine",
        &engine,
    ];

    let outcome = sandbox.run(&[&set, options].concat()).await;

    assert_eq!(outcome.code, Some(1), "{outcome:#?}");
    assert!(outcome.stderr.contains(reason), "{outcome:#?}");
}

#[tokio::test]
async fn undeclared_ingress_rejected() {
    assert_rejected(
        "other",
        &["--listen-port", "80"],
        "does not declare ingress other",
    )
    .await;
}

#[tokio::test]
async fn http_needs_a_hostname() {
    assert_rejected("web", &["--tls", "disabled"], "--hostname is required").await;
}

#[tokio::test]
async fn http_needs_a_tls_mode() {
    assert_rejected("web", &["--hostname", "a.example"], "--tls is required").await;
}

#[tokio::test]
async fn http_has_no_listen_port() {
    assert_rejected(
        "web",
        &["--listen-port", "80"],
        "--listen-port does not apply",
    )
    .await;
}

#[tokio::test]
async fn hostname_needs_two_labels() {
    let options = ["--hostname", "localhost", "--tls", "disabled"];
    assert_rejected("web", &options, "localhost is not a hostname").await;
}

#[tokio::test]
async fn acme_needs_an_email() {
    let options = ["--hostname", "a.example", "--tls", "acme"];
    assert_rejected("web", &options, "requires --acme-email").await;
}

#[tokio::test]
async fn acme_email_needs_acme() {
    let options = [
        "--hostname",
        "a.example",
        "--tls",
        "disabled",
        "--acme-email",
        "ops@a.example",
    ];
    assert_rejected("web", &options, "--acme-email applies only").await;
}

#[tokio::test]
async fn tcp_has_no_hostname() {
    assert_rejected(
        "raw",
        &["--hostname", "a.example"],
        "--hostname does not apply",
    )
    .await;
}

fn assert_shows_ingresses(rows: &[BTreeMap<String, String>]) {
    let names: Vec<&str> = rows.iter().map(|row| row["NAME"].as_str()).collect();
    assert_eq!(names, ["raw", "secure", "web"]);
    assert_eq!(rows[0]["PROTOCOL"], "TCP");
    assert_eq!(rows[0]["PORT"], "18080");
    assert_eq!(rows[1]["TLS"], "selfSigned");
    assert_eq!(rows[2]["HOSTNAME"], "web.cli.example");
    assert_eq!(rows[2]["SET"], "yes");
}

#[tokio::test]
async fn list_shows_each_rule() {
    let recording = Recording::load("app_ingress_list");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[5].to_string();

    let outcome = sandbox
        .run(&["app", "ingress", "list", "cli-ingress", "--engine", &engine])
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    assert_shows_ingresses(&outcome.stdout.parse::<TextTable>().unwrap().rows());
}

#[tokio::test]
async fn app_get_shows_each_rule() {
    let recording = Recording::load("app_ingress_list");
    let sandbox = CliSandbox::start_replaying(&recording).await;
    let engine = recording.args()[5].to_string();

    let outcome = sandbox
        .run(&["app", "get", "cli-ingress", "--engine", &engine])
        .await;

    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    let ingresses = section(&outcome.stdout, "Ingresses")
        .parse::<TextTable>()
        .unwrap();
    assert_shows_ingresses(&ingresses.rows());
}
