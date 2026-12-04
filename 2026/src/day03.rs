//! Day 03: https://adventofcode.com/2026/day/03
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day03/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.

/// The forest map: true where a tree (`#`) stands, false for ground.
struct Grid {
    cells: Vec<Vec<bool>>,
}

impl Grid {
    fn parse(input: &str) -> Grid {
        let cells = input
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.bytes().map(|b| b == b'#').collect())
            .collect();
        Grid { cells }
    }

    /// `true` when a tree stands at (row, col).
    ///
    /// `get` never panics: it answers an Option — None when the coordinate
    /// is off the map — which `unwrap_or(false)` counts as "no tree, so no
    /// square can end there".
    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.cells
            .get(row)
            .and_then(|cells| cells.get(col))
            .copied()
            .unwrap_or(false)
    }

    /// Count grid-aligned squares whose four corners are trees.
    ///
    /// Every square has exactly one top-left corner, so anchoring the
    /// search there counts each square exactly once. `k` is the side
    /// length, from 1 (adjacent corners) up to the largest that still
    /// fits on the map. What's inside the square doesn't matter.
    fn count_squares(&self) -> usize {
        let rows = self.cells.len();
        let mut count = 0;
        for (r, row) in self.cells.iter().enumerate() {
            let cols = row.len();
            for (c, &tree) in row.iter().enumerate() {
                if !tree {
                    continue;
                }
                // Largest side k that keeps all four corners on the map.
                let max_k = (cols - c - 1).min(rows - r - 1);
                for k in 1..=max_k {
                    if self.is_tree(r, c + k)
                        && self.is_tree(r + k, c)
                        && self.is_tree(r + k, c + k)
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    /// Count squares of *any* orientation whose four corners are trees.
    ///
    /// Anchor each square at its topmost corner (the leftmost of the two
    /// when it sits perfectly level — the one corner both edges leave
    /// going down). The first edge steps right-and-down by (dr, dc);
    /// rotating that vector 90° gives the other edge, (dc, -dr):
    ///
    ///   P, P + v, P + w, P + v + w    with v = (dr, dc), w = (dc, -dr)
    ///
    /// dr = 0 re-finds part 1's aligned squares; dr > 0 finds the tilted
    /// ones. Anchoring at a single canonical corner per square means
    /// nothing is counted twice.
    fn count_rotated_squares(&self) -> usize {
        let rows = self.cells.len();
        let cols = self.cells.first().map_or(0, |row| row.len());
        let mut count = 0;

        for r in 0..rows {
            for c in 0..cols {
                if !self.is_tree(r, c) {
                    continue;
                }
                // The bounds below keep all four corners on the map: dc
                // is capped by how far right and down the square can
                // reach, dr by how far left (c) and further down (rows).
                let max_dc = (cols - c - 1).min(rows - r - 1);
                for dc in 1..=max_dc {
                    let max_dr = c.min(rows - r - dc - 1);
                    for dr in 0..=max_dr {
                        if self.is_tree(r + dr, c + dc) // P + v
                            && self.is_tree(r + dc, c - dr) // P + w
                            && self.is_tree(r + dr + dc, c + dc - dr)
                        // P + v + w
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}

pub fn part1(input: &str) -> u64 {
    Grid::parse(input).count_squares() as u64
}

pub fn part2(input: &str) -> u64 {
    Grid::parse(input).count_rotated_squares() as u64
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day03/example.txt");

    // Part Two ships its own example map (same question, but squares of
    // any orientation), so it gets its own file beside the first.
    const EXAMPLE2: &str = include_str!("../inputs/day03/example2.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = Some(30);
    const EXPECTED_PART2: Option<u64> = Some(196);

    #[test]
    fn part1_example() {
        let expected = EXPECTED_PART1
            .expect("set EXPECTED_PART1 to the example's answer from the puzzle page");
        assert_eq!(part1(EXAMPLE), expected);
    }

    #[test]
    fn part2_example() {
        // Part 2 unlocks on the website once part 1 is solved. Same drill,
        // just against Part Two's example map.
        let expected = EXPECTED_PART2
            .expect("set EXPECTED_PART2 to the example's answer from the puzzle page");
        assert_eq!(part2(EXAMPLE2), expected);
    }
}
