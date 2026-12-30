//! Colour management through OCIO, as the reference does it: colours are values in the rendering space (ACEScg in the
//! default config), file textures are converted from their own space into it, the Render View and the viewport show it
//! through the view transform (ACES 1.0 SDR-video on an sRGB display by default), and rendered images take the output
//! transform when it is on. With colour management off nothing is converted or transformed: textures are read as they
//! are and pictures shown as their values.
//!
//! The reference's default config is OCIO's ACES CG config at ACES 1.3 under the reference's own names ("sRGB",
//! "scene-linear Rec 709/sRGB", "ACES 1.0 SDR-video (sRGB)"); those names are mapped onto the built-in
//! `cg-config-v2.2.0_aces-v1.3_ocio-v2.4`. A config file the scene names that exists on disk is read instead, and its
//! names are used as they are.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use glam::{Mat3, Vec3, Vec4};

/// The built-in config the reference's default names map onto.
pub const BUILTIN_CONFIG: &str = "cg-config-v2.2.0_aces-v1.3_ocio-v2.4";

/// Linear Rec.709, the space Harold's sRGB and linear textures are in before conversion, by its name in the built-in
/// config.
pub const LINEAR_REC709: &str = "Linear Rec.709 (sRGB)";

/// The colour management settings of a scene, as its globals hold them.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub enabled: bool,
    /// A config file to read, when the scene names one and it is there.
    pub config_file: Option<String>,
    pub rendering_space: String,
    /// The view transform: display and view, or the reference's combined name ("ACES 1.0 SDR-video (sRGB)").
    pub display: String,
    pub view: String,
    pub view_transform: String,
    /// The output transform for rendered images, when it is on.
    pub output_transform: Option<String>,
}

impl Default for Settings {
    /// The reference's defaults for a new scene.
    fn default() -> Self {
        Settings {
            enabled: true,
            config_file: None,
            rendering_space: "ACEScg".into(),
            display: "sRGB".into(),
            view: "ACES 1.0 SDR-video".into(),
            view_transform: "ACES 1.0 SDR-video (sRGB)".into(),
            output_transform: None,
        }
    }
}

/// The reference's default config's colour space names, by the built-in config's.
const SPACES: &[(&str, &str)] = &[
    ("sRGB", "sRGB Encoded Rec.709 (sRGB)"),
    ("scene-linear Rec 709/sRGB", LINEAR_REC709),
    ("scene-linear Rec.709-sRGB", LINEAR_REC709),
    ("scene-linear sRGB", LINEAR_REC709),
    ("linear", LINEAR_REC709),
    ("scene-linear DCI-P3 D65", "Linear P3-D65"),
    ("scene-linear DCI-P3", "Linear P3-D65"),
    ("scene-linear Rec 2020", "Linear Rec.2020"),
    ("scene-linear Rec.2020", "Linear Rec.2020"),
    ("gamma 1.8 Rec 709", "Gamma 1.8 Encoded Rec.709"),
    ("gamma 2.2 Rec 709", "Gamma 2.2 Encoded Rec.709"),
    ("gamma 2.4 Rec 709", "Gamma 2.4 Encoded Rec.709"),
    ("gamma 2.4 Rec 709 (video)", "Gamma 2.4 Encoded Rec.709"),
    ("Utility - Linear - sRGB", LINEAR_REC709),
    ("Utility - Linear - Rec.709", LINEAR_REC709),
    ("Utility - sRGB - Texture", "sRGB Encoded Rec.709 (sRGB)"),
    ("Utility - Raw", "Raw"),
    ("ACES - ACEScg", "ACEScg"),
    ("ACES - ACES2065-1", "ACES2065-1"),
];

/// The reference's display names, by the built-in config's.
const DISPLAYS: &[(&str, &str)] = &[("sRGB", "sRGB - Display"), ("Rec.709", "Rec.1886 Rec.709 - Display"), ("Rec 709", "Rec.1886 Rec.709 - Display"), ("P3-D65", "P3-D65 - Display"), ("DCI-P3 D65", "P3-D65 - Display"), ("Display P3", "Display P3 - Display")];

/// The reference's view names, by the built-in config's.
const VIEWS: &[(&str, &str)] = &[("ACES 1.0 SDR-video", "ACES 1.0 - SDR Video"), ("ACES 1.0 SDR-cinema", "ACES 1.0 - SDR Cinema"), ("Un-tone-mapped", "Un-tone-mapped"), ("Raw", "Raw"), ("sRGB gamma", "Un-tone-mapped")];

/// A colour space name of the reference's default config as the built-in config names it; any other name as it is.
pub fn reference_space(name: &str) -> &str {
    mapped(SPACES, name)
}

fn mapped<'a>(table: &'a [(&str, &str)], name: &'a str) -> &'a str {
    table.iter().find(|(a, _)| a.eq_ignore_ascii_case(name)).map_or(name, |(_, b)| b)
}

/// A view transform's display and view from the reference's combined name: "ACES 1.0 SDR-video (sRGB)".
pub fn split_view_transform(name: &str) -> (String, String) {
    match name.rsplit_once(" (") {
        Some((view, display)) if display.ends_with(')') => (display.trim_end_matches(')').to_string(), view.to_string()),
        _ => (String::new(), name.to_string()),
    }
}

/// A shaper and 3D table: scene-linear values to display, through a log2 shaper over 2^-10 to 2^6.
pub struct Lut {
    pub size: usize,
    /// Display values, red fastest.
    pub table: Vec<[f32; 3]>,
}

/// The log2 range the table's shaper covers.
pub const SHAPER_LO: f32 = -10.0;
pub const SHAPER_HI: f32 = 6.0;

impl Lut {
    /// A scene-linear value's place in the table, 0 to 1.
    #[inline]
    pub fn shape(x: f32) -> f32 {
        ((x.max(2f32.powf(SHAPER_LO)).log2() - SHAPER_LO) / (SHAPER_HI - SHAPER_LO)).clamp(0.0, 1.0)
    }

    fn unshape(s: f32) -> f32 {
        2f32.powf(SHAPER_LO + s * (SHAPER_HI - SHAPER_LO))
    }

    fn bake(size: usize, p: &ocio::CpuProcessor) -> Lut {
        let mut table = Vec::with_capacity(size * size * size);
        let n = (size - 1) as f32;
        for b in 0..size {
            for g in 0..size {
                for r in 0..size {
                    table.push([Lut::unshape(r as f32 / n), Lut::unshape(g as f32 / n), Lut::unshape(b as f32 / n)]);
                }
            }
        }
        let flat: &mut [f32] = bytemuck::cast_slice_mut(&mut table);
        p.apply_rgb_slice(flat);
        // What a display shows: values past its range interpolate badly where saturated colours swing negative.
        for v in flat.iter_mut() {
            *v = v.clamp(0.0, 1.0);
        }
        Lut { size, table }
    }

    /// A display value, trilinear in the table.
    pub fn apply(&self, c: Vec3) -> Vec3 {
        let n = (self.size - 1) as f32;
        let s = Vec3::new(Lut::shape(c.x), Lut::shape(c.y), Lut::shape(c.z)) * n;
        let i = s.floor().min(Vec3::splat(n - 1.0));
        let f = s - i;
        let (x, y, z) = (i.x as usize, i.y as usize, i.z as usize);
        let at = |dx: usize, dy: usize, dz: usize| Vec3::from_array(self.table[(z + dz) * self.size * self.size + (y + dy) * self.size + x + dx]);
        let c00 = at(0, 0, 0).lerp(at(1, 0, 0), f.x);
        let c10 = at(0, 1, 0).lerp(at(1, 1, 0), f.x);
        let c01 = at(0, 0, 1).lerp(at(1, 0, 1), f.x);
        let c11 = at(0, 1, 1).lerp(at(1, 1, 1), f.x);
        c00.lerp(c10, f.y).lerp(c01.lerp(c11, f.y), f.z)
    }

    /// The table as RGBA halves, for a 3D texture.
    pub fn rgba16f(&self) -> Vec<u16> {
        self.table.iter().flat_map(|c| [half::f16::from_f32(c[0]).to_bits(), half::f16::from_f32(c[1]).to_bits(), half::f16::from_f32(c[2]).to_bits(), half::f16::ONE.to_bits()]).collect()
    }

    /// The table as RGBA floats.
    pub fn rgba32f(&self) -> Vec<f32> {
        self.table.iter().flat_map(|c| [c[0], c[1], c[2], 1.0]).collect()
    }
}

/// The active colour management: the config, the rendering space and the transforms, with what has been made of them.
pub struct Management {
    pub settings: Settings,
    config: Option<Arc<ocio::Config>>,
    /// The rendering space, the view's display and view, and the output's, by their names in the config.
    pub rendering_space: String,
    pub display: String,
    pub view: String,
    pub output: Option<(String, String)>,
    /// Bumped whenever the settings change, for whatever converted textures or baked tables with the old ones.
    pub generation: u64,
    processors: Mutex<HashMap<String, Option<Arc<ocio::CpuProcessor>>>>,
    view_processor: OnceLock<Option<Arc<ocio::CpuProcessor>>>,
    view_lut: OnceLock<Option<Arc<Lut>>>,
    output_processor: OnceLock<Option<Arc<ocio::CpuProcessor>>>,
    from_rec709: OnceLock<Option<Mat3>>,
}

fn builtin() -> Option<Arc<ocio::Config>> {
    static C: OnceLock<Option<Arc<ocio::Config>>> = OnceLock::new();
    C.get_or_init(|| ocio::Config::create_from_builtin_config(BUILTIN_CONFIG).ok().map(Arc::new)).clone()
}

fn file_config(path: &str) -> Option<Arc<ocio::Config>> {
    static C: OnceLock<Mutex<HashMap<String, Option<Arc<ocio::Config>>>>> = OnceLock::new();
    let c = C.get_or_init(Default::default);
    if let Some(x) = c.lock().unwrap().get(path) {
        return x.clone();
    }
    let made = ocio::Config::create_from_file(path).ok().map(Arc::new);
    c.lock().unwrap().insert(path.to_string(), made.clone());
    made
}

impl Management {
    fn new(settings: Settings, generation: u64) -> Management {
        let from_file = settings.config_file.as_deref().and_then(file_config);
        let own = from_file.is_some();
        let config = from_file.or_else(builtin);
        // In the built-in config the reference's names are mapped; a config of the scene's own goes by its names.
        let space = |n: &str| -> String {
            let n = if own { n } else { mapped(SPACES, n) };
            match &config {
                Some(c) if !c.canonical_name(n).is_empty() => c.canonical_name(n).to_string(),
                _ => n.to_string(),
            }
        };
        let display_view = |display: &str, view: &str, combined: &str| -> (String, String) {
            let (d, v) = if !display.is_empty() && !view.is_empty() { (display.to_string(), view.to_string()) } else { split_view_transform(combined) };
            let (d, v) = if own { (d, v) } else { (mapped(DISPLAYS, &d).to_string(), mapped(VIEWS, &v).to_string()) };
            match &config {
                Some(c) => {
                    let d = if d.is_empty() || (0..c.num_displays()).all(|i| c.display(i) != d) { c.default_display() } else { d };
                    let v = if c.has_view(&d, &v) { v } else { c.default_view(&d) };
                    (d, v)
                }
                None => (d, v),
            }
        };
        let rendering_space = space(&settings.rendering_space);
        let (display, view) = display_view(&settings.display, &settings.view, &settings.view_transform);
        let output = settings.output_transform.as_deref().map(|o| display_view("", "", o));
        Management { settings, config, rendering_space, display, view, output, generation, processors: Mutex::default(), view_processor: OnceLock::new(), view_lut: OnceLock::new(), output_processor: OnceLock::new(), from_rec709: OnceLock::new() }
    }

    pub fn enabled(&self) -> bool {
        self.settings.enabled && self.config.is_some()
    }

    /// A colour space's name in the config: the reference's default names mapped onto the built-in config's.
    pub fn space_name(&self, name: &str) -> Option<String> {
        let c = self.config.as_ref()?;
        let n = if self.settings.config_file.is_some() && file_config(self.settings.config_file.as_deref()?).is_some() { name } else { mapped(SPACES, name) };
        let canon = c.canonical_name(n);
        (!canon.is_empty()).then(|| canon.to_string())
    }

    /// Whether a space holds data, never converted.
    pub fn is_data(&self, name: &str) -> bool {
        let Some(c) = &self.config else { return false };
        self.space_name(name).and_then(|n| c.get_color_space(&n).map(|s| s.is_data())).unwrap_or(false)
    }

    /// The conversion from a space into the rendering space, made once.
    pub fn to_rendering(&self, from: &str) -> Option<Arc<ocio::CpuProcessor>> {
        if !self.enabled() {
            return None;
        }
        let name = self.space_name(from)?;
        if let Some(p) = self.processors.lock().unwrap().get(&name) {
            return p.clone();
        }
        let p = self.config.as_ref().and_then(|c| c.get_processor(&name, &self.rendering_space).ok()).map(|p| Arc::new(p.default_cpu_processor()));
        self.processors.lock().unwrap().insert(name, p.clone());
        p
    }

    /// Linear Rec.709 into the rendering space as a matrix, for sRGB and linear textures decoded as they are sampled.
    /// None when nothing changes them: the rendering space is linear Rec.709, or colour management is off.
    pub fn from_rec709(&self) -> Option<Mat3> {
        *self.from_rec709.get_or_init(|| {
            let p = self.to_rendering(LINEAR_REC709)?;
            let mut cols = [Vec3::ZERO; 3];
            for (k, col) in cols.iter_mut().enumerate() {
                let mut e = [0.0f32; 3];
                e[k] = 1.0;
                p.apply_rgb(&mut e);
                *col = Vec3::from_array(e);
            }
            let m = Mat3::from_cols(cols[0], cols[1], cols[2]);
            (!m.abs_diff_eq(Mat3::IDENTITY, 1e-5)).then_some(m)
        })
    }

    /// The view transform, exact. None with colour management off.
    pub fn view_processor(&self) -> Option<Arc<ocio::CpuProcessor>> {
        self.view_processor
            .get_or_init(|| {
                if !self.enabled() {
                    return None;
                }
                let c = self.config.as_ref()?;
                Some(Arc::new(c.get_display_view_processor(&self.rendering_space, &self.display, &self.view).ok()?.default_cpu_processor()))
            })
            .clone()
    }

    /// The view transform as a table, for the viewport's GPU. None with colour management off.
    pub fn view_lut(&self) -> Option<Arc<Lut>> {
        self.view_lut.get_or_init(|| Some(Arc::new(Lut::bake(65, &*self.view_processor()?)))).clone()
    }

    /// The output transform for rendered images, exact. None when it is off.
    pub fn output_processor(&self) -> Option<Arc<ocio::CpuProcessor>> {
        self.output_processor
            .get_or_init(|| {
                if !self.enabled() {
                    return None;
                }
                let (d, v) = self.output.as_ref()?;
                Some(Arc::new(self.config.as_ref()?.get_display_view_processor(&self.rendering_space, d, v).ok()?.default_cpu_processor()))
            })
            .clone()
    }

    /// A picture's pixels as the view shows them, before 8 bit quantisation: through the view transform, or as their
    /// values with colour management off.
    pub fn view(&self, px: &[Vec4], exposure: f32) -> Vec<Vec4> {
        let k = 2f32.powf(exposure);
        let mut out: Vec<Vec4> = px.iter().map(|p| (p.truncate() * k).extend(p.w)).collect();
        if let Some(p) = self.view_processor() {
            apply(&p, &mut out);
        }
        out
    }

    /// Pixels through the output transform, in place, on every core.
    pub fn apply_output(&self, px: &mut [Vec4]) -> bool {
        let Some(p) = self.output_processor() else { return false };
        apply(&p, px);
        true
    }
}

/// A colour space as the config lists it, under the name a scene would use for it.
#[derive(Clone, Debug, PartialEq)]
pub struct SpaceInfo {
    pub name: String,
    pub family: String,
    pub description: String,
    /// Scene-referred, linear and not data: one a scene can render in.
    pub rendering: bool,
    pub data: bool,
}

/// The built-in config's spaces under the names the reference's current default config gives them, for listing.
const SPACES_LISTED: &[(&str, &str)] = &[
    ("scene-linear Rec.709-sRGB", LINEAR_REC709),
    ("scene-linear DCI-P3 D65", "Linear P3-D65"),
    ("scene-linear Rec.2020", "Linear Rec.2020"),
    ("sRGB", "sRGB Encoded Rec.709 (sRGB)"),
    ("gamma 1.8 Rec 709", "Gamma 1.8 Encoded Rec.709"),
    ("gamma 2.2 Rec 709", "Gamma 2.2 Encoded Rec.709"),
    ("gamma 2.4 Rec 709", "Gamma 2.4 Encoded Rec.709"),
];

/// The reference's name for a built-in config's name, when the tables have one.
fn reference_name<'a>(table: &'a [(&'a str, &'a str)], name: &'a str) -> &'a str {
    table.iter().find(|(_, b)| *b == name).map_or(name, |(a, _)| a)
}

impl Management {
    /// Whether the config is the built-in one, whose names are the reference's mapped.
    fn builtin_names(&self) -> bool {
        self.settings.config_file.as_deref().and_then(file_config).is_none()
    }

    /// The config's colour spaces, in its order.
    pub fn spaces(&self) -> Vec<SpaceInfo> {
        let Some(c) = &self.config else { return Vec::new() };
        let builtin = self.builtin_names();
        let mut out: Vec<SpaceInfo> = Vec::new();
        for i in 0..c.num_color_spaces() {
            let n = c.color_space_name_by_index(i);
            let Some(cs) = c.get_color_space(n) else { continue };
            let name = if builtin { reference_name(SPACES_LISTED, n) } else { n }.to_string();
            if out.iter().any(|x| x.name == name) {
                continue;
            }
            let rendering = cs.reference_space_type() == ocio::types::ReferenceSpaceType::Scene && !cs.is_data() && (cs.encoding() == "scene-linear" || cs.has_category("working-space"));
            out.push(SpaceInfo { name, family: cs.family().to_string(), description: cs.description().trim().to_string(), rendering, data: cs.is_data() });
        }
        out
    }

    /// The config's displays.
    pub fn displays(&self) -> Vec<String> {
        let Some(c) = &self.config else { return Vec::new() };
        let builtin = self.builtin_names();
        (0..c.num_displays()).map(|i| c.display(i)).map(|d| if builtin { reference_name(DISPLAYS, &d).to_string() } else { d }).collect()
    }

    /// A display's views: the one the settings name when none is given.
    pub fn views(&self, display: &str) -> Vec<String> {
        let Some(c) = &self.config else { return Vec::new() };
        let builtin = self.builtin_names();
        let d = if display.is_empty() { self.display.clone() } else if builtin { mapped(DISPLAYS, display).to_string() } else { display.to_string() };
        (0..c.num_views(&d)).map(|i| c.view(&d, i)).map(|v| if builtin { reference_name(VIEWS, &v).to_string() } else { v }).collect()
    }

    /// Every display's views as the reference names a view transform: "view (display)".
    pub fn view_transforms(&self) -> Vec<String> {
        self.displays().iter().flat_map(|d| self.views(d).into_iter().map(move |v| format!("{v} ({d})"))).collect()
    }

    /// The config's version, as major.minor.
    pub fn config_version(&self) -> String {
        self.config.as_ref().map(|c| format!("{}.{}", c.major_version(), c.minor_version())).unwrap_or_default()
    }
}

/// Pixels through a processor, in place, on every core.
fn apply(p: &ocio::CpuProcessor, px: &mut [Vec4]) {
    {
        use rayon::prelude::*;
        px.par_chunks_mut(4096).for_each(|chunk| {
            let mut flat: Vec<f32> = chunk.iter().flat_map(|c| c.to_array()).collect();
            p.apply_rgba_slice(&mut flat);
            for (c, f) in chunk.iter_mut().zip(flat.chunks_exact(4)) {
                *c = Vec4::new(f[0], f[1], f[2], f[3]);
            }
        });
    }
}

fn state() -> &'static RwLock<Arc<Management>> {
    static S: OnceLock<RwLock<Arc<Management>>> = OnceLock::new();
    S.get_or_init(|| RwLock::new(Arc::new(Management::new(Settings::default(), 1))))
}

static GENERATION: AtomicU64 = AtomicU64::new(1);

/// The colour management in force.
pub fn current() -> Arc<Management> {
    state().read().unwrap().clone()
}

/// Puts settings in force; nothing changes when they are the ones in force already. Returns the management.
pub fn set(settings: Settings) -> Arc<Management> {
    let now = current();
    if now.settings == settings {
        return now;
    }
    let g = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let m = Arc::new(Management::new(settings, g));
    *state().write().unwrap() = m.clone();
    m
}

/// The colour management in force but for its view transform, for a view that has one of its own ("view (display)").
/// The one in force itself where that is the same, or where its config has no such view transform. The last one made is
/// kept, as making its processor is slow; what is in force is never changed.
pub fn with_view_transform(name: &str) -> Arc<Management> {
    static LAST: Mutex<Option<(u64, String, Arc<Management>)>> = Mutex::new(None);
    let now = current();
    let mut last = LAST.lock().unwrap();
    if let Some((g, n, m)) = last.as_ref() {
        if *g == now.generation && n == name {
            return m.clone();
        }
    }
    let m = if now.view_transforms().iter().any(|v| v == name) {
        let (display, view) = split_view_transform(name);
        let own = Management::new(Settings { display, view, view_transform: name.to_string(), ..now.settings.clone() }, now.generation);
        if (&own.display, &own.view) == (&now.display, &now.view) { now.clone() } else { Arc::new(own) }
    } else {
        now.clone()
    };
    *last = Some((now.generation, name.to_string(), m.clone()));
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_defaults_map_onto_the_builtin_config() {
        let m = Management::new(Settings::default(), 1);
        assert!(m.enabled());
        assert_eq!(m.rendering_space, "ACEScg");
        assert_eq!((m.display.as_str(), m.view.as_str()), ("sRGB - Display", "ACES 1.0 - SDR Video"));
        assert_eq!(m.space_name("sRGB").as_deref(), Some("sRGB Encoded Rec.709 (sRGB)"));
        assert!(m.is_data("Raw"));
        // Rec.709 primaries sit inside AP1: a pure red stays positive.
        let red = m.from_rec709().unwrap() * Vec3::X;
        assert!((red - Vec3::new(0.6131, 0.0702, 0.0206)).abs().max_element() < 1e-3, "{red}");
    }

    #[test]
    fn the_view_table_follows_the_exact_transform() {
        let m = Management::new(Settings::default(), 1);
        let lut = m.view_lut().unwrap();
        let c = m.config.as_ref().unwrap();
        let p = c.get_display_view_processor(&m.rendering_space, &m.display, &m.view).unwrap().default_cpu_processor();
        let mut worst = 0.0f32;
        let mut errs = Vec::new();
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for _ in 0..4000 {
            // Surfaces as they come: up to a few stops over white, not every channel at the extremes of saturation.
            let x = Vec3::new(next(), next(), next()) * 4.0 + Vec3::splat(next() * 0.2);
            let mut e = x.to_array();
            p.apply_rgb(&mut e);
            let exact = Vec3::from_array(e).clamp(Vec3::ZERO, Vec3::ONE);
            let e = (lut.apply(x).clamp(Vec3::ZERO, Vec3::ONE) - exact).abs().max_element();
            errs.push(e);
            worst = worst.max(e);
        }
        // Within a level of 8 bits for most colours. The transform clamps to its gamuts on the way, and a saturated colour
        // well over white whose channel crosses one of those edges inside a cell of the table is off by more: the GPU's
        // view is a table, as OCIO's own GPU path for this transform is; the Render View and files take it exact.
        errs.sort_by(f32::total_cmp);
        let (p50, p99) = (errs[errs.len() / 2], errs[errs.len() * 99 / 100]);
        assert!(p50 < 1.0 / 255.0 && p99 < 8.0 / 255.0 && worst < 0.15, "p50 {p50} p99 {p99} worst {worst}");
        // Mid grey shows as ACES shows it.
        let g = lut.apply(Vec3::splat(0.18));
        assert!((g.x - 0.356).abs() < 0.01, "{g}");
    }

    #[test]
    fn off_converts_nothing() {
        let m = Management::new(Settings { enabled: false, ..Default::default() }, 1);
        assert!(m.to_rendering("sRGB").is_none());
        assert!(m.from_rec709().is_none());
        assert!(m.view_lut().is_none());
        assert_eq!(m.view(&[Vec4::new(2.0, 0.5, 0.0, 1.0)], 0.0)[0], Vec4::new(2.0, 0.5, 0.0, 1.0));
    }

    #[test]
    fn combined_names_split_into_display_and_view() {
        assert_eq!(split_view_transform("ACES 1.0 SDR-video (sRGB)"), ("sRGB".to_string(), "ACES 1.0 SDR-video".to_string()));
        assert_eq!(split_view_transform("Raw"), (String::new(), "Raw".to_string()));
    }
}
