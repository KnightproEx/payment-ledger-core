use crate::AppState;
use axum::{Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::post};
use axum_cookie::{CookieManager, cookie::Cookie, prelude::SameSite};
use chrono::DateTime;
use proto::{
    auth::{SubjectType, auth_service_client::AuthServiceClient},
    user::{CreateUserRequest, user_service_client::UserServiceClient},
};
use std::time::Duration;
use utoipa::ToSchema;

#[derive(Debug, Clone)]
pub struct AuthRouter {
    pub prefix: String,
    pub state: AppState,
}

impl From<AuthRouter> for Router {
    fn from(router: AuthRouter) -> Self {
        let app = Router::new()
            .route("/register", post(register))
            .route("/login", post(login))
            .route("/logout", post(logout))
            .with_state(router.state.clone());
        Router::new().nest(&router.prefix, app)
    }
}

#[derive(serde::Deserialize, ToSchema)]
struct RegisterRequest {
    email: String,
    username: String,
    phone_no: String,
    password: String,
}

#[derive(serde::Deserialize, ToSchema)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(serde::Serialize, ToSchema)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub access_expires_at: i64,
    pub refresh_expires_at: i64,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "auth",
    request_body(content = RegisterRequest),
    responses(
        (status = 200, description = "JWT Token", body = TokenResponse),
        (status = 502, description = "Bad gateway")
    ),
)]
#[axum::debug_handler]
async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<TokenResponse>, impl IntoResponse> {
    let mut user_client = match UserServiceClient::connect(state.config.remote.user_service).await {
        Ok(c) => c,
        Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string()).into_response()),
    };

    let response = match user_client
        .create_user(tonic::Request::new(CreateUserRequest {
            email: payload.email,
            username: payload.username,
            phone_no: payload.phone_no,
            password: payload.password,
        }))
        .await
    {
        Ok(r) => r.into_inner(),
        Err(e) => return Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()),
    };

    Ok(Json(TokenResponse {
        access_token: response.access_token,
        refresh_token: response.refresh_token,
        access_expires_at: response.refresh_expires_at,
        refresh_expires_at: response.refresh_expires_at,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "auth",
    request_body(content = LoginRequest),
    responses(
        (status = 200, description = "JWT Token", body = TokenResponse),
        (status = 401, description = "Unauthorized"),
        (status = 502, description = "Bad gateway")
    ),
)]
#[axum::debug_handler]
async fn login(
    cookie: CookieManager,
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<TokenResponse>, impl IntoResponse> {
    let mut client = match AuthServiceClient::connect(state.config.remote.auth_service).await {
        Ok(c) => c,
        Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string()).into_response()),
    };

    let response = match client
        .login(tonic::Request::new(proto::auth::LoginRequest {
            login_id: payload.email.clone(),
            password: payload.password.clone(),
            subject_type: SubjectType::User.into(),
        }))
        .await
    {
        Ok(r) => r.into_inner(),
        Err(e) => return Err((StatusCode::UNAUTHORIZED, e.to_string()).into_response()),
    };

    let mut access_cookie = Cookie::new("access_token", response.access_token.clone());
    let access_expires = DateTime::from_timestamp(response.access_expires_at, 0).unwrap();
    let ae = access_expires.format("%Y-%m-%d %H:%M:%S").to_string();
    access_cookie.set_expires(ae);
    access_cookie.set_http_only(true);
    access_cookie.set_secure(true);
    access_cookie.set_path("/");
    access_cookie.set_same_site(SameSite::None);
    cookie.add(access_cookie);

    let mut refresh_cookie = Cookie::new("refresh_token", response.refresh_token.clone());
    let refresh_expires = DateTime::from_timestamp(response.refresh_expires_at, 0).unwrap();
    let re = refresh_expires.format("%Y-%m-%d %H:%M:%S").to_string();
    refresh_cookie.set_expires(re);
    refresh_cookie.set_http_only(true);
    refresh_cookie.set_secure(true);
    refresh_cookie.set_path("/");
    refresh_cookie.set_same_site(SameSite::None);
    cookie.add(refresh_cookie);

    Ok(Json(TokenResponse {
        access_token: response.access_token,
        refresh_token: response.refresh_token,
        access_expires_at: response.refresh_expires_at,
        refresh_expires_at: response.refresh_expires_at,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout",
    tag = "auth",
    responses(
        (status = 200, description = "Ok", body = ()),
    ),
)]
async fn logout(cookie: CookieManager) -> Result<Json<()>, ()> {
    let mut access_cookie = Cookie::new("access_token", "");
    access_cookie.set_max_age(Duration::from_secs(0));
    access_cookie.set_http_only(true);
    access_cookie.set_secure(true);
    access_cookie.set_path("/");
    access_cookie.set_same_site(SameSite::None);
    cookie.add(access_cookie);

    let mut refresh_cookie = Cookie::new("refresh_token", "");
    refresh_cookie.set_max_age(Duration::from_secs(0));
    refresh_cookie.set_http_only(true);
    refresh_cookie.set_secure(true);
    refresh_cookie.set_path("/");
    refresh_cookie.set_same_site(SameSite::None);
    cookie.add(refresh_cookie);

    Ok(Json(()))
}
