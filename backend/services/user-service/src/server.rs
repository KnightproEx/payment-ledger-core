use crate::config::ServiceConfig;
use crate::models::{UserDto, UserIdDto};
use proto::auth::auth_service_client::AuthServiceClient;
use proto::auth::{CreateCredentialsRequest, SubjectType};
use proto::user::user_service_server::UserService;
use proto::user::{
    CreateUserRequest, GetUserIdRequest, GetUserIdResponse, GetUserRequest, TokenPair, User,
};
use proto::wallet::CreateWalletRequest;
use proto::wallet::wallet_service_client::WalletServiceClient;
use sqlx::PgPool;
use tonic::{Request, Response, Status};
use uuid::Uuid;

#[derive(Clone)]
pub struct UserServer {
    pub pg_pool: PgPool,
    pub config: ServiceConfig,
}

#[tonic::async_trait]
impl UserService for UserServer {
    async fn create_user(
        &self,
        request: Request<CreateUserRequest>,
    ) -> Result<Response<TokenPair>, Status> {
        let req = request.into_inner();
        let mut auth_client = AuthServiceClient::connect(self.config.remote.auth_service.clone())
            .await
            .map_err(|_| Status::unavailable("Failed to reach auth service"))?;
        let mut wallet_client =
            WalletServiceClient::connect(self.config.remote.wallet_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach wallet service"))?;

        let query = "INSERT INTO users (email, username, phone_no)
                    VALUES ($1, $2, $3) RETURNING id";

        let user = sqlx::query_as::<_, UserIdDto>(query)
            .bind(&req.email)
            .bind(&req.username)
            .bind(&req.phone_no)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("User creation failed: {}", e)))?;

        let token_pair = auth_client
            .create_credentials(CreateCredentialsRequest {
                subject_id: user.id.to_string(),
                subject_type: SubjectType::User.into(),
                login_id: req.email,
                password: req.password,
            })
            .await
            .map_err(|e| Status::internal(format!("Failed to create credentials: {}", e)))?
            .get_ref()
            .clone();

        let _ = wallet_client
            .create_wallet(CreateWalletRequest {
                user_id: user.id.to_string(),
                currency_code: "USD".to_owned(),
            })
            .await
            .map_err(|e| Status::internal(format!("Failed to create wallet: {}", e)))?;

        Ok(Response::new(TokenPair {
            access_token: token_pair.access_token,
            refresh_token: token_pair.refresh_token,
            access_expires_at: token_pair.access_expires_at,
            refresh_expires_at: token_pair.refresh_expires_at,
        }))
    }

    async fn get_user(&self, request: Request<GetUserRequest>) -> Result<Response<User>, Status> {
        let req = request.into_inner();
        let user_id = Uuid::parse_str(&req.user_id)
            .map_err(|_| Status::invalid_argument("Invalid user_id"))?;

        let query = "SELECT id, email, username FROM users
                    WHERE id = $1";

        let user = sqlx::query_as::<_, UserDto>(query)
            .bind(user_id)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrive user: {}", e)))?;

        Ok(Response::new(User {
            id: user.id.into(),
            email: user.email,
            username: user.username,
        }))
    }

    async fn get_user_id(
        &self,
        request: Request<GetUserIdRequest>,
    ) -> Result<Response<GetUserIdResponse>, Status> {
        let req = request.into_inner();

        let query = "SELECT id, email, username FROM users
                    WHERE phone_no = $1";

        let user = sqlx::query_as::<_, UserDto>(query)
            .bind(&req.phone_no)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrive user: {}", e)))?;

        Ok(Response::new(GetUserIdResponse {
            user_id: user.id.to_string(),
        }))
    }
}
