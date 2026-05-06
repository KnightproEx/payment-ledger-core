use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct ServiceConfig {
    pub auth: AuthConfig,
}

#[derive(Deserialize, Clone)]
#[serde[rename_all = "kebab-case"]]
pub struct AuthConfig {
    pub access_token_expiration: usize,
    pub refresh_token_expiration: usize,
}
