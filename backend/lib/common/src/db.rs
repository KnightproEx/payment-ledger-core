use sqlx::{Error, PgPool, postgres::PgPoolOptions};

pub async fn init_db(url: &str) -> Result<PgPool, Error> {
    PgPoolOptions::new().max_connections(5).connect(url).await
}
