use std::collections::HashMap;

fn main() {
  // Get the contents of input.txt
  let input = include_str!("inputs.txt");

  let dictionary: HashMap<&str, String> = HashMap::new();

  for line in input.lines() {
      for (key, value) in &dictionary {
          println!("{}: {}", key, value);
      }
      println!("{}", line)
  }
}
