//! Advent of Code 2026 — command-line runner.
//!
//! Usage: cargo run -- <day> <part>      e.g. cargo run -- 1 1
//!
//! Each day lives in its own module (src/dayNN.rs) exposing `part1` and
//! `part2`. This file knows nothing about how puzzles are solved — it
//! just parses arguments, loads the input file, dispatches, and prints
//! the answer with a timing.

// ── day modules ─────────────────────────────────────────────────────
// One line per day, pointing at src/dayNN.rs. scripts/new_day.sh adds
// these for you (and the match arms below).
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
// ADD_NEW_DAY_MOD

use std::env;
use std::fmt::Display;
use std::process;
use std::time::Instant;

fn main() {
    // Command-line arguments. The first value from env::args() is the
    // program path itself, so we skip it — "cargo run -- 1 1" leaves
    // us with the vector ["1", "1"].
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: cargo run -- <day> <part>    e.g. cargo run -- 1 1");
        process::exit(2);
    }

    // parse() returns a Result: Ok(number) or Err if the text wasn't a
    // number. unwrap_or_else only runs its closure in the Err case.
    let day: u32 = args[0]
        .parse()
        .unwrap_or_else(|_| die(format!("day should be a number, got {:?}", args[0])));
    let part: u32 = args[1]
        .parse()
        .unwrap_or_else(|_| die(format!("part should be 1 or 2, got {:?}", args[1])));
    if !(1..=25).contains(&day) {
        die(format!("day must be 1-25, got {day}"));
    }
    if !(1..=2).contains(&part) {
        die(format!("part must be 1 or 2, got {part}"));
    }

    // Pick the right function for this (day, part) pair and run it.
    // Each arm loads its own input, so an unscaffolded day hits the
    // catch-all below without any file I/O happening first.
    // The (day, part) => ... arms here are added by scripts/new_day.sh.
    match (day, part) {
        // ADD_NEW_DAY_ARMS
        (10, 1) => run("day 10 · part 1", day10::part1, &load_input(10)),
        (10, 2) => run("day 10 · part 2", day10::part2, &load_input(10)),
        (9, 1) => run("day 9 · part 1", day09::part1, &load_input(9)),
        (9, 2) => run("day 9 · part 2", day09::part2, &load_input(9)),
        (8, 1) => run("day 8 · part 1", day08::part1, &load_input(8)),
        (8, 2) => run("day 8 · part 2", day08::part2, &load_input(8)),
        (7, 1) => run("day 7 · part 1", day07::part1, &load_input(7)),
        (7, 2) => run("day 7 · part 2", day07::part2, &load_input(7)),
        (6, 1) => run("day 6 · part 1", day06::part1, &load_input(6)),
        (6, 2) => run("day 6 · part 2", day06::part2, &load_input(6)),
        (5, 1) => run("day 5 · part 1", day05::part1, &load_input(5)),
        (5, 2) => run("day 5 · part 2", day05::part2, &load_input(5)),
        (4, 1) => run("day 4 · part 1", day04::part1, &load_input(4)),
        (4, 2) => run("day 4 · part 2", day04::part2, &load_input(4)),
        (3, 1) => run("day 3 · part 1", day03::part1, &load_input(3)),
        (3, 2) => run("day 3 · part 2", day03::part2, &load_input(3)),
        (2, 1) => run("day 2 · part 1", day02::part1, &load_input(2)),
        (2, 2) => run("day 2 · part 2", day02::part2, &load_input(2)),
        (1, 1) => run("day 1 · part 1", day01::part1, &load_input(1)),
        (1, 2) => run("day 1 · part 2", day01::part2, &load_input(1)),
        _ => die(format!(
            "day {day} isn't scaffolded yet — try: scripts/new_day.sh {day}"
        )),
    }
}

/// Run one part function against the input, timing it, printing the answer.
///
/// `<T: Display>` is a *generic*: "T is any type printable with {}" — so
/// days are free to return u64, i64, usize, String... whatever fits.
/// `fn(&str) -> T` is a function pointer: part1/part2 passed as values.
fn run<T: Display>(label: &str, part: fn(&str) -> T, input: &str) {
    let start = Instant::now();
    let answer = part(input);
    println!("{label}: {answer}   ({:.2?})", start.elapsed());
}

/// Read inputs/dayNN/input.txt — your real puzzle input.
///
/// The path is relative to where you invoke cargo; `cargo run` starts in
/// the project root, so plain relative paths work from your terminal.
fn load_input(day: u32) -> String {
    let path = format!("inputs/day{day:02}/input.txt"); // {day:02} => zero-padded, day 4 -> 04
    match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => die(format!(
            "couldn't read {path}: {err}\nhint: paste your puzzle input into that file first"
        )),
    }
}

/// Print an error and exit with a failure code.
///
/// The `-> !` return type means "never returns normally" — the compiler
/// therefore knows everything after a die() call is unreachable, which
/// is why it type-checks inside unwrap_or_else above.
fn die(msg: impl Display) -> ! {
    eprintln!("error: {msg}");
    process::exit(1);
}
