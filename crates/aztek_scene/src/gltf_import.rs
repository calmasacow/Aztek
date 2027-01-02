//! glTF 2.0 import: `.gltf` (JSON, its buffers inside it or in files beside it) and `.glb`.
//!
//! Read: the node hierarchy, triangle, triangle strip and triangle fan meshes with `POSITION`, `NORMAL`, `TANGENT`,
//! `COLOR_0` and every `TEXCOORD_n` set, and each material's base colour, metalness and roughness as a standard
//! surface. Core accessors with `byteStride`, normalized integer components and sparse overrides are decoded, keeping
//! each corner's index mapping, normals, tangents, colours and UV sets. The file is metres and Y up: lengths come in as
//! centimetres, and into a Z-up scene everything changes basis, so nothing carries a turn the file did not have. Nodes
//! a skin names come in as joints. Not read: skin weights, animation, textures, cameras, lights, morph targets,
//! `KHR_mesh_quantization`, point and line primitives. Features the importer leaves out are logged as warnings, once
//! each and in a fixed order.
//!
//! A file that requires an extension cannot be read here: no extension changes what the importer applies, so its
//! `extensionsRequired` makes the import fail with the extension named.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use aztek_ops::{fail, CmdResult, CommandDef, Commands};
use glam::{DMat4, DQuat, DVec3};
use serde_json::Value;

use crate::import_build::{build, Hardness, ImpMaterial, ImpMesh, ImpNode};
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

fn texcoord_index(name: &str) -> Option<u64> {
    let suffix = name.strip_prefix("TEXCOORD_")?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse().ok()
}

fn supported_attribute(name: &str) -> bool {
    matches!(name, "POSITION" | "NORMAL" | "TANGENT" | "COLOR_0") || texcoord_index(name).is_some()
}

fn accessor_rows(file: &File, p: &Value, name: &str, count: usize, min_width: usize, notes: &mut Notes, mesh: usize, primitive: usize) -> Option<Vec<Vec<f64>>> {
    let accessor = &p["attributes"][name];
    if accessor.is_null() {
        return None;
    }
    let rows = match file.rows(accessor) {
        Some(rows) => rows,
        None => {
            notes.add(format!("mesh {mesh} primitive {primitive}: {name} accessor could not be read, left out"));
            return None;
        }
    };
    if rows.len() != count {
        notes.add(format!(
            "mesh {mesh} primitive {primitive}: {name} accessor has {} values, not {count}; left out",
            rows.len()
        ));
        return None;
    }
    if rows.iter().any(|r| r.len() < min_width) {
        notes.add(format!("mesh {mesh} primitive {primitive}: {name} accessor could not be read, left out"));
        return None;
    }
    Some(rows)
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

#[derive(Clone, Copy, Debug)]
struct Component {
    size: usize,
    kind: u8,
}

fn component_type(ty: u64) -> Option<Component> {
    Some(match ty {
        5120 => Component { size: 1, kind: 0 },
        5121 => Component { size: 1, kind: 1 },
        5122 => Component { size: 2, kind: 2 },
        5123 => Component { size: 2, kind: 3 },
        5125 => Component { size: 4, kind: 4 },
        5126 => Component { size: 4, kind: 5 },
        _ => return None,
    })
}

fn align4(n: usize) -> usize {
    (n + 3) & !3
}

#[derive(Clone, Copy)]
struct Layout {
    width: usize,
    /// Columns of a matrix, 0 for a scalar or vector.
    cols: usize,
    /// Components in one matrix column.
    rows: usize,
    col_stride: usize,
    elem_size: usize,
}

impl Layout {
    fn of(ty: &str, size: usize) -> Option<Layout> {
        let vector = |width: usize| Layout { width, cols: 0, rows: 0, col_stride: 0, elem_size: size * width };
        let matrix = |cols: usize, rows: usize| {
            let col_stride = align4(rows * size);
            Layout { width: cols * rows, cols, rows, col_stride, elem_size: cols * col_stride }
        };
        Some(match ty {
            "SCALAR" => vector(1),
            "VEC2" => vector(2),
            "VEC3" => vector(3),
            "VEC4" => vector(4),
            "MAT2" => matrix(2, 2),
            "MAT3" => matrix(3, 3),
            "MAT4" => matrix(4, 4),
            _ => return None,
        })
    }

    fn at(&self, k: usize, size: usize) -> usize {
        if self.cols == 0 {
            k * size
        } else {
            (k / self.rows) * self.col_stride + (k % self.rows) * size
        }
    }
}

fn raw_component(bytes: &[u8], comp: Component) -> Option<f64> {
    Some(match comp.kind {
        0 => bytes.first().copied()? as i8 as f64,
        1 => bytes.first().copied()? as f64,
        2 => i16::from_le_bytes(bytes.get(..2)?.try_into().ok()?) as f64,
        3 => u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?) as f64,
        4 => u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64,
        _ => f32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as f64,
    })
}

fn decode_component(bytes: &[u8], comp: Component, normalized: bool) -> Option<f64> {
    let v = raw_component(bytes, comp)?;
    if !normalized {
        return Some(v);
    }
    Some(match comp.kind {
        0 => (v / 127.0).max(-1.0),
        1 => v / 255.0,
        2 => (v / 32767.0).max(-1.0),
        3 => v / 65535.0,
        4 => v / 4294967295.0,
        _ => v,
    })
}

fn read_u32(bytes: &[u8], offset: usize, comp: Component) -> Option<u32> {
    let end = offset.checked_add(comp.size)?;
    let b = bytes.get(offset..end)?;
    Some(match comp.kind {
        1 => b[0] as u32,
        3 => u16::from_le_bytes([b[0], b[1]]) as u32,
        4 => u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        _ => return None,
    })
}

impl File {
    fn read_row(&self, buffer: &[u8], start: usize, comp: Component, normalized: bool, layout: Layout) -> Option<Vec<f64>> {
        let mut row = Vec::with_capacity(layout.width);
        for k in 0..layout.width {
            let at = start.checked_add(layout.at(k, comp.size))?;
            let end = at.checked_add(comp.size)?;
            let b = buffer.get(at..end)?;
            row.push(decode_component(b, comp, normalized)?);
        }
        Some(row)
    }

    fn sparse(&self, rows: &mut [Vec<f64>], sparse: &Value, comp: Component, normalized: bool, layout: Layout) -> Option<()> {
        let count = sparse["count"].as_u64()? as usize;
        if count > rows.len() {
            return None;
        }
        let indices = &sparse["indices"];
        let idx_view = self.doc["bufferViews"].get(indices["bufferView"].as_u64()? as usize)?;
        let idx_buffer = self.buffers.get(idx_view["buffer"].as_u64().unwrap_or(0) as usize)?;
        let idx_comp = component_type(indices["componentType"].as_u64()?)?;
        if !matches!(idx_comp.kind, 1 | 3 | 4) {
            return None;
        }
        let idx_base = idx_view["byteOffset"].as_u64().unwrap_or(0).checked_add(indices["byteOffset"].as_u64().unwrap_or(0))? as usize;
        let idx_stride = idx_view["byteStride"].as_u64().map_or(idx_comp.size, |s| s as usize);
        let values = &sparse["values"];
        let val_view = self.doc["bufferViews"].get(values["bufferView"].as_u64()? as usize)?;
        let val_buffer = self.buffers.get(val_view["buffer"].as_u64().unwrap_or(0) as usize)?;
        let val_base = val_view["byteOffset"].as_u64().unwrap_or(0).checked_add(values["byteOffset"].as_u64().unwrap_or(0))? as usize;
        let val_stride = val_view["byteStride"].as_u64().map_or(layout.elem_size, |s| s as usize);
        if val_stride < layout.elem_size {
            return None;
        }
        for k in 0..count {
            let idx_at = idx_base.checked_add(k.checked_mul(idx_stride)?)?;
            let target = read_u32(idx_buffer, idx_at, idx_comp)? as usize;
            if target >= rows.len() {
                return None;
            }
            let val_at = val_base.checked_add(k.checked_mul(val_stride)?)?;
            rows[target] = self.read_row(val_buffer, val_at, comp, normalized, layout)?;
        }
        Some(())
    }

    /// An accessor's values as rows of numbers, with byteStride, normalized integer components and sparse overrides.
    fn rows(&self, accessor: &Value) -> Option<Vec<Vec<f64>>> {
        let a = self.doc["accessors"].get(accessor.as_u64()? as usize)?;
        let count = a["count"].as_u64()? as usize;
        let comp = component_type(a["componentType"].as_u64()?)?;
        let layout = Layout::of(a["type"].as_str()?, comp.size)?;
        let normalized = a["normalized"].as_bool().unwrap_or(false);
        let mut out = match a.get("bufferView").and_then(Value::as_u64) {
            Some(view_index) => {
                let view = self.doc["bufferViews"].get(view_index as usize)?;
                let buffer = self.buffers.get(view["buffer"].as_u64().unwrap_or(0) as usize)?;
                let start = view["byteOffset"].as_u64().unwrap_or(0).checked_add(a["byteOffset"].as_u64().unwrap_or(0))? as usize;
                let stride = view["byteStride"].as_u64().map_or(layout.elem_size, |s| s as usize);
                if stride < layout.elem_size {
                    return None;
                }
                let mut rows = Vec::with_capacity(count);
                for i in 0..count {
                    let at = start.checked_add(i.checked_mul(stride)?)?;
                    rows.push(self.read_row(buffer, at, comp, normalized, layout)?);
                }
                rows
            }
            None => vec![vec![0.0; layout.width]; count],
        };
        if let Some(sparse) = a.get("sparse").filter(|v| !v.is_null()) {
            self.sparse(&mut out, sparse, comp, normalized, layout)?;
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
            if !matches!(mode, 4 | 5 | 6) {
                let label = primitive_mode_name(mode).map_or_else(|| format!("mode {mode}"), |name| format!("mode {mode} ({name})"));
                notes.add(format!("mesh {mi} primitive {pi}: {label} is not triangles, left out"));
                continue;
            }
            if p["attributes"]["POSITION"].as_u64().is_none() {
                notes.add(format!("mesh {mi} primitive {pi}: no POSITION attribute, left out"));
            }
            if let Some(attrs) = p["attributes"].as_object() {
                for name in attrs.keys() {
                    if !supported_attribute(name) {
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
        let primitives = list(&doc["meshes"][index]["primitives"]);
        let mut out = ImpMesh::default();
        let mut all_uv_indices = BTreeSet::new();
        for p in &primitives {
            if !matches!(p["mode"].as_u64().unwrap_or(4), 4 | 5 | 6) {
                continue;
            }
            if let Some(attrs) = p["attributes"].as_object() {
                for name in attrs.keys() {
                    if let Some(n) = texcoord_index(name) {
                        all_uv_indices.insert(n);
                    }
                }
            }
        }
        let mut uv_sets: BTreeMap<u64, Vec<[f32; 2]>> = all_uv_indices.iter().map(|&n| (n, Vec::new())).collect();
        let mut present_uvs = BTreeSet::new();
        let mut normals: Vec<[f32; 3]> = Vec::new();
        let mut tangents: Vec<[f32; 4]> = Vec::new();
        let mut colors: Vec<[f32; 4]> = Vec::new();
        let (mut any_normals, mut any_tangents, mut any_colors) = (false, false, false);
        for (pi, p) in primitives.iter().enumerate() {
            let mode = p["mode"].as_u64().unwrap_or(4);
            if !matches!(mode, 4 | 5 | 6) {
                continue;
            }
            let pos_attr = &p["attributes"]["POSITION"];
            let positions = match file.rows(pos_attr) {
                Some(rows) if rows.iter().all(|r| r.len() >= 3) => rows,
                _ => {
                    if pos_attr.as_u64().is_some() {
                        notes.add(format!("mesh {index} primitive {pi}: POSITION accessor could not be read, left out"));
                    }
                    continue;
                }
            };
            let count = positions.len();
            let base = out.points.len() as u32;
            out.points.extend(positions.iter().map(|r| basis.transform_point3(DVec3::new(r[0], r[1], r[2])) * SCALE));
            let normal_rows = accessor_rows(&file, p, "NORMAL", count, 3, notes, index, pi);
            let tangent_rows = accessor_rows(&file, p, "TANGENT", count, 4, notes, index, pi);
            let color_rows = accessor_rows(&file, p, "COLOR_0", count, 3, notes, index, pi);
            let mut prim_uvs: BTreeMap<u64, Vec<[f32; 2]>> = BTreeMap::new();
            let mut tex_names: Vec<(u64, String)> = p["attributes"]
                .as_object()
                .map(|attrs| attrs.keys().filter_map(|name| texcoord_index(name).map(|n| (n, name.clone()))).collect())
                .unwrap_or_default();
            tex_names.sort();
            for (n, name) in tex_names {
                if let Some(rows) = accessor_rows(&file, p, &name, count, 2, notes, index, pi) {
                    prim_uvs.insert(n, rows.iter().map(|r| [r[0] as f32, 1.0 - r[1] as f32]).collect());
                    present_uvs.insert(n);
                }
            }
            let raw: Vec<u32> = if p.get("indices").is_some_and(|v| !v.is_null()) {
                match file.rows(&p["indices"]) {
                    Some(rows) => rows.iter().map(|r| r.first().copied().unwrap_or(0.0).max(0.0) as u32).collect(),
                    None => {
                        notes.add(format!("mesh {index} primitive {pi}: indices could not be read, so the points were used in order"));
                        (0..count as u32).collect()
                    }
                }
            } else {
                (0..count as u32).collect()
            };
            let mut tris: Vec<[u32; 3]> = Vec::new();
            match mode {
                4 => {
                    for tri in raw.chunks_exact(3) {
                        tris.push([tri[0], tri[1], tri[2]]);
                    }
                }
                5 => {
                    for k in 0..raw.len().saturating_sub(2) {
                        // Strip triangles alternate winding so each faces the same way.
                        tris.push(if k % 2 == 0 { [raw[k], raw[k + 1], raw[k + 2]] } else { [raw[k + 1], raw[k], raw[k + 2]] });
                    }
                }
                6 => {
                    for k in 1..raw.len().saturating_sub(1) {
                        tris.push([raw[0], raw[k], raw[k + 1]]);
                    }
                }
                _ => {}
            }
            let material = p["material"].as_u64().map_or(usize::MAX, |m| m as usize);
            for tri in tris {
                out.sizes.push(3);
                out.face_material.push(material);
                for &i in &tri {
                    out.indices.push(base + i);
                    let at = i as usize;
                    let n = normal_rows.as_ref().and_then(|rows| rows.get(at)).map(|r| {
                        let v = basis.transform_vector3(DVec3::new(r[0], r[1], r[2]));
                        [v.x as f32, v.y as f32, v.z as f32]
                    });
                    any_normals |= n.is_some();
                    normals.push(n.unwrap_or([0.0, 0.0, 1.0]));
                    let t = tangent_rows.as_ref().and_then(|rows| rows.get(at)).map(|r| {
                        let v = basis.transform_vector3(DVec3::new(r[0], r[1], r[2]));
                        [v.x as f32, v.y as f32, v.z as f32, r[3] as f32]
                    });
                    any_tangents |= t.is_some();
                    tangents.push(t.unwrap_or([1.0, 0.0, 0.0, 1.0]));
                    let c = color_rows.as_ref().and_then(|rows| rows.get(at)).map(|r| {
                        [r[0] as f32, r[1] as f32, r[2] as f32, r.get(3).copied().unwrap_or(1.0) as f32]
                    });
                    any_colors |= c.is_some();
                    colors.push(c.unwrap_or([1.0; 4]));
                    for (n, dst) in uv_sets.iter_mut() {
                        let st = prim_uvs.get(n).and_then(|v| v.get(at)).copied().unwrap_or([0.0, 0.0]);
                        dst.push(st);
                    }
                }
            }
        }
        if any_normals {
            out.normals = Some(normals);
            out.keep_normals = true;
            out.hardness = Some(Hardness::FromNormals);
        }
        if any_tangents {
            out.tangents = Some(tangents);
        }
        if any_colors {
            out.colors.push((String::new(), colors));
        }
        for (n, values) in uv_sets {
            if present_uvs.contains(&n) && !values.is_empty() {
                out.uvs.push((String::new(), values));
            }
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
            "Import a glTF 2.0 file (.gltf or .glb): its node hierarchy, triangle, triangle strip and triangle fan \
             meshes with POSITION, NORMAL, TANGENT, COLOR_0 and every TEXCOORD set, and materials as standard surfaces. \
             Core accessors with byteStride, normalized integer components and sparse overrides are read; point and \
             line primitives are reported and left out. Lengths come in as centimetres and the file's Y up becomes the \
             scene's up axis (-upAxis says otherwise). Skin weights, animation, textures, cameras and lights are not \
             read. Returns the top nodes made.",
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
