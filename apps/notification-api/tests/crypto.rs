use chrono::{TimeZone, Utc};
use notification_api::crypto::TokenCipher;
use uuid::Uuid;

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
