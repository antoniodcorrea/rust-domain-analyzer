use super::clean_data_to_file;
use super::constants::{DOMAINS_CLEANED, DOMAINS_ORIGINAL_FILES};
use super::save_into_database;
use std::fs::File;
use std::{fs, io};

pub async fn setup() -> Result<(), String> {
  let paths = fs::read_dir(DOMAINS_ORIGINAL_FILES)
    .unwrap()
    .map(|res| res.map(|e| e.path()))
    .collect::<Result<Vec<_>, io::Error>>()
    .map_err(|e| e.to_string())?;

  for path in paths {
    clean_data_to_file(path.clone()).await.unwrap(); // Format and clean file
    save_into_database().await.unwrap(); // Save content in DB for fast queries

    // Clean domains cleaned file after saving data into DB
    File::create(DOMAINS_CLEANED).map_err(|e| e.to_string())?;
    fs::remove_file(path).unwrap();
  }

  return Ok(());
}
