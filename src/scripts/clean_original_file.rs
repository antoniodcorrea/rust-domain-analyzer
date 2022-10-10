use super::constants::{DOMAINS_CLEANED, DOMAINS_ORIGINAL};
use std::fs::File;
use std::io::{prelude::*, BufReader};

pub fn clean_original_file() -> Result<(), String> {
  let file = File::open(DOMAINS_ORIGINAL).map_err(|_| "Error loading original file")?;
  let reader = BufReader::new(file);

  let mut existing_domains: Vec<String> = reader
    .lines()
    .map(|line| line.unwrap())
    .map(|line| line.split_whitespace().next().unwrap_or("").to_owned()) // Get first word from line
    .map(|line| line.split('.').next().unwrap_or("").to_owned()) // Get only domain name, not extension
    .map(|line| line.to_lowercase().replace(' ', "").to_owned()) // Remove whitespaces and set lowercase
    .collect::<Vec<String>>();
  existing_domains.dedup(); // Remove duplicates

  let existing_domains = existing_domains.join("\n"); // Add breaklines
  let mut output = File::create(DOMAINS_CLEANED).map_err(|_| "Error creating file")?;
  write!(output, "{}", existing_domains).unwrap();

  Ok(())
}
