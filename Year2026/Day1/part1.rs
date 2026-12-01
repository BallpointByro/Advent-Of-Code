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

fn main() {
    let input = include_str!("inputs.txt");
    let mut dictionary: HashMap<i64, i64> = HashMap::new();

    for line in input.lines() {
        if let Ok(num) = line.trim().parse::<i64>() {
            *dictionary.entry(num).or_insert(0) += 1;
        }
    }

    let most = readTopMost(&dictionary);
    let answer = most[0].0 * most[1].0 * most[2].0;
    println!("THE ANSWER: {}", answer);
}
