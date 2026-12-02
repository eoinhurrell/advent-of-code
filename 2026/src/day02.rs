//! Day 02: https://adventofcode.com/2026/day/02
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day02/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.

fn pair_distance(ring: &str, a: char, b: char) -> Option<usize> {
    let chars: Vec<char> = ring.chars().collect();
    let len = chars.len();

    let ia = chars.iter().position(|&c| c == a)?;
    let ib = chars.iter().position(|&c| c == b)?;

    let dist = (ib + len - ia) % len;
    Some(if dist == 0 { len } else { dist })
}

pub fn part1(input: &str) -> u64 {
    let input = input.trim();
    let ring = "roygbv";

    let stops: Vec<char> = std::iter::once('r')
        .chain(input.chars())
        .collect();

    let total: usize = stops
        .windows(2)
        .map(|w| pair_distance(ring, w[0], w[1]))
        .sum::<Option<usize>>()
        .expect("uinexpected color");

    total as u64
}

pub fn part2(input: &str) -> u64 {
    let ring = ['r', 'o', 'y', 'g', 'b', 'v'];
    let idx = |c: char| ring.iter().position(|&x| x == c).expect("bad color");
    let n = input.trim().chars().count();

    let mut counts = [0usize; 6];
    for c in input.trim().chars() {
        counts[idx(c)] += 1;
    }

    let mut pos = idx('r'); // robot starts at red
    let mut total = 0usize;

    for _ in 0..n {
        // among colors with counts left, find the one furthest forward.
        // trick: (6 + pos - i) % 6 is the "backward distance", which is
        // smallest exactly when the forward distance is biggest (0 = same color)
        let next = (0..6)
            .filter(|&i| counts[i] > 0)
            .min_by_key(|&i| (6 + pos - i) % 6)
            .expect("no instructions left");

        let d = (next + 6 - pos) % 6;
        total += if d == 0 { 6 } else { d };

        counts[next] -= 1;
        pos = next;
    }

    total as u64
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day02/example.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = Some(11);
    const EXPECTED_PART2: Option<u64> = None;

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
