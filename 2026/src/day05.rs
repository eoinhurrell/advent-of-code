//! Day 05: https://adventofcode.com/2026/day/05
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day05/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.
enum Button {
    Append(String),          // [9]: keep as text, it gets stuck on the end
    Multiply(u64),           // [*9]
    Divide(u64),             // [/2]
    Replace(String, String), // [1->9]
    Oct,                     // [oct]
    Backspace,               // [bksp]
}

fn press(button: &Button, n: u64) -> u64 {
    // match button {
    //     Button::Multiply(a) => n * a,
    //     Button::Divide(a) => n / a,
    //     Button::Oct => format!("{:o}", n).parse().unwrap(),
    //     Button::Append(String),          // [9]: keep as text, it gets stuck on the end
    //     Button::Replace(String, String), // [1->9]
    //     Button::Backspace,               // [bksp]
    // }
    0 as u64
}

pub fn part1(input: &str) -> u64 {
    todo!("implement day 05 part 1")
}

pub fn part2(input: &str) -> u64 {
    todo!("implement day 05 part 2")
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day05/example.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = None;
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
