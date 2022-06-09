use super::constants::{DICTIONARY, DOMAINS_AVAILABLE_COMBINATIONS};
use super::super::services::PostgreSQLClient;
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

pub async fn create_combinations() -> Result<(), String> {
  let dictionary = File::open(DICTIONARY).map_err(|_| "Error loading file")?;

  let mut domains_available = OpenOptions::new()
    .read(true)
    .write(true)
    .create(true)
    .open(DOMAINS_AVAILABLE_COMBINATIONS)
    .map_err(|_| "Error loading file")?;

  let reader_dictionary = BufReader::new(dictionary);
  let dictionary_only_four_letters = reader_dictionary
    .lines()
    .map(|line| line.unwrap())
    .filter(|a| a.len() <= 4)
    .collect::<Vec<String>>();

  let client = PostgreSQLClient::new().await?;

  // Iterate twice to compose words
  for word1 in &dictionary_only_four_letters {
    for word2 in &dictionary_only_four_letters {
      let domain = format!("{}{}", word1, word2);

      // For each domain in dictionary, search if exists on database
      let result = client
        .query("select domain from domains where domain = $1", &[&domain])
        .await
        .map_err(|_| "Save_into_database::Error reading table".to_owned())?;

      let domains = result
        .into_iter()
        .map(Domain::from)
        .collect::<Vec<Domain>>();

      // If domain in dictionary doesnt exist in DB
      if domains.first().is_none() {
        // Write to domains_available.txt
        writeln!(domains_available, "{}", domain).unwrap();
      };
    }
  }
  Ok(())
}
