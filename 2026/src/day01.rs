//! Day 01: https://adventofcode.com/2026/day/01
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day01/input.txt.

use std::collections::HashMap;

fn count_ids(input: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for id in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

fn most_common<'a>(counts: &HashMap<&'a str, usize>, n: usize) -> Vec<(&'a str, usize)> {
    let mut items: Vec<_> = counts.iter().map(|(&k, &v)| (k, v)).collect();
    // Sort by count descending, then by id so ties come out in a stable order
    items.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    items.truncate(n);
    items
}

fn least_common<'a>(counts: &HashMap<&'a str, usize>, n: usize) -> Vec<(&'a str, usize)> {
    let mut items: Vec<_> = counts.iter().map(|(&k, &v)| (k, v)).collect();
    // Sort by count ascending, then by id so ties come out in a stable order
    items.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
    items.truncate(n);
    items
}

pub fn part1(input: &str) -> u64 {
    let counts = count_ids(&input);
    let top = most_common(&counts, 3);
    let product: u64 = top
        .iter()
        .map(|(id, _count)| id.parse::<u64>().expect("id wasn't a number"))
        .product();

    product
}

pub fn part2(input: &str) -> u64 {
    let counts = count_ids(&input);
    let bottom = least_common(&counts, 3);
    let product: u64 = bottom
        .iter()
        .map(|(id, _count)| id.parse::<u64>().expect("id wasn't a number"))
        .product();

    product
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day01/example.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = Some(186276);
    const EXPECTED_PART2: Option<u64> = Some(193050);

    #[test]
    fn part1_example() {
        let expected = EXPECTED_PART1
            .expect("set EXPECTED_PART1 to the example's answer from the puzzle page");
        assert_eq!(part1(EXAMPLE), expected);
    }

    #[test]
    fn part2_example() {
        // Part 2 unlocks on the website once part 1 is solved. Same drill.
        let expected = EXPECTED_PART2
            .expect("set EXPECTED_PART2 to the example's answer from the puzzle page");
        assert_eq!(part2(EXAMPLE), expected);
    }
}
