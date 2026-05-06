#[derive(sqlx::FromRow)]
pub struct UserIdDto {
    pub id: uuid::Uuid,
}

#[derive(sqlx::FromRow)]
pub struct UserDto {
    pub id: uuid::Uuid,
    pub email: String,
    pub username: String,
}
