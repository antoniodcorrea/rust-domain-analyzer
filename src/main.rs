use std::fs::File;
use std::io::{self, prelude::*, BufReader};

fn main() -> io::Result<()> {
  let file = File::open("pub.txt")?;
  let reader = BufReader::new(file);

  println!("-----------");
  println!("{:#?}", reader);
  println!("-----------");

  Ok(())
}
