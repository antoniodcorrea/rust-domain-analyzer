mod scripts;
mod services;
use dotenv::dotenv;
use scripts::{
  add_prefixes, add_suffixes, clean_original_file, create_combinations,
  create_non_registered_domains_file, save_into_database,
};
use std::io;

#[tokio::main]
async fn main() -> io::Result<()> {
  dotenv().ok();

  clean_original_file().unwrap(); // Format and clean file
  save_into_database().await.unwrap(); // Save content in DB for fast queries
  create_non_registered_domains_file().await.unwrap(); // Analyze dictionary to find non matching entries
                                                       // create_combinations().await.unwrap(); // Analyze dictionary with words combinations
                                                       // add_suffixes().await.unwrap(); // Analyze dictionary with words combinations
                                                       // add_prefixes().await.unwrap(); // Analyze dictionary with words combinations
  Ok(())
}
