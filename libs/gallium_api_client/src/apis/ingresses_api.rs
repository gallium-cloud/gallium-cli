// Generated from the Gallium OpenAPI specs. Do not edit.

use super::{ContentType, Error, configuration};
use crate::{apis::ResponseContent, models};
use reqwest;
use serde::{Deserialize, Serialize, de::Error as _};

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
