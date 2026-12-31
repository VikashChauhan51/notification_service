use chrono::{DateTime, Utc};
use notification_domain::{Validate, entities::subscription::Subscription};
use uuid::Uuid;

use crate::{
    common::errors::CommonHttpError, crypto::TokenCipher,
    features::subscriptions::create::request::ValidatedCreateRequest,
};

pub fn to_entity(
    request: ValidatedCreateRequest,
    cipher: &TokenCipher,
    id: Uuid,
    created_at: DateTime<Utc>,
) -> Result<Subscription, CommonHttpError> {
    let opaque_token = request
        .body
        .opaque_token
        .as_deref()
        .map(|token| cipher.encrypt(token, request.tenant_id, id, created_at))
        .transpose()
        .map_err(|_| CommonHttpError::token_encryption_failed())?;

    let subscription = Subscription {
        id,
        tenant_id: request.tenant_id,
        origin: request.body.origin,
        r#type: request.body.r#type,
        callback_url: request.body.callback_url,
        opaque_token,
        created_at,
        updated_at: None,
        status: "active".to_owned(),
    };
    subscription
        .validate()
        .map_err(CommonHttpError::validation)?;

    Ok(subscription)
}
