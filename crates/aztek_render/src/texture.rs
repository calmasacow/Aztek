//! Image textures: loaded on first use by whichever render thread asks, kept as a mip pyramid, shared by every material
//! that names the same file and colour space. UDIM and UV tile tokens pick a file per tile. A memory limit drops the
//! finest levels of new images once it is reached, so a scene that doesn't fit renders with softer textures rather than
//! failing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use glam::{Vec2, Vec4};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ColorSpace {
    /// The sRGB curve over Rec.709 primaries.
    #[default]
    Srgb,
    /// Linear Rec.709.
    Linear,
    /// Data, never converted: normal maps, roughness, masks.
    Raw,
    /// Any other space OCIO's config knows, by its canonical name there (ACEScg, ACES2065-1, Rec.2020, P3, gamma
    /// curves and the like).
    Ocio(&'static str),
}

/// What a space is converted into at load: the rendering space of the colour management in force (`color`). With it off
/// nothing is converted.
fn ocio_config() -> Option<Arc<ocio::Config>> {
    crate::color::builtin()
}

/// The conversion from a space of the built-in config into linear Rec.709, to tell what a space is.
fn ocio_to_rec709(name: &str) -> Option<ocio::CpuProcessor> {
    ocio_config().and_then(|c| c.get_processor(name, crate::color::LINEAR_REC709).ok()).map(|p| p.default_cpu_processor())
}

/// What a name the config knows comes to: Linear when it converts to linear Rec.709 unchanged, Srgb when it is the sRGB
/// curve over Rec.709, an Ocio space otherwise. None for a name the config doesn't have. The reference's default
/// config's names are read as the built-in config's.
fn ocio_classify(s: &str) -> Option<ColorSpace> {
    static SEEN: OnceLock<Mutex<HashMap<String, Option<ColorSpace>>>> = OnceLock::new();
    let seen = SEEN.get_or_init(Default::default);
    if let Some(c) = seen.lock().unwrap().get(s) {
        return *c;
    }
    let found = (|| {
        let config = ocio_config()?;
        let canonical = config.canonical_name(crate::color::reference_space(s));
        if canonical.is_empty() {
            return None;
        }
        let cs = config.get_color_space(canonical)?;
        if cs.is_data() {
            return Some(ColorSpace::Raw);
        }
        let p = ocio_to_rec709(canonical)?;
        let probe = [0.0f32, 0.02, 0.18, 0.5, 0.9];
        let (mut same, mut curve) = (true, true);
        for (i, &a) in probe.iter().enumerate() {
            let mut px = [a, probe[(i + 2) % probe.len()], probe[(i + 4) % probe.len()]];
            let before = px;
            p.apply_rgb(&mut px);
            for k in 0..3 {
                same &= (px[k] - before[k]).abs() < 1e-4;
                curve &= (px[k] - srgb_to_linear(before[k])).abs() < 1e-3;
            }
        }
        Some(if same {
            ColorSpace::Linear
        } else if curve {
            ColorSpace::Srgb
        } else {
            ColorSpace::Ocio(Box::leak(canonical.to_string().into_boxed_str()))
        })
    })();
    seen.lock().unwrap().insert(s.to_string(), found);
    found
}

impl ColorSpace {
    /// The reference's and OCIO's names, read tolerantly: a name OCIO's studio config has goes by what it converts to,
    /// any other by the words in it.
    pub fn parse(s: &str) -> ColorSpace {
        let l = s.to_ascii_lowercase();
        if l.contains("raw") || l == "utility - raw" || l == "data" || l == "non-color" {
            return ColorSpace::Raw;
        }
        if let Some(c) = ocio_classify(s.trim()) {
            return c;
        }
        if l.contains("linear") || l.contains("acescg") || l.contains("aces2065") {
            ColorSpace::Linear
        } else {
            ColorSpace::Srgb
        }
    }
}

impl serde::Serialize for ColorSpace {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            ColorSpace::Srgb => s.serialize_str("Srgb"),
            ColorSpace::Linear => s.serialize_str("Linear"),
            ColorSpace::Raw => s.serialize_str("Raw"),
            ColorSpace::Ocio(name) => {
                use serde::ser::SerializeMap;
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry("Ocio", name)?;
                m.end()
            }
        }
    }
}

impl<'de> serde::Deserialize<'de> for ColorSpace {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        enum Named {
            Ocio(String),
        }
        #[derive(serde::Deserialize)]
        #[serde(untagged)]
        enum Written {
            Plain(String),
            Named(Named),
        }
        Ok(match Written::deserialize(d)? {
            Written::Plain(x) => match x.as_str() {
                "Srgb" => ColorSpace::Srgb,
                "Linear" => ColorSpace::Linear,
                "Raw" => ColorSpace::Raw,
                other => ColorSpace::parse(other),
            },
            Written::Named(Named::Ocio(name)) => ColorSpace::parse(&name),
        })
    }
}

#[inline]
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn srgb_lut() -> &'static [f32; 256] {
    static LUT: OnceLock<[f32; 256]> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut t = [0.0; 256];
        for (i, v) in t.iter_mut().enumerate() {
            *v = srgb_to_linear(i as f32 / 255.0);
        }
        t
    })
}

#[derive(Clone, Debug)]
enum Texels {
    /// Eight bits, decoded through the sRGB curve when `srgb`.
    U8(Vec<[u8; 4]>),
    F32(Vec<[f32; 4]>),
}

#[derive(Clone, Debug)]
struct Level {
    w: u32,
    h: u32,
    texels: Texels,
    /// Bits per channel of the file this level was read from.
    source_depth: u8,
}

#[derive(Debug)]
pub struct Image {
    levels: Vec<Level>,
    srgb: bool,
    /// Linear Rec.709 into the rendering space, for texels kept as they were read and converted as they are sampled.
    to_render: Option<glam::Mat3>,
    pub has_alpha: bool,
    pub width: u32,
    pub height: u32,
    /// Bits per channel of the source file.
    pub source_depth: u8,
    pub bytes: usize,
}

impl Level {
    #[inline]
    fn fetch(&self, x: i32, y: i32, srgb: bool) -> Vec4 {
        let x = x.rem_euclid(self.w as i32) as usize;
        let y = y.rem_euclid(self.h as i32) as usize;
        let i = y * self.w as usize + x;
        match &self.texels {
            Texels::U8(t) => {
                let p = t[i];
                if srgb {
                    let l = srgb_lut();
                    Vec4::new(l[p[0] as usize], l[p[1] as usize], l[p[2] as usize], p[3] as f32 / 255.0)
                } else {
                    Vec4::new(p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32) / 255.0
                }
            }
            Texels::F32(t) => Vec4::from_array(t[i]),
        }
    }

    fn bilinear(&self, uv: Vec2, srgb: bool) -> Vec4 {
        // Image rows go down, V goes up.
        let x = uv.x * self.w as f32 - 0.5;
        let y = (1.0 - uv.y) * self.h as f32 - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let (x0, y0) = (x0 as i32, y0 as i32);
        let a = self.fetch(x0, y0, srgb);
        let b = self.fetch(x0 + 1, y0, srgb);
        let c = self.fetch(x0, y0 + 1, srgb);
        let d = self.fetch(x0 + 1, y0 + 1, srgb);
        a.lerp(b, fx).lerp(c.lerp(d, fx), fy)
    }

    fn half(&self, srgb: bool) -> Level {
        let w = (self.w / 2).max(1);
        let h = (self.h / 2).max(1);
        let mut acc = vec![Vec4::ZERO; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let (x2, y2) = (x as i32 * 2, y as i32 * 2);
                let s = self.fetch(x2, y2, srgb) + self.fetch((x2 + 1).min(self.w as i32 - 1), y2, srgb) + self.fetch(x2, (y2 + 1).min(self.h as i32 - 1), srgb) + self.fetch((x2 + 1).min(self.w as i32 - 1), (y2 + 1).min(self.h as i32 - 1), srgb);
                acc[(y * w + x) as usize] = s * 0.25;
            }
        }
        let texels = match &self.texels {
            Texels::U8(_) => Texels::U8(
                acc.iter()
                    .map(|v| {
                        let e = |c: f32| if srgb { linear_to_srgb(c) } else { c };
                        let q = |c: f32| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                        [q(e(v.x)), q(e(v.y)), q(e(v.z)), q(v.w)]
                    })
                    .collect(),
            ),
            Texels::F32(_) => Texels::F32(acc.iter().map(|v| v.to_array()).collect()),
        };
        Level { w, h, texels, source_depth: self.source_depth }
    }

    fn bytes(&self) -> usize {
        (self.w * self.h) as usize * if matches!(self.texels, Texels::U8(_)) { 4 } else { 16 }
    }
}

impl Image {
    fn from_level(base: Level, srgb: bool, has_alpha: bool, budget_left: Option<usize>) -> Image {
        let (width, height) = (base.w, base.h);
        let source_depth = base.source_depth;
        let mut levels = vec![base];
        while levels.last().is_some_and(|l| l.w > 1 || l.h > 1) {
            let next = levels.last().unwrap().half(srgb);
            levels.push(next);
        }
        // Over the memory limit: drop finest levels while the image stays at least 256 across.
        if let Some(left) = budget_left {
            while levels.len() > 1 && levels.iter().map(Level::bytes).sum::<usize>() > left && levels[0].w.max(levels[0].h) > 256 {
                levels.remove(0);
            }
        }
        let bytes = levels.iter().map(Level::bytes).sum();
        Image { levels, srgb, to_render: None, has_alpha, width, height, source_depth, bytes }
    }

    /// A new image of `out_w` by `out_h` texels, each looked up in this one at `map(uv)`: both in UV with V up. The
    /// result is in the rendering space already, kept as floats.
    pub fn resampled(&self, out_w: u32, out_h: u32, map: impl Fn(Vec2) -> Vec2) -> Image {
        let mut px = Vec::with_capacity((out_w * out_h) as usize);
        for y in 0..out_h {
            for x in 0..out_w {
                // Rows go down, V goes up.
                let uv = Vec2::new((x as f32 + 0.5) / out_w as f32, 1.0 - (y as f32 + 0.5) / out_h as f32);
                px.push(self.sample(map(uv), 0.0).to_array());
            }
        }
        let level = Level { w: out_w, h: out_h, texels: Texels::F32(px), source_depth: self.source_depth };
        Image::from_level(level, false, self.has_alpha, None)
    }

    /// Filtered lookup: `width` is the footprint in UV units, picking the level.
    pub fn sample(&self, uv: Vec2, width: f32) -> Vec4 {
        let size = self.width.max(self.height) as f32;
        let lod = (width.max(1e-8) * size).log2().max(0.0);
        // Levels dropped for memory shift the index.
        let shift = (size / self.levels[0].w.max(self.levels[0].h) as f32).log2().max(0.0);
        let l = (lod - shift).max(0.0);
        let i = (l.floor() as usize).min(self.levels.len() - 1);
        let f = l - l.floor();
        let a = self.levels[i].bilinear(uv, self.srgb);
        let c = if f < 1e-3 || i + 1 >= self.levels.len() { a } else { a.lerp(self.levels[i + 1].bilinear(uv, self.srgb), f) };
        match &self.to_render {
            Some(m) => (*m * c.truncate()).extend(c.w),
            None => c,
        }
    }
}

/// A picture as 8 bit pixels for showing: OpenEXR through the view transform.
pub fn picture_rgba8(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let (level, ..) = read_level(path)?;
    let texels: Vec<[u8; 4]> = match level.texels {
        Texels::U8(t) => t,
        Texels::F32(t) => {
            let px: Vec<Vec4> = t.into_iter().map(Vec4::from_array).collect();
            crate::color::current().view(&px, 0.0).iter().map(|p| p.to_array().map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)).collect()
        }
    };
    Ok((level.w, level.h, texels.into_iter().flatten().collect()))
}

/// The pixels of an OpenEXR file's first layer, as they are written, top row first. A layer with no R, G or B shows its
/// luminance (Y), or its depth (Z) without that, as grey.
pub struct ExrPixels {
    pub width: u32,
    pub height: u32,
    pub texels: Vec<[f32; 4]>,
    /// Bits in a channel of the file.
    pub source_depth: u8,
    pub has_alpha: bool,
}

pub fn exr_pixels(path: &Path) -> Result<ExrPixels, String> {
    use exr::prelude::*;
    let image = read_first_flat_layer_from_file(path).map_err(|e| e.to_string())?;
    let layer = image.layer_data;
    let (w, h) = (layer.size.width(), layer.size.height());
    let mut px = vec![[0.0f32, 0.0, 0.0, 1.0]; w * h];
    let mut source_depth = 0u8;
    let names: Vec<String> = layer.channel_data.list.iter().map(|c| c.name.to_string()).collect();
    let has = |n: &str| names.iter().any(|x| x == n);
    let scalar = if has("R") || has("G") || has("B") {
        None
    } else {
        ["Y", "Z"].into_iter().find(|n| has(n))
    };
    for (channel, name) in layer.channel_data.list.iter().zip(&names) {
        let depth = match &channel.sample_data {
            FlatSamples::F16(_) => 16,
            FlatSamples::F32(_) => 32,
            FlatSamples::U32(_) => 32,
        };
        source_depth = source_depth.max(depth);
        let into = match name.as_str() {
            "R" => 0..1,
            "G" => 1..2,
            "B" => 2..3,
            "A" => 3..4,
            n if scalar == Some(n) => 0..3,
            _ => continue,
        };
        for (p, v) in px.iter_mut().zip(channel.sample_data.values_as_f32()) {
            p[into.clone()].fill(v);
        }
    }
    let has_alpha = px.iter().any(|p| p[3] < 1.0);
    Ok(ExrPixels { width: w as u32, height: h as u32, texels: px, source_depth, has_alpha })
}

/// Reads an image file into its finest level. Eight bit images stay eight bit; others become floats.
fn read_level(path: &Path) -> Result<(Level, bool, bool), String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "exr" {
        let p = exr_pixels(path)?;
        return Ok((Level { w: p.width, h: p.height, texels: Texels::F32(p.texels), source_depth: p.source_depth }, true, p.has_alpha));
    }
    let reader = image::ImageReader::open(path).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?;
    let img = reader.decode().map_err(|e| e.to_string())?;
    let declares_alpha = img.color().has_alpha();
    let source_depth = match &img {
        image::DynamicImage::ImageLuma8(_) | image::DynamicImage::ImageLumaA8(_) | image::DynamicImage::ImageRgb8(_) | image::DynamicImage::ImageRgba8(_) => 8,
        image::DynamicImage::ImageLuma16(_) | image::DynamicImage::ImageLumaA16(_) | image::DynamicImage::ImageRgb16(_) | image::DynamicImage::ImageRgba16(_) => 16,
        image::DynamicImage::ImageRgb32F(_) | image::DynamicImage::ImageRgba32F(_) => 32,
        _ => 32,
    };
    let float = source_depth > 8;
    let (w, h) = (img.width(), img.height());
    if float {
        let px: Vec<[f32; 4]> = img.into_rgba32f().pixels().map(|p| p.0).collect();
        let has_alpha = declares_alpha && px.iter().any(|p| p[3] < 1.0);
        Ok((Level { w, h, texels: Texels::F32(px), source_depth }, true, has_alpha))
    } else {
        let px: Vec<[u8; 4]> = img.into_rgba8().pixels().map(|p| p.0).collect();
        let has_alpha = declares_alpha && px.iter().any(|p| p[3] != 255);
        Ok((Level { w, h, texels: Texels::U8(px), source_depth }, false, has_alpha))
    }
}

/// Which tokens a texture path carries.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TilePattern {
    None,
    /// `<udim>`: 1001 + u + 10 v.
    Udim,
    /// `<uvtile>`: `u1_v1` for the first tile.
    UvTile,
}

/// A texture as a material names it: a path, maybe with tile tokens, and a colour space.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
pub struct TextureKey {
    pub path: String,
    pub space: ColorSpace,
}

impl TextureKey {
    pub fn pattern(&self) -> TilePattern {
        let l = self.path.to_ascii_lowercase();
        if l.contains("<udim>") {
            TilePattern::Udim
        } else if l.contains("<uvtile>") {
            TilePattern::UvTile
        } else {
            TilePattern::None
        }
    }

    /// The file for the tile a UV falls in.
    pub fn tile_path(&self, uv: Vec2) -> String {
        let (tu, tv) = (uv.x.floor() as i32, uv.y.floor() as i32);
        let replace = |s: &str, token: &str, by: &str| {
            let low = s.to_ascii_lowercase();
            match low.find(token) {
                Some(i) => format!("{}{}{}", &s[..i], by, &s[i + token.len()..]),
                None => s.to_string(),
            }
        };
        match self.pattern() {
            TilePattern::None => self.path.clone(),
            TilePattern::Udim => replace(&self.path, "<udim>", &(1001 + tu.clamp(0, 9) + 10 * tv.max(0)).to_string()),
            TilePattern::UvTile => replace(&self.path, "<uvtile>", &format!("u{}_v{}", tu + 1, tv + 1)),
        }
    }
}

type Slot = Arc<OnceLock<Option<Arc<Image>>>>;

#[derive(Default)]
pub struct TextureCache {
    slots: RwLock<HashMap<(String, ColorSpace), Slot>>,
    /// The colour management the images were converted under: another one reads them again.
    generation: AtomicU64,
    pub bytes: AtomicUsize,
    /// Megabytes; 0 is no limit.
    pub budget_mb: AtomicUsize,
    pub warnings: Mutex<Vec<String>>,
    pub loaded: AtomicUsize,
}

impl std::fmt::Debug for TextureCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TextureCache({} bytes)", self.bytes.load(Ordering::Relaxed))
    }
}

impl TextureCache {
    pub fn new(budget_mb: usize) -> TextureCache {
        let c = TextureCache::default();
        c.budget_mb.store(budget_mb, Ordering::Relaxed);
        c
    }

    fn slot(&self, path: &str, space: ColorSpace, generation: u64) -> Slot {
        if self.generation.swap(generation, Ordering::SeqCst) != generation {
            self.slots.write().unwrap().clear();
            self.bytes.store(0, Ordering::Relaxed);
        }
        let key = (path.to_string(), space);
        if let Some(s) = self.slots.read().unwrap().get(&key) {
            return s.clone();
        }
        self.slots.write().unwrap().entry(key).or_default().clone()
    }

    /// The image of a file, loaded at the first ask, in the rendering space of the colour management in force. None for
    /// a file that won't read, warned once.
    pub fn image(&self, path: &str, space: ColorSpace) -> Option<Arc<Image>> {
        let cm = crate::color::current();
        let slot = self.slot(path, space, cm.inputs);
        slot.get_or_init(|| match read_level(Path::new(path)) {
            Ok((level, float, has_alpha)) => {
                // With colour management off nothing is converted: every texel is read as it is.
                let space = if cm.enabled() { space } else { ColorSpace::Raw };
                // Another space: every texel into the rendering space through OCIO, kept as floats.
                let level = match space {
                    ColorSpace::Ocio(name) => match cm.to_rendering(name) {
                        Some(p) => {
                            let mut px: Vec<[f32; 4]> = match level.texels {
                                Texels::F32(px) => px,
                                Texels::U8(px) => px.into_iter().map(|p| p.map(|c| c as f32 / 255.0)).collect(),
                            };
                            for t in &mut px {
                                let mut rgb = [t[0], t[1], t[2]];
                                p.apply_rgb(&mut rgb);
                                t[..3].copy_from_slice(&rgb);
                            }
                            Level { w: level.w, h: level.h, texels: Texels::F32(px), source_depth: level.source_depth }
                        }
                        None => {
                            self.warnings.lock().unwrap().push(format!("{path}: no conversion from colour space {name}, read as it is"));
                            level
                        }
                    },
                    _ => level,
                };
                let srgb = space == ColorSpace::Srgb && !float;
                // Float images in sRGB space are decoded at load.
                let level = if space == ColorSpace::Srgb && float {
                    match level.texels {
                        Texels::F32(px) => Level { w: level.w, h: level.h, texels: Texels::F32(px.into_iter().map(|p| [srgb_to_linear(p[0]), srgb_to_linear(p[1]), srgb_to_linear(p[2]), p[3]]).collect()), source_depth: level.source_depth },
                        t => Level { w: level.w, h: level.h, texels: t, source_depth: level.source_depth },
                    }
                } else {
                    level
                };
                let budget = self.budget_mb.load(Ordering::Relaxed) * 1024 * 1024;
                let left = if budget == 0 { None } else { Some(budget.saturating_sub(self.bytes.load(Ordering::Relaxed))) };
                let mut img = Image::from_level(level, srgb, has_alpha, left);
                // sRGB and linear Rec.709 texels go into the rendering space as they are sampled.
                if matches!(space, ColorSpace::Srgb | ColorSpace::Linear) {
                    img.to_render = cm.from_rec709();
                }
                if left.is_some() && img.levels[0].w < img.width {
                    self.warnings.lock().unwrap().push(format!("{path}: texture memory limit reached, read at {} wide", img.levels[0].w));
                }
                self.bytes.fetch_add(img.bytes, Ordering::Relaxed);
                self.loaded.fetch_add(1, Ordering::Relaxed);
                Some(Arc::new(img))
            }
            Err(e) => {
                self.warnings.lock().unwrap().push(format!("{path}: {e}"));
                None
            }
        })
        .clone()
    }

    /// A filtered lookup through a texture key's tiles. None where no image reads.
    pub fn sample(&self, key: &TextureKey, uv: Vec2, width: f32) -> Option<Vec4> {
        let path = key.tile_path(uv);
        let img = self.image(&path, key.space)?;
        let local = if key.pattern() == TilePattern::None { uv } else { uv - uv.floor() };
        Some(img.sample(local, width))
    }

    pub fn take_warnings(&self) -> Vec<String> {
        std::mem::take(&mut *self.warnings.lock().unwrap())
    }

    /// Forget every image: files saved over are read again.
    pub fn clear(&self) {
        self.slots.write().unwrap().clear();
        self.bytes.store(0, Ordering::Relaxed);
    }
}

/// A texture as a material holds it: its image looked up in the cache once, and per tile for UDIMs, so sampling takes
/// no lock and makes no path.
#[derive(Debug)]
pub struct TexHandle {
    pub key: TextureKey,
    pattern: TilePattern,
    cache: Arc<TextureCache>,
    single: OnceLock<Option<Arc<Image>>>,
    tiles: RwLock<HashMap<(i32, i32), Option<Arc<Image>>>>,
}

impl TexHandle {
    pub fn new(key: TextureKey, cache: Arc<TextureCache>) -> TexHandle {
        TexHandle { pattern: key.pattern(), key, cache, single: OnceLock::new(), tiles: RwLock::new(HashMap::new()) }
    }

    pub fn tiled(&self) -> bool {
        self.pattern != TilePattern::None
    }

    /// The source file's bit depth, 0 when no file reads. Tiled textures use the first tile found.
    pub fn source_depth(&self) -> u8 {
        let path = if self.pattern == TilePattern::None {
            self.key.path.clone()
        } else {
            match any_tile(&self.key) {
                Some(p) => p.to_string_lossy().into_owned(),
                None => return 0,
            }
        };
        self.cache.image(&path, self.key.space).map_or(0, |i| i.source_depth)
    }

    pub fn sample(&self, uv: Vec2, width: f32) -> Option<Vec4> {
        if self.pattern == TilePattern::None {
            let img = self.single.get_or_init(|| self.cache.image(&self.key.path, self.key.space));
            return img.as_ref().map(|i| i.sample(uv, width));
        }
        let tile = (uv.x.floor() as i32, uv.y.floor() as i32);
        let local = uv - uv.floor();
        if let Some(img) = self.tiles.read().unwrap().get(&tile) {
            return img.as_ref().map(|i| i.sample(local, width));
        }
        let img = self.cache.image(&self.key.tile_path(uv), self.key.space);
        let out = img.as_ref().map(|i| i.sample(local, width));
        self.tiles.write().unwrap().insert(tile, img);
        out
    }
}

/// A path that exists for a tile pattern: the first tile found, for checking a texture is there at all.
pub fn any_tile(key: &TextureKey) -> Option<PathBuf> {
    match key.pattern() {
        TilePattern::None => Some(PathBuf::from(&key.path)).filter(|p| p.exists()),
        _ => (0..100).map(|k| key.tile_path(Vec2::new((k % 10) as f32 + 0.5, (k / 10) as f32 + 0.5))).map(PathBuf::from).find(|p| p.exists()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A render's depth beside its colour leaves the colour alone; on its own it shows as grey.
    #[test]
    fn exr_depth_is_read_only_without_colour() {
        let path = std::env::temp_dir().join(format!("aztek-exr-depth-{}.exr", std::process::id()));
        let color = ("RGBA".to_string(), vec![Vec4::new(0.25, 0.5, 0.0, 1.0)]);
        let depth = ("Z".to_string(), vec![Vec4::splat(10.0)]);
        crate::output::write_exr(&path, 1, 1, &[color, depth.clone()], false).unwrap();
        assert_eq!(exr_pixels(&path).unwrap().texels, [[0.25, 0.5, 0.0, 1.0]]);
        crate::output::write_exr(&path, 1, 1, &[depth], false).unwrap();
        assert_eq!(exr_pixels(&path).unwrap().texels, [[10.0, 10.0, 10.0, 1.0]]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn source_depth_records_the_file_bits() {
        let dir = std::env::temp_dir().join(format!("aztek-texture-depth-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let rgb8 = dir.join("rgb8.png");
        image::save_buffer_with_format(&rgb8, &[255, 0, 0], 1, 1, image::ExtendedColorType::Rgb8, image::ImageFormat::Png).unwrap();
        let cache = TextureCache::new(0);
        assert_eq!(cache.image(&rgb8.display().to_string(), ColorSpace::Raw).unwrap().source_depth, 8);
        let rgb16 = dir.join("rgb16.png");
        let mut bytes = Vec::new();
        for c in [65535u16, 0, 0] {
            bytes.extend_from_slice(&c.to_ne_bytes());
        }
        image::save_buffer_with_format(&rgb16, &bytes, 1, 1, image::ExtendedColorType::Rgb16, image::ImageFormat::Png).unwrap();
        assert_eq!(cache.image(&rgb16.display().to_string(), ColorSpace::Raw).unwrap().source_depth, 16);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn udim_tiles_name_files() {
        let k = TextureKey { path: "/t/skin.<UDIM>.png".into(), space: ColorSpace::Srgb };
        assert_eq!(k.tile_path(Vec2::new(0.5, 0.5)), "/t/skin.1001.png");
        assert_eq!(k.tile_path(Vec2::new(1.5, 2.5)), "/t/skin.1022.png");
        let k = TextureKey { path: "/t/a_<uvtile>.tif".into(), space: ColorSpace::Raw };
        assert_eq!(k.tile_path(Vec2::new(1.5, 0.2)), "/t/a_u2_v1.tif");
    }

    #[test]
    fn mips_keep_the_mean() {
        let px: Vec<[u8; 4]> = (0..64 * 64).map(|i| if (i % 64 + i / 64) % 2 == 0 { [255, 255, 255, 255] } else { [0, 0, 0, 255] }).collect();
        let img = Image::from_level(Level { w: 64, h: 64, texels: Texels::U8(px), source_depth: 8 }, false, false, None);
        let fine = img.sample(Vec2::new(0.5 / 64.0, 1.0 - 0.5 / 64.0), 0.0).x;
        assert!((fine - 1.0).abs() < 1e-3);
        let coarse = img.sample(Vec2::splat(0.5), 1.0).x;
        assert!((coarse - 0.5).abs() < 0.01, "{coarse}");
    }

    #[test]
    fn color_space_names() {
        assert_eq!(ColorSpace::parse("sRGB"), ColorSpace::Srgb);
        assert_eq!(ColorSpace::parse("Raw"), ColorSpace::Raw);
        assert_eq!(ColorSpace::parse("scene-linear Rec.709-sRGB"), ColorSpace::Linear);
        assert_eq!(ColorSpace::parse("Utility - Raw"), ColorSpace::Raw);
        assert_eq!(ColorSpace::parse("Linear Rec.709 (sRGB)"), ColorSpace::Linear);
        assert_eq!(ColorSpace::parse("sRGB Encoded Rec.709 (sRGB)"), ColorSpace::Srgb);
        assert_eq!(ColorSpace::parse("ACEScg"), ColorSpace::Ocio("ACEScg"));
        assert_eq!(ColorSpace::parse("lin_ap0"), ColorSpace::Ocio("ACES2065-1"));
    }

    /// Textures come into the rendering space, ACEScg by default (#222): an sRGB texel through the sRGB curve and Rec.709
    /// into AP1 as it is sampled, an ACEScg one as it is, a Rec.2020 one through OCIO at load.
    #[test]
    fn textures_come_into_the_rendering_space() {
        let dir = std::env::temp_dir().join(format!("aztek_tex_cm_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("red.png");
        image::save_buffer(&f, &[255u8, 0, 0, 255].repeat(4), 2, 2, image::ColorType::Rgba8).unwrap();
        let path = f.to_string_lossy().to_string();
        let cache = TextureCache::new(0);
        let at = |space| cache.image(&path, space).unwrap().sample(Vec2::splat(0.5), 0.0).truncate();
        let srgb = at(ColorSpace::Srgb);
        assert!((srgb - glam::Vec3::new(0.6131, 0.0702, 0.0206)).abs().max_element() < 2e-3, "{srgb}");
        assert_eq!(at(ColorSpace::parse("ACEScg")), glam::Vec3::X);
        assert_eq!(at(ColorSpace::Raw), glam::Vec3::X);
        // Rec.2020's red lies just inside AP1's.
        let wide = at(ColorSpace::parse("Linear Rec.2020"));
        assert!((wide - glam::Vec3::new(0.9749, 0.0022, 0.0048)).abs().max_element() < 2e-3, "{wide}");
    }

    #[test]
    fn color_spaces_round_trip_through_a_scene_file() {
        for c in [ColorSpace::Srgb, ColorSpace::Linear, ColorSpace::Raw, ColorSpace::parse("ACEScg")] {
            let text = serde_json::to_string(&c).unwrap();
            assert_eq!(serde_json::from_str::<ColorSpace>(&text).unwrap(), c, "{text}");
        }
        assert_eq!(serde_json::to_string(&ColorSpace::Srgb).unwrap(), "\"Srgb\"");
    }
}

// A scene file keeps a texture by its key; read back, the handle is made over the cache of the scene being read.
thread_local! {
    static READING_INTO: std::cell::RefCell<Option<Arc<TextureCache>>> = const { std::cell::RefCell::new(None) };
}

/// While `f` runs, textures read from a scene file go into `cache`.
pub fn reading_into<T>(cache: Arc<TextureCache>, f: impl FnOnce() -> T) -> T {
    READING_INTO.with(|r| *r.borrow_mut() = Some(cache));
    let out = f();
    READING_INTO.with(|r| *r.borrow_mut() = None);
    out
}

impl serde::Serialize for TexHandle {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.key.serialize(s)
    }
}

impl<'de> serde::Deserialize<'de> for TexHandle {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let key = TextureKey::deserialize(d)?;
        let cache = READING_INTO.with(|r| r.borrow().clone()).unwrap_or_else(|| Arc::new(TextureCache::default()));
        Ok(TexHandle::new(key, cache))
    }
}
