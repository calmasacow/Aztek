//! The atmosphere: light scattered once towards the eye by an even fog without edges, as the reference's renderer has
//! it (measured against it). Scattering doesn't dim what is behind the fog; only its attenuation does. Distant, dome and
//! ambient lights don't show in it.
use glam::Vec3;

use crate::bsdf::Category;
use crate::integrator::{hg_pdf, Groups, Tracer, MAX_GROUPS};
use crate::lights::{Light, Shape};
use crate::math::{Ray, Sampler};
use crate::scene::Atmosphere;

/// How much a length of fog lets through. A channel with no attenuation lets everything through at any distance.
pub fn extinction(a: &Atmosphere, t: f32) -> Vec3 {
    let s = a.density * a.attenuation;
    let k = |s: f32| if s > 0.0 { (-s * t).exp() } else { 1.0 };
    Vec3::new(k(s.x), k(s.y), k(s.z))
}

/// The part of a ray up to `hi` that is inside a cone (apex, axis, cosine of its half angle below 90 degrees).
fn in_cone(ray: &Ray, hi: f32, apex: Vec3, axis: Vec3, cos: f32) -> Option<(f32, f32)> {
    let co = ray.o - apex;
    let (dn, on, c2) = (ray.d.dot(axis), co.dot(axis), cos * cos);
    let (a, b, c) = (dn * dn - c2, 2.0 * (dn * on - c2 * ray.d.dot(co)), on * on - c2 * co.length_squared());
    let mut cuts = [0.0, 0.0, 0.0, hi];
    if a.abs() < 1e-9 {
        cuts[1] = if b != 0.0 { -c / b } else { 0.0 };
    } else {
        let q = (b * b - 4.0 * a * c).max(0.0).sqrt();
        cuts[1] = (-b - q) / (2.0 * a);
        cuts[2] = (-b + q) / (2.0 * a);
    }
    for t in &mut cuts {
        *t = t.clamp(0.0, hi);
    }
    cuts.sort_by(f32::total_cmp);
    // The cone is convex: the pieces of the ray inside it are one stretch.
    let mut out: Option<(f32, f32)> = None;
    for w in cuts.windows(2) {
        if w[1] <= w[0] {
            continue;
        }
        let mid = if w[1].is_finite() { (w[0] + w[1]) * 0.5 } else { w[0] * 2.0 + 1e4 };
        let v = ray.at(mid) - apex;
        if v.dot(axis) >= cos * v.length() {
            out = Some((out.map_or(w[0], |o| o.0), w[1]));
        }
    }
    out
}

/// The part of a ray on the side of a plane its normal points to.
fn in_front(ray: &Ray, (lo, hi): (f32, f32), p: Vec3, n: Vec3) -> Option<(f32, f32)> {
    let (k, d) = ((ray.o - p).dot(n), ray.d.dot(n));
    let r = if d.abs() < 1e-9 {
        if k <= 0.0 {
            return None;
        }
        (lo, hi)
    } else if d > 0.0 {
        (lo.max(-k / d), hi)
    } else {
        (lo, hi.min(-k / d))
    };
    (r.0 < r.1).then_some(r)
}

/// Where along the ray a light can be met in the fog, and the point the light is densest around. None for the lights fog
/// doesn't show.
fn reach(light: &Light, geo: &crate::geom::Geometry, ray: &Ray, t: f32) -> Option<(Vec3, f32, f32)> {
    let all = (0.0, t);
    let (centre, (lo, hi)) = match &light.shape {
        Shape::Point { pos, .. } | Shape::Volume { pos, .. } => (*pos, all),
        Shape::Spot { pos, radius, frame, cos_outer, gate, .. } => {
            // The cone round every point of the light's disk and round the corners of a square beam.
            let mut tan = (1.0 - cos_outer * cos_outer).max(0.0).sqrt() / cos_outer.max(1e-6);
            if gate.roundness < 1.0 {
                tan *= std::f32::consts::SQRT_2;
            }
            if *cos_outer > 0.02 && tan > 1e-6 {
                let apex = *pos - frame.n * ((radius + gate.lens_radius) / tan);
                (*pos, in_cone(ray, t, apex, frame.n, 1.0 / (1.0 + tan * tan).sqrt() * 0.99999)?)
            } else {
                (*pos, all)
            }
        }
        Shape::Quad { corner, u, v, n, two_sided, .. } => {
            let c = *corner + (*u + *v) * 0.5;
            (c, if *two_sided { all } else { in_front(ray, all, c, *n)? })
        }
        Shape::Disk { center, frame, two_sided, .. } => (*center, if *two_sided { all } else { in_front(ray, all, *center, frame.n)? }),
        Shape::Cylinder { a, b, .. } => ((*a + *b) * 0.5, all),
        Shape::Mesh { inst, tris, .. } => {
            let ins = geo.instances.get(*inst as usize)?;
            let (a, ..) = geo.meshes[ins.mesh as usize].tri_points(*tris.get(tris.len() / 2)?, 0.0);
            (ins.xform_at(0.0).0.transform_point3(a), all)
        }
        Shape::Distant { .. } | Shape::Dome { .. } | Shape::Ambient { .. } => return None,
    };
    (hi > lo).then_some((centre, lo, hi))
}

/// A point between `lo` and `hi` of a ray, spread by the angle it is seen at from a point `dist` off the ray at `delta`,
/// and one over its density.
fn by_angle(delta: f32, dist: f32, lo: f32, hi: f32, u: f32) -> (f32, f32) {
    let (ta, tb) = (((lo - delta) / dist).atan(), ((hi - delta) / dist).atan());
    let d = (delta + dist * (ta + (tb - ta) * u).tan()).clamp(lo, hi);
    // From where the point is, not from the tangent: a right angle rounds to more than one, where the tangent is millions
    // the other way and the point is held at `lo`.
    let x = d - delta;
    (d, (tb - ta) * (dist * dist + x * x) / dist)
}

impl<const GROUPS: bool> Tracer<'_, GROUPS> {
    /// What fog does over the first `t` of a ray: the light it scatters back along the ray, and what it lets through.
    /// `cat` is the bounce the ray left a surface by, None for a camera ray. None where there is no fog for the ray.
    pub fn fog(&self, ray: &Ray, t: f32, cat: Option<Category>, sampler: &mut Sampler, groups: &mut Groups) -> Option<(Vec3, Vec3)> {
        let a = self.s.atmosphere.as_ref()?;
        let affect = match cat {
            None => a.affect_camera,
            Some(Category::Diffuse | Category::Sheen | Category::Sss) => a.affect_diffuse,
            Some(_) => a.affect_specular,
        };
        if self.s.options.ignore_atmosphere || a.density <= 0.0 || affect <= 0.0 {
            return None;
        }
        let through = extinction(a, t);
        let mut sum = Vec3::ZERO;
        if self.s.options.ignore_lights {
            return Some((sum, through));
        }
        for light in &self.s.lights {
            if light.volume <= 0.0 || light.volume_samples == 0 {
                continue;
            }
            let Some((centre, lo, mut hi)) = reach(light, &self.s.geo, ray, t) else { continue };
            // A light that doesn't fall off by the square would fill endless fog: its fog ends with the scene.
            let falls = light.decay >= 2.0;
            if !falls {
                hi = hi.min(self.bounds_exit(ray));
                if hi <= lo {
                    continue;
                }
            }
            // Points spread by the angle they are seen at from the light, which evens out its falloff.
            let delta = (centre - ray.o).dot(ray.d);
            let dist = (centre - ray.at(delta)).length().max(1e-4);
            let n = match cat {
                None => a.samples.max(1) * if light.is_delta() { 1 } else { light.volume_samples },
                Some(_) => 1,
            };
            let mut lit = Vec3::ZERO;
            for k in 0..n {
                let u = (k as f32 + sampler.rng().next_f32()) / n as f32;
                let (d, inv_pdf) = if falls {
                    by_angle(delta, dist, lo, hi, u)
                } else {
                    (lo + (hi - lo) * u, hi - lo)
                };
                if !d.is_finite() || inv_pdf <= 0.0 {
                    continue;
                }
                let p = ray.at(d);
                let uv = sampler.next_2d();
                let ls = if matches!(light.shape, Shape::Mesh { .. }) {
                    let u2 = sampler.rng().next_f32();
                    light.sample_mesh(&self.s.geo, p, ray.time, uv, u2)
                } else {
                    light.sample(p, -ray.d, uv)
                };
                let Some(ls) = ls else { continue };
                let mut le = ls.le;
                if let Some((mi, prim, b1, b2)) = ls.mesh {
                    le *= self.mesh_emission(mi, prim, b1, b2, ls.wi, ray.time, sampler.rng());
                }
                if le.max_element() <= 0.0 {
                    continue;
                }
                let tr = if ls.unshadowed || !light.cast_shadows || !light.cast_volumetric_shadows {
                    Vec3::ONE
                } else {
                    let blocked = (Vec3::ONE - self.transmittance(p, ls.wi, ls.dist, ray.time, sampler.rng())) * light.shadow_density;
                    Vec3::ONE - blocked + blocked * light.shadow_color
                };
                lit += le * tr * extinction(a, d) * extinction(a, ls.dist) * (hg_pdf(ray.d.dot(ls.wi), a.eccentricity) * inv_pdf / ls.pdf);
            }
            let v = lit * a.rgb_density * (a.density * affect * light.volume / n as f32);
            sum += v;
            if GROUPS {
                groups[light.group as usize % MAX_GROUPS] += v;
            }
        }
        Some((sum, through))
    }

    /// Where a ray leaves the scene's bounds: 0 when it misses them.
    fn bounds_exit(&self, ray: &Ray) -> f32 {
        let b = self.s.bounds;
        if !b.valid() {
            return 0.0;
        }
        let inv = Vec3::ONE / ray.d;
        let (t0, t1) = ((b.min - ray.o) * inv, (b.max - ray.o) * inv);
        let (near, far) = (t0.min(t1).max_element().max(0.0), t0.max(t1).min_element());
        if far > near { far } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_of_endless_fog_is_never_lit_without_limit() {
        // The last numbers below 1, the largest a sampler gives among them.
        for k in 1..200u32 {
            let u = 1.0 - k as f32 * f32::EPSILON / 2.0;
            for (delta, dist) in [(5.0, 1.0), (40.0, 7.0), (-3.0, 0.2), (12.0, 1e-3)] {
                let (d, inv_pdf) = by_angle(delta, dist, 0.0, f32::INFINITY, u);
                assert!(d >= 0.0 && d.is_finite());
                // What a light at that point gives there, over the density: the angle over the distance, wherever it falls.
                let lit = inv_pdf / (dist * dist + (d - delta) * (d - delta));
                assert!(lit <= std::f32::consts::PI / dist * 1.001, "{lit} at u {u}, delta {delta}, dist {dist}");
            }
        }
    }

    #[test]
    fn a_ray_across_a_cone_is_inside_between_its_sides() {
        let cos = 45f32.to_radians().cos();
        let ray = Ray::new(Vec3::new(-10.0, -2.0, 0.0), Vec3::X, 0.0);
        let (a, b) = in_cone(&ray, f32::INFINITY, Vec3::ZERO, -Vec3::Y, cos).unwrap();
        assert!((a - 8.0).abs() < 1e-3 && (b - 12.0).abs() < 1e-3, "{a} {b}");
        // Above the apex is the cone's mirror image, not the cone.
        assert!(in_cone(&Ray::new(Vec3::new(-10.0, 2.0, 0.0), Vec3::X, 0.0), f32::INFINITY, Vec3::ZERO, -Vec3::Y, cos).is_none());
        // Down the beam: from the apex on, without end.
        let (a, b) = in_cone(&Ray::new(Vec3::new(0.0, 5.0, 0.0), -Vec3::Y, 0.0), f32::INFINITY, Vec3::ZERO, -Vec3::Y, cos).unwrap();
        assert!((a - 5.0).abs() < 1e-2 && b.is_infinite(), "{a} {b}");
    }
}
