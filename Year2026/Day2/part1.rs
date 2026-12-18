fn main() {
    let input = include_str!("input.txt");

    println!("Puzzle Input: {}", input);

    let mut current: u8 = 0;
    let mut total: u64 = 0;

    for line in input.lines() {
        println!("Checking Line: {}", line);

        for char in line.chars() {
            let values: u8 = match char {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => unreachable!(),
            };

            let diff = (values + 6 - current) % 6;
            let step = if diff == 0 { 6 } else { diff };

            total += step as u64;
            current = values;
        }
    }

    println!("Part 1: {}", total);
}
