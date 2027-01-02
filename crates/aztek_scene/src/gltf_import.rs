//! glTF 2.0 import: `.gltf` (JSON, its buffers inside it or in files beside it) and `.glb`.
//!
//! Read: the node hierarchy, triangle, triangle strip and triangle fan meshes with `POSITION`, `NORMAL`, `TANGENT`,
//! `COLOR_0` and every `TEXCOORD_n` set, morph targets with their `POSITION`/`NORMAL`/`TANGENT` deltas, names and
//! default weights, and each material's metallic-roughness channels as a standard surface: base colour factor and
//! sRGB texture, metalness and roughness factors with the packed B/G texture, tangent-space normal texture and scale,
//! occlusion texture and strength (on a custom attribute), emissive factor/texture and strength, alpha modes with
//! cutoffs on metadata attributes, double-sidedness on the shapes, `KHR_texture_transform` scale/offset/rotation,
//! `KHR_materials_unlit` and the supported clearcoat, transmission, IOR, specular, sheen and anisotropy extensions.
//! Core accessors with `byteStride`, normalized integer components and sparse overrides are decoded, keeping each
//! corner's index mapping, normals, tangents, colours and UV sets. Morph targets make a blendShape deformer with one
//! target per glTF target, in target order, its names as aliases and its weights as they stand. Skins read every
//! `JOINTS_n`/`WEIGHTS_n` set, normalize weights, read column-major `inverseBindMatrices` (identity when absent), keep
//! multiple skins and make a skinCluster with the joints' bind pre-matrices, weights and bind pose. A skinned mesh uses
//! glTF's skin space: the mesh node's own and ancestor transforms are ignored for skinning, while non-skinned meshes
//! keep theirs. Core images from relative files beside the `.gltf` (percent-decoded and kept inside its folder), data
//! URIs and `.glb` bufferViews are decoded as PNG or JPEG and cached as image files, with samplers and textures shared
//! across material channels. The file is metres and Y up: lengths come in as centimetres, and into a Z-up scene
//! everything changes basis, so nothing carries a turn the file did not have. Nodes a skin names come in as joints.
//! Not read: animation, cameras, lights, `KHR_mesh_quantization`, point and line primitives, and unsupported material
//! extensions or channels. Features the importer leaves out or maps lossily are logged as warnings, once each and in a
//! fixed order.
//!
//! A required extension fails the import unless it is one this importer applies (`KHR_texture_transform` and the
//! supported `KHR_materials_*` extensions).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};

use aztek_ops::{fail, CmdResult, CommandDef, Commands};
use glam::{DMat4, DQuat, DVec3};
use serde_json::Value;

use crate::import_build::{
    build_all, Extras, Hardness, ImpBlend, ImpCustom, ImpCustomValue, ImpMaterial, ImpMesh, ImpMorphData, ImpMorphTarget,
    ImpNode, ImpSkin, ImpTexture, ImpTextureNode, TexUse,
};
use crate::session::Session;

/// Metres to centimetres.
const SCALE: f64 = 100.0;

/// glTF material extensions this importer applies.
const MATERIAL_EXTENSIONS: &[&str] = &[
    "KHR_texture_transform",
    "KHR_materials_unlit",
    "KHR_materials_emissive_strength",
    "KHR_materials_clearcoat",
    "KHR_materials_transmission",
    "KHR_materials_ior",
    "KHR_materials_specular",
    "KHR_materials_sheen",
    "KHR_materials_anisotropy",
];

fn unbase64(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    let mut seen_pad = false;
    let mut pad = 0usize;
    let mut count = 0usize;
    for c in text.bytes() {
        if c.is_ascii_whitespace() {
            continue;
        }
        if c == b'=' {
            seen_pad = true;
            pad += 1;
            count += 1;
            if pad > 2 {
                return Err("invalid base64 padding".into());
            }
            continue;
        }
        if seen_pad {
            return Err("invalid base64 padding".into());
        }
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return Err(format!("invalid base64 byte 0x{c:02X}")),
        };
        acc = acc << 6 | v as u32;
        bits += 6;
        count += 1;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    if count % 4 == 1 || (pad > 0 && count % 4 != 0) {
        return Err("truncated base64 data".into());
    }
    Ok(out)
}

fn percent_decode_bytes(text: &str) -> Result<Vec<u8>, String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = |b: u8| match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                b'A'..=b'F' => Some(b - b'A' + 10),
                _ => None,
            };
            let (Some(hi), Some(lo)) = (bytes.get(i + 1).copied().and_then(hex), bytes.get(i + 2).copied().and_then(hex)) else {
                return Err("invalid percent escape".into());
            };
            out.push(hi << 4 | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    Ok(out)
}

fn percent_decode(text: &str) -> Result<String, String> {
    String::from_utf8(percent_decode_bytes(text)?).map_err(|_| "percent-decoded URI is not UTF-8".into())
}

/// A data URI's declared media type and decoded bytes.
fn parse_data_uri(uri: &str) -> Result<(Option<String>, Vec<u8>), String> {
    let rest = uri.strip_prefix("data:").ok_or("not a data URI")?;
    let (meta, payload) = rest.split_once(',').ok_or("data URI has no comma")?;
    let mut parts = meta.split(';');
    let mime = parts.next().filter(|m| !m.is_empty()).map(|m| m.to_ascii_lowercase());
    let base64 = parts.any(|p| p.eq_ignore_ascii_case("base64"));
    let bytes = if base64 { unbase64(payload)? } else { percent_decode_bytes(payload)? };
    Ok((mime, bytes))
}

fn absolute_normalized(p: &Path) -> PathBuf {
    let full = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    aztek_core::paths::normalize(&full)
}

fn uri_scheme(uri: &str) -> bool {
    if uri.starts_with("//") {
        return true;
    }
    uri.find(':').is_some_and(|at| {
        let before = &uri[..at];
        !before.is_empty() && before.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    })
}

/// A relative URI from a glTF file, percent-decoded and kept inside the file's folder. Returns an absolute path for
/// reading; an unsafe or malformed URI is an error string naming the reason.
fn resolve_relative_uri(base_dir: &Path, uri: &str) -> Result<PathBuf, String> {
    if uri.is_empty() {
        return Err("empty URI".into());
    }
    if uri_scheme(uri) {
        return Err("unsupported URI scheme".into());
    }
    if uri.starts_with('/') || uri.starts_with('\\') {
        return Err("absolute URI is not read".into());
    }
    let decoded = percent_decode(uri)?;
    if decoded.is_empty() || decoded.contains('\0') {
        return Err("malformed URI".into());
    }
    let decoded = decoded.replace('\\', "/");
    let base = absolute_normalized(base_dir);
    let joined = aztek_core::paths::normalize(&base.join(&decoded));
    if !joined.starts_with(&base) {
        return Err("outside the glTF folder".into());
    }
    if let Ok(root) = std::fs::canonicalize(&base) {
        if let Ok(found) = std::fs::canonicalize(&joined) {
            let found = aztek_core::paths::normalize(&found);
            let root = aztek_core::paths::normalize(&root);
            if !found.starts_with(&root) {
                return Err("outside the glTF folder".into());
            }
        }
    }
    Ok(joined)
}

fn read_external(base_dir: &Path, uri: &str) -> Result<(PathBuf, Vec<u8>), String> {
    let path = resolve_relative_uri(base_dir, uri)?;
    match std::fs::read(&path) {
        Ok(bytes) => Ok((path, bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err("missing file".into()),
        Err(_) => Err("could not be read".into()),
    }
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

fn indexed_attribute(name: &str, prefix: &str) -> Option<u64> {
    let suffix = name.strip_prefix(prefix)?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse().ok()
}

fn supported_attribute(name: &str) -> bool {
    matches!(name, "POSITION" | "NORMAL" | "TANGENT" | "COLOR_0")
        || texcoord_index(name).is_some()
        || indexed_attribute(name, "JOINTS_").is_some()
        || indexed_attribute(name, "WEIGHTS_").is_some()
}

/// glTF sampler wrap modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GltfWrap {
    ClampToEdge,
    MirroredRepeat,
    Repeat,
}

impl GltfWrap {
    fn parse(value: &Value) -> Option<Self> {
        match value.as_u64()? {
            33071 => Some(GltfWrap::ClampToEdge),
            33648 => Some(GltfWrap::MirroredRepeat),
            10497 => Some(GltfWrap::Repeat),
            _ => None,
        }
    }

    pub fn code(self) -> u32 {
        match self {
            GltfWrap::ClampToEdge => 33071,
            GltfWrap::MirroredRepeat => 33648,
            GltfWrap::Repeat => 10497,
        }
    }

    pub fn wraps(self) -> bool {
        !matches!(self, GltfWrap::ClampToEdge)
    }

    pub fn mirrors(self) -> bool {
        matches!(self, GltfWrap::MirroredRepeat)
    }
}

/// glTF magnification filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GltfMagFilter {
    Nearest,
    Linear,
}

impl GltfMagFilter {
    fn parse(value: &Value) -> Option<Self> {
        match value.as_u64()? {
            9728 => Some(GltfMagFilter::Nearest),
            9729 => Some(GltfMagFilter::Linear),
            _ => None,
        }
    }

    pub fn code(self) -> u32 {
        match self {
            GltfMagFilter::Nearest => 9728,
            GltfMagFilter::Linear => 9729,
        }
    }
}

/// glTF minification filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GltfMinFilter {
    Nearest,
    Linear,
    NearestMipmapNearest,
    LinearMipmapNearest,
    NearestMipmapLinear,
    LinearMipmapLinear,
}

impl GltfMinFilter {
    fn parse(value: &Value) -> Option<Self> {
        match value.as_u64()? {
            9728 => Some(GltfMinFilter::Nearest),
            9729 => Some(GltfMinFilter::Linear),
            9984 => Some(GltfMinFilter::NearestMipmapNearest),
            9985 => Some(GltfMinFilter::LinearMipmapNearest),
            9986 => Some(GltfMinFilter::NearestMipmapLinear),
            9987 => Some(GltfMinFilter::LinearMipmapLinear),
            _ => None,
        }
    }

    pub fn code(self) -> u32 {
        match self {
            GltfMinFilter::Nearest => 9728,
            GltfMinFilter::Linear => 9729,
            GltfMinFilter::NearestMipmapNearest => 9984,
            GltfMinFilter::LinearMipmapNearest => 9985,
            GltfMinFilter::NearestMipmapLinear => 9986,
            GltfMinFilter::LinearMipmapLinear => 9987,
        }
    }
}

/// A parsed glTF sampler: wrap modes and filters, ready for material channel binding.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GltfSampler {
    pub name: Option<String>,
    pub mag_filter: Option<GltfMagFilter>,
    pub min_filter: Option<GltfMinFilter>,
    pub wrap_s: GltfWrap,
    pub wrap_t: GltfWrap,
}

impl Default for GltfSampler {
    fn default() -> Self {
        GltfSampler { name: None, mag_filter: None, min_filter: None, wrap_s: GltfWrap::Repeat, wrap_t: GltfWrap::Repeat }
    }
}

impl GltfSampler {
    /// The sampler settings that affect sampling: names do not split a shared texture file node.
    fn sampling_key(&self) -> (GltfWrap, GltfWrap, Option<GltfMagFilter>, Option<GltfMinFilter>) {
        (self.wrap_s, self.wrap_t, self.mag_filter, self.min_filter)
    }
}

fn parse_sampler(value: &Value, index: usize, notes: &mut Notes) -> GltfSampler {
    let mut out = GltfSampler { name: value["name"].as_str().map(str::to_string), ..Default::default() };
    let checks = [
        ("wrapS", 0usize),
        ("wrapT", 1usize),
    ];
    for (key, slot) in checks {
        if let Some(v) = value.get(key).filter(|v| !v.is_null()) {
            if let Some(parsed) = GltfWrap::parse(v) {
                if slot == 0 {
                    out.wrap_s = parsed;
                } else {
                    out.wrap_t = parsed;
                }
            } else {
                notes.add(format!("sampler {index}: unsupported {key} {v}, repeat used"));
            }
        }
    }
    if let Some(v) = value.get("magFilter").filter(|v| !v.is_null()) {
        match GltfMagFilter::parse(v) {
            Some(f) => out.mag_filter = Some(f),
            None => notes.add(format!("sampler {index}: unsupported magFilter {v}, left out")),
        }
    }
    if let Some(v) = value.get("minFilter").filter(|v| !v.is_null()) {
        match GltfMinFilter::parse(v) {
            Some(f) => out.min_filter = Some(f),
            None => notes.add(format!("sampler {index}: unsupported minFilter {v}, left out")),
        }
    }
    out
}

/// The decoded core image formats glTF defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GltfImageFormat {
    Png,
    Jpeg,
}

impl GltfImageFormat {
    pub fn mime(self) -> &'static str {
        match self {
            GltfImageFormat::Png => "image/png",
            GltfImageFormat::Jpeg => "image/jpeg",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            GltfImageFormat::Png => "png",
            GltfImageFormat::Jpeg => "jpg",
        }
    }
}

/// An image resource parsed from a glTF file, with its decoded core format and cached file path when it could be read.
#[derive(Clone, Debug, Default)]
pub struct GltfImage {
    pub name: Option<String>,
    pub mime_type: Option<String>,
    pub format: Option<GltfImageFormat>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub path: Option<String>,
}

/// A texture resource: its image and sampler indices, plus the shared file-node key when an image was readable.
#[derive(Clone, Debug, Default)]
pub struct GltfTexture {
    pub name: Option<String>,
    pub source: Option<usize>,
    pub sampler: Option<usize>,
    pub file_key: Option<i64>,
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

enum ImageDecodeError {
    Unsupported,
    Decode,
}

fn decode_image(bytes: &[u8]) -> Result<(GltfImageFormat, u32, u32), ImageDecodeError> {
    use image::GenericImageView;
    let format = if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        GltfImageFormat::Png
    } else if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        GltfImageFormat::Jpeg
    } else {
        return Err(ImageDecodeError::Unsupported);
    };
    let kind = match format {
        GltfImageFormat::Png => image::ImageFormat::Png,
        GltfImageFormat::Jpeg => image::ImageFormat::Jpeg,
    };
    let decoded = image::ImageReader::with_format(Cursor::new(bytes), kind).decode().map_err(|_| ImageDecodeError::Decode)?;
    let (width, height) = decoded.dimensions();
    if width == 0 || height == 0 {
        return Err(ImageDecodeError::Decode);
    }
    Ok((format, width, height))
}

fn clean_cache_stem(text: &str) -> String {
    let out: String = text.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    if out.is_empty() { "image".into() } else { out }
}

fn cache_image_file(bytes: &[u8], format: GltfImageFormat, source_path: &str, label: &str, notes: &mut Notes) -> Option<String> {
    let dir = std::env::temp_dir().join("aztek_gltf_images");
    if std::fs::create_dir_all(&dir).is_err() {
        notes.add(format!("{label}: could not cache image file, left out"));
        return None;
    }
    let stem = Path::new(source_path).file_stem().and_then(|s| s.to_str()).map(clean_cache_stem).unwrap_or_else(|| "image".into());
    let name = format!("{stem}_{:016x}.{}", fnv1a(bytes), format.extension());
    let path = dir.join(name);
    if !path.is_file() && std::fs::write(&path, bytes).is_err() {
        notes.add(format!("{label}: could not cache image file, left out"));
        return None;
    }
    Some(aztek_core::paths::to_utf8(&path))
}

#[derive(Clone)]
struct LoadedImage {
    format: GltfImageFormat,
    width: u32,
    height: u32,
    path: String,
}

fn image_mime_supported(mime: &str) -> bool {
    matches!(mime.to_ascii_lowercase().as_str(), "image/png" | "image/jpeg")
}

/// Loads one glTF image from its URI, data URI or bufferView, decoding PNG/JPEG and caching embedded bytes as a file.
/// `cache` deduplicates identical resource identities and reports a failure once.
fn load_image(
    file: &File,
    gltf_path: &str,
    index: usize,
    value: &Value,
    cache: &mut HashMap<String, Option<LoadedImage>>,
    notes: &mut Notes,
) -> GltfImage {
    let name = value["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string);
    let declared_mime = value["mimeType"].as_str().map(str::to_string);
    let mut image = GltfImage { name: name.clone(), mime_type: declared_mime.clone(), ..Default::default() };
    let label = match &name {
        Some(n) => format!("image {index} ({n})"),
        None => format!("image {index}"),
    };
    let uri = value["uri"].as_str();
    let view = value["bufferView"].as_u64();
    if uri.is_none() && view.is_none() {
        notes.add(format!("{label}: has no uri or bufferView, left out"));
        return image;
    }
    let cache_key = if let Some(uri) = uri {
        if uri.starts_with("data:") {
            format!("data:{:016x}", fnv1a(uri.as_bytes()))
        } else {
            match resolve_relative_uri(&file.base_dir, uri) {
                Ok(path) => format!("file:{}", path.to_string_lossy()),
                Err(_) => format!("uri:{uri}"),
            }
        }
    } else {
        format!("bufferView:{}", view.unwrap_or_default())
    };
    if let Some(found) = cache.get(&cache_key) {
        if let Some(loaded) = found {
            image.format = Some(loaded.format);
            image.width = Some(loaded.width);
            image.height = Some(loaded.height);
            image.path = Some(loaded.path.clone());
        }
        return image;
    }
    let loaded = (|| -> Option<LoadedImage> {
        if let Some(uri) = uri {
            if let Some(mime) = &declared_mime {
                if !image_mime_supported(mime) {
                    notes.add(format!("{label}: unsupported image mime type {mime}, left out"));
                    return None;
                }
            }
            let (bytes, source_label, external_path) = if uri.starts_with("data:") {
                let (mime, bytes) = match parse_data_uri(uri) {
                    Ok(v) => v,
                    Err(e) => {
                        notes.add(format!("{label}: data URI is invalid ({e}), left out"));
                        return None;
                    }
                };
                if let Some(mime) = &mime {
                    if !image_mime_supported(mime) {
                        notes.add(format!("{label}: unsupported image mime type {mime}, left out"));
                        return None;
                    }
                    if image.mime_type.is_none() {
                        image.mime_type = Some(mime.clone());
                    }
                }
                (bytes, "data URI".to_string(), None)
            } else {
                match read_external(&file.base_dir, uri) {
                    Ok((path, bytes)) => (bytes, uri.to_string(), Some(path)),
                    Err(reason) => {
                        notes.add(format!("{label}: {uri}: {reason}, left out"));
                        return None;
                    }
                }
            };
            let (format, width, height) = match decode_image(&bytes) {
                Ok(v) => v,
                Err(ImageDecodeError::Unsupported) => {
                    notes.add(format!("{label}: {source_label}: unsupported image format (PNG and JPEG are read), left out"));
                    return None;
                }
                Err(ImageDecodeError::Decode) => {
                    notes.add(format!("{label}: {source_label}: could not be decoded, left out"));
                    return None;
                }
            };
            let path = match external_path {
                Some(path) => aztek_core::paths::to_utf8(&path),
                None => cache_image_file(&bytes, format, gltf_path, &label, notes)?,
            };
            Some(LoadedImage { format, width, height, path })
        } else if let Some(view_index) = view {
            if let Some(mime) = &declared_mime {
                if !image_mime_supported(mime) {
                    notes.add(format!("{label}: unsupported image mime type {mime}, left out"));
                    return None;
                }
            }
            let Some(view_value) = file.doc["bufferViews"].get(view_index as usize) else {
                notes.add(format!("{label}: bufferView {view_index} is missing, left out"));
                return None;
            };
            let buffer_index = view_value["buffer"].as_u64().unwrap_or(0) as usize;
            let Some(buffer) = file.buffers.get(buffer_index) else {
                notes.add(format!("{label}: bufferView {view_index} references missing buffer {buffer_index}, left out"));
                return None;
            };
            let offset = view_value["byteOffset"].as_u64().unwrap_or(0) as usize;
            let Some(length) = view_value["byteLength"].as_u64().and_then(|v| usize::try_from(v).ok()) else {
                notes.add(format!("{label}: bufferView {view_index} has no byteLength, left out"));
                return None;
            };
            let end = offset.checked_add(length);
            let Some(bytes) = end.and_then(|end| buffer.get(offset..end)) else {
                notes.add(format!("{label}: bufferView {view_index} is out of range, left out"));
                return None;
            };
            let source_label = format!("bufferView {view_index}");
            let (format, width, height) = match decode_image(bytes) {
                Ok(v) => v,
                Err(ImageDecodeError::Unsupported) => {
                    notes.add(format!("{label}: {source_label}: unsupported image format (PNG and JPEG are read), left out"));
                    return None;
                }
                Err(ImageDecodeError::Decode) => {
                    notes.add(format!("{label}: {source_label}: could not be decoded, left out"));
                    return None;
                }
            };
            let path = cache_image_file(bytes, format, gltf_path, &label, notes)?;
            Some(LoadedImage { format, width, height, path })
        } else {
            None
        }
    })();
    if let Some(loaded) = &loaded {
        image.format = Some(loaded.format);
        image.width = Some(loaded.width);
        image.height = Some(loaded.height);
        image.path = Some(loaded.path.clone());
        if image.mime_type.is_none() {
            image.mime_type = Some(loaded.format.mime().to_string());
        }
    }
    cache.insert(cache_key, loaded);
    image
}

#[derive(Clone)]
struct TexturePlacement {
    name: String,
    key: i64,
    path: String,
    repeat: [f64; 2],
    offset: [f64; 2],
    rotate: f64,
    wrap: [bool; 2],
    mirror: [bool; 2],
    uv_set: Option<String>,
}

impl TexturePlacement {
    fn imp(&self, attr: &str, usage: TexUse) -> ImpTexture {
        ImpTexture {
            name: self.name.clone(),
            key: self.key,
            path: self.path.clone(),
            attr: attr.to_string(),
            usage,
            repeat: self.repeat,
            offset: self.offset,
            rotate: self.rotate,
            wrap: self.wrap,
            mirror: self.mirror,
            alpha_gain: 1.0,
            uv_set: self.uv_set.clone(),
        }
    }
}

struct ParsedTextures {
    images: Vec<GltfImage>,
    samplers: Vec<GltfSampler>,
    textures: Vec<GltfTexture>,
    nodes: Vec<ImpTextureNode>,
    /// Variant placements of a base texture node: (base key, repeat, offset, rotate, uvSet, variant key).
    variants: Vec<(i64, [f64; 2], [f64; 2], f64, Option<String>, i64)>,
    next_key: i64,
}

impl ParsedTextures {
    /// The shared file node for a texture at a placement, making a variant node only when the placement differs from
    /// the shared texture's own.
    fn binding(&mut self, index: usize, repeat: [f64; 2], offset: [f64; 2], rotate: f64, uv_set: Option<String>) -> Option<TexturePlacement> {
        let t = self.textures.get(index)?.clone();
        let base_key = t.file_key?;
        let src = t.source?;
        let path = self.images.get(src)?.path.clone()?;
        let effective = t.sampler.and_then(|s| self.samplers.get(s).cloned()).unwrap_or_default();
        let default = repeat == [1.0, 1.0] && offset == [0.0, 0.0] && rotate == 0.0 && uv_set.is_none();
        if default {
            if let Some(n) = self.nodes.iter().find(|n| n.key == base_key) {
                return Some(TexturePlacement {
                    name: n.name.clone(),
                    key: n.key,
                    path: n.path.clone(),
                    repeat: n.repeat,
                    offset: n.offset,
                    rotate: n.rotate,
                    wrap: n.wrap,
                    mirror: n.mirror,
                    uv_set: n.uv_set.clone(),
                });
            }
        }
        if let Some(key) = self.variants.iter().find_map(|(bk, r, o, rot, uv, key)| {
            (*bk == base_key && *r == repeat && *o == offset && *rot == rotate && *uv == uv_set).then_some(*key)
        }) {
            let n = self.nodes.iter().find(|n| n.key == key)?;
            return Some(TexturePlacement {
                name: n.name.clone(),
                key: n.key,
                path: n.path.clone(),
                repeat: n.repeat,
                offset: n.offset,
                rotate: n.rotate,
                wrap: n.wrap,
                mirror: n.mirror,
                uv_set: n.uv_set.clone(),
            });
        }
        let key = self.next_key;
        self.next_key += 1;
        let name = t.name.clone().or_else(|| self.images.get(src).and_then(|i| i.name.clone())).unwrap_or_else(|| "file1".into());
        let wrap = [effective.wrap_s.wraps(), effective.wrap_t.wraps()];
        let mirror = [effective.wrap_s.mirrors(), effective.wrap_t.mirrors()];
        let node = ImpTextureNode { name: name.clone(), key, path: path.clone(), repeat, offset, rotate, wrap, mirror, alpha_gain: 1.0, uv_set: uv_set.clone() };
        self.nodes.push(node);
        self.variants.push((base_key, repeat, offset, rotate, uv_set.clone(), key));
        Some(TexturePlacement { name, key, path, repeat, offset, rotate, wrap, mirror, uv_set })
    }
}

/// Parses core images, samplers and textures, decoding images and making shared file-node specs for channel binding.
fn parse_textures(file: &File, gltf_path: &str, notes: &mut Notes) -> ParsedTextures {
    let doc = &file.doc;
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut cache = HashMap::new();
    let images: Vec<GltfImage> = list(&doc["images"])
        .iter()
        .enumerate()
        .map(|(i, v)| load_image(file, gltf_path, i, v, &mut cache, notes))
        .collect();
    let samplers: Vec<GltfSampler> = list(&doc["samplers"]).iter().enumerate().map(|(i, v)| parse_sampler(v, i, notes)).collect();
    let mut nodes: Vec<ImpTextureNode> = Vec::new();
    let mut shared: HashMap<(String, (GltfWrap, GltfWrap, Option<GltfMagFilter>, Option<GltfMinFilter>)), i64> = HashMap::new();
    let mut textures: Vec<GltfTexture> = Vec::new();
    for (i, t) in list(&doc["textures"]).iter().enumerate() {
        let name = t["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string);
        let source = match t.get("source").filter(|v| !v.is_null()) {
            Some(v) => match v.as_u64() {
                Some(n) if (n as usize) < images.len() => Some(n as usize),
                Some(n) => {
                    notes.add(format!("texture {i}: source {n} is not an image, left out"));
                    None
                }
                None => {
                    notes.add(format!("texture {i}: source {v} is not an image, left out"));
                    None
                }
            },
            None => {
                notes.add(format!("texture {i}: no source image, left out"));
                None
            }
        };
        let sampler = match t.get("sampler").filter(|v| !v.is_null()) {
            Some(v) => match v.as_u64() {
                Some(n) if (n as usize) < samplers.len() => Some(n as usize),
                _ => {
                    notes.add(format!("texture {i}: sampler {v} is not a sampler, default sampler used"));
                    None
                }
            },
            None => None,
        };
        let mut file_key = None;
        if let Some(src) = source {
            if let Some(path) = images[src].path.clone() {
                let effective = sampler.map(|s| samplers[s].clone()).unwrap_or_default();
                let key = (path.clone(), effective.sampling_key());
                let canonical = *shared.entry(key).or_insert_with(|| {
                    let wanted = name.clone().or_else(|| images[src].name.clone()).unwrap_or_else(|| "file1".into());
                    let key = i as i64;
                    nodes.push(ImpTextureNode {
                        name: wanted,
                        key,
                        path,
                        repeat: [1.0, 1.0],
                        offset: [0.0, 0.0],
                        rotate: 0.0,
                        wrap: [effective.wrap_s.wraps(), effective.wrap_t.wraps()],
                        mirror: [effective.wrap_s.mirrors(), effective.wrap_t.mirrors()],
                        alpha_gain: 1.0,
                        uv_set: None,
                    });
                    key
                });
                file_key = Some(canonical);
            }
        }
        textures.push(GltfTexture { name, source, sampler, file_key });
    }
    let next_key = textures.len() as i64;
    ParsedTextures { images, samplers, textures, nodes, variants: Vec::new(), next_key }
}

#[derive(Clone, Copy, Debug)]
struct GltfTexTransform {
    scale: [f64; 2],
    offset: [f64; 2],
    rotation: f64,
}

impl Default for GltfTexTransform {
    fn default() -> Self {
        GltfTexTransform { scale: [1.0, 1.0], offset: [0.0, 0.0], rotation: 0.0 }
    }
}

/// Converts glTF's texture transform on top-left-origin UVs to Aztek place2dTexture's repeat, offset and rotation
/// (degrees). The file's V runs up from the bottom while glTF's runs down from the top.
fn gltf_to_aztek_transform(t: &GltfTexTransform) -> ([f64; 2], [f64; 2], f64) {
    let (sx, sy) = (t.scale[0], t.scale[1]);
    let (ox, oy) = (t.offset[0], t.offset[1]);
    let (sin, cos) = t.rotation.sin_cos();
    // Rotation the place2dTexture applies is counter-clockwise in the bottom-origin frame: R(-rotation).
    let dx = ox - 0.5;
    let dy = 0.5 - oy;
    let vx = cos * dx - sin * dy;
    let vy = sin * dx + cos * dy;
    ([sx, sy], [0.5 + vx, 0.5 + vy - sy], t.rotation.to_degrees())
}

#[derive(Clone)]
struct ParsedTextureInfo {
    texture: usize,
    repeat: [f64; 2],
    offset: [f64; 2],
    rotate: f64,
    uv_set: Option<String>,
}

fn parse_texture_info(
    info: &Value,
    field: &str,
    k: usize,
    name: &str,
    textures: &ParsedTextures,
    notes: &mut Notes,
) -> Option<ParsedTextureInfo> {
    if info.is_null() {
        return None;
    }
    let label = format!("material {k} ({name})");
    if !info.is_object() {
        notes.add(format!("{label}: {field} is not an object, left out"));
        return None;
    }
    let Some(index) = info["index"].as_u64() else {
        notes.add(format!("{label}: {field} has no texture index, left out"));
        return None;
    };
    let index = index as usize;
    if index >= textures.textures.len() {
        notes.add(format!("{label}: {field} index {index} is not a texture, left out"));
        return None;
    }
    if textures.textures[index].file_key.is_none() {
        notes.add(format!("{label}: {field} could not be bound"));
        return None;
    }
    let mut tex_coord = info["texCoord"].as_u64().map(|v| v as usize).unwrap_or(0);
    if info.get("texCoord").is_some_and(|v| !v.is_null() && v.as_u64().is_none()) {
        notes.add(format!("{label}: {field} texCoord is not a non-negative integer, 0 used"));
    }
    let mut tr = GltfTexTransform::default();
    if let Some(exts) = info["extensions"].as_object() {
        for key in exts.keys() {
            if key != "KHR_texture_transform" {
                notes.add(format!("{label}: {field} extension {key} is not read"));
            }
        }
        if let Some(ext) = exts.get("KHR_texture_transform").filter(|v| v.is_object()) {
            if let Some(v) = ext.get("scale").filter(|v| !v.is_null()) {
                match v.as_array().filter(|a| a.len() == 2).and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?])) {
                    Some(a) if a.iter().all(|x| x.is_finite()) => tr.scale = a,
                    _ => notes.add(format!("{label}: {field} KHR_texture_transform scale is not 2 numbers, [1, 1] used")),
                }
            }
            if let Some(v) = ext.get("offset").filter(|v| !v.is_null()) {
                match v.as_array().filter(|a| a.len() == 2).and_then(|a| Some([a[0].as_f64()?, a[1].as_f64()?])) {
                    Some(a) if a.iter().all(|x| x.is_finite()) => tr.offset = a,
                    _ => notes.add(format!("{label}: {field} KHR_texture_transform offset is not 2 numbers, [0, 0] used")),
                }
            }
            if let Some(v) = ext.get("rotation").filter(|v| !v.is_null()) {
                match v.as_f64().filter(|x| x.is_finite()) {
                    Some(x) => tr.rotation = x,
                    None => notes.add(format!("{label}: {field} KHR_texture_transform rotation is not a number, 0 used")),
                }
            }
            if let Some(v) = ext.get("texCoord").filter(|v| !v.is_null()) {
                match v.as_u64() {
                    Some(n) => tex_coord = n as usize,
                    None => notes.add(format!("{label}: {field} KHR_texture_transform texCoord is not a non-negative integer, ignored")),
                }
            }
        }
    }
    let (repeat, offset, rotate) = gltf_to_aztek_transform(&tr);
    let uv_set = (tex_coord > 0).then(|| format!("uvSet{tex_coord}"));
    Some(ParsedTextureInfo { texture: index, repeat, offset, rotate, uv_set })
}

fn material_extension<'a>(m: &'a Value, name: &str) -> Option<&'a Value> {
    m["extensions"].get(name).filter(|v| v.is_object())
}

fn number_value(v: &Value, default: f64, min: Option<f64>, max: Option<f64>, label: &str, notes: &mut Notes) -> f64 {
    if v.is_null() {
        return default;
    }
    let Some(x) = v.as_f64().filter(|x| x.is_finite()) else {
        notes.add(format!("{label} is not a finite number, default {default} used"));
        return default;
    };
    let mut out = x;
    let below = matches!(min, Some(lo) if out < lo);
    let above = matches!(max, Some(hi) if out > hi);
    if below || above {
        notes.add(format!("{label} is out of range, clamped"));
        out = out.clamp(min.unwrap_or(f64::NEG_INFINITY), max.unwrap_or(f64::INFINITY));
    }
    out
}

fn factor_number(v: &Value, default: f64, label: &str, notes: &mut Notes) -> f64 {
    number_value(v, default, Some(0.0), Some(1.0), label, notes)
}

fn factor_vec(v: &Value, default: [f64; 3], label: &str, notes: &mut Notes) -> [f64; 3] {
    if v.is_null() {
        return default;
    }
    let Some(a) = v.as_array() else {
        notes.add(format!("{label} is not an array of 3 numbers, defaults used"));
        return default;
    };
    let mut out = default;
    let valid = a.len() >= 3 && a.iter().take(3).all(|x| x.as_f64().is_some_and(|x| x.is_finite()));
    if !valid {
        notes.add(format!("{label} is not an array of 3 numbers, defaults used"));
        return default;
    }
    let mut clamped = false;
    for k in 0..3 {
        let x = a[k].as_f64().unwrap_or(0.0);
        if !(0.0..=1.0).contains(&x) {
            clamped = true;
        }
        out[k] = x.clamp(0.0, 1.0);
    }
    if clamped {
        notes.add(format!("{label} is out of range, clamped"));
    }
    out
}

fn factor_vec4(v: &Value, default: [f64; 4], label: &str, notes: &mut Notes) -> [f64; 4] {
    if v.is_null() {
        return default;
    }
    let Some(a) = v.as_array() else {
        notes.add(format!("{label} is not an array of 4 numbers, defaults used"));
        return default;
    };
    if a.len() < 4 || a.iter().take(4).any(|x| x.as_f64().is_none_or(|x| !x.is_finite())) {
        notes.add(format!("{label} is not an array of 4 numbers, defaults used"));
        return default;
    }
    let mut out = default;
    let mut clamped = false;
    for k in 0..4 {
        let x = a[k].as_f64().unwrap_or(0.0);
        if !(0.0..=1.0).contains(&x) {
            clamped = true;
        }
        out[k] = x.clamp(0.0, 1.0);
    }
    if clamped {
        notes.add(format!("{label} is out of range, clamped"));
    }
    out
}

/// Parses one glTF material into the importer's material form, binding its textures to file nodes and its factors,
/// alpha mode, double-sidedness and extensions to standardSurface (or surfaceShader for unlit) attributes.
fn parse_material(k: usize, m: &Value, pt: &mut ParsedTextures, notes: &mut Notes) -> ImpMaterial {
    let name = material_name(m, k);
    let label = format!("material {k} ({name})");
    let pbr = &m["pbrMetallicRoughness"];
    let base4 = factor_vec4(&pbr["baseColorFactor"], [1.0, 1.0, 1.0, 1.0], &format!("{label}: baseColorFactor"), notes);
    let metallic = factor_number(&pbr["metallicFactor"], 1.0, &format!("{label}: metallicFactor"), notes);
    let roughness = factor_number(&pbr["roughnessFactor"], 1.0, &format!("{label}: roughnessFactor"), notes);
    let alpha_raw = m["alphaMode"].as_str().unwrap_or("OPAQUE");
    let alpha_mode = match alpha_raw {
        "OPAQUE" | "MASK" | "BLEND" => alpha_raw,
        other => {
            notes.add(format!("{label}: alphaMode {other} is not OPAQUE, MASK or BLEND; OPAQUE used"));
            "OPAQUE"
        }
    };
    let alpha_cutoff = if alpha_mode == "MASK" {
        number_value(&m["alphaCutoff"], 0.5, Some(0.0), Some(1.0), &format!("{label}: alphaCutoff"), notes)
    } else {
        0.5
    };
    let alpha_factor = if alpha_mode == "OPAQUE" { 1.0 } else { base4[3] };
    if alpha_mode == "OPAQUE" && (base4[3] - 1.0).abs() > 1e-9 {
        notes.add(format!("{label}: alphaMode OPAQUE ignores baseColorFactor alpha"));
    }
    let double_sided = m["doubleSided"].as_bool().unwrap_or(false);
    if m.get("doubleSided").is_some_and(|v| !v.is_null() && v.as_bool().is_none()) {
        notes.add(format!("{label}: doubleSided is not a boolean, false used"));
    }
    let unlit = material_extension(m, "KHR_materials_unlit").is_some();

    let mut supported_ext = BTreeSet::new();
    if let Some(exts) = m["extensions"].as_object() {
        for key in exts.keys() {
            if !MATERIAL_EXTENSIONS.contains(&key.as_str()) {
                notes.add(format!("{label}: extension {key} is not read"));
            } else if key != "KHR_materials_unlit" && key != "KHR_texture_transform" {
                supported_ext.insert(key.clone());
            }
        }
    }

    let mut im = ImpMaterial {
        name: name.clone(),
        color: [base4[0], base4[1], base4[2]],
        pbr: if unlit { None } else { Some((metallic, roughness)) },
        transparency: if alpha_mode == "OPAQUE" { 0.0 } else { 1.0 - alpha_factor },
        ty: unlit.then(|| "surfaceShader".to_string()),
        double_sided: Some(double_sided),
        ..Default::default()
    };
    if alpha_mode == "MASK" {
        im.custom.push(ImpCustom { name: "gltfAlphaMode".into(), value: ImpCustomValue::String("MASK".into()) });
        im.custom.push(ImpCustom { name: "gltfAlphaCutoff".into(), value: ImpCustomValue::Float(alpha_cutoff) });
        notes.add(format!("{label}: alphaMode MASK cutoff is preserved for export but not applied by the renderer"));
    } else if alpha_mode == "BLEND" {
        im.custom.push(ImpCustom { name: "gltfAlphaMode".into(), value: ImpCustomValue::String("BLEND".into()) });
    }

    let emissive_factor = factor_vec(&m["emissiveFactor"], [0.0, 0.0, 0.0], &format!("{label}: emissiveFactor"), notes);
    let emissive_strength = if let Some(ext) = material_extension(m, "KHR_materials_emissive_strength") {
        number_value(&ext["emissiveStrength"], 1.0, Some(0.0), None, &format!("{label}: emissiveStrength"), notes)
    } else {
        1.0
    };
    let has_emissive = emissive_factor.iter().any(|x| x.abs() > 1e-12) || !m["emissiveTexture"].is_null();

    let has_metal_rough = metallic != 1.0 || roughness != 1.0 || !pbr["metallicRoughnessTexture"].is_null();
    let has_normal = !m["normalTexture"].is_null();
    let has_occlusion = !m["occlusionTexture"].is_null();
    let has_other_supported = supported_ext.iter().any(|e| e != "KHR_materials_emissive_strength");
    if unlit && (has_metal_rough || has_normal || has_occlusion || has_emissive || has_other_supported) {
        notes.add(format!("{label}: unlit material's non-base-colour channels are ignored"));
    }

    // Base colour and alpha.
    let color_attr = if unlit { "outColor" } else { "baseColor" };
    let base_info = parse_texture_info(&pbr["baseColorTexture"], "baseColorTexture", k, &name, pt, notes);
    if let Some(info) = base_info {
        if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
            im.textures.push(bind.imp(color_attr, TexUse::ColorFactor([base4[0], base4[1], base4[2]])));
            if alpha_mode != "OPAQUE" {
                let (attr, usage) = if unlit {
                    ("outTransparency", TexUse::TransparencyFactor(alpha_factor))
                } else {
                    ("opacity", TexUse::Opacity(alpha_factor))
                };
                im.textures.push(bind.imp(attr, usage));
            }
        }
    }

    if !unlit {
        // Metallic and roughness map channels: B metalness, G roughness.
        let mr_info = parse_texture_info(&pbr["metallicRoughnessTexture"], "metallicRoughnessTexture", k, &name, pt, notes);
        if let Some(info) = mr_info {
            if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                im.textures.push(bind.imp("metalness", TexUse::Scalar { channel: Some(2), factor: metallic }));
                im.textures.push(bind.imp("specularRoughness", TexUse::Scalar { channel: Some(1), factor: roughness }));
            }
        }
        // Tangent-space normal map, with its scale on the bump2d.
        let normal_info = parse_texture_info(&m["normalTexture"], "normalTexture", k, &name, pt, notes);
        if let Some(info) = normal_info {
            let scale = number_value(&m["normalTexture"]["scale"], 1.0, None, None, &format!("{label}: normalTexture scale"), notes);
            if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                im.textures.push(bind.imp("normalCamera", TexUse::Normal(scale)));
            }
        }
        // Occlusion is kept on a custom colour attribute for round trips; the renderer has no AO map input.
        let occ_info = parse_texture_info(&m["occlusionTexture"], "occlusionTexture", k, &name, pt, notes);
        if let Some(info) = occ_info {
            let strength = number_value(&m["occlusionTexture"]["strength"], 1.0, Some(0.0), Some(1.0), &format!("{label}: occlusionTexture strength"), notes);
            if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                im.custom.push(ImpCustom { name: "occlusion".into(), value: ImpCustomValue::Vec3([0.0, 0.0, 0.0]) });
                im.custom.push(ImpCustom { name: "gltfOcclusionStrength".into(), value: ImpCustomValue::Float(strength) });
                im.textures.push(bind.imp("occlusion", TexUse::Color));
                notes.add(format!("{label}: occlusionTexture is stored on the occlusion attribute and is not applied by the renderer"));
            }
        }
        // Emission factor, texture and strength.
        if has_emissive {
            im.attrs.push(("emission".into(), vec![emissive_strength]));
            im.attrs.push(("emissionColor".into(), vec![emissive_factor[0], emissive_factor[1], emissive_factor[2]]));
            if material_extension(m, "KHR_materials_emissive_strength").is_some() {
                im.custom.push(ImpCustom { name: "gltfEmissiveStrength".into(), value: ImpCustomValue::Float(emissive_strength) });
            }
            let em_info = parse_texture_info(&m["emissiveTexture"], "emissiveTexture", k, &name, pt, notes);
            if let Some(info) = em_info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("emissionColor", TexUse::ColorFactor(emissive_factor)));
                }
            }
        }

        // KHR_materials_clearcoat.
        if let Some(ext) = material_extension(m, "KHR_materials_clearcoat") {
            let cf = factor_number(&ext["clearcoatFactor"], 0.0, &format!("{label}: clearcoatFactor"), notes);
            let cr = factor_number(&ext["clearcoatRoughnessFactor"], 0.0, &format!("{label}: clearcoatRoughnessFactor"), notes);
            im.attrs.push(("coat".into(), vec![cf]));
            im.attrs.push(("coatRoughness".into(), vec![cr]));
            let info = parse_texture_info(&ext["clearcoatTexture"], "clearcoatTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("coat", TexUse::Scalar { channel: Some(0), factor: cf }));
                }
            }
            let info = parse_texture_info(&ext["clearcoatRoughnessTexture"], "clearcoatRoughnessTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("coatRoughness", TexUse::Scalar { channel: Some(1), factor: cr }));
                }
            }
            let info = parse_texture_info(&ext["clearcoatNormalTexture"], "clearcoatNormalTexture", k, &name, pt, notes);
            if let Some(info) = info {
                let scale = number_value(&ext["clearcoatNormalTexture"]["scale"], 1.0, None, None, &format!("{label}: clearcoatNormalTexture scale"), notes);
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("coatNormal", TexUse::Normal(scale)));
                }
            }
        }
        // KHR_materials_transmission.
        if let Some(ext) = material_extension(m, "KHR_materials_transmission") {
            let tf = factor_number(&ext["transmissionFactor"], 0.0, &format!("{label}: transmissionFactor"), notes);
            im.attrs.push(("transmission".into(), vec![tf]));
            let info = parse_texture_info(&ext["transmissionTexture"], "transmissionTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("transmission", TexUse::Scalar { channel: Some(0), factor: tf }));
                }
            }
        }
        // KHR_materials_ior.
        if let Some(ext) = material_extension(m, "KHR_materials_ior") {
            let ior = number_value(&ext["ior"], 1.5, Some(0.0), None, &format!("{label}: ior"), notes);
            im.attrs.push(("specularIOR".into(), vec![ior]));
        }
        // KHR_materials_specular.
        if let Some(ext) = material_extension(m, "KHR_materials_specular") {
            let sf = factor_number(&ext["specularFactor"], 1.0, &format!("{label}: specularFactor"), notes);
            let scf = factor_vec(&ext["specularColorFactor"], [1.0, 1.0, 1.0], &format!("{label}: specularColorFactor"), notes);
            im.attrs.push(("specular".into(), vec![sf]));
            im.attrs.push(("specularColor".into(), vec![scf[0], scf[1], scf[2]]));
            let info = parse_texture_info(&ext["specularTexture"], "specularTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("specular", TexUse::Scalar { channel: None, factor: sf }));
                }
            }
            let info = parse_texture_info(&ext["specularColorTexture"], "specularColorTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("specularColor", TexUse::ColorFactor(scf)));
                }
            }
        }
        // KHR_materials_sheen.
        if let Some(ext) = material_extension(m, "KHR_materials_sheen") {
            let scf = factor_vec(&ext["sheenColorFactor"], [0.0, 0.0, 0.0], &format!("{label}: sheenColorFactor"), notes);
            let sr = factor_number(&ext["sheenRoughnessFactor"], 0.0, &format!("{label}: sheenRoughnessFactor"), notes);
            let has_color_tex = !ext["sheenColorTexture"].is_null();
            let weight = if scf.iter().any(|x| x.abs() > 1e-12) || has_color_tex { 1.0 } else { 0.0 };
            im.attrs.push(("sheen".into(), vec![weight]));
            im.attrs.push(("sheenColor".into(), vec![scf[0], scf[1], scf[2]]));
            im.attrs.push(("sheenRoughness".into(), vec![sr]));
            let info = parse_texture_info(&ext["sheenColorTexture"], "sheenColorTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("sheenColor", TexUse::ColorFactor(scf)));
                }
            }
            let info = parse_texture_info(&ext["sheenRoughnessTexture"], "sheenRoughnessTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("sheenRoughness", TexUse::Scalar { channel: None, factor: sr }));
                }
            }
        }
        // KHR_materials_anisotropy.
        if let Some(ext) = material_extension(m, "KHR_materials_anisotropy") {
            let strength = factor_number(&ext["anisotropyStrength"], 0.0, &format!("{label}: anisotropyStrength"), notes);
            let rotation = number_value(&ext["anisotropyRotation"], 0.0, None, None, &format!("{label}: anisotropyRotation"), notes);
            im.attrs.push(("specularAnisotropy".into(), vec![strength]));
            im.attrs.push(("specularRotation".into(), vec![rotation.to_degrees()]));
            let info = parse_texture_info(&ext["anisotropyTexture"], "anisotropyTexture", k, &name, pt, notes);
            if let Some(info) = info {
                if let Some(bind) = pt.binding(info.texture, info.repeat, info.offset, info.rotate, info.uv_set) {
                    im.textures.push(bind.imp("specularAnisotropy", TexUse::Scalar { channel: Some(2), factor: strength }));
                    notes.add(format!("{label}: anisotropyTexture direction channels are not represented; its strength channel is used"));
                }
            }
        }
    }
    im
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

/// Reads a morph target attribute accessor (VEC3 float, dense or sparse) for one primitive vertex count.
fn morph_accessor_rows(
    file: &File,
    accessor: &Value,
    attr: &str,
    count: usize,
    notes: &mut Notes,
    mesh: usize,
    primitive: usize,
    target: usize,
) -> Option<Vec<Vec<f64>>> {
    let label = format!("mesh {mesh} primitive {primitive} target {target}: {attr} accessor");
    let Some(a) = accessor.as_u64().and_then(|i| file.doc["accessors"].get(i as usize)) else {
        notes.add(format!("{label} could not be read, left out"));
        return None;
    };
    let format_ok = a["type"].as_str() == Some("VEC3")
        && a["componentType"].as_u64() == Some(5126)
        && !a["normalized"].as_bool().unwrap_or(false);
    if !format_ok {
        notes.add(format!("{label} could not be read, left out"));
        return None;
    }
    let rows = match file.rows(accessor) {
        Some(rows) => rows,
        None => {
            notes.add(format!("{label} could not be read, left out"));
            return None;
        }
    };
    if rows.len() != count {
        notes.add(format!("{label} has {} values, not {count}; left out", rows.len()));
        return None;
    }
    if rows.iter().any(|r| r.len() < 3 || r.iter().take(3).any(|x| !x.is_finite())) {
        notes.add(format!("{label} has invalid values, left out"));
        return None;
    }
    Some(rows)
}

/// Reads a `weights` array against the number of morph targets, warning on a wrong count or invalid values.
fn morph_weights(value: &Value, label: &str, target_count: usize, notes: &mut Notes) -> Option<Vec<f64>> {
    if value.is_null() {
        return None;
    }
    let Some(arr) = value.as_array() else {
        notes.add(format!("{label}: weights is not an array, left out"));
        return None;
    };
    if target_count == 0 {
        if !arr.is_empty() {
            notes.add(format!("{label}: weights has {}, but there are no morph targets; left out", plural(arr.len(), "value", "values")));
        }
        return None;
    }
    if arr.len() != target_count {
        notes.add(format!(
            "{label}: weights has {}, not {target_count}; missing weights use 0",
            plural(arr.len(), "value", "values")
        ));
    }
    let mut out = vec![0.0; target_count];
    let mut invalid = 0usize;
    for (k, item) in arr.iter().take(target_count).enumerate() {
        match item.as_f64() {
            Some(v) if v.is_finite() => out[k] = v,
            _ => invalid += 1,
        }
    }
    if invalid == 1 {
        notes.add(format!("{label}: 1 weight is invalid, 0 used"));
    } else if invalid > 1 {
        notes.add(format!("{label}: {invalid} weights are invalid, 0 used"));
    }
    Some(out)
}

/// Reads `extras.targetNames` against the number of morph targets, giving None for names that need defaults.
fn morph_names(mesh: &Value, target_count: usize, label: &str, notes: &mut Notes) -> Vec<Option<String>> {
    let mut out = vec![None; target_count];
    let names = &mesh["extras"]["targetNames"];
    if names.is_null() {
        return out;
    }
    let Some(arr) = names.as_array() else {
        notes.add(format!("{label}: extras.targetNames is not an array, left out"));
        return out;
    };
    if target_count == 0 {
        if !arr.is_empty() {
            notes.add(format!("{label}: extras.targetNames has {}, but there are no morph targets; left out", plural(arr.len(), "name", "names")));
        }
        return out;
    }
    if arr.len() != target_count {
        notes.add(format!(
            "{label}: extras.targetNames has {}, not {target_count}; missing names use defaults",
            plural(arr.len(), "name", "names")
        ));
    }
    let mut invalid = 0usize;
    for (k, item) in arr.iter().take(target_count).enumerate() {
        match item.as_str() {
            Some(s) if !s.trim().is_empty() => out[k] = Some(s.to_string()),
            _ => invalid += 1,
        }
    }
    if invalid == 1 {
        notes.add(format!("{label}: 1 target name is invalid, default used"));
    } else if invalid > 1 {
        notes.add(format!("{label}: {invalid} target names are invalid, defaults used"));
    }
    out
}

#[derive(Default)]
struct MorphAccum {
    position: BTreeMap<u32, DVec3>,
    normal: Option<BTreeMap<u32, DVec3>>,
    tangent: Option<BTreeMap<u32, DVec3>>,
}

#[derive(Clone, Copy, PartialEq)]
enum WeightKind {
    Joints,
    Weights,
}

fn weight_accessor_rows(
    file: &File,
    attr: &Value,
    name: &str,
    count: usize,
    kind: WeightKind,
    notes: &mut Notes,
    mesh: usize,
    primitive: usize,
) -> Option<Vec<Vec<f64>>> {
    let unreadable = |notes: &mut Notes| {
        notes.add(format!("mesh {mesh} primitive {primitive}: {name} accessor could not be read, left out"));
    };
    let Some(a) = attr.as_u64().and_then(|i| file.doc["accessors"].get(i as usize)) else {
        unreadable(notes);
        return None;
    };
    let ty = a["type"].as_str();
    let component = a["componentType"].as_u64();
    let normalized = a["normalized"].as_bool().unwrap_or(false);
    let format_ok = match kind {
        WeightKind::Joints => ty == Some("VEC4") && matches!(component, Some(5121 | 5123)) && !normalized,
        WeightKind::Weights => ty == Some("VEC4") && (component == Some(5126) || (matches!(component, Some(5121 | 5123)) && normalized)),
    };
    if !format_ok {
        unreadable(notes);
        return None;
    }
    let rows = match file.rows(attr) {
        Some(rows) => rows,
        None => {
            unreadable(notes);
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
    if rows.iter().any(|r| r.len() < 4) {
        unreadable(notes);
        return None;
    }
    Some(rows)
}

/// Reads every `JOINTS_n`/`WEIGHTS_n` set of a primitive, validates its joint indices and weights, merges duplicate
/// joints and normalises each point's weights to one.
fn read_skin_weights(
    file: &File,
    p: &Value,
    count: usize,
    joint_count: usize,
    notes: &mut Notes,
    mesh: usize,
    primitive: usize,
) -> Vec<Vec<(u32, f64)>> {
    let attrs = p["attributes"].as_object();
    let mut joints_by_set: BTreeMap<u64, (&str, &Value)> = BTreeMap::new();
    let mut weights_by_set: BTreeMap<u64, (&str, &Value)> = BTreeMap::new();
    if let Some(attrs) = attrs {
        for (name, attr) in attrs {
            if attr.is_null() {
                continue;
            }
            if let Some(set) = indexed_attribute(name, "JOINTS_") {
                joints_by_set.insert(set, (name.as_str(), attr));
            } else if let Some(set) = indexed_attribute(name, "WEIGHTS_") {
                weights_by_set.insert(set, (name.as_str(), attr));
            }
        }
    }
    if joints_by_set.is_empty() && weights_by_set.is_empty() {
        notes.add(format!("mesh {mesh} primitive {primitive}: no JOINTS_0/WEIGHTS_0 for its skin, weights left out"));
        return vec![Vec::new(); count];
    }
    let mut used_any = false;
    let mut invalid_joints = 0usize;
    let mut invalid_weights = 0usize;
    let mut accum: Vec<BTreeMap<u32, f64>> = vec![BTreeMap::new(); count];
    let max_set = joints_by_set.keys().chain(weights_by_set.keys()).copied().max().unwrap_or(0);
    for set in 0..=max_set {
        let joint = joints_by_set.get(&set).copied();
        let weight = weights_by_set.get(&set).copied();
        match (joint, weight) {
            (None, None) => continue,
            (Some((name, _)), None) => {
                notes.add(format!("mesh {mesh} primitive {primitive}: {name} has no WEIGHTS_{set}, left out"));
                continue;
            }
            (None, Some((name, _))) => {
                notes.add(format!("mesh {mesh} primitive {primitive}: {name} has no JOINTS_{set}, left out"));
                continue;
            }
            (Some((joint_name, joint_attr)), Some((weight_name, weight_attr))) => {
                let joint_rows = weight_accessor_rows(file, joint_attr, joint_name, count, WeightKind::Joints, notes, mesh, primitive);
                let weight_rows = weight_accessor_rows(file, weight_attr, weight_name, count, WeightKind::Weights, notes, mesh, primitive);
                let (Some(joint_rows), Some(weight_rows)) = (joint_rows, weight_rows) else { continue };
                used_any = true;
                for v in 0..count {
                    for lane in 0..4 {
                        let (j, w) = (joint_rows[v][lane], weight_rows[v][lane]);
                        if !w.is_finite() || w < 0.0 {
                            invalid_weights += 1;
                            continue;
                        }
                        if w == 0.0 {
                            continue;
                        }
                        if !j.is_finite() || j < 0.0 || j.fract() != 0.0 || j >= joint_count as f64 {
                            invalid_joints += 1;
                            continue;
                        }
                        *accum[v].entry(j as u32).or_default() += w;
                    }
                }
            }
        }
    }
    if invalid_joints == 1 {
        notes.add(format!("mesh {mesh} primitive {primitive}: 1 joint index is invalid, that influence was left out"));
    } else if invalid_joints > 1 {
        notes.add(format!(
            "mesh {mesh} primitive {primitive}: {invalid_joints} joint indices are invalid, those influences were left out"
        ));
    }
    if invalid_weights == 1 {
        notes.add(format!("mesh {mesh} primitive {primitive}: 1 weight is invalid, that influence was left out"));
    } else if invalid_weights > 1 {
        notes.add(format!("mesh {mesh} primitive {primitive}: {invalid_weights} weights are invalid, those influences were left out"));
    }
    let mut out = vec![Vec::new(); count];
    let mut unweighted = 0usize;
    for (v, map) in accum.into_iter().enumerate() {
        if map.is_empty() {
            unweighted += 1;
            continue;
        }
        let mut entries: Vec<(u32, f64)> = map.into_iter().collect();
        let sum: f64 = entries.iter().map(|x| x.1).sum();
        if !sum.is_finite() || sum <= 0.0 {
            unweighted += 1;
            continue;
        }
        for x in &mut entries {
            x.1 /= sum;
        }
        entries.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out[v] = entries;
    }
    if used_any && unweighted == 1 {
        notes.add(format!("mesh {mesh} primitive {primitive}: 1 vertex has no weights, left unweighted"));
    } else if used_any && unweighted > 1 {
        notes.add(format!("mesh {mesh} primitive {primitive}: {unweighted} vertices have no weights, left unweighted"));
    }
    out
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
    base_dir: PathBuf,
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
    for (i, b) in doc["buffers"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().enumerate() {
        let bytes = match b["uri"].as_str() {
            Some(uri) if uri.starts_with("data:") => parse_data_uri(uri).map_err(|e| format!("buffer {i}: malformed data URI ({e})"))?.1,
            Some(uri) => {
                let (_, bytes) = read_external(&dir, uri).map_err(|e| format!("buffer {i} ({uri}): {e}"))?;
                bytes
            }
            // A .glb's own buffer.
            None => bin.take().unwrap_or_default(),
        };
        if let Some(declared) = b["byteLength"].as_u64() {
            if bytes.len() < declared as usize {
                return Err(format!("buffer {i}: has {} bytes, not {declared}", bytes.len()));
            }
        }
        buffers.push(bytes);
    }
    Ok(File { doc, buffers, base_dir: dir })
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

struct GltfSkin {
    joints: Vec<usize>,
    /// Inverse bind matrices in the scene's axes and centimetres, one per joint.
    ibm_scene: Vec<DMat4>,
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

    // Only the material extensions this importer applies can satisfy a required extension.
    let required: BTreeSet<String> = list(&doc["extensionsRequired"]).iter().filter_map(Value::as_str).map(str::to_string).collect();
    let unsupported_required: Vec<String> = required.iter().filter(|name| !MATERIAL_EXTENSIONS.contains(&name.as_str())).cloned().collect();
    if !unsupported_required.is_empty() {
        fail!(
            "importGltf: unsupported required extension{}: {}",
            if unsupported_required.len() == 1 { "" } else { "s" },
            unsupported_required.join(", ")
        );
    }

    let mut notes = Notes::default();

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
    let mut parent: Vec<Option<usize>> = vec![None; gltf_nodes.len()];
    for (k, n) in gltf_nodes.iter().enumerate() {
        for c in list(&n["children"]) {
            if let Some(slot) = c.as_u64().and_then(|c| parent.get_mut(c as usize)) {
                *slot = Some(k);
            }
        }
    }
    // Without a default scene keep the previous all-nodes import. Otherwise propagate membership
    // from the selected roots in the parent-first world matrix pass below.
    let mut included = vec![doc.get("scene").is_none(); gltf_nodes.len()];
    if let Some(scene) = doc.get("scene") {
        let Some(selected) = scene.as_u64().and_then(|i| doc["scenes"].get(i as usize)).filter(|s| s.is_object()) else {
            fail!("importGltf: invalid default scene {scene}");
        };
        for root in list(&selected["nodes"]) {
            let Some(i) = root.as_u64().map(|i| i as usize).filter(|&i| i < parent.len() && parent[i].is_none()) else {
                fail!("importGltf: scene {scene} has invalid root {root}");
            };
            included[i] = true;
        }
        if !included.iter().any(|&yes| yes) {
            return Ok(Value::Array(Vec::new()));
        }
    }
    let nums = |v: &Value| -> Vec<f64> { list(v).iter().filter_map(Value::as_f64).collect() };
    let local_mats: Vec<DMat4> = gltf_nodes
        .iter()
        .map(|n| {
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
            to_scene(matrix)
        })
        .collect();
    let mut node_world = vec![DMat4::IDENTITY; gltf_nodes.len()];
    let mut placed = vec![false; gltf_nodes.len()];
    let mut placed_count = 0usize;
    while placed_count < gltf_nodes.len() {
        let before = placed_count;
        for k in 0..gltf_nodes.len() {
            if placed[k] || parent[k].is_some_and(|p| p < gltf_nodes.len() && !placed[p]) {
                continue;
            }
            let world = match parent[k] {
                Some(p) if p < gltf_nodes.len() => node_world[p] * local_mats[k],
                _ => local_mats[k],
            };
            if let Some(p) = parent[k] {
                included[k] = included[p];
            }
            node_world[k] = world;
            placed[k] = true;
            placed_count += 1;
        }
        if placed_count == before {
            break;
        }
    }

    // Unsupported extensions, lights, cameras, resources and materials.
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
    for name in MATERIAL_EXTENSIONS {
        extensions.remove(*name);
    }
    let mut material_extensions = BTreeSet::new();
    for m in list(&doc["materials"]) {
        collect_extensions(&m, &mut material_extensions);
    }
    for name in &material_extensions {
        extensions.remove(name);
    }
    if !extensions.is_empty() {
        notes.add(format!("extensions not read: {}", extensions.into_iter().collect::<Vec<_>>().join(", ")));
    }

    let cameras = list(&doc["cameras"]).len().max(gltf_nodes.iter().filter(|n| n["camera"].is_u64()).count());
    if cameras > 0 {
        notes.add(format!("cameras are not read: {} left out", plural(cameras, "camera", "cameras")));
    }

    // Images, samplers and textures: image resources are decoded and cached, file nodes are shared by image and
    // sampler, and each material's channels are then bound onto its shading graph.
    let mut parsed_textures = parse_textures(&file, path, &mut notes);
    let materials: Vec<ImpMaterial> = list(&doc["materials"])
        .iter()
        .enumerate()
        .map(|(k, m)| parse_material(k, m, &mut parsed_textures, &mut notes))
        .collect();

    // File nodes are created eagerly. Drop only placements used exclusively by omitted nodes,
    // preserving shared textures and standalone resources with no material assignment.
    if included.contains(&false) {
        let texture_keys = |selected: bool| {
            let meshes: HashSet<_> = gltf_nodes.iter().zip(&included)
                .filter(|(_, keep)| **keep == selected)
                .filter_map(|(node, _)| node["mesh"].as_u64())
                .collect();
            let mut keys = HashSet::new();
            for mesh in meshes {
                for primitive in doc["meshes"][mesh as usize]["primitives"].as_array().into_iter().flatten() {
                    if let Some(mat) = primitive["material"].as_u64().and_then(|i| materials.get(i as usize)) {
                        keys.extend(mat.textures.iter().map(|t| t.key));
                    }
                }
            }
            for &(base, _, _, _, _, variant) in &parsed_textures.variants {
                if keys.contains(&variant) {
                    keys.insert(base);
                }
            }
            keys
        };
        let omitted = texture_keys(false);
        let kept = texture_keys(true);
        parsed_textures.nodes.retain(|t| !omitted.contains(&t.key) || kept.contains(&t.key));
    }

    // Skins: their joints, inverse bind matrices and skeleton roots.
    let mut parsed_skins: Vec<Option<GltfSkin>> = Vec::new();
    let ancestor_or_self = |node: usize, ancestor: usize| -> bool {
        let mut at = Some(node);
        while let Some(x) = at {
            if x == ancestor {
                return true;
            }
            at = parent.get(x).copied().flatten();
        }
        false
    };
    for (si, skin) in list(&doc["skins"]).iter().enumerate() {
        let raw_joints = list(&skin["joints"]);
        if raw_joints.is_empty() {
            notes.add(format!("skin {si}: no joints, left out"));
            parsed_skins.push(None);
            continue;
        }
        let mut joints = Vec::with_capacity(raw_joints.len());
        let mut joints_ok = true;
        for j in &raw_joints {
            match j.as_u64().filter(|&n| (n as usize) < gltf_nodes.len()) {
                Some(n) => joints.push(n as usize),
                None => {
                    notes.add(format!("skin {si}: joint index {j} is not a node, left out"));
                    joints_ok = false;
                    break;
                }
            }
        }
        if !joints_ok {
            parsed_skins.push(None);
            continue;
        }
        let mut ibm_scene = Vec::with_capacity(joints.len());
        let ibm_value = &skin["inverseBindMatrices"];
        if ibm_value.is_null() {
            // Missing inverse bind matrices are identity per glTF.
            ibm_scene.resize(joints.len(), DMat4::IDENTITY);
        } else {
            let accessor = ibm_value.as_u64().and_then(|i| doc["accessors"].get(i as usize));
            let format_ok = accessor.is_some_and(|a| {
                a["type"].as_str() == Some("MAT4")
                    && a["componentType"].as_u64() == Some(5126)
                    && !a["normalized"].as_bool().unwrap_or(false)
            });
            let mut valid = true;
            if !format_ok {
                notes.add(format!("skin {si}: inverseBindMatrices accessor could not be read, identity matrices used"));
                valid = false;
            } else {
                match file.rows(ibm_value) {
                    Some(rows) if rows.len() < joints.len() => {
                        notes.add(format!(
                            "skin {si}: inverseBindMatrices accessor has {}, not {}; identity matrices used",
                            plural(rows.len(), "matrix", "matrices"),
                            joints.len()
                        ));
                        valid = false;
                    }
                    Some(rows) if rows.iter().take(joints.len()).any(|r| r.len() < 16 || r.iter().take(16).any(|x| !x.is_finite())) => {
                        notes.add(format!("skin {si}: inverseBindMatrices accessor has invalid values, identity matrices used"));
                        valid = false;
                    }
                    Some(rows) => {
                        for r in rows.iter().take(joints.len()) {
                            let mut values = [0.0f64; 16];
                            values.copy_from_slice(&r[..16]);
                            ibm_scene.push(to_scene(DMat4::from_cols_array(&values)));
                        }
                    }
                    None => {
                        notes.add(format!("skin {si}: inverseBindMatrices accessor could not be read, identity matrices used"));
                        valid = false;
                    }
                }
            }
            if !valid {
                ibm_scene = vec![DMat4::IDENTITY; joints.len()];
            }
        }
        if let Some(skel) = skin.get("skeleton").filter(|v| !v.is_null()) {
            match skel.as_u64().filter(|&n| (n as usize) < gltf_nodes.len()) {
                Some(n) => {
                    let root = n as usize;
                    if !joints.iter().all(|&j| ancestor_or_self(j, root)) {
                        notes.add(format!("skin {si}: skeleton node {root} is not above every joint, ignored"));
                    }
                }
                None => notes.add(format!("skin {si}: skeleton node {skel} is not a node, ignored")),
            }
        }
        parsed_skins.push(Some(GltfSkin { joints, ibm_scene }));
    }

    let animations = list(&doc["animations"]).len();
    if animations > 0 {
        notes.add(format!("animation is not read: {} left out", plural(animations, "animation", "animations")));
    }

    // Primitive modes, missing positions and attributes the importer does not carry.
    let mut unsupported_attributes = BTreeSet::new();
    for (mi, mesh) in list(&doc["meshes"]).iter().enumerate() {
        let primitives = list(&mesh["primitives"]);
        for (pi, p) in primitives.iter().enumerate() {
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
    }
    if !unsupported_attributes.is_empty() {
        notes.add(format!("vertex attributes not read: {}", unsupported_attributes.into_iter().collect::<Vec<_>>().join(", ")));
    }

    let mesh_of = |index: usize, skin_joint_count: Option<usize>, node_weights: Option<&Value>, node_label: &str, notes: &mut Notes| -> Option<ImpMesh> {
        let mesh_value = &doc["meshes"][index];
        let primitives = list(&mesh_value["primitives"]);
        let mut out = ImpMesh::default();
        let mut morph_acc: Vec<MorphAccum> = Vec::new();
        let mut primitive_target_counts: Vec<(usize, usize)> = Vec::new();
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
            let raw_targets: &[Value] = match p.get("targets") {
                None => &[],
                Some(v) if v.is_null() => &[],
                Some(Value::Array(a)) => a.as_slice(),
                Some(_) => {
                    notes.add(format!("mesh {index} primitive {pi}: targets is not an array, left out"));
                    &[]
                }
            };
            primitive_target_counts.push((pi, raw_targets.len()));
            if raw_targets.len() > morph_acc.len() {
                morph_acc.resize_with(raw_targets.len(), MorphAccum::default);
            }
            for (ti, t) in raw_targets.iter().enumerate() {
                if !t.is_object() {
                    notes.add(format!("mesh {index} primitive {pi}: target {ti} is not an object, left out"));
                    continue;
                }
                let Some(target_attrs) = t.as_object() else { continue };
                for (attr, accessor) in target_attrs {
                    match attr.as_str() {
                        "POSITION" => {
                            if let Some(rows) = morph_accessor_rows(&file, accessor, "POSITION", count, notes, index, pi, ti) {
                                for (v, r) in rows.iter().enumerate() {
                                    let d = basis.transform_vector3(DVec3::new(r[0], r[1], r[2])) * SCALE;
                                    if d.length_squared() > 0.0 {
                                        morph_acc[ti].position.insert(base + v as u32, d);
                                    }
                                }
                            }
                        }
                        "NORMAL" => {
                            if p["attributes"]["NORMAL"].as_u64().is_none() {
                                notes.add(format!("mesh {index} primitive {pi} target {ti}: NORMAL delta has no base NORMAL, left out"));
                                continue;
                            }
                            if let Some(rows) = morph_accessor_rows(&file, accessor, "NORMAL", count, notes, index, pi, ti) {
                                let map = morph_acc[ti].normal.get_or_insert_with(BTreeMap::new);
                                for (v, r) in rows.iter().enumerate() {
                                    let d = basis.transform_vector3(DVec3::new(r[0], r[1], r[2]));
                                    if d.length_squared() > 0.0 {
                                        map.insert(base + v as u32, d);
                                    }
                                }
                            }
                        }
                        "TANGENT" => {
                            if p["attributes"]["TANGENT"].as_u64().is_none() {
                                notes.add(format!("mesh {index} primitive {pi} target {ti}: TANGENT delta has no base TANGENT, left out"));
                                continue;
                            }
                            if let Some(rows) = morph_accessor_rows(&file, accessor, "TANGENT", count, notes, index, pi, ti) {
                                let map = morph_acc[ti].tangent.get_or_insert_with(BTreeMap::new);
                                for (v, r) in rows.iter().enumerate() {
                                    let d = basis.transform_vector3(DVec3::new(r[0], r[1], r[2]));
                                    if d.length_squared() > 0.0 {
                                        map.insert(base + v as u32, d);
                                    }
                                }
                            }
                        }
                        other => {
                            notes.add(format!("mesh {index} primitive {pi} target {ti}: {other} delta is not read, left out"));
                        }
                    }
                }
            }
            if let Some(joint_count) = skin_joint_count {
                out.weights.extend(read_skin_weights(&file, p, count, joint_count, notes, index, pi));
            }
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
        let max_targets = primitive_target_counts.iter().map(|x| x.1).max().unwrap_or(0).max(morph_acc.len());
        for &(pi, count) in &primitive_target_counts {
            if count != max_targets {
                notes.add(format!(
                    "mesh {index} primitive {pi}: has {}, not {max_targets}; missing targets are zero",
                    plural(count, "morph target", "morph targets")
                ));
            }
        }
        let has_names = !mesh_value["extras"]["targetNames"].is_null();
        let has_weights = !mesh_value["weights"].is_null();
        let has_node_weights = node_weights.is_some_and(|v| !v.is_null());
        if max_targets > 0 || has_names || has_weights || has_node_weights {
            let label = format!("mesh {index}");
            let mut names = morph_names(mesh_value, max_targets, &label, notes);
            let mesh_weights = morph_weights(&mesh_value["weights"], &label, max_targets, notes);
            let weights = match node_weights {
                Some(v) if !v.is_null() => morph_weights(v, node_label, max_targets, notes).or(mesh_weights),
                _ => mesh_weights,
            };
            if max_targets > 0 {
                names.resize(morph_acc.len(), None);
                let mut weights = weights.unwrap_or_else(|| vec![0.0; morph_acc.len()]);
                weights.resize(morph_acc.len(), 0.0);
                let targets = morph_acc
                    .into_iter()
                    .map(|a| ImpMorphTarget {
                        deltas: a.position.into_iter().collect(),
                        normal_deltas: a.normal.map(|m| m.into_iter().collect()),
                        tangent_deltas: a.tangent.map(|m| m.into_iter().collect()),
                    })
                    .collect();
                out.morph = Some(ImpMorphData { names, weights, targets });
            }
        }
        (!out.sizes.is_empty()).then_some(out)
    };
    let mut joints = vec![false; gltf_nodes.len()];
    for skin in parsed_skins.iter().flatten() {
        for &j in &skin.joints {
            joints[j] = true;
        }
    }
    // Keep file indices for lookups and diagnostics. build_all expects compact indices, including
    // forward references to parents and joints that appear after their meshes.
    let mut index = vec![None; gltf_nodes.len()];
    for (new, old) in (0..gltf_nodes.len()).filter(|&i| included[i]).enumerate() {
        index[old] = Some(new);
    }
    let mut nodes = Vec::new();
    let mut extras = Extras { textures: parsed_textures.nodes, ..Default::default() };
    for (k, n) in gltf_nodes.iter().enumerate() {
        let Some(id) = index[k] else { continue };
        let name = n["name"].as_str().map_or_else(|| format!("node{}", k + 1), str::to_string);
        let mut skin_joint_count = None;
        let mut node_skin = None;
        if let Some(skin_value) = n.get("skin").filter(|v| !v.is_null()) {
            match skin_value.as_u64().map(|i| i as usize) {
                Some(si) if si < parsed_skins.len() => {
                    if let Some(sk) = &parsed_skins[si] {
                        if n["mesh"].as_u64().is_none() {
                            notes.add(format!("node {k} ({name}): skin without a mesh, ignored"));
                        } else if let Some(influences) = sk.joints.iter().map(|&j| index[j]).collect::<Option<Vec<_>>>() {
                            skin_joint_count = Some(sk.joints.len());
                            node_skin = Some((sk, influences));
                        } else {
                            notes.add(format!("node {k} ({name}): skin {si} has joints outside the default scene, left unbound"));
                        }
                    }
                }
                Some(si) => notes.add(format!("node {k} ({name}): skin {si} does not exist, left unbound")),
                None => notes.add(format!("node {k} ({name}): skin index {skin_value} is invalid, left unbound")),
            }
        }
        let node_label = format!("node {k} ({name})");
        let mut mesh = n["mesh"].as_u64().and_then(|m| mesh_of(m as usize, skin_joint_count, n.get("weights"), &node_label, &mut notes));
        if let Some(m) = &mut mesh {
            if let Some(morph) = m.morph.take() {
                let targets = morph
                    .targets
                    .into_iter()
                    .enumerate()
                    .map(|(i, t)| (morph.names.get(i).cloned().flatten(), t))
                    .collect();
                extras.blends.push(ImpBlend { mesh: id, targets, weights: morph.weights });
            }
        }
        let parent_id = parent[k].and_then(|p| index[p]);
        nodes.push(ImpNode { name, parent: parent_id, joint: joints[k], matrix: local_mats[k], mesh, parts: None, existing: None });
        if let Some((sk, influences)) = node_skin {
            let geom = node_world[k];
            let geom_inv = if geom.determinant().abs() > 1e-15 {
                let inv = geom.inverse();
                if inv.is_finite() { inv } else { DMat4::IDENTITY }
            } else {
                DMat4::IDENTITY
            };
            for (slot, &joint_node) in sk.joints.iter().enumerate() {
                let joint_id = influences[slot];
                if extras.bind_pose.iter().any(|x| x.0 == joint_id) {
                    continue;
                }
                let ibm = sk.ibm_scene[slot];
                // glTF ignores the skinned mesh node and its ancestors, so an inverse bind matrix maps skin/world
                // space to joint bind space and its inverse is the joint's bind world matrix by itself.
                let bind_world = if ibm.determinant().abs() > 1e-15 {
                    let inv = ibm.inverse();
                    if inv.is_finite() { inv } else { node_world[joint_node] }
                } else {
                    node_world[joint_node]
                };
                extras.bind_pose.push((joint_id, bind_world));
            }
            if let Some(mesh) = &nodes[id].mesh {
                let weights = mesh.weights.clone();
                if weights.len() == mesh.points.len() && weights.iter().any(|w| !w.is_empty()) {
                    // The skin deforms glTF skin/world-space positions as `joint * inverseBind * position` without
                    // the mesh node or ancestor transforms. Aztek's skinCluster works in mesh-local space and its
                    // output then passes through the mesh node's world matrix, so store the node's world matrix as
                    // `geom` and fold its inverse into `bind_pre`; the effective skin matrix and exported inverse
                    // bind matrices stay exactly the glTF ones.
                    let bind_pre: Vec<DMat4> = sk.ibm_scene.iter().map(|ibm| *ibm * geom_inv).collect();
                    extras.skins.push(ImpSkin {
                        mesh: id,
                        influences,
                        bind_pre,
                        geom,
                        weights,
                        normalize: true,
                    });
                }
            }
        }
    }
    if nodes.is_empty() {
        fail!("importGltf: the file has no nodes");
    }
    s.graph.open_chunk("Import glTF");
    let made = build_all(s, nodes, materials, extras);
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
             meshes with POSITION, NORMAL, TANGENT, COLOR_0 and every TEXCOORD set, morph targets as blendShape \
             targets with their names and default weights, skins with every JOINTS/WEIGHTS set, bind matrices and bind \
             pose, and metallic-roughness materials as standard surfaces (base colour texture and factor, packed \
             metallic-roughness B/G channels and factors, tangent-space normal map and scale, occlusion attribute and \
             strength, emissive factor/texture and KHR_materials_emissive_strength, alpha OPAQUE/MASK/BLEND with \
             cutoff, doubleSided, KHR_texture_transform including rotation, KHR_materials_unlit and clearcoat, \
             transmission, IOR, specular, sheen and anisotropy extensions), or surfaceShader for unlit. Core images \
             from relative files beside the glTF, data URIs and .glb bufferViews are decoded as PNG or JPEG and cached \
             as image files; samplers and textures are shared and missing, unreadable and unsupported resources are \
             reported. Core accessors with byteStride, normalized integer components and sparse overrides are read; \
             point and line primitives are reported and left out. Lengths come in as centimetres and the file's Y up \
             becomes the scene's up axis (-upAxis says otherwise). Animation, cameras and lights are not read; \
             unsupported or lossy material mappings are reported deterministically. Returns the top nodes made.",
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


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn samplers_parse_wrap_modes_and_filters_with_deterministic_warnings() {
        let mut notes = Notes::default();
        let sampler = parse_sampler(
            &json!({"name": "mirror", "wrapS": 33648, "wrapT": 33071, "magFilter": 9728, "minFilter": 9985}),
            0,
            &mut notes,
        );
        assert_eq!(sampler.name.as_deref(), Some("mirror"));
        assert_eq!(sampler.wrap_s, GltfWrap::MirroredRepeat);
        assert_eq!(sampler.wrap_t, GltfWrap::ClampToEdge);
        assert_eq!(sampler.mag_filter, Some(GltfMagFilter::Nearest));
        assert_eq!(sampler.min_filter, Some(GltfMinFilter::LinearMipmapNearest));
        assert!(sampler.wrap_s.mirrors() && sampler.wrap_s.wraps());
        assert!(!sampler.wrap_t.wraps());
        assert!(notes.list.is_empty(), "{:?}", notes.list);

        let defaults = parse_sampler(&json!({}), 1, &mut notes);
        assert_eq!(defaults, GltfSampler::default());
        assert_eq!(defaults.wrap_s, GltfWrap::Repeat);
        assert_eq!(defaults.wrap_t, GltfWrap::Repeat);
        assert_eq!(defaults.mag_filter, None);
        assert_eq!(defaults.min_filter, None);

        let bad = parse_sampler(&json!({"wrapS": 1234, "wrapT": 4321, "magFilter": 1, "minFilter": 2}), 2, &mut notes);
        assert_eq!(bad.wrap_s, GltfWrap::Repeat);
        assert_eq!(bad.wrap_t, GltfWrap::Repeat);
        assert_eq!(bad.mag_filter, None);
        assert_eq!(bad.min_filter, None);
        assert_eq!(
            notes.list,
            [
                "sampler 2: unsupported wrapS 1234, repeat used",
                "sampler 2: unsupported wrapT 4321, repeat used",
                "sampler 2: unsupported magFilter 1, left out",
                "sampler 2: unsupported minFilter 2, left out",
            ]
        );
        assert_eq!(GltfMagFilter::Linear.code(), 9729);
        assert_eq!(GltfMinFilter::LinearMipmapLinear.code(), 9987);
        assert_eq!(GltfWrap::Repeat.code(), 10497);
    }

    #[test]
    fn texture_transform_converts_gltf_uvs_to_place2d_offsets_and_rotation() {
        let plain = gltf_to_aztek_transform(&GltfTexTransform::default());
        assert_eq!(plain, ([1.0, 1.0], [0.0, 0.0], 0.0));
        let scaled = gltf_to_aztek_transform(&GltfTexTransform { scale: [2.0, 3.0], offset: [0.0, 0.0], rotation: 0.0 });
        assert_eq_f64(scaled.0, [2.0, 3.0]);
        assert_eq_f64(scaled.1, [0.0, -2.0]);
        assert_eq!(scaled.2, 0.0);
        let rotated = gltf_to_aztek_transform(&GltfTexTransform { scale: [2.0, 3.0], offset: [0.1, 0.2], rotation: 0.5 });
        assert_eq_f64(rotated.0, [2.0, 3.0]);
        assert_eq_f64(rotated.1, [0.005139313662589989, -2.428495446874569]);
        assert!((rotated.2.to_radians() - 0.5).abs() < 1e-12);
    }

    fn assert_eq_f64(got: [f64; 2], want: [f64; 2]) {
        assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9, "{got:?} against {want:?}");
    }

    #[test]
    fn relative_uris_are_percent_decoded_and_cannot_leave_the_gltf_folder() {
        let dir = std::env::temp_dir().join(format!("aztek_gltf_uri_test_{}", std::process::id()));
        let base = dir.join("asset");
        std::fs::create_dir_all(base.join("textures")).unwrap();
        std::fs::write(base.join("textures/my image.png"), b"x").unwrap();
        std::fs::write(dir.join("outside.png"), b"x").unwrap();

        let found = resolve_relative_uri(&base, "textures/my%20image.png").unwrap();
        assert_eq!(found, aztek_core::paths::normalize(&base.join("textures/my image.png")));
        assert_eq!(resolve_relative_uri(&base, "textures/../textures/my%20image.png").unwrap(), found);
        assert_eq!(resolve_relative_uri(&base, "../outside.png").unwrap_err(), "outside the glTF folder");
        assert_eq!(resolve_relative_uri(&base, "/tmp/outside.png").unwrap_err(), "absolute URI is not read");
        assert_eq!(resolve_relative_uri(&base, "https://example.com/a.png").unwrap_err(), "unsupported URI scheme");
        assert_eq!(resolve_relative_uri(&base, "textures/%ZZ.png").unwrap_err(), "invalid percent escape");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn data_uris_decode_base64_and_plain_payloads() {
        let (mime, bytes) = parse_data_uri("data:image/png;base64,AAECAw==").unwrap();
        assert_eq!(mime.as_deref(), Some("image/png"));
        assert_eq!(bytes, [0, 1, 2, 3]);
        let (mime, bytes) = parse_data_uri("data:application/octet-stream,%00%41%ff").unwrap();
        assert_eq!(mime.as_deref(), Some("application/octet-stream"));
        assert_eq!(bytes, [0, 65, 255]);
        assert!(parse_data_uri("data:image/png;base64,****").is_err());
        assert!(parse_data_uri("data:image/png").is_err());
        assert!(unbase64("AAAA====").is_err());
    }
}
