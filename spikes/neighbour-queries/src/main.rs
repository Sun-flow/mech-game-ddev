//! Spike: cost per tick of separation and nearest-enemy targeting for N units,
//! all-pairs against a uniform grid. Throwaway code: see README.md.

use std::time::Instant;

#[derive(Clone, Copy)]
struct Unit {
    x: f32,
    y: f32,
    radius: f32,
    team: u8,
}

/// Small deterministic generator (SplitMix64) so runs are repeatable.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit_f32(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Two armies facing each other. Arena area grows with N so density matches
/// the old prototype's worst case (packs spawn 2.5 radii apart).
fn make_units(n: usize, seed: u64) -> (Vec<Unit>, f32, f32) {
    let mut rng = Rng(seed);
    let area = n as f32 * 1600.0; // about 40 x 40 world units of arena per unit
    let height = (area / 1.75).sqrt();
    let width = height * 1.75;
    let mut units = Vec::with_capacity(n);
    for i in 0..n {
        let team = (i % 2) as u8;
        // Each army is packed into the middle third nearest the centre line,
        // which is what a battle looks like once the lines meet.
        let band = width * 0.18;
        let x = if team == 0 {
            width * 0.5 - rng.unit_f32() * band
        } else {
            width * 0.5 + rng.unit_f32() * band
        };
        let y = height * (0.1 + 0.8 * rng.unit_f32());
        let radius = match rng.next() % 10 {
            0 => 20.0,
            1..=3 => 10.0,
            _ => 5.0,
        };
        units.push(Unit { x, y, radius, team });
    }
    (units, width, height)
}

const SEPARATION_SLACK: f32 = 1.05;

fn push_from(a: &Unit, b: &Unit) -> (f32, f32) {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let min_dist = (a.radius + b.radius) * SEPARATION_SLACK;
    let dist_sq = dx * dx + dy * dy;
    if dist_sq < min_dist * min_dist && dist_sq > 1e-6 {
        let dist = dist_sq.sqrt();
        let scale = (min_dist - dist) * 0.5 / dist;
        (dx * scale, dy * scale)
    } else {
        (0.0, 0.0)
    }
}

/// Reference: every unit against every other unit.
fn all_pairs(units: &[Unit], pushes: &mut [(f32, f32)], targets: &mut [u32]) {
    for (i, a) in units.iter().enumerate() {
        let mut push = (0.0f32, 0.0f32);
        let mut best = f32::INFINITY;
        let mut best_id = u32::MAX;
        for (j, b) in units.iter().enumerate() {
            if i == j {
                continue;
            }
            let p = push_from(a, b);
            push.0 += p.0;
            push.1 += p.1;
            if b.team != a.team {
                let d = (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y);
                if d < best {
                    best = d;
                    best_id = j as u32;
                }
            }
        }
        pushes[i] = push;
        targets[i] = best_id;
    }
}

/// Uniform grid built by counting sort. Units are inserted in ID order, so the
/// order inside a cell is ID order and iteration is the same on every machine.
struct Grid {
    cell: f32,
    cols: usize,
    rows: usize,
    starts: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    fn build(units: &[Unit], width: f32, height: f32, cell: f32, team: Option<u8>) -> Grid {
        let cols = (width / cell).ceil() as usize + 1;
        let rows = (height / cell).ceil() as usize + 1;
        let mut counts = vec![0u32; cols * rows + 1];
        let cell_of = |u: &Unit| -> usize {
            let cx = ((u.x / cell) as usize).min(cols - 1);
            let cy = ((u.y / cell) as usize).min(rows - 1);
            cy * cols + cx
        };
        for u in units.iter().filter(|u| team.is_none_or(|t| u.team == t)) {
            counts[cell_of(u) + 1] += 1;
        }
        for i in 1..counts.len() {
            counts[i] += counts[i - 1];
        }
        let starts = counts.clone();
        let mut cursor = counts;
        let mut items = vec![0u32; *starts.last().unwrap() as usize];
        for (i, u) in units.iter().enumerate() {
            if team.is_none_or(|t| u.team == t) {
                let c = cell_of(u);
                items[cursor[c] as usize] = i as u32;
                cursor[c] += 1;
            }
        }
        Grid { cell, cols, rows, starts, items }
    }

    fn cell_items(&self, cx: usize, cy: usize) -> &[u32] {
        let c = cy * self.cols + cx;
        &self.items[self.starts[c] as usize..self.starts[c + 1] as usize]
    }
}

fn grid_method(
    units: &[Unit],
    width: f32,
    height: f32,
    pushes: &mut [(f32, f32)],
    targets: &mut [u32],
    do_separation: bool,
    do_targeting: bool,
) {
    // Separation grid: cell at least the largest interaction distance.
    let max_radius = units.iter().fold(0.0f32, |m, u| m.max(u.radius));
    let sep_cell = max_radius * 2.0 * SEPARATION_SLACK;
    let sep = Grid::build(units, width, height, sep_cell, None);
    // One coarser grid per team for nearest-enemy search.
    let target_cell = 48.0;
    let team_grids = [
        Grid::build(units, width, height, target_cell, Some(0)),
        Grid::build(units, width, height, target_cell, Some(1)),
    ];

    for (i, a) in units.iter().enumerate() {
        if !do_targeting && !do_separation {
            continue;
        }
        // Separation: the 3 x 3 block of cells around the unit.
        let cx = ((a.x / sep.cell) as usize).min(sep.cols - 1);
        let cy = ((a.y / sep.cell) as usize).min(sep.rows - 1);
        let mut push = (0.0f32, 0.0f32);
        let sep_rows = if do_separation { cy.saturating_sub(1)..=(cy + 1).min(sep.rows - 1) } else { 1..=0 };
        for ny in sep_rows {
            for nx in cx.saturating_sub(1)..=(cx + 1).min(sep.cols - 1) {
                for &j in sep.cell_items(nx, ny) {
                    if j as usize != i {
                        let p = push_from(a, &units[j as usize]);
                        push.0 += p.0;
                        push.1 += p.1;
                    }
                }
            }
        }
        if do_separation {
            pushes[i] = push;
        }
        if !do_targeting {
            continue;
        }

        // Nearest enemy: search square rings of cells outwards until the best
        // distance found cannot be beaten by any cell further out.
        let enemy = &team_grids[(1 - a.team) as usize];
        let ecx = ((a.x / enemy.cell) as usize).min(enemy.cols - 1) as isize;
        let ecy = ((a.y / enemy.cell) as usize).min(enemy.rows - 1) as isize;
        let mut best = f32::INFINITY;
        let mut best_id = u32::MAX;
        let max_ring = enemy.cols.max(enemy.rows) as isize;
        for ring in 0..=max_ring {
            if ring > 0 {
                let safe = (ring - 1) as f32 * enemy.cell;
                if best <= safe * safe {
                    break;
                }
            }
            for ny in (ecy - ring)..=(ecy + ring) {
                if ny < 0 || ny >= enemy.rows as isize {
                    continue;
                }
                let edge_row = ny == ecy - ring || ny == ecy + ring;
                let mut nx = ecx - ring;
                while nx <= ecx + ring {
                    if nx >= 0 && nx < enemy.cols as isize {
                        for &j in enemy.cell_items(nx as usize, ny as usize) {
                            let b = &units[j as usize];
                            let d = (a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y);
                            if d < best || (d == best && j < best_id) {
                                best = d;
                                best_id = j;
                            }
                        }
                    }
                    nx += if edge_row { 1 } else { 2 * ring.max(1) };
                }
            }
        }
        targets[i] = best_id;
    }
}

fn median(mut samples: Vec<f64>) -> f64 {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    samples[samples.len() / 2]
}

fn main() {
    println!("n,all_pairs_ms,grid_ms,speedup,grid_separation_ms,grid_targeting_ms,targets_equal,max_push_diff");
    for &n in &[500usize, 1000, 2000, 5000, 10000, 20000] {
        let (units, width, height) = make_units(n, 42);
        let mut pushes_a = vec![(0.0, 0.0); n];
        let mut targets_a = vec![0u32; n];
        let mut pushes_g = vec![(0.0, 0.0); n];
        let mut targets_g = vec![0u32; n];

        let reps_pairs = if n <= 2000 { 15 } else { 3 };
        let mut t_pairs = Vec::new();
        for _ in 0..reps_pairs {
            let start = Instant::now();
            all_pairs(&units, &mut pushes_a, &mut targets_a);
            t_pairs.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let mut t_grid = Vec::new();
        for _ in 0..31 {
            let start = Instant::now();
            grid_method(&units, width, height, &mut pushes_g, &mut targets_g, true, true);
            t_grid.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let mut scratch_p = vec![(0.0, 0.0); n];
        let mut scratch_t = vec![0u32; n];
        let (mut t_sep, mut t_tgt) = (Vec::new(), Vec::new());
        for _ in 0..31 {
            let start = Instant::now();
            grid_method(&units, width, height, &mut scratch_p, &mut scratch_t, true, false);
            t_sep.push(start.elapsed().as_secs_f64() * 1000.0);
            let start = Instant::now();
            grid_method(&units, width, height, &mut scratch_p, &mut scratch_t, false, true);
            t_tgt.push(start.elapsed().as_secs_f64() * 1000.0);
        }
        let max_diff = pushes_a
            .iter()
            .zip(&pushes_g)
            .fold(0.0f32, |m, (a, g)| m.max((a.0 - g.0).abs()).max((a.1 - g.1).abs()));
        let (pairs, grid) = (median(t_pairs), median(t_grid));
        println!(
            "{},{:.3},{:.3},{:.1},{:.3},{:.3},{},{:.6}",
            n,
            pairs,
            grid,
            pairs / grid,
            median(t_sep),
            median(t_tgt),
            targets_a == targets_g,
            max_diff
        );
    }
}
