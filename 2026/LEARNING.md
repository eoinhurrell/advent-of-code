# Learning Rust for Advent of Code

Companion to `README.md` (the how-to-run guide). This is the how-to-Rust
guide, organized by when you'll need it. Snippets are compile-verified.
You know Elixir — comparisons lean on that where it helps.

## Contents

0. The mental model
1. Ownership, the AoC-sized version (String vs &str lives here)
2. Your day-one toolkit: parsing input
3. The shape of a day file
4. Collections: which one when
5. Iterators: the engine (+ Elixir phrasebook)
6. match and friends
7. Modeling puzzles: structs, enums, derive
8. Numbers: types, overflow, casting
9. The recurring shapes: grid, BFS, memoized recursion, counting
10. Debugging and workflow
11. Gotchas index: what the compiler is trying to tell you
12. When std isn't enough: crates

---

## 0. The mental model

Five things make Rust feel different. All five pay off within a week.

**Everything is an expression.** `if`, `match`, and even `loop` produce
values, like in Elixir:

```rust
let parity = if n % 2 == 0 { "even" } else { "odd" };
let limit = loop {
    x *= 2;
    if x > 1000 { break x; }   // loop "returns" x
};
```

**No null, no exceptions.** Absence is `Option<T>` (`Some(v)` or `None`),
failure is `Result<T, E>` — Elixir's `{:ok, v}` / `{:error, e}`, except
the compiler forces you to deal with both. `.unwrap()` says "trust me"
and panics if wrong — fine and honest during AoC.

**No garbage collector — ownership instead.** Every value has exactly one
owner; passing it hands ownership over ("moves" it); `&x` lends a
read-only view. §1 boils this down to the few cases that matter to you.

**Compiled and static.** Types are checked before anything runs, and the
error messages contain *fixes* — read the `help:` lines, they are
usually right. This is the main way you'll learn: the compiler is a
very strict pair programmer.

**Data and behavior are separate.** `struct`/`enum` hold data, `impl`
blocks add functions. No classes, no inheritance. Pattern matching does
the polymorphism — like Elixir's multiple function heads, in one place.

## 1. Ownership, the AoC-sized version

The full theory can wait. In practice:

- Integers, `char`, `bool`, and small structs of them are `Copy` — pass
  them around freely, never think about it.
- Bigger things (`String`, `Vec`, `HashMap`) **move** when assigned or
  passed. To keep using the original, lend it: `&x` (read) or `&mut x`
  (modify).
- When the compiler says "value moved", the fix is always one of:
  borrow it instead (`&`), or `.clone()` it. At AoC scale cloning is
  perfectly fine — don't hero-worship performance.

Rule of thumb for strings — the one confusion every beginner hits:

| | owns the bytes? | where you'll meet it |
|---|---|---|
| `String` | yes | built with `to_string()` / `format!`; stored in structs and collections |
| `&str` | no — a borrowed view | string literals, function parameters, items from `.lines()` / `.split()` |

So: **take `&str` in function parameters, return `String` when you build
one, store `String` in your structs.** Slicing a `String` gives `&str`:
`&s[1..4]`, `&s[..]`.

Everything is immutable by default; opt into change with `let mut`.
Lifetimes (`'a`) are the annotation system for borrows — you will
almost never write one for AoC. If an error mentions lifetimes, the
easy fix is to return owned data (`.to_string()`, `.collect()`, `.to_vec()`)
instead of a borrowed view.

## 2. Your day-one toolkit: parsing input

The verbs, in usage order of frequency:

```rust
let text = input.trim();                    // drop trailing \n
for line in input.lines() {}                // iterate lines (no \n)
line.split(", ")                            // split → iterator of &str
line.split_once(':')                        // Option<(&str, &str)>, first ':' only
line.split_whitespace()                     // any amount of whitespace
line.chars()                                // char (unicode scalar) iterator
line.bytes()                                // u8 iterator — fastest for ASCII grids
line.parse::<i64>().unwrap()                // text → number (panics if not)
c.to_digit(10).unwrap()                     // char '7' → 7u32
v.first() / v.last()                        // Option<&T>
v[3]                                        // panics if out of bounds
v.get(3)                                    // Option<&T> — no panic
```

A typical `parse` function for lines like `Sensor at x=2, y=18`:

```rust
fn parse(input: &str) -> Vec<Vec<i64>> {
    input
        .lines()
        .map(|line| {
            // keep only the parts that parse as numbers
            line.split(['=', ','])
                .filter_map(|p| p.trim().parse::<i64>().ok())
                .collect()
        })
        .collect()
}
```

(`filter_map` = filter + map combined; `.ok()` turns `Result` into
`Option` so failures drop out instead of panicking.)

## 3. The shape of a day file

This is the canvas `scripts/new_day.sh` gives you — the loop is:
make the test pass, then `cargo run -- N 1`.

```rust
fn parse(input: &str) -> Vec<i64> { /* ... */ }

pub fn part1(input: &str) -> u64 {
    let values = parse(input);
    // ...
    total
}

pub fn part2(input: &str) -> u64 {
    // often reuses parse(); part 2 is usually part 1 with a twist
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/day01/example.txt");
    const EXPECTED_PART1: Option<u64> = None; // fill from the puzzle page
    const EXPECTED_PART2: Option<u64> = None;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), EXPECTED_PART1.unwrap());
    }
}
```

Great habit: add extra tests with tiny inline inputs while developing —

```rust
#[test]
fn parse_handful() {
    assert_eq!(parse("1\n22\n333"), vec![1, 22, 333]);
}
```

## 4. Collections: which one when

| type | when | you'll write |
|---|---|---|
| `Vec<T>` | ordered list; **default choice** | `vec![1, 2]`, `Vec::new()`, `.push(x)` |
| `HashMap<K, V>` | lookup / counting / memo | `.insert(k, v)`, `.get(&k) -> Option<&V>`, `.contains_key(&k)` |
| `HashSet<T>` | membership / dedup / visited | `.insert(x)`, `.contains(&x)` |
| `VecDeque<T>` | BFS queue / both-end stack | `.push_back(x)`, `.pop_front()` / `.pop()` |
| `String` | building text | `.push(ch)`, `.push_str(s)`, `format!(...)` |
| `BTreeMap<K, V>` | like HashMap but sorted keys | same API-ish as HashMap |
| arrays `[T; N]` | fixed size, lives on stack | `const DIRS: [(i64, i64); 4] = ...` |

The counting idiom — you will use this constantly:

```rust
let mut counts: HashMap<char, usize> = HashMap::new();
for c in text.chars() {
    *counts.entry(c).or_insert(0) += 1;   // insert 0 if new, then bump
}
```

(`entry` ≈ Elixir's `Map.update`. `.get` returns `Option<&V>` — note the
`&`: use `counts[&k]` to index-panic, or `counts.get(&k).copied().unwrap_or(0)`.)

Collecting an iterator straight into any collection:

```rust
let set: HashSet<i64> = values.iter().copied().collect();
let map: HashMap<_, _> = pairs.collect();   // pairs of (k, v)
```

## 5. Iterators: the engine

Chained iterator methods are the idiomatic Rust loop — Elixir's `Enum`
module with different names and better chaining. They're lazy;
`.collect()` / `.sum()` / `.count()` / `.max()` drive them.

**Elixir → Rust phrasebook**

| Elixir | Rust |
|---|---|
| `Enum.map(list, f)` | `.map(f)` |
| `Enum.filter` | `.filter(\|x\| ...)` |
| `Enum.reduce(list, acc, f)` | `.fold(acc, \|acc, x\| ...)` — note arg order flips |
| `Enum.sum` / `Enum.max` / `Enum.min` | `.sum()` / `.max().unwrap()` / `.min().unwrap()` |
| `Enum.sort` / `Enum.sort(:desc)` | `.sorted()` via `.collect::<Vec<_>>()` after `.sorted()`* — or collect then `.sort()` / `.sort_unstable_by(\|a, b\| b.cmp(a))` |
| `Enum.with_index` | `.enumerate()` |
| `Enum.zip` | `.zip(other_iter)` |
| `Enum.chunk_every(2)` | slice `.chunks(2)` (non-overlapping) / `.windows(2)` (overlapping, slices only) |
| `Enum.uniq` | dedup adjacent: `.dedup()`; true dedup: collect into `HashSet` |
| `Enum.any?` / `all?` / `count` | `.any(f)` / `.all(f)` / `.count()` |
| `Enum.find` | `.find(\|x\| ...)` → `Option` |
| `Enum.each` | `.for_each(f)` |
| `String.to_integer` | `.parse::<i64>().unwrap()` |
| `MapSet.new` | `HashSet` |
| `Recursion for loops` | honest `for` / `while` loops — Rust has them, use them |
| `\|> pipe` | method chaining with `.` |

*\*`.sorted()` needs itertools; plain std: collect then `.sort()`.*

The workhorse patterns, AoC-flavored:

```rust
// sum one number per line
let total: i64 = input.lines().map(|l| l.parse::<i64>().unwrap()).sum();

// count things matching a condition
let n = values.iter().filter(|&&v| v >= 1000).count();

// paired data from nested splits
let rules: Vec<(u8, u8)> = input
    .lines()
    .map(|l| {
        let (a, b) = l.split_once('|').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    })
    .collect();

// running value (fold)
let (floor, _basement) = input.chars().fold((0i64, None), |(f, b), c| {
    let f = f + if c == '(' { 1 } else { -1 };
    (f, b.or((f == -1).then_some(f)))
});
```

Closures `|x| expr` are like Elixir's `fn x -> ... end`, mostly with
inferred types. `|&v|` pattern-dereferences (iterating `&Vec` yields
references — `filter(|&&v| ...)` peels two of them off).

Plain loops are first-class — use them when a chain gets unreadable:

```rust
for (i, line) in input.lines().enumerate() {
    for (j, c) in line.chars().enumerate() {
        if c == '#' { /* ... */ }
    }
}
```

## 6. match and friends

`match` is Elixir's case + function heads, exhaustive by default (the
compiler errors if you miss a case — free correctness):

```rust
match c {
    'S' => start = Some((r, j)),
    '#' => walls.insert((r, j)),
    c if c.is_ascii_digit() => digits += c.to_digit(10).unwrap(),
    _ => {}                    // catch-all, like _
}
```

Working with `Option`/`Result` — four tools cover everything:

```rust
// 1. match, when both cases are real work
match map.get(&key) {
    Some(&v) => v + 1,
    None => 0,
}

// 2. if let, when you only care about Some
if let Some(pos) = start { ... }

// 3. while let — pops until empty (stacks, queues)
while let Some(x) = stack.pop() { ... }

// 4. let-else — unwrap or bail out of the function
let Some(first) = line.first() else { continue; };
```

Handy `Option` combinators: `.unwrap_or(default)`, `.map(f)`,
`.and_then(f)` (flatMap), `.ok_or("msg")`. And `break`/`return` inside
closures and loops behave as you'd hope.

## 7. Modeling puzzles: structs, enums, derive

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Point {
    r: i64,
    c: i64,
}

impl Point {
    fn new(r: i64, c: i64) -> Self { Point { r, c } }
    fn plus(self, dr: i64, dc: i64) -> Point {
        Point { r: self.r + dr, c: self.c + dc }
    }
}
```

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Dir { Up, Right, Down, Left }

impl Dir {
    fn delta(self) -> (i64, i64) {
        match self {
            Dir::Up => (-1, 0),
            Dir::Right => (0, 1),
            Dir::Down => (1, 0),
            Dir::Left => (0, -1),
        }
    }
    fn turn_right(self) -> Dir {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }
}
```

Enums with data are tagged tuples/unions:

```rust
enum Instruction {
    Noop,
    Addx(i64),
}
// match ins { Instruction::Noop => 1, Instruction::Addx(_) => 2 }
```

**`derive(...)`** auto-implements traits. The safe default for small
puzzle types is the line above; what each does:

| derive | lets you |
|---|---|
| `Debug` | print with `{:?}` / `{:#?}` |
| `Clone` | `.clone()` |
| `Copy` | pass by value implicitly (only for small types — compiler stops you otherwise) |
| `PartialEq, Eq` | `==`, `assert_eq!` |
| `Hash` | use as `HashMap` key / in `HashSet` |
| `PartialOrd, Ord` | `<`, `.max()`, sort, `BTreeMap` |

## 8. Numbers: types, overflow, casting

- **Answers: `i64` by default.** AoC answers are often big and sometimes
  negative. `u64` (the template default) works when negatives are
  impossible.
- **Indices into vectors: `usize`.** Cast with `i as usize`.
- Grid cells: `char` or `u8` (via `.bytes()`; `b'a'` is the byte
  literal). Digit math: `b - b'0'`.

The big trap: **debug builds panic on integer overflow; release builds
silently wrap.** Never *rely* on wrapping — use `i64` and if values can
legitimately explode (AoC loves exponential growth), use `u64`, or
`checked_add` / `rem_euclid` (Euclidean remainder — always non-negative,
unlike `%`):

```rust
let n = 2_000_000_000_i64;
let x = a.rem_euclid(b);        // "modulo" that stays positive
c.to_digit(10)                  // char digit
'a' as u8 + 1                   // cast (truncates! know your ranges)
```

Numeric literals: write `1_000_000`, suffix when needed (`0_i64`,
`10u64`). Mixing `i32` and `i64` won't compile — unify early.

## 9. The recurring shapes (steal these)

### Grid

```rust
let grid: Vec<Vec<char>> =
    input.lines().map(|l| l.chars().collect()).collect();
let (h, w) = (grid.len(), grid[0].len());
// grid[r][c] — row then column; usize indices
```

Bounds-checked neighbors:

```rust
const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
// (add diagonals as needed); for 8-directional days, loop over the product 0..=1 × 0..=1 minus (0,0)

fn neighbors(grid: &[Vec<char>], r: usize, c: usize) -> Vec<(usize, usize)> {
    let (h, w) = (grid.len(), grid[0].len());
    DIRS
        .iter()
        .map(|(dr, dc)| (r as isize + dr, c as isize + dc))
        .filter(|&(r2, c2)| r2 >= 0 && c2 >= 0 && (r2 as usize) < h && (c2 as usize) < w)
        .map(|(r2, c2)| (r2 as usize, c2 as usize))
        .collect()
}
```

Alternative worth knowing: sparse grids as `HashMap<(i64, i64), char>`
— no bounds checks, natural for infinite/anti-crossover puzzles.

### BFS (shortest path in steps)

```rust
use std::collections::{HashSet, VecDeque};

fn bfs(grid: &[Vec<char>], start: (usize, usize), goal: (usize, usize)) -> Option<usize> {
    let mut queue = VecDeque::from([(start, 0usize)]);
    let mut seen: HashSet<(usize, usize)> = HashSet::from([start]);
    while let Some(((r, c), dist)) = queue.pop_front() {
        if (r, c) == goal {
            return Some(dist);
        }
        for (r2, c2) in neighbors(grid, r, c) {
            if grid[r2][c2] != '#' && seen.insert((r2, c2)) {
                queue.push_back(((r2, c2), dist + 1));
            }
        }
    }
    None
}
```

The trick: **`seen.insert(x)` returns `true` only if `x` was new** —
membership check and marking in one call.

### Memoized recursion (the DP days)

```rust
fn ways(n: u64, memo: &mut HashMap<u64, u64>) -> u64 {
    if n <= 1 { return 1; }
    if let Some(&v) = memo.get(&n) { return v; }
    let v = ways(n - 1, memo) + ways(n - 2, memo);
    memo.insert(n, v);
    v
}
```

The pattern: pass the memo as `&mut HashMap` down the recursion; check
first, compute, store, return. Or top-down with explicit `Vec` tables
when the index space is dense.

### Sorting

```rust
items.sort();                                  // natural order
items.sort_by_key(|it| (it.risk, it.cost));    // tuple keys = multi-key sort
items.sort_unstable_by(|a, b| b.cmp(a));       // descending
```

(Key must be owned — that's why tuple-of-Copy-fields is the sweet spot.)

### Building output strings

```rust
let s = format!("{} and {}", a, b);
let line: String = grid_row.iter().collect();          // Vec<char> → String
let csv = results.iter().map(|r| r.to_string())
    .collect::<Vec<_>>().join(", ");
```

## 10. Debugging and workflow

- `println!("{x:?}")` — debug-print anything with `#[derive(Debug)]`;
  `{x:#?}` pretty-prints.
- `dbg!(&x)` — prints file:line: value AND passes the value through;
  drop it mid-expression while chasing a bug.
- Panic at runtime? Rerun with `RUST_BACKTRACE=1` for the call stack.
- `cargo test dayNN -- --nocapture` shows your `println!`s in tests.
- Editor: install **rust-analyzer** — inlay type hints + hover types +
  go-to-def will teach you faster than anything else here.
- `cargo clippy` after each day: its suggestions are free Rust lessons.
- Iterate on logic with tiny hand-written test inputs (§3) before
  unleashing the full puzzle input.

## 11. Gotchas index: what the compiler is trying to tell you

| error says | it means | fix |
|---|---|---|
| "expected `&str`, found `String`" (or vice versa) | borrowed view vs owned | pass `&owned`; take `&str` params |
| "value moved" / "borrow of moved value" | you passed ownership away | borrow with `&`, or `.clone()` |
| "cannot borrow `x` as mutable" | binding isn't `mut` | `let mut x` |
| "cannot borrow as mutable more than once" | two live `&mut` overlap | clone the small thing, or restructure (compute → store, don't hold the borrow) |
| "borrowed value does not live long enough" | returning a view of a local | return owned: `.to_string()`, `.to_vec()`, `.collect()` |
| "no method named `sum` found" on a Vec | you have a `Vec`, not an iterator | call `.iter()` first |
| "type annotations needed" near `collect` | collector type ambiguous | turbofish: `.collect::<Vec<i64>>()` or annotate the binding |
| "mismatched types: expected `i64`, found `usize`" | index vs number types | `as usize` / `as i64` at the boundary |
| index out of bounds panic | `v[i]` with `i >= len` | check `v.get(i)` or your loop bounds |
| integer overflow panic (debug only) | math outgrew the type | widen to `i64`/`u64`; rethink if it shouldn't overflow |

## 12. When std isn't enough: crates

Uncomment/add in `Cargo.toml`, then `cargo build`:

- **`itertools`** — the big one: `tuple_windows` (windows over
  iterators!), `permutations`, `combinations`, `cartesian_product`,
  `counts`, `.sorted()`, `iter_num_tools`-style ranges over floats.
- **`regex`** — when `split` gymnastics stop being fun.
- **`num`** — bigint / rational arithmetic for the explode-y days.
- **`rayon`** — one-word parallelism (`.par_iter()`) for brute force.

---

### Suggested ramp

1. Read §0–§3 now; skim the rest; come back per-day as puzzles demand
   (§9 is the "which shape is this?" section).
2. Warm up **before Dec 1**: do 2015 days 1–3 (gentle, classic) in a
   scratch copy — first contact with parse → transform → answer with no
   pressure.
3. Each day: example test green first, real input second, clippy third.
   By day 10 the compiler will feel like a colleague, not a gatekeeper.
