//! Day 06: https://adventofcode.com/2026/day/06
//!
//! Everything for this day lives in this one file. The runner in
//! src/main.rs calls part1/part2 with the contents of
//! inputs/day06/input.txt. Tip: write a small parse(input) helper up
//! top that turns the raw text into whatever shape makes the parts easy.
use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<u32, HashSet<u32>>;

fn add_neighbor(neighbors: &mut Graph, a: u32, b: u32) {
    neighbors.entry(a).or_default().insert(b);
    neighbors.entry(b).or_default().insert(a);
}
 
fn build_neighbors(input: &str) -> Graph {
    let mut neighbors: Graph = HashMap::new();
    for line in input.trim().lines() {
        let (left, right) = line.split_once('-').unwrap(); // "5" and "7,6,2"
        let a: u32 = left.parse().unwrap();
        for part in right.split(',') {
            let b: u32 = part.parse().unwrap();
            add_neighbor(&mut neighbors, a, b);
        }
    }
    neighbors
}

fn peel_outer_ring(neighbors: &mut Graph) {
    // Find the whole ring first...
    let mut ring: Vec<u32> = Vec::new();
    for (&id, set) in neighbors.iter() {
        if set.len() < 4 {
            ring.push(id);
        }
    }
 
    // ...then remove it, and remove each light from its neighbours' sets.
    for id in ring {
        if let Some(their_neighbors) = neighbors.remove(&id) {
            for n in their_neighbors {
                if let Some(set) = neighbors.get_mut(&n) {
                    set.remove(&id);
                }
            }
        }
    }
}

pub fn part1(input: &str) -> u64 {
    let mut neighbors = build_neighbors(input);
    while neighbors.len() > 1 {
        peel_outer_ring(&mut neighbors);
    }
    let last_id = *neighbors.keys().next().unwrap();
    last_id as u64
}

fn distances_from(start: u32, neighbors: &Graph) -> HashMap<u32, i64> {
    /// BFS: how many wire-steps is every light from `start`?
    let mut dist: HashMap<u32, i64> = HashMap::new(); // the distance table
    let mut queue: VecDeque<u32> = VecDeque::new(); // lights waiting to be handled
 
    dist.insert(start, 0);
    queue.push_back(start);
 
    while let Some(light) = queue.pop_front() {
        let d = dist[&light];
        for &n in &neighbors[&light] {
            if !dist.contains_key(&n) {
                dist.insert(n, d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

fn grid_positions(neighbors: &Graph) -> HashMap<u32, (i64, i64)> {
    // Corners are the lights with exactly 2 neighbours.
    let mut corners: Vec<u32> = Vec::new();
    for (&light, set) in neighbors.iter() {
        if set.len() == 2 {
            corners.push(light);
        }
    }
 
    let a = corners[0];
    let from_a = distances_from(a, neighbors);
 
    let mut b = corners[1];
    for &corner in &corners[1..] {
        if from_a[&corner] < from_a[&b] {
            b = corner;
        }
    }
    let from_b = distances_from(b, neighbors);
    let side = from_a[&b]; // steps along one side of the grid
 
    let mut positions: HashMap<u32, (i64, i64)> = HashMap::new();
    for (&light, &da) in from_a.iter() {
        let db = from_b[&light];
        let col = (da - db + side) / 2;
        let row = (da + db - side) / 2;
        positions.insert(light, (col, row));
    }
    positions
}
 
fn locate(input: &str, p1: (i64, i64), p2: (i64, i64), p3: (i64, i64), target: u32) -> (i64, i64) {
    /// Pin lights 1, 2 and 3 to map coordinates p1, p2, p3, then find where `target` lands.
    let neighbors = build_neighbors(input);
    let grid = grid_positions(&neighbors);
 
    let (col1, row1) = grid[&1];
    let (col2, row2) = grid[&2];
    let (col3, row3) = grid[&3];
 
    let (cols2, rows2) = (col2 - col1, row2 - row1);
    let (cols3, rows3) = (col3 - col1, row3 - row1);
 
    let move2 = (p2.0 - p1.0, p2.1 - p1.1);
    let move3 = (p3.0 - p1.0, p3.1 - p1.1);
 
    let det = cols2 * rows3 - rows2 * cols3;
    let u = (rows3 * move2.0 - rows2 * move3.0, rows3 * move2.1 - rows2 * move3.1);
    let v = (cols2 * move3.0 - cols3 * move2.0, cols2 * move3.1 - cols3 * move2.1);
 
    let (col_t, row_t) = grid[&target];
    let (dc, dr) = (col_t - col1, row_t - row1);
    let x = p1.0 + (dc * u.0 + dr * v.0) / det;
    let y = p1.1 + (dc * u.1 + dr * v.1) / det;
    (x, y)
}

pub fn part2(input: &str) -> String {
    let (x, y) = locate(input, (47, 30), (29, 59), (56, 35), 2026);
    format!("{x},{y}")
}

// #[cfg(test)] means this module is only compiled by "cargo test".
// "super::" refers to the parent module — i.e. this file's top level.
#[cfg(test)]
mod tests {
    use super::*;

    // The example input from the puzzle description. include_str! pastes
    // the file's contents in at compile time; the test recompiles if you
    // edit the file.
    const EXAMPLE: &str = include_str!("../inputs/day06/example.txt");

    // The expected answers for the example, as shown on the puzzle page.
    // They start as None, so the tests fail with a reminder message until
    // you fill them in — a built-in to-do list. (If you change a part
    // fn's return type, change the matching Option type here too.)
    const EXPECTED_PART1: Option<u64> = Some(6);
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
