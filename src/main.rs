use std::fs::File;
use std::io::{self, prelude::*, BufReader};

fn main() -> io::Result<()> {
  let file = File::open("pub.txt")?;
  let reader = BufReader::new(file);

  let mut words: Vec<String> = reader
    .lines()
    .map(|line| line.unwrap())
    .map(|line| line.split_whitespace().next().unwrap_or("").to_owned())
    .map(|line| line.split('.').next().unwrap_or("").to_owned())
    .collect::<Vec<String>>();
  words.dedup();

  let with_breaklines = words.join("\n");
  let mut output = File::create("words.txt")?;
  write!(output, "{}", with_breaklines);

  Ok(())
}
