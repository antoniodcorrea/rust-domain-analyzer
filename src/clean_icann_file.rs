use super::constants::{DOMAINS_CLEANED, DOMAINS_ICANN};
use std::fs::File;
use std::io::{prelude::*, BufReader};

pub fn clean_icann_file() -> Result<(), String> {
  let file = File::open(DOMAINS_ICANN).map_err(|_| "Error loading icann file")?;
  let reader = BufReader::new(file);

  let mut existing_domains: Vec<String> = reader
    .lines()
    .map(|line| line.unwrap())
    .map(|line| line.split_whitespace().next().unwrap_or("").to_owned()) // Get first word from line
    .map(|line| line.split('.').next().unwrap_or("").to_owned()) // Get only domain name, not extension
    .collect::<Vec<String>>();
  existing_domains.dedup(); // Remove duplicates

  let existing_domains = existing_domains.join("\n"); // Add breaklines
  let mut output = File::create(DOMAINS_CLEANED).map_err(|_| "Error creating file")?;
  write!(output, "{}", existing_domains).unwrap();

  Ok(())
}
