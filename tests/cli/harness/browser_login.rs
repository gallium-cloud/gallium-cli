use crate::harness::api_mock::{api_request, gallium_org, login_response};
use crate::harness::{COMMAND_TIMEOUT, CONSOLE_URL, CliInvocation, CliSandbox, Outcome};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::Duration;
use url::Url;
use wiremock::ResponseTemplate;

const TOKEN_ROUTE: &str = "/api/cli/token";
const FAKE_BROWSER_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cli/fake_browser");
const BROWSER_OPENED: &str = "Browser didn't open? Use the URL below to complete authentication.";
const PASTE_CODE: &str = "Paste code and press Enter if prompted.";

pub struct AuthorizeUrl {
    pub text: String,
    pub code_challenge: String,
    pub redirect_uri: Option<String>,
    pub state: String,
}

impl CliSandbox {
    pub async fn mock_cli_token(&self, response: ResponseTemplate) {
        api_request("POST", TOKEN_ROUTE)
            .respond_with(response)
            .expect(1)
            .mount(&self.api)
            .await;
    }

    pub async fn log_in(&self) {
        self.mock_cli_token(
            ResponseTemplate::new(200).set_body_json(login_response(gallium_org())),
        )
        .await;
        let (mut login, _) = self.start_browser_login().await;
        login.type_line("pasted-code").await;
        let outcome = login.finish().await;
        assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    }

    pub async fn start_browser_login(&self) -> (CliInvocation, AuthorizeUrl) {
        let mut login = self.spawn(&[
            "login",
            "--no-auto-open",
            "--api-url",
            &self.api.uri(),
            "--console-url",
            CONSOLE_URL,
        ]);
        let printed = printed_url(&mut login).await;
        (login, printed)
    }

    pub async fn start_auto_open_login(&self) -> (CliInvocation, AuthorizeUrl, AuthorizeUrl) {
        let mut login = self.spawn_with_env(
            &[
                "login",
                "--api-url",
                &self.api.uri(),
                "--console-url",
                CONSOLE_URL,
            ],
            &[("PATH", FAKE_BROWSER_DIR)],
        );
        assert_eq!(login.stdout_line().await, BROWSER_OPENED);
        let printed = printed_url(&mut login).await;
        let opened = AuthorizeUrl::parse(&self.url_opened_in_browser().await);
        (login, printed, opened)
    }

    async fn url_opened_in_browser(&self) -> String {
        let path = self.home().join("opened-url");
        tokio::time::timeout(COMMAND_TIMEOUT, async {
            loop {
                if let Ok(text) = tokio::fs::read_to_string(&path).await
                    && let Some(url) = text.strip_suffix('\n')
                {
                    return url.to_string();
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the CLI did not open the browser")
    }
}

async fn printed_url(login: &mut CliInvocation) -> AuthorizeUrl {
    let line = login.stdout_line().await;
    let text = line
        .strip_prefix("URL: ")
        .unwrap_or_else(|| panic!("expected the authorize URL, read: {line}"));
    AuthorizeUrl::parse(text)
}

impl AuthorizeUrl {
    fn parse(text: &str) -> Self {
        let url = Url::parse(text).unwrap();
        assert_eq!(
            &url[..url::Position::AfterPath],
            format!("{CONSOLE_URL}/cli/authorize")
        );
        let mut query: HashMap<String, String> = url.query_pairs().into_owned().collect();
        let redirect_uri = query.remove("redirect_uri");
        let mut take = |name: &str| {
            query
                .remove(name)
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| panic!("no {name} in {text}"))
        };
        take("hostname");
        Self {
            code_challenge: take("code_challenge"),
            redirect_uri,
            state: take("state"),
            text: text.to_string(),
        }
    }

    pub async fn open_callback(&self, code: &str, state: &str) -> String {
        let mut callback = Url::parse(self.redirect_uri.as_deref().unwrap()).unwrap();
        assert_eq!(callback.host_str(), Some("127.0.0.1"));
        assert_eq!(callback.path(), "/callback");
        callback
            .query_pairs_mut()
            .append_pair("code", code)
            .append_pair("state", state);

        let response = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()
            .unwrap()
            .get(callback)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::FOUND);
        response.headers()["location"].to_str().unwrap().to_string()
    }

    pub async fn assert_code_exchanged(&self, sandbox: &CliSandbox, code: &str) {
        let bodies = sandbox.requests_for_route(TOKEN_ROUTE).await;
        let [body] = bodies.as_slice() else {
            panic!("expected one token request, received {bodies:?}");
        };
        let verifier = body["codeVerifier"].as_str().unwrap();
        assert_eq!(body, &json!({"code": code, "codeVerifier": verifier}));
        assert_eq!(
            URL_SAFE_NO_PAD.encode(Sha256::digest(verifier)),
            self.code_challenge
        );
    }

    pub fn logged_in_outcome(&self, message: &str) -> Outcome {
        Outcome {
            code: Some(0),
            stdout: format!("URL: {}\n{PASTE_CODE}\n{message}\n", self.text),
            stderr: String::new(),
        }
    }

    pub fn auto_open_logged_in_outcome(&self, message: &str) -> Outcome {
        let outcome = self.logged_in_outcome(message);
        Outcome {
            stdout: format!("{BROWSER_OPENED}\n{}", outcome.stdout),
            ..outcome
        }
    }
}
