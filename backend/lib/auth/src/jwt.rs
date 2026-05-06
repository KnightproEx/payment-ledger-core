use jsonwebtoken::{
    Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, decode_header, encode,
};
use serde::{Deserialize, Serialize};

use crate::{AuthError, JwkCache};

#[derive(Debug, Clone)]
pub struct JwtKey {
    pub kid: String,
    pub private_key_pem: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
}

pub fn create_jwt(
    key: &JwtKey,
    user_id: &str,
    role: &str,
    exp: usize,
) -> Result<String, AuthError> {
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp,
    };

    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(key.kid.clone());

    encode(
        &header,
        &claims,
        &EncodingKey::from_rsa_pem(key.private_key_pem.as_bytes())
            .map_err(|_| AuthError::TokenCreation)?,
    )
    .map_err(|_| AuthError::TokenCreation)
}

pub async fn verify_jwt(token: &str, cache: &JwkCache) -> Result<Claims, AuthError> {
    let header = decode_header(token).map_err(|_| AuthError::InvalidToken)?;
    let kid = header
        .kid
        .ok_or("Missing kid")
        .map_err(|_| AuthError::InvalidToken)?;

    if let Some(jwk) = cache.get(&kid).await {
        let key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e)
            .map_err(|_| AuthError::InvalidToken)?;
        let decoded = decode::<Claims>(token, &key, &Validation::new(Algorithm::RS256))
            .map_err(|_| AuthError::InvalidToken)?;
        return Ok(decoded.claims);
    }

    Err(AuthError::InvalidToken)
}
