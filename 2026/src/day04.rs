//! Day 04: https://adventofcode.com/2026/day/04
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day04/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.

fn width_valid(code: &[u8], width: usize) -> bool {
    for column in 0..width {
        let mut colour: u8 = b'?';

        let mut i = column;
        while i < code.len() {
            let c = code[i];

            if c != b'?' {
                if colour == b'?' {
                    colour = c;
                } else if colour != c {
                    return false;
                }
            }

            i += width;
        }
    }

    true
}

fn smallest_width(code: &[u8]) -> usize {
    for width in 1..=code.len() {
        if width_valid(code, width) {
            return width;
        }
    }
    code.len() // never reached
}

pub fn part1(input: &str) -> u64 {
    let mut total: u64 = 0;
    for line in input.lines() {
        if line.as_bytes().is_empty() {
            continue;
        }
        total += smallest_width(line.as_bytes()) as u64
    }
    total
}

pub fn part2(input: &str) -> u64 {
    smallest_width(input.replace('\n', "").as_bytes()) as u64
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day04/example.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = Some(4);
    const EXPECTED_PART2: Option<u64> = Some(4);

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
