use super::constants::DOMAINS_CLEANED;
use std::fs::File;
use std::io::{prelude::*, BufReader};
use std::path::PathBuf;

pub(crate) fn clean_domain_line(line: &str) -> String {
  let first_word = line.split_whitespace().next().unwrap_or("");
  let domain_name = first_word.split('.').next().unwrap_or("");
  domain_name.to_lowercase().replace(' ', "")
}

pub async fn clean_data_to_file(path_domain_original: PathBuf) -> Result<(), String> {
  let file = File::open(path_domain_original).map_err(|_| "Error loading original file")?;
  let reader = BufReader::new(file);

  let mut existing_domains: Vec<String> = reader
    .lines()
    .map(|line| line.unwrap())
    .map(|line| clean_domain_line(&line))
    .collect::<Vec<String>>();
  existing_domains.dedup(); // Remove duplicates

  let existing_domains = existing_domains.join("\n"); // Add breaklines
  let mut output = File::create(DOMAINS_CLEANED).map_err(|_| "Error creating file")?;
  write!(output, "{}", existing_domains).unwrap();

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::clean_domain_line;

  #[test]
  fn test_clean_domain_line() {
    let cases = [
      ("basic tld stripping", "example.com", "example"),
      ("uppercase normalization", "EXAMPLE.COM", "example"),
      ("multi-label domain", "sub.example.co.uk", "sub"),
      ("icann line with extra columns", "example.com 2023-01-01 active", "example"),
      ("whitespace-only input", "   ", ""),
      ("empty string", "", ""),
      ("no tld", "nodot", "nodot"),
    ];
    for (name, input, expected) in cases {
      assert_eq!(clean_domain_line(input), expected, "case: {name}");
    }
  }
}
