//! The path tracer below the first hit: shadow rays through transparent things, light sampling with multiple
//! importance sampling, the random walk for subsurface scattering, and paths of one sample per bounce.
//! The camera's first hit, where samples split by ray type, is in `first_hit.rs`.

use std::cell::Cell;

use glam::Vec3;

use crate::bsdf::{Bsdf, Category, ALL};
use crate::geom::{vis, SurfacePoint};
use crate::lights::Shape;
use crate::math::{luminance, offset, power_heuristic, Frame, Pcg, Ray, Sampler};
use crate::scene::Scene;
use crate::shade::{self, Resolved};

pub const MAX_GROUPS: usize = 8;
pub type Groups = [Vec3; MAX_GROUPS];

pub struct Tracer<'a, const GROUPS: bool = true> {
    pub s: &'a Scene,
    pub rays: Cell<u64>,
}

/// How deep a path is, per ray type, and what kind of bounce made the current ray.
#[derive(Clone, Copy, Debug, Default)]
pub struct Depth {
    pub total: u32,
    pub diffuse: u32,
    pub specular: u32,
    pub transmission: u32,
    pub volume: u32,
    pub transparency: u32,
    /// A diffuse bounce happened: caustics are cut after it unless a material asks for them.
    pub after_diffuse: bool,
    /// Bounces through hair taken past the specular depth, against the hair's extra_depth.
    pub hair: u32,
}

/// What the previous vertex knew, for weighting light found by its sample.
#[derive(Clone, Copy, Debug)]
pub struct Prev {
    pub pdf: f32,
    pub delta: bool,
    /// Samples taken of the BSDF and of each light at that vertex: counts enter the MIS weights.
    pub bsdf_count: f32,
    pub first: bool,
    pub cat: Category,
    pub n: Vec3,
    /// The lights along the next segment were counted already.
    pub silent: bool,
    /// Every bounce from the camera to here was a refraction: a light met is seen through glass, which its
    /// transmission setting allows. After any other bounce it is lit or reflected light, its specular setting's.
    pub through: bool,
    /// How much of what the next segment finds lights the vertex, by channel, rather than being seen in it: a mesh
    /// light's falloff setting is for the light it casts (`lights_up`).
    pub lit: Vec3,
}

/// Whether a lobe is lit by a light, as matte surfaces are, rather than showing it as mirrors, glossy surfaces and glass
/// do. What is seen of a light is its own radiance however far it is, as in the reference's renderer (measured).
pub fn lights_up(cat: Category) -> bool {
    matches!(cat, Category::Diffuse | Category::Sheen | Category::Sss)
}

/// `Prev::lit` of a sample of one category alone.
pub fn lit_share(cat: Category) -> Vec3 {
    if lights_up(cat) { Vec3::ONE } else { Vec3::ZERO }
}

/// A homogeneous medium a ray is inside: glass with depth.
#[derive(Clone, Copy, Debug)]
pub struct Medium {
    pub sigma_a: Vec3,
    pub sigma_s: Vec3,
    pub g: f32,
}

/// The dielectrics a path is inside, for overlapping ones (water in a glass, bubbles in the water), as the reference's
/// renderer's dielectric priority: where they overlap, the one with the higher priority is the surface, and the others'
/// surfaces there are passed through. A surface between two of them refracts by both indices of refraction.
#[derive(Clone, Copy, Debug, Default)]
pub struct Nest {
    len: usize,
    items: [Inside; 8],
}

#[derive(Clone, Copy, Debug, Default)]
struct Inside {
    inst: u32,
    priority: u32,
    ior: f32,
    medium: Option<Medium>,
}

impl Nest {
    fn all(&self) -> &[Inside] {
        &self.items[..self.len]
    }

    /// The one that is the medium here, of those other than `inst`: the highest priority, the latest entered of equals.
    fn top(&self, except: Option<u32>) -> Option<&Inside> {
        let mut best: Option<&Inside> = None;
        for e in self.all().iter().filter(|e| Some(e.inst) != except) {
            if best.is_none_or(|b| e.priority >= b.priority) {
                best = Some(e);
            }
        }
        best
    }

    /// Whether a surface of `inst` with `priority` lies inside a dielectric of higher priority, and so isn't there.
    pub fn hides(&self, inst: u32, priority: u32) -> bool {
        self.all().iter().any(|e| e.inst != inst && e.priority > priority)
    }

    /// The index of refraction on the far side of a surface of `inst` from the one it bounds: air when the path is in
    /// no other dielectric.
    pub fn outside_ior(&self, inst: u32) -> f32 {
        self.top(Some(inst)).map_or(1.0, |e| e.ior)
    }

    /// The index of refraction the path is travelling in: the top dielectric's, air outside them all.
    pub fn ior_here(&self) -> f32 {
        self.top(None).map_or(1.0, |e| e.ior)
    }

    /// Whether the path is inside a dielectric other than `inst`.
    pub fn contains_other(&self, inst: u32) -> bool {
        self.all().iter().any(|e| e.inst != inst)
    }

    /// Whether the path is inside `inst`.
    pub fn contains(&self, inst: u32) -> bool {
        self.all().iter().any(|e| e.inst == inst)
    }

    /// The indices of refraction either side of a surface of `inst` (index `ior`) a path meets: the one it is in, and
    /// the one it will be in. Going in, `inst` becomes the medium (none of higher priority holds it, or its surface
    /// would be hidden); going out, the top of the others takes over. Overlapping dielectrics of equal priority (water
    /// modelled into the wall of its glass) then bend the path once, where it passes from one into the other: the
    /// glass's inner wall, met in the water, is water on both sides and not there.
    pub fn sides(&self, inst: u32, ior: f32, going_in: bool) -> (f32, f32) {
        if going_in {
            (self.ior_here(), ior)
        } else {
            let here = if self.contains(inst) { self.ior_here() } else { ior };
            (here, self.outside_ior(inst))
        }
    }

    /// The medium the path is in: the top dielectric's.
    pub fn medium(&self) -> Option<Medium> {
        self.top(None).and_then(|e| e.medium)
    }

    pub fn enter(&mut self, inst: u32, priority: u32, ior: f32, medium: Option<Medium>) {
        if self.all().iter().any(|e| e.inst == inst) {
            return;
        }
        if self.len == self.items.len() {
            // Deeper than any real nesting: forget the first entered.
            self.items.copy_within(1.., 0);
            self.len -= 1;
        }
        self.items[self.len] = Inside { inst, priority, ior, medium };
        self.len += 1;
    }

    pub fn leave(&mut self, inst: u32) {
        let mut k = 0;
        for i in 0..self.len {
            if self.items[i].inst != inst {
                self.items[k] = self.items[i];
                k += 1;
            }
        }
        self.len = k;
    }
}

pub fn hg_sample(wo: Vec3, g: f32, u: glam::Vec2) -> Vec3 {
    let cos = if g.abs() < 1e-3 {
        1.0 - 2.0 * u.x
    } else {
        let s = (1.0 - g * g) / (1.0 - g + 2.0 * g * u.x);
        -(1.0 + g * g - s * s) / (2.0 * g)
    };
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    let phi = 2.0 * crate::math::PI * u.y;
    // wo points back along the incoming ray; scatter about the forward direction.
    Frame::from_n(-wo).to_world(Vec3::new(sin * phi.cos(), sin * phi.sin(), cos))
}

pub fn hg_pdf(cos: f32, g: f32) -> f32 {
    let d = 1.0 + g * g - 2.0 * g * cos;
    (1.0 - g * g) / (4.0 * crate::math::PI * d * d.max(1e-9).sqrt())
}

/// Clamps a colour's largest channel, keeping its hue.
pub fn clamp_max(c: Vec3, limit: f32) -> Vec3 {
    let m = c.max_element();
    if m > limit && m.is_finite() {
        c * (limit / m)
    } else if !m.is_finite() {
        Vec3::ZERO
    } else {
        c
    }
}

impl<'a> Tracer<'a> {
    pub fn new(s: &'a Scene) -> Tracer<'a> {
        Self::for_render(s)
    }
}

impl<'a, const GROUPS: bool> Tracer<'a, GROUPS> {
    pub(crate) fn for_render(s: &'a Scene) -> Self {
        Self { s, rays: Cell::new(0) }
    }

    fn count(&self) {
        self.rays.set(self.rays.get() + 1);
    }

    pub fn intersect(&self, ray: &Ray, tmax: f32, mask: u8) -> Option<crate::geom::Hit> {
        self.count();
        self.s.geo.intersect(ray, tmax, mask)
    }

    /// The fraction of light that gets from p along wi over dist: transparent surfaces let some through.
    pub fn transmittance(&self, p: Vec3, wi: Vec3, dist: f32, time: f32, rng: &mut Pcg) -> Vec3 {
        if self.s.options.ignore_shadows {
            return Vec3::ONE;
        }
        self.count();
        let ray = Ray::new(p, wi, time);
        let tmax = if dist.is_finite() { dist * (1.0 - 1e-4) - 1e-4 } else { f32::INFINITY };
        let geo = &self.s.geo;
        let mut t = Vec3::ONE;
        geo.intersect_all(&ray, tmax, vis::SHADOW, |h| {
            let inst = &geo.instances[h.inst as usize];
            if inst.opaque {
                t = Vec3::ZERO;
                return false;
            }
            let sp = geo.surface(&ray, &h);
            let ctx = shade::ctx_of(self.s, &sp, -wi, 0.0, time);
            let (mat, _) = shade::resolve(self.s, sp.shader, &ctx, rng);
            let o = shade::opacity(self.s, &mat, &ctx);
            // What the opaque part lets through: a transmissive material's transmission colour, straight on, as the
            // reference's renderer does for a shape whose opaque setting is off.
            let through = match &mat {
                Resolved::Standard(st) if st.hair.is_none() => {
                    let net = &self.s.network;
                    let w = net.eval_f(st.transmission, &ctx, &self.s.textures) * (1.0 - net.eval_f(st.metalness, &ctx, &self.s.textures));
                    if w > 0.0 { net.eval(st.transmission_color, &ctx, &self.s.textures).clamp(Vec3::ZERO, Vec3::ONE) * w.clamp(0.0, 1.0) } else { Vec3::ZERO }
                }
                _ => Vec3::ZERO,
            };
            t *= Vec3::ONE - o + o * through;
            t.max_element() > 1e-4
        });
        t
    }

    /// Direct light at a surface point from every light, split by category through the BSDF restricted to `mask`. At the
    /// first hit each category's samples are weighted against its own count and density; below it, against the
    /// mixture of the categories in `cont` the path goes on with, and not at all for those it can't take any more.
    #[allow(clippy::too_many_arguments)]
    pub fn direct(&self, sp: &SurfacePoint, bsdf: &Bsdf, wo: Vec3, mask: u8, cont: u8, bsdf_counts: &[f32; 6], first: bool, through: bool, depth_total: u32, time: f32, sampler: &mut Sampler, groups: &mut Groups) -> [Vec3; 6] {
        let mut out = [Vec3::ZERO; 6];
        if self.s.options.ignore_lights {
            return out;
        }
        let inst = &self.s.geo.instances[sp.inst as usize];
        let back = bsdf.has(Category::Transmission.bit() | Category::Sss.bit()) || bsdf.thin_walled;
        for (li, light) in self.s.lights.iter().enumerate() {
            if li < 64 && inst.light_mask & (1 << li) == 0 {
                continue;
            }
            if depth_total > light.max_bounces {
                continue;
            }
            let m = if first { (light.samples * light.samples).max(1) } else { 1 };
            let inv_m = 1.0 / m as f32;
            for k in 0..m {
                let u = sampler.next_2d();
                let u2 = sampler.rng().next_f32();
                let ls = if matches!(light.shape, Shape::Mesh { .. }) { light.sample_mesh(&self.s.geo, sp.p, time, u, u2) } else { light.sample(sp.p, sp.n, u) };
                let _ = k;
                let Some(ls) = ls else { continue };
                if ls.pdf <= 0.0 {
                    continue;
                }
                // Light from behind the surface only reaches a material that lets it through.
                if !back && ls.wi.dot(sp.ng) <= 0.0 {
                    continue;
                }
                let mut le = ls.le;
                if let Some((mi, prim, b1, b2)) = ls.mesh {
                    // A mesh light's radiance is its own colour times the surface's emission.
                    le *= self.mesh_emission(mi, prim, b1, b2, ls.wi, time, sampler.rng());
                }
                if le.max_element() <= 0.0 {
                    continue;
                }
                let e = bsdf.eval(wo, ls.wi, mask);
                let pb_mix = if first || ls.delta || cont == 0 {
                    0.0
                } else if cont == mask {
                    e.pdf
                } else {
                    bsdf.eval(wo, ls.wi, cont).pdf
                };
                // A mesh light's falloff is in its sample; the lobes it is seen in take its radiance without.
                let seen = if ls.mesh.is_some() { 1.0 / light.surface_decay(ls.dist).max(1e-12) } else { 1.0 };
                let mut any = Vec3::ZERO;
                let mut contrib = [Vec3::ZERO; 6];
                for (c, f) in e.f.iter().enumerate() {
                    if f.max_element() <= 0.0 {
                        continue;
                    }
                    let cat = crate::bsdf::CATEGORIES[c];
                    // Through the transmission lobe: the light seen through glass (its transmission setting) where
                    // the path has only refracted so far, else light passing glass on its way (its specular).
                    let lw = if cat == Category::Transmission && !through { light.specular } else { light.weight_for(cat) };
                    if lw <= 0.0 {
                        continue;
                    }
                    let w = if ls.delta {
                        1.0
                    } else if first {
                        power_heuristic(m as f32 * ls.pdf, bsdf_counts[c] * e.pdf_cat[c])
                    } else {
                        let pb = if cont & cat.bit() != 0 { pb_mix } else { 0.0 };
                        power_heuristic(ls.pdf, pb)
                    };
                    contrib[c] = *f * le * (w * lw * inv_m / ls.pdf * if lights_up(cat) { 1.0 } else { seen });
                    any += contrib[c];
                }
                if any.max_element() <= 0.0 {
                    continue;
                }
                // Low light: not worth a shadow ray.
                if luminance(any) < self.s.options.low_light_threshold {
                    continue;
                }
                let tr = if ls.unshadowed || !light.cast_shadows || !inst.receive_shadows {
                    Vec3::ONE
                } else {
                    let from = offset(sp.p, sp.ng, ls.wi.dot(sp.ng) > 0.0);
                    // A mesh light is in the way of its own rays: aimed at the sampled point from where the ray starts, so
                    // that it stops short of it however far the start was pushed off the surface.
                    let (wi, dist) = if ls.mesh.is_some() {
                        let to = sp.p + ls.wi * ls.dist - from;
                        let d = to.length();
                        (to / d.max(1e-12), d)
                    } else {
                        (ls.wi, ls.dist)
                    };
                    let t = self.transmittance(from, wi, dist, time, sampler.rng());
                    // Shadow colour and density: what's blocked comes back tinted.
                    let blocked = (Vec3::ONE - t) * light.shadow_density;
                    Vec3::ONE - blocked + blocked * light.shadow_color
                };
                for c in 0..6 {
                    let v = contrib[c] * tr;
                    out[c] += v;
                    if GROUPS {
                        groups[light.group as usize % MAX_GROUPS] += v;
                    }
                }
            }
        }
        out
    }

    /// The emission of a mesh light's surface at a point: the material's emission, or white for a plain mesh light.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn mesh_emission(&self, inst: u32, prim: u32, b1: f32, b2: f32, wi: Vec3, time: f32, rng: &mut Pcg) -> Vec3 {
        let geo = &self.s.geo;
        let ins = &geo.instances[inst as usize];
        let mesh = &geo.meshes[ins.mesh as usize];
        let (m, _) = ins.xform_at(time);
        let (a, b, c) = mesh.tri_points(prim, time);
        let p = m.transform_point3(a * (1.0 - b1 - b2) + b * b1 + c * b2);
        // A ray from the light point back towards p finds the same triangle: rebuild its surface point that way.
        let o = p - wi * 1e-3;
        let ray = Ray::new(o - wi * 1e-3, wi, time);
        let h = crate::geom::Hit { t: 2e-3, inst, prim, u: b1, v: b2 };
        let sp = geo.surface(&ray, &h);
        let ctx = shade::ctx_of(self.s, &sp, -wi, 0.0, time);
        match shade::resolve(self.s, sp.shader, &ctx, rng) {
            (Resolved::Standard(s), w) => {
                let net = &self.s.network;
                net.eval(s.emission_color, &ctx, &self.s.textures) * net.eval_f(s.emission, &ctx, &self.s.textures) * w
            }
            (Resolved::Flat { color, .. }, w) => color * w,
            _ => Vec3::ZERO,
        }
    }

    /// Light from area lights and the dome along a ray that met nothing nearer than `t`, weighted against the light
    /// sampling the previous vertex did.
    pub fn lights_along(&self, ray: &Ray, t: f32, prev: &Prev, depth_total: u32, camera: bool, groups: &mut Groups, throughput: Vec3) -> Vec3 {
        let mut sum = Vec3::ZERO;
        if prev.silent {
            return sum;
        }
        for light in &self.s.lights {
            if depth_total > light.max_bounces {
                continue;
            }
            let lw = if camera {
                light.camera
            } else if prev.cat == Category::Transmission && !prev.through {
                light.specular
            } else {
                light.weight_for(prev.cat)
            };
            if lw <= 0.0 {
                continue;
            }
            let found = if light.is_dome() {
                if t.is_finite() {
                    None
                } else {
                    light.dome_eval(ray.o, ray.d, prev.n, camera)
                }
            } else {
                light.intersect(ray, t).map(|(_, le, pdf)| (le, pdf))
            };
            let Some((le, pdf)) = found else { continue };
            let m = if prev.first { (light.samples * light.samples).max(1) as f32 } else { 1.0 };
            let w = if camera || prev.delta { 1.0 } else { power_heuristic(prev.bsdf_count * prev.pdf, m * pdf) };
            let v = throughput * le * (w * lw);
            sum += v;
            if GROUPS {
                groups[light.group as usize % MAX_GROUPS] += v;
            }
        }
        sum
    }

    /// Chiang et al.'s mapping from the colour a deep slab should show to a single scattering albedo.
    pub fn sss_albedo(a: f32) -> f32 {
        let a = a.clamp(0.0, 0.999);
        let x = 4.09712 + 4.20863 * a - (9.59217 + 41.6808 * a + 17.7126 * a * a).sqrt();
        (1.0 - x * x).clamp(0.0, 0.9999)
    }

    /// A random walk inside an object from where a ray went in, until it finds the surface again. The exit point, and
    /// the walk's weight. Chromatic: one channel picks each distance, the three are weighted together.
    ///
    /// The radius is each channel's mean free path, as the reference's renderer takes it: measured against it, a
    /// sphere ten radii across comes out the subsurface colour, red 0.55 against 0.55 and blue under 0.002 for an
    /// orange (1, 0.38, 0), where stretching the path by Chiang's s(A) (four times longer for a dark channel) let
    /// that channel through and greyed thick parts. Thin parts, a few radii through, still let light out the back.
    pub fn walk(&self, sp: &SurfacePoint, wi: Vec3, color: Vec3, radius: Vec3, g: f32, time: f32, sampler: &mut Sampler) -> Option<(SurfacePoint, Vec3, Vec3)> {
        let albedo = Vec3::new(Self::sss_albedo(color.x), Self::sss_albedo(color.y), Self::sss_albedo(color.z));
        let sigma_t = Vec3::ONE / radius.max(Vec3::splat(1e-5));
        let sigma_s = sigma_t * albedo;
        let mut p = offset(sp.p, sp.ng, false);
        let mut d = wi;
        let mut w = Vec3::ONE;
        for _ in 0..256 {
            let rng = sampler.rng();
            let ch = (rng.next_f32() * 3.0).min(2.999) as usize;
            let st = sigma_t[ch];
            let dist = -(1.0 - rng.next_f32()).ln() / st;
            let ray = Ray::new(p, d, time);
            self.count();
            let hit = self.s.geo.intersect(&ray, dist, vis::ALL).filter(|h| h.inst == sp.inst);
            match hit {
                Some(h) => {
                    let tr = (-sigma_t * h.t).exp();
                    let pdf = (tr.x + tr.y + tr.z) / 3.0;
                    w *= tr / pdf.max(1e-12);
                    let mut exit = self.s.geo.surface(&ray, &h);
                    // Met from inside: the exit faces out.
                    exit.ng = -exit.ng;
                    exit.n = -exit.n;
                    exit.front = true;
                    return Some((exit, w, d));
                }
                None => {
                    let tr = (-sigma_t * dist).exp();
                    let pdf = (sigma_t * tr).element_sum() / 3.0;
                    w *= sigma_s * tr / pdf.max(1e-12);
                    p += d * dist;
                    d = hg_sample(-d, g, rng.next_2d());
                    // Russian roulette once the walk is mostly absorbed.
                    let m = w.max_element();
                    if m < 0.2 {
                        if rng.next_f32() > m * 5.0 {
                            return None;
                        }
                        w /= m * 5.0;
                    }
                }
            }
        }
        None
    }

    /// A bsdf for a resolved material at a point, with what the path needs to know beside it.
    #[inline(always)]
    pub fn bsdf_at(&self, sp: &SurfacePoint, mat: &Resolved, ctx: &crate::shader::ShadeCtx, ao: f32) -> Option<(Bsdf, crate::shader::Params)> {
        self.bsdf_at_cached(&[], sp, mat, ctx, ao)
    }

    #[inline(always)]
    pub(crate) fn bsdf_at_cached(&self, constants: &crate::shade::Constants, sp: &SurfacePoint, mat: &Resolved, ctx: &crate::shader::ShadeCtx, ao: f32) -> Option<(Bsdf, crate::shader::Params)> {
        let Resolved::Standard(s) = mat else { return None };
        if let Some(hi) = &s.hair {
            let (hp, emission) = shade::hair_params(self.s, hi, ctx);
            let mut p = shade::params(self.s, s, ctx, ao);
            p.base_color = hp.base_color;
            let b = Bsdf::hair(&hp, sp.n, sp.dpdu, sp.ng, sp.curve_h.unwrap_or(0.0), emission, hi.extra_depth);
            return Some((b, p));
        }
        let cached = constants.get(sp.shader as usize).and_then(Option::as_deref);
        let mut p = if let Some(c) = cached {
            let n = ctx.n;
            let tangent = shade::surface_tangent(n, ctx.dpdu);
            crate::shader::Params { n, coat_n: n, tangent, ..c.p }
        } else {
            shade::params(self.s, s, ctx, ao)
        };
        // Bent normals stay on the side of the geometric normal the ray came from.
        if p.n.dot(sp.ng) < 0.0 {
            p.n = (p.n - sp.ng * (p.n.dot(sp.ng) - 1e-3)).normalize();
        }
        let entering = sp.front || p.thin_walled;
        let b = match cached {
            Some(c) => Bsdf::prepared(&p, ctx.wo, sp.ng, entering, Some(&c.lobes)),
            None => Bsdf::standard(&p, ctx.wo, sp.ng, entering),
        };
        Some((b, p))
    }

    /// As bsdf_at_cached, for a surface with a dielectric other than air on its far side (index `outside`): its index of
    /// refraction is taken relative to that one. Where the relative index is below 1 the sides swap, which gives the
    /// same Fresnel and refraction.
    pub(crate) fn bsdf_between(&self, constants: &crate::shade::Constants, sp: &SurfacePoint, mat: &Resolved, ctx: &crate::shader::ShadeCtx, ao: f32, sides: Option<(f32, f32)>) -> Option<(Bsdf, crate::shader::Params)> {
        let (b, p) = self.bsdf_at_cached(constants, sp, mat, ctx, ao)?;
        let plain = matches!(mat, Resolved::Standard(st) if st.hair.is_none());
        let Some((here, there)) = sides else { return Some((b, p)) };
        if !plain || p.thin_walled || p.transmission <= 0.0 {
            return Some((b, p));
        }
        // The surface's own index against air, as bsdf_at_cached made it: nothing to change.
        let own = if sp.front { (1.0, p.specular_ior) } else { (p.specular_ior, 1.0) };
        if (here - own.0).abs() < 1e-4 && (there - own.1).abs() < 1e-4 {
            return Some((b, p));
        }
        // Into the denser side or out of it, by the ratio of the two.
        let t = there.max(1e-4) / here.max(1e-4);
        let (ior, entering) = if t >= 1.0 { (t.max(1.0001), true) } else { (1.0 / t, false) };
        let q = crate::shader::Params { specular_ior: ior, ..p };
        Some((Bsdf::standard(&q, ctx.wo, sp.ng, entering), p))
    }

    /// Ambient occlusion at a point: the share of short rays that get away.
    pub fn occlusion(&self, sp: &SurfacePoint, samples: u32, distance: f32, time: f32, sampler: &mut Sampler) -> f32 {
        let n = samples.max(1);
        let f = Frame::from_n(sp.n);
        let mut open = 0;
        for _ in 0..n {
            let d = f.to_world(crate::math::cosine_hemisphere(sampler.next_2d()));
            let r = Ray::new(offset(sp.p, sp.ng, true), d, time);
            if self.intersect(&r, distance, vis::SHADOW).is_none() {
                open += 1;
            }
        }
        open as f32 / n as f32
    }

    pub fn depth_allows(&self, d: &Depth, cat: Category) -> bool {
        let o = &self.s.options;
        if d.total >= o.total_depth {
            return false;
        }
        match cat {
            Category::Diffuse | Category::Sheen | Category::Sss => d.diffuse < o.diffuse_depth,
            Category::Specular | Category::Coat => d.specular < o.specular_depth,
            Category::Transmission => d.transmission < o.transmission_depth,
        }
    }

    /// As depth_allows, for a bsdf that may be hair: its specular bounces go on past the specular depth for up to
    /// `hair_extra` more, as aiStandardHair's extraDepth.
    pub fn depth_allows_bsdf(&self, d: &Depth, cat: Category, hair_extra: u32) -> bool {
        if self.depth_allows(d, cat) {
            return true;
        }
        cat == Category::Specular && hair_extra > 0 && d.hair < hair_extra && d.total < self.s.options.total_depth
    }

    /// As bump, counting a hair bounce past the specular depth against the hair's own allowance.
    pub fn bump_bsdf(&self, d: &mut Depth, cat: Category, hair_extra: u32) -> u8 {
        if cat == Category::Specular && hair_extra > 0 && d.specular >= self.s.options.specular_depth {
            d.total += 1;
            d.hair += 1;
            return vis::SPECULAR_REFLECT;
        }
        Self::bump(d, cat)
    }

    pub fn bump(d: &mut Depth, cat: Category) -> u8 {
        d.total += 1;
        match cat {
            Category::Diffuse | Category::Sheen | Category::Sss => {
                d.diffuse += 1;
                d.after_diffuse = true;
                vis::DIFFUSE_REFLECT | vis::DIFFUSE_TRANSMIT
            }
            Category::Specular | Category::Coat => {
                d.specular += 1;
                vis::SPECULAR_REFLECT
            }
            Category::Transmission => {
                d.transmission += 1;
                vis::SPECULAR_TRANSMIT
            }
        }
    }

    /// Mask of lobe categories a path may still take.
    pub fn allowed_mask(&self, d: &Depth, caustics: bool, hair_extra: u32) -> u8 {
        let mut m = 0;
        for c in crate::bsdf::CATEGORIES {
            if self.depth_allows_bsdf(d, c, hair_extra) {
                m |= c.bit();
            }
        }
        // Specular after diffuse are caustics: off unless the material asks.
        if d.after_diffuse && !caustics {
            m &= !(Category::Specular.bit() | Category::Coat.bit() | Category::Transmission.bit());
        }
        m & ALL
    }
}

#[cfg(test)]
mod nest_tests {
    use super::Nest;

    #[test]
    fn a_higher_priority_dielectric_hides_the_surfaces_inside_it() {
        // Water (1) in a glass (1), a bubble (2) in the water.
        let mut n = Nest::default();
        n.enter(1, 1, 1.52, None);
        assert!(!n.hides(2, 1), "equal priorities both show");
        assert_eq!(n.sides(2, 1.33, true), (1.52, 1.33), "water met inside the glass is glass to water");
        n.enter(2, 1, 1.33, None);
        assert_eq!(n.sides(1, 1.52, false), (1.33, 1.33), "the glass's inner wall, met in the water, is water on both sides");
        n.leave(1);
        assert_eq!(n.sides(1, 1.52, true), (1.33, 1.52), "back into the glass from the water");
        assert!(!n.hides(3, 2));
        n.enter(3, 2, 1.0, None);
        assert!(n.hides(2, 1), "inside the bubble the water's surface is not there");
        n.leave(3);
        assert_eq!(n.sides(1, 1.52, true), (1.33, 1.52));
        n.enter(1, 1, 1.52, None);
        assert_eq!(n.sides(2, 1.33, false), (1.52, 1.52), "the water's surface in the glass wall, met in the glass, is not there");
        n.leave(2);
        assert_eq!(n.sides(1, 1.52, false), (1.52, 1.0), "out of the glass into air");
        n.enter(2, 1, 1.33, None);
        n.leave(1);
        assert_eq!(n.outside_ior(2), 1.0, "out of the glass, the water meets air");
        n.leave(2);
        assert_eq!(n.outside_ior(2), 1.0);
    }

    #[test]
    fn the_medium_is_the_top_dielectrics() {
        let m = |a: f32| Some(super::Medium { sigma_a: glam::Vec3::splat(a), sigma_s: glam::Vec3::ZERO, g: 0.0 });
        let mut n = Nest::default();
        n.enter(1, 0, 1.5, m(1.0));
        n.enter(2, 3, 1.33, m(2.0));
        n.enter(3, 1, 1.4, m(3.0));
        assert_eq!(n.medium().unwrap().sigma_a.x, 2.0);
        n.leave(2);
        assert_eq!(n.medium().unwrap().sigma_a.x, 3.0, "of equals and lower, the highest priority left");
        // Entering the same one twice keeps one entry.
        n.enter(3, 1, 1.4, m(3.0));
        n.leave(3);
        assert_eq!(n.medium().unwrap().sigma_a.x, 1.0);
    }
}
