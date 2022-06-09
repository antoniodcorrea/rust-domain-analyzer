mod clean_icann_file;
mod constants;
mod create_non_registered_domains_file;
mod postgresql_client;
mod save_into_database;
use clean_icann_file::clean_icann_file;
use create_non_registered_domains_file::create_non_registered_domains_file;
use dotenv::dotenv;
use save_into_database::save_into_database;
use std::io;

#[tokio::main]
async fn main() -> io::Result<()> {
  dotenv().ok();

  clean_icann_file().unwrap(); // Format and clean file
  save_into_database().await.unwrap(); // Save content in DB for fast queries
  create_non_registered_domains_file().await.unwrap(); // Analyze dictionary to find non matching entries

  Ok(())
}
