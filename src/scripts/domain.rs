use crate::error::Result;
use crate::services::PostgreSQLClient;
use std::collections::HashSet;

pub async fn batch_check_available(client: &PostgreSQLClient, candidates: Vec<String>) -> Result<Vec<String>> {
  let mut available = Vec::new();
  for chunk in candidates.chunks(1000) {
    let chunk_vec: Vec<String> = chunk.to_vec();
    let registered: HashSet<String> = client
      .query(
        "SELECT domain FROM domains WHERE domain = ANY($1::text[])",
        &[&chunk_vec],
      )
      .await?
      .into_iter()
      .map(|row| row.get::<_, String>("domain"))
      .collect();
    for domain in chunk {
      if !registered.contains(domain) {
        available.push(domain.clone());
      }
    }
  }
  Ok(available)
}
