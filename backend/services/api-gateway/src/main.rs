mod middleware;
mod openapi;
mod routes;
mod task;

use crate::{
    openapi::ApiGatewayOpenApi,
    routes::{
        auth::AuthRouter, me::MeRouter, transaction::TransactionRouter, wallet::WalletRouter,
    },
    task::spawn_jwk_updater_task,
};
use auth::JwkCache;
use service::{rest::RestServer, rest::RestServiceConfig};
use utoipa::OpenApi;

#[derive(Debug, Clone)]
pub struct AppState {
    pub jwk_cache: JwkCache,
    pub config: RestServiceConfig,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = RestServer::new(ApiGatewayOpenApi::openapi())?;
    let cache = JwkCache::new();
    let state = AppState {
        jwk_cache: cache.clone(),
        config: server.config().clone(),
    };

    spawn_jwk_updater_task(cache).await;

    let auth_router = AuthRouter {
        prefix: "/api/v1/auth".to_owned(),
        state: state.clone(),
    };

    let me_router = MeRouter {
        prefix: "/api/v1/me".to_owned(),
        state: state.clone(),
    };

    let transaction_router = TransactionRouter {
        prefix: "/api/v1/transactions".to_owned(),
        state: state.clone(),
    };

    let wallet_router = WalletRouter {
        prefix: "/api/v1/wallets".to_owned(),
        state: state.clone(),
    };

    server
        .add_routes(auth_router)
        .add_routes(me_router)
        .add_routes(transaction_router)
        .add_routes(wallet_router)
        .serve()
        .await?
        .await??;

    Ok(())
}
