use crate::error::Result;
use super::constants::DOMAINS_AVAILABLE;
use std::{
  collections::BTreeSet,
  fs::File,
  io::{BufRead, BufReader, Write},
};

pub fn remove_duplicates() -> Result<()> {
  let file = File::open(DOMAINS_AVAILABLE)?;
  let reader = BufReader::new(file);

  let lines = reader
    .lines()
    .collect::<std::io::Result<Vec<String>>>()?;

  let deduplicated: Vec<String> = lines.into_iter().collect::<BTreeSet<String>>().into_iter().collect();

  let mut file = File::create(DOMAINS_AVAILABLE)?;
  for line in deduplicated {
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")?;
  }

  Ok(())
}
