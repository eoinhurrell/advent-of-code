# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) in Rust —
single crate, zero dependencies, one file per day.

## Layout

```
Cargo.toml            project manifest (dependencies, build settings)
src/
  main.rs             the runner: cargo run -- <day> <part>
  dayNN.rs            everything for day NN: solutions + example tests
inputs/
  dayNN/example.txt   the example from the puzzle description
  dayNN/input.txt     your real puzzle input (private — don't share)
scripts/new_day.sh    scaffolds a new day
```

## Daily workflow

1. **Scaffold the day** (creates module, inputs, and wires the runner):
   ```bash
   ./scripts/new_day.sh 3
   ```
2. **Paste inputs**: the example into `inputs/day03/example.txt`, your real
   puzzle input into `inputs/day03/input.txt`.
3. **Read, parse, solve part 1**: edit `src/day03.rs`. Fill in
   `EXPECTED_PART1` with the answer the puzzle page shows for the example.
4. **Test against the example** (the failure messages remind you what's
   missing until everything is filled in):
   ```bash
   cargo test day03::tests::part1    # only day 3, part 1
   cargo test day03                  # all of day 3
   cargo test                        # every day
   ```
5. **Run the real input and submit**:
   ```bash
   cargo run -- 3 1
   ```
6. **Part 2** unlocks on the site once part 1 is accepted — repeat steps
   3–5 for part 2.

## Handy commands

| Command | Does |
|---|---|
| `cargo test day03` | all tests for day 3 |
| `cargo test day03::tests::part1` | only day 3 part 1 (matches both if you add `part1_real` etc.) |
| `cargo test day03::tests::part1_example -- --exact` | that single test |
| `cargo test day03:: -- --nocapture` | show `println!` debugging output |
| `cargo run -- 3 1` | day 3 part 1 on the real input, with timing |
| `cargo run --release -- 3 1` | fully optimized — for slow brute-force days |
| `cargo fmt` | format all code |
| `cargo clippy` | the pedantic linter — treat its hints as free lessons |

(The text after `cargo test` is a substring filter on test names, so
`day03::tests::part1` matches `day03::tests::part1_example`.)

## Rust concepts you'll meet (in reading order)

- **`src/main.rs`** — binary entry point. Shows `env::args()` (CLI args),
  `parse()` returning `Result`, `match` on a tuple, and the `!` never type
  (`fn die() -> !`).
- **Generics** — `fn run<T: Display>(...)` in `main.rs` works for any
  printable return type, which is why days may return `u64`, `i64`,
  `String`... freely.
- **Modules** — `mod day01;` in `main.rs` pulls in `src/day01.rs`;
  `use super::*;` in tests imports the parent file's items;
  `pub` makes items visible outside their module.
- **`include_str!`** — embeds a file's contents at compile time (tests use
  it for the example; the runner reads `input.txt` at runtime instead,
  so you never recompile just to change inputs).
- **`Option<T>` / `expect`** — the `EXPECTED_PART1: Option<u64> = None`
  placeholders: `None` means "not filled in yet", and calling `.expect`
  fails with your message instead of a mystery error.
- **`#[cfg(test)]` / `#[test]`** — test-only compilation and test marking.
- **`todo!()`** — a placeholder that compiles but panics when reached:
  perfect for stubbing part 2 while part 1 is in progress.

## Learning Rust

See **[LEARNING.md](LEARNING.md)** — a Rust-for-AoC course organized by when
you'll need it: mental model, ownership (the short version), parsing, the
collections/iterator phrasebook (Elixir-anchored), and copy-paste shapes for
grids, BFS, and memoized recursion. Snippets are compile-verified.

## When you outgrow zero dependencies

Edit `Cargo.toml`'s `[dependencies]` section (it has ready-to-uncomment
suggestions):

```toml
itertools = "0.14"   # iterator combinators: permutations, chunks, windows
regex = "1"          # parsing that fights back
```

Then `cargo build` fetches them. Useful, in roughly the order you'll want
them: `itertools`, `regex`, `num`, `rayon` (parallel brute force).
