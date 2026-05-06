use crate::models::{AccountType, GetAccountDto, GetLedgerDto};
use bigdecimal::BigDecimal;
use cn_tigerbeetle::{self as tb};
use num_traits::ToPrimitive;
use proto::ledger::{
    CreateAccountRequest, CreateAccountResponse, CreateTransferRequest, CreateTransferResponse,
    GetBalanceRequest, GetBalanceResponse, GetTransactionsRequest, GetTransactionsResponse,
    TopUpRequest, TopUpResponse, ledger_service_server::LedgerService,
};
use sqlx::PgPool;
use tonic::{Request, Response, Status};
use uuid::Uuid;

pub struct LedgerServer {
    pub pg_pool: PgPool,
    pub client: tb::Client,
}

#[tonic::async_trait]
impl LedgerService for LedgerServer {
    async fn create_transfer(
        &self,
        request: Request<CreateTransferRequest>,
    ) -> Result<Response<CreateTransferResponse>, Status> {
        let req = request.into_inner();
        let id = tb::id();
        let get_ledger_query = "SELECT id from ledgers WHERE currency_code = $1";
        let get_account_query = "SELECT account_id from accounts WHERE
                    ledger_id = $1 AND wallet_id = $2";

        let ledger_id = sqlx::query_as::<_, GetLedgerDto>(get_ledger_query)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve ledger: {}", e)))?
            .id;

        let source_wallet_id = Uuid::parse_str(&req.source_wallet_id)
            .map_err(|_| Status::invalid_argument("Invalid source_wallet_id"))?;
        let destination_wallet_id = Uuid::parse_str(&req.destination_wallet_id)
            .map_err(|_| Status::invalid_argument("Invalid destination_wallet_id"))?;

        let source_account_id = match sqlx::query_as::<_, GetAccountDto>(get_account_query)
            .bind(ledger_id)
            .bind(source_wallet_id)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve source account: {}", e)))?
            .account_id
            .to_u128()
        {
            Some(id) => id,
            None => return Err(Status::internal("Failed to retrieve source account")),
        };

        let destination_account_id = match sqlx::query_as::<_, GetAccountDto>(get_account_query)
            .bind(ledger_id)
            .bind(destination_wallet_id)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| {
                Status::internal(format!("Failed to retrieve destination account: {}", e))
            })?
            .account_id
            .to_u128()
        {
            Some(id) => id,
            None => return Err(Status::internal("Failed to retrieve destination account")),
        };

        let transfer = tb::Transfer {
            id,
            user_data_128: 0,
            user_data_64: 0,
            user_data_32: 0,
            code: 1000,
            debit_account_id: source_account_id,
            credit_account_id: destination_account_id,
            amount: req.amount as u128,
            pending_id: 0,
            timeout: 0,
            ledger: ledger_id as u32,
            flags: tb::TransferFlags::default(),
            timestamp: 0,
        };

        let r = &self
            .client
            .create_transfers(&[transfer])
            .await
            .map_err(|e| Status::internal(format!("Failed to create transfer: {}", e)))?;

        // TODO: Handle error
        let res: Vec<String> = r.iter().map(|x| x.result.to_string()).collect();
        println!("{:#?}", res);

        Ok(Response::new(CreateTransferResponse {
            transaction_id: id.to_string(),
        }))
    }

    async fn top_up(
        &self,
        request: Request<TopUpRequest>,
    ) -> Result<Response<TopUpResponse>, Status> {
        let req = request.into_inner();
        let id = tb::id();
        let get_ledger_query = "SELECT id from ledgers WHERE currency_code = $1";
        let get_source_account_query = "SELECT account_id from accounts WHERE
                    ledger_id = $1 AND type = $2";
        let get_destination_account_query = "SELECT account_id from accounts WHERE
                    ledger_id = $1 AND wallet_id = $2";

        let ledger_id = sqlx::query_as::<_, GetLedgerDto>(get_ledger_query)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve ledger: {}", e)))?
            .id;

        let destination_wallet_id = Uuid::parse_str(&req.destination_wallet_id)
            .map_err(|_| Status::invalid_argument("Invalid destination_wallet_id"))?;

        let source_account_id = match sqlx::query_as::<_, GetAccountDto>(get_source_account_query)
            .bind(ledger_id)
            .bind(AccountType::Funding)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve source account: {}", e)))?
            .account_id
            .to_u128()
        {
            Some(id) => id,
            None => return Err(Status::internal("Failed to retrieve source account")),
        };

        let destination_account_id =
            match sqlx::query_as::<_, GetAccountDto>(get_destination_account_query)
                .bind(ledger_id)
                .bind(destination_wallet_id)
                .fetch_one(&self.pg_pool)
                .await
                .map_err(|e| {
                    Status::internal(format!("Failed to retrieve destination account: {}", e))
                })?
                .account_id
                .to_u128()
            {
                Some(id) => id,
                None => return Err(Status::internal("Failed to retrieve destination account")),
            };

        let transfer = tb::Transfer {
            id,
            user_data_128: 0,
            user_data_64: 0,
            user_data_32: 0,
            code: 1000,
            debit_account_id: source_account_id,
            credit_account_id: destination_account_id,
            amount: req.amount as u128,
            pending_id: 0,
            timeout: 0,
            ledger: ledger_id as u32,
            flags: tb::TransferFlags::default(),
            timestamp: 0,
        };

        let r = &self
            .client
            .create_transfers(&[transfer])
            .await
            .map_err(|e| Status::internal(format!("Failed to create transfer: {}", e)))?;

        // TODO: Handle error
        let res: Vec<String> = r.iter().map(|x| x.result.to_string()).collect();
        println!("{:#?}", res);

        Ok(Response::new(TopUpResponse {
            transaction_id: id.to_string(),
        }))
    }

    async fn get_balance(
        &self,
        request: Request<GetBalanceRequest>,
    ) -> Result<Response<GetBalanceResponse>, Status> {
        let req = request.into_inner();
        let get_ledger_query = "SELECT id from ledgers WHERE currency_code = $1";

        let ledger = sqlx::query_as::<_, GetLedgerDto>(get_ledger_query)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve ledger: {}", e)))?;
        let get_account_query = "SELECT account_id from accounts WHERE
                    ledger_id = $1 AND wallet_id = $2";

        let wallet_id = Uuid::parse_str(&req.wallet_id)
            .map_err(|_| Status::invalid_argument("Invalid wallet_id"))?;

        let account_id = match sqlx::query_as::<_, GetAccountDto>(get_account_query)
            .bind(ledger.id)
            .bind(wallet_id)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve account: {}", e)))?
            .account_id
            .to_u128()
        {
            Some(id) => id,
            None => return Err(Status::internal("Failed to retrieve account")),
        };

        let filter = tb::AccountFilter {
            account_id,
            user_data_128: 0,
            user_data_64: 0,
            user_data_32: 0,
            code: 1000,
            reserved: tb::Reserved::default(),
            timestamp_min: 0,
            timestamp_max: 0,
            limit: 0,
            flags: tb::AccountFilterFlags::default(),
        };

        let account = &self
            .client
            .lookup_accounts(&[account_id])
            .await
            .map_err(|e| Status::internal(format!("Failed to lookup account: {}", e)))?
            .first()
            .ok_or(Status::internal("Failed to lookup account"))?
            .to_owned();

        Ok(Response::new(GetBalanceResponse {
            debits_pending: account.debits_pending as u64,
            debits_posted: account.debits_posted as u64,
            credits_pending: account.credits_pending as u64,
            credits_posted: account.credits_posted as u64,
        }))
    }

    async fn get_transactions(
        &self,
        request: Request<GetTransactionsRequest>,
    ) -> Result<Response<GetTransactionsResponse>, Status> {
        let req = request.into_inner();
        let account_id: u128 = req
            .account_id
            .parse()
            .map_err(|_| Status::invalid_argument("Invalid account_id"))?;
        let filter = tb::AccountFilter {
            account_id,
            user_data_128: 0,
            user_data_64: 0,
            user_data_32: 0,
            code: 1000,
            reserved: tb::Reserved::default(),
            timestamp_min: 0,
            timestamp_max: 0,
            limit: req.limit,
            flags: tb::AccountFilterFlags::default(),
        };
        let _result = &self
            .client
            .get_account_transfers(filter)
            .await
            .map_err(|e| Status::internal(format!("Failed to get transactions: {}", e)))?;

        // let transactions = result.iter().map(|t| Transaction {
        //     transaction_id: t.id.into(),
        //     // reference: "test",
        // });

        Ok(Response::new(GetTransactionsResponse {
            transactions: Vec::new(),
        }))
    }

    async fn create_account(
        &self,
        request: Request<CreateAccountRequest>,
    ) -> Result<Response<CreateAccountResponse>, Status> {
        let req = request.into_inner();
        let id = tb::id();
        let wallet_id = Uuid::parse_str(&req.wallet_id)
            .map_err(|_| Status::invalid_argument("Invalid wallet_id"))?;

        let get_ledger_query = "SELECT id from ledgers WHERE currency_code = $1";
        let create_account_query = "INSERT INTO accounts (wallet_id, account_id, ledger_id, type)
                                    VALUES ($1, $2, $3, $4)";

        let ledger = sqlx::query_as::<_, GetLedgerDto>(get_ledger_query)
            .bind(&req.currency_code)
            .fetch_one(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to retrieve ledger: {}", e)))?;

        let account = tb::Account {
            id,
            ledger: ledger.id as u32,
            debits_pending: 0,
            debits_posted: 0,
            credits_pending: 0,
            credits_posted: 0,
            user_data_128: 0,
            user_data_64: 0,
            user_data_32: 0,
            reserved: tb::Reserved::default(),
            code: 1000,
            flags: tb::AccountFlags::default() | tb::AccountFlags::History,
            timestamp: 0,
        };

        let r = &self
            .client
            .create_accounts(&[account])
            .await
            .map_err(|e| Status::internal(format!("Account creation failed: {}", e)))?;

        // TODO: Handle error
        let res: Vec<String> = r.iter().map(|x| x.result.to_string()).collect();
        println!("{:#?}", res);

        sqlx::query(create_account_query)
            .bind(wallet_id)
            .bind(BigDecimal::from(id))
            .bind(ledger.id)
            .bind(AccountType::User)
            .execute(&self.pg_pool)
            .await
            .map_err(|e| Status::internal(format!("Failed to create account: {}", e)))?;

        Ok(Response::new(CreateAccountResponse {}))
    }
}
