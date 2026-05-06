use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct ServiceConfig {
    pub tigerbeetle: TigerbeetleConfig,
}

#[derive(Deserialize, Clone)]
pub struct TigerbeetleConfig {
    pub host: String,
    pub port: u16,
}
