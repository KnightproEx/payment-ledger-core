use crate::{
    AppState,
    middleware::{AuthContext, auth_middleware},
};
use axum::{
    Extension, Json, Router, extract::State, http::StatusCode, middleware::from_fn_with_state,
    response::IntoResponse, routing::post,
};
use proto::transaction::transaction_service_client::TransactionServiceClient;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct TransactionRouter {
    pub prefix: String,
    pub state: AppState,
}

impl From<TransactionRouter> for Router {
    fn from(router: TransactionRouter) -> Self {
        let app = Router::new()
            .route("/p2p", post(create_p2p_transfer))
            .route("/top-up", post(top_up))
            .with_state(router.state.clone());
        Router::new().nest(
            &router.prefix,
            app.layer(from_fn_with_state(router.state, auth_middleware)),
        )
    }
}

#[derive(Deserialize, ToSchema)]
struct CreateP2pTransferRequest {
    idempotency_key: String,
    amount: u64,
    currency_code: String,
    destination_phone_no: String,
}

#[derive(Serialize, ToSchema)]
struct CreateP2pTransferResponse {}

#[utoipa::path(
    post,
    path = "/api/v1/transactions/p2p",
    tag = "transactions",
    request_body(content = CreateP2pTransferRequest),
    responses(
        (status = 200, description = "P2p", body = CreateP2pTransferResponse),
        (status = 401, description = "Unauthorized"),
        (status = 502, description = "Bad gateway")
    ),
)]
#[axum::debug_handler]
async fn create_p2p_transfer(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(payload): Json<CreateP2pTransferRequest>,
) -> Result<Json<CreateP2pTransferResponse>, impl IntoResponse> {
    let mut client =
        match TransactionServiceClient::connect(state.config.remote.transaction_service).await {
            Ok(c) => c,
            Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string()).into_response()),
        };

    let idempotency_key = Uuid::parse_str(&payload.idempotency_key).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            "Invalid idempotency_key".to_owned(),
        )
            .into_response()
    })?;

    let _ = match client
        .create_p2p_transfer(tonic::Request::new(
            proto::transaction::CreateP2pTransferRequest {
                idempotency_key: idempotency_key.to_string(),
                amount: payload.amount,
                currency_code: payload.currency_code,
                source_user_id: ctx.user_id,
                destination_phone_no: payload.destination_phone_no,
            },
        ))
        .await
    {
        Ok(r) => r.into_inner(),
        Err(e) => return Err((StatusCode::UNAUTHORIZED, e.to_string()).into_response()),
    };

    Ok(Json(CreateP2pTransferResponse {}))
}

#[derive(Deserialize, ToSchema)]
struct TopUpRequest {
    idempotency_key: String,
    amount: u64,
    currency_code: String,
}

#[derive(Serialize, ToSchema)]
struct TopUpResponse {}

#[utoipa::path(
    post,
    path = "/api/v1/transactions/top-up",
    tag = "transactions",
    request_body(content = TopUpRequest),
    responses(
        (status = 200, description = "Top up", body = TopUpResponse),
        (status = 401, description = "Unauthorized"),
        (status = 502, description = "Bad gateway")
    ),
)]
#[axum::debug_handler]
async fn top_up(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(payload): Json<TopUpRequest>,
) -> Result<Json<TopUpResponse>, impl IntoResponse> {
    let mut client =
        match TransactionServiceClient::connect(state.config.remote.transaction_service).await {
            Ok(c) => c,
            Err(e) => return Err((StatusCode::BAD_GATEWAY, e.to_string()).into_response()),
        };

    let idempotency_key = Uuid::parse_str(&payload.idempotency_key).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            "Invalid idempotency_key".to_owned(),
        )
            .into_response()
    })?;

    let _ = match client
        .top_up(tonic::Request::new(proto::transaction::TopUpRequest {
            idempotency_key: idempotency_key.to_string(),
            amount: payload.amount,
            currency_code: payload.currency_code,
            user_id: ctx.user_id,
        }))
        .await
    {
        Ok(r) => r.into_inner(),
        Err(e) => return Err((StatusCode::UNAUTHORIZED, e.to_string()).into_response()),
    };

    Ok(Json(TopUpResponse {}))
}
