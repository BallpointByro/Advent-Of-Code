fn main() {
  let input = include_str!("inputs.txt");
  let count = 0i32;

  for line in input {
    println!("Checking Line: {}", line);
    let hash_index = my_string.find("#");
    count += hash_index;
  }
  println!("The answer: {}", count);
}
