use crate::error::Result;
use super::constants::DOMAINS_AVAILABLE;
use std::{
  collections::BTreeSet,
  fs::File,
  io::{BufRead, BufReader, Write},
};

pub(crate) fn deduplicate_sorted(lines: Vec<String>) -> Vec<String> {
  let set: BTreeSet<String> = lines.into_iter().collect();
  set.into_iter().collect()
}

pub fn remove_duplicates() -> Result<()> {
  let file = File::open(DOMAINS_AVAILABLE)?;
  let reader = BufReader::new(file);

  let lines = reader
    .lines()
    .collect::<std::io::Result<Vec<String>>>()?;

  let deduplicated = deduplicate_sorted(lines);

  let mut file = File::create(DOMAINS_AVAILABLE)?;
  for line in deduplicated {
    file.write_all(line.as_bytes())?;
    file.write_all(b"\n")?;
  }

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::deduplicate_sorted;

  #[test]
  fn test_deduplicate_sorted() {
    let cases: &[(&str, &[&str], &[&str])] = &[
      ("empty input", &[], &[]),
      ("no duplicates already sorted", &["apple", "banana"], &["apple", "banana"]),
      ("no duplicates unsorted", &["zebra", "apple"], &["apple", "zebra"]),
      ("with duplicates", &["banana", "apple", "banana"], &["apple", "banana"]),
      ("all identical", &["same", "same", "same"], &["same"]),
    ];
    for (name, input, expected) in cases {
      let result = deduplicate_sorted(input.iter().map(|domain| domain.to_string()).collect());
      let expected: Vec<String> = expected.iter().map(|domain| domain.to_string()).collect();
      assert_eq!(result, expected, "case: {name}");
    }
  }
}
