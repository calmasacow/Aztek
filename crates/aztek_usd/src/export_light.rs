//! Lights written as UsdLux prims: the type each Harold light becomes, its inputs, and with `haroldUsd` the reference
//! renderer's API schemas. The mirror of the importer's `read_light`.

use aztek_scene::graph::Graph;
use aztek_scene::plug::{NodeId, NO_NODE};
use aztek_scene::session::Session;
use glam::DVec3;
use openusd::vt::Value;

use crate::export::{Item, Opts, Tracks};
use crate::out::Out;
use crate::util::*;

/// The UsdLux prim type a light node is written as, and the reference renderer's API schema for it. None for the
/// lights not written yet (ambient, volume, mesh and photometric).
pub fn light_prim(g: &mut Graph, shape: NodeId) -> Option<(&'static str, &'static str)> {
    let ty = g.node(shape)?.ty().name.clone();
    Some(match ty.as_str() {
        "directionalLight" => ("DistantLight", "ArnoldDistantLightAPI"),
        "pointLight" => ("SphereLight", "ArnoldPointLightAPI"),
        "spotLight" => ("SphereLight", "ArnoldSpotLightAPI"),
        "areaLight" => ("RectLight", "ArnoldQuadLightAPI"),
        "aiAreaLight" => match get_f64(g, shape, "aiTranslator").unwrap_or(0.0) as i32 {
            1 => ("DiskLight", "ArnoldDiskLightAPI"),
            2 => ("CylinderLight", "ArnoldCylinderLightAPI"),
            _ => ("RectLight", "ArnoldQuadLightAPI"),
        },
        "aiSkyDomeLight" => ("DomeLight", "ArnoldSkydomeLightAPI"),
        _ => return None,
    })
}

/// A light's UsdLux inputs, the mirror of the importer's `read_light`: colour, intensity, exposure, normalize, diffuse and
/// specular, then the size. The reference's area lights are a unit shape two across, sized by their transform's scale; here
/// the size goes into width, height, radius or length and the scale is left at one, so no reader has to guess whether a
/// scale resizes a light.
pub fn sample_light(s: &mut Session, o: &Opts, it: &Item, time: Option<f64>, t: &mut Tracks) {
    let g = &mut s.graph;
    let sh = it.shape;
    let Some((ty, _)) = light_prim(g, sh) else { return };
    let node_ty = g.node(sh).map(|n| n.ty().name.clone()).unwrap_or_default();
    let p = it.shape_path.clone();
    let f = |v: f64| Value::Float(v as f32);
    let col = get_v3(g, sh, "color").unwrap_or(DVec3::ONE);
    t.put(&p, "inputs:color", "color3f", time, Value::Vec3f(v3f(col)));
    t.put(&p, "inputs:intensity", "float", time, f(get_f64(g, sh, "intensity").unwrap_or(1.0)));
    t.put(&p, "inputs:exposure", "float", time, f(get_f64(g, sh, "aiExposure").unwrap_or(0.0)));
    // Harold's area lights normalize by default, UsdLux's don't, so the value is always written.
    let normalize = get_f64(g, sh, "aiNormalize").or_else(|| get_f64(g, sh, "normalize")).map_or(true, |v| v != 0.0);
    t.put(&p, "inputs:normalize", "bool", time, Value::Bool(normalize));
    if let Some(v) = get_f64(g, sh, "aiDiffuse") {
        t.put(&p, "inputs:diffuse", "float", time, f(v));
    }
    if let Some(v) = get_f64(g, sh, "aiSpecular") {
        t.put(&p, "inputs:specular", "float", time, f(v));
    }
    // A transform of its own with the one light under it keeps its scale on the transform's prim: the size is only
    // taken from it when the two are one prim and the root isn't written as a world matrix.
    let bake = it.xform != NO_NODE && !(o.worldspace && it.is_root);
    let scale = if bake { get_v3(g, it.xform, "scale") } else { None }.unwrap_or(DVec3::ONE).abs();
    let mut baked = false;
    match ty {
        "RectLight" => {
            t.put(&p, "inputs:width", "float", time, f(2.0 * scale.x));
            t.put(&p, "inputs:height", "float", time, f(2.0 * scale.y));
            baked = bake;
        }
        "DiskLight" => {
            t.put(&p, "inputs:radius", "float", time, f(scale.x));
            baked = bake;
        }
        "CylinderLight" => {
            t.put(&p, "inputs:radius", "float", time, f(scale.x));
            t.put(&p, "inputs:length", "float", time, f(2.0 * scale.y));
            baked = bake;
            // USD's cylinder runs along X and the reference's along Y: the importer turns it a quarter about Z.
            let names: Vec<String> = t.map.get(&it.path).map(|l| l.iter().map(|(n, _)| n.clone()).collect()).unwrap_or_default();
            for n in names.into_iter().filter(|n| n.starts_with("xformOp:rotate") && !n.ends_with(":rotateAxis")) {
                if let Some(mut tr) = t.take(&it.path, &n) {
                    let turn = |v: &mut Value| {
                        if let Value::Vec3f(r) = v {
                            r.z -= 90.0;
                        }
                    };
                    tr.track.default.iter_mut().for_each(turn);
                    tr.track.samples.iter_mut().for_each(|(_, v)| turn(v));
                    let ty = tr.ty.clone();
                    *t.slot(&it.path, &n, &ty) = tr;
                }
            }
        }
        "SphereLight" => {
            t.put(&p, "inputs:radius", "float", time, f(get_f64(g, sh, "aiRadius").unwrap_or(0.0)));
            if node_ty == "spotLight" {
                // The reference's cone is the whole angle and its penumbra an angle too; USD's is the half angle and a
                // softness from 0 to 1 of it.
                let half = get_f64(g, sh, "coneAngle").unwrap_or(40_f64.to_radians()).to_degrees() * 0.5;
                let pen = get_f64(g, sh, "penumbraAngle").unwrap_or(0.0).to_degrees();
                t.put(&p, "inputs:shaping:cone:angle", "float", time, f(half));
                t.put(&p, "inputs:shaping:cone:softness", "float", time, f((pen / half.max(1e-6)).clamp(0.0, 1.0)));
            }
        }
        "DistantLight" => {
            t.put(&p, "inputs:angle", "float", time, f(get_f64(g, sh, "aiAngle").unwrap_or(0.0)));
        }
        _ => {}
    }
    if baked {
        // The scale the size took: the transform's scale is back to one.
        if t.take(&it.path, "xformOp:scale").is_some() {
            let one = Value::Vec3f(v3f(DVec3::ONE));
            t.put(&it.path, "xformOp:scale", "float3", time, one);
        }
    }
}

/// The API schemas a light prim takes: ShapingAPI for a spot light's cone, and with `haroldUsd` the reference
/// renderer's own for its type.
pub fn write_light_apis(s: &mut Session, o: &Opts, it: &Item, out: &mut Out) -> Result<(), String> {
    let Some((_, api)) = light_prim(&mut s.graph, it.shape) else { return Ok(()) };
    let spot = s.graph.node(it.shape).is_some_and(|n| n.ty().name == "spotLight");
    if spot {
        out.apply_api(&it.shape_path, "ShapingAPI")?;
    }
    if o.harold_usd {
        out.apply_api(&it.shape_path, api)?;
    }
    Ok(())
}
