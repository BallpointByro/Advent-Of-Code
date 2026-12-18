fn main() {
    let input = include_str!("inputs.txt");

    println!("Puzzle Input: {}", input);

    for line in input.lines() {
        println!("Checking Line: {}", line);

        for char in line.chars() {
            match char {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => unreachable!(),
            }
        }
    }
}
