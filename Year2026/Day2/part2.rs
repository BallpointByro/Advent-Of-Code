fn main() {
    let input = include_str!("input.txt");

    // Phase 1: Count all colors across the input
    let mut counts = [0u64; 6];
    for line in input.lines() {
        for ch in line.trim().chars() {
            let idx: usize = match ch {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => continue,
            };
            counts[idx] += 1;
        }
    }

    // Phase 2: Calculate the maximum distance
    let mut current: usize = 0;
    let mut total: u64 = 0;

    if counts[0] > 0 {
        total += counts[0] * 6;
        counts[0] = 0;
    }

    while counts.iter().any(|&c| c > 0) {
        for jump in (1..=5).rev() {
            let next = (current + jump) % 6;
            if counts[next] > 0 {
                total += jump as u64 + (counts[next] - 1) * 6;
                counts[next] = 0;
                current = next;
                break;
            }
        }
    }

    println!("Part 2: {}", total);
}
