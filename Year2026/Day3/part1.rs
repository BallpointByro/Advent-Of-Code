use std::collections::HashSet;

fn main() {
    let input = include_str!("inputs.txt");
    let mut trees: HashSet<(i64, i64)> = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert((x as i64, y as i64));
            }
        }
    }

    println!("Trees: {}", trees.len());
}
