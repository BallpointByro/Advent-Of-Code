fn main() {
    let input = include_str!("inputs.txt");

    let mut total: usize = 0;

    for line in input.lines() {
        println!("Line: {}", line);

        let chars: Vec<char> = line.trim().chars().collect();
        if chars.is_empty() {
            continue;
        }

        let mut best_k = chars.len();
        for k in 1..chars.len() {
            if fits_pattern(&chars, k) {
                best_k = k;
                break;
            }
        }

        total += best_k;
    }

    println!("Part 1: {}", total);
}

fn fits_pattern(chars: &[char], k: usize) -> bool {
    for offset in 0..k {
        let mut expected: Option<char> = None;

        for &ch in chars[offset..].iter().step_by(k) {
            if ch == '?' {
                continue;
            }

            match expected {
                None => {
                    expected = Some(ch);
                }
                Some(prev) => {
                    if prev != ch {
                        return false;
                    }
                }
            }
        }
    }
    true
}
