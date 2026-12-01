use std::collections::HashMap;

#[allow(non_snake_case)]
fn readTopMost(dictionary: &HashMap<i64, i64>) -> Vec<(i64, i64)> {
    let mut entries: Vec<(i64, i64)> = dictionary
        .iter()
        .map(|(&key, &count)| (key, count))
        .collect();

    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    entries.truncate(3);
    entries
}

#[allow(non_snake_case)]
// Does the same as readTopMost but flips sorted dictionary from descending to ascending order. :)
fn readBottomMost(dictionary: &HashMap<i64, i64>) -> Vec<(i64, i64)> {
    let mut entries: Vec<(i64, i64)> = dictionary
        .iter()
        .map(|(&key, &count)| (key, count))
        .collect();

    entries.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    entries.truncate(3);
    entries
}

fn main() {
    let input = include_str!("inputs.txt");
    let mut dictionary: HashMap<i64, i64> = HashMap::new();

    for line in input.lines() {
        if let Ok(num) = line.trim().parse::<i64>() {
            *dictionary.entry(num).or_insert(0) += 1;
        }
    }

    let most = readTopMost(&dictionary);
    let answer1 = most[0].0 * most[1].0 * most[2].0;
    println!("TopMost: {}", answer1);
    let bottom = readBottomMost(&dictionary);
    let answer2 = bottom[0].0 * bottom[1].0 * bottom[2].0;
    println!("BottomMost: {}", answer2)
}
