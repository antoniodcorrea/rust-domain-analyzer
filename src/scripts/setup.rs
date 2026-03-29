use crate::error::Result;
use crate::services::PostgreSQLClient;
use super::clean_data_to_file::clean_data_to_file;
use super::constants::{DOMAINS_CLEANED, DOMAINS_ORIGINAL_FILES};
use super::save_into_database::save_into_database;
use std::fs::{self, File};

pub async fn setup(client: &PostgreSQLClient) -> Result<()> {
  let paths = fs::read_dir(DOMAINS_ORIGINAL_FILES)?
    .map(|dir_entry| dir_entry.map(|entry| entry.path()))
    .collect::<std::io::Result<Vec<_>>>()?;

  for path in paths {
    clean_data_to_file(path.clone()).await?;
    save_into_database(client).await?;
    File::create(DOMAINS_CLEANED)?;
    fs::remove_file(path)?;
  }

  Ok(())
}
