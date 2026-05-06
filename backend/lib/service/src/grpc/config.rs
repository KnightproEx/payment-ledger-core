use config::Config;
use serde::{Deserialize, de::DeserializeOwned};
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GrpcServiceConfig<C> {
    pub database: Option<DatabaseConfig>,
    pub server: ServerConfig,
    #[serde(flatten)]
    pub config: C,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub name: String,
    pub username: String,
    pub password: String,
    #[serde(default = "default_max_open_conns")]
    pub max_open_conns: u32,
    #[serde(default = "default_conn_max_lifetime_secs")]
    pub conn_max_lifetime_secs: u64,
}

fn default_max_open_conns() -> u32 {
    5
}

fn default_conn_max_lifetime_secs() -> u64 {
    1800
}

impl<C: DeserializeOwned> GrpcServiceConfig<C> {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, config::ConfigError> {
        let path = path.as_ref();
        let config = Config::builder()
            .add_source(config::File::with_name(&path.display().to_string()))
            .build()?
            .try_deserialize::<GrpcServiceConfig<C>>()?;
        Ok(config)
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}
