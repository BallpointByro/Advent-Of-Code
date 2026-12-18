// Basic Structure

fn main() {
    let input = include_str!("inputs.txt");

    println!("Puzzle Input: {}", input);

    for line in input.lines() {
      println!("Checking Line: {}", line);

      for char in line.char() {
        println!("Checking Char: {}", char);
      }
    }
}
