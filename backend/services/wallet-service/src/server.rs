use proto::{
    ledger::{CreateAccountRequest, ledger_service_client::LedgerServiceClient},
    wallet::{
        Balance, CreateWalletRequest, CreateWalletResponse, GetWalletRequest, Wallet,
        wallet_service_server::WalletService,
    },
};
use tonic::{Request, Response, Status};

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    config::ServiceConfig,
    models::{CreateWalletDto, WalletDto},
};

#[derive(Clone)]
pub struct WalletServer {
    pub pg_pool: PgPool,
    pub config: ServiceConfig,
}

#[tonic::async_trait]
impl WalletService for WalletServer {
    async fn create_wallet(
        &self,
        request: Request<CreateWalletRequest>,
    ) -> Result<Response<CreateWalletResponse>, Status> {
        let req = request.into_inner();
        let user_id = Uuid::parse_str(&req.user_id)
            .map_err(|_| Status::invalid_argument("Invalid user_id"))?;
        let mut ledger_client =
            LedgerServiceClient::connect(self.config.remote.ledger_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach ledger service"))?;

        let create_wallet_query = "INSERT INTO wallets (user_id, currency_code)
                                   VALUES ($1, $2) RETURNING id";

        let wallet = sqlx::query_as::<_, CreateWalletDto>(create_wallet_query)
            .bind(user_id)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Wallet creation failed: {}", e)))?;

        ledger_client
            .create_account(CreateAccountRequest {
                wallet_id: wallet.id.to_string(),
                currency_code: req.currency_code.clone(),
            })
            .await
            .map_err(|e| Status::internal(format!("Failed to create ledger account: {}", e)))?;

        Ok(Response::new(CreateWalletResponse {}))
    }

    async fn get_wallet(
        &self,
        request: Request<GetWalletRequest>,
    ) -> Result<Response<Wallet>, Status> {
        let req = request.into_inner();
        let user_id = Uuid::parse_str(&req.user_id)
            .map_err(|_| Status::invalid_argument("Invalid user_id"))?;

        let mut ledger_client =
            LedgerServiceClient::connect(self.config.remote.ledger_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach ledger service"))?;

        let query = "SELECT id FROM wallets
                    WHERE user_id = $1 AND currency_code = $2";

        let wallet = sqlx::query_as::<_, WalletDto>(query)
            .bind(user_id)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve wallet: {}", e)))?;

        Ok(Response::new(Wallet {
            id: wallet.id.to_string(),
        }))
    }

    async fn get_balance(
        &self,
        request: Request<proto::wallet::GetBalanceRequest>,
    ) -> Result<Response<Balance>, Status> {
        let req = request.into_inner();
        let user_id = Uuid::parse_str(&req.user_id)
            .map_err(|_| Status::invalid_argument("Invalid user_id"))?;

        let mut ledger_client =
            LedgerServiceClient::connect(self.config.remote.ledger_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach ledger service"))?;

        let query = "SELECT id FROM wallets
                    WHERE user_id = $1 AND currency_code = $2";

        let wallet = sqlx::query_as::<_, WalletDto>(query)
            .bind(user_id)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve wallet: {}", e)))?;

        let response = ledger_client
            .get_balance(proto::ledger::GetBalanceRequest {
                wallet_id: wallet.id.to_string(),
                currency_code: req.currency_code.clone(),
            })
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve balance: {}", e)))?
            .get_ref()
            .clone();

        Ok(Response::new(Balance {
            available_balance: response.credits_posted as i64 - response.debits_posted as i64,
            pending_balance: response.credits_pending as i64 - response.debits_pending as i64,
        }))
    }
}
