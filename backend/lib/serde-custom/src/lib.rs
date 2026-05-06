use serde::{Deserialize, Deserializer};
use tonic::transport::Uri;

pub fn deserialize_uri<'de, D>(deserializer: D) -> Result<Uri, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    s.parse::<Uri>().map_err(serde::de::Error::custom)
}
