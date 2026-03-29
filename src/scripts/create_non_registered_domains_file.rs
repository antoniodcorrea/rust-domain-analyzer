use super::domain::batch_check_available;
use crate::error::Result;
use crate::services::PostgreSQLClient;
use super::constants::{DICTIONARY_GLOSSARY, DOMAINS_AVAILABLE, MAX_DOMAIN_LEN};
use std::fs::{File, OpenOptions};
use std::io::{prelude::*, BufReader};

pub async fn create_non_registered_domains_file(client: &PostgreSQLClient) -> Result<()> {
  let dictionary = File::open(DICTIONARY_GLOSSARY)?;
  let mut domains_available = OpenOptions::new()
    .create(true)
    .append(true)
    .open(DOMAINS_AVAILABLE)?;

  let candidates: Vec<String> = BufReader::new(dictionary)
    .lines()
    .collect::<std::io::Result<Vec<_>>>()?
    .into_iter()
    .map(|word| word.replace(' ', "").to_lowercase())
    .filter(|candidate| candidate.len() <= MAX_DOMAIN_LEN)
    .collect();

  let available = batch_check_available(client, candidates).await?;

  for domain in available {
    writeln!(domains_available, "{}", domain)?;
  }

  Ok(())
}
