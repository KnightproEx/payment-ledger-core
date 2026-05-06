use crate::{
    AppState,
    middleware::{AuthContext, auth_middleware},
};
use axum::{
    Extension, Json, Router, extract::State, http::StatusCode, middleware::from_fn_with_state,
    response::IntoResponse, routing::get,
};
use proto::wallet::wallet_service_client::WalletServiceClient;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone)]
pub struct WalletRouter {
    pub prefix: String,
    pub state: AppState,
}

impl From<WalletRouter> for Router {
    fn from(router: WalletRouter) -> Self {
        let app = Router::new()
            .route("/balance", get(get_balance))
            .with_state(router.state.clone());
        Router::new().nest(
            &router.prefix,
            app.layer(from_fn_with_state(router.state, auth_middleware)),
        )
    }
}

// #[derive(Deserialize, ToSchema)]
// struct GetBalanceResquest {
//     currency_code: String,
// }

#[derive(Serialize, ToSchema)]
struct GetBalanceResponse {
    available_balance: i64,
    pending_balance: i64,
}

impl From<proto::wallet::Balance> for GetBalanceResponse {
    fn from(value: proto::wallet::Balance) -> Self {
        Self {
            available_balance: value.available_balance,
            pending_balance: value.pending_balance,
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/wallets/balance",
    tag = "wallets",
    responses(
        (status = 200, description = "Current balance", body = GetBalanceResponse),
        (status = 401, description = "Unauthorized"),
        (status = 502, description = "Bad gateway")
    ),
    security(
        ("bearerAuth" = [])
    )
)]
#[axum::debug_handler]
async fn get_balance(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
) -> Result<Json<GetBalanceResponse>, impl IntoResponse> {
    let mut client = match WalletServiceClient::connect(state.config.remote.wallet_service).await {
        Ok(c) => c,
        Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string()).into_response()),
    };

    let response = match client
        .get_balance(tonic::Request::new(proto::wallet::GetBalanceRequest {
            user_id: ctx.user_id,
            currency_code: "USD".to_owned(),
        }))
        .await
    {
        Ok(r) => r.into_inner(),
        Err(e) => return Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response()),
    };

    Ok(Json(GetBalanceResponse::from(response)))
}
