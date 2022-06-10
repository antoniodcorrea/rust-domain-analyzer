use std::env;
use std::result::Result;
use tokio_postgres::types::ToSql;
use tokio_postgres::{Client, NoTls, Row};

// Client for PostgreSQL connection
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
      connection
        .await
        .map_err(|_| "PostgreSQLClient::Error connecting to DB")
        .unwrap();
    });

    Ok(PostgreSQLClient { client })
  }

  // Notice that returns a vector
  pub async fn query(&self, sql: &str, params: &[&(dyn ToSql + Sync)]) -> Result<Vec<Row>, String> {
    self
      .client
      .query(sql, params)
      .await
      .map_err(|e| e.to_string())
  }
}
