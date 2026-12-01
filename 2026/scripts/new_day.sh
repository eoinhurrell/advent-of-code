#!/usr/bin/env bash
# Scaffold a new Advent of Code day (the Rust cousin of `mix aoc.gen`).
#
#   ./scripts/new_day.sh 4
#
# Creates:
#   src/day04.rs            solution + example tests (all todo!() to start)
#   inputs/day04/example.txt   paste the example from the puzzle page
#   inputs/day04/input.txt     paste your real puzzle input
# and wires day04 into src/main.rs.

set -euo pipefail

DAY="${1:-}"
# :? above fails if no arg; here we validate it's a plausible day number.
if ! [[ "$DAY" =~ ^[0-9]+$ ]] || (( DAY < 1 || DAY > 25 )); then
    echo "usage: scripts/new_day.sh <day 1-25>   e.g. scripts/new_day.sh 4" >&2
    exit 1
fi

DD="$(printf '%02d' "$DAY")"            # 4 -> 04, so files sort nicely
SRC="src/day$DD.rs"
IN_DIR="inputs/day$DD"

if [[ -e "$SRC" ]]; then
    echo "error: $SRC already exists" >&2
    exit 1
fi

# ── input files ─────────────────────────────────────────────────────
# Empty on purpose: you paste the puzzle's example and your own input.
mkdir -p "$IN_DIR"
: > "$IN_DIR/example.txt"
: > "$IN_DIR/input.txt"

# ── solution module ─────────────────────────────────────────────────
# One self-contained file per day: the two solution functions and their
# example tests. (Unquoted EOF so $DD below gets expanded.)
cat > "$SRC" <<EOF
//! Day $DD: https://adventofcode.com/2026/day/$DD
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day$DD/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.

pub fn part1(input: &str) -> u64 {
    todo!("implement day $DD part 1")
}

pub fn part2(input: &str) -> u64 {
    todo!("implement day $DD part 2")
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day$DD/example.txt");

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
EOF

# ── wire into the runner ────────────────────────────────────────────
# Insert a `mod` line and two match arms at the marker comments in
# main.rs. (Skip silently if the day is already wired.)
if grep -q "mod day$DD;" src/main.rs; then
    echo "note: day$DD was already wired into src/main.rs"
else
    if ! grep -q "ADD_NEW_DAY_MOD" src/main.rs || ! grep -q "ADD_NEW_DAY_ARMS" src/main.rs; then
        echo "warning: markers missing in src/main.rs — wire day$DD in by hand:" >&2
        echo "         mod day$DD;   (near the other day modules)" >&2
        echo "         ($DAY, 1) => run(...), ($DAY, 2) => run(...)   (inside the match)" >&2
    else
        sed -i "s|// ADD_NEW_DAY_MOD|mod day$DD;\n// ADD_NEW_DAY_MOD|" src/main.rs
        sed -i "s|        // ADD_NEW_DAY_ARMS|        // ADD_NEW_DAY_ARMS\n        ($DAY, 1) => run(\"day $DAY · part 1\", day$DD::part1, \&load_input($DAY)),\n        ($DAY, 2) => run(\"day $DAY · part 2\", day$DD::part2, \&load_input($DAY)),|" src/main.rs
    fi
fi

cargo fmt

echo "created $SRC + $IN_DIR/{example.txt,input.txt}"
echo "next:"
echo "  1. paste the puzzle example into $IN_DIR/example.txt"
echo "  2. paste your puzzle input into $IN_DIR/input.txt"
echo "  3. implement part1, put the example's expected answer in the test"
echo "  4. cargo test day$DD::tests::part1    # red -> green"
echo "  5. cargo run -- $DAY 1                # run the real input"
