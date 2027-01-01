//! Geometry as the renderer holds it: triangle meshes in object space with their own hierarchy, placed by instances
//! that share them. Both can move over the shutter: a mesh by keys of its points, an instance by keys of its matrix.

use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3, Vec4};

use crate::bvh::{Aabb, Bvh};
use crate::math::Ray;

/// Which rays see a shape, as the ai visibility flags and the reference's render stats.
pub mod vis {
    pub const CAMERA: u8 = 1;
    pub const SHADOW: u8 = 2;
    pub const DIFFUSE_TRANSMIT: u8 = 4;
    pub const SPECULAR_TRANSMIT: u8 = 8;
    pub const VOLUME: u8 = 16;
    pub const DIFFUSE_REFLECT: u8 = 32;
    pub const SPECULAR_REFLECT: u8 = 64;
    pub const SUBSURFACE: u8 = 128;
    pub const ALL: u8 = 255;
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct MeshData {
    pub name: String,
    /// Point positions, one list per motion key (at least one), evenly spaced over the shutter.
    pub keys: Vec<Vec<Vec3>>,
    /// Smooth normals per vertex, one list per key; empty for flat shading.
    pub normals: Vec<Vec<Vec3>>,
    /// Texture coordinates per vertex; empty when the mesh has none.
    pub uvs: Vec<Vec2>,
    /// Source UVs for a bake that evaluates one UV layout into another. Empty for ordinary rendering.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_uvs: Vec<Vec2>,
    /// Named per-corner UV layers for textures with explicit UV-set links, in slot order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uv_layers: Vec<(String, Vec<Vec2>)>,
    /// Per vertex, the direction u grows along the surface and, in w, which way v runs from it (1 or -1): smooth
    /// across the triangles that share the vertex, for tangent-space normal maps. Made from the uvs and normals.
    #[serde(skip)]
    pub tangents: Vec<Vec4>,
    /// Smooth tangents made from `source_uvs`, used when shading through a source UV layout.
    #[serde(skip)]
    pub source_tangents: Vec<Vec4>,
    pub tris: Vec<[u32; 3]>,
    /// Per triangle, the index into its instance's shader list.
    pub tri_shader: Vec<u16>,
    /// Built again when a scene file is read.
    #[serde(skip)]
    pub bvh: Bvh,
    /// Static triangles in BVH order, one column per coordinate so four fit in `Vec4` lanes. Empty for curves and for
    /// deforming meshes, which keep the scalar path.
    #[serde(skip)]
    pub tri_soa: TriSoa,
    /// When set, the points are curves' control points and the primitives are their segments, not triangles.
    #[serde(default)]
    pub curves: Option<Curves>,
}

/// Triangles in BVH order, component by component (`p0`, `e1 = p1 - p0`, `e2 = p2 - p0`), so a leaf can load four
/// triangles into lanes without gathering. The index arrays stay in their original order.
#[derive(Clone, Debug, Default)]
pub struct TriSoa {
    p0x: Vec<f32>,
    p0y: Vec<f32>,
    p0z: Vec<f32>,
    e1x: Vec<f32>,
    e1y: Vec<f32>,
    e1z: Vec<f32>,
    e2x: Vec<f32>,
    e2y: Vec<f32>,
    e2z: Vec<f32>,
}

impl TriSoa {
    fn build(keys: &[Vec3], tris: &[[u32; 3]], order: &[u32]) -> TriSoa {
        let n = order.len();
        let mut s = TriSoa {
            p0x: Vec::with_capacity(n),
            p0y: Vec::with_capacity(n),
            p0z: Vec::with_capacity(n),
            e1x: Vec::with_capacity(n),
            e1y: Vec::with_capacity(n),
            e1z: Vec::with_capacity(n),
            e2x: Vec::with_capacity(n),
            e2y: Vec::with_capacity(n),
            e2z: Vec::with_capacity(n),
        };
        for &prim in order {
            let t = tris[prim as usize];
            let p0 = keys[t[0] as usize];
            let e1 = keys[t[1] as usize] - p0;
            let e2 = keys[t[2] as usize] - p0;
            s.p0x.push(p0.x);
            s.p0y.push(p0.y);
            s.p0z.push(p0.z);
            s.e1x.push(e1.x);
            s.e1y.push(e1.y);
            s.e1z.push(e1.z);
            s.e2x.push(e2.x);
            s.e2y.push(e2.y);
            s.e2z.push(e2.z);
        }
        s
    }

    pub fn is_empty(&self) -> bool {
        self.p0x.is_empty()
    }

    pub fn len(&self) -> usize {
        self.p0x.len()
    }

    /// Bytes held by the columns, for the memory report.
    pub fn memory_bytes(&self) -> usize {
        (self.p0x.len() + self.e1x.len() + self.e2x.len()) * 3 * std::mem::size_of::<f32>()
    }

    /// The four triangles at BVH positions `i..i + 4`, tested in lanes. Returns the hit mask and each lane's
    /// `(t, u, v)`.
    #[inline]
    fn hit4_lanes(&self, i: usize, o: Vec3, d: Vec3, tmax: f32) -> (u32, [f32; 4], [f32; 4], [f32; 4]) {
        let p0x = Vec4::from_slice(&self.p0x[i..i + 4]);
        let p0y = Vec4::from_slice(&self.p0y[i..i + 4]);
        let p0z = Vec4::from_slice(&self.p0z[i..i + 4]);
        let e1x = Vec4::from_slice(&self.e1x[i..i + 4]);
        let e1y = Vec4::from_slice(&self.e1y[i..i + 4]);
        let e1z = Vec4::from_slice(&self.e1z[i..i + 4]);
        let e2x = Vec4::from_slice(&self.e2x[i..i + 4]);
        let e2y = Vec4::from_slice(&self.e2y[i..i + 4]);
        let e2z = Vec4::from_slice(&self.e2z[i..i + 4]);
        let (dx, dy, dz) = (Vec4::splat(d.x), Vec4::splat(d.y), Vec4::splat(d.z));
        // The same operation order as `tri_hit`, so each lane's result is bit-identical to the scalar test.
        let pvx = dy * e2z - dz * e2y;
        let pvy = dz * e2x - dx * e2z;
        let pvz = dx * e2y - dy * e2x;
        let det = e1x * pvx + e1y * pvy + e1z * pvz;
        let inv = Vec4::ONE / det;
        let tvx = Vec4::splat(o.x) - p0x;
        let tvy = Vec4::splat(o.y) - p0y;
        let tvz = Vec4::splat(o.z) - p0z;
        let u = (tvx * pvx + tvy * pvy + tvz * pvz) * inv;
        let qvx = tvy * e1z - tvz * e1y;
        let qvy = tvz * e1x - tvx * e1z;
        let qvz = tvx * e1y - tvy * e1x;
        let v = (dx * qvx + dy * qvy + dz * qvz) * inv;
        let t = (e2x * qvx + e2y * qvy + e2z * qvz) * inv;
        let ok =
            det.abs().cmpgt(Vec4::splat(1e-20)) & u.cmpge(Vec4::ZERO) & u.cmple(Vec4::ONE) & v.cmpge(Vec4::ZERO) & (u + v).cmple(Vec4::ONE) & t.cmpgt(Vec4::splat(1e-7)) & t.cmplt(Vec4::splat(tmax));
        (ok.bitmask(), t.to_array(), u.to_array(), v.to_array())
    }

    /// Eight triangles at BVH positions `i..i + 8` in two `Vec4` groups. The second group is limited by the first
    /// group's winner, so the result matches testing the two groups one after the other.
    #[inline]
    fn hit8(&self, i: usize, order: &[u32], o: Vec3, d: Vec3, tmax: f32) -> Option<(usize, f32, f32, f32)> {
        let (mask0, t0, u0, v0) = self.hit4_lanes(i, o, d, tmax);
        let (mask1, t1, u1, v1) = self.hit4_lanes(i + 4, o, d, tmax);
        let mut win = usize::MAX;
        let mut best_t = f32::INFINITY;
        let mut best_u = 0.0;
        let mut best_v = 0.0;
        for lane in 0..4 {
            if mask0 & (1 << lane) != 0 {
                let t = t0[lane];
                let better = win == usize::MAX || t < best_t || (t == best_t && order[i + lane] < order[i + win]);
                if better {
                    win = lane;
                    best_t = t;
                    best_u = u0[lane];
                    best_v = v0[lane];
                }
            }
        }
        if win != usize::MAX {
            // The second group only sees hits strictly nearer than the winner already found.
            let limit = best_t;
            let mut win1 = usize::MAX;
            for lane in 0..4 {
                if mask1 & (1 << lane) != 0 && t1[lane] < limit {
                    let t = t1[lane];
                    let better = win1 == usize::MAX || t < best_t || (t == best_t && order[i + 4 + lane] < order[i + 4 + win1 % 4]);
                    if better {
                        win1 = lane;
                        best_t = t;
                        best_u = u1[lane];
                        best_v = v1[lane];
                    }
                }
            }
            if win1 != usize::MAX {
                win = 4 + win1;
            }
        } else {
            for lane in 0..4 {
                if mask1 & (1 << lane) != 0 {
                    let t = t1[lane];
                    let better = win == usize::MAX || t < best_t || (t == best_t && order[i + 4 + lane] < order[i + 4 + win % 4]);
                    if better {
                        win = 4 + lane;
                        best_t = t;
                        best_u = u1[lane];
                        best_v = v1[lane];
                    }
                }
            }
        }
        if win == usize::MAX { None } else { Some((win, best_t, best_u, best_v)) }
    }

    /// The four triangles at BVH positions `i..i + 4`, tested in lanes. Returns the winning lane and its
    /// `(t, u, v)`. Ties go to the lower primitive index, the documented tie-break.
    #[inline]
    fn hit4(&self, i: usize, order: &[u32], o: Vec3, d: Vec3, tmax: f32) -> Option<(usize, f32, f32, f32)> {
        let (mask, ta, ua, va) = self.hit4_lanes(i, o, d, tmax);
        if mask == 0 {
            return None;
        }
        let mut win = usize::MAX;
        for lane in 0..4 {
            if mask & (1 << lane) != 0 {
                let better = win == usize::MAX || ta[lane] < ta[win] || (ta[lane] == ta[win] && order[i + lane] < order[i + win]);
                if better {
                    win = lane;
                }
            }
        }
        Some((win, ta[win], ua[win], va[win]))
    }
}

/// How a curve is drawn across its width, as the reference renderer's curves `mode`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveMode {
    /// A flat strip always turned to the ray: hair and fur.
    #[default]
    Ribbon,
    /// A round tube.
    Thick,
}

/// Curves as linear segments between their points. Smooth curves are refined into enough points before they get here.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Curves {
    /// Radius at each point.
    pub radius: Vec<f32>,
    /// Per segment, the index of its first point (the second is the next).
    pub seg: Vec<u32>,
    /// Per segment, the curve it belongs to.
    pub seg_curve: Vec<u32>,
    /// Per point, how far along its curve it is, 0 at the root and 1 at the tip.
    pub along: Vec<f32>,
    /// Per curve, the texture coordinates of its root on the surface it grows from; empty when there are none.
    pub root_uv: Vec<Vec2>,
    pub mode: CurveMode,
}

impl MeshData {
    pub fn new(name: &str, positions: Vec<Vec3>, normals: Vec<Vec3>, uvs: Vec<Vec2>, tris: Vec<[u32; 3]>, tri_shader: Vec<u16>) -> MeshData {
        let normals = if normals.len() == positions.len() { vec![normals] } else { Vec::new() };
        let mut m = MeshData { name: name.into(), keys: vec![positions], normals, uvs, source_uvs: Vec::new(), uv_layers: Vec::new(), tangents: Vec::new(), source_tangents: Vec::new(), tris, tri_shader, bvh: Bvh::default(), tri_soa: TriSoa::default(), curves: None };
        m.build();
        m
    }

    /// Curves: `counts` points each, in order, with a radius per point. `shader` is per curve, as an index into the
    /// instance's shader list.
    pub fn curves(name: &str, points: Vec<Vec3>, radius: Vec<f32>, counts: &[u32], root_uv: Vec<Vec2>, shader: Vec<u16>, mode: CurveMode) -> MeshData {
        let mut c = Curves { radius, root_uv, mode, ..Default::default() };
        c.along = vec![0.0; points.len()];
        let mut tri_shader = Vec::new();
        let mut start = 0u32;
        for (ci, &n) in counts.iter().enumerate() {
            // How far along: by length, so a texture or a width ramp follows the curve evenly.
            let mut total = 0.0f32;
            let mut acc = vec![0.0f32; n as usize];
            for i in 1..n as usize {
                total += (points[start as usize + i] - points[start as usize + i - 1]).length();
                acc[i] = total;
            }
            for i in 0..n as usize {
                c.along[start as usize + i] = if total > 0.0 {
                    acc[i] / total
                } else if n > 1 {
                    i as f32 / (n - 1) as f32
                } else {
                    0.0
                };
            }
            for i in 0..n.saturating_sub(1) {
                c.seg.push(start + i);
                c.seg_curve.push(ci as u32);
                tri_shader.push(shader.get(ci).copied().unwrap_or(0));
            }
            start += n;
        }
        if c.radius.len() != points.len() {
            c.radius.resize(points.len(), c.radius.last().copied().unwrap_or(0.01));
        }
        let mut m = MeshData {
            name: name.into(),
            keys: vec![points],
            normals: Vec::new(),
            uvs: Vec::new(),
            source_uvs: Vec::new(),
            uv_layers: Vec::new(),
            tangents: Vec::new(),
            source_tangents: Vec::new(),
            tris: Vec::new(),
            tri_shader,
            bvh: Bvh::default(),
            tri_soa: TriSoa::default(),
            curves: Some(c),
        };
        m.build();
        m
    }

    /// A segment's two points and radii at a time.
    #[inline]
    pub fn seg_points(&self, prim: u32, time: f32) -> (Vec3, Vec3, f32, f32) {
        let c = self.curves.as_ref().unwrap();
        let i = c.seg[prim as usize] as usize;
        let (a, b) = if self.keys.len() == 1 {
            (self.keys[0][i], self.keys[0][i + 1])
        } else {
            let (ka, kb, f) = key_span(self.keys.len(), time);
            (self.keys[ka][i].lerp(self.keys[kb][i], f), self.keys[ka][i + 1].lerp(self.keys[kb][i + 1], f))
        };
        (a, b, c.radius[i], c.radius[i + 1])
    }

    pub fn prim_count(&self) -> usize {
        match &self.curves {
            Some(c) => c.seg.len(),
            None => self.tris.len(),
        }
    }

    pub fn tri_bounds(&self) -> Vec<Aabb> {
        if let Some(c) = &self.curves {
            return c
                .seg
                .iter()
                .map(|&i| {
                    let i = i as usize;
                    let r = c.radius[i].max(c.radius[i + 1]);
                    let mut b = Aabb::EMPTY;
                    for k in &self.keys {
                        b.grow(k[i] - Vec3::splat(r));
                        b.grow(k[i] + Vec3::splat(r));
                        b.grow(k[i + 1] - Vec3::splat(r));
                        b.grow(k[i + 1] + Vec3::splat(r));
                    }
                    b
                })
                .collect();
        }
        self.tris
            .iter()
            .map(|t| {
                let mut b = Aabb::EMPTY;
                for k in &self.keys {
                    for &i in t {
                        b.grow(k[i as usize]);
                    }
                }
                b
            })
            .collect()
    }

    pub fn build(&mut self) {
        self.build_from(None);
    }

    /// `build`, with the hierarchy of a mesh of the same triangles refit to the points in place of a new one.
    pub fn build_from(&mut self, old: Option<&Bvh>) {
        let n = self.prim_count();
        if self.tri_shader.len() != n {
            self.tri_shader.resize(n, 0);
        }
        self.bvh = match old {
            Some(o) => {
                let mut b = o.clone();
                b.refit(&self.tri_bounds());
                b
            }
            None if self.curves.is_some() => Bvh::build_curve(&self.tri_bounds()),
            None => Bvh::build(&self.tri_bounds()),
        };
        self.tri_soa = if self.curves.is_none() && self.keys.len() == 1 { TriSoa::build(&self.keys[0], &self.tris, &self.bvh.order) } else { TriSoa::default() };
        self.tangents = self.vertex_tangents(&self.uvs);
        self.source_tangents = if self.source_uvs.is_empty() { Vec::new() } else { self.vertex_tangents(&self.source_uvs) };
    }

    /// Each triangle's uv directions summed onto its corners, then made square to the vertex normal: the tangent frame
    /// a normal map was baked against, so it turns smoothly where the normals do.
    fn vertex_tangents(&self, uvs: &[Vec2]) -> Vec<Vec4> {
        let pos = &self.keys[0];
        let Some(nrm) = self.normals.first() else {
            return Vec::new();
        };
        if self.curves.is_some() || uvs.len() != pos.len() || nrm.len() != pos.len() {
            return Vec::new();
        }
        let mut su = vec![Vec3::ZERO; pos.len()];
        let mut sv = vec![Vec3::ZERO; pos.len()];
        for t in &self.tris {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let (e1, e2) = (pos[b] - pos[a], pos[c] - pos[a]);
            let (d1, d2) = (uvs[b] - uvs[a], uvs[c] - uvs[a]);
            let det = d1.x * d2.y - d1.y * d2.x;
            if det.abs() < 1e-20 {
                continue;
            }
            // Weighted by the triangle's area: the direction scaled by det's sign only.
            let s = det.signum();
            let du = (e1 * d2.y - e2 * d1.y) * s;
            let dv = (e2 * d1.x - e1 * d2.x) * s;
            for i in [a, b, c] {
                su[i] += du;
                sv[i] += dv;
            }
        }
        (0..pos.len())
            .map(|i| {
                let n = nrm[i];
                let t = (su[i] - n * n.dot(su[i])).normalize_or_zero();
                let w = if n.cross(t).dot(sv[i]) < 0.0 { -1.0 } else { 1.0 };
                t.extend(w)
            })
            .collect()
    }

    /// The same triangles with points moved: keeps the tree and refits it.
    pub fn refit(&mut self) {
        let b = self.tri_bounds();
        self.bvh.refit(&b);
    }

    pub fn bounds(&self) -> Aabb {
        self.bvh.bounds()
    }

    #[inline]
    fn points(&self, t: &[u32; 3], time: f32) -> (Vec3, Vec3, Vec3) {
        if self.keys.len() == 1 {
            let k = &self.keys[0];
            return (k[t[0] as usize], k[t[1] as usize], k[t[2] as usize]);
        }
        let (a, b, f) = key_span(self.keys.len(), time);
        let (ka, kb) = (&self.keys[a], &self.keys[b]);
        let l = |i: u32| ka[i as usize].lerp(kb[i as usize], f);
        (l(t[0]), l(t[1]), l(t[2]))
    }

    pub fn tri_points(&self, prim: u32, time: f32) -> (Vec3, Vec3, Vec3) {
        self.points(&self.tris[prim as usize], time)
    }

    /// The nearest primitive along an object-space ray, as `(t, prim, u, v)`. Static triangle meshes test four
    /// triangles at a time from the `Vec4` columns; curves and deforming meshes stay scalar.
    #[inline]
    pub fn nearest(&self, o: Vec3, d: Vec3, time: f32, tmax: f32) -> Option<(f32, u32, f32, f32)> {
        let mut best: Option<(f32, u32, f32, f32)> = None;
        if let Some(cv) = &self.curves {
            self.bvh.traverse(o, d, tmax, |p, tm| {
                let (a, b, ra, rb) = self.seg_points(p, time);
                match seg_hit(o, d, a, b, ra, rb, tm, cv.mode) {
                    Some((t, u, v)) => {
                        if closer(best, t, p) {
                            best = Some((t, p, u, v));
                        }
                        t
                    }
                    None => tm,
                }
            });
            return best;
        }
        if !self.tri_soa.is_empty() {
            self.bvh.traverse_leaves(o, d, tmax, |first, count, tm| {
                let mut limit = tm;
                let base = first as usize;
                let n = count as usize;
                let mut k = 0;
                while k + 8 <= n {
                    if let Some((lane, t, u, v)) = self.tri_soa.hit8(base + k, &self.bvh.order, o, d, limit) {
                        let p = self.bvh.order[base + k + lane];
                        if closer(best, t, p) {
                            best = Some((t, p, u, v));
                        }
                        limit = t;
                    }
                    k += 8;
                }
                while k + 4 <= n {
                    if let Some((lane, t, u, v)) = self.tri_soa.hit4(base + k, &self.bvh.order, o, d, limit) {
                        let p = self.bvh.order[base + k + lane];
                        if closer(best, t, p) {
                            best = Some((t, p, u, v));
                        }
                        limit = t;
                    }
                    k += 4;
                }
                while k < n {
                    let i = base + k;
                    let p = self.bvh.order[i];
                    let t = self.tris[p as usize];
                    let k0 = &self.keys[0];
                    let p0 = k0[t[0] as usize];
                    let e1 = k0[t[1] as usize] - p0;
                    let e2 = k0[t[2] as usize] - p0;
                    if let Some((t, u, v)) = tri_hit_edges(o, d, p0, e1, e2, limit) {
                        if closer(best, t, p) {
                            best = Some((t, p, u, v));
                        }
                        limit = t;
                    }
                    k += 1;
                }
                limit
            });
            return best;
        }
        self.bvh.traverse(o, d, tmax, |p, tm| {
            let (a, b, c) = self.tri_points(p, time);
            match tri_hit(o, d, a, b, c, tm) {
                Some((t, u, v)) => {
                    if closer(best, t, p) {
                        best = Some((t, p, u, v));
                    }
                    t
                }
                None => tm,
            }
        });
        best
    }

    /// Every primitive along an object-space ray up to `tmax`, in leaf and primitive order. `each` returns false to
    /// stop; this returns whether it did. Static triangles test four at a time, reporting hit lanes in order.
    pub fn all_hits(&self, o: Vec3, d: Vec3, time: f32, tmax: f32, mut each: impl FnMut(u32, f32, f32, f32) -> bool) -> bool {
        let mut stopped = false;
        if let Some(cv) = &self.curves {
            let r = self.bvh.traverse(o, d, tmax, |p, tm| {
                let (a, b, ra, rb) = self.seg_points(p, time);
                if let Some((t, u, v)) = seg_hit(o, d, a, b, ra, rb, tmax, cv.mode) {
                    if !each(p, t, u, v) {
                        stopped = true;
                        return -1.0;
                    }
                }
                tm
            });
            let _ = r;
            return stopped;
        }
        if !self.tri_soa.is_empty() {
            self.bvh.traverse_all(o, d, tmax, |first, count| {
                let base = first as usize;
                let n = count as usize;
                let mut k = 0;
                while k + 4 <= n {
                    let (mask, ta, ua, va) = self.tri_soa.hit4_lanes(base + k, o, d, tmax);
                    for lane in 0..4 {
                        if mask & (1 << lane) != 0 {
                            let p = self.bvh.order[base + k + lane];
                            if !each(p, ta[lane], ua[lane], va[lane]) {
                                stopped = true;
                                return false;
                            }
                        }
                    }
                    k += 4;
                }
                let k0 = &self.keys[0];
                while k < n {
                    let i = base + k;
                    let p = self.bvh.order[i];
                    let t = self.tris[p as usize];
                    let p0 = k0[t[0] as usize];
                    let e1 = k0[t[1] as usize] - p0;
                    let e2 = k0[t[2] as usize] - p0;
                    if let Some((t, u, v)) = tri_hit_edges(o, d, p0, e1, e2, tmax) {
                        if !each(p, t, u, v) {
                            stopped = true;
                            return false;
                        }
                    }
                    k += 1;
                }
                true
            });
            return stopped;
        }
        self.bvh.traverse_all(o, d, tmax, |first, count| {
            for k in first..first + count {
                let p = self.bvh.order[k as usize];
                let (a, b, c) = self.tri_points(p, time);
                if let Some((t, u, v)) = tri_hit(o, d, a, b, c, tmax) {
                    if !each(p, t, u, v) {
                        stopped = true;
                        return false;
                    }
                }
            }
            true
        });
        stopped
    }

    pub fn memory_bytes(&self) -> usize {
        self.curves.as_ref().map_or(0, |c| c.radius.len() * 8 + c.seg.len() * 10 + c.root_uv.len() * 8)
            + self.keys.iter().map(|k| k.len() * 12).sum::<usize>()
            + self.normals.iter().map(|k| k.len() * 12).sum::<usize>()
            + self.uvs.len() * 8
            + self.tris.len() * 14
            + self.bvh.memory_bytes()
            + self.tri_soa.memory_bytes()
    }
}

/// The two keys either side of a shutter time and how far between them.
#[inline]
pub fn key_span(n: usize, time: f32) -> (usize, usize, f32) {
    if n <= 1 {
        return (0, 0, 0.0);
    }
    let x = time.clamp(0.0, 1.0) * (n - 1) as f32;
    let a = (x.floor() as usize).min(n - 2);
    (a, a + 1, x - a as f32)
}

#[inline]
fn tri_hit(o: Vec3, d: Vec3, p0: Vec3, p1: Vec3, p2: Vec3, tmax: f32) -> Option<(f32, f32, f32)> {
    tri_hit_edges(o, d, p0, p1 - p0, p2 - p0, tmax)
}

/// The barycentric test on a triangle already in `p0, e1, e2` form, the layout a static mesh keeps.
#[inline]
fn tri_hit_edges(o: Vec3, d: Vec3, p0: Vec3, e1: Vec3, e2: Vec3, tmax: f32) -> Option<(f32, f32, f32)> {
    let pv = d.cross(e2);
    let det = e1.dot(pv);
    if det.abs() < 1e-20 {
        return None;
    }
    let inv = 1.0 / det;
    let tv = o - p0;
    let u = tv.dot(pv) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qv = tv.cross(e1);
    let v = d.dot(qv) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(qv) * inv;
    if t > 1e-7 && t < tmax { Some((t, u, v)) } else { None }
}

/// A ray against a segment with a radius at each end. Returns the distance, how far along the segment (0 to 1) and the
/// signed offset across the width (-1 to 1). A ribbon is hit at its middle line's nearest point to the ray; a thick
/// curve on the near side of its tube.
#[inline]
fn seg_hit(o: Vec3, d: Vec3, p0: Vec3, p1: Vec3, r0: f32, r1: f32, tmax: f32, mode: CurveMode) -> Option<(f32, f32, f32)> {
    let e = p1 - p0;
    let w0 = o - p0;
    let a = d.dot(d);
    let b = d.dot(e);
    let c = e.dot(e);
    let dd = d.dot(w0);
    let ee = e.dot(w0);
    let den = a * c - b * b;
    let mut u = if den.abs() > 1e-12 * a * c { (a * ee - b * dd) / den } else { 0.0 };
    if c > 0.0 && den.abs() <= 1e-12 * a * c {
        u = ee / c;
    }
    let u = u.clamp(0.0, 1.0);
    let q = p0 + e * u;
    let s = (q - o).dot(d) / a;
    let pr = o + d * s;
    let off = pr - q;
    let dist2 = off.length_squared();
    let r = r0 + (r1 - r0) * u;
    if dist2 > r * r {
        return None;
    }
    let t = match mode {
        CurveMode::Ribbon => s,
        CurveMode::Thick => s - (r * r - dist2).sqrt() / a.sqrt(),
    };
    // A ribbon is met where the ray passes nearest its middle line: a ray leaving the strand itself would meet it again
    // there, so nothing nearer than the radius counts.
    let near = if mode == CurveMode::Ribbon { r / a.sqrt() } else { 1e-6 };
    if t <= near.max(1e-6) || t >= tmax {
        return None;
    }
    let side = off.dot(e.cross(d));
    let h = (dist2.sqrt() / r.max(1e-12)).min(1.0) * if side < 0.0 { -1.0 } else { 1.0 };
    Some((t, u, h))
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Instance {
    pub name: String,
    pub mesh: u32,
    /// Object to world, one per motion key (at least one).
    pub xforms: Vec<Mat4>,
    pub inverses: Vec<Mat4>,
    pub visibility: u8,
    /// Shadow rays pass it, its opacity ignored, when false (the ai opaque setting off reads opacity; on treats it as solid).
    pub opaque: bool,
    pub matte: bool,
    /// Materials, by the mesh's per triangle index.
    pub shaders: Vec<u32>,
    /// An object id for the ID AOV.
    pub id: u32,
    /// Index of the mesh light made from it, when it is one.
    pub light: Option<u32>,
    pub receive_shadows: bool,
    pub self_shadows: bool,
    /// Which of the first 64 lights light it (light linking); bits past 64 always do.
    pub light_mask: u64,
}

impl Instance {
    pub fn new(name: &str, mesh: u32, xform: Mat4, shaders: Vec<u32>) -> Instance {
        Instance {
            name: name.into(),
            mesh,
            xforms: vec![xform],
            inverses: vec![xform.inverse()],
            visibility: vis::ALL,
            opaque: true,
            matte: false,
            shaders,
            id: 0,
            light: None,
            receive_shadows: true,
            self_shadows: true,
            light_mask: u64::MAX,
        }
    }
    pub fn set_xforms(&mut self, xs: Vec<Mat4>) {
        self.inverses = xs.iter().map(|m| m.inverse()).collect();
        self.xforms = xs;
    }
    pub fn xform_at(&self, time: f32) -> (Mat4, Mat4) {
        if self.xforms.len() == 1 {
            return (self.xforms[0], self.inverses[0]);
        }
        let (a, b, f) = key_span(self.xforms.len(), time);
        let m = lerp_mat(&self.xforms[a], &self.xforms[b], f);
        (m, m.inverse())
    }
    pub fn world_bounds(&self, mesh: &MeshData) -> Aabb {
        let b = mesh.bounds();
        let mut out = Aabb::EMPTY;
        for m in &self.xforms {
            out = out.join(&b.transformed(m));
        }
        // Rotation between keys sweeps outside the keys' boxes: pad by a little of the size.
        if self.xforms.len() > 1 {
            let pad = (out.max - out.min).length() * 0.05;
            out.min -= Vec3::splat(pad);
            out.max += Vec3::splat(pad);
        }
        out
    }
}

/// Matrices blended by decomposition, so rotation stays rigid.
pub fn lerp_mat(a: &Mat4, b: &Mat4, f: f32) -> Mat4 {
    let (sa, ra, ta) = a.to_scale_rotation_translation();
    let (sb, rb, tb) = b.to_scale_rotation_translation();
    if !(sa.is_finite() && sb.is_finite()) || sa.min_element().abs() < 1e-12 || sb.min_element().abs() < 1e-12 {
        return *a * (1.0 - f) + *b * f;
    }
    Mat4::from_scale_rotation_translation(sa.lerp(sb, f), ra.slerp(rb, f), ta.lerp(tb, f))
}

/// Whether `(t, prim)` is a nearer hit than `best`, with the documented tie-break by `(t, prim)`.
#[inline]
fn closer(best: Option<(f32, u32, f32, f32)>, t: f32, prim: u32) -> bool {
    match best {
        None => true,
        Some((bt, bp, _, _)) => t < bt || (t == bt && prim < bp),
    }
}

/// A ray's nearest hit.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub t: f32,
    pub inst: u32,
    pub prim: u32,
    pub u: f32,
    pub v: f32,
}

/// The instances over the scene.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Geometry {
    pub meshes: Vec<Arc<MeshData>>,
    pub instances: Vec<Instance>,
    #[serde(skip)]
    pub tlas: Bvh,
}

impl Geometry {
    pub fn build(&mut self) {
        let b: Vec<Aabb> = self.instances.iter().map(|i| i.world_bounds(&self.meshes[i.mesh as usize])).collect();
        let curved = self.instances.iter().any(|i| self.meshes[i.mesh as usize].curves.is_some());
        self.tlas = if curved { Bvh::build_curve(&b) } else { Bvh::build(&b) };
    }

    pub fn bounds(&self) -> Aabb {
        self.tlas.bounds()
    }

    /// The nearest hit along a ray of the instances whose visibility has any of `mask`'s bits.
    pub fn intersect(&self, ray: &Ray, tmax: f32, mask: u8) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        self.tlas.traverse(ray.o, ray.d, tmax, |ii, tmax| {
            let inst = &self.instances[ii as usize];
            if inst.visibility & mask == 0 {
                return tmax;
            }
            let mesh = &self.meshes[inst.mesh as usize];
            let (_, inv) = inst.xform_at(ray.time);
            let o = inv.transform_point3(ray.o);
            let d = inv.transform_vector3(ray.d);
            // Object space distances equal world ones: the direction is not normalised.
            match mesh.nearest(o, d, ray.time, tmax) {
                Some((t, prim, u, v)) => {
                    let better = match best {
                        None => true,
                        Some(h) => t < h.t || (t == h.t && (prim, ii) < (h.prim, h.inst)),
                    };
                    if better {
                        best = Some(Hit { t, inst: ii, prim, u, v });
                    }
                    t
                }
                None => tmax,
            }
        });
        best
    }

    /// Every hit up to tmax, unordered, for shadow rays through transparent things. `each` returns false to stop.
    pub fn intersect_all(&self, ray: &Ray, tmax: f32, mask: u8, mut each: impl FnMut(Hit) -> bool) -> bool {
        let mut stopped = false;
        self.tlas.traverse(ray.o, ray.d, tmax, |ii, tm| {
            let inst = &self.instances[ii as usize];
            if inst.visibility & mask == 0 {
                return tm;
            }
            let mesh = &self.meshes[inst.mesh as usize];
            let (_, inv) = inst.xform_at(ray.time);
            let o = inv.transform_point3(ray.o);
            let d = inv.transform_vector3(ray.d);
            let r = mesh.all_hits(o, d, ray.time, tmax, |prim, t, u, v| each(Hit { t, inst: ii, prim, u, v }));
            if r {
                stopped = true;
                -1.0
            } else {
                tm
            }
        });
        stopped
    }
}

/// Where a ray met a surface, in world space.
#[derive(Clone, Copy, Debug)]
pub struct SurfacePoint {
    pub p: Vec3,
    /// Geometric normal, facing the ray's origin.
    pub ng: Vec3,
    /// Shading normal, on the same side as ng.
    pub n: Vec3,
    pub uv: Vec2,
    pub dpdu: Vec3,
    pub dpdv: Vec3,
    /// The mesh's smooth tangent here, in world space, with v's handedness in w; zero when it has none.
    pub tangent: Vec4,
    /// The ray arrived on the side the triangle's winding faces.
    pub front: bool,
    /// Texture space per world length: for choosing a texture's level of detail.
    pub uv_density: f32,
    pub inst: u32,
    pub prim: u32,
    pub shader: u32,
    /// Interpolated named UV layers of the hit mesh, for textures with explicit UV-set links.
    pub uv_extra: [Vec2; 4],
    pub uv_extra_count: u8,
    /// On a curve: the offset across its width, -1 to 1, which hair shading reads.
    pub curve_h: Option<f32>,
}

impl Geometry {
    pub fn surface(&self, ray: &Ray, h: &Hit) -> SurfacePoint {
        let inst = &self.instances[h.inst as usize];
        let mesh = &self.meshes[inst.mesh as usize];
        let (m, inv) = inst.xform_at(ray.time);
        if let Some(c) = &mesh.curves {
            return self.curve_surface(ray, h, inst, mesh, c, &m);
        }
        let mut sp = self.surface_at_with(h.inst, h.prim, h.u, h.v, ray.time, &m, &inv, None, None);
        sp.p = ray.at(h.t);
        sp.front = sp.ng.dot(ray.d) < 0.0;
        if !sp.front {
            sp.ng = -sp.ng;
            if sp.n.dot(sp.ng) < 0.0 {
                sp.n = -sp.n;
            }
        }
        sp
    }

    /// A triangle's surface data from barycentrics, without a ray: the bake's entry point. `u` and `v` weight the
    /// second and third vertices, as `Hit` does. `front` is true and `ng` follows the triangle's winding; a ray caller
    /// flips both to face the incoming direction. Curves are not supported here.
    pub fn surface_at(&self, inst: u32, prim: u32, u: f32, v: f32, time: f32) -> SurfacePoint {
        let (m, inv) = self.instances[inst as usize].xform_at(time);
        self.surface_at_with(inst, prim, u, v, time, &m, &inv, None, None)
    }

    /// `surface_at` evaluating a bake's source UV layer instead of the mesh's output UVs. `source_uvs` and
    /// `source_tangents` carry the per-corner source layout and its tangent frame.
    pub fn surface_at_with_uv(&self, inst: u32, prim: u32, u: f32, v: f32, time: f32, source_uvs: &[Vec2], source_tangents: &[Vec4]) -> SurfacePoint {
        let (m, inv) = self.instances[inst as usize].xform_at(time);
        self.surface_at_with(inst, prim, u, v, time, &m, &inv, Some(source_uvs), Some(source_tangents))
    }

    /// The triangle part of `surface_at`, with the instance's transform already resolved. `Geometry::surface` passes
    /// the matrices it read for the ray, so the camera and path-tracing path does not decompose them again.
    fn surface_at_with(
        &self,
        inst: u32,
        prim: u32,
        u: f32,
        v: f32,
        time: f32,
        m: &Mat4,
        inv: &Mat4,
        uv_override: Option<&[Vec2]>,
        tangent_override: Option<&[Vec4]>,
    ) -> SurfacePoint {
        let instance = &self.instances[inst as usize];
        let mesh = &self.meshes[instance.mesh as usize];
        assert!(mesh.curves.is_none(), "surface_at is for triangle meshes");
        let t = mesh.tris[prim as usize];
        let (a, b, c) = mesh.tri_points(prim, time);
        let w = 1.0 - u - v;
        let pa = m.transform_point3(a);
        let pb = m.transform_point3(b);
        let pc = m.transform_point3(c);
        let p = pa * w + pb * u + pc * v;
        let e1 = pb - pa;
        let e2 = pc - pa;
        let mut ng = e1.cross(e2);
        let area2 = ng.length();
        ng /= area2.max(1e-30);
        // A mirrored transform (a negative scale) turns the corners' order round in world space, so the edges' cross
        // product points into the object; its outside is still the side the mesh's own winding faces, as the
        // reference's renderer keeps it. Left inward, every hit reads as leaving the object and a dielectric reflects
        // almost all of the light as it would inside glass.
        if m.determinant() < 0.0 {
            ng = -ng;
        }
        let nmat = inv.transpose();
        let mut n = if !mesh.normals.is_empty() {
            let nn = if mesh.normals.len() == 1 {
                let k = &mesh.normals[0];
                k[t[0] as usize] * w + k[t[1] as usize] * u + k[t[2] as usize] * v
            } else {
                let (ka, kb, f) = key_span(mesh.normals.len(), time);
                let l = |i: u32| mesh.normals[ka][i as usize].lerp(mesh.normals[kb][i as usize], f);
                l(t[0]) * w + l(t[1]) * u + l(t[2]) * v
            };
            nmat.transform_vector3(nn).normalize_or_zero()
        } else {
            ng
        };
        if n.length_squared() < 0.5 {
            n = ng;
        }
        let uvs = uv_override.filter(|u| u.len() == mesh.keys[0].len()).unwrap_or(&mesh.uvs);
        let (mut uv, mut dpdu, mut dpdv, mut density) = (Vec2::new(u, v), e1, e2, 1.0);
        if !uvs.is_empty() {
            let (ua, ub, uc) = (uvs[t[0] as usize], uvs[t[1] as usize], uvs[t[2] as usize]);
            uv = ua * w + ub * u + uc * v;
            let (d1, d2) = (ub - ua, uc - ua);
            let det = d1.x * d2.y - d1.y * d2.x;
            if det.abs() > 1e-20 {
                let r = 1.0 / det;
                dpdu = (e1 * d2.y - e2 * d1.y) * r;
                dpdv = (e2 * d1.x - e1 * d2.x) * r;
                density = (det.abs() / area2.max(1e-30)).sqrt();
            } else {
                let f = Frame3::from(ng);
                dpdu = f.0;
                dpdv = f.1;
            }
        }
        let tangents = tangent_override.filter(|t| t.len() == mesh.keys[0].len()).unwrap_or(&mesh.tangents);
        let tangent = if tangents.len() == mesh.keys[0].len() {
            let tg = tangents;
            let (ta, tb, tc) = (tg[t[0] as usize], tg[t[1] as usize], tg[t[2] as usize]);
            let v = m.transform_vector3(ta.truncate() * w + tb.truncate() * u + tc.truncate() * v).normalize_or_zero();
            // A mirrored transform turns v the other way round.
            let flip = if m.determinant() < 0.0 { -1.0 } else { 1.0 };
            v.extend(ta.w * flip)
        } else {
            Vec4::ZERO
        };
        let mut uv_extra = [Vec2::ZERO; 4];
        let uv_extra_count = mesh.uv_layers.len().min(4) as u8;
        for k in 0..uv_extra_count as usize {
            let layer = &mesh.uv_layers[k].1;
            if layer.len() == mesh.keys[0].len() {
                uv_extra[k] = layer[t[0] as usize] * w + layer[t[1] as usize] * u + layer[t[2] as usize] * v;
            }
        }
        if n.dot(ng) < 0.0 {
            n = -n;
        }
        let shader = instance.shaders.get(mesh.tri_shader[prim as usize] as usize).or(instance.shaders.first()).copied().unwrap_or(0);
        SurfacePoint { p, ng, n, uv, dpdu, dpdv, tangent, front: true, uv_density: density, inst, prim, shader, uv_extra, uv_extra_count, curve_h: None }
    }

    /// A curve's point: dpdu runs along the curve, the normal faces the ray (a ribbon) or out of the tube (thick).
    fn curve_surface(&self, ray: &Ray, h: &Hit, inst: &Instance, mesh: &MeshData, c: &Curves, m: &Mat4) -> SurfacePoint {
        let (a, b, _, _) = mesh.seg_points(h.prim, ray.time);
        let (pa, pb) = (m.transform_point3(a), m.transform_point3(b));
        let p = ray.at(h.t);
        let mut t = (pb - pa).normalize_or_zero();
        if t.length_squared() < 0.5 {
            t = Vec3::Y;
        }
        let dir = ray.d.normalize_or_zero();
        // Facing the ray, square to the curve.
        let mut facing = -(dir - t * t.dot(dir));
        if facing.length_squared() < 1e-12 {
            facing = crate::math::Frame::from_n(t).t;
        }
        let facing = facing.normalize();
        let n = match c.mode {
            CurveMode::Ribbon => facing,
            CurveMode::Thick => {
                let axis = pa + (pb - pa) * h.u;
                let out = (p - axis) - t * t.dot(p - axis);
                if out.length_squared() > 1e-20 { out.normalize() } else { facing }
            }
        };
        let i = c.seg[h.prim as usize] as usize;
        let along = c.along[i] + (c.along[i + 1] - c.along[i]) * h.u;
        let ci = c.seg_curve[h.prim as usize] as usize;
        // Textures on hair read the root's place on the skin, as the reference renderer's uparamcoord and vparamcoord; with none, the
        // offset across and the distance along.
        let uv = c.root_uv.get(ci).copied().unwrap_or(Vec2::new(h.v * 0.5 + 0.5, along));
        let shader = inst.shaders.get(mesh.tri_shader[h.prim as usize] as usize).or(inst.shaders.first()).copied().unwrap_or(0);
        SurfacePoint { p, ng: facing, n, uv, dpdu: t, dpdv: facing.cross(t), tangent: Vec4::ZERO, front: true, uv_density: 1.0, inst: h.inst, prim: h.prim, shader, uv_extra: [Vec2::ZERO; 4], uv_extra_count: 0, curve_h: Some(h.v) }
    }
}

struct Frame3(Vec3, Vec3);
impl From<Vec3> for Frame3 {
    fn from(n: Vec3) -> Self {
        let f = crate::math::Frame::from_n(n);
        Frame3(f.t, f.b)
    }
}

/// Two triangles making a unit quad in the xy plane, for tests and simple scenes.
pub fn quad(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> MeshData {
    MeshData::new("quad", vec![a, b, c, d], Vec::new(), vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(0.0, 1.0)], vec![[0, 1, 2], [0, 2, 3]], vec![0, 0])
}

/// A UV sphere with smooth normals.
pub fn sphere(center: Vec3, radius: f32, rings: u32, segments: u32) -> MeshData {
    let mut p = Vec::new();
    let mut n = Vec::new();
    let mut uv = Vec::new();
    for r in 0..=rings {
        let th = r as f32 / rings as f32 * std::f32::consts::PI;
        for s in 0..=segments {
            let ph = s as f32 / segments as f32 * std::f32::consts::TAU;
            let d = Vec3::new(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
            p.push(center + d * radius);
            n.push(d);
            uv.push(Vec2::new(s as f32 / segments as f32, 1.0 - r as f32 / rings as f32));
        }
    }
    let mut tris = Vec::new();
    let row = segments + 1;
    for r in 0..rings {
        for s in 0..segments {
            let (a, b, c, d) = (r * row + s, r * row + s + 1, (r + 1) * row + s + 1, (r + 1) * row + s);
            if r != 0 {
                tris.push([a, b, c]);
            }
            if r != rings - 1 {
                tris.push([a, c, d]);
            }
        }
    }
    let k = tris.len();
    MeshData::new("sphere", p, n, uv, tris, vec![0; k])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simd_leaf_matches_scalar_triangles() {
        let m = sphere(Vec3::ZERO, 1.3, 24, 40);
        assert!(!m.tri_soa.is_empty());
        let mut h = 0x9e37_79b9u32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        let mut hits = 0usize;
        for n in 0..40_000u32 {
            let o = Vec3::new(next() * 6.0 - 3.0, next() * 6.0 - 3.0, next() * 6.0 - 3.0);
            // Half the rays aim into the sphere, half are random; some graze the surface.
            let d = if n & 1 == 0 {
                let target = Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0);
                (target - o).normalize()
            } else {
                Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0).normalize()
            };
            let order = &m.bvh.order;
            let mut i = 0;
            while i + 4 <= order.len() {
                let simd = m.tri_soa.hit4(i, order, o, d, 1e30);
                let mut scalar: Option<(f32, u32, f32, f32)> = None;
                for lane in 0..4 {
                    let p = order[i + lane];
                    let (a, b, c) = m.tri_points(p, 0.0);
                    if let Some((t, u, v)) = tri_hit(o, d, a, b, c, 1e30) {
                        if closer(scalar, t, p) {
                            scalar = Some((t, p, u, v));
                        }
                    }
                }
                assert_eq!(simd.is_some(), scalar.is_some(), "ray {n} group {i}");
                if let (Some((lane, t, u, v)), Some((st, sp, su, sv))) = (simd, scalar) {
                    assert_eq!(order[i + lane], sp, "ray {n} group {i}");
                    assert_eq!(t.to_bits(), st.to_bits(), "t, ray {n} group {i}");
                    assert_eq!(u.to_bits(), su.to_bits(), "u, ray {n} group {i}");
                    assert_eq!(v.to_bits(), sv.to_bits(), "v, ray {n} group {i}");
                    hits += 1;
                }
                i += 4;
            }
        }
        assert!(hits > 1000, "only {hits} hits");
    }

    #[test]
    fn eight_wide_leaf_matches_scalar_triangles() {
        let m = sphere(Vec3::ZERO, 1.3, 24, 40);
        let mut h = 0xa5a5_5a5au32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        let mut hits = 0usize;
        for n in 0..20_000u32 {
            let o = Vec3::new(next() * 6.0 - 3.0, next() * 6.0 - 3.0, next() * 6.0 - 3.0);
            let target = Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0);
            let d = (target - o).normalize();
            let order = &m.bvh.order;
            let mut i = 0;
            while i + 8 <= order.len() {
                let simd = m.tri_soa.hit8(i, order, o, d, 1e30);
                let mut scalar: Option<(f32, u32, f32, f32)> = None;
                for lane in 0..8 {
                    let p = order[i + lane];
                    let (a, b, c) = m.tri_points(p, 0.0);
                    if let Some((t, u, v)) = tri_hit(o, d, a, b, c, 1e30) {
                        if closer(scalar, t, p) {
                            scalar = Some((t, p, u, v));
                        }
                    }
                }
                assert_eq!(simd.is_some(), scalar.is_some(), "ray {n} group {i}");
                if let (Some((lane, t, u, v)), Some((st, sp, su, sv))) = (simd, scalar) {
                    assert_eq!(order[i + lane], sp);
                    assert_eq!(t.to_bits(), st.to_bits());
                    assert_eq!(u.to_bits(), su.to_bits());
                    assert_eq!(v.to_bits(), sv.to_bits());
                    hits += 1;
                }
                i += 8;
            }
        }
        assert!(hits > 500, "only {hits} hits");
    }

    /// A negative scale mirrors the mesh but keeps its outside: a ray from outside a mirrored sphere hits its front,
    /// with both normals pointing out, as on the same sphere unmirrored.
    #[test]
    fn a_mirrored_instance_keeps_its_outside() {
        for scale in [Vec3::ONE, Vec3::new(1.0, 1.0, -1.0), Vec3::new(-2.0, 1.0, 1.0)] {
            let mut g = Geometry::default();
            g.meshes.push(Arc::new(sphere(Vec3::ZERO, 1.0, 16, 28)));
            g.instances.push(Instance::new("a", 0, Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0)) * Mat4::from_scale(scale), vec![0]));
            g.build();
            for d in [Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.1, 0.05, -1.0).normalize()] {
                let ray = Ray::new(Vec3::ZERO, d, 0.0);
                let h = g.intersect(&ray, f32::INFINITY, vis::ALL).expect("a hit");
                let sp = g.surface(&ray, &h);
                let out = (sp.p - Vec3::new(0.0, 0.0, -5.0)).normalize();
                assert!(sp.front, "{scale}: hit from inside");
                assert!(sp.ng.dot(out) > 0.5 && sp.n.dot(out) > 0.5, "{scale}: ng {} n {}", sp.ng, sp.n);
            }
        }
    }

    #[test]
    fn bvh_hit_equals_brute_force() {
        let mut g = Geometry::default();
        g.meshes.push(Arc::new(sphere(Vec3::ZERO, 1.0, 16, 28)));
        g.meshes.push(Arc::new(quad(Vec3::new(-2.0, 0.0, -2.0), Vec3::new(2.0, 0.0, -2.0), Vec3::new(2.0, 0.0, 2.0), Vec3::new(-2.0, 0.0, 2.0))));
        g.instances.push(Instance::new("a", 0, Mat4::from_translation(Vec3::new(-1.2, 1.1, -3.0)), vec![0]));
        g.instances.push(Instance::new("b", 0, Mat4::from_translation(Vec3::new(1.4, 0.7, -4.2)) * Mat4::from_rotation_y(0.7) * Mat4::from_scale(Vec3::new(1.6, 1.1, 0.8)), vec![0]));
        g.instances.push(Instance::new("c", 1, Mat4::from_translation(Vec3::new(0.0, 0.0, -2.0)) * Mat4::from_rotation_x(0.3), vec![0]));
        g.build();

        let mut h = 0x1234_5678u32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        let mut hits = 0usize;
        for n in 0..12_000u32 {
            let o = Vec3::new(next() * 8.0 - 4.0, next() * 5.0 - 0.5, next() * 6.0 + 1.0);
            let target = Vec3::new(next() * 4.0 - 2.0, next() * 2.5, next() * 4.0 - 3.5);
            let d = (target - o).normalize();
            let ray = Ray::new(o, d, 0.0);
            let got = g.intersect(&ray, f32::INFINITY, vis::ALL);
            let mut want: Option<(f32, u32, u32, f32, f32)> = None;
            for (ii, inst) in g.instances.iter().enumerate() {
                if inst.visibility & vis::ALL == 0 {
                    continue;
                }
                let mesh = &g.meshes[inst.mesh as usize];
                let (_, inv) = inst.xform_at(ray.time);
                let (ro, rd) = (inv.transform_point3(ray.o), inv.transform_vector3(ray.d));
                for prim in 0..mesh.prim_count() as u32 {
                    let (a, b, c) = mesh.tri_points(prim, ray.time);
                    let Some((t, u, v)) = tri_hit(ro, rd, a, b, c, f32::INFINITY) else {
                        continue;
                    };
                    // Documented tie-break: nearest t, then lower primitive, then lower instance.
                    let better = match want {
                        None => true,
                        Some((bt, bp, bi, _, _)) => t < bt || (t == bt && (prim, ii as u32) < (bp, bi)),
                    };
                    if better {
                        want = Some((t, prim, ii as u32, u, v));
                    }
                }
            }
            match (got, want) {
                (None, None) => {}
                (Some(h), Some((t, prim, inst, u, v))) => {
                    assert_eq!((h.inst, h.prim), (inst, prim), "ray {n}");
                    assert_eq!(h.t.to_bits(), t.to_bits(), "t, ray {n}");
                    assert_eq!(h.u.to_bits(), u.to_bits(), "u, ray {n}");
                    assert_eq!(h.v.to_bits(), v.to_bits(), "v, ray {n}");
                    hits += 1;
                }
                (a, b) => panic!("ray {n}: bvh {a:?} brute {b:?}"),
            }
        }
        assert!(hits > 2000, "only {hits} hits");
    }

    #[test]
    fn vertex_tangents_follow_u_and_are_shared() {
        // Two triangles whose own uv directions differ: each shared corner gets one tangent, square to its normal.
        let p = vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        let n = vec![Vec3::Z; 4];
        let uv = vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.2, 1.0), Vec2::new(0.0, 1.0)];
        let m = MeshData::new("q", p, n, uv, vec![[0, 1, 2], [0, 2, 3]], vec![0, 0]);
        assert_eq!(m.tangents.len(), 4);
        for t in &m.tangents {
            assert!(t.truncate().dot(Vec3::Z).abs() < 1e-5);
            assert!(t.x > 0.9 && t.w == 1.0, "{t:?}");
        }
        // Mirrored v flips the handedness.
        let p = vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.0)];
        let m = MeshData::new("m", p, vec![Vec3::Z; 3], vec![Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0)], vec![[0, 1, 2]], vec![0]);
        assert!(m.tangents.iter().all(|t| t.w == -1.0));
    }

    #[test]
    fn instanced_sphere_hits() {
        let mut g = Geometry::default();
        g.meshes.push(Arc::new(sphere(Vec3::ZERO, 1.0, 32, 64)));
        g.instances.push(Instance::new("a", 0, Mat4::from_translation(Vec3::new(0.0, 0.0, -5.0)), vec![0]));
        g.instances.push(Instance::new("b", 0, Mat4::from_translation(Vec3::new(3.0, 0.0, -5.0)) * Mat4::from_scale(Vec3::splat(2.0)), vec![0]));
        g.build();
        let r = Ray::new(Vec3::ZERO, -Vec3::Z, 0.0);
        let h = g.intersect(&r, 1e30, vis::ALL).unwrap();
        assert!((h.t - 4.0).abs() < 0.01, "{}", h.t);
        let s = g.surface(&r, &h);
        assert!(s.n.dot(Vec3::Z) > 0.99 && s.front);
        let r = Ray::new(Vec3::new(3.0, 0.0, 0.0), -Vec3::Z, 0.0);
        let h = g.intersect(&r, 1e30, vis::ALL).unwrap();
        assert_eq!(h.inst, 1);
        assert!((h.t - 3.0).abs() < 0.02, "{}", h.t);
    }
}
