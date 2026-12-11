use crate::api::errors::ApiClientError;
use bon::Builder;
use chrono::{DateTime, Duration, Utc};
use gallium_api_client::apis::configuration::Configuration;
use gallium_api_client::apis::user_api;
use gallium_api_client::apis::{Error, user_api::RefreshAccessTokenError};
use gallium_api_client::models::{GalliumLoginResponse, GalliumTokenRequest};
use jwt_compact::{Claims, UntrustedToken};
use reqwest::StatusCode;
use tokio::sync::Mutex;

#[derive(Builder)]
pub struct AuthSession {
    refresh_token: String,
    org_slug: Option<String>,
    token_expiry_margin: Duration,
    #[builder(skip)]
    cached: Mutex<Option<CachedToken>>,
}

struct CachedToken {
    access_token: String,
    response: GalliumLoginResponse,
}

impl AuthSession {
    pub async fn refresh(
        &self,
        plain: &Configuration,
    ) -> Result<GalliumLoginResponse, ApiClientError> {
        let mut cached = self.cached.lock().await;
        let fetched = cached.insert(self.fetch_access_token(plain).await?);
        Ok(fetched.response.clone())
    }

    pub async fn token_response(
        &self,
        plain: &Configuration,
    ) -> Result<GalliumLoginResponse, ApiClientError> {
        let mut cached = self.cached.lock().await;
        if let Some(cached) = cached.as_ref() {
            return Ok(cached.response.clone());
        }
        let fetched = cached.insert(self.fetch_access_token(plain).await?);
        Ok(fetched.response.clone())
    }

    /// Read the session's access token, fetching one if not present or if the cached token is due for renewal
    pub async fn access_token(&self, plain: &Configuration) -> Result<String, ApiClientError> {
        let mut cached = self.cached.lock().await;
        if let Some(cached) = cached.as_ref()
            && token_renewal_due(&cached.access_token, Utc::now(), self.token_expiry_margin)
                == Some(false)
        {
            return Ok(cached.access_token.clone());
        }
        let fetched = cached.insert(self.fetch_access_token(plain).await?);
        Ok(fetched.access_token.clone())
    }

    async fn fetch_access_token(
        &self,
        plain: &Configuration,
    ) -> Result<CachedToken, ApiClientError> {
        let response = user_api::refresh_access_token(
            plain,
            GalliumTokenRequest {
                refresh_token: self.refresh_token.clone(),
                org_slug: self.org_slug.clone(),
            },
        )
        .await
        .map_err(|e| match e {
            Error::<RefreshAccessTokenError>::ResponseError(r)
                if r.status == StatusCode::UNAUTHORIZED =>
            {
                ApiClientError::SessionExpired
            }
            other => other.into(),
        })?;
        let access_token =
            response
                .access_token
                .clone()
                .ok_or(ApiClientError::ResponseMissingField {
                    field: "accessToken",
                })?;
        Ok(CachedToken {
            access_token,
            response,
        })
    }
}

fn token_renewal_due(token: &str, now: DateTime<Utc>, margin: Duration) -> Option<bool> {
    let token: Claims<_> = UntrustedToken::new(token)
        .ok()?
        .deserialize_claims_unchecked::<serde_json::Value>()
        .ok()?;

    let expiry = token.expiration?;
    let renewal_due_at = expiry.checked_sub_signed(margin)?;

    Some(now > renewal_due_at)
}
