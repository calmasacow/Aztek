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
    /// Per vertex, the direction u grows along the surface and, in w, which way v runs from it (1 or -1): smooth
    /// across the triangles that share the vertex, for tangent-space normal maps. Made from the uvs and normals.
    #[serde(skip)]
    pub tangents: Vec<Vec4>,
    pub tris: Vec<[u32; 3]>,
    /// Per triangle, the index into its instance's shader list.
    pub tri_shader: Vec<u16>,
    /// Built again when a scene file is read.
    #[serde(skip)]
    pub bvh: Bvh,
    /// When set, the points are curves' control points and the primitives are their segments, not triangles.
    #[serde(default)]
    pub curves: Option<Curves>,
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
        let mut m = MeshData { name: name.into(), keys: vec![positions], normals, uvs, tangents: Vec::new(), tris, tri_shader, bvh: Bvh::default(), curves: None };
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
                c.along[start as usize + i] = if total > 0.0 { acc[i] / total } else if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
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
        let mut m = MeshData { name: name.into(), keys: vec![points], normals: Vec::new(), uvs: Vec::new(), tangents: Vec::new(), tris: Vec::new(), tri_shader, bvh: Bvh::default(), curves: Some(c) };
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
        let n = self.prim_count();
        if self.tri_shader.len() != n {
            self.tri_shader.resize(n, 0);
        }
        self.bvh = Bvh::build(&self.tri_bounds());
        self.tangents = self.vertex_tangents();
    }

    /// Each triangle's uv directions summed onto its corners, then made square to the vertex normal: the tangent frame
    /// a normal map was baked against, so it turns smoothly where the normals do.
    fn vertex_tangents(&self) -> Vec<Vec4> {
        let pos = &self.keys[0];
        let Some(nrm) = self.normals.first() else { return Vec::new() };
        if self.curves.is_some() || self.uvs.len() != pos.len() || nrm.len() != pos.len() {
            return Vec::new();
        }
        let mut su = vec![Vec3::ZERO; pos.len()];
        let mut sv = vec![Vec3::ZERO; pos.len()];
        for t in &self.tris {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let (e1, e2) = (pos[b] - pos[a], pos[c] - pos[a]);
            let (d1, d2) = (self.uvs[b] - self.uvs[a], self.uvs[c] - self.uvs[a]);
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

    pub fn memory_bytes(&self) -> usize {
        self.curves.as_ref().map_or(0, |c| c.radius.len() * 8 + c.seg.len() * 10 + c.root_uv.len() * 8)
            + self.keys.iter().map(|k| k.len() * 12).sum::<usize>()
            + self.normals.iter().map(|k| k.len() * 12).sum::<usize>() + self.uvs.len() * 8 + self.tris.len() * 14 + self.bvh.nodes.len() * 32 + self.bvh.order.len() * 4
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
    let e1 = p1 - p0;
    let e2 = p2 - p0;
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
    if t > 1e-7 && t < tmax {
        Some((t, u, v))
    } else {
        None
    }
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
        Instance { name: name.into(), mesh, xforms: vec![xform], inverses: vec![xform.inverse()], visibility: vis::ALL, opaque: true, matte: false, shaders, id: 0, light: None, receive_shadows: true, self_shadows: true, light_mask: u64::MAX }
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
        self.tlas = Bvh::build(&b);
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
            mesh.bvh.traverse(o, d, tmax, |p, tmax| {
                if let Some(cv) = &mesh.curves {
                    let (a, b, ra, rb) = mesh.seg_points(p, ray.time);
                    return match seg_hit(o, d, a, b, ra, rb, tmax, cv.mode) {
                        Some((t, u, v)) => {
                            best = Some(Hit { t, inst: ii, prim: p, u, v });
                            t
                        }
                        None => tmax,
                    };
                }
                let (a, b, c) = mesh.tri_points(p, ray.time);
                match tri_hit(o, d, a, b, c, tmax) {
                    Some((t, u, v)) => {
                        best = Some(Hit { t, inst: ii, prim: p, u, v });
                        t
                    }
                    None => tmax,
                }
            })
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
            let r = mesh.bvh.traverse(o, d, tmax, |p, tm2| {
                let found = if let Some(cv) = &mesh.curves {
                    let (a, b, ra, rb) = mesh.seg_points(p, ray.time);
                    seg_hit(o, d, a, b, ra, rb, tmax, cv.mode)
                } else {
                    let (a, b, c) = mesh.tri_points(p, ray.time);
                    tri_hit(o, d, a, b, c, tmax)
                };
                if let Some((t, u, v)) = found {
                    if !each(Hit { t, inst: ii, prim: p, u, v }) {
                        stopped = true;
                        return -1.0;
                    }
                }
                tm2
            });
            if r < 0.0 {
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
        let mut sp = self.surface_at_with(h.inst, h.prim, h.u, h.v, ray.time, &m, &inv);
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
        self.surface_at_with(inst, prim, u, v, time, &m, &inv)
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
        let (mut uv, mut dpdu, mut dpdv, mut density) = (Vec2::new(u, v), e1, e2, 1.0);
        if !mesh.uvs.is_empty() {
            let (ua, ub, uc) = (
                mesh.uvs[t[0] as usize],
                mesh.uvs[t[1] as usize],
                mesh.uvs[t[2] as usize],
            );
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
        let tangent = if mesh.tangents.len() == mesh.keys[0].len() {
            let tg = &mesh.tangents;
            let (ta, tb, tc) = (tg[t[0] as usize], tg[t[1] as usize], tg[t[2] as usize]);
            let v = m
                .transform_vector3(ta.truncate() * w + tb.truncate() * u + tc.truncate() * v)
                .normalize_or_zero();
            // A mirrored transform turns v the other way round.
            let flip = if m.determinant() < 0.0 { -1.0 } else { 1.0 };
            v.extend(ta.w * flip)
        } else {
            Vec4::ZERO
        };
        if n.dot(ng) < 0.0 {
            n = -n;
        }
        let shader = instance
            .shaders
            .get(mesh.tri_shader[prim as usize] as usize)
            .or(instance.shaders.first())
            .copied()
            .unwrap_or(0);
        SurfacePoint {
            p,
            ng,
            n,
            uv,
            dpdu,
            dpdv,
            tangent,
            front: true,
            uv_density: density,
            inst,
            prim,
            shader,
            curve_h: None,
        }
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
        SurfacePoint { p, ng: facing, n, uv, dpdu: t, dpdv: facing.cross(t), tangent: Vec4::ZERO, front: true, uv_density: 1.0, inst: h.inst, prim: h.prim, shader, curve_h: Some(h.v) }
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
