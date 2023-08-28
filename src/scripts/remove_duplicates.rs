use super::constants::DOMAINS_AVAILABLE;
use std::{
  collections::BTreeSet,
  fs::File,
  io::{BufRead, BufReader, Write},
};

pub fn remove_duplicates() -> Result<(), String> {
  let file = File::open(DOMAINS_AVAILABLE).expect("file error");
  let reader = BufReader::new(file);

  let lines: BTreeSet<_> = reader
    .lines()
    .map(|l| l.expect("Couldn't read a line"))
    .collect();

  let mut file = File::create(DOMAINS_AVAILABLE).expect("file error");

  for line in lines {
    file
      .write_all(line.as_bytes())
      .expect("Couldn't write to file");

    file
      .write_all(b"\n")
      .expect("Couldn't write to file");
  }

  Ok(())
}
