use config::Config;
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RestServiceConfig {
    pub server: ServerConfig,
    pub remote: RemoteConfig,
}

impl RestServiceConfig {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, config::ConfigError> {
        let path = path.as_ref();
        let config = Config::builder()
            .add_source(config::File::with_name(&path.display().to_string()))
            .build()?
            .try_deserialize::<RestServiceConfig>()?;
        Ok(config)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RemoteConfig {
    pub auth_service: String,
    pub user_service: String,
    pub wallet_service: String,
    pub transaction_service: String,
}
