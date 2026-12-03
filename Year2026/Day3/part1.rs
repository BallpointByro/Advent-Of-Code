fn main() {
    let input = include_str!("inputs.txt");
    let mut count = 0i32;

    for line in input.lines() {
        println!("Checking Line: {}", line);
        let hash_index = line.find("#");
        println!("Hash Index: {:?}", hash_index);
        count += hash_index;
    }
    println!("The answer: {}", count);
}
