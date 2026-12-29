//! Finds where a humanoid's joints go inside its mesh: the mesh is made solid on a voxel grid, and the solid's own shape
//! gives the places. The legs are what the slices show apart up to the crotch, the arms the farthest the solid reaches from
//! its middle, the neck its narrowest slice below the head. Y is up; the figure may face +Z or -Z.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

use glam::DVec3;

/// How cells are told inside from outside, by the numbers skeletonEmbed's -segmentationMethod takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fill {
    /// What a flood from outside can't reach.
    Boundary,
    /// That, and cells an odd number of surfaces away along most axes.
    Parity,
    /// That, and cells with surface on both sides along every axis.
    Depth,
    /// Both of those have to agree where the flood gets in: for meshes with holes.
    All,
    /// No solid: average proportions in the bounds.
    None,
}

impl Fill {
    pub fn from_number(n: i64) -> Option<Fill> {
        Some(match n {
            0 => Fill::Boundary,
            1 => Fill::Parity,
            2 => Fill::Depth,
            3 => Fill::All,
            99 => Fill::None,
            _ => return None,
        })
    }
}

/// The places found, by name: hips, back, shoulders, neck, head and head_end, then left_ and right_ with clavicle, shoulder,
/// elbow, hand, fingers, hip, knee, ankle, foot and toes.
pub type Places = BTreeMap<String, DVec3>;

struct Solid {
    lo: DVec3,
    cell: f64,
    n: [usize; 3],
    full: Vec<bool>,
}

impl Solid {
    fn at(&self, x: usize, y: usize, z: usize) -> usize {
        (y * self.n[2] + z) * self.n[0] + x
    }
    fn xyz(&self, i: usize) -> [usize; 3] {
        let layer = self.n[0] * self.n[2];
        [i % layer % self.n[0], i / layer, i % layer / self.n[0]]
    }
    fn center(&self, i: usize) -> DVec3 {
        let c = self.xyz(i);
        self.lo + DVec3::new(c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5) * self.cell
    }
    fn row(&self, y: f64) -> usize {
        (((y - self.lo.y) / self.cell).floor().max(0.0) as usize).min(self.n[1] - 1)
    }

    fn new(tris: &[[DVec3; 3]], lo: DVec3, hi: DVec3, resolution: usize, fill: Fill) -> Solid {
        let size = hi - lo;
        let cell = size.max_element().max(1e-9) / resolution as f64;
        // An empty cell all round, for the flood.
        let lo = lo - DVec3::splat(cell * 1.5);
        let n = [0, 1, 2].map(|k| (size[k] / cell).ceil() as usize + 3);
        let count = n[0] * n[1] * n[2];
        let mut s = Solid { lo, cell, n, full: vec![false; count] };
        let mut hits: [Vec<Vec<f64>>; 3] = [vec![Vec::new(); n[1] * n[2]], vec![Vec::new(); n[0] * n[2]], vec![Vec::new(); n[0] * n[1]]];
        for t in tris {
            let longest = (t[1] - t[0]).length().max((t[2] - t[0]).length()).max((t[2] - t[1]).length());
            let steps = (longest / (cell * 0.5)).ceil().max(1.0) as usize;
            for i in 0..=steps {
                for j in 0..=steps - i {
                    let (u, v) = (i as f64 / steps as f64, j as f64 / steps as f64);
                    let p = (t[0] + (t[1] - t[0]) * u + (t[2] - t[0]) * v - lo) / cell;
                    let c = [0, 1, 2].map(|k| (p[k].max(0.0) as usize).min(n[k] - 1));
                    let at = s.at(c[0], c[1], c[2]);
                    s.full[at] = true;
                }
            }
            if matches!(fill, Fill::Parity | Fill::All) {
                for (axis, lines) in hits.iter_mut().enumerate() {
                    cross(t, lo, cell, n, axis, lines);
                }
            }
        }
        let shell = s.full.clone();
        let outside = s.flood();
        let parity = matches!(fill, Fill::Parity | Fill::All).then(|| s.parity(&mut hits));
        let depth = matches!(fill, Fill::Depth | Fill::All).then(|| s.between(&shell));
        for i in 0..count {
            let by = |v: &Option<Vec<bool>>| v.as_ref().is_some_and(|v| v[i]);
            s.full[i] = shell[i]
                || !outside[i]
                || match fill {
                    Fill::Parity => by(&parity),
                    Fill::Depth => by(&depth),
                    Fill::All => by(&parity) && by(&depth),
                    _ => false,
                };
        }
        s.keep_largest();
        s
    }

    fn flood(&self) -> Vec<bool> {
        let mut out = vec![false; self.full.len()];
        let mut stack = vec![0];
        out[0] = true;
        while let Some(i) = stack.pop() {
            let c = self.xyz(i);
            for k in 0..3 {
                for up in [false, true] {
                    let mut d = c;
                    if up && c[k] + 1 < self.n[k] {
                        d[k] += 1;
                    } else if !up && c[k] > 0 {
                        d[k] -= 1;
                    } else {
                        continue;
                    }
                    let j = self.at(d[0], d[1], d[2]);
                    if !out[j] && !self.full[j] {
                        out[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        out
    }

    fn parity(&self, hits: &mut [Vec<Vec<f64>>; 3]) -> Vec<bool> {
        for lines in hits.iter_mut() {
            for l in lines.iter_mut() {
                l.sort_by(f64::total_cmp);
                l.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
            }
        }
        (0..self.full.len())
            .map(|i| {
                let c = self.xyz(i);
                let lines = [&hits[0][c[1] * self.n[2] + c[2]], &hits[1][c[0] * self.n[2] + c[2]], &hits[2][c[0] * self.n[1] + c[1]]];
                (0..3).filter(|&k| lines[k].iter().filter(|&&h| h < c[k] as f64 + 0.5).count() % 2 == 1).count() >= 2
            })
            .collect()
    }

    /// Cells with shell on both sides along every axis.
    fn between(&self, shell: &[bool]) -> Vec<bool> {
        let mut score = vec![0u8; shell.len()];
        for axis in 0..3 {
            let (a, b) = [(1, 2), (0, 2), (0, 1)][axis];
            for i in 0..self.n[a] {
                for j in 0..self.n[b] {
                    let at = |k: usize| {
                        let mut c = [0; 3];
                        c[axis] = k;
                        c[a] = i;
                        c[b] = j;
                        self.at(c[0], c[1], c[2])
                    };
                    let first = (0..self.n[axis]).find(|&k| shell[at(k)]);
                    let last = (0..self.n[axis]).rev().find(|&k| shell[at(k)]);
                    if let (Some(f), Some(l)) = (first, last) {
                        for k in f..=l {
                            score[at(k)] += 1;
                        }
                    }
                }
            }
        }
        score.into_iter().map(|x| x == 3).collect()
    }

    fn around(&self, i: usize, mut f: impl FnMut(usize, f64)) {
        let c = self.xyz(i).map(|x| x as i64);
        for dy in -1..=1i64 {
            for dz in -1..=1i64 {
                for dx in -1..=1i64 {
                    let d = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if (dx, dy, dz) == (0, 0, 0) || (0..3).any(|k| d[k] < 0 || d[k] >= self.n[k] as i64) {
                        continue;
                    }
                    f(self.at(d[0] as usize, d[1] as usize, d[2] as usize), ((dx * dx + dy * dy + dz * dz) as f64).sqrt());
                }
            }
        }
    }

    /// Eyes, buttons and other loose parts don't count.
    fn keep_largest(&mut self) {
        let mut seen = vec![false; self.full.len()];
        let mut best = Vec::new();
        for start in 0..self.full.len() {
            if seen[start] || !self.full[start] {
                continue;
            }
            let mut part = vec![start];
            seen[start] = true;
            let mut k = 0;
            while k < part.len() {
                let i = part[k];
                k += 1;
                self.around(i, |j, _| {
                    if self.full[j] && !seen[j] {
                        seen[j] = true;
                        part.push(j);
                    }
                });
            }
            if part.len() > best.len() {
                best = part;
            }
        }
        self.full = vec![false; self.full.len()];
        for i in best {
            self.full[i] = true;
        }
    }

    /// The distance from each full cell to the nearest empty one, in cells.
    fn depth(&self) -> Vec<f64> {
        let mut d: Vec<f64> = self.full.iter().map(|&f| if f { 1e12 } else { 0.0 }).collect();
        for axis in 0..3 {
            let (a, b) = [(1, 2), (0, 2), (0, 1)][axis];
            let len = self.n[axis];
            let mut line = vec![0.0; len];
            for i in 0..self.n[a] {
                for j in 0..self.n[b] {
                    let at = |k: usize| {
                        let mut c = [0; 3];
                        c[axis] = k;
                        c[a] = i;
                        c[b] = j;
                        self.at(c[0], c[1], c[2])
                    };
                    for (k, x) in line.iter_mut().enumerate() {
                        *x = d[at(k)];
                    }
                    for (k, x) in squared_distance(&line).into_iter().enumerate() {
                        d[at(k)] = x;
                    }
                }
            }
        }
        d.into_iter().map(f64::sqrt).collect()
    }

    /// Shortest ways through the solid from some cells: how far each cell is, and the cell before it.
    fn walk(&self, from: &[usize], cost: impl Fn(usize) -> f64) -> (Vec<f64>, Vec<u32>) {
        #[derive(PartialEq)]
        struct Step(f64, usize);
        impl Eq for Step {}
        impl Ord for Step {
            fn cmp(&self, o: &Self) -> Ordering {
                o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
            }
        }
        impl PartialOrd for Step {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        let mut far = vec![f64::INFINITY; self.full.len()];
        let mut back = vec![u32::MAX; self.full.len()];
        let mut heap = BinaryHeap::new();
        for &i in from {
            far[i] = 0.0;
            heap.push(Step(0.0, i));
        }
        while let Some(Step(d, i)) = heap.pop() {
            if d > far[i] {
                continue;
            }
            self.around(i, |j, step| {
                if self.full[j] {
                    let x = d + step * cost(j);
                    if x < far[j] {
                        far[j] = x;
                        back[j] = i as u32;
                        heap.push(Step(x, j));
                    }
                }
            });
        }
        (far, back)
    }

    /// The separate parts of a level.
    fn slice(&self, y: usize) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.n[0] * self.n[2]];
        let base = self.at(0, y, 0);
        let mut out = Vec::new();
        for s in 0..seen.len() {
            if seen[s] || !self.full[base + s] {
                continue;
            }
            seen[s] = true;
            let mut part = vec![base + s];
            let mut k = 0;
            while k < part.len() {
                let i = part[k] - base;
                k += 1;
                let (x, z) = (i % self.n[0], i / self.n[0]);
                for dz in z.saturating_sub(1)..=(z + 1).min(self.n[2] - 1) {
                    for dx in x.saturating_sub(1)..=(x + 1).min(self.n[0] - 1) {
                        let j = dz * self.n[0] + dx;
                        if !seen[j] && self.full[base + j] {
                            seen[j] = true;
                            part.push(base + j);
                        }
                    }
                }
            }
            out.push(part);
        }
        out
    }

    fn middle(&self, part: &[usize]) -> DVec3 {
        part.iter().map(|&i| self.center(i)).sum::<DVec3>() / part.len().max(1) as f64
    }
}

/// Where lines through the cells' middles along an axis cross a triangle, in cells.
fn cross(t: &[DVec3; 3], lo: DVec3, cell: f64, n: [usize; 3], axis: usize, lines: &mut [Vec<f64>]) {
    let (a, b) = [(1, 2), (0, 2), (0, 1)][axis];
    let p = t.map(|q| (q - lo) / cell);
    let area = (p[1][a] - p[0][a]) * (p[2][b] - p[0][b]) - (p[2][a] - p[0][a]) * (p[1][b] - p[0][b]);
    if area.abs() < 1e-12 {
        return;
    }
    let range = |k: usize| {
        let (x, y) = (p.iter().map(|q| q[k]).fold(f64::MAX, f64::min), p.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
        ((x - 0.5).ceil().max(0.0) as usize, ((y - 0.5).floor().max(-1.0) + 1.0) as usize)
    };
    let (ra, rb) = (range(a), range(b));
    for i in ra.0..ra.1.min(n[a]) {
        for j in rb.0..rb.1.min(n[b]) {
            // Off the middle by a hair, so a line never runs along an edge two triangles share.
            let (x, y) = (i as f64 + 0.5 + 1.3e-6, j as f64 + 0.5 + 0.7e-6);
            let w1 = ((x - p[0][a]) * (p[2][b] - p[0][b]) - (p[2][a] - p[0][a]) * (y - p[0][b])) / area;
            let w2 = ((p[1][a] - p[0][a]) * (y - p[0][b]) - (x - p[0][a]) * (p[1][b] - p[0][b])) / area;
            if w1 >= 0.0 && w2 >= 0.0 && w1 + w2 <= 1.0 {
                lines[i * n[b] + j].push(p[0][axis] + w1 * (p[1][axis] - p[0][axis]) + w2 * (p[2][axis] - p[0][axis]));
            }
        }
    }
}

/// The lower envelope of parabolas: exact squared distances along one line, from those of the axes before.
fn squared_distance(f: &[f64]) -> Vec<f64> {
    let n = f.len();
    let mut v = vec![0usize; n];
    let mut z = vec![0.0; n + 1];
    let mut k = 0;
    z[0] = f64::NEG_INFINITY;
    z[1] = f64::INFINITY;
    let meet = |q: usize, p: usize| ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * (q as f64 - p as f64));
    for q in 1..n {
        let mut s = meet(q, v[k]);
        while s <= z[k] {
            k -= 1;
            s = meet(q, v[k]);
        }
        k += 1;
        v[k] = q;
        z[k] = s;
        z[k + 1] = f64::INFINITY;
    }
    k = 0;
    (0..n)
        .map(|q| {
            while z[k + 1] < q as f64 {
                k += 1;
            }
            let d = q as f64 - v[k] as f64;
            d * d + f[v[k]]
        })
        .collect()
}

/// Average proportions standing in a T, for bounds with nothing to go by.
fn proportions(lo: DVec3, hi: DVec3) -> Places {
    let h = hi.y - lo.y;
    let c = (lo + hi) * 0.5;
    let reach = ((hi.x - lo.x) * 0.5).max(h * 0.2);
    let at = |x: f64, y: f64, z: f64| DVec3::new(c.x + x, lo.y + y * h, c.z + z * h);
    let mut out = Places::new();
    for (n, y) in [("hips", 0.54), ("back", 0.62), ("shoulders", 0.74), ("neck", 0.83), ("head", 0.88), ("head_end", 1.0)] {
        out.insert(n.into(), at(0.0, y, 0.0));
    }
    for (side, s) in [("left", 1.0), ("right", -1.0)] {
        let arm = |k: f64| (0.11 * h).min(reach * 0.4) * (1.0 - k) + reach * k;
        for (n, x, y, z) in [
            ("clavicle", 0.02 * h, 0.8, 0.0),
            ("shoulder", arm(0.0), 0.81, 0.0),
            ("elbow", arm(0.42), 0.81, 0.0),
            ("hand", arm(0.755), 0.81, 0.0),
            ("fingers", arm(1.0), 0.81, 0.0),
            ("hip", 0.055 * h, 0.52, 0.0),
            ("knee", 0.055 * h, 0.28, 0.0),
            ("ankle", 0.055 * h, 0.045, 0.0),
            ("foot", 0.055 * h, 0.015, 0.06),
            ("toes", 0.055 * h, 0.015, 0.1),
        ] {
            out.insert(format!("{side}_{n}"), at(s * x, y, z));
        }
    }
    out
}

/// A way sampled by how far along it is, its corners taken off.
struct Way(Vec<(f64, usize, DVec3)>);

impl Way {
    fn new(s: &Solid, cells: &[usize]) -> Way {
        let p: Vec<DVec3> = cells.iter().map(|&i| s.center(i)).collect();
        let mut along = 0.0;
        Way((0..p.len())
            .map(|k| {
                let r = 2.min(k).min(p.len() - 1 - k);
                let q = p[k - r..=k + r].iter().sum::<DVec3>() / (2 * r + 1) as f64;
                if k > 0 {
                    along += (p[k] - p[k - 1]).length();
                }
                (along, cells[k], q)
            })
            .collect())
    }
    fn length(&self) -> f64 {
        self.0.last().map_or(0.0, |x| x.0)
    }
    fn at(&self, t: f64) -> DVec3 {
        let want = self.length() * t;
        self.0.iter().min_by(|a, b| (a.0 - want).abs().total_cmp(&(b.0 - want).abs())).map_or(DVec3::ZERO, |x| x.2)
    }
}

/// Finds the joints' places in a figure's triangles.
pub fn embed(tris: &[[DVec3; 3]], fill: Fill, resolution: usize) -> Result<Places, String> {
    let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
    for p in tris.iter().flatten() {
        if !p.is_finite() {
            return Err("the mesh has points that are nowhere".into());
        }
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    if tris.is_empty() || (hi - lo).max_element() <= 0.0 {
        return Err("there is no surface to work from".into());
    }
    let mut out = proportions(lo, hi);
    if fill == Fill::None {
        return Ok(out);
    }
    let s = Solid::new(tris, lo, hi, resolution.clamp(32, 512), fill);
    let depth = s.depth();
    let h = hi.y - lo.y;
    let y_at = |f: f64| lo.y + f * h;

    // The middle: where the trunk is, by the slices at the height of the waist and chest.
    let trunk: Vec<DVec3> = (0..8)
        .filter_map(|k| {
            let y = s.row(y_at(0.55 + 0.03 * k as f64));
            let deepest = s.slice(y).into_iter().flatten().max_by(|&a, &b| depth[a].total_cmp(&depth[b]).then(b.cmp(&a)))?;
            Some(s.center(deepest))
        })
        .collect();
    let mut xs: Vec<f64> = trunk.iter().map(|p| p.x).collect();
    xs.sort_by(f64::total_cmp);
    let bounds_x = (lo.x + hi.x) * 0.5;
    let cx = xs.get(xs.len() / 2).copied().filter(|x| (x - bounds_x).abs() > h * 0.06).unwrap_or(bounds_x);
    let root = s
        .full
        .iter()
        .enumerate()
        .filter(|&(i, &f)| f && {
            let p = s.center(i);
            p.y > y_at(0.45) && p.y < y_at(0.72) && (p.x - cx).abs() < h * 0.06
        })
        .map(|x| x.0)
        .max_by(|&a, &b| depth[a].total_cmp(&depth[b]).then(b.cmp(&a)));
    let Some(root) = root else { return Ok(out) };

    // The legs, up to where they meet.
    let mut leg_cells = vec![false; s.full.len()];
    let mut crotch = None;
    let mut centers: [Vec<(f64, DVec3)>; 2] = [Vec::new(), Vec::new()];
    let start = (s.row(y_at(0.05))..=s.row(y_at(0.2))).find_map(|y| {
        let parts = s.slice(y);
        let side = |sign: f64| {
            parts.iter().filter(|p| {
                let x = (s.middle(p).x - cx) * sign;
                x > 0.0 && x < h * 0.3
            }).max_by_key(|p| p.len()).cloned()
        };
        Some((y, [side(1.0)?, side(-1.0)?]))
    });
    if let Some((y0, legs)) = start {
        let mut now = legs.clone();
        for y in y0..s.row(y_at(0.75)) {
            for k in 0..2 {
                centers[k].push((s.center(now[k][0]).y, s.middle(&now[k])));
                for &i in &now[k] {
                    leg_cells[i] = true;
                }
            }
            let up = s.n[0] * s.n[2];
            let parts = s.slice(y + 1);
            let next = now.clone().map(|part| {
                let above: std::collections::HashSet<usize> = part.iter().map(|i| i + up).collect();
                parts.iter().position(|p| p.iter().any(|i| above.contains(i)))
            });
            match next {
                [Some(a), Some(b)] if a != b => now = [parts[a].clone(), parts[b].clone()],
                [Some(_), Some(_)] => {
                    crotch = Some(s.center(parts[next[0].unwrap()][0]).y);
                    break;
                }
                _ => break,
            }
        }
        // Down to the soles.
        let mut now = legs;
        for y in (0..y0).rev() {
            let down = s.n[0] * s.n[2];
            let parts = s.slice(y);
            for part in now.iter_mut() {
                let below: std::collections::HashSet<usize> = part.iter().map(|i| i - down).collect();
                *part = parts.iter().filter(|p| p.iter().any(|i| below.contains(i))).flatten().copied().collect();
                for &i in part.iter() {
                    leg_cells[i] = true;
                }
            }
        }
    }
    let crotch = crotch.filter(|y| *y > y_at(0.15));
    let split = crotch.is_some();
    let crotch = crotch.unwrap_or(y_at(0.47));

    // The trunk by its slices: the part around the middle, how wide it is and where.
    struct Level {
        y: f64,
        half: f64,
        area: usize,
        middle: DVec3,
    }
    let mut levels: Vec<Level> = Vec::new();
    for y in s.row(crotch) + 1..s.n[1] {
        let mut parts = s.slice(y);
        parts.retain(|p| {
            let (a, b) = p.iter().map(|&i| s.center(i).x).fold((f64::MAX, f64::MIN), |r, x| (r.0.min(x), r.1.max(x)));
            a <= cx + s.cell && b >= cx - s.cell
        });
        let Some(p) = parts.into_iter().max_by_key(Vec::len) else { continue };
        let half = p.iter().map(|&i| (s.center(i).x - cx).abs()).fold(0.0, f64::max);
        levels.push(Level { y: s.center(p[0]).y, half, area: p.len(), middle: s.middle(&p) });
    }
    if levels.len() < 6 {
        return Ok(out);
    }
    let middle_at = |y: f64| {
        let k = levels.iter().enumerate().min_by(|a, b| (a.1.y - y).abs().total_cmp(&(b.1.y - y).abs())).unwrap().0;
        let r = &levels[k.saturating_sub(1)..(k + 2).min(levels.len())];
        DVec3::new(cx, y, r.iter().map(|l| l.middle.z).sum::<f64>() / r.len() as f64)
    };

    // The armpits: where the trunk is suddenly wider, going up from the waist.
    let waist_from = levels.iter().position(|l| l.y > crotch + 0.06 * h).unwrap_or(0);
    let step = ((0.02 * h / s.cell).round() as usize).max(2);
    let pit = (waist_from + step..levels.len()).find(|&k| levels[k].half > levels[k - step].half * 1.22 + s.cell).filter(|&k| levels[k].y < y_at(0.92));
    let (pit_y, trunk_half) = match pit {
        Some(k) => {
            // The first level of the step.
            let base = levels[k - step].half;
            let first = (k - step..=k).find(|&j| levels[j].half > base * 1.12 + s.cell).unwrap_or(k);
            (levels[first].y, base)
        }
        None => (y_at(0.74), h * 0.1),
    };

    // The arms: the farthest the solid goes on each side, legs apart, and the way there through its middle.
    let (far, _) = s.walk(&[root], |_| 1.0);
    let (_, back) = s.walk(&[root], |i| 1.0 + 40.0 / (depth[i] * depth[i]));
    let mut shoulder_y = Vec::new();
    for (side, sign) in [("left", 1.0), ("right", -1.0)] {
        let tip = (0..s.full.len())
            .filter(|&i| s.full[i] && !leg_cells[i] && far[i].is_finite() && (s.center(i).x - cx) * sign > trunk_half * 1.1)
            .max_by(|&a, &b| far[a].total_cmp(&far[b]).then(b.cmp(&a)));
        let Some(tip) = tip else { continue };
        let mut cells = vec![tip];
        while back[cells[cells.len() - 1]] != u32::MAX {
            cells.push(back[cells[cells.len() - 1]] as usize);
        }
        let joint_x = trunk_half * 0.92;
        let Some(cut) = cells.iter().position(|&i| (s.center(i).x - cx) * sign < joint_x) else { continue };
        if cut < 6 {
            continue;
        }
        // Midway between the armpit and the top of the shoulder over it.
        let column = ((cx + sign * joint_x - s.lo.x) / s.cell) as usize;
        let near_z = s.center(cells[cut]).z;
        let cz = ((near_z - s.lo.z) / s.cell) as usize;
        let from = s.row(pit_y);
        let mut top = from;
        while top + 1 < s.n[1] && s.full[s.at(column.min(s.n[0] - 1), top + 1, cz.min(s.n[2] - 1))] {
            top += 1;
        }
        let y = if top > from { (pit_y + s.lo.y + (top as f64 + 0.5) * s.cell) * 0.5 } else { s.center(cells[cut]).y };
        let shoulder = DVec3::new(cx + sign * joint_x, y, near_z);
        cells.truncate(cut);
        cells.reverse();
        let way = Way::new(&s, &cells);
        let wrist = (0..=18)
            .map(|k| 0.67 + 0.01 * k as f64)
            .min_by(|a, b| {
                let thin = |t: f64| {
                    let want = way.length() * t;
                    let i = way.0.iter().min_by(|p, q| (p.0 - want).abs().total_cmp(&(q.0 - want).abs())).unwrap().1;
                    depth[i] * (1.0 + 2.5 * (t - 0.755).abs())
                };
                thin(*a).total_cmp(&thin(*b))
            })
            .unwrap();
        shoulder_y.push(y);
        out.insert(format!("{side}_shoulder"), shoulder);
        out.insert(format!("{side}_elbow"), way.at(wrist * 0.555));
        out.insert(format!("{side}_hand"), way.at(wrist));
        out.insert(format!("{side}_fingers"), s.center(tip));
    }
    let shoulder_y = if shoulder_y.is_empty() { y_at(0.81) } else { shoulder_y.iter().sum::<f64>() / shoulder_y.len() as f64 };

    // The head: the widest above the shoulders, and the narrowest under that for the neck.
    let top = hi.y;
    let above: Vec<&Level> = levels.iter().filter(|l| l.y > shoulder_y).collect();
    let high = shoulder_y + (top - shoulder_y) * 0.45;
    let widest = above.iter().filter(|l| l.y > high).max_by(|a, b| a.area.cmp(&b.area).then(b.y.total_cmp(&a.y))).map_or(high, |l| l.y);
    let narrow = above.iter().filter(|l| l.y < widest).min_by(|a, b| a.area.cmp(&b.area).then(b.y.total_cmp(&a.y))).map_or(shoulder_y + (top - shoulder_y) * 0.3, |l| l.y);
    let hips_y = crotch + 0.06 * h;
    out.insert("hips".into(), middle_at(hips_y));
    out.insert("back".into(), middle_at(hips_y + (shoulder_y - hips_y) * 0.33));
    out.insert("shoulders".into(), middle_at(hips_y + (shoulder_y - hips_y) * 0.8));
    out.insert("neck".into(), middle_at(shoulder_y + (narrow - shoulder_y) * 0.6));
    out.insert("head".into(), middle_at(narrow + (top - narrow) * 0.2));
    out.insert("head_end".into(), DVec3::new(cx, top, middle_at(widest).z));
    for (side, sign) in [("left", 1.0), ("right", -1.0)] {
        let sh = out[&format!("{side}_shoulder")];
        out.insert(format!("{side}_clavicle"), DVec3::new(cx + sign * (sh.x - cx).abs() * 0.22, sh.y, (sh.z + middle_at(sh.y).z) * 0.5));
    }

    // The legs' joints, on the middles of their slices; the feet by which way they point.
    if split {
        let mut ahead = 0.0;
        let mut feet = Vec::new();
        for (k, sign) in [(0, 1.0), (1, -1.0)] {
            let c = &centers[k];
            let at = |y: f64| c.iter().min_by(|a, b| (a.0 - y).abs().total_cmp(&(b.0 - y).abs())).map(|x| DVec3::new(x.1.x, y, x.1.z)).unwrap();
            let shin = at(y_at(0.075));
            let mut low = (f64::MAX, f64::MIN);
            for (i, _) in leg_cells.iter().enumerate().filter(|x| *x.1) {
                let p = s.center(i);
                if p.y < y_at(0.035) && (p.x - cx) * sign > 0.0 {
                    low = (low.0.min(p.z), low.1.max(p.z));
                }
            }
            if low.0 > low.1 {
                low = (shin.z - 0.03 * h, shin.z + 0.08 * h);
            }
            ahead += (low.1 - shin.z) - (shin.z - low.0);
            feet.push((at(crotch - 0.04 * h), at((crotch + 0.03 * h + y_at(0.045)) * 0.5), shin, low));
        }
        let forward = ahead >= -0.01 * h;
        for (k, side) in ["left", "right"].into_iter().enumerate() {
            let (thigh, knee, shin, low) = feet[k];
            let toe = if forward { low.1 } else { low.0 };
            out.insert(format!("{side}_hip"), DVec3::new(thigh.x, crotch + 0.03 * h, middle_at(crotch + 0.03 * h).z));
            out.insert(format!("{side}_knee"), knee);
            out.insert(format!("{side}_ankle"), DVec3::new(shin.x, y_at(0.045), shin.z));
            // The foot's own middle, forward of the ankle.
            let ball = shin.z + (toe - shin.z) * 0.62;
            let sum = leg_cells.iter().enumerate().filter(|x| *x.1).map(|x| s.center(x.0)).filter(|p| p.y < y_at(0.035) && (p.x - cx) * [1.0, -1.0][k] > 0.0 && (p.z - ball).abs() < 0.02 * h).fold((0.0, 0.0), |a, p| (a.0 + p.x, a.1 + 1.0));
            let x = if sum.1 > 0.0 { sum.0 / sum.1 } else { shin.x };
            out.insert(format!("{side}_foot"), DVec3::new(x, y_at(0.018), ball));
            out.insert(format!("{side}_toes"), DVec3::new(x, y_at(0.018), toe));
        }
        if !forward {
            // It faces the other way: its left is at -X.
            let names: Vec<String> = out.keys().filter_map(|k| k.strip_prefix("left_").map(str::to_string)).collect();
            for n in names {
                let (l, r) = (out[&format!("left_{n}")], out[&format!("right_{n}")]);
                out.insert(format!("left_{n}"), r);
                out.insert(format!("right_{n}"), l);
            }
        }
    }
    Ok(out)
}
