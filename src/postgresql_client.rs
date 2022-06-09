use std::env;
use std::result::Result;
use tokio_postgres::types::ToSql;
use tokio_postgres::{Client, NoTls, Row};

// Client for PostgreSQL connection
// Using tokio_postgres, which is wrapped by our own struct to isolate the external dependency
pub struct PostgreSQLClient {
  client: Client,
}

impl PostgreSQLClient {
  pub async fn new() -> Result<PostgreSQLClient, String> {
    let database_user = env::var("DATABASE_USER").unwrap();
    let database_password = env::var("DATABASE_PASSWORD").unwrap();
    let database_name = env::var("DATABASE_NAME").unwrap();

    // Create connection from env variables
    let connection: &str = &format!(
      "postgres://{}:{}@localhost/{}",
      database_user, database_password, database_name
    );

    let result = tokio_postgres::connect(connection, NoTls).await;

    let (client, connection) = result.map_err(|_| "PostgreSQLClient::Error creating connection")?;

    tokio::spawn(async move {
      if let Err(error) = connection.await {
        return Err(error);
      }
      Ok(())
    });

    Ok(PostgreSQLClient { client })
  }

  pub async fn query(&self, sql: &str, params: &[&(dyn ToSql + Sync)]) -> Result<Vec<Row>, String> {
    self
      .client
      .query(sql, params)
      .await
      .map_err(|e| e.to_string())
  }

  pub async fn query_one(&self, sql: &str, params: &[&(dyn ToSql + Sync)]) -> Result<Row, String> {
    self
      .client
      .query_one(sql, params)
      .await
      .map_err(|e| e.to_string())
  }
}
