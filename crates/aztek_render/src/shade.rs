//! A material at a surface point: its network evaluated into the standard surface's parameters, the normal bent by
//! bump or normal map, and the choice between the two sides of a mix.

use glam::{Vec2, Vec3};

use crate::geom::SurfacePoint;
use crate::math::Pcg;
use crate::scene::Scene;
use crate::shader::{Input, Material, NormalMod, Params, ShadeCtx, Standard};

/// What a surface point turned out to be after mixes are resolved.
pub enum Resolved<'a> {
    Standard(&'a Standard),
    Flat { color: Vec3, opacity: Vec3 },
    ShadowMatte { shadow_color: Vec3, background: bool },
}

pub fn ctx_of(scene: &Scene, sp: &SurfacePoint, wo: Vec3, footprint: f32, time: f32) -> ShadeCtx {
    let inst = &scene.geo.instances[sp.inst as usize];
    let (_, inv) = inst.xform_at(time);
    ShadeCtx { p: sp.p, p_obj: inv.transform_point3(sp.p), n: sp.n, ng: sp.ng, uv: sp.uv, dpdu: sp.dpdu, dpdv: sp.dpdv, tangent: sp.tangent, uv_extra: sp.uv_extra, uv_extra_count: sp.uv_extra_count, footprint, wo, front: sp.front, object_id: inst.id }
}

/// Picks one side of each mix by chance, in proportion to its share: unbiased on average, and cheaper than shading both.
pub fn resolve<'a>(scene: &'a Scene, mut id: u32, ctx: &ShadeCtx, rng: &mut Pcg) -> (Resolved<'a>, f32) {
    let mut weight = 1.0;
    for _ in 0..16 {
        let Some(m) = scene.materials.get(id as usize) else { break };
        match m {
            Material::Standard(s) => return (Resolved::Standard(s), weight),
            Material::Flat { color, opacity } => {
                let net = &scene.network;
                return (Resolved::Flat { color: net.eval(*color, ctx, &scene.textures), opacity: net.eval(*opacity, ctx, &scene.textures) }, weight);
            }
            Material::ShadowMatte { shadow_color, background } => return (Resolved::ShadowMatte { shadow_color: scene.network.eval(*shadow_color, ctx, &scene.textures), background: *background }, weight),
            Material::Mix { a, b, mix, add } => {
                if *add {
                    id = if rng.next_f32() < 0.5 { *a } else { *b };
                    weight *= 2.0;
                } else {
                    let t = scene.network.eval_f(*mix, ctx, &scene.textures).clamp(0.0, 1.0);
                    id = if rng.next_f32() < t { *b } else { *a };
                }
            }
        }
    }
    (Resolved::Standard(match &scene.materials[0] {
        Material::Standard(s) => s,
        _ => unreachable!("material 0 is the default standard surface"),
    }), weight)
}

fn bent_normal(scene: &Scene, m: &NormalMod, ctx: &ShadeCtx, n: Vec3) -> Vec3 {
    let net = &scene.network;
    let tex = &scene.textures;
    match *m {
        NormalMod::None => n,
        NormalMod::Bump { height, depth } => {
            if depth == 0.0 {
                return n;
            }
            let step = (ctx.footprint * 0.5).clamp(2e-4, 5e-3);
            let h0 = net.eval_f(height, ctx, tex);
            let mut cu = *ctx;
            cu.uv += Vec2::new(step, 0.0);
            cu.p += ctx.dpdu * step;
            let mut cv = *ctx;
            cv.uv += Vec2::new(0.0, step);
            cv.p += ctx.dpdv * step;
            let dhdu = (net.eval_f(height, &cu, tex) - h0) / step * depth;
            let dhdv = (net.eval_f(height, &cv, tex) - h0) / step * depth;
            // The displaced surface's tangents, crossed.
            let pu = ctx.dpdu + n * dhdu;
            let pv = ctx.dpdv + n * dhdv;
            let mut nn = pu.cross(pv).normalize_or_zero();
            if nn.dot(n) < 0.0 {
                nn = -nn;
            }
            if nn.length_squared() < 0.5 {
                n
            } else {
                nn
            }
        }
        NormalMod::Map { map, strength, flip_r, flip_g, swap, tangent, signed } => {
            let c = net.eval(map, ctx, tex);
            let mut t = if signed { c } else { c * 2.0 - Vec3::ONE };
            if flip_r {
                t.x = -t.x;
            }
            if flip_g {
                t.y = -t.y;
            }
            if swap {
                t = Vec3::new(t.y, t.x, t.z);
            }
            t = Vec3::new(t.x * strength, t.y * strength, t.z.max(1e-3));
            if !tangent {
                let nn = t.normalize_or_zero();
                return if nn.length_squared() < 0.5 { n } else { nn };
            }
            // The mesh's smooth tangent when it has one, else the triangle's own uv direction.
            let smooth = ctx.tangent.truncate();
            let along = if smooth.length_squared() > 0.5 { smooth } else { ctx.dpdu };
            let tu = (along - n * n.dot(along)).normalize_or_zero();
            if tu.length_squared() < 0.5 {
                return n;
            }
            let mut b = n.cross(tu);
            if smooth.length_squared() > 0.5 {
                // The shading normal was turned round when the ray hit the back.
                let side = if ctx.front { 1.0 } else { -1.0 };
                b *= ctx.tangent.w * side;
            } else if b.dot(ctx.dpdv) < 0.0 {
                b = -b;
            }
            let mut nn = (tu * t.x + b * t.y + n * t.z).normalize_or_zero();
            if nn.length_squared() < 0.5 {
                return n;
            }
            // Keep the bent normal on the viewer's side, so the surface doesn't go black at grazing angles.
            if nn.dot(ctx.wo) < 0.0 {
                nn = (nn - ctx.wo * (nn.dot(ctx.wo) - 1e-3)).normalize();
            }
            nn
        }
    }
}

pub(crate) fn surface_tangent(n: Vec3, dpdu: Vec3) -> Vec3 {
    let tangent = (dpdu - n * n.dot(dpdu)).normalize_or_zero();
    if tangent.length_squared() < 0.5 { crate::math::Frame::from_n(n).t } else { tangent }
}

/// The standard surface's parameters at a point.
pub fn params(scene: &Scene, s: &Standard, ctx: &ShadeCtx, ao: f32) -> Params {
    let net = &scene.network;
    let tex = &scene.textures;
    let mut c = *ctx;
    // An occlusion or curvature node reads its result from here, computed by the integrator.
    c.footprint = ctx.footprint;
    let traced = |i: Input| -> Option<Vec3> {
        let n = net.traced(i)?;
        if let crate::shader::Node::Traced { white, black, .. } = &net.nodes[n as usize] {
            let (w, b) = (net.eval(*white, &c, tex), net.eval(*black, &c, tex));
            return Some(b.lerp(w, ao));
        }
        None
    };
    let last = std::cell::Cell::new(None);
    let v = |i: Input| match i {
        Input::Const(x) => x,
        _ => traced(i).unwrap_or_else(|| net.eval_shared(i, &c, tex, &last)),
    };
    let f = |i: Input| match i {
        Input::Const(x) => x.x,
        _ => v(i).x,
    };
    let n = bent_normal(scene, &s.normal, ctx, ctx.n);
    let coat = f(s.coat);
    let coat_n = if coat > 0.0 { bent_normal(scene, &s.coat_normal, ctx, ctx.n) } else { n };
    Params {
        base: f(s.base),
        base_color: v(s.base_color).max(Vec3::ZERO),
        diffuse_roughness: f(s.diffuse_roughness),
        metalness: f(s.metalness),
        specular: f(s.specular),
        specular_color: v(s.specular_color).max(Vec3::ZERO),
        specular_roughness: f(s.specular_roughness).clamp(0.0, 1.0),
        specular_ior: f(s.specular_ior),
        specular_anisotropy: f(s.specular_anisotropy).clamp(0.0, 1.0),
        specular_rotation: f(s.specular_rotation),
        transmission: f(s.transmission),
        transmission_color: v(s.transmission_color).max(Vec3::ZERO),
        transmission_depth: f(s.transmission_depth),
        transmission_scatter: v(s.transmission_scatter).max(Vec3::ZERO),
        transmission_scatter_anisotropy: f(s.transmission_scatter_anisotropy),
        transmission_extra_roughness: f(s.transmission_extra_roughness),
        subsurface: if scene.options.ignore_sss { 0.0 } else { f(s.subsurface) },
        subsurface_color: v(s.subsurface_color).max(Vec3::ZERO),
        subsurface_radius: v(s.subsurface_radius).max(Vec3::splat(1e-4)),
        subsurface_scale: f(s.subsurface_scale),
        subsurface_anisotropy: f(s.subsurface_anisotropy),
        sheen: f(s.sheen),
        sheen_color: v(s.sheen_color).max(Vec3::ZERO),
        sheen_roughness: f(s.sheen_roughness),
        coat,
        coat_color: v(s.coat_color).max(Vec3::ZERO),
        coat_roughness: f(s.coat_roughness).clamp(0.0, 1.0),
        coat_anisotropy: f(s.coat_anisotropy),
        coat_rotation: f(s.coat_rotation),
        coat_ior: f(s.coat_ior),
        coat_affect_color: f(s.coat_affect_color),
        coat_affect_roughness: f(s.coat_affect_roughness),
        thin_film_thickness: f(s.thin_film_thickness),
        thin_film_ior: f(s.thin_film_ior),
        emission: v(s.emission_color).max(Vec3::ZERO) * f(s.emission),
        ambient: match s.ambient {
            Input::Const(x) if x.max_element() <= 0.0 => Vec3::ZERO,
            i => v(i).max(Vec3::ZERO),
        },
        opacity: v(s.opacity).clamp(Vec3::ZERO, Vec3::ONE),
        thin_walled: s.thin_walled,
        dielectric_priority: s.dielectric_priority,
        internal_reflections: s.internal_reflections,
        exit_to_background: s.exit_to_background,
        indirect_diffuse: s.indirect_diffuse,
        indirect_specular: s.indirect_specular,
        n,
        coat_n,
        tangent: surface_tangent(n, ctx.dpdu),
    }
}

/// aiStandardHair's inputs at a point, and the light it gives off.
pub fn hair_params(scene: &Scene, h: &crate::shader::HairInputs, ctx: &ShadeCtx) -> (crate::hair::HairParams, Vec3) {
    let net = &scene.network;
    let tex = &scene.textures;
    let v = |i: Input| net.eval(i, ctx, tex);
    let f = |i: Input| net.eval_f(i, ctx, tex);
    let p = crate::hair::HairParams {
        melanin: f(h.melanin),
        melanin_redness: f(h.melanin_redness),
        base_color: (v(h.base_color) * f(h.base)).clamp(Vec3::ZERO, Vec3::ONE),
        roughness: f(h.roughness),
        roughness_azimuthal: f(h.roughness_azimuthal),
        ior: f(h.ior),
        shift: f(h.shift),
        specular_tint: v(h.specular_tint).max(Vec3::ZERO),
        specular2_tint: v(h.specular2_tint).max(Vec3::ZERO),
        transmission_tint: v(h.transmission_tint).max(Vec3::ZERO),
    };
    (p, v(h.emission_color).max(Vec3::ZERO) * f(h.emission))
}

/// Opacity of the material already resolved at this point. No second material resolution and no extra random draw.
pub fn opacity(scene: &Scene, mat: &Resolved, ctx: &ShadeCtx) -> Vec3 {
    match mat {
        Resolved::Standard(s) => match s.opacity {
            Input::Const(o) => o,
            i => scene.network.eval(i, ctx, &scene.textures).clamp(Vec3::ZERO, Vec3::ONE),
        },
        Resolved::Flat { opacity, .. } => *opacity,
        Resolved::ShadowMatte { .. } => Vec3::ZERO,
    }
}

/// One immutable render job owns this table. Rebuild it from the final materials for every
/// render, including interactive restarts, without changing the public scene or its file format.
pub(crate) type Constants = [Option<Box<Constant>>];

pub(crate) struct Constant {
    pub p: Params,
    pub lobes: crate::bsdf::StaticLobes,
}

pub(crate) fn constant(scene: &Scene, material: &Material) -> Option<Box<Constant>> {
    let Material::Standard(s) = material else { return None };
    if s.hair.is_some() || !matches!(s.normal, NormalMod::None) || !matches!(s.coat_normal, NormalMod::None) {
        return None;
    }
    if ![
        s.base, s.base_color, s.diffuse_roughness, s.metalness, s.specular,
        s.specular_color, s.specular_roughness, s.specular_ior, s.specular_anisotropy, s.specular_rotation,
        s.transmission, s.transmission_color, s.transmission_depth, s.transmission_scatter, s.transmission_scatter_anisotropy,
        s.transmission_extra_roughness, s.subsurface, s.subsurface_color, s.subsurface_radius, s.subsurface_scale,
        s.subsurface_anisotropy, s.sheen, s.sheen_color, s.sheen_roughness, s.coat,
        s.coat_color, s.coat_roughness, s.coat_anisotropy, s.coat_rotation, s.coat_ior,
        s.coat_affect_color, s.coat_affect_roughness, s.thin_film_thickness, s.thin_film_ior, s.emission,
        s.emission_color, s.ambient, s.opacity,
    ].iter().all(|i| matches!(i, Input::Const(_))) {
        return None;
    }
    let ctx = ShadeCtx::default();
    let p = params(scene, s, &ctx, 1.0);
    Some(Box::new(Constant { p, lobes: crate::bsdf::StaticLobes::new(&p) }))
}

#[inline]
pub(crate) fn surface<'a>(scene: &'a Scene, constants: &Constants, sp: &SurfacePoint, wo: Vec3, footprint: f32, time: f32, rng: &mut Pcg) -> (ShadeCtx, Resolved<'a>, f32, Vec3) {
    // No network reads object space or the instance ID on the constant path.
    if constants.get(sp.shader as usize).is_some_and(Option::is_some) {
        if let Material::Standard(s) = &scene.materials[sp.shader as usize] {
            if let Input::Const(opacity) = s.opacity {
                let ctx = ShadeCtx { n: sp.n, ng: sp.ng, dpdu: sp.dpdu, dpdv: sp.dpdv, p: sp.p, p_obj: Vec3::ZERO, uv: sp.uv, tangent: sp.tangent, uv_extra: sp.uv_extra, uv_extra_count: sp.uv_extra_count, footprint, wo, front: sp.front, object_id: 0 };
                return (ctx, Resolved::Standard(s), 1.0, opacity);
            }
        }
    }
    let ctx = ctx_of(scene, sp, wo, footprint, time);
    let (mat, mw) = resolve(scene, sp.shader, &ctx, rng);
    let alpha = opacity(scene, &mat, &ctx);
    (ctx, mat, mw, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Options;
    use crate::shader::Material;

    #[test]
    fn linked_channels_share_a_value_only_at_the_same_point() {
        use crate::shader::{Node, Out};

        let mut scene = Scene::new(Options::default());
        let node = scene.network.add(Node::Checker {
            c1: Input::rgb(0.25, 0.5, 0.75), c2: Input::rgb(0.75, 0.25, 0.5),
            contrast: 1.0, place: Default::default(), uv: None,
        });
        let material = Standard {
            base_color: Input::Link(node, Out::Rgb),
            specular_roughness: Input::Link(node, Out::G),
            ..Default::default()
        };
        for u in [0.1, 0.4] {
            let ctx = ShadeCtx { uv: Vec2::new(u, 0.1), ..Default::default() };
            let p = params(&scene, &material, &ctx, 1.0);
            let color = scene.network.eval(material.base_color, &ctx, &scene.textures);
            assert_eq!(p.base_color, color);
            assert_eq!(p.specular_roughness, color.y);
        }
    }

    #[test]
    fn constant_surface_requires_only_literal_inputs_and_unmodified_normals() {
        use crate::shader::Out;

        let scene = Scene::new(Options::default());
        let eligible = |s| constant(&scene, &Material::Standard(Box::new(s))).is_some();
        assert!(eligible(Standard::default()));
        let link = Input::Link(0, Out::Rgb);
        assert!(!eligible(Standard { opacity: link, ..Default::default() }));
        assert!(!eligible(Standard { coat_affect_roughness: link, ..Default::default() }));
        let bump = NormalMod::Bump { height: Input::c(0.5), depth: 1.0 };
        assert!(!eligible(Standard { normal: bump, ..Default::default() }));
        assert!(!eligible(Standard { coat_normal: bump, ..Default::default() }));
        assert!(constant(&scene, &Material::Mix { a: 0, b: 0, mix: Input::c(0.5), add: false }).is_none());
    }

    #[test]
    fn mix_opacity_uses_the_resolved_side_and_one_draw() {
        let mut scene = Scene::new(Options::default());
        let ca = Vec3::new(0.8, 0.1, 0.1);
        let cb = Vec3::new(0.1, 0.1, 0.8);
        let a = scene.add_material("a", Material::Flat { color: Input::Const(ca), opacity: Input::Const(Vec3::splat(0.2)) });
        let b = scene.add_material("b", Material::Flat { color: Input::Const(cb), opacity: Input::Const(Vec3::splat(0.8)) });
        let mix = scene.add_material("mix", Material::Mix { a, b, mix: Input::c(0.5), add: false });
        scene.prepare();
        let ctx = ShadeCtx::default();
        let mut rng = Pcg::new(7);
        let (mut seen_a, mut seen_b) = (false, false);
        for _ in 0..64 {
            let (mat, _) = resolve(&scene, mix, &ctx, &mut rng);
            let o = opacity(&scene, &mat, &ctx);
            match &mat {
                Resolved::Flat { color, .. } => {
                    if *color == ca {
                        assert_eq!(o, Vec3::splat(0.2));
                        seen_a = true;
                    } else if *color == cb {
                        assert_eq!(o, Vec3::splat(0.8));
                        seen_b = true;
                    } else {
                        panic!("unexpected flat colour {color:?}");
                    }
                }
                _ => panic!("a flat mix resolved to a non-flat material"),
            }
        }
        assert!(seen_a && seen_b, "both sides of the mix should be sampled");

        // A resolve plus its opacity consumes exactly one random draw for the mix.
        let mut one = Pcg::new(99);
        let (mat, _) = resolve(&scene, mix, &ctx, &mut one);
        let _ = opacity(&scene, &mat, &ctx);
        let after_one = one.next_f32();
        let mut two = Pcg::new(99);
        let _ = two.next_f32();
        assert_eq!(after_one, two.next_f32());
    }
}
