use uuid::Uuid;

#[derive(sqlx::FromRow)]
pub struct WalletDto {
    pub id: Uuid,
}

#[derive(sqlx::FromRow)]
pub struct CreateWalletDto {
    pub id: Uuid,
}
