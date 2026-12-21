use age::x25519::Identity;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

/// An engine's encryption key, to read what the CLI encrypted for the engine
pub struct EngineKey(Identity);

impl EngineKey {
    #[expect(deprecated)]
    pub fn generate() -> Self {
        Self(Identity::generate())
    }

    pub fn recipient(&self) -> String {
        self.0.to_public().to_string()
    }

    pub fn decrypt_payload(&self, request: &Value) -> Vec<u8> {
        let payload = request["encryptedPayloadBase64"].as_str().unwrap();
        age::decrypt(&self.0, &STANDARD.decode(payload).unwrap()).unwrap()
    }
}
