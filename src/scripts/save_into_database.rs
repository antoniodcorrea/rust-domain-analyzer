use super::super::services::PostgreSQLClient;
use super::constants::DOMAINS_CLEANED;
use std::env;
use std::fs::File;

pub async fn save_into_database() -> Result<(), String> {
  let client = PostgreSQLClient::new().await?;
  let project_path = env::var("PROJECT_PATH").unwrap();

  client
    .query(
      &format!(
        "{}{}{}",
        "copy domains (domain) from '", project_path, "src/source_files/domains_cleaned.txt' (delimiter('|'))"
      ),
      &[],
    )
    .await
    .map_err(|e| e.to_owned())?;

  // Clean domains cleaned file after saving data into DB
  File::create(DOMAINS_CLEANED).map_err(|e| e.to_string())?;

  Ok(())
}
