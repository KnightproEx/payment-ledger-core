use proto::transaction;
use sqlx::Type;
use tonic::Status;
use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub struct CreateP2pTransferDto {
    pub id: Uuid,
    pub source_wallet_id: Uuid,
    pub destination_wallet_id: Uuid,
    pub amount: i64,
    pub r#type: TransactionType,
    pub status: TransactionStatus,
}

#[derive(Debug, Type, Clone)]
#[sqlx(type_name = "transaction_type", rename_all = "UPPERCASE")]
pub enum TransactionType {
    P2p,
    Deposit,
    Withdrawal,
    Gateway,
}

// impl TransactionType {
//     pub fn as_str_name(&self) -> &'static str {
//         match self {
//             TransactionType::P2p => "P2P",
//             TransactionType::Deposit => "DEPOSIT",
//             TransactionType::Withdrawal => "WITHDRAWAL",
//             TransactionType::Gateway => "GATEWAY",
//         }
//     }
// }

impl TryFrom<i32> for TransactionType {
    type Error = Status;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let proto = transaction::TransactionType::try_from(value)
            .map_err(|_| Status::invalid_argument("Invalid transaction_type"))?;

        match proto {
            transaction::TransactionType::P2p => Ok(TransactionType::P2p),
            transaction::TransactionType::Deposit => Ok(TransactionType::Deposit),
            transaction::TransactionType::Withdrawal => Ok(TransactionType::Withdrawal),
            transaction::TransactionType::Gateway => Ok(TransactionType::Gateway),
        }
    }
}

#[derive(Debug, Type, Clone)]
#[sqlx(type_name = "transaction_status", rename_all = "UPPERCASE")]
pub enum TransactionStatus {
    Pending,
    Processing,
    Success,
    Failed,
    Cancelled,
}

impl TransactionStatus {
    pub fn as_str_name(&self) -> &'static str {
        match self {
            TransactionStatus::Pending => "P2P",
            TransactionStatus::Processing => "PROCESSING",
            TransactionStatus::Success => "SUCCESS",
            TransactionStatus::Failed => "Failed",
            TransactionStatus::Cancelled => "Cancelled",
        }
    }
}

impl TryFrom<i32> for TransactionStatus {
    type Error = Status;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let proto = transaction::TransactionStatus::try_from(value)
            .map_err(|_| Status::invalid_argument("Invalid transaction_status"))?;

        match proto {
            transaction::TransactionStatus::Pending => Ok(TransactionStatus::Pending),
            transaction::TransactionStatus::Processing => Ok(TransactionStatus::Processing),
            transaction::TransactionStatus::Success => Ok(TransactionStatus::Success),
            transaction::TransactionStatus::Failed => Ok(TransactionStatus::Failed),
            transaction::TransactionStatus::Cancelled => Ok(TransactionStatus::Cancelled),
        }
    }
}
