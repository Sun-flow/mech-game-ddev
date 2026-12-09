//! Spike: cost of pathfinding for N units on a grid with walls.
//! (a) one A* search per unit, re-planned every 30 ticks, against
//! (b) one integer distance field per team, flooded from every enemy unit.
//! Throwaway code: see README.md.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::Instant;

const STRAIGHT: u32 = 10;
const DIAGONAL: u32 = 14;
const UNREACHED: u32 = u32::MAX;
const DIRS: [(i32, i32, u32); 8] = [
    (1, 0, STRAIGHT), (-1, 0, STRAIGHT), (0, 1, STRAIGHT), (0, -1, STRAIGHT),
    (1, 1, DIAGONAL), (1, -1, DIAGONAL), (-1, 1, DIAGONAL), (-1, -1, DIAGONAL),
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

struct Map {
    cols: usize,
    rows: usize,
    blocked: Vec<bool>,
}

impl Map {
    /// Walls down the centre line with gaps, like the old prototype's layouts,
    /// repeated to fill a larger arena.
    fn new(cols: usize, rows: usize) -> Map {
        let mut blocked = vec![false; cols * rows];
        let centre = cols / 2;
        let segment = rows / 6;
        for y in 0..rows {
            let in_wall = (y / segment) % 2 == 0 && y % segment > 2;
            if in_wall {
                for x in centre.saturating_sub(3)..(centre + 3).min(cols) {
                    blocked[y * cols + x] = true;
                }
            }
        }
        Map { cols, rows, blocked }
    }
    fn open(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.cols && (y as usize) < self.rows
            && !self.blocked[y as usize * self.cols + x as usize]
    }
}

fn octile(ax: i32, ay: i32, bx: i32, by: i32) -> u32 {
    let dx = (ax - bx).unsigned_abs();
    let dy = (ay - by).unsigned_abs();
    STRAIGHT * dx.max(dy) + (DIAGONAL - STRAIGHT) * dx.min(dy)
}

/// A* with a binary heap. Returns the path length in cells, or None.
/// `g` and `stamp` are reused between searches to avoid clearing the grid.
fn a_star(map: &Map, start: (i32, i32), goal: (i32, i32), g: &mut [u32], stamp: &mut [u32], run: u32) -> Option<u32> {
    let index = |x: i32, y: i32| y as usize * map.cols + x as usize;
    let mut heap = BinaryHeap::new();
    g[index(start.0, start.1)] = 0;
    stamp[index(start.0, start.1)] = run;
    heap.push(Reverse((octile(start.0, start.1, goal.0, goal.1), 0u32, start.0, start.1)));
    while let Some(Reverse((_f, cost, x, y))) = heap.pop() {
        if (x, y) == goal {
            return Some(cost);
        }
        if cost > g[index(x, y)] {
            continue;
        }
        for &(dx, dy, step) in &DIRS {
            let (nx, ny) = (x + dx, y + dy);
            if !map.open(nx, ny) {
                continue;
            }
            // No cutting corners through walls.
            if dx != 0 && dy != 0 && (!map.open(x + dx, y) || !map.open(x, y + dy)) {
                continue;
            }
            let next = cost + step;
            let i = index(nx, ny);
            if stamp[i] != run || next < g[i] {
                stamp[i] = run;
                g[i] = next;
                heap.push(Reverse((next + octile(nx, ny, goal.0, goal.1), next, nx, ny)));
            }
        }
    }
    None
}

/// Distance field: integer cost from every open cell to the nearest source
/// cell, plus which source is nearest. One flood serves every unit of the
/// opposing team for both movement direction and an approximate nearest enemy.
fn distance_field(map: &Map, sources: &[(i32, i32, u32)], dist: &mut [u32], nearest: &mut [u32]) {
    dist.fill(UNREACHED);
    let index = |x: i32, y: i32| y as usize * map.cols + x as usize;
    let mut heap = BinaryHeap::new();
    for &(x, y, id) in sources {
        let i = index(x, y);
        // Ties between sources in one cell go to the lower ID.
        if dist[i] != 0 || id < nearest[i] {
            dist[i] = 0;
            nearest[i] = id;
        }
    }
    for &(x, y, _) in sources {
        heap.push(Reverse((0u32, nearest[index(x, y)], x, y)));
    }
    while let Some(Reverse((cost, id, x, y))) = heap.pop() {
        let here = index(x, y);
        if cost > dist[here] || (cost == dist[here] && id != nearest[here]) {
            continue;
        }
        for &(dx, dy, step) in &DIRS {
            let (nx, ny) = (x + dx, y + dy);
            if !map.open(nx, ny) {
                continue;
            }
            if dx != 0 && dy != 0 && (!map.open(x + dx, y) || !map.open(x, y + dy)) {
                continue;
            }
            let next = cost + step;
            let i = index(nx, ny);
            if next < dist[i] || (next == dist[i] && id < nearest[i]) {
                dist[i] = next;
                nearest[i] = id;
                heap.push(Reverse((next, id, nx, ny)));
            }
        }
    }
}

fn random_open_cell(map: &Map, rng: &mut Rng, left: bool) -> (i32, i32) {
    loop {
        let x = rng.below(map.cols * 2 / 5) + if left { map.cols / 20 } else { map.cols * 11 / 20 };
        let y = rng.below(map.rows);
        if map.open(x as i32, y as i32) {
            return (x as i32, y as i32);
        }
    }
}

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    samples[samples.len() / 2]
}

fn main() {
    println!("arena_cells,units,astar_us_per_search,astar_ms_per_tick_replan30,field_ms_per_flood,field_ms_per_tick_2teams_reflood10,field_ms_per_tick_8teams_reflood10");
    for &(cols, rows) in &[(168usize, 96usize), (336, 192)] {
        let map = Map::new(cols, rows);
        let cells = cols * rows;
        let mut g = vec![0u32; cells];
        let mut stamp = vec![0u32; cells];
        let mut dist = vec![0u32; cells];
        let mut nearest = vec![u32::MAX; cells];
        let mut run_counter = 0u32;
        for &units in &[1000usize, 2000, 5000, 10000] {
            let mut rng = Rng(7);
            // (a) A*: each unit paths from its side to an enemy on the other side.
            let searches = 2000;
            let mut found = 0u32;
            let start = Instant::now();
            for search in 0..searches {
                run_counter += 1;
                let from = random_open_cell(&map, &mut rng, search % 2 == 0);
                let to = random_open_cell(&map, &mut rng, search % 2 != 0);
                if a_star(&map, from, to, &mut g, &mut stamp, run_counter).is_some() {
                    found += 1;
                }
            }
            let per_search_us = start.elapsed().as_secs_f64() * 1e6 / searches as f64;
            assert_eq!(found, searches);
            let astar_tick_ms = per_search_us * (units as f64 / 30.0) / 1000.0;

            // (b) field: flood from every unit of one team.
            let sources: Vec<(i32, i32, u32)> = (0..units / 2)
                .map(|id| {
                    let (x, y) = random_open_cell(&map, &mut rng, false);
                    (x, y, id as u32)
                })
                .collect();
            let mut times = Vec::new();
            for _ in 0..21 {
                nearest.fill(u32::MAX);
                let start = Instant::now();
                distance_field(&map, &sources, &mut dist, &mut nearest);
                times.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            let flood_ms = median(times);
            assert!(dist.iter().zip(&map.blocked).all(|(d, b)| *b || *d != UNREACHED));
            println!(
                "{},{},{:.1},{:.3},{:.3},{:.3},{:.3}",
                cells, units, per_search_us, astar_tick_ms, flood_ms, flood_ms * 2.0 / 10.0, flood_ms * 8.0 / 10.0
            );
        }
    }
}
