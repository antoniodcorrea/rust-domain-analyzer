mod create_non_registered_domains_file;
mod domain;
mod postgresql_client;
mod save_into_database;
use create_non_registered_domains_file::create_non_registered_domains_file;
use dotenv::dotenv;
use save_into_database::save_into_database;
use std::env;
use std::fs::File;
use std::io::{self, prelude::*, BufReader};

#[tokio::main]
async fn main() -> io::Result<()> {
  dotenv().ok();

  let args: Vec<_> = env::args().collect();
  let path = &args[1];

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
  let mut output = File::create("cleaned_domain_list.txt")?;
  write!(output, "{}", existing_domains).unwrap();

  save_into_database(path).await.unwrap();
  create_non_registered_domains_file().await.unwrap();

  Ok(())
}
