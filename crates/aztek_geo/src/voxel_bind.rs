//! CPU geodesic voxel volume, following Dionne and de Lasa's oriented interior classification.

use std::collections::VecDeque;

use glam::DVec3;

use crate::mesh::Bounds;
use crate::voxel_grid::{Grid, STEP6, SURFACE};

const MAX_CELLS: usize = 20_000_000;
const UNREACHED: u32 = u32::MAX;

pub struct Volume {
    grid: Grid,
    scale: f64,
    distances: Vec<u32>,
    queue: VecDeque<u32>,
}

impl Volume {
    pub fn new(bounds: Bounds, triangles: &[[DVec3; 3]], resolution: i64) -> Result<Self, String> {
        if resolution <= 0 || (resolution & (resolution - 1)) != 0 {
            return Err(format!(
                "voxel resolution {resolution} is not a power of two"
            ));
        }
        let scale = bounds.size().max_element();
        if !scale.is_finite() || scale <= 0.0 {
            return Err("bind geometry needs finite bounds with nonzero extent".into());
        }
        let mut grid = Grid::covering(bounds, resolution as f64);
        let cells = grid
            .n
            .iter()
            .try_fold(1usize, |count, &n| count.checked_mul(n as usize));
        let Some(cells) = cells.filter(|&n| n <= MAX_CELLS) else {
            return Err(format!("resolution {resolution} exceeds the 20 million voxel limit. Lower -geodesicVoxelParams resolution."));
        };
        if grid.cell <= 0.0 || !grid.origin.is_finite() {
            return Err("bind geometry cannot be represented by the voxel grid".into());
        }
        // Work in grid units for the overlap and projected intersection tests.
        let origin = grid.origin;
        let cell = grid.cell;
        let triangles: Vec<_> = triangles
            .iter()
            .map(|v| v.map(|p| (p - origin) / cell))
            .collect();
        grid.origin = DVec3::ZERO;
        grid.cell = 1.0;
        grid.state.resize(cells, 0);
        for &triangle in &triangles {
            grid.mark_triangle(triangle, 1e-9);
        }
        for axis in 0..3 {
            vote(&mut grid, &triangles, axis);
        }
        grid.origin = origin;
        grid.cell = cell;
        Ok(Self {
            grid,
            scale,
            distances: vec![UNREACHED; cells],
            queue: VecDeque::new(),
        })
    }

    fn seed(&mut self, start: DVec3, end: DVec3) {
        let g = &self.grid;
        let start = (start - g.origin) / g.cell;
        let delta = (end - g.origin) / g.cell - start;
        if !start.is_finite() || !delta.is_finite() {
            return;
        }
        // Clip the segment before walking its crossings of grid planes.
        let (mut enter, mut exit) = (0.0_f64, 1.0_f64);
        for axis in 0..3 {
            let (p, d, n) = (start[axis], delta[axis], g.n[axis] as f64);
            if d == 0.0 {
                if p < 0.0 || p >= n {
                    return;
                }
            } else {
                let (a, b) = (-p / d, (n - p) / d);
                enter = enter.max(a.min(b));
                exit = exit.min(a.max(b));
            }
        }
        if enter > exit {
            return;
        }
        let at = start + delta * enter;
        let mut cell = std::array::from_fn::<_, 3, _>(|axis| {
            (at[axis].floor() as i32).clamp(0, g.n[axis] - 1)
        });
        let step = delta.signum().as_ivec3();
        while g.inside(cell[0], cell[1], cell[2]) {
            let i = g.index(cell[0], cell[1], cell[2]);
            if occupied(g.state[i]) && self.distances[i] == UNREACHED {
                self.distances[i] = 0;
                self.queue.push_back(i as u32);
            }
            let next = std::array::from_fn::<_, 3, _>(|axis| {
                if delta[axis] == 0.0 {
                    f64::INFINITY
                } else {
                    ((cell[axis] + i32::from(step[axis] > 0)) as f64 - start[axis]) / delta[axis]
                }
            });
            let t = next[0].min(next[1]).min(next[2]);
            if t > exit {
                break;
            }
            for axis in 0..3 {
                if next[axis] == t {
                    cell[axis] += step[axis];
                }
            }
        }
    }

    /// Reuses one field for each influence. All its occupied segment cells are distance zero.
    pub fn propagate(&mut self, segments: &[(DVec3, DVec3)]) -> bool {
        self.distances.fill(UNREACHED);
        for &(start, end) in segments {
            self.seed(start, end);
        }
        let seeded = !self.queue.is_empty();
        let g = &self.grid;
        while let Some(i) = self.queue.pop_front() {
            let c = g.coords(i as usize);
            let distance = self.distances[i as usize] + 1;
            for [dx, dy, dz] in STEP6 {
                let (x, y, z) = (c.x + dx, c.y + dy, c.z + dz);
                if g.inside(x, y, z) {
                    let j = g.index(x, y, z);
                    if occupied(g.state[j]) && self.distances[j] == UNREACHED {
                        self.distances[j] = distance;
                        self.queue.push_back(j as u32);
                    }
                }
            }
        }
        seeded
    }

    pub fn vertex(&self, p: DVec3) -> (usize, f64) {
        let g = &self.grid;
        let c = g.cell_of(p);
        (g.index(c.x, c.y, c.z), p.distance(g.center(c.x, c.y, c.z)))
    }

    /// Equations 7 and 8, with the longest extent as the linear scale.
    pub fn weight(&self, (voxel, offset): (usize, f64), stiffness: f64) -> Option<f64> {
        let steps = self.distances[voxel];
        if steps == UNREACHED {
            return None;
        }
        let d = ((steps as f64 * self.grid.cell + offset) / self.scale).max(1e-6);
        Some(((1.0 - stiffness) * d + stiffness * d * d).recip().powi(2))
    }
}

fn occupied(state: u8) -> bool {
    state & SURFACE != 0 || state >> 1 >= 2
}

/// A pair votes inside when either ray first sees a back face. Each column is swept once,
/// with the adjacent hits giving the first intersection in the two directions.
fn vote(grid: &mut Grid, triangles: &[[DVec3; 3]], axis: usize) {
    let u = (axis + 1) % 3;
    let v = (axis + 2) % 3;
    // Offset the rays consistently to avoid hitting shared triangle edges on regular meshes.
    let offset_u = 0.5713;
    let offset_v = 0.5397;
    let mut projected = Vec::new();
    for &[a, b, c] in triangles {
        let (ab, ac) = (b - a, c - a);
        let area = ab.cross(ac)[axis];
        if area != 0.0 {
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            let rows = ((lo[v] - offset_v).ceil() as i32).max(0)
                ..=((hi[v] - offset_v).floor() as i32).min(grid.n[v] - 1);
            if !rows.is_empty() {
                let cols = ((lo[u] - offset_u).ceil() as i32).max(0)
                    ..=((hi[u] - offset_u).floor() as i32).min(grid.n[u] - 1);
                projected.push((rows, cols, a, ab, ac, area));
            }
        }
    }
    projected.sort_by_key(|p| *p.0.start());
    let mut pending = 0;
    let mut active: Vec<usize> = Vec::new();
    let mut hits = vec![Vec::<(f64, bool)>::new(); grid.n[u] as usize];
    let mut cell = [0; 3];
    for row in 0..grid.n[v] {
        active.retain(|&i| *projected[i].0.end() >= row);
        while pending < projected.len() && *projected[pending].0.start() <= row {
            active.push(pending);
            pending += 1;
        }
        for &i in &active {
            let (_, cols, a, ab, ac, area) = &projected[i];
            let dv = row as f64 + offset_v - a[v];
            for col in cols.clone() {
                let du = col as f64 + offset_u - a[u];
                let s = (du * ac[v] - dv * ac[u]) / area;
                let t = (ab[u] * dv - ab[v] * du) / area;
                if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
                    hits[col as usize].push((a[axis] + s * ab[axis] + t * ac[axis], *area > 0.0));
                }
            }
        }
        cell[v] = row;
        for (col, hits) in hits
            .iter_mut()
            .enumerate()
            .filter(|(_, hits)| !hits.is_empty())
        {
            hits.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            cell[u] = col as i32;
            let mut after = 0;
            for depth in 0..grid.n[axis] {
                while after < hits.len() && hits[after].0 < depth as f64 + 0.5 {
                    after += 1;
                }
                if (after > 0 && !hits[after - 1].1) || (after < hits.len() && hits[after].1) {
                    cell[axis] = depth;
                    let i = grid.index(cell[0], cell[1], cell[2]);
                    grid.state[i] += 2;
                }
            }
            hits.clear();
        }
    }
}
