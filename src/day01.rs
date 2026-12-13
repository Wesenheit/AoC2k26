use std::collections::HashMap;

fn count_lines(input: &str) -> HashMap<&str, i64> {
    let mut counts: HashMap<&str, i64> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }
    counts
}

fn extreme_three_product(input: &str, lowest: bool) -> i64 {
    let mut entries: Vec<(&str, i64)> = count_lines(input).into_iter().collect();
    if lowest {
        entries.sort_by_key(|&(_, count)| count);
    } else {
        entries.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    }
    assert!(
        entries.len() >= 3,
        "expected at least 3 distinct values, found {}",
        entries.len()
    );
    entries
        .iter()
        .take(3)
        .map(|(value, _)| value.parse::<i64>().expect("value is not an integer"))
        .product::<i64>()
}

pub fn part1(input: &str) -> Option<i64> {
    Some(extreme_three_product(input, false))
}

pub fn part2(input: &str) -> Option<i64> {
    Some(extreme_three_product(input, true))
}

#[cfg(test)]
mod tests {}
