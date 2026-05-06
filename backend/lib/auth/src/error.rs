use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Invalid token")]
    InvalidToken,
    #[error("Token creation failed")]
    TokenCreation,
    #[error("Signing key creation failed")]
    SigningKey,
}
