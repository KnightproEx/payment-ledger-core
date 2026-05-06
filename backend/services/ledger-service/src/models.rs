use bigdecimal::BigDecimal;
use sqlx::Type;

#[derive(sqlx::FromRow)]
pub struct GetLedgerDto {
    pub id: i64,
}

#[derive(sqlx::FromRow)]
pub struct GetAccountDto {
    pub account_id: BigDecimal,
}

#[derive(Debug, Type, Clone)]
#[sqlx(type_name = "account_type", rename_all = "UPPERCASE")]
pub enum AccountType {
    User,
    Funding,
    Treasury,
    Clearing,
}
