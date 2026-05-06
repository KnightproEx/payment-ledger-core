use crate::config::ServiceConfig;
use crate::models::{CredentialsDto, SubjectType};
use crate::secret::Secret;
use auth::{AuthError, JwtKey, create_jwt, hash_password, jwk_to_rsa_private_key, verify_password};
use proto::auth::auth_service_server::AuthService;
use proto::auth::{
    CreateCredentialsRequest, GetJwkRequest, GetJwkResponse, Jwk, LoginRequest, RefreshRequest,
    TokenPair,
};
use sqlx::PgPool;
use tonic::{Request, Response, Status};
use uuid::Uuid;

#[derive(Clone)]
pub struct AuthServer {
    pub pg_pool: PgPool,
    pub config: ServiceConfig,
    pub secret: Secret,
}

impl AuthServer {
    fn get_current_signing_key(&self) -> Option<JwtKey> {
        let entry = self
            .secret
            .jwk
            .signing_keys
            .iter()
            .find(|k| k.kid == self.secret.jwk.current_kid)?;

        let private_pem = jwk_to_rsa_private_key(&entry.n, &entry.e, &entry.d, &entry.p, &entry.q);

        Some(JwtKey {
            kid: entry.kid.clone(),
            private_key_pem: private_pem.ok()?,
        })
    }

    async fn generate_token_pair(
        &self,
        user_id: &str,
        role_id: &str,
    ) -> Result<TokenPair, AuthError> {
        let signing_key = self.get_current_signing_key();

        let now = chrono::Utc::now().timestamp() as usize;
        let access_exp = now + self.config.auth.access_token_expiration;
        let refresh_exp = now + self.config.auth.refresh_token_expiration;

        if let Some(signing_key) = signing_key {
            let access_token = create_jwt(&signing_key, user_id, role_id, access_exp)?;

            let refresh_token = create_jwt(&signing_key, user_id, role_id, refresh_exp)?;

            return Ok(TokenPair {
                access_token,
                refresh_token,
                access_expires_at: access_exp as i64,
                refresh_expires_at: refresh_exp as i64,
            });
        }

        Err(AuthError::SigningKey)
    }
}

#[tonic::async_trait]
impl AuthService for AuthServer {
    async fn get_jwk(&self, _: Request<GetJwkRequest>) -> Result<Response<GetJwkResponse>, Status> {
        let keys = &self.secret.jwk.signing_keys;

        let jwks = keys
            .iter()
            .map(|k| Jwk {
                kid: k.kid.clone(),
                alg: k.alg.clone(),
                kty: k.kty.clone(),
                r#use: k.r#use.clone(),
                n: k.n.clone(),
                e: k.e.clone(),
            })
            .collect();

        Ok(Response::new(GetJwkResponse { keys: jwks }))
    }

    async fn create_credentials(
        &self,
        request: Request<CreateCredentialsRequest>,
    ) -> Result<Response<TokenPair>, Status> {
        let req = request.into_inner();
        let hash = hash_password(&req.password);
        let subject_id = Uuid::parse_str(&req.subject_id)
            .map_err(|_| Status::invalid_argument("Invalid subject_id"))?;
        let subject_type = SubjectType::try_from(req.subject_type)
            .map_err(|_| Status::invalid_argument("Invalid subject_type"))?;

        let query = "INSERT INTO credentials (subject_id, subject_type, login_id, password_hash) 
                    VALUES ($1, $2, $3, $4)";

        let _ = sqlx::query(query)
            .bind(subject_id)
            .bind(subject_type.clone())
            .bind(&req.login_id)
            .bind(hash)
            .execute(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to create credentials: {}", e)))?;

        let token_pair = self
            .generate_token_pair(&req.subject_id, subject_type.as_str_name())
            .await
            .map_err(|e| Status::internal(format!("Failed to generate token: {}", e)))?;

        Ok(Response::new(token_pair))
    }

    async fn login(&self, request: Request<LoginRequest>) -> Result<Response<TokenPair>, Status> {
        let req = request.into_inner();
        let subject_type = SubjectType::try_from(req.subject_type)
            .map_err(|_| Status::invalid_argument("Invalid subject_type"))?;

        let query = "SELECT subject_id, password_hash FROM credentials
                    WHERE login_id = $1 AND subject_type = $2";

        let credentials = sqlx::query_as::<_, CredentialsDto>(query)
            .bind(&req.login_id)
            .bind(subject_type.clone())
            .fetch_optional(&self.pg_pool)
            .await;

        let credentials = match credentials {
            Ok(Some(c)) => c,
            _ => return Err(Status::unauthenticated("Invalid credentials")),
        };

        if !verify_password(&req.password, &credentials.password_hash) {
            return Err(Status::unauthenticated("Invalid credentials"));
        }

        let token_pair = self
            .generate_token_pair(
                &credentials.subject_id.to_string(),
                subject_type.as_str_name(),
            )
            .await
            .map_err(|e| Status::internal(format!("Token generation failed: {}", e)))?;

        Ok(Response::new(token_pair))
    }

    async fn refresh(
        &self,
        request: Request<RefreshRequest>,
    ) -> Result<Response<TokenPair>, Status> {
        let req = request.into_inner();

        Ok(Response::new(TokenPair {
            access_token: req.refresh_token,
            refresh_token: "test".into(),
            access_expires_at: 3600,
            refresh_expires_at: 36000,
        }))
    }
}
