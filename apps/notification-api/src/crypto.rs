use std::{env, sync::Arc};

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit, OsRng, Payload, rand_core::RngCore},
};
use base64::{Engine, engine::general_purpose::STANDARD, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

const KEY_ENVIRONMENT_VARIABLE: &str = "CALLBACK_TOKEN_ENCRYPTION_KEY";
const ENVELOPE_VERSION: u8 = 1;
const NONCE_LENGTH: usize = 12;

#[derive(Clone)]
pub struct TokenCipher {
    key: Arc<[u8; 32]>,
}

#[derive(Debug, Error)]
pub enum TokenCipherError {
    #[error("CALLBACK_TOKEN_ENCRYPTION_KEY is required")]
    MissingKey,
    #[error("CALLBACK_TOKEN_ENCRYPTION_KEY must be base64-encoded")]
    InvalidKeyEncoding,
    #[error("CALLBACK_TOKEN_ENCRYPTION_KEY must decode to exactly 32 bytes")]
    InvalidKeyLength,
    #[error("callback token encryption failed")]
    EncryptionFailed,
    #[error("secure random nonce generation failed")]
    RandomnessFailed,
    #[error("callback token envelope is invalid")]
    InvalidEnvelope,
    #[error("callback token envelope version is unsupported")]
    UnsupportedEnvelopeVersion,
    #[error("callback token authentication failed")]
    AuthenticationFailed,
    #[error("callback token plaintext is not valid UTF-8")]
    InvalidPlaintext,
}

impl TokenCipher {
    pub fn from_env() -> Result<Self, TokenCipherError> {
        let encoded_key =
            env::var(KEY_ENVIRONMENT_VARIABLE).map_err(|_| TokenCipherError::MissingKey)?;
        let key = STANDARD
            .decode(encoded_key)
            .map_err(|_| TokenCipherError::InvalidKeyEncoding)?;
        let key: [u8; 32] = key
            .try_into()
            .map_err(|_| TokenCipherError::InvalidKeyLength)?;

        Ok(Self::new(key))
    }

    pub fn new(key: [u8; 32]) -> Self {
        Self { key: Arc::new(key) }
    }

    pub fn encrypt(
        &self,
        plaintext: &str,
        tenant_id: Uuid,
        subscription_id: Uuid,
        created_at: DateTime<Utc>,
    ) -> Result<String, TokenCipherError> {
        let cipher = Aes256Gcm::new_from_slice(self.key.as_ref())
            .map_err(|_| TokenCipherError::EncryptionFailed)?;
        let mut nonce_bytes = [0; NONCE_LENGTH];
        OsRng
            .try_fill_bytes(&mut nonce_bytes)
            .map_err(|_| TokenCipherError::RandomnessFailed)?;
        let nonce = Nonce::from_slice(&nonce_bytes);
        let aad = associated_data(tenant_id, subscription_id, created_at);
        let ciphertext = cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: plaintext.as_bytes(),
                    aad: &aad,
                },
            )
            .map_err(|_| TokenCipherError::EncryptionFailed)?;

        let mut envelope = Vec::with_capacity(1 + NONCE_LENGTH + ciphertext.len());
        envelope.push(ENVELOPE_VERSION);
        envelope.extend_from_slice(&nonce_bytes);
        envelope.extend_from_slice(&ciphertext);

        Ok(URL_SAFE_NO_PAD.encode(envelope))
    }

    pub fn decrypt(
        &self,
        envelope: &str,
        tenant_id: Uuid,
        subscription_id: Uuid,
        created_at: DateTime<Utc>,
    ) -> Result<String, TokenCipherError> {
        let envelope = URL_SAFE_NO_PAD
            .decode(envelope)
            .map_err(|_| TokenCipherError::InvalidEnvelope)?;

        if envelope.len() < 1 + NONCE_LENGTH + 16 {
            return Err(TokenCipherError::InvalidEnvelope);
        }
        if envelope[0] != ENVELOPE_VERSION {
            return Err(TokenCipherError::UnsupportedEnvelopeVersion);
        }

        let nonce = Nonce::from_slice(&envelope[1..1 + NONCE_LENGTH]);
        let aad = associated_data(tenant_id, subscription_id, created_at);
        let cipher = Aes256Gcm::new_from_slice(self.key.as_ref())
            .map_err(|_| TokenCipherError::AuthenticationFailed)?;
        let plaintext = cipher
            .decrypt(
                nonce,
                Payload {
                    msg: &envelope[1 + NONCE_LENGTH..],
                    aad: &aad,
                },
            )
            .map_err(|_| TokenCipherError::AuthenticationFailed)?;

        String::from_utf8(plaintext).map_err(|_| TokenCipherError::InvalidPlaintext)
    }
}

fn associated_data(tenant_id: Uuid, subscription_id: Uuid, created_at: DateTime<Utc>) -> [u8; 40] {
    let mut aad = [0; 40];
    aad[..16].copy_from_slice(tenant_id.as_bytes());
    aad[16..32].copy_from_slice(subscription_id.as_bytes());
    aad[32..].copy_from_slice(&created_at.timestamp_micros().to_be_bytes());
    aad
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn encrypts_and_decrypts_with_the_same_tenant_and_creation_time() {
        let cipher = TokenCipher::new([7; 32]);
        let tenant_id = Uuid::new_v4();
        let subscription_id = Uuid::new_v4();
        let created_at = Utc.timestamp_micros(1_735_000_000_000_000).unwrap();

        let encrypted = cipher
            .encrypt("sensitive-token", tenant_id, subscription_id, created_at)
            .unwrap();

        assert_ne!(encrypted, "sensitive-token");
        assert_eq!(
            cipher
                .decrypt(&encrypted, tenant_id, subscription_id, created_at)
                .unwrap(),
            "sensitive-token"
        );
    }

    #[test]
    fn rejects_ciphertext_with_different_associated_data() {
        let cipher = TokenCipher::new([7; 32]);
        let tenant_id = Uuid::new_v4();
        let subscription_id = Uuid::new_v4();
        let created_at = Utc.timestamp_micros(1_735_000_000_000_000).unwrap();
        let encrypted = cipher
            .encrypt("sensitive-token", tenant_id, subscription_id, created_at)
            .unwrap();

        assert!(
            cipher
                .decrypt(&encrypted, Uuid::new_v4(), subscription_id, created_at)
                .is_err()
        );
    }
}
