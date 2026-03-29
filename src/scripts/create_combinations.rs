use super::domain::batch_check_available;
use crate::error::Result;
use crate::services::PostgreSQLClient;
use super::constants::{DICTIONARY_GLOSSARY, DOMAINS_AVAILABLE, MAX_DOMAIN_LEN, MIN_DOMAIN_LEN};
use std::fs::{File, OpenOptions};
use std::io::{prelude::*, BufReader};

pub async fn create_combinations(client: &PostgreSQLClient) -> Result<()> {
  let dictionary = File::open(DICTIONARY_GLOSSARY)?;
  let mut domains_available = OpenOptions::new()
    .create(true)
    .append(true)
    .open(DOMAINS_AVAILABLE)?;

  let words: Vec<String> = BufReader::new(dictionary)
    .lines()
    .collect::<std::io::Result<Vec<_>>>()?;

  let candidates: Vec<String> = words
    .iter()
    .flat_map(|first_word| {
      words
        .iter()
        .filter(move |second_word| *second_word != first_word)
        .map(move |second_word| format!("{}{}", first_word, second_word))
    })
    .filter(|candidate| candidate.len() >= MIN_DOMAIN_LEN && candidate.len() <= MAX_DOMAIN_LEN)
    .collect();

  let available = batch_check_available(client, candidates).await?;

  for domain in available {
    writeln!(domains_available, "{}", domain)?;
  }

  Ok(())
}
