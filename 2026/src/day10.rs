//! Day 10: https://adventofcode.com/2026/day/10
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day10/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.
use std::collections::{HashSet, VecDeque};

type Grid = Vec<Vec<u8>>;

fn solve_region(text: &str) -> u64 {
    let grid: Grid = text.lines().map(|l| l.as_bytes().to_vec()).collect();

    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                b'@' => robots.push((r, c)),
                b'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    // cost[i][j] = steps from robot i to shelter j (None = unreachable)
    let cost: Vec<Vec<Option<u64>>> = robots
        .iter()
        .map(|&start| {
            let dist = bfs(&grid, start);
            shelters.iter().map(|&(r, c)| dist[r][c]).collect()
        })
        .collect();

    min_assignment(&cost)
}

fn bfs(grid: &Grid, start: (usize, usize)) -> Vec<Vec<Option<u64>>> {
    let mut dist = vec![vec![None; grid[0].len()]; grid.len()];
    let mut queue = VecDeque::new();
    dist[start.0][start.1] = Some(0);
    queue.push_back(start);

    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r][c].unwrap();
        // The border is always '#', so r-1 / c-1 never underflow here.
        for (nr, nc) in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)] {
            if grid[nr][nc] != b'#' && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                queue.push_back((nr, nc));
            }
        }
    }
    dist
}

fn min_assignment(cost: &[Vec<Option<u64>>]) -> u64 {
    let n_robots = cost.len();
    let n_shelters = cost[0].len();
    let n_masks = 1usize << n_shelters; // 2^n_shelters possible sets
                                        
    // dp[mask] = cheapest cost to fill exactly these shelters
    let mut dp = vec![u64::MAX; n_masks]; // MAX means "not reached yet"
    dp[0] = 0;

    for mask in 0..n_masks {
        if dp[mask] == u64::MAX {
            continue; // no way to reach this set, so skip it
        }

        let robot = mask.count_ones() as usize; // which robot is next
        if robot == n_robots {
            continue; // every robot is already placed
        }

        for shelter in 0..n_shelters {
            if mask & (1 << shelter) != 0 {
                continue; // shelter already taken
            }
            let Some(steps) = cost[robot][shelter] else {
                continue; // this robot can't reach this shelter
            };

            let next = mask | (1 << shelter);
            dp[next] = dp[next].min(dp[mask] + steps);
        }
    }
    // Best among the sets where every robot got a shelter
    (0..n_masks)
        .filter(|&m| m.count_ones() as usize == n_robots)
        .map(|m| dp[m])
        .min()
        .unwrap()
}

pub fn part1(input: &str) -> u64 {
    let answer: u64 = input
        .split("\n\n")
        .filter(|r| !r.trim().is_empty())
        .map(solve_region)
        .product();
    println!("{answer}");
    answer
}

fn solve_region_broadcast(text: &str) -> u64 {
    let grid: Grid = text.lines().map(|l| l.as_bytes().to_vec()).collect();
    // Collect every robot's starting position
    let mut start: Vec<(usize, usize)> = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == b'@' {
                start.push((r, c));
            }
        }
    }

    let mut seen: HashSet<Vec<(usize, usize)>> = HashSet::new();
    let mut queue = VecDeque::new();
    seen.insert(start.clone());
    queue.push_back((start, 0u64));

    while let Some((state, steps)) = queue.pop_front() {
        if state.iter().all(|&(r, c)| grid[r][c] == b'S') {
            return steps;
        }
        for dir in [b'U', b'D', b'L', b'R'] {
            let next: Vec<(usize, usize)> =
                state.iter().map(|&pos| step(&grid, pos, dir)).collect();
            if seen.insert(next.clone()) {
                queue.push_back((next, steps + 1));
            }
        }
    }
    panic!("no solution");
}

fn step(grid: &Grid, (r, c): (usize, usize), dir: u8) -> (usize, usize) {
    let (nr, nc) = match dir {
        b'U' => (r - 1, c),
        b'D' => (r + 1, c),
        b'L' => (r, c - 1),
        b'R' => (r, c + 1),
        _ => unreachable!(),
    };
    if grid[nr][nc] == b'#' { (r, c) } else { (nr, nc) }
}
pub fn part2(input: &str) -> u64 {
    let answer: u64 = input
        .split("\n\n")
        .filter(|r| !r.trim().is_empty())
        .map(solve_region_broadcast)
        .product();
    println!("{answer}");
    answer
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day10/example.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = Some(36);
    const EXPECTED_PART2: Option<u64> = Some(16);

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
