use super::super::services::PostgreSQLClient;
use super::constants::{DICTIONARY_GLOSSARY, DOMAINS_AVAILABLE, MAX_DOMAIN_LEN, MIN_DOMAIN_LEN};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{prelude::*, BufReader};
use tokio_postgres::Row;

// Model for domain in DB
#[derive(Debug, Serialize, Deserialize)]
pub struct Domain(pub String);

// Implementation for Tokio Postgres to serialize
impl From<Row> for Domain {
  fn from(row: Row) -> Self {
    Self(row.get("domain"))
  }
}

pub async fn create_non_registered_domains_file() -> Result<(), String> {
  let dictionary = File::open(DICTIONARY_GLOSSARY).map_err(|_| "Error loading file")?;

  let mut domains_available = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .append(true)
    .open(DOMAINS_AVAILABLE)
    .map_err(|_| "Error loading file")?;

  let reader_dictionary = BufReader::new(dictionary);
  let client = PostgreSQLClient::new().await?;

  for word in reader_dictionary.lines() {
    let domain = word.unwrap().replace(' ', "").to_lowercase();

    // for each word in dictionary, search if exists on database
    let result = client
      .query("select domain from domains where domain = unaccent($1)", &[&domain])
      .await
      .map_err(|e| format!("create_non_registered_domains_file::DB query failed: {e}"))?;

    let domains = result
      .into_iter()
      .map(Domain::from)
      .collect::<Vec<Domain>>();

    // If word in dictionary doesnt exist in DB
    if domains.first().is_none() && domain.len() <= MAX_DOMAIN_LEN && domain.len() >= MIN_DOMAIN_LEN {
      // Write to domains_available.txt
      writeln!(domains_available, "{}", domain).unwrap();
    };
  }
  Ok(())
}
