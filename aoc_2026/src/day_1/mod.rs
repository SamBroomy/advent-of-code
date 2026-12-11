use std::collections::HashMap;
fn parse(input: &str) -> Vec<(i32, i32)> {
    let mut input = input
        .lines()
        .map(|l| l.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut acc, i| {
            acc.entry(i).and_modify(|count| *count += 1).or_insert(1);
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();

    input.sort_by_key(|(_k, v)| *v);
    input
}

#[inline]
pub fn part1(input: &str) -> i32 {
    let items = parse(input);
    items.into_iter().rev().take(3).map(|(k, _v)| k).product()
}

#[inline]
pub fn part2(input: &str) -> i32 {
    let items = parse(input);
    items.into_iter().take(3).map(|(k, _v)| k).product()
}

common::aoc_test!(186276, 239018234, 193050, 136246968);
