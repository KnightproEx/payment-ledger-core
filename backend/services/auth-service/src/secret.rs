use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct JwkEntry {
    pub kid: String,
    pub kty: String,
    pub alg: String,
    pub r#use: String,
    pub n: String,
    pub p: String,
    pub q: String,
    // pub qi: String,
    pub d: String,
    // pub dp: String,
    // pub dq: String,
    pub e: String,
}

#[derive(Deserialize, Clone)]
pub struct Secret {
    pub jwk: JwkSecret,
}

#[derive(Deserialize, Clone)]
#[serde[rename_all = "kebab-case"]]
pub struct JwkSecret {
    pub signing_keys: Vec<JwkEntry>,
    pub current_kid: String,
}

#[derive(Deserialize, Clone)]
pub struct SecretRaw {
    pub jwk: JwkSecretRaw,
}

#[derive(Deserialize, Clone)]
#[serde[rename_all = "kebab-case"]]
pub struct JwkSecretRaw {
    pub signing_keys: String,
    pub current_kid: String,
}

impl SecretRaw {
    pub fn load_secret(&self) -> Secret {
        let keys: Vec<JwkEntry> =
            serde_json::from_str(&self.jwk.signing_keys).expect("Invalid signing-keys JSON");

        Secret {
            jwk: JwkSecret {
                signing_keys: keys,
                current_kid: self.jwk.current_kid.to_string(),
            },
        }
    }
}
