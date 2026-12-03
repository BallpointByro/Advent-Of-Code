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

    let mut count = 0;

    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            if (x1, y1) == (x2, y2) {
                continue;
            }
            let dx = x2 - x1;
            let dy = y2 - y1;

            if dx == 0 || dy == 0 {
                let corner3 = (x1 - dy, y1 + dx);
                let corner4 = (x2 - dy, y2 + dx);

                if trees.contains(&corner3) && trees.contains(&corner4) {
                    count += 1;
                }
            }
        }
    }

    let new_count = count / 4;
    println!("Part 1 Answer: {}", new_count);
}
