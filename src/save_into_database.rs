use super::postgresql_client::PostgreSQLClient;

pub async fn save_into_database(path: &str) -> Result<(), String> {
  let client = PostgreSQLClient::new().await?;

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
      &format!("{}{}{}", "copy domains from '", path, "' (delimiter('|'))"),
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
