mod scripts;
mod services;
use dotenv::dotenv;
use scripts::{add_prefixes, add_suffixes, create_combinations, create_non_registered_domains_file, setup};
use std::{env, io};

#[tokio::main]
async fn main() -> io::Result<()> {
  dotenv().ok();

  let args: Vec<String> = env::args().collect();
  if args.len() > 1 && args[1].as_str() == "setup" {
    setup().await.unwrap();

    return Ok(());
  }

  create_non_registered_domains_file()
    .await
    .unwrap(); // Analyze dictionary to find non matching entries
  if args.len() > 1 && args[1].as_str() == "create_combinations" {
    create_combinations().await.unwrap(); // Analyze dictionary with words combinations
  }
  add_suffixes().await.unwrap(); // Analyze dictionary with words combinations
  add_prefixes().await.unwrap(); // Analyze dictionary with words combinations

  Ok(())
}
