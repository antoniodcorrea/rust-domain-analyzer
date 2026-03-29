use super::domain::batch_check_available;
use crate::error::Result;
use crate::services::PostgreSQLClient;
use super::constants::{DICTIONARY_GLOSSARY, DOMAINS_AVAILABLE, MAX_DOMAIN_LEN, MIN_DOMAIN_LEN};
use std::fs::{File, OpenOptions};
use std::io::{prelude::*, BufReader};

pub enum AffixPosition {
  Prefix,
  Suffix,
}

pub async fn find_affix_domains(affix_file: &str, position: AffixPosition, client: &PostgreSQLClient) -> Result<()> {
  let glossary = File::open(DICTIONARY_GLOSSARY)?;
  let affixes_file = File::open(affix_file)?;
  let mut domains_available = OpenOptions::new()
    .create(true)
    .append(true)
    .open(DOMAINS_AVAILABLE)?;

  let words: Vec<String> = BufReader::new(glossary)
    .lines()
    .collect::<std::io::Result<Vec<_>>>()?
    .into_iter()
    .map(|word| word.replace(' ', "").to_lowercase())
    .collect();

  let affixes: Vec<String> = BufReader::new(affixes_file)
    .lines()
    .collect::<std::io::Result<Vec<_>>>()?;

  let candidates: Vec<String> = match position {
    AffixPosition::Prefix => words
      .iter()
      .flat_map(|word| affixes.iter().map(move |affix| format!("{}{}", affix, word)))
      .filter(|candidate| candidate.len() >= MIN_DOMAIN_LEN && candidate.len() <= MAX_DOMAIN_LEN)
      .collect(),
    AffixPosition::Suffix => words
      .iter()
      .flat_map(|word| affixes.iter().map(move |affix| format!("{}{}", word, affix)))
      .filter(|candidate| candidate.len() >= MIN_DOMAIN_LEN && candidate.len() <= MAX_DOMAIN_LEN)
      .collect(),
  };

  let available = batch_check_available(client, candidates).await?;

  for domain in available {
    writeln!(domains_available, "{}", domain)?;
  }

  Ok(())
}
