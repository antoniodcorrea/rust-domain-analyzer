use crate::error::Result;
use super::constants::DOMAINS_CLEANED;
use std::fs::File;
use std::io::{prelude::*, BufReader};
use std::path::PathBuf;

pub async fn clean_data_to_file(path_domain_original: PathBuf) -> Result<()> {
  let file = File::open(path_domain_original)?;
  let reader = BufReader::new(file);

  let mut existing_domains: Vec<String> = reader
    .lines()
    .map(|line_result| line_result.map(|line| {
      let first_word = line.split_whitespace().next().unwrap_or("").to_string();
      let domain_name = first_word.split('.').next().unwrap_or("");
      domain_name.to_lowercase()
    }))
    .collect::<std::io::Result<Vec<_>>>()?;
  existing_domains.dedup();

  let existing_domains = existing_domains.join("\n");
  let mut output = File::create(DOMAINS_CLEANED)?;
  write!(output, "{}", existing_domains)?;

  Ok(())
}
