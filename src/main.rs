mod scripts;
mod services;
use dotenv::dotenv;
use scripts::{add_prefixes, add_suffixes, create_combinations, create_non_registered_domains_file, remove_duplicates, setup};
use std::{env, io};

#[tokio::main]
async fn main() -> io::Result<()> {
  dotenv().ok();

  let args: Vec<String> = env::args().collect();
  if args.len() > 1 && args[1].as_str() == "setup" {
    println!("{}", "Creating setup...");

    setup().await.unwrap();

    println!("{}", "Setup finished.");

    return Ok(());
  }

  println!("{}", "Analizing...");
  create_non_registered_domains_file()
    .await
    .unwrap(); // Analyze dictionary to find non matching entries
  if args.len() > 1 && args[1].as_str() == "create_combinations" {
    println!("{}", "Creating combinations...");

    create_combinations().await.unwrap(); // Analyze dictionary with words combinations
  }

  add_suffixes().await.unwrap(); // Analyze dictionary with words combinations
  add_prefixes().await.unwrap(); // Analyze dictionary with words combinations
  remove_duplicates().unwrap(); // Analyze dictionary with words combinations

  println!("{}", "Finished.");

  Ok(())
}
