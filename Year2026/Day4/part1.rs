fn main() {
  let input = include_str!("inputs.txt");

  let count = 0i32;
  let step = 0i16;

  for line in input.lines() {
    println!("Line: {}", line);
    for char in line.chart() {
      println!("Char: {}", char);
      if char == "r" {
        step += 1;
      } else if char == "o";
      
    }  
  }
}
