use dotenv::dotenv;
use std::fs::File;
use std::io::{self, prelude::*, BufReader};

fn main() -> io::Result<()> {
  dotenv().ok();

  let file = File::open("icann_domain_list.txt")?;
  let reader = BufReader::new(file);

  let mut existing_domains: Vec<String> = reader
    .lines()
    .map(|line| line.unwrap())
    .map(|line| line.split_whitespace().next().unwrap_or("").to_owned())
    .map(|line| line.split('.').next().unwrap_or("").to_owned())
    .collect::<Vec<String>>();
  existing_domains.dedup();

  let existing_domains = existing_domains.join("\n");
  let mut output = File::create("existing_domains.txt")?;
  write!(output, "{}", existing_domains);

  // let file = File::open("/usr/share/dict/words")?;

  Ok(())
}
