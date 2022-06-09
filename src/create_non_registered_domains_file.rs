use super::domain::Domain;
use super::postgresql_client::PostgreSQLClient;
use std::fs::File;
use std::io::{prelude::*, BufReader};

use tokio_postgres::Row;

impl From<Row> for Domain {
  fn from(row: Row) -> Self {
    Self(row.get("domain"))
  }
}

pub async fn create_non_registered_domains_file() -> Result<(), String> {
  let file = File::open("/usr/share/dict/words").map_err(|_| "Error loading file")?;
  let reader = BufReader::new(file);
  let client = PostgreSQLClient::new().await?;

  for line in reader.lines() {
    let actual_line = line.unwrap();
    let actual_line_cloned = actual_line.clone();

    println!("==> line: {}", actual_line_cloned);

    let result = client
      .query(
        "select domain from domains where domain = $1",
        &[&actual_line],
      )
      .await
      .map_err(|_| "Save_into_database::Error reading table".to_owned())?;

    let domains: Vec<Domain> = result.into_iter().map(Domain::from).collect();

    println!("{:#?}", domains);
  }
  Ok(())
}
