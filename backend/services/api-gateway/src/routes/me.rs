use crate::{
    AppState,
    middleware::{AuthContext, auth_middleware},
};
use axum::{
    Extension, Json, Router, extract::State, http::StatusCode, middleware::from_fn_with_state,
    response::IntoResponse, routing::get,
};
use proto::user::{GetUserRequest, user_service_client::UserServiceClient};
use utoipa::ToSchema;

#[derive(Debug, Clone)]
pub struct MeRouter {
    pub prefix: String,
    pub state: AppState,
}

impl From<MeRouter> for Router {
    fn from(router: MeRouter) -> Self {
        let app = Router::new()
            .route("/", get(get_me))
            .route("/wallets", get(todo))
            .route("/transactions", get(todo))
            .with_state(router.state.clone());
        Router::new().nest(
            &router.prefix,
            app.layer(from_fn_with_state(router.state, auth_middleware)),
        )
    }
}

async fn todo() -> &'static str {
    "TODO:"
}

#[derive(serde::Serialize, ToSchema)]
struct MeResponse {
    pub id: String,
    pub email: String,
    pub username: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/me",
    tag = "me",
    responses(
        (status = 200, description = "Current user", body = MeResponse),
        (status = 401, description = "Unauthorized"),
        (status = 502, description = "Bad gateway")
    ),
    security(
        ("bearerAuth" = [])
    )
)]
#[axum::debug_handler]
async fn get_me(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
) -> Result<Json<MeResponse>, impl IntoResponse> {
    let mut client = match UserServiceClient::connect(state.config.remote.user_service).await {
        Ok(c) => c,
        Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string()).into_response()),
    };

    let response = match client
        .get_user(tonic::Request::new(GetUserRequest {
            user_id: ctx.user_id,
        }))
        .await
    {
        Ok(r) => r.into_inner(),
        Err(e) => return Err((StatusCode::UNAUTHORIZED, e.to_string()).into_response()),
    };

    Ok(Json(MeResponse {
        id: response.id,
        email: response.email,
        username: response.username,
    }))
}
