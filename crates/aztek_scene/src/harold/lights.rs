//! Lights into Harold's: the reference's six and the four ai lights, with their exposure, samples, radius, shadows and weights.
//! The reference's decay rate is not used: light falls off with the square of distance, as in the reference's renderer, unless aiDecayType asks for
//! none.

use std::sync::Arc;

use aztek_render::geom::vis;
use aztek_render::lights::{SpotGate, Ies, Light, Shape};
use aztek_render::math::Frame;
use aztek_render::scene::Scene;
use aztek_render::shader::{Input, Material, Standard};
use aztek_render::texture::{ColorSpace, TextureKey};
use glam::{Mat4, Vec3};

use super::materials::MatBuilder;
use super::network::{get_b, get_f, get_s, get_v};
use crate::graph::Graph;
use crate::plug::NodeId;
use crate::transform::DagNode;

fn world(g: &Graph, id: NodeId) -> Mat4 {
    g.node(id).map(|n| n.data().matrix(DagNode::WORLD_MATRIX).as_mat4()).unwrap_or(Mat4::IDENTITY)
}

/// The shader feeding the dome colour: an image, or a physical sky.
/// The visible light portals: each a quad two units across in its transform's XY, light going through along -Z.
fn portal_quads(g: &mut crate::graph::Graph) -> Vec<aztek_render::lights::PortalQuad> {
    let ids: Vec<NodeId> = g.nodes().into_iter().filter(|&id| g.node(id).is_some_and(|n| n.ty().name == crate::lights::PORTAL)).collect();
    let mut out = Vec::new();
    for id in ids {
        if !super::visible(g, id) {
            continue;
        }
        let w = world(g, id);
        let corner = w.transform_point3(Vec3::new(-1.0, -1.0, 0.0));
        let u = w.transform_point3(Vec3::new(1.0, -1.0, 0.0)) - corner;
        let v = w.transform_point3(Vec3::new(-1.0, 1.0, 0.0)) - corner;
        let n = w.transform_vector3(-Vec3::Z).normalize_or_zero();
        if u.cross(v).length_squared() > 0.0 && n != Vec3::ZERO {
            out.push(aztek_render::lights::PortalQuad { corner, u, v, n });
        }
    }
    out
}

/// The aiPhysicalSky giving a sky dome its colour, if one does.
fn sky_node(g: &crate::graph::Graph, dome: NodeId) -> Option<NodeId> {
    let p = super::network::attr(g, dome, "color")?;
    let n = g.source(&p)?.node;
    (g.node(n)?.ty().name == "aiPhysicalSky").then_some(n)
}

fn dome_source(
    mb: &mut MatBuilder,
    id: NodeId,
) -> (
    Option<TextureKey>,
    Option<Arc<aztek_render::physical_sky::PhysicalSky>>,
    Option<aztek_render::physical_sky::PhysicalSkyParams>,
) {
    let Some(p) = super::network::attr(mb.nb.g, id, "color") else { return (None, None, None) };
    let Some(src) = mb.nb.g.source(&p) else { return (None, None, None) };
    let n = src.node;
    let Some(ty) = mb.nb.g.node(n).map(|node| node.ty().name.clone()) else { return (None, None, None) };
    match ty.as_str() {
        "file" | "aiImage" => {
            let attr = if ty == "file" { "fileTextureName" } else { "filename" };
            let written = get_s(mb.nb.g, n, attr);
            let Some(resolved) = crate::shading::resolve_texture_for_graph(mb.nb.g, &written, mb.nb.scene_path.as_deref(), mb.nb.project.as_deref()) else {
                mb.nb.warn(format!("sky dome texture {written} could not be resolved"));
                return (None, None, None);
            };
            let space = ColorSpace::parse(&get_s(mb.nb.g, n, "colorSpace"));
            (Some(TextureKey { path: resolved.display().to_string(), space }), None, None)
        }
        "aiPhysicalSky" => {
            let (sky, params, warning) = {
                let g = &mut *mb.nb.g;
                let node_name = g.node(n).map(|x| x.name().to_string()).unwrap_or_default();
                let elevation_deg = get_f(g, n, "elevation", 45.0).clamp(0.0, 180.0) as f32;
                // The reference renderer's 0..180 degree parameter mirrors the sun position around zenith.
                // Hosek-Wilkie's RGB data set accepts a solar elevation in 0..90 degrees.
                let model_elevation = elevation_deg.min(180.0 - elevation_deg).to_radians();
                let azimuth = (get_f(g, n, "azimuth", 90.0) as f32).to_radians();
                // As the reference's renderer places it (measured): azimuth 0 towards +X, 90 towards +Z.
                let altitude = elevation_deg.min(180.0 - elevation_deg).to_radians();
                let sun_direction = Vec3::new(azimuth.cos() * altitude.cos(), altitude.sin(), azimuth.sin() * altitude.cos());
                let params = aztek_render::physical_sky::PhysicalSkyParams {
                    elevation: model_elevation,
                    turbidity: get_f(g, n, "turbidity", 3.0).clamp(1.0, 10.0) as f32,
                    ground_albedo: get_v(g, n, "groundAlbedo", Vec3::splat(0.1)),
                    sun_direction,
                    intensity: get_f(g, n, "intensity", 1.0).max(0.0) as f32,
                    tint: get_v(g, n, "skyTint", Vec3::ONE),
                    enabled: get_b(g, n, "enableSky", true),
                };
                match aztek_render::physical_sky::PhysicalSky::new(params) {
                    Ok(sky) => (Some(Arc::new(sky)), Some(params), None),
                    Err(err) => (None, None, Some(format!("{node_name}: aiPhysicalSky parameters are invalid: {err}"))),
                }
            };
            if let Some(warning) = warning {
                mb.nb.warn(warning);
            }
            (None, sky, params)
        }
        _ => {
            mb.nb.warn(format!("sky dome colour from {ty}: only file, aiImage and aiPhysicalSky are supported"));
            (None, None, None)
        }
    }
}

pub fn translate(mb: &mut MatBuilder, scene: &mut Scene, warnings: &mut Vec<String>) -> Vec<(Light, NodeId)> {
    let mut out = Vec::new();
    let physical = mb.nb.g.find(super::settings::OPTIONS).ok().flatten().is_some_and(|o| get_b(mb.nb.g, o, "physicalLights", true));
    let shapes = crate::lights::all_shapes(mb.nb.g);
    let portals = portal_quads(mb.nb.g);
    for shape in shapes {
        if !super::visible(mb.nb.g, shape) {
            continue;
        }
        let g = &mut *mb.nb.g;
        let Some(ty) = g.node(shape).map(|n| n.ty().name.clone()) else { continue };
        let name = g.node(shape).map(|n| n.name().to_string()).unwrap_or_default();
        let w = world(g, shape);
        let pos = w.transform_point3(Vec3::ZERO);
        let fwd = w.transform_vector3(-Vec3::Z).normalize_or_zero();
        let exposure = get_f(g, shape, "aiExposure", 0.0) as f32;
        let intensity = get_f(g, shape, "intensity", 1.0) as f32;
        let temperature = crate::lights::temperature_color(g, shape).map(|c| c.as_vec3());
        let color = temperature.unwrap_or_else(|| get_v(g, shape, "color", Vec3::ONE)) * intensity * 2f32.powf(exposure);
        let radius = get_f(g, shape, "aiRadius", 0.0) as f32;
        let normalize = get_b(g, shape, "aiNormalize", true) && get_b(g, shape, "normalize", true);
        // The reference's six lights light in physical units by default, as the reference's renderer lights them
        // (measured against it within 1% for directional, point, spot and area lights). With physicalLights off they
        // light as the viewport does instead.
        if !physical && !ty.starts_with("ai") {
            if let Some(sl) = crate::lights::scene_light(g, shape) {
                let angle = get_f(g, shape, "aiAngle", 0.0) as f32;
                let mut l = viewport_light(&sl, &name, radius, angle, exposure);
                let (decay, diffuse, specular) = (l.decay, l.diffuse, l.specular);
                fill_common(g, shape, &mut l, scene);
                l.decay = decay;
                l.diffuse = diffuse * get_f(g, shape, "aiDiffuse", 1.0) as f32;
                l.specular = specular * get_f(g, shape, "aiSpecular", 1.0) as f32;
                out.push((l, shape));
                continue;
            }
        }
        let shape_of = match ty.as_str() {
            "pointLight" => Shape::Point { pos, radius },
            "spotLight" => {
                let cone = get_f(g, shape, "coneAngle", 40_f64.to_radians()) as f32 * 0.5;
                let pen = get_f(g, shape, "penumbraAngle", 0.0) as f32;
                let (outer, inner) = if pen >= 0.0 { (cone + pen, cone) } else { (cone, (cone + pen).max(0.0)) };
                Shape::Spot {
                    pos,
                    radius,
                    frame: Frame::from_nt(fwd, w.transform_vector3(Vec3::X).normalize_or_zero()),
                    cos_outer: outer.min(3.1).cos(),
                    cos_inner: inner.cos(),
                    dropoff: get_f(g, shape, "dropoff", 0.0) as f32,
                    gate: SpotGate {
                        aspect: get_f(g, shape, "aiAspectRatio", 1.0) as f32,
                        roundness: get_f(g, shape, "aiRoundness", 1.0) as f32,
                        lens_radius: get_f(g, shape, "aiLensRadius", 0.0).max(0.0) as f32,
                        smooth: true,
                    },
                }
            }
            "directionalLight" => {
                let angle = get_f(g, shape, "aiAngle", 0.0).to_radians() as f32;
                Shape::Distant { dir: -fwd, cos_half: (angle * 0.5).cos() }
            }
            "ambientLight" => Shape::Ambient { pos, shade: get_f(g, shape, "ambientShade", 0.45) as f32 },
            "volumeLight" => {
                let Some(sl) = crate::lights::scene_light(g, shape) else { continue };
                Shape::Volume { pos, to_unit: w.inverse(), shape: sl.volume_shape, mode: sl.volume_dir, ambient: sl.volume_ambient, axis: fwd }
            }
            "areaLight" | "aiAreaLight" => {
                let kind = if ty == "aiAreaLight" { get_f(g, shape, "aiTranslator", 0.0) as i64 } else { 0 };
                match kind {
                    1 => {
                        let s = w.to_scale_rotation_translation().0;
                        Shape::Disk { center: pos, frame: Frame::from_nt(fwd, w.transform_vector3(Vec3::X).normalize_or_zero()), radius: s.x.abs().max(s.y.abs()), two_sided: false }
                    }
                    2 => {
                        let a = w.transform_point3(Vec3::new(0.0, -1.0, 0.0));
                        let b = w.transform_point3(Vec3::new(0.0, 1.0, 0.0));
                        let s = w.to_scale_rotation_translation().0;
                        Shape::Cylinder { a, b, radius: s.x.abs().max(s.z.abs()) }
                    }
                    _ => {
                        let corner = w.transform_point3(Vec3::new(-1.0, -1.0, 0.0));
                        let u = w.transform_point3(Vec3::new(1.0, -1.0, 0.0)) - corner;
                        let v = w.transform_point3(Vec3::new(-1.0, 1.0, 0.0)) - corner;
                        Shape::Quad { corner, u, v, n: fwd, two_sided: false, spread: get_f(g, shape, "aiSpread", 1.0) as f32 }
                    }
                }
            }
            "aiSkyDomeLight" => {
                let (key, physical_sky, physical_sky_params) = if temperature.is_some() { (None, None, None) } else { dome_source(mb, shape) };
                let g = &mut *mb.nb.g;
                let format = aztek_render::lights::DomeFormat::from_index(get_f(g, shape, "format", 2.0) as i64);
                let image = key.as_ref().and_then(|k| scene.textures.image(&k.path, k.space)).map(|i| aztek_render::lights::dome_to_latlong(&i, format));
                // The dome turns with its transform; the physical sky is evaluated in this local frame.
                let (_, r, _) = w.to_scale_rotation_translation();
                let dome_color = if image.is_some() || physical_sky.is_some() {
                    Vec3::ONE * intensity * 2f32.powf(exposure)
                } else {
                    color
                };
                let mut l = Light::new(
                    &name,
                    Shape::Dome {
                        to_local: Mat4::from_quat(r.inverse()),
                        image,
                        dist: None,
                        physical_sky,
                        physical_sky_params,
                        source: key,
                    },
                    dome_color,
                );
                fill_common(g, shape, &mut l, scene);
                l.camera = get_f(g, shape, "camera", 1.0) as f32;
                l.transmission = get_f(g, shape, "transmission", 1.0) as f32;
                // The scene's light portals, for the dome's portal mode (interior only unless the file says).
                let mode = get_f(g, shape, "portalMode", 1.0).clamp(0.0, 2.0) as u8;
                if mode > 0 && !portals.is_empty() {
                    l.portals = Some(Arc::new(aztek_render::lights::Portals::new(mode, portals.clone())));
                }
                // The physical sky's sun: a distant light of the sky's elevation and size beside the dome, lit and
                // seen as the dome is. Its irradiance is the reference renderer's (measured), times the sun's tint,
                // the sky's intensity and the dome's own.
                let sun = match (&l.shape, sky_node(g, shape)) {
                    (Shape::Dome { physical_sky: Some(sky), physical_sky_params: Some(params), .. }, Some(n)) if get_b(g, n, "enableSun", true) => {
                        let size = (get_f(g, n, "sunSize", aztek_render::physical_sky::SUN_SIZE as f64) as f32).clamp(1e-3, 180.0);
                        let tint = get_v(g, n, "sunTint", Vec3::ONE).max(Vec3::ZERO);
                        let color = sky.sun_irradiance(params.elevation, params.turbidity) * tint * params.intensity * dome_color;
                        let dir = (r * params.sun_direction).normalize_or_zero();
                        let mut s = Light::new(&format!("{name}_sun"), Shape::Distant { dir, cos_half: (size.to_radians() * 0.5).cos() }, color);
                        s.samples = l.samples;
                        s.cast_shadows = l.cast_shadows;
                        s.shadow_color = l.shadow_color;
                        s.shadow_density = l.shadow_density;
                        s.diffuse = l.diffuse;
                        s.specular = l.specular;
                        s.sss = l.sss;
                        s.transmission = l.transmission;
                        s.volume = l.volume;
                        s.max_bounces = l.max_bounces;
                        s.group = l.group;
                        s.camera = l.camera;
                        // Part of the sky: it comes in by the same portals.
                        s.portals = l.portals.clone();
                        (color.max_element() > 0.0).then_some(s)
                    }
                    _ => None,
                };
                out.push((l, shape));
                if let Some(s) = sun {
                    out.push((s, shape));
                }
                continue;
            }
            "aiPhotometricLight" => {
                let file = get_s(g, shape, "aiFilename");
                let ies = std::fs::read_to_string(&file).ok().and_then(|t| Ies::parse(&t)).map(Arc::new);
                if ies.is_none() {
                    warnings.push(format!("{name}: IES profile {file} not read"));
                }
                let mut l = Light::new(&name, Shape::Spot { pos, radius, frame: Frame::from_n(fwd), cos_outer: -1.0, cos_inner: -1.0, dropoff: 0.0, gate: SpotGate::default() }, color);
                l.ies = ies;
                fill_common(g, shape, &mut l, scene);
                out.push((l, shape));
                continue;
            }
            "aiMeshLight" => {
                // The mesh it lights from: what feeds inMesh, found among the instances by name.
                let src = super::network::attr(g, shape, "inMesh").and_then(|p| g.source(&p)).map(|s| s.node);
                let Some(src) = src else {
                    warnings.push(format!("{name}: mesh light with no mesh"));
                    continue;
                };
                let path = g.path(src);
                let Some(inst) = scene.geo.instances.iter().position(|i| i.name == path) else { continue };
                // The mesh glows with the light's colour; normalised, spread over its surface as an area light's is.
                let area = match aztek_render::lights::mesh_light_shape(&scene.geo, inst as u32, None) {
                    Shape::Mesh { area, .. } if normalize => area.max(1e-6),
                    _ => 1.0,
                };
                let mut st = Standard { base: Input::c(0.0), specular: Input::c(0.0), emission: Input::c(1.0), emission_color: Input::Const(color / area), ..Default::default() };
                st.thin_walled = false;
                // Through the builder: the scene's own lists are out while it is translated, and replaced after.
                let m = mb.push(&format!("{name}_emission"), Material::Standard(Box::new(st)));
                let g = &mut *mb.nb.g;
                let i = &mut scene.geo.instances[inst];
                i.shaders = vec![m; i.shaders.len().max(1)];
                if !get_b(g, shape, "lightVisible", false) {
                    i.visibility &= !vis::CAMERA;
                }
                let mut l = Light::new(&name, Shape::Mesh { inst: inst as u32, tris: Vec::new(), cdf: Vec::new(), area: 0.0 }, Vec3::ONE);
                fill_common(g, shape, &mut l, scene);
                out.push((l, shape));
                continue;
            }
            _ => continue,
        };
        let area = match &shape_of {
            Shape::Quad { u, v, .. } => u.cross(*v).length(),
            Shape::Disk { radius, .. } => std::f32::consts::PI * radius * radius,
            Shape::Cylinder { a, b, radius } => std::f32::consts::TAU * radius * (*b - *a).length(),
            _ => 1.0,
        };
        // `color` holds the exposure already (aiExposure, short name ai_exposure): normalised, spread over the area.
        let c = if matches!(shape_of, Shape::Quad { .. } | Shape::Disk { .. } | Shape::Cylinder { .. }) && normalize { color / area.max(1e-6) } else { color };
        let mut l = Light::new(&name, shape_of, c);
        fill_common(g, shape, &mut l, scene);
        // Seen by the camera: aiCamera, as the reference names it on its area and point lights, off by default.
        if matches!(ty.as_str(), "areaLight" | "aiAreaLight" | "pointLight") {
            l.camera = get_f(g, shape, "aiCamera", 0.0) as f32;
            if ty == "aiAreaLight" {
                l.camera = l.camera.max(get_f(g, shape, "camera", 0.0) as f32);
            }
        }
        out.push((l, shape));
    }
    // Gobo slides: their files found as the materials' are.
    for (l, _) in &mut out {
        for f in &mut l.filters {
            if let aztek_render::lights::LightFilter::Gobo(gobo) = f {
                if let Some(key) = &mut gobo.source {
                    match crate::shading::resolve_texture(&key.path, mb.nb.scene_path.as_deref(), mb.nb.project.as_deref()) {
                        Some(p) => key.path = p.display().to_string(),
                        None => {
                            warnings.push(format!("gobo texture {} could not be resolved", key.path));
                            gobo.source = None;
                        }
                    }
                }
            }
        }
    }
    out
}

/// One of the reference's lights as the viewport lights it. The viewport's matte surface takes colour times light times
/// the cosine, where the renderer's divides by pi: so the light's colour here is pi times the viewport's. Lights with a
/// surface are sized so that, far off, they light as the viewport's single point of them does.
pub fn viewport_light(sl: &crate::lights::SceneLight, name: &str, radius: f32, angle_deg: f32, exposure: f32) -> Light {
    use crate::lights::Kind;
    let w = sl.world.as_mat4();
    let pos = w.transform_point3(Vec3::ZERO);
    let axis = w.transform_vector3(-Vec3::Z).normalize_or_zero();
    let c = Vec3::from_array(sl.color) * std::f32::consts::PI * 2f32.powf(exposure);
    let shape = match sl.kind {
        Kind::Ambient => Shape::Ambient { pos, shade: sl.ambient_shade as f32 },
        Kind::Directional => Shape::Distant { dir: -axis, cos_half: (angle_deg.to_radians() * 0.5).cos() },
        Kind::Point => Shape::Point { pos, radius },
        Kind::Spot => {
            let (outer, inner) = crate::lights::spot_cones(sl);
            Shape::Spot { pos, radius, frame: Frame::from_n(axis), cos_outer: outer as f32, cos_inner: inner as f32, dropoff: sl.dropoff as f32, gate: SpotGate::default() }
        }
        Kind::Area => {
            let corner = w.transform_point3(Vec3::new(-1.0, -1.0, 0.0));
            let u = w.transform_point3(Vec3::new(1.0, -1.0, 0.0)) - corner;
            let v = w.transform_point3(Vec3::new(-1.0, 1.0, 0.0)) - corner;
            let area = u.cross(v).length().max(1e-9);
            // The viewport's light is pi c from the nearest point; spread over the area, times the half sides when
            // the light isn't normalised.
            let k = if sl.by_area { u.length() * v.length() * 0.25 } else { 1.0 };
            let mut l = Light::new(name, Shape::Quad { corner, u, v, n: axis, two_sided: false, spread: 1.0 }, c * k / area);
            l.decay = sl.decay as f32;
            l.diffuse = sl.diffuse as i32 as f32;
            l.specular = sl.specular as i32 as f32;
            return l;
        }
        Kind::Volume => Shape::Volume { pos, to_unit: w.inverse(), shape: sl.volume_shape, mode: sl.volume_dir, ambient: sl.volume_ambient, axis },
    };
    let mut l = Light::new(name, shape, c);
    // Decay: point and spot lights by their rate; directional, ambient and volume lights don't fall off.
    l.decay = if matches!(sl.kind, Kind::Point | Kind::Spot) { sl.decay as f32 } else { 0.0 };
    // The all-round part of ambient and volume lights is taken whatever emitDiffuse says, as the viewport does.
    l.diffuse = if sl.diffuse || matches!(sl.kind, Kind::Ambient) { 1.0 } else { 0.0 };
    l.specular = sl.specular as i32 as f32;
    l
}

fn fill_common(g: &mut Graph, shape: NodeId, l: &mut Light, scene: &mut Scene) {
    // aiSamples, which files name by its short name ai_samples.
    l.samples = get_f(g, shape, "aiSamples", 1.0).max(0.0) as u32;
    l.cast_shadows = get_b(g, shape, "aiCastShadows", true);
    l.cast_volumetric_shadows = get_b(g, shape, "aiCastVolumetricShadows", true);
    l.volume_samples = get_f(g, shape, "aiVolumeSamples", 2.0).max(0.0) as u32;
    l.shadow_color = get_v(g, shape, "shadowColor", Vec3::ZERO);
    l.shadow_density = get_f(g, shape, "aiShadowDensity", 1.0) as f32;
    let emit_d = get_b(g, shape, "emitDiffuse", true);
    let emit_s = get_b(g, shape, "emitSpecular", true);
    l.diffuse = get_f(g, shape, "aiDiffuse", 1.0) as f32 * if emit_d { 1.0 } else { 0.0 };
    l.specular = get_f(g, shape, "aiSpecular", 1.0) as f32 * if emit_s { 1.0 } else { 0.0 };
    l.sss = get_f(g, shape, "aiSss", 1.0) as f32;
    // Seen through glass: as the reference's renderer, off by default on the lights the reference gives the setting
    // (point, area and volume lights); the others, which it doesn't give it, always are.
    let ty = g.node(shape).map(|n| n.ty().name.clone()).unwrap_or_default();
    l.transmission = if matches!(ty.as_str(), "pointLight" | "areaLight" | "aiAreaLight" | "volumeLight") { get_f(g, shape, "aiTransmission", 0.0) as f32 } else { 1.0 };
    l.volume = get_f(g, shape, "aiVolume", 1.0) as f32;
    l.max_bounces = get_f(g, shape, "aiMaxBounces", 999.0).max(0.0) as u32;
    l.decay = if get_f(g, shape, "aiDecayType", 1.0) as i64 == 0 { 0.0 } else { 2.0 };
    let group = get_s(g, shape, "aiAov");
    l.group = scene.group_index(&group);
    l.filters = filters(g, shape, &ty);
}

/// The nodes a light's aiFilters connects, in the order of its elements.
pub fn filter_nodes(g: &Graph, shape: NodeId) -> Vec<NodeId> {
    let Some(p) = super::network::attr(g, shape, "aiFilters") else { return Vec::new() };
    g.existing_elements(&p).into_iter().filter_map(|k| g.source(&crate::plug::PlugRef::element(shape, p.attr, k))).map(|s| s.node).collect()
}

/// A light's filters, those its type takes: decays and blockers.
fn filters(g: &mut Graph, shape: NodeId, ty: &str) -> Vec<aztek_render::lights::LightFilter> {
    use aztek_render::lights::{Barndoor, BlockerShape, ConeFrame, Gobo, LightFilter};
    let takes = crate::harold_nodes::light_filter_types(ty);
    let mut out = Vec::new();
    // A spot light's cone for its gobo and barn doors: its own axes, out to the cone's outer edge (cone angle plus
    // penumbra; measured with no penumbra).
    let cone = {
        let m = world(g, shape);
        let half = get_f(g, shape, "coneAngle", 40_f64.to_radians()) as f32 * 0.5 + (get_f(g, shape, "penumbraAngle", 0.0) as f32).max(0.0);
        ConeFrame {
            right: m.x_axis.truncate().normalize_or_zero(),
            up: m.y_axis.truncate().normalize_or_zero(),
            fwd: -m.z_axis.truncate().normalize_or_zero(),
            tan_half: half.min(1.55).tan(),
        }
    };
    for f in filter_nodes(g, shape) {
        let fty = g.node(f).map(|n| n.ty().name.clone()).unwrap_or_default();
        if !takes.contains(&fty.as_str()) {
            continue;
        }
        let span = |g: &mut Graph, on: &str, a: &str, b: &str| get_b(g, f, on, false).then(|| (get_f(g, f, a, 0.0) as f32, get_f(g, f, b, 0.0) as f32));
        match fty.as_str() {
            "aiLightDecay" => {
                let near = span(g, "useNearAtten", "nearStart", "nearEnd");
                let far = span(g, "useFarAtten", "farStart", "farEnd");
                if near.is_some() || far.is_some() {
                    out.push(LightFilter::Decay { near, far });
                }
            }
            "aiGobo" => {
                // The slide: a file texture's image (its path resolved with the rest of the lights), or its colour.
                let src = super::network::attr(g, f, "slidemap").and_then(|p| g.source(&p)).map(|s| s.node);
                let file = src.filter(|&n| g.node(n).is_some_and(|x| x.ty().name == "file"));
                let source = file.map(|n| aztek_render::texture::TextureKey { path: get_s(g, n, "fileTextureName"), space: aztek_render::texture::ColorSpace::parse(&get_s(g, n, "colorSpace")) });
                let default_color = file.map_or(Vec3::splat(0.5), |n| get_v(g, n, "defaultColor", Vec3::splat(0.5)));
                let rotate = super::network::attr(g, f, "rotate")
                    .and_then(|p| g.value(&crate::plug::PlugRef::element(f, p.attr, 0)).ok())
                    .and_then(|v| v.scalar())
                    .unwrap_or(0.0) as f32;
                let offset = get_v(g, f, "offset", Vec3::ZERO);
                out.push(LightFilter::Gobo(Box::new(Gobo {
                    frame: cone,
                    color: get_v(g, f, "slidemap", Vec3::ONE),
                    source,
                    image: None,
                    default_color,
                    rotate,
                    offset: glam::Vec2::new(offset.x, offset.y),
                    scale: glam::Vec2::new(get_f(g, f, "sscale", 1.0) as f32, get_f(g, f, "tscale", 1.0) as f32),
                    density: get_f(g, f, "density", 0.0) as f32,
                    mode: get_f(g, f, "filterMode", 0.0).clamp(0.0, 4.0) as u8,
                    wrap: [get_f(g, f, "swrap", 2.0).clamp(0.0, 4.0) as u8, get_f(g, f, "twrap", 2.0).clamp(0.0, 4.0) as u8],
                })));
            }
            "aiBarndoor" => {
                let flap = |g: &mut Graph, side: &str, a: &str, b: &str, da: f64, db: f64| {
                    (
                        get_f(g, f, &format!("barndoor{side}{a}"), da) as f32,
                        get_f(g, f, &format!("barndoor{side}{b}"), db) as f32,
                        get_f(g, f, &format!("barndoor{side}Edge"), 0.0) as f32,
                    )
                };
                out.push(LightFilter::Barndoor(Barndoor {
                    frame: cone,
                    top: flap(g, "Top", "Left", "Right", 0.0, 0.0),
                    right: flap(g, "Right", "Top", "Bottom", 1.0, 1.0),
                    bottom: flap(g, "Bottom", "Left", "Right", 1.0, 1.0),
                    left: flap(g, "Left", "Top", "Bottom", 0.0, 0.0),
                }));
            }
            "aiLightBlocker" => {
                let m = world(g, f);
                if m.determinant().abs() < 1e-12 {
                    continue;
                }
                let shape = match get_f(g, f, "geometryType", 0.0) as i64 {
                    1 => BlockerShape::Sphere,
                    2 => BlockerShape::Plane,
                    3 => BlockerShape::Cylinder,
                    _ => BlockerShape::Box,
                };
                out.push(LightFilter::Blocker {
                    shape,
                    to_local: m.inverse(),
                    density: get_f(g, f, "density", 0.0) as f32,
                    roundness: get_f(g, f, "roundness", 0.0) as f32,
                    width_edge: get_f(g, f, "widthEdge", 0.0) as f32,
                    height_edge: get_f(g, f, "heightEdge", 0.0) as f32,
                    ramp: get_f(g, f, "ramp", 0.0) as f32,
                    ramp_axis: get_f(g, f, "rampAxis", 0.0).clamp(0.0, 2.0) as u8,
                });
            }
            _ => {}
        }
    }
    out
}

/// Surfaces that glow are lights too: each instance with an emitting material gets a mesh light over the triangles of
/// that material, so they are sampled directly rather than found by chance.
pub fn emissive(scene: &mut Scene) {
    let emits = |m: &Material| match m {
        Material::Standard(s) => !matches!(s.emission, Input::Const(v) if v.x <= 0.0) && !matches!(s.emission_color, Input::Const(v) if v.max_element() <= 0.0),
        _ => false,
    };
    let mut add = Vec::new();
    for (ii, inst) in scene.geo.instances.iter().enumerate() {
        if inst.light.is_some() || scene.lights.iter().any(|l| matches!(l.shape, Shape::Mesh { inst: i, .. } if i as usize == ii)) {
            continue;
        }
        let mesh = &scene.geo.meshes[inst.mesh as usize];
        let glowing: Vec<usize> = inst.shaders.iter().enumerate().filter(|(_, &m)| scene.materials.get(m as usize).is_some_and(emits)).map(|(k, _)| k).collect();
        if glowing.is_empty() {
            continue;
        }
        let tris: Vec<u32> = (0..mesh.tris.len() as u32).filter(|&t| glowing.contains(&(mesh.tri_shader[t as usize] as usize))).collect();
        if tris.is_empty() {
            continue;
        }
        add.push(Light::new(&format!("{}_glow", inst.name), Shape::Mesh { inst: ii as u32, tris, cdf: Vec::new(), area: 0.0 }, Vec3::ONE));
    }
    scene.lights.extend(add);
}
