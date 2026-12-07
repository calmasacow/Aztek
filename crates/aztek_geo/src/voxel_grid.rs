//! Grid coordinates and conservative triangle marking.

use glam::{DVec3, IVec3};

use crate::mesh::Bounds;

pub(crate) const SURFACE: u8 = 1;
pub(crate) const STEP6: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

#[derive(Default)]
pub(crate) struct Grid {
    pub origin: DVec3,
    pub cell: f64,
    pub n: [i32; 3],
    pub state: Vec<u8>,
    pub filled: Vec<u8>,
}

impl Grid {
    pub fn covering(bounds: Bounds, resolution: f64) -> Self {
        let ext = bounds.size();
        let cell = ext.max_element() / resolution;
        Self {
            origin: bounds.min - DVec3::splat(cell),
            cell,
            n: std::array::from_fn(|axis| ((ext[axis] / cell).ceil() as i32).saturating_add(3)),
            ..Default::default()
        }
    }

    pub fn mark_triangle(&mut self, v: [DVec3; 3], pad: f64) {
        let mut bounds = Bounds::default();
        for p in v {
            bounds.extend(p);
        }
        let lo = self.cell_of(bounds.min - DVec3::splat(pad));
        let hi = self.cell_of(bounds.max + DVec3::splat(pad));
        self.mark_triangle_region(v, lo, hi);
    }

    fn mark_triangle_region(&mut self, v: [DVec3; 3], lo: IVec3, hi: IVec3) {
        let size = hi - lo + IVec3::ONE;
        let half = DVec3::splat(self.cell * 0.5 * (1.0 + 1e-9));
        if size.x as i64 * size.y as i64 * size.z as i64 > 512 {
            let mid = (self.center(lo.x, lo.y, lo.z) + self.center(hi.x, hi.y, hi.z)) * 0.5;
            if !triangle_overlaps_box(mid, half * size.as_dvec3(), v[0], v[1], v[2]) {
                return;
            }
            let axis = if size.x >= size.y && size.x >= size.z { 0 } else if size.y >= size.z { 1 } else { 2 };
            let mut left = hi;
            left[axis] = lo[axis] + (size[axis] - 1) / 2;
            let mut right = lo;
            right[axis] = left[axis] + 1;
            self.mark_triangle_region(v, lo, left);
            self.mark_triangle_region(v, right, hi);
            return;
        }
        for z in lo.z..=hi.z {
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    if triangle_overlaps_box(self.center(x, y, z), half, v[0], v[1], v[2]) {
                        let i = self.index(x, y, z);
                        self.state[i] |= SURFACE;
                    }
                }
            }
        }
    }

    pub fn size(&self) -> usize {
        self.n[0] as usize * self.n[1] as usize * self.n[2] as usize
    }
    pub fn index(&self, x: i32, y: i32, z: i32) -> usize {
        (z as usize * self.n[1] as usize + y as usize) * self.n[0] as usize + x as usize
    }
    pub fn coords(&self, i: usize) -> IVec3 {
        let nx = self.n[0] as usize;
        let ny = self.n[1] as usize;
        IVec3::new(
            (i % nx) as i32,
            ((i / nx) % ny) as i32,
            (i / (nx * ny)) as i32,
        )
    }
    pub fn center(&self, x: i32, y: i32, z: i32) -> DVec3 {
        self.origin + (DVec3::new(x as f64, y as f64, z as f64) + 0.5) * self.cell
    }
    pub fn cell_of(&self, p: DVec3) -> IVec3 {
        let mut c = IVec3::ZERO;
        for k in 0..3 {
            c[k] = (((p[k] - self.origin[k]) / self.cell).floor() as i32).clamp(0, self.n[k] - 1);
        }
        c
    }
    pub fn inside(&self, x: i32, y: i32, z: i32) -> bool {
        x >= 0 && y >= 0 && z >= 0 && x < self.n[0] && y < self.n[1] && z < self.n[2]
    }
}

fn min3(a: f64, b: f64, c: f64) -> f64 {
    a.min(b).min(c)
}

pub(crate) fn max3(a: f64, b: f64, c: f64) -> f64 {
    a.max(b).max(c)
}

fn separated(axis: DVec3, h: DVec3, a: DVec3, b: DVec3, c: DVec3) -> bool {
    let (p0, p1, p2) = (a.dot(axis), b.dot(axis), c.dot(axis));
    let r = h.x * axis.x.abs() + h.y * axis.y.abs() + h.z * axis.z.abs();
    min3(p0, p1, p2) > r || max3(p0, p1, p2) < -r
}

fn triangle_overlaps_box(center: DVec3, h: DVec3, a: DVec3, b: DVec3, c: DVec3) -> bool {
    let (a, b, c) = (a - center, b - center, c - center);
    let edges = [b - a, c - b, a - c];
    for e in edges {
        for k in 0..3 {
            let mut unit = DVec3::ZERO;
            unit[k] = 1.0;
            let axis = unit.cross(e);
            if axis.dot(axis) > 1e-24 && separated(axis, h, a, b, c) {
                return false;
            }
        }
    }
    for k in 0..3 {
        if min3(a[k], b[k], c[k]) > h[k] || max3(a[k], b[k], c[k]) < -h[k] {
            return false;
        }
    }
    !separated(edges[0].cross(edges[1]), h, a, b, c)
}
