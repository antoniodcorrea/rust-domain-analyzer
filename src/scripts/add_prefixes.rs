use super::super::services::PostgreSQLClient;
use super::constants::{DICTIONARY_GLOSSARY, DICTIONARY_PREFIXES, DOMAINS_AVAILABLE, MAX_DOMAIN_LEN, MIN_DOMAIN_LEN};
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

pub async fn add_prefixes() -> Result<(), String> {
  let dictionary_glossary = File::open(DICTIONARY_GLOSSARY).map_err(|_| "Error loading file")?;
  let dictionary_prefixes = File::open(DICTIONARY_PREFIXES).map_err(|_| "Error loading file")?;

  let mut domains_available = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .append(true)
    .open(DOMAINS_AVAILABLE)
    .map_err(|_| "Error loading file")?;

  let reader_dictionary_glossary = BufReader::new(dictionary_glossary);
  let reader_dictionary_glossary_lines = reader_dictionary_glossary
    .lines()
    .map(|line| line.unwrap())
    .collect::<Vec<String>>();
  let reader_dictionary_prefixes = BufReader::new(dictionary_prefixes);
  let reader_dictionary_prefixes_lines = reader_dictionary_prefixes
    .lines()
    .map(|line| line.unwrap())
    .collect::<Vec<String>>();

  let client = PostgreSQLClient::new().await?;

  // Iterate twice to compose words
  for word in &reader_dictionary_glossary_lines {
    for prefix in &reader_dictionary_prefixes_lines {
      let domain = format!("{}{}", prefix, word.replace(' ', "").to_lowercase());

      // For each domain in the dictionary, search if exists on the database
      let result = client
        .query("select domain from domains where domain = $1", &[&domain])
        .await
        .map_err(|_| "create_combinations::Error reading table".to_owned())?;

      let domains = result
        .into_iter()
        .map(Domain::from)
        .collect::<Vec<Domain>>();

      // If domain in dictionary doesn't exist in DB
      if domains.first().is_none() && domain.len() <= MAX_DOMAIN_LEN && domain.len() >= MIN_DOMAIN_LEN {
        // Write to domains_available.txt
        writeln!(domains_available, "{}", domain).unwrap();
      };
    }
  }
  Ok(())
}
