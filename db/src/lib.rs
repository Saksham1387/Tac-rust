use anyhow::Result;
use sqlx::PgPool;
use std::env;

pub mod models;

#[derive(Debug, Clone)]
pub struct DB {
    pub client: PgPool,
}

impl DB {
    pub async fn new() -> Result<Self> {
        let client = PgPool::connect(&env::var("DATABASE_URL")?).await?;
        Ok(Self { client })
    }
}
