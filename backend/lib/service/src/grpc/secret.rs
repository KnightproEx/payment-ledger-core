use config::Config;
use serde::{Deserialize, de::DeserializeOwned};
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct GrpcSecretConfig<C> {
    #[serde(flatten)]
    pub config: C,
}

impl<C: DeserializeOwned> GrpcSecretConfig<C> {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, config::ConfigError> {
        let path = path.as_ref();
        let config = Config::builder()
            .add_source(config::File::with_name(&path.display().to_string()))
            .build()?
            .try_deserialize::<GrpcSecretConfig<C>>()?;
        Ok(config)
    }
}
