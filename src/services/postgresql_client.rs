use crate::error::{AppError, Result};
use std::env;
use tokio_postgres::types::ToSql;
use tokio_postgres::{Client, NoTls, Row};

pub struct PostgreSQLClient {
  client: Client,
}

impl PostgreSQLClient {
  pub async fn new() -> Result<PostgreSQLClient> {
    let database_user = env::var("DATABASE_USER").map_err(|_| AppError::Config("DATABASE_USER".into()))?;
    let database_password = env::var("DATABASE_PASSWORD").map_err(|_| AppError::Config("DATABASE_PASSWORD".into()))?;
    let database_name = env::var("DATABASE_NAME").map_err(|_| AppError::Config("DATABASE_NAME".into()))?;
    let database_host = env::var("DATABASE_HOST").map_err(|_| AppError::Config("DATABASE_HOST".into()))?;

    let connection_str = format!(
      "postgres://{}:{}@{}/{}",
      database_user, database_password, database_host, database_name
    );
    let (client, connection) = tokio_postgres::connect(&connection_str, NoTls).await?;

    tokio::spawn(async move {
      if let Err(connection_error) = connection.await {
        eprintln!("connection error: {}", connection_error);
      }
    });

    Ok(PostgreSQLClient { client })
  }

  pub async fn query(&self, sql: &str, params: &[&(dyn ToSql + Sync)]) -> Result<Vec<Row>> {
    Ok(self.client.query(sql, params).await?)
  }

  pub async fn execute(&self, sql: &str, params: &[&(dyn ToSql + Sync)]) -> Result<u64> {
    Ok(self.client.execute(sql, params).await?)
  }
}
