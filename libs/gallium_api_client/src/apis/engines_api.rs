// Generated from the Gallium OpenAPI specs. Do not edit.

use super::{ContentType, Error, configuration};
use crate::{apis::ResponseContent, models};
use reqwest;
use serde::{Deserialize, Serialize, de::Error as _};

/// struct for typed errors of method [`create_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateApplicationError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`create_engine_encryption_key`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateEngineEncryptionKeyError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status415(String),
    Status422(String),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`delete_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteApplicationError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`deploy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeployError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`discard_staged_changes`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DiscardStagedChangesError {
    Status400(),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`get_engine_status`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetEngineStatusError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`list_all_applications`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListAllApplicationsError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`put_application_spec`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PutApplicationSpecError {
    Status400(),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`put_file`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PutFileError {
    Status400(),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status415(String),
    Status422(String),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`remove_ingress`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoveIngressError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`restart_container`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RestartContainerError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`set_ingress`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SetIngressError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status415(String),
    Status422(String),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`set_inputs`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SetInputsError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status415(String),
    Status422(String),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`set_secret`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SetSecretError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status415(String),
    Status422(String),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`start_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StartApplicationError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

/// struct for typed errors of method [`stop_application`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StopApplicationError {
    Status400(models::AppErrorResponseBody),
    Status500(models::AppErrorResponseBody),
    Status404(models::AppErrorResponseBody),
    Status409(),
    DefaultResponse(models::ApiError),
    UnknownValue(serde_json::Value),
}

pub async fn create_application(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    body: &str,
    if_match: Option<&str>,
) -> Result<models::SagaSubmitted, Error<CreateApplicationError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_body_body = body;
    let p_header_if_match = if_match;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(param_value) = p_header_if_match {
        req_builder = req_builder.header("If-Match", param_value.to_string());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder
        .header(reqwest::header::CONTENT_TYPE, "application/yaml")
        .body(p_body_body.to_string());

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<CreateApplicationError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn create_engine_encryption_key(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    encryption_key_request: models::EncryptionKeyRequest,
) -> Result<models::EncryptionKey, Error<CreateEngineEncryptionKeyError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_body_encryption_key_request = encryption_key_request;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/encryption-keys",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder.json(&p_body_encryption_key_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::EncryptionKey`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::EncryptionKey`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<CreateEngineEncryptionKeyError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn delete_application(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
) -> Result<models::SagaSubmitted, Error<DeleteApplicationError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<DeleteApplicationError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn deploy(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
) -> Result<models::DeployResponse, Error<DeployError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/deploy",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::DeployResponse`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::DeployResponse`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<DeployError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn discard_staged_changes(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
) -> Result<models::SagaSubmitted, Error<DiscardStagedChangesError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/discard",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<DiscardStagedChangesError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn get_engine_status(
    configuration: &configuration::Configuration,
    engine_slug: &str,
) -> Result<models::EngineStatus, Error<GetEngineStatusError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;

    let uri_str = format!(
        "{}/api/engines/{engineSlug}/status",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::EngineStatus`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::EngineStatus`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<GetEngineStatusError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn list_all_applications(
    configuration: &configuration::Configuration,
    engine_slug: Option<&str>,
    phase: Option<models::Phase>,
    application_id: Option<&str>,
) -> Result<models::GlobalApplicationList, Error<ListAllApplicationsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_query_engine_slug = engine_slug;
    let p_query_phase = phase;
    let p_query_application_id = application_id;

    let uri_str = format!("{}/api/ce/applications", configuration.base_path);
    let mut req_builder = configuration.client.request(reqwest::Method::GET, &uri_str);

    if let Some(ref param_value) = p_query_engine_slug {
        req_builder = req_builder.query(&[("engineSlug", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_phase {
        req_builder = req_builder.query(&[("phase", &param_value.to_string())]);
    }
    if let Some(ref param_value) = p_query_application_id {
        req_builder = req_builder.query(&[("applicationId", &param_value.to_string())]);
    }
    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::GlobalApplicationList`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::GlobalApplicationList`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<ListAllApplicationsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn put_application_spec(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    body: &str,
    if_match: Option<&str>,
) -> Result<Option<models::SagaSubmitted>, Error<PutApplicationSpecError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_body_body = body;
    let p_header_if_match = if_match;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/spec",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(param_value) = p_header_if_match {
        req_builder = req_builder.header("If-Match", param_value.to_string());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder
        .header(reqwest::header::CONTENT_TYPE, "application/yaml")
        .body(p_body_body.to_string());

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if content.is_empty() {
            return Ok(None);
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content)
                .map(Some)
                .map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<PutApplicationSpecError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn put_file(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    key: &str,
    put_file_request: models::PutFileRequest,
) -> Result<Option<models::SagaSubmitted>, Error<PutFileError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_path_key = key;
    let p_body_put_file_request = put_file_request;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/files/{key}",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name),
        key = crate::apis::urlencode(p_path_key)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder.json(&p_body_put_file_request);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        if content.is_empty() {
            return Ok(None);
        }
        match content_type {
            ContentType::Json => serde_json::from_str(&content)
                .map(Some)
                .map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<PutFileError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn remove_ingress(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    ingress_name: &str,
) -> Result<models::SagaSubmitted, Error<RemoveIngressError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_path_ingress_name = ingress_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/ingresses/{ingressName}",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name),
        ingressName = crate::apis::urlencode(p_path_ingress_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::DELETE, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<RemoveIngressError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn restart_container(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    container_name: &str,
) -> Result<models::SagaSubmitted, Error<RestartContainerError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_path_container_name = container_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/containers/{containerName}/restart",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name),
        containerName = crate::apis::urlencode(p_path_container_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<RestartContainerError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn set_ingress(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    ingress_name: &str,
    body: Option<serde_json::Value>,
) -> Result<models::SagaSubmitted, Error<SetIngressError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_path_ingress_name = ingress_name;
    let p_body_body = body;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/ingresses/{ingressName}",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name),
        ingressName = crate::apis::urlencode(p_path_ingress_name)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder.json(&p_body_body);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<SetIngressError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn set_inputs(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    request_body: std::collections::HashMap<String, String>,
) -> Result<models::SagaSubmitted, Error<SetInputsError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_body_request_body = request_body;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/inputs",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::PATCH, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder.json(&p_body_request_body);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<SetInputsError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn set_secret(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
    key: &str,
    encrypted_value: models::EncryptedValue,
) -> Result<models::SagaSubmitted, Error<SetSecretError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;
    let p_path_key = key;
    let p_body_encrypted_value = encrypted_value;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/secrets/{key}",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name),
        key = crate::apis::urlencode(p_path_key)
    );
    let mut req_builder = configuration.client.request(reqwest::Method::PUT, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };
    req_builder = req_builder.json(&p_body_encrypted_value);

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<SetSecretError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn start_application(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
) -> Result<models::SagaSubmitted, Error<StartApplicationError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/start",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<StartApplicationError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}

pub async fn stop_application(
    configuration: &configuration::Configuration,
    engine_slug: &str,
    app_name: &str,
) -> Result<models::SagaSubmitted, Error<StopApplicationError>> {
    // add a prefix to parameters to efficiently prevent name collisions
    let p_path_engine_slug = engine_slug;
    let p_path_app_name = app_name;

    let uri_str = format!(
        "{}/api/ce/{engineSlug}/applications/{appName}/stop",
        configuration.base_path,
        engineSlug = crate::apis::urlencode(p_path_engine_slug),
        appName = crate::apis::urlencode(p_path_app_name)
    );
    let mut req_builder = configuration
        .client
        .request(reqwest::Method::POST, &uri_str);

    if let Some(ref user_agent) = configuration.user_agent {
        req_builder = req_builder.header(reqwest::header::USER_AGENT, user_agent.clone());
    }
    if let Some(ref token) = configuration.bearer_access_token {
        req_builder = req_builder.bearer_auth(token.to_owned());
    };

    let req = req_builder.build()?;
    let resp = configuration.client.execute(req).await?;

    let status = resp.status();
    let content_type = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let content_type = super::ContentType::from(content_type);

    if !status.is_client_error() && !status.is_server_error() {
        let content = resp.text().await?;
        match content_type {
            ContentType::Json => serde_json::from_str(&content).map_err(Error::from),
            ContentType::Text => {
                return Err(Error::from(serde_json::Error::custom(
                    "Received `text/plain` content type response that cannot be converted to `models::SagaSubmitted`",
                )));
            }
            ContentType::Unsupported(unknown_type) => {
                return Err(Error::from(serde_json::Error::custom(format!(
                    "Received `{unknown_type}` content type response that cannot be converted to `models::SagaSubmitted`"
                ))));
            }
        }
    } else {
        let content = resp.text().await?;
        let entity: Option<StopApplicationError> = serde_json::from_str(&content).ok();
        Err(Error::ResponseError(ResponseContent {
            status,
            content,
            entity,
        }))
    }
}
