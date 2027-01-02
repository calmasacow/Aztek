//! glTF 2.0 import: `.gltf` (JSON, its buffers inside it or in files beside it) and `.glb`.
//!
//! Read: the node hierarchy, triangle meshes with their first UV set, and each material's base colour, metalness and
//! roughness as a standard surface. The file is metres and Y up: lengths come in as centimetres, and into a Z-up scene
//! everything changes basis, so nothing carries a turn the file did not have. Nodes a skin names come in as joints.
//! Not read: skin weights, animation, textures, cameras, lights, morph targets, sparse accessors, lines and points.
//! Features the importer leaves out are logged as warnings, once each and in a fixed order.
//!
//! A file that requires an extension cannot be read here: no extension changes what the importer applies, so its
//! `extensionsRequired` makes the import fail with the extension named.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use aztek_ops::{fail, CmdResult, CommandDef, Commands};
use glam::{DMat4, DQuat, DVec3};
use serde_json::Value;

use crate::import_build::{build, ImpMaterial, ImpMesh, ImpNode};
use crate::session::Session;

/// Metres to centimetres.
const SCALE: f64 = 100.0;

fn unbase64(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// Warnings in the order first raised, without the same one twice.
#[derive(Default)]
struct Notes {
    list: Vec<String>,
    seen: HashSet<String>,
}

impl Notes {
    fn add(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.seen.insert(text.clone()) {
            self.list.push(text);
        }
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn material_name(m: &Value, k: usize) -> String {
    m["name"].as_str().map_or_else(|| format!("material{}", k + 1), str::to_string)
}

fn primitive_mode_name(mode: u64) -> Option<&'static str> {
    match mode {
        0 => Some("POINTS"),
        1 => Some("LINES"),
        2 => Some("LINE_LOOP"),
        3 => Some("LINE_STRIP"),
        4 => Some("TRIANGLES"),
        5 => Some("TRIANGLE_STRIP"),
        6 => Some("TRIANGLE_FAN"),
        _ => None,
    }
}

/// Every extension named in `extensionsUsed` or an `extensions` object, skipping user `extras` data.
fn collect_extensions(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(map) => {
            if let Some(exts) = map.get("extensions").and_then(Value::as_object) {
                for name in exts.keys() {
                    out.insert(name.clone());
                }
            }
            for (key, value) in map {
                if key != "extras" {
                    collect_extensions(value, out);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_extensions(item, out);
            }
        }
        _ => {}
    }
}

struct File {
    doc: Value,
    buffers: Vec<Vec<u8>>,
}

fn load(path: &str) -> Result<File, String> {
    let raw = std::fs::read(path).map_err(|_| format!("can't read {path}"))?;
    let (doc, mut bin): (Value, Option<Vec<u8>>) = if raw.starts_with(b"glTF") {
        let word = |at: usize| raw.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
        let n = word(12).ok_or("the file is cut short")?;
        let json = raw.get(20..20 + n).ok_or("the file is cut short")?;
        let doc = serde_json::from_slice(json).map_err(|e| format!("its JSON does not read: {e}"))?;
        let at = 20 + n;
        let bin = word(at).and_then(|m| raw.get(at + 8..at + 8 + m)).map(<[u8]>::to_vec);
        (doc, bin)
    } else {
        (serde_json::from_slice(&raw).map_err(|e| format!("its JSON does not read: {e}"))?, None)
    };
    let dir = Path::new(path).parent().map(Path::to_path_buf).unwrap_or_default();
    let mut buffers = Vec::new();
    for b in doc["buffers"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        buffers.push(match b["uri"].as_str() {
            Some(uri) if uri.starts_with("data:") => unbase64(uri.split_once(',').map_or("", |x| x.1)),
            Some(uri) => std::fs::read(dir.join(uri)).map_err(|_| format!("its buffer {uri} is not beside it"))?,
            // A .glb's own buffer.
            None => bin.take().unwrap_or_default(),
        });
    }
    Ok(File { doc, buffers })
}

impl File {
    /// An accessor's values as rows of numbers.
    fn rows(&self, accessor: &Value) -> Option<Vec<Vec<f64>>> {
        let a = &self.doc["accessors"][accessor.as_u64()? as usize];
        let view = &self.doc["bufferViews"][a["bufferView"].as_u64()? as usize];
        let buffer = self.buffers.get(view["buffer"].as_u64().unwrap_or(0) as usize)?;
        let width = match a["type"].as_str()? {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => return None,
        };
        let (size, kind) = match a["componentType"].as_u64()? {
            5120 => (1, 0),
            5121 => (1, 1),
            5122 => (2, 2),
            5123 => (2, 3),
            5125 => (4, 4),
            5126 => (4, 5),
            _ => return None,
        };
        let start = (view["byteOffset"].as_u64().unwrap_or(0) + a["byteOffset"].as_u64().unwrap_or(0)) as usize;
        let stride = view["byteStride"].as_u64().map_or(size * width, |s| s as usize);
        let normalized = a["normalized"].as_bool().unwrap_or(false);
        let mut out = Vec::new();
        for i in 0..a["count"].as_u64()? as usize {
            let mut row = Vec::with_capacity(width);
            for k in 0..width {
                let at = start + i * stride + k * size;
                let b = buffer.get(at..at + size)?;
                row.push(match kind {
                    0 => b[0] as i8 as f64 / if normalized { 127.0 } else { 1.0 },
                    1 => b[0] as f64 / if normalized { 255.0 } else { 1.0 },
                    2 => i16::from_le_bytes([b[0], b[1]]) as f64 / if normalized { 32767.0 } else { 1.0 },
                    3 => u16::from_le_bytes([b[0], b[1]]) as f64 / if normalized { 65535.0 } else { 1.0 },
                    4 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                    _ => f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64,
                });
            }
            out.push(row);
        }
        Some(out)
    }
}

/// The file's up axis as the import is told it: Y (the format's), Z, or none for no conversion at all.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileUp {
    Y,
    Z,
    AsIs,
}

pub fn import(s: &mut Session, path: &str) -> CmdResult {
    import_with(s, path, FileUp::Y)
}

pub fn import_with(s: &mut Session, path: &str, file_up: FileUp) -> CmdResult {
    let file = match load(path) {
        Ok(f) => f,
        Err(e) => fail!("importGltf: {e}"),
    };
    let doc = &file.doc;
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let gltf_nodes = list(&doc["nodes"]);

    // No extension changes what this importer applies, so a required one cannot be honoured.
    let required: BTreeSet<String> = list(&doc["extensionsRequired"]).iter().filter_map(Value::as_str).map(str::to_string).collect();
    if !required.is_empty() {
        fail!(
            "importGltf: unsupported required extension{}: {}",
            if required.len() == 1 { "" } else { "s" },
            required.into_iter().collect::<Vec<_>>().join(", ")
        );
    }

    let mut notes = Notes::default();

    // Unsupported extensions, lights, cameras, textures and materials.
    let mut extensions = BTreeSet::new();
    for name in list(&doc["extensionsUsed"]) {
        if let Some(name) = name.as_str() {
            extensions.insert(name.to_string());
        }
    }
    collect_extensions(doc, &mut extensions);
    let root_lights = doc["extensions"]["KHR_lights_punctual"]["lights"].as_array().map_or(0, Vec::len);
    let node_lights = gltf_nodes.iter().filter(|n| n["extensions"]["KHR_lights_punctual"]["light"].is_u64()).count();
    let lights = root_lights.max(node_lights);
    let lights_extension = extensions.contains("KHR_lights_punctual") || doc["extensions"]["KHR_lights_punctual"].is_object();
    if lights > 0 || lights_extension {
        let count = if lights > 0 { format!(": {} left out", plural(lights, "light", "lights")) } else { String::new() };
        notes.add(format!("lights (KHR_lights_punctual) are not read{count}"));
        extensions.remove("KHR_lights_punctual");
    }
    if !extensions.is_empty() {
        notes.add(format!("extensions not read: {}", extensions.into_iter().collect::<Vec<_>>().join(", ")));
    }

    let cameras = list(&doc["cameras"]).len().max(gltf_nodes.iter().filter(|n| n["camera"].is_u64()).count());
    if cameras > 0 {
        notes.add(format!("cameras are not read: {} left out", plural(cameras, "camera", "cameras")));
    }

    let images = list(&doc["images"]).len();
    let textures = list(&doc["textures"]).len();
    let samplers = list(&doc["samplers"]).len();
    if images + textures + samplers > 0 {
        let mut parts = Vec::new();
        if images > 0 {
            parts.push(plural(images, "image", "images"));
        }
        if textures > 0 {
            parts.push(plural(textures, "texture", "textures"));
        }
        if samplers > 0 {
            parts.push(plural(samplers, "sampler", "samplers"));
        }
        notes.add(format!("textures and images are not read: {} left out", parts.join(", ")));
    }

    for (k, m) in list(&doc["materials"]).iter().enumerate() {
        let name = material_name(m, k);
        let pbr = &m["pbrMetallicRoughness"];
        let mut channels = Vec::new();
        for (key, info) in [
            ("baseColorTexture", &pbr["baseColorTexture"]),
            ("metallicRoughnessTexture", &pbr["metallicRoughnessTexture"]),
            ("normalTexture", &m["normalTexture"]),
            ("occlusionTexture", &m["occlusionTexture"]),
            ("emissiveTexture", &m["emissiveTexture"]),
        ] {
            if !info.is_null() {
                channels.push(key);
            }
        }
        if !channels.is_empty() {
            notes.add(format!("material {k} ({name}): texture channels not read: {}", channels.join(", ")));
        }
        if m["alphaMode"].as_str() == Some("MASK") {
            notes.add(format!("material {k} ({name}): alphaMode MASK is not read; imported as opaque"));
        }
        if m["emissiveFactor"].as_array().is_some_and(|a| a.iter().filter_map(Value::as_f64).any(|x| x != 0.0)) {
            notes.add(format!("material {k} ({name}): emissiveFactor is not read"));
        }
    }

    let sparse = list(&doc["accessors"]).iter().filter(|a| !a["sparse"].is_null()).count();
    if sparse > 0 {
        notes.add(format!("sparse accessors are not read: {} with overrides ignored", plural(sparse, "accessor", "accessors")));
    }

    let skins = list(&doc["skins"]).len();
    if skins > 0 {
        notes.add(format!(
            "skin weights are not read: {} left out; the joints came in and the meshes are unbound",
            plural(skins, "skin", "skins")
        ));
    }
    let animations = list(&doc["animations"]).len();
    if animations > 0 {
        notes.add(format!("animation is not read: {} left out", plural(animations, "animation", "animations")));
    }

    // Primitive modes, missing positions, morph targets and attributes the importer does not carry.
    let mut unsupported_attributes = BTreeSet::new();
    for (mi, mesh) in list(&doc["meshes"]).iter().enumerate() {
        let primitives = list(&mesh["primitives"]);
        let mut targets = 0usize;
        for (pi, p) in primitives.iter().enumerate() {
            targets = targets.max(list(&p["targets"]).len());
            let mode = p["mode"].as_u64().unwrap_or(4);
            if mode != 4 {
                let label = primitive_mode_name(mode).map_or_else(|| format!("mode {mode}"), |name| format!("mode {mode} ({name})"));
                notes.add(format!("mesh {mi} primitive {pi}: {label} is not triangles, left out"));
                continue;
            }
            if p["attributes"]["POSITION"].as_u64().is_none() {
                notes.add(format!("mesh {mi} primitive {pi}: no POSITION attribute, left out"));
            }
            if let Some(attrs) = p["attributes"].as_object() {
                for name in attrs.keys() {
                    if name != "POSITION" && name != "TEXCOORD_0" {
                        unsupported_attributes.insert(name.clone());
                    }
                }
            }
        }
        let morph = targets.max(list(&mesh["weights"]).len());
        if morph > 0 {
            notes.add(format!("mesh {mi}: morph targets are not read: {} left out", plural(morph, "target", "targets")));
        }
    }
    if !unsupported_attributes.is_empty() {
        notes.add(format!("vertex attributes not read: {}", unsupported_attributes.into_iter().collect::<Vec<_>>().join(", ")));
    }

    // The file's axes to the scene's: a quarter turn about X one way or the other, or nothing when they agree or the
    // file is to come in as it is.
    let basis = match (file_up, crate::world::up_z()) {
        (FileUp::Y, true) => DMat4::from_rotation_x(std::f64::consts::FRAC_PI_2),
        (FileUp::Z, false) => DMat4::from_rotation_x(-std::f64::consts::FRAC_PI_2),
        _ => DMat4::IDENTITY,
    };
    let to_scene = |m: DMat4| {
        let mut out = basis * m * basis.inverse();
        out.w_axis = (out.w_axis.truncate() * SCALE).extend(1.0);
        out
    };
    let materials: Vec<ImpMaterial> = list(&doc["materials"])
        .iter()
        .enumerate()
        .map(|(k, m)| {
            let pbr = &m["pbrMetallicRoughness"];
            let c: Vec<f64> = list(&pbr["baseColorFactor"]).iter().filter_map(Value::as_f64).collect();
            ImpMaterial {
                name: material_name(m, k),
                color: if c.len() >= 3 { [c[0], c[1], c[2]] } else { [1.0, 1.0, 1.0] },
                shiny: true,
                pbr: Some((pbr["metallicFactor"].as_f64().unwrap_or(1.0), pbr["roughnessFactor"].as_f64().unwrap_or(1.0))),
                transparency: if m["alphaMode"].as_str() == Some("BLEND") { 1.0 - c.get(3).copied().unwrap_or(1.0) } else { 0.0 },
                ..Default::default()
            }
        })
        .collect();
    let mesh_of = |index: usize, notes: &mut Notes| -> Option<ImpMesh> {
        let mut out = ImpMesh::default();
        let mut uv: Vec<[f32; 2]> = Vec::new();
        let mut any_uv = false;
        for (pi, p) in list(&doc["meshes"][index]["primitives"]).iter().enumerate() {
            if p["mode"].as_u64().unwrap_or(4) != 4 {
                continue;
            }
            let positions = match file.rows(&p["attributes"]["POSITION"]) {
                Some(rows) => rows,
                None => {
                    if p["attributes"]["POSITION"].as_u64().is_some() {
                        notes.add(format!("mesh {index} primitive {pi}: POSITION accessor could not be read, left out"));
                    }
                    continue;
                }
            };
            let base = out.points.len() as u32;
            out.points.extend(positions.iter().map(|r| basis.transform_point3(DVec3::new(r[0], r[1], r[2])) * SCALE));
            let coords = file.rows(&p["attributes"]["TEXCOORD_0"]);
            let indices: Vec<u32> = if p.get("indices").is_some_and(|v| !v.is_null()) {
                match file.rows(&p["indices"]) {
                    Some(rows) => rows.iter().map(|r| r[0] as u32).collect(),
                    None => {
                        notes.add(format!("mesh {index} primitive {pi}: indices could not be read, so the points were used in order"));
                        (0..positions.len() as u32).collect()
                    }
                }
            } else {
                (0..positions.len() as u32).collect()
            };
            let material = p["material"].as_u64().map_or(usize::MAX, |m| m as usize);
            for tri in indices.chunks_exact(3) {
                out.sizes.push(3);
                out.face_material.push(material);
                for &i in tri {
                    out.indices.push(base + i);
                    // V runs down from the top in the file.
                    let st = coords.as_ref().and_then(|c| c.get(i as usize)).map(|r| [r[0] as f32, 1.0 - r[1] as f32]);
                    any_uv |= st.is_some();
                    uv.push(st.unwrap_or([0.0, 0.0]));
                }
            }
        }
        if any_uv {
            out.uvs.push(("map1".to_string(), uv));
        }
        (!out.sizes.is_empty()).then_some(out)
    };
    let mut parent: Vec<Option<usize>> = vec![None; gltf_nodes.len()];
    for (k, n) in gltf_nodes.iter().enumerate() {
        for c in list(&n["children"]) {
            if let Some(slot) = c.as_u64().and_then(|c| parent.get_mut(c as usize)) {
                *slot = Some(k);
            }
        }
    }
    let mut joints = vec![false; gltf_nodes.len()];
    for skin in list(&doc["skins"]) {
        for j in list(&skin["joints"]) {
            if let Some(slot) = j.as_u64().and_then(|j| joints.get_mut(j as usize)) {
                *slot = true;
            }
        }
    }
    let mut nodes = Vec::new();
    for (k, n) in gltf_nodes.iter().enumerate() {
        let nums = |v: &Value| -> Vec<f64> { list(v).iter().filter_map(Value::as_f64).collect() };
        let m = nums(&n["matrix"]);
        let matrix = if m.len() == 16 {
            DMat4::from_cols_array(&m.try_into().unwrap())
        } else {
            let (t, r, sc) = (nums(&n["translation"]), nums(&n["rotation"]), nums(&n["scale"]));
            DMat4::from_scale_rotation_translation(
                if sc.len() == 3 { DVec3::new(sc[0], sc[1], sc[2]) } else { DVec3::ONE },
                if r.len() == 4 { DQuat::from_xyzw(r[0], r[1], r[2], r[3]).normalize() } else { DQuat::IDENTITY },
                if t.len() == 3 { DVec3::new(t[0], t[1], t[2]) } else { DVec3::ZERO },
            )
        };
        nodes.push(ImpNode {
            name: n["name"].as_str().map_or_else(|| format!("node{}", k + 1), str::to_string),
            parent: parent[k],
            joint: joints[k],
            matrix: to_scene(matrix),
            mesh: n["mesh"].as_u64().and_then(|m| mesh_of(m as usize, &mut notes)),
            parts: None,
            existing: None,
        });
    }
    if nodes.is_empty() {
        fail!("importGltf: the file has no nodes");
    }
    s.graph.open_chunk("Import glTF");
    let made = build(s, nodes, materials);
    s.graph.close_chunk();
    let made = made?;
    for n in notes.list {
        log::warn!("importGltf: {n}");
    }
    Ok(made)
}

/// The command the glTF plug-in brings for reading.
pub const COMMANDS: &[&str] = &["importGltf"];

pub fn register(c: &mut Commands<Session>) {
    c.register(
        CommandDef::<Session>::new(
            "importGltf",
            "Import a glTF 2.0 file (.gltf or .glb): its node hierarchy, triangle meshes with their first UV set, and \
             materials as standard surfaces. Lengths come in as centimetres and the file's Y up becomes the scene's up \
             axis (-upAxis says otherwise). Skin weights, animation, textures, cameras and lights are not read. Returns the top nodes made.",
            |s, a| {
                let Some(path) = a.pos_str(0).map(str::to_string) else { fail!("importGltf: path required") };
                let up = match a.get("upAxis").and_then(serde_json::Value::as_str).unwrap_or("y").to_ascii_lowercase().as_str() {
                    "y" => FileUp::Y,
                    "z" => FileUp::Z,
                    "none" | "asis" => FileUp::AsIs,
                    _ => fail!("importGltf: -upAxis is y, z or none"),
                };
                import_with(s, &path, up)
            },
        )
        .positional("path")
        .flag(aztek_ops::FlagDef::new("upAxis", "up", aztek_ops::ArgType::String, serde_json::Value::Null, "The file's up axis: y (the format's, the default), z, or none to bring it in with no conversion.")),
    );
}
