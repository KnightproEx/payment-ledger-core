use crate::{
    config::ServiceConfig,
    models::{CreateP2pTransferDto, TransactionStatus, TransactionType},
};
use proto::{
    ledger::{CreateTransferRequest, ledger_service_client::LedgerServiceClient},
    transaction::{
        self, CreateP2pTransferRequest, GetTransactionRequest, TopUpRequest, Transaction,
        TransactionResponse, transaction_service_server::TransactionService,
    },
    user::{GetUserIdRequest, user_service_client::UserServiceClient},
    wallet::{GetWalletRequest, wallet_service_client::WalletServiceClient},
};
use sqlx::{PgPool, types::Uuid};
use tonic::{Request, Response, Status};

#[derive(Clone)]
pub struct TransactionServer {
    pub pg_pool: PgPool,
    pub config: ServiceConfig,
}

#[tonic::async_trait]
impl TransactionService for TransactionServer {
    async fn get_transaction(
        &self,
        request: Request<GetTransactionRequest>,
    ) -> Result<Response<Transaction>, Status> {
        let _req = request.into_inner();

        Ok(Response::new(Transaction {
            id: "".to_owned(),
            source_wallet_id: "".to_owned(),
            destination_wallet_id: "".to_owned(),
            amount: 0,
            r#type: transaction::TransactionType::P2p.into(),
            status: transaction::TransactionStatus::Pending.into(),
        }))
    }

    async fn create_p2p_transfer(
        &self,
        request: Request<CreateP2pTransferRequest>,
    ) -> Result<Response<TransactionResponse>, Status> {
        let req = request.into_inner();
        let mut ledger_client =
            LedgerServiceClient::connect(self.config.remote.ledger_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach ledger service"))?;
        let mut wallet_client =
            WalletServiceClient::connect(self.config.remote.wallet_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach wallet service"))?;
        let mut user_client = UserServiceClient::connect(self.config.remote.user_service.clone())
            .await
            .map_err(|_| Status::unavailable("Failed to reach user service"))?;

        let idempotency_key = Uuid::parse_str(&req.idempotency_key)
            .map_err(|_| Status::invalid_argument("Invalid idempotency_key"))?;
        let source_user_id = Uuid::parse_str(&req.source_user_id)
            .map_err(|_| Status::invalid_argument("Invalid source_wallet_id"))?;

        let source_wallet_id = Uuid::parse_str(
            &wallet_client
                .get_wallet(GetWalletRequest {
                    user_id: source_user_id.to_string(),
                    currency_code: req.currency_code.clone(),
                })
                .await
                .map_err(|e| Status::internal(format!("Failed to retrieve wallet: {}", e)))?
                .get_ref()
                .clone()
                .id,
        )
        .map_err(|_| Status::invalid_argument("Invalid source_wallet_id"))?;

        let destination_user_id = Uuid::parse_str(
            &user_client
                .get_user_id(GetUserIdRequest {
                    phone_no: req.destination_phone_no,
                })
                .await
                .map_err(|e| Status::internal(format!("Failed to retrieve user: {}", e)))?
                .get_ref()
                .clone()
                .user_id,
        )
        .map_err(|_| Status::invalid_argument("Invalid destination_wallet_id"))?;

        let destination_wallet_id = Uuid::parse_str(
            &wallet_client
                .get_wallet(GetWalletRequest {
                    user_id: destination_user_id.to_string(),
                    currency_code: req.currency_code.clone(),
                })
                .await
                .map_err(|e| Status::internal(format!("Failed to retrieve wallet: {}", e)))?
                .get_ref()
                .clone()
                .id,
        )
        .map_err(|_| Status::invalid_argument("Invalid destination_wallet_id"))?;

        let query = "INSERT INTO transactions (idempotency_key, source_wallet_id, destination_wallet_id, amount, type, status)
                    VALUES ($1, $2, $3, $4, $5, $6)
                    RETURNING id, source_wallet_id, destination_wallet_id, amount, type, status";

        let transaction = sqlx::query(query)
            .bind(idempotency_key)
            .bind(source_wallet_id)
            .bind(destination_wallet_id)
            .bind(req.amount as i64)
            .bind(TransactionType::P2p)
            .bind(TransactionStatus::Pending)
            .execute(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to create transaction: {}", e)))?;

        ledger_client
            .create_transfer(CreateTransferRequest {
                source_wallet_id: source_wallet_id.to_string(),
                destination_wallet_id: destination_wallet_id.to_string(),
                amount: req.amount as u64,
                currency_code: req.currency_code.clone(),
            })
            .await
            .map_err(|e| Status::internal(format!("Failed to create ledger transfer: {}", e)))?;

        Ok(Response::new(TransactionResponse {}))
    }

    async fn top_up(
        &self,
        request: Request<TopUpRequest>,
    ) -> Result<Response<TransactionResponse>, Status> {
        let req = request.into_inner();
        let mut ledger_client =
            LedgerServiceClient::connect(self.config.remote.ledger_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach ledger service"))?;
        let mut wallet_client =
            WalletServiceClient::connect(self.config.remote.wallet_service.clone())
                .await
                .map_err(|_| Status::unavailable("Failed to reach wallet service"))?;
        let mut user_client = UserServiceClient::connect(self.config.remote.user_service.clone())
            .await
            .map_err(|_| Status::unavailable("Failed to reach user service"))?;

        let idempotency_key = Uuid::parse_str(&req.idempotency_key)
            .map_err(|_| Status::invalid_argument("Invalid idempotency_key"))?;

        let destination_user_id = Uuid::parse_str(&req.user_id)
            .map_err(|_| Status::invalid_argument("Invalid user_id"))?;

        let destination_wallet_id = Uuid::parse_str(
            &wallet_client
                .get_wallet(GetWalletRequest {
                    user_id: destination_user_id.to_string(),
                    currency_code: req.currency_code.clone(),
                })
                .await
                .map_err(|e| Status::internal(format!("Failed to retrieve wallet: {}", e)))?
                .get_ref()
                .clone()
                .id,
        )
        .map_err(|_| Status::invalid_argument("Invalid destination_wallet_id"))?;

        let query = "INSERT INTO transactions (idempotency_key, destination_wallet_id, amount, type, status)
                    VALUES ($1, $2, $3, $4, $5)";

        let transaction = sqlx::query(query)
            .bind(idempotency_key)
            .bind(destination_wallet_id)
            .bind(req.amount as i64)
            .bind(TransactionType::Deposit)
            .bind(TransactionStatus::Pending)
            .execute(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to create transaction: {}", e)))?;

        ledger_client
            .top_up(proto::ledger::TopUpRequest {
                destination_wallet_id: destination_wallet_id.to_string(),
                amount: req.amount as u64,
                currency_code: req.currency_code.clone(),
            })
            .await
            .map_err(|e| Status::internal(format!("Failed to create ledger transfer: {}", e)))?;

        Ok(Response::new(TransactionResponse {}))
    }
}
