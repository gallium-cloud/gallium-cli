use crate::harness::CliSandbox;
use crate::harness::api_mock::api_request;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use wiremock::{Request, ResponseTemplate};

const LOGIN_ROUTE: &str = "/api/cli/token";
const TOKEN_ROUTE: &str = "/api/token";
const INVALIDATE_ROUTE: &str = "/api/token/invalidate";

struct User {
    email: &'static str,
    refresh_token: &'static str,
    org_slug: &'static str,
}

const ALICE: User = User {
    email: "alice@gallium.cloud.example",
    refresh_token: "refresh-alice",
    org_slug: "alice-org",
};

const BOB: User = User {
    email: "bob@gallium.cloud.example",
    refresh_token: "refresh-bob",
    org_slug: "bob-org",
};

impl User {
    fn login_response(&self) -> Value {
        let org = json!({"name": self.org_slug, "slug": self.org_slug, "parentOrg": null});
        json!({
            "accessToken": "access-1",
            "refreshToken": self.refresh_token,
            "org": org,
            "user": {"email": self.email, "name": "Dev", "flags": [], "darkMode": false},
            "availableOrgs": [org],
            "mfaRequired": false,
        })
    }
}

async fn log_in(sandbox: &CliSandbox, user: &User) {
    api_request("POST", LOGIN_ROUTE)
        .respond_with(ResponseTemplate::new(200).set_body_json(user.login_response()))
        .up_to_n_times(1)
        .mount(&sandbox.api)
        .await;
    let (mut login, _) = sandbox.start_browser_login().await;
    login.type_line("pasted-code").await;
    let outcome = login.finish().await;
    assert_eq!(outcome.code, Some(0), "{outcome:#?}");
}

async fn mock_token(sandbox: &CliSandbox) {
    api_request("POST", TOKEN_ROUTE)
        .respond_with(|request: &Request| {
            let body: Value = request.body_json().unwrap();
            match [ALICE, BOB]
                .iter()
                .find(|user| body["refreshToken"] == user.refresh_token)
            {
                Some(user) => ResponseTemplate::new(200).set_body_json(user.login_response()),
                None => ResponseTemplate::new(401),
            }
        })
        .mount(&sandbox.api)
        .await;
}

fn files_containing(dir: &Path, text: &str) -> Vec<PathBuf> {
    let mut found = vec![];
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files_containing(&path, text));
        } else if String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains(text) {
            found.push(path);
        }
    }
    found
}

#[tokio::test]
async fn accounts_use_their_own_tokens() {
    let sandbox = CliSandbox::start().await;
    mock_token(&sandbox).await;
    log_in(&sandbox, &ALICE).await;
    log_in(&sandbox, &BOB).await;

    for user in [ALICE, BOB] {
        let outcome = sandbox.run(&["status", "--org", user.org_slug]).await;
        assert_eq!(outcome.code, Some(0), "{outcome:#?}");
    }

    assert_eq!(
        sandbox.requests_for_route(TOKEN_ROUTE).await,
        [
            json!({"refreshToken": ALICE.refresh_token, "orgSlug": ALICE.org_slug}),
            json!({"refreshToken": BOB.refresh_token, "orgSlug": BOB.org_slug}),
        ]
    );
}

#[tokio::test]
async fn logout_invalidates_and_forgets_the_token() {
    let sandbox = CliSandbox::start().await;
    api_request("POST", INVALIDATE_ROUTE)
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"message": "done"})))
        .mount(&sandbox.api)
        .await;
    log_in(&sandbox, &ALICE).await;

    let logout = sandbox.run(&["logout"]).await;
    let status = sandbox.run(&["status"]).await;

    assert_eq!(logout.code, Some(0), "{logout:#?}");
    assert_eq!(
        sandbox.requests_for_route(INVALIDATE_ROUTE).await,
        [json!({"invalidateAll": false, "refreshToken": ALICE.refresh_token})]
    );
    assert!(status.stdout.contains("not logged-in."), "{status:#?}");
    assert_eq!(
        files_containing(sandbox.home(), ALICE.refresh_token),
        Vec::<PathBuf>::new()
    );
}

#[cfg(unix)]
#[tokio::test]
async fn token_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let sandbox = CliSandbox::start().await;
    log_in(&sandbox, &ALICE).await;

    let files_containing_token = files_containing(sandbox.home(), ALICE.refresh_token);

    assert_eq!(
        files_containing_token.len(),
        1,
        "{files_containing_token:?}"
    );
    let mode = std::fs::metadata(&files_containing_token[0])
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o077, 0, "{mode:o}");
}
