use super::super::services::PostgreSQLClient;
use std::env;

pub async fn save_into_database() -> Result<(), String> {
  let client = PostgreSQLClient::new().await?;
  let project_path = env::var("PROJECT_PATH").unwrap();

  client
    .query("drop table if exists domains", &[])
    .await
    .map_err(|_| "Save_into_database::Error deleting table".to_owned())?;

  client
    .query(
      "create table if not exists \"domains\" (\"domain\" text)",
      &[],
    )
    .await
    .map_err(|_| "Save_into_database::Error creating table".to_owned())?;

  client
    .query(
      &format!(
        "{}{}{}",
        "copy domains from '",
        project_path,
        "src/source_files/domains_cleaned.txt' (delimiter('|'))"
      ),
      &[],
    )
    .await
    .map_err(|_| "Save_into_database::Error importing file content into DB".to_owned())?;

  client
    .query("create index dd on domains(domain)", &[])
    .await
    .map_err(|_| "Save_into_database::Error creating indexes".to_owned())?;

  Ok(())
}
