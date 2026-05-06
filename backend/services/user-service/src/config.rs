use serde::Deserialize;
use serde_custom::deserialize_uri;
use tonic::transport::Uri;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ServiceConfig {
    pub remote: RemoteConfig,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct RemoteConfig {
    #[serde(deserialize_with = "deserialize_uri")]
    pub auth_service: Uri,

    #[serde(deserialize_with = "deserialize_uri")]
    pub wallet_service: Uri,
}
