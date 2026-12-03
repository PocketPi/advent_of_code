use std::collections::HashMap;

fn main() {
    let input = aoc::read_input();

    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let value = line.parse::<u64>().expect("Line is not a number");
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut by_frequency = counts.iter().collect::<Vec<_>>();
    by_frequency.sort_by(|(_, a), (_, b)| b.cmp(a));

    let top_three = by_frequency
        .iter()
        .take(3)
        .map(|&(value, _)| value)
        .product::<u64>();
    println!("Part 1: {}", top_three);

    let bottom_three = by_frequency
        .iter()
        .rev()
        .take(3)
        .map(|&(value, _)| value)
        .product::<u64>();
    println!("Part 2: {}", bottom_three);
}
