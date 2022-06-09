use super::constants::{DICTIONARY, DOMAINS_AVAILABLE};
use super::domain::Domain;
use super::postgresql_client::PostgreSQLClient;
use std::fs::{File, OpenOptions};
use std::io::{prelude::*, BufReader};
use tokio_postgres::Row;

impl From<Row> for Domain {
  fn from(row: Row) -> Self {
    Self(row.get("domain"))
  }
}

pub async fn create_non_registered_domains_file() -> Result<(), String> {
  let file = File::open(DICTIONARY).map_err(|_| "Error loading file")?;

  let mut domains_available = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .open(DOMAINS_AVAILABLE)
    .map_err(|_| "Error loading file")?;

  let reader = BufReader::new(file);
  let client = PostgreSQLClient::new().await?;

  for line in reader.lines() {
    let actual_line = line.unwrap();

    // Query matching domains
    let result = client
      .query(
        "select domain from domains where domain = $1",
        &[&actual_line],
      )
      .await
      .map_err(|_| "Save_into_database::Error reading table".to_owned())?;

    let domains = result
      .into_iter()
      .map(Domain::from)
      .collect::<Vec<Domain>>();

    // Get first item from results
    if domains.first().is_none() {
      // Write to domains_available.txt
      writeln!(domains_available, "{}", actual_line).unwrap();
    };
  }
  Ok(())
}
