use crate::harness::CliSandbox;
use crate::harness::api_mock::api_request;
use serde::Deserialize;
use serde_json::Value;
use wiremock::ResponseTemplate;
use wiremock::matchers::{body_json, body_partial_json, body_string, query_param};

/// A recording of a CLI invocation against the API
#[derive(Deserialize)]
pub struct Recording {
    pub argv: Vec<String>,
    exchanges: Vec<Exchange>,
}

#[derive(Deserialize)]
struct Exchange {
    request: RecordedRequest,
    response: RecordedResponse,
}

#[derive(Deserialize)]
struct RecordedRequest {
    method: String,
    path: String,
    query: Option<String>,
    json: Option<Value>,
    /// The part of a JSON body that is the same each time
    partial_json: Option<Value>,
    text: Option<String>,
}

#[derive(Deserialize)]
struct RecordedResponse {
    status: u16,
    json: Option<Value>,
    text: Option<String>,
}

impl Recording {
    pub fn load(name: &str) -> Self {
        let path = format!(
            "{}/tests/cli/recordings/{name}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    pub fn args(&self) -> Vec<&str> {
        self.argv.iter().map(String::as_str).collect()
    }

    pub fn request_text(&self, exchange: usize) -> &str {
        self.exchanges[exchange]
            .request
            .text
            .as_deref()
            .expect("a text request")
    }

    pub fn response_json_mut(&mut self, exchange: usize) -> &mut Value {
        self.exchanges[exchange]
            .response
            .json
            .as_mut()
            .expect("a JSON response")
    }

    pub fn response_text(&self, exchange: usize) -> &str {
        self.exchanges[exchange]
            .response
            .text
            .as_deref()
            .expect("a text response")
    }

    pub fn response_json(&self, exchange: usize) -> &Value {
        self.exchanges[exchange]
            .response
            .json
            .as_ref()
            .expect("a JSON response")
    }
}

impl CliSandbox {
    pub async fn start_logged_in() -> Self {
        let sandbox = Self::start().await;
        sandbox.mock_token().await;
        sandbox.log_in().await;
        sandbox
    }

    pub async fn start_replaying(recording: &Recording) -> Self {
        let sandbox = Self::start_logged_in().await;
        sandbox.replay(recording).await;
        sandbox
    }

    pub async fn replay(&self, recording: &Recording) {
        for exchange in &recording.exchanges {
            let request = &exchange.request;
            let mut mock = api_request(&request.method, &request.path);
            for (key, value) in
                url::form_urlencoded::parse(request.query.as_deref().unwrap_or_default().as_bytes())
            {
                mock = mock.and(query_param(key, value));
            }
            if let Some(json) = &request.json {
                mock = mock.and(body_json(json));
            } else if let Some(json) = &request.partial_json {
                mock = mock.and(body_partial_json(json));
            } else if let Some(text) = &request.text {
                mock = mock.and(body_string(text));
            }
            let recorded = &exchange.response;
            let mut response = ResponseTemplate::new(recorded.status);
            if let Some(json) = &recorded.json {
                response = response.set_body_json(json);
            } else if let Some(text) = &recorded.text {
                response = response.set_body_string(text);
            }
            mock.respond_with(response)
                .up_to_n_times(1)
                .expect(1)
                .mount(&self.api)
                .await;
        }
    }
}
