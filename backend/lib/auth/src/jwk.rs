use std::error::Error;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rsa::pkcs8::EncodePrivateKey;
use rsa::{BigUint, RsaPrivateKey};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

#[derive(Clone, Debug)]
pub struct Jwk {
    pub kid: String,
    pub kty: String,
    pub alg: String,
    pub r#use: String,
    pub n: String,
    pub e: String,
}

#[derive(Clone, Debug)]
pub struct JwkCache {
    inner: Arc<RwLock<HashMap<String, Jwk>>>,
}

impl Default for JwkCache {
    fn default() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl JwkCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn get(&self, kid: &str) -> Option<Jwk> {
        let map = self.inner.read().await;
        map.get(kid).cloned()
    }

    pub async fn replace_all(&self, entries: Vec<Jwk>) {
        let mut new_map = HashMap::with_capacity(entries.len());
        for e in entries {
            new_map.insert(e.kid.clone(), e);
        }

        let mut map = self.inner.write().await;
        *map = new_map; // atomic swap
    }

    pub async fn is_empty(&self) -> bool {
        self.inner.read().await.is_empty()
    }
}

pub fn jwk_to_rsa_private_key(
    n: &str,
    e: &str,
    d: &str,
    p: &str,
    q: &str,
    // _dp: &str,
    // _dq: &str,
    // _qi: &str,
) -> Result<String, Box<dyn Error>> {
    let n = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(n)?);
    let e = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(e)?);
    let d = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(d)?);
    let p = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(p)?);
    let q = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(q)?);
    // let dp = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(dp)?);
    // let dq = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(dq)?);
    // let qi = BigUint::from_bytes_be(&URL_SAFE_NO_PAD.decode(qi)?);

    let key = RsaPrivateKey::from_components(n, e, d, vec![p, q])?;
    Ok(key.to_pkcs8_pem(Default::default())?.to_string())
}
