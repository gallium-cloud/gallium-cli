use crate::api::{ApiClient, path_param};
use crate::task_common::error::{EncryptionKeyInvalidSnafu, EncryptionSnafu, TaskError};
use base64::Engine;
use gallium_api_client::apis::configuration_api;
use gallium_api_client::models::{EncryptedValue, EncryptionKeyRequest};
use snafu::ResultExt;

const KEY_LIFETIME: chrono::Duration = chrono::Duration::hours(2);

pub async fn encrypt_for_engine(
    api_client: &ApiClient,
    engine: &str,
    plaintext: &[u8],
) -> Result<EncryptedValue, TaskError> {
    let request = EncryptionKeyRequest {
        expiration: Some((chrono::Utc::now() + KEY_LIFETIME).fixed_offset()),
    };
    let key = configuration_api::create_engine_encryption_key(
        api_client.config(),
        path_param(engine)?,
        request,
    )
    .await?;
    let ciphertext = encrypt(&key.recipient, plaintext)?;
    Ok(EncryptedValue::new(
        key.key_id,
        base64::engine::general_purpose::STANDARD.encode(ciphertext),
    ))
}

#[expect(deprecated)]
fn encrypt(recipient: &str, plaintext: &[u8]) -> Result<Vec<u8>, TaskError> {
    let recipient: age::x25519::Recipient = recipient
        .parse()
        .map_err(|reason: &str| EncryptionKeyInvalidSnafu { reason }.build())?;
    age::encrypt(&recipient, plaintext).context(EncryptionSnafu)
}
