use crate::error::Result;
use crate::services::PostgreSQLClient;
use super::constants::DOMAINS_CLEANED;
use std::fs::{self, File};

pub async fn save_into_database(client: &PostgreSQLClient) -> Result<()> {

  let content = fs::read_to_string(DOMAINS_CLEANED)?;
  let domains: Vec<String> = content
    .lines()
    .filter(|line| !line.is_empty())
    .map(|line| line.to_string())
    .collect();

  if !domains.is_empty() {
    client
      .execute(
        "INSERT INTO domains (domain) SELECT unnest($1::text[])",
        &[&domains],
      )
      .await?;
  }

  File::create(DOMAINS_CLEANED)?;

  Ok(())
}
