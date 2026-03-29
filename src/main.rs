mod error;
mod scripts;
mod services;

use dotenv::dotenv;
use error::Result;
use scripts::{
  create_combinations, create_non_registered_domains_file, find_affix_domains, remove_duplicates, setup,
  AffixPosition, DICTIONARY_PREFIXES, DICTIONARY_SUFFIXES,
};
use services::PostgreSQLClient;
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
  dotenv().ok();

  let args: Vec<String> = env::args().collect();
  let client = PostgreSQLClient::new().await?;

  if args.len() > 1 && args[1].as_str() == "setup" {
    println!("Creating setup...");
    setup(&client).await?;
    println!("Setup finished.");
    return Ok(());
  }

  println!("Analyzing...");
  create_non_registered_domains_file(&client).await?;
  if args.len() > 1 && args[1].as_str() == "create_combinations" {
    println!("Creating combinations...");
    create_combinations(&client).await?;
  }

  find_affix_domains(DICTIONARY_SUFFIXES, AffixPosition::Suffix, &client).await?;
  find_affix_domains(DICTIONARY_PREFIXES, AffixPosition::Prefix, &client).await?;
  remove_duplicates()?;

  println!("Finished.");
  Ok(())
}
