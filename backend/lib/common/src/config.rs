use serde::de::DeserializeOwned;
use std::fs;
use std::path::Path;

use crate::ConfigError;

pub fn load_config<C: DeserializeOwned, P: AsRef<Path>>(path: P) -> Result<C, ConfigError> {
    let content = fs::read_to_string(path)?;
    let config: C = serde_yaml::from_str(&content)?;
    Ok(config)
}
