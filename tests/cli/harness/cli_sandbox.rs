use crate::harness::{CliInvocation, Outcome};
use std::path::Path;
use std::process::Stdio;
use tempfile::TempDir;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

pub struct CliSandbox {
    pub api: MockServer,
    home: TempDir,
}

impl CliSandbox {
    pub async fn start() -> Self {
        let api = MockServer::start().await;
        Mock::given(any())
            .respond_with(|request: &Request| {
                ResponseTemplate::new(404).set_body_string(format!(
                    "unexpected request: {} {} {}",
                    request.method,
                    request.url.path(),
                    String::from_utf8_lossy(&request.body)
                ))
            })
            .with_priority(u8::MAX)
            .expect(0)
            .named("mock server received unexpected request")
            .mount(&api)
            .await;
        Self {
            api,
            home: tempfile::tempdir().unwrap(),
        }
    }

    pub fn home(&self) -> &Path {
        self.home.path()
    }

    pub fn spawn(&self, args: &[&str]) -> CliInvocation {
        self.spawn_with_env(args, &[])
    }

    pub fn spawn_with_env(&self, args: &[&str], env: &[(&str, &str)]) -> CliInvocation {
        let mut child = Command::new(env!("CARGO_BIN_EXE_ga"))
            .env_clear()
            .env("HOME", self.home())
            .env("USERPROFILE", self.home())
            .env("GALLIUM_CLI_CREDENTIAL_STORE", "file")
            .envs(env.iter().copied())
            .args(args)
            .current_dir(self.home())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut stderr = child.stderr.take().unwrap();
        CliInvocation {
            stdin: child.stdin.take(),
            stdout: BufReader::new(child.stdout.take().unwrap()).lines(),
            stdout_read: String::new(),
            stderr: tokio::spawn(async move {
                let mut text = String::new();
                stderr.read_to_string(&mut text).await.unwrap();
                text
            }),
            child,
        }
    }

    pub async fn run(&self, args: &[&str]) -> Outcome {
        self.run_with_env(args, &[]).await
    }

    pub async fn run_with_env(&self, args: &[&str], env: &[(&str, &str)]) -> Outcome {
        let mut running = self.spawn_with_env(args, env);
        running.close_stdin();
        running.finish().await
    }

    pub async fn run_with_stdin(&self, args: &[&str], text: &str) -> Outcome {
        let mut running = self.spawn(args);
        let mut stdin = running.stdin.take().unwrap();
        stdin.write_all(text.as_bytes()).await.unwrap();
        drop(stdin);
        running.finish().await
    }

    /// returns the body of the only request to a path that ends in `suffix`
    pub async fn request_to(&self, suffix: &str) -> serde_json::Value {
        let requests = self.api.received_requests().await.unwrap();
        let mut sent = requests
            .iter()
            .filter(|request| request.url.path().ends_with(suffix));
        let request = sent
            .next()
            .unwrap_or_else(|| panic!("no request to {suffix}"));
        assert!(sent.next().is_none(), "several requests to {suffix}");
        request.body_json().unwrap()
    }

    /// returns all the request bodies received by the mock server for a given route
    pub async fn requests_for_route(&self, route: &str) -> Vec<serde_json::Value> {
        self.api
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|request| request.url.path() == route)
            .map(|request| request.body_json().unwrap())
            .collect()
    }
}
