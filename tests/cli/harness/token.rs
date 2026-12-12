use crate::harness::CliSandbox;
use crate::harness::api_mock::{api_request, gallium_demo_org, gallium_org, login_response};
use serde_json::{Value, json};
use wiremock::matchers::body_partial_json;
use wiremock::{Request, ResponseTemplate};

const TOKEN_ROUTE: &str = "/api/token";

impl CliSandbox {
    pub async fn mock_token(&self) {
        api_request("POST", TOKEN_ROUTE)
            .respond_with(|request: &Request| {
                let body: Value = request.body_json().unwrap();
                let org = match body["orgSlug"].as_str() {
                    Some("gallium-demo") => gallium_demo_org(),
                    _ => gallium_org(),
                };
                ResponseTemplate::new(200).set_body_json(login_response(org))
            })
            .mount(&self.api)
            .await;
    }

    pub async fn mock_token_refused_for(&self, org_slug: &str) {
        api_request("POST", TOKEN_ROUTE)
            .and(body_partial_json(json!({"orgSlug": org_slug})))
            .respond_with(ResponseTemplate::new(401))
            .with_priority(1)
            .mount(&self.api)
            .await;
    }

    pub async fn token_request_orgs(&self) -> Vec<Option<String>> {
        self.requests_for_route(TOKEN_ROUTE)
            .await
            .iter()
            .map(|body| body["orgSlug"].as_str().map(str::to_string))
            .collect()
    }
}
