//! Render to texture: rasterize an object's triangles in UV space and shade each texel with the renderer's own
//! materials and path tracer. RTT-2 adds the AOV passes, per-pass formats and bit depths, and the pass manifest.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use glam::{Vec3, Vec4};
use rayon::prelude::*;

use crate::film::{aov_kind, AovKind, Film};
use crate::first_hit::{SampleOut, Transparency};
use crate::integrator::Tracer;
use crate::math::Sampler;
use crate::scene::Scene;
use crate::shade;
use crate::shader::{AttributeKind, BakeAttribute, NormalSpace};
use crate::texture::linear_to_srgb;

pub use crate::output::Format as BakeFormat;

/// A pass in a bake. Beauty is always present and first.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum BakePass {
    /// The shaded surface.
    Beauty,
    /// An AOV by the name the renderer knows: direct, diffuse_indirect, N, Z, RGBA_key, ...
    Aov(String),
    /// A source material attribute by its name: baseColor, coatWeight, normalCamera, ...
    Attribute(String),
}

impl BakePass {
    pub fn name(&self) -> &str {
        match self {
            BakePass::Beauty => "beauty",
            BakePass::Aov(name) | BakePass::Attribute(name) => name,
        }
    }
    pub fn value_kind(&self) -> &'static str {
        match self {
            BakePass::Beauty => "beauty",
            BakePass::Aov(_) => "aov",
            BakePass::Attribute(_) => "attribute",
        }
    }
    pub fn is_beauty(&self) -> bool {
        matches!(self, BakePass::Beauty)
    }
}

/// A pass and its output overrides. `None` takes the request's global value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakePassSpec {
    pub pass: BakePass,
    pub format: Option<BakeFormat>,
    pub depth: Option<BitDepth>,
}

impl BakePassSpec {
    pub fn beauty() -> BakePassSpec {
        BakePassSpec { pass: BakePass::Beauty, format: None, depth: None }
    }
    pub fn aov(name: impl Into<String>) -> BakePassSpec {
        BakePassSpec { pass: BakePass::Aov(name.into()), format: None, depth: None }
    }
    pub fn attribute(name: impl Into<String>) -> BakePassSpec {
        BakePassSpec { pass: BakePass::Attribute(name.into()), format: None, depth: None }
    }
    pub fn with_format(mut self, format: BakeFormat) -> BakePassSpec {
        self.format = Some(format);
        self
    }
    pub fn with_depth(mut self, depth: BitDepth) -> BakePassSpec {
        self.depth = Some(depth);
        self
    }
}

/// Output bit depths. There is no 24-bit output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BitDepth {
    Eight,
    Sixteen,
    ThirtyTwo,
}

impl BitDepth {
    pub fn bits(self) -> u8 {
        match self {
            BitDepth::Eight => 8,
            BitDepth::Sixteen => 16,
            BitDepth::ThirtyTwo => 32,
        }
    }
}

/// The depths a format can store.
pub fn supported_depths(format: BakeFormat) -> &'static [BitDepth] {
    match format {
        BakeFormat::Exr => &[BitDepth::Sixteen, BitDepth::ThirtyTwo],
        BakeFormat::Png => &[BitDepth::Eight, BitDepth::Sixteen],
        BakeFormat::Tiff => &[BitDepth::Eight, BitDepth::Sixteen, BitDepth::ThirtyTwo],
        BakeFormat::Jpeg | BakeFormat::Tga => &[BitDepth::Eight],
    }
}

/// The channels a pass writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channels {
    Scalar,
    Rgb,
    Rgba,
}

impl Channels {
    fn count(self) -> usize {
        match self {
            Channels::Scalar => 1,
            Channels::Rgb => 3,
            Channels::Rgba => 4,
        }
    }
}

/// The view a texel is shaded from. Beauty uses the shading normal at the texel by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeView {
    Normal,
    /// From the texel towards the active camera.
    Camera,
}

impl BakeView {
    pub fn name(self) -> &'static str {
        match self {
            BakeView::Normal => "normal",
            BakeView::Camera => "camera",
        }
    }
}

/// One object in the bake. The row already carries the UV set that later issues will select.
#[derive(Clone, Debug)]
pub struct BakeObject {
    /// Instance index in the prepared scene.
    pub instance: u32,
    /// The UV set selected for this row. RTT-2 uses the mesh's only set.
    pub uv_set: String,
    /// The same set by index. RTT-2 uses 0.
    pub uv_set_index: u32,
}

impl BakeObject {
    pub fn new(instance: u32) -> BakeObject {
        BakeObject { instance, uv_set: String::new(), uv_set_index: 0 }
    }
}

/// Everything one bake needs. The scene must already be prepared.
#[derive(Clone, Debug)]
pub struct BakeRequest {
    pub objects: Vec<BakeObject>,
    pub width: u32,
    pub height: u32,
    /// Path samples per texel.
    pub samples: u32,
    /// Coverage samples per texel: 1, or 4 for 2x2.
    pub aa: u32,
    /// Texels of seam fill around covered islands.
    pub padding: u32,
    /// The requested passes. Beauty is always included and is moved first.
    pub passes: Vec<BakePassSpec>,
    pub view: BakeView,
    /// The global format for passes without an override.
    pub format: BakeFormat,
    /// The global bit depth for passes without an override.
    pub depth: BitDepth,
    /// RGBA written where no triangle covers a beauty texel.
    pub background: Vec4,
    pub output_folder: PathBuf,
    /// File name prefix; empty writes `beauty.exr`.
    pub name: String,
    /// Sampler seed. The same seed and request produce the same values.
    pub seed: u32,
    /// Write one EXR per object with every pass as prefixed channels.
    pub merge_passes: bool,
    /// The pressure of surrounding geometry was removed before the bake; recorded in the manifest.
    pub isolate: bool,
    /// Resolutions with more pixels than this use the band streaming path. Default 1024 x 1024.
    #[doc(hidden)]
    pub stream_threshold: u32,
}

impl BakeRequest {
    /// A one-object beauty request with the usual defaults.
    pub fn beauty(object: u32, output_folder: impl Into<PathBuf>) -> BakeRequest {
        BakeRequest {
            objects: vec![BakeObject::new(object)],
            width: 512,
            height: 512,
            samples: 16,
            aa: 1,
            padding: 4,
            passes: vec![BakePassSpec::beauty()],
            view: BakeView::Normal,
            format: BakeFormat::Exr,
            depth: BitDepth::Sixteen,
            background: Vec4::ZERO,
            output_folder: output_folder.into(),
            name: String::new(),
            seed: 0,
            merge_passes: false,
            isolate: false,
            stream_threshold: 1024 * 1024,
        }
    }
}

/// One finished pass, top row first.
#[derive(Clone, Debug)]
pub struct BakedPass {
    pub pass: BakePass,
    pub pixels: Vec<Vec4>,
    pub channels: Channels,
    pub color_space: &'static str,
    pub format: BakeFormat,
    pub depth: BitDepth,
    /// For an attribute pass, its kind and normal space.
    pub attribute: Option<(AttributeKind, NormalSpace)>,
}

/// One object's pixels after rasterization and seam fill, top row first.
#[derive(Clone, Debug)]
pub struct BakedObject {
    pub width: u32,
    pub height: u32,
    /// Beauty, for callers that only want the shaded image.
    pub pixels: Vec<Vec4>,
    pub passes: Vec<BakedPass>,
    pub warnings: Vec<String>,
}

/// What a bake wrote.
#[derive(Clone, Debug, Default)]
pub struct BakeResult {
    pub files: Vec<PathBuf>,
    pub manifests: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

/// Where a running bake has got to.
#[derive(Clone, Debug, Default)]
pub struct BakeStatus {
    pub object: String,
    pub object_index: u32,
    pub objects: u32,
    pub pass: String,
    pub pass_index: u32,
    pub passes: u32,
    pub texels_done: u64,
    pub texels_total: u64,
    pub done: bool,
    pub cancelled: bool,
    pub elapsed: Duration,
    pub warnings: Vec<String>,
}

struct BakeShared {
    groups: Vec<(Arc<Scene>, BakeRequest)>,
    cancel: AtomicBool,
    status: Mutex<BakeStatus>,
    result: Mutex<Option<Result<BakeResult, String>>>,
    started: Instant,
}

/// A bake running on its own thread and rayon pool, so the caller and the interface stay free.
pub struct Bake {
    shared: Arc<BakeShared>,
    thread: Option<JoinHandle<()>>,
}

impl Bake {
    pub fn start(scene: Arc<Scene>, request: BakeRequest, threads: usize) -> Bake {
        Bake::start_groups(vec![(scene, request)], threads)
    }

    /// Starts a bake that needs more than one translated scene, such as one scene per named UV set. Groups run in
    /// order and share one status and result.
    pub fn start_groups(groups: Vec<(Arc<Scene>, BakeRequest)>, threads: usize) -> Bake {
        let shared = Arc::new(BakeShared {
            groups,
            cancel: AtomicBool::new(false),
            status: Mutex::new(BakeStatus::default()),
            result: Mutex::new(None),
            started: Instant::now(),
        });
        let threads = if threads > 0 { threads } else { std::thread::available_parallelism().map_or(2, |n| n.get()).max(1) };
        let sh = shared.clone();
        let thread = std::thread::Builder::new()
            .name("harold-bake".into())
            .spawn(move || {
                let result = match rayon::ThreadPoolBuilder::new().num_threads(threads).thread_name(|i| format!("harold-bake-{i}")).build() {
                    Ok(pool) => pool.install(|| bake_groups_with(&sh.groups, Some(&sh.cancel), &sh.status, sh.started)),
                    Err(_) => bake_groups_with(&sh.groups, Some(&sh.cancel), &sh.status, sh.started),
                };
                let cancelled = sh.cancel.load(Ordering::Relaxed);
                {
                    let mut status = sh.status.lock().unwrap();
                    status.done = true;
                    status.cancelled = cancelled;
                    status.elapsed = sh.started.elapsed();
                    if let Err(e) = &result {
                        if !status.warnings.contains(e) {
                            status.warnings.push(e.clone());
                        }
                    }
                }
                *sh.result.lock().unwrap() = Some(result);
            })
            .expect("bake thread");
        Bake { shared, thread: Some(thread) }
    }

    /// Stops at the next triangle row and waits for the threads. Completed files stay.
    pub fn cancel(&mut self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
        self.wait();
    }

    pub fn wait(&mut self) {
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }

    pub fn status(&self) -> BakeStatus {
        self.shared.status.lock().unwrap().clone()
    }

    pub fn is_done(&self) -> bool {
        self.status().done
    }

    pub fn result(&self) -> Option<Result<BakeResult, String>> {
        self.shared.result.lock().unwrap().clone()
    }

    /// Adds a warning from before the job started, such as a translation warning.
    pub fn add_warning(&self, warning: String) {
        let mut status = self.shared.status.lock().unwrap();
        if !status.warnings.contains(&warning) {
            status.warnings.push(warning);
        }
    }

    pub fn scenes(&self) -> impl Iterator<Item = &Arc<Scene>> {
        self.shared.groups.iter().map(|(scene, _)| scene)
    }
}

impl Drop for Bake {
    fn drop(&mut self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
        self.wait();
    }
}

#[derive(Clone, Debug)]
enum PassKind {
    Beauty,
    Aov(AovKind),
    Attribute { kind: AttributeKind, space: NormalSpace },
}

#[derive(Clone, Debug)]
struct ResolvedPass {
    pass: BakePass,
    kind: PassKind,
    format: BakeFormat,
    /// The explicit per-pass depth; None lets the pass choose its default.
    depth: Option<BitDepth>,
    channels: Channels,
}

fn resolve_passes(scene: &Scene, request: &BakeRequest) -> Result<Vec<ResolvedPass>, String> {
    let groups = &scene.options.light_groups;
    let mut specs = vec![BakePassSpec::beauty()];
    let mut seen_aov = HashSet::new();
    let mut seen_attr = HashSet::new();
    for spec in &request.passes {
        match &spec.pass {
            BakePass::Beauty => {
                if specs[0].format.is_none() {
                    specs[0].format = spec.format;
                }
                if specs[0].depth.is_none() {
                    specs[0].depth = spec.depth;
                }
            }
            BakePass::Aov(name) => {
                let Some(kind) = aov_kind(name, groups) else {
                    return Err(format!("unknown AOV {name}"));
                };
                if kind == AovKind::Beauty {
                    continue;
                }
                if !seen_aov.insert(name.clone()) {
                    return Err(format!("duplicate AOV {name}"));
                }
                specs.push(spec.clone());
            }
            BakePass::Attribute(name) => {
                if !seen_attr.insert(name.clone()) {
                    return Err(format!("duplicate attribute {name}"));
                }
                specs.push(spec.clone());
            }
        }
    }
    let mut out = Vec::new();
    for spec in specs {
        let format = spec.format.unwrap_or(request.format);
        let kind = match &spec.pass {
            BakePass::Beauty => PassKind::Beauty,
            BakePass::Aov(name) => PassKind::Aov(aov_kind(name, groups).ok_or_else(|| format!("unknown AOV {name}"))?),
            BakePass::Attribute(name) => {
                let (kind, space) = attribute_kind(scene, name).unwrap_or((AttributeKind::Scalar, NormalSpace::World));
                PassKind::Attribute { kind, space }
            }
        };
        let depth = match &kind {
            PassKind::Attribute { .. } => spec.depth,
            _ => Some(spec.depth.unwrap_or(request.depth)),
        };
        if let Some(depth) = depth {
            if !supported_depths(format).contains(&depth) {
                return Err(format!("{} does not support {} bit output", format_name(format), depth.bits()));
            }
        }
        let channels = channels_for(&kind, format);
        out.push(ResolvedPass { pass: spec.pass, kind, format, depth, channels });
    }
    Ok(out)
}

fn attribute_kind(scene: &Scene, name: &str) -> Option<(AttributeKind, NormalSpace)> {
    for attrs in &scene.bake_attributes {
        if let Some(a) = attrs.iter().find(|a| a.name == name) {
            return Some((a.kind, a.normal_space));
        }
    }
    None
}

fn attribute_of<'a>(scene: &'a Scene, shader: u32, name: &str) -> Option<&'a BakeAttribute> {
    scene.bake_attributes.get(shader as usize)?.iter().find(|a| a.name == name)
}

fn channels_for(kind: &PassKind, format: BakeFormat) -> Channels {
    match kind {
        PassKind::Beauty => {
            if format == BakeFormat::Jpeg {
                Channels::Rgb
            } else {
                Channels::Rgba
            }
        }
        PassKind::Aov(AovKind::Z | AovKind::Alpha) => Channels::Scalar,
        PassKind::Aov(_) => Channels::Rgb,
        PassKind::Attribute { kind, .. } => {
            if kind.is_color() {
                Channels::Rgb
            } else {
                Channels::Scalar
            }
        }
    }
}

fn attribute_source_depth(scene: &Scene, instance: &crate::geom::Instance, name: &str) -> u8 {
    let mut max = 0u8;
    for &m in &instance.shaders {
        if let Some(attrs) = scene.bake_attributes.get(m as usize) {
            if let Some(a) = attrs.iter().find(|a| a.name == name) {
                max = max.max(scene.network.source_depth(a.input));
            }
        }
    }
    max
}

fn nearest_supported(format: BakeFormat, desired: BitDepth) -> BitDepth {
    let supported = supported_depths(format);
    if supported.contains(&desired) {
        return desired;
    }
    let lower = supported.iter().copied().filter(|d| d.bits() < desired.bits()).max_by_key(|d| d.bits());
    lower.unwrap_or(supported[0])
}

fn attribute_default_depth(kind: AttributeKind, format: BakeFormat) -> BitDepth {
    let desired = if kind == AttributeKind::Normal { BitDepth::Sixteen } else { BitDepth::Eight };
    nearest_supported(format, desired)
}

fn pass_depth(scene: &Scene, instance: &crate::geom::Instance, request: &BakeRequest, pass: &ResolvedPass) -> BitDepth {
    if let Some(depth) = pass.depth {
        return depth;
    }
    match &pass.kind {
        PassKind::Attribute { kind, .. } => {
            let source = match &pass.pass {
                BakePass::Attribute(name) => attribute_source_depth(scene, instance, name),
                _ => 0,
            };
            if source == 0 {
                attribute_default_depth(*kind, pass.format)
            } else {
                let desired = if source <= 8 { BitDepth::Eight } else if source <= 16 { BitDepth::Sixteen } else { BitDepth::ThirtyTwo };
                nearest_supported(pass.format, desired)
            }
        }
        _ => request.depth,
    }
}

fn pass_color_space(pass: &ResolvedPass, depth: BitDepth) -> &'static str {
    if matches!(&pass.kind, PassKind::Beauty) && pass.format != BakeFormat::Exr && depth == BitDepth::Eight {
        "sRGB"
    } else {
        "linear"
    }
}

enum ObjectBake {
    Done(BakedObject),
    Cancelled,
}

struct StreamedBake {
    width: u32,
    height: u32,
    passes: Vec<BakedPass>,
    files: Vec<PathBuf>,
    warnings: Vec<String>,
}

fn cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|c| c.load(Ordering::Relaxed))
}

/// Rasterize one object's UV space. `scene` must have been prepared.
pub fn bake_object(scene: &Scene, request: &BakeRequest, object: &BakeObject) -> Result<BakedObject, String> {
    let passes = resolve_passes(scene, request)?;
    match bake_object_resolved(scene, request, object, &passes, None, None, None)? {
        ObjectBake::Done(baked) => Ok(baked),
        ObjectBake::Cancelled => Err("cancelled".into()),
    }
}

struct BandSetup<'a> {
    scene: &'a Scene,
    request: &'a BakeRequest,
    object: &'a BakeObject,
    instance: &'a crate::geom::Instance,
    mesh: &'a crate::geom::MeshData,
    passes: &'a [ResolvedPass],
    active_passes: Vec<usize>,
    active_attrs: Vec<usize>,
    aov_names: Vec<String>,
    warnings: Vec<String>,
    width: u32,
    height: u32,
    aa: u32,
    samples: u32,
    time: f32,
    camera_pos: Option<Vec3>,
    footprint: f32,
    inv: f32,
}

struct BandResult {
    band_start: u32,
    rows: u32,
    pass_pixels: Vec<Vec<Vec4>>,
    covered: Vec<bool>,
    overlaps: u64,
}

fn prepare_bands<'a>(scene: &'a Scene, request: &'a BakeRequest, object: &'a BakeObject, passes: &'a [ResolvedPass]) -> Result<BandSetup<'a>, String> {
    let width = request.width.max(1);
    let height = request.height.max(1);
    let aa = if request.aa >= 4 { 2 } else { 1 };
    let samples = request.samples.max(1);
    let Some(instance) = scene.geo.instances.get(object.instance as usize) else {
        return Err(format!("no instance {}", object.instance));
    };
    let Some(mesh) = scene.geo.meshes.get(instance.mesh as usize) else {
        return Err(format!("instance {} has no mesh", object.instance));
    };
    if mesh.curves.is_some() {
        return Err(format!("{} is a curve object; RTT-2 bakes triangle meshes only", instance.name));
    }
    if mesh.uvs.is_empty() {
        return Err(format!("{} has no UVs", instance.name));
    }
    if passes.first().is_none_or(|p| !p.pass.is_beauty()) {
        return Err("beauty is always required and first".into());
    }
    let aov_names: Vec<String> = passes
        .iter()
        .filter_map(|p| match &p.pass {
            BakePass::Aov(name) => Some(name.clone()),
            BakePass::Beauty | BakePass::Attribute(_) => None,
        })
        .collect();
    let mut active_passes = Vec::new();
    let mut active_attrs = Vec::new();
    let mut warnings = Vec::new();
    for (pi, pass) in passes.iter().enumerate() {
        if matches!(&pass.kind, PassKind::Attribute { .. }) {
            let name = pass.pass.name();
            let mut found = false;
            let mut missing = Vec::new();
            for &m in &instance.shaders {
                if attribute_of(scene, m, name).is_some() {
                    found = true;
                } else {
                    missing.push(scene.material_names.get(m as usize).map_or("material", |s| s.as_str()));
                }
            }
            if found {
                for m in missing {
                    warnings.push(format!("{}: {m} has no attribute {name}; its texels are zero", instance.name));
                }
                active_attrs.push(pi);
                active_passes.push(pi);
            } else {
                warnings.push(format!("{}: no material has attribute {name}; pass skipped", instance.name));
            }
        } else {
            active_passes.push(pi);
        }
    }
    let time = 0.5f32;
    let camera_pos = if request.view == BakeView::Camera {
        Some(scene.camera.xform_at(time).transform_point3(Vec3::ZERO))
    } else {
        None
    };
    Ok(BandSetup {
        scene,
        request,
        object,
        instance,
        mesh,
        passes,
        active_passes,
        active_attrs,
        aov_names,
        warnings,
        width,
        height,
        aa,
        samples,
        time,
        camera_pos,
        footprint: 1.0 / width.max(height) as f32,
        inv: 1.0 / (aa * aa) as f32,
    })
}

fn bake_band(setup: &BandSetup<'_>, band_start: u32, rows: u32, cancel: Option<&AtomicBool>) -> Result<Option<BandResult>, String> {
    if cancelled(cancel) {
        return Ok(None);
    }
    let width = setup.width;
    let n = (width * rows) as usize;
    let mut covered = vec![0u32; n];
    let mut owner = vec![u32::MAX; n];
    let mut overlap = vec![false; n];
    let mut film = Film::new(width, rows, &setup.aov_names, &setup.scene.options.light_groups);
    let mut attr_sum: Vec<Vec<Vec3>> = setup.active_attrs.iter().map(|_| vec![Vec3::ZERO; n]).collect();
    let mut attr_count: Vec<Vec<u32>> = setup.active_attrs.iter().map(|_| vec![0u32; n]).collect();
    let tracer = Tracer::new(setup.scene);
    let band_end = band_start + rows;

    for prim in 0..setup.mesh.tris.len() as u32 {
        if cancelled(cancel) {
            return Ok(None);
        }
        let tri = setup.mesh.tris[prim as usize];
        let uvs = [setup.mesh.uvs[tri[0] as usize], setup.mesh.uvs[tri[1] as usize], setup.mesh.uvs[tri[2] as usize]];
        let (u0, u1, u2) = (uvs[0], uvs[1], uvs[2]);
        let det = (u1.x - u0.x) * (u2.y - u0.y) - (u1.y - u0.y) * (u2.x - u0.x);
        if det.abs() < 1e-20 {
            continue;
        }
        let min_u = u0.x.min(u1.x).min(u2.x);
        let max_u = u0.x.max(u1.x).max(u2.x);
        let min_v = u0.y.min(u1.y).min(u2.y);
        let max_v = u0.y.max(u1.y).max(u2.y);
        let x0 = (min_u * width as f32).floor().max(0.0) as u32;
        let x1 = ((max_u * width as f32).ceil() as i64 - 1).clamp(0, width as i64 - 1) as u32;
        let gy0 = ((1.0 - max_v) * setup.height as f32).floor().max(0.0) as u32;
        let gy1 = (((1.0 - min_v) * setup.height as f32).ceil() as i64 - 1).clamp(0, setup.height as i64 - 1) as u32;
        if x1 < x0 || gy1 < gy0 {
            continue;
        }
        let y0 = gy0.max(band_start);
        let y1 = gy1.min(band_end - 1);
        if y1 < y0 {
            continue;
        }
        for y in y0..=y1 {
            if cancelled(cancel) {
                return Ok(None);
            }
            let local_y = y - band_start;
            for x in x0..=x1 {
                let at = (local_y * width + x) as usize;
                for sy in 0..setup.aa {
                    for sx in 0..setup.aa {
                        let u = (x as f32 + (sx as f32 + 0.5) / setup.aa as f32) / width as f32;
                        let v = 1.0 - (y as f32 + (sy as f32 + 0.5) / setup.aa as f32) / setup.height as f32;
                        let b1 = ((u - u0.x) * (u2.y - u0.y) - (v - u0.y) * (u2.x - u0.x)) / det;
                        let b2 = ((u1.x - u0.x) * (v - u0.y) - (u1.y - u0.y) * (u - u0.x)) / det;
                        let b0 = 1.0 - b1 - b2;
                        if b0 < -1e-5 || b1 < -1e-5 || b2 < -1e-5 {
                            continue;
                        }
                        covered[at] += 1;
                        if owner[at] == u32::MAX {
                            owner[at] = prim;
                        } else if owner[at] != prim {
                            overlap[at] = true;
                        }
                        let sp = setup.scene.geo.surface_at(setup.object.instance, prim, b1, b2, setup.time);
                        let wo = match setup.camera_pos {
                            Some(cam) => (cam - sp.p).normalize_or_zero(),
                            None => sp.n.normalize_or_zero(),
                        };
                        let wo = if wo.length_squared() > 0.5 { wo } else if sp.n.length_squared() > 1e-20 { sp.n.normalize() } else { Vec3::Z };
                        let dx = (sx as f32 + 0.5) / setup.aa as f32 - 0.5;
                        let dy = (sy as f32 + 0.5) / setup.aa as f32 - 0.5;
                        let d = (dx * dx + dy * dy).sqrt();
                        if !setup.active_attrs.is_empty() {
                            let ctx = shade::ctx_of(setup.scene, &sp, wo, setup.footprint, setup.time);
                            for (ai, &pi) in setup.active_attrs.iter().enumerate() {
                                let name = setup.passes[pi].pass.name();
                                if let Some(attr) = attribute_of(setup.scene, sp.shader, name) {
                                    let v = setup.scene.network.eval(attr.input, &ctx, &setup.scene.textures);
                                    if v.is_finite() {
                                        attr_sum[ai][at] += v;
                                        attr_count[ai][at] += 1;
                                    }
                                }
                            }
                        }
                        for s in 0..setup.samples {
                            let index = (((sy * setup.aa + sx) as u32) * setup.samples + s) as u32;
                            let mut sampler = Sampler::new(x, y, index, setup.request.seed);
                            let mut out = SampleOut::default();
                            tracer.shade_surface(
                                &sp,
                                wo,
                                sp.p,
                                setup.time,
                                setup.footprint,
                                0.0,
                                Vec3::ONE,
                                &mut sampler,
                                &mut out,
                                Transparency::Coverage,
                            );
                            film.add(at, &out, 1.0, d);
                        }
                    }
                }
            }
        }
    }

    let mut pass_pixels = Vec::with_capacity(setup.active_passes.len());
    for &pi in &setup.active_passes {
        let pass = &setup.passes[pi];
        if let PassKind::Attribute { kind, .. } = &pass.kind {
            let Some(ai) = setup.active_attrs.iter().position(|&x| x == pi) else { continue };
            let mut pixels = vec![Vec4::ZERO; n];
            for (i, p) in pixels.iter_mut().enumerate() {
                if attr_count[ai][i] > 0 {
                    let v = attr_sum[ai][i] / attr_count[ai][i] as f32;
                    *p = if kind.is_color() { v.extend(1.0) } else { Vec4::new(v.x, v.x, v.x, 1.0) };
                }
            }
            pass_pixels.push(pixels);
            continue;
        }
        let index = match &pass.kind {
            PassKind::Beauty => film.index_of("RGBA").ok_or("beauty is missing from the film")?,
            PassKind::Aov(_) => film.index_of(pass.pass.name()).ok_or_else(|| format!("AOV {} is missing from the film", pass.pass.name()))?,
            PassKind::Attribute { .. } => unreachable!(),
        };
        let mut pixels = film.pixels(index);
        if pass.pass.is_beauty() {
            for (i, p) in pixels.iter_mut().enumerate() {
                if covered[i] == 0 {
                    *p = setup.request.background;
                } else {
                    p.w = (p.w * covered[i] as f32 * setup.inv).clamp(0.0, 1.0);
                }
            }
        } else if matches!(&pass.kind, PassKind::Aov(AovKind::Alpha)) {
            for (i, p) in pixels.iter_mut().enumerate() {
                let a = (p.x * covered[i] as f32 * setup.inv).clamp(0.0, 1.0);
                *p = Vec4::splat(a);
            }
        }
        pass_pixels.push(pixels);
    }
    let overlaps = overlap.iter().filter(|&&x| x).count() as u64;
    let covered = covered.iter().map(|&c| c > 0).collect();
    Ok(Some(BandResult { band_start, rows, pass_pixels, covered, overlaps }))
}

fn bake_bands<F>(setup: &BandSetup<'_>, cancel: Option<&AtomicBool>, progress: Option<&AtomicU64>, mut notify: Option<&mut dyn FnMut(u64)>, mut on_band: F) -> Result<bool, String>
where
    F: FnMut(BandResult) -> Result<(), String>,
{
    let height = setup.height;
    let threads = rayon::current_num_threads().max(1);
    let target = (threads * 2).max(1) as u32;
    let band_rows = ((height + target - 1) / target).clamp(1, 64);
    let bands: Vec<u32> = (0..height).step_by(band_rows as usize).collect();
    let batch_size = threads.max(1);
    for batch in bands.chunks(batch_size) {
        if cancelled(cancel) {
            return Ok(false);
        }
        let results: Vec<Result<Option<BandResult>, String>> = batch
            .par_iter()
            .map(|&start| {
                let rows = band_rows.min(height - start);
                bake_band(setup, start, rows, cancel)
            })
            .collect();
        for result in results {
            let Some(band) = result? else { return Ok(false) };
            if let Some(counter) = progress {
                counter.fetch_add(band.rows as u64 * setup.width as u64, Ordering::Relaxed);
                if let Some(cb) = notify.as_deref_mut() {
                    cb(counter.load(Ordering::Relaxed));
                }
            }
            on_band(band)?;
        }
    }
    Ok(true)
}

fn bake_object_resolved(scene: &Scene, request: &BakeRequest, object: &BakeObject, passes: &[ResolvedPass], cancel: Option<&AtomicBool>, progress: Option<&AtomicU64>, notify: Option<&mut dyn FnMut(u64)>) -> Result<ObjectBake, String> {
    let setup = prepare_bands(scene, request, object, passes)?;
    let width = setup.width;
    let height = setup.height;
    let n = (width * height) as usize;
    let mut full: Vec<Vec<Vec4>> = setup.active_passes.iter().map(|_| vec![Vec4::ZERO; n]).collect();
    let mut covered = vec![false; n];
    let mut overlaps = 0u64;
    let mut on_band = |band: BandResult| -> Result<(), String> {
        let start = band.band_start as usize * width as usize;
        let end = start + band.rows as usize * width as usize;
        for (k, pixels) in band.pass_pixels.iter().enumerate() {
            full[k][start..end].copy_from_slice(pixels);
        }
        covered[start..end].copy_from_slice(&band.covered);
        overlaps += band.overlaps;
        Ok(())
    };
    let complete = match notify {
        Some(cb) => bake_bands(&setup, cancel, progress, Some(cb), &mut on_band)?,
        None => bake_bands(&setup, cancel, progress, None::<&mut dyn FnMut(u64)>, &mut on_band)?,
    };
    if !complete {
        return Ok(ObjectBake::Cancelled);
    }
    let mut warnings = setup.warnings.clone();
    if overlaps > 0 {
        warnings.push(format!(
            "{}: UV islands overlap on {overlaps} texel{}; the last triangle wins",
            setup.instance.name,
            if overlaps == 1 { "" } else { "s" }
        ));
    }
    let mut images = Vec::new();
    for (k, &pi) in setup.active_passes.iter().enumerate() {
        let pass = &setup.passes[pi];
        let mut pixels = std::mem::take(&mut full[k]);
        fill_padding(&mut pixels, &covered, width, height, request.padding);
        let depth = pass_depth(scene, setup.instance, request, pass);
        let attribute = match &pass.kind {
            PassKind::Attribute { kind, space } => Some((*kind, *space)),
            _ => None,
        };
        images.push(BakedPass {
            pass: pass.pass.clone(),
            pixels,
            channels: pass.channels,
            color_space: pass_color_space(pass, depth),
            format: pass.format,
            depth,
            attribute,
        });
    }
    let beauty = images
        .iter()
        .find(|p| p.pass.is_beauty())
        .map(|p| p.pixels.clone())
        .ok_or("beauty is always required")?;
    Ok(ObjectBake::Done(BakedObject { width, height, pixels: beauty, passes: images, warnings }))
}

fn write_pixels(out: &mut impl std::io::Write, pixels: &[Vec4]) -> Result<(), String> {
    let mut bytes = Vec::with_capacity(pixels.len() * 16);
    for p in pixels {
        for c in p.to_array() {
            bytes.extend_from_slice(&c.to_ne_bytes());
        }
    }
    out.write_all(&bytes).map_err(|e| e.to_string())
}

struct TempBakeDir {
    path: PathBuf,
}

struct PartFile {
    path: PathBuf,
    keep: bool,
}

impl PartFile {
    fn new(path: PathBuf) -> PartFile {
        let _ = std::fs::remove_file(&path);
        PartFile { path, keep: false }
    }

    fn keep(mut self) {
        self.keep = true;
    }
}

impl Drop for PartFile {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

impl TempBakeDir {
    fn new(dir: &Path, instance: u32) -> Result<TempBakeDir, String> {
        let path = dir.join(format!(".aztek-bake-{}-{}", std::process::id(), instance));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        Ok(TempBakeDir { path })
    }
}

impl Drop for TempBakeDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn finalize_file(path: &Path, part: &Path) -> Result<(), String> {
    match std::fs::rename(part, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            let _ = std::fs::remove_file(path);
            match std::fs::rename(part, path) {
                Ok(()) => Ok(()),
                Err(e) => {
                    let _ = std::fs::remove_file(part);
                    Err(format!("{}: {e}", path.display()))
                }
            }
        }
    }
}

fn bake_object_streamed(
    scene: &Scene,
    request: &BakeRequest,
    object: &BakeObject,
    passes: &[ResolvedPass],
    dir: &Path,
    cancel: Option<&AtomicBool>,
    progress: Option<&AtomicU64>,
    notify: Option<&mut dyn FnMut(u64)>,
    mut notify_pass: Option<&mut dyn FnMut(&str, u32)>,
) -> Result<Option<StreamedBake>, String> {
    let setup = prepare_bands(scene, request, object, passes)?;
    let width = setup.width;
    let height = setup.height;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("part") {
                let _ = std::fs::remove_file(path);
            }
        }
    }
    let temp = TempBakeDir::new(dir, object.instance)?;
    let temp_path = temp.path.clone();
    let mut writers = Vec::new();
    for &pi in &setup.active_passes {
        let path = temp_path.join(format!("pass-{pi}.raw"));
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        writers.push(std::io::BufWriter::new(file));
    }
    let mask_path = temp_path.join("covered.raw");
    let mask_file = std::fs::File::create(&mask_path).map_err(|e| e.to_string())?;
    let mut mask = std::io::BufWriter::new(mask_file);
    let mut overlaps = 0u64;
    let mut on_band = |band: BandResult| -> Result<(), String> {
        for (k, pixels) in band.pass_pixels.iter().enumerate() {
            write_pixels(&mut writers[k], pixels)?;
        }
        let bytes: Vec<u8> = band.covered.iter().map(|&b| u8::from(b)).collect();
        mask.write_all(&bytes).map_err(|e| e.to_string())?;
        overlaps += band.overlaps;
        Ok(())
    };
    let bands_result = match notify {
        Some(cb) => bake_bands(&setup, cancel, progress, Some(cb), &mut on_band),
        None => bake_bands(&setup, cancel, progress, None::<&mut dyn FnMut(u64)>, &mut on_band),
    };
    for writer in &mut writers {
        writer.flush().map_err(|e| e.to_string())?;
    }
    mask.flush().map_err(|e| e.to_string())?;
    drop(writers);
    drop(mask);
    let complete = bands_result?;
    if !complete {
        return Ok(None);
    }
    let mask_bytes = std::fs::read(&mask_path).map_err(|e| e.to_string())?;
    let covered: Vec<bool> = mask_bytes.iter().map(|&b| b != 0).collect();
    let mut warnings = setup.warnings.clone();
    if overlaps > 0 {
        warnings.push(format!(
            "{}: UV islands overlap on {overlaps} texel{}; the last triangle wins",
            setup.instance.name,
            if overlaps == 1 { "" } else { "s" }
        ));
    }
    let mut metadata = Vec::new();
    let mut files = Vec::new();
    for &pi in &setup.active_passes {
        if cancelled(cancel) {
            return Ok(None);
        }
        let pass = &setup.passes[pi];
        if let Some(cb) = notify_pass.as_deref_mut() {
            cb(pass.pass.name(), pi as u32);
        }
        let temp_path = temp_path.join(format!("pass-{pi}.raw"));
        let bytes = std::fs::read(&temp_path).map_err(|e| e.to_string())?;
        let mut pixels = Vec::with_capacity(bytes.len() / 16);
        for chunk in bytes.chunks_exact(16) {
            let mut v = [0.0f32; 4];
            for k in 0..4 {
                v[k] = f32::from_ne_bytes(chunk[k * 4..k * 4 + 4].try_into().unwrap());
            }
            pixels.push(Vec4::from_array(v));
        }
        let expected = (width * height) as usize;
        if pixels.len() != expected {
            return Err(format!("streamed pass {pi} has {} texels, expected {expected}", pixels.len()));
        }
        if covered.len() != expected {
            return Err(format!("streamed coverage has {} texels, expected {expected}", covered.len()));
        }
        fill_padding(&mut pixels, &covered, width, height, request.padding);
        let depth = pass_depth(scene, setup.instance, request, pass);
        let color_space = pass_color_space(pass, depth);
        let file_name = pass_file_name(request, pass.pass.name(), pass.format);
        let path = dir.join(&file_name);
        let part = PartFile::new(dir.join(format!("{file_name}.part")));
        if let Err(e) = write_pass(&part.path, width, height, &pass.pass, &pixels, pass.channels, pass.format, depth, color_space) {
            return Err(e);
        }
        finalize_file(&path, &part.path)?;
        part.keep();
        let attribute = match &pass.kind {
            PassKind::Attribute { kind, space } => Some((*kind, *space)),
            _ => None,
        };
        metadata.push(BakedPass {
            pass: pass.pass.clone(),
            pixels: Vec::new(),
            channels: pass.channels,
            color_space,
            format: pass.format,
            depth,
            attribute,
        });
        files.push(path);
        let _ = std::fs::remove_file(temp_path);
    }
    drop(temp);
    Ok(Some(StreamedBake { width, height, passes: metadata, files, warnings }))
}

/// Grow covered texels into their neighbours, one texel at a time, averaging the covered neighbours. The fill keeps
/// alpha clear so a padded gutter is not mistaken for surface coverage.
fn fill_padding(pixels: &mut [Vec4], covered: &[bool], width: u32, height: u32, padding: u32) {
    if padding == 0 {
        return;
    }
    let mut mask = covered.to_vec();
    for _ in 0..padding {
        let was = mask.clone();
        let src = pixels.to_vec();
        for y in 0..height {
            for x in 0..width {
                let at = (y * width + x) as usize;
                if was[at] {
                    continue;
                }
                let mut sum = Vec3::ZERO;
                let mut count = 0u32;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                            continue;
                        }
                        let j = (ny as u32 * width + nx as u32) as usize;
                        if !was[j] {
                            continue;
                        }
                        sum += src[j].truncate();
                        count += 1;
                    }
                }
                if count > 0 {
                    pixels[at] = (sum / count as f32).extend(0.0);
                    mask[at] = true;
                }
            }
        }
    }
}

/// Run a bake and write one file per pass per object plus a `bake.json` manifest in each object's folder.
pub fn bake(scene: &Scene, request: &BakeRequest) -> Result<BakeResult, String> {
    let status = Mutex::new(BakeStatus::default());
    bake_with(scene, request, None, &status, Instant::now(), 0, request.objects.len() as u32, 0, None, true)
}

/// Run a bake whose objects need more than one translated scene. Each group is a scene and the objects of it to bake;
/// the groups run in order and their files and warnings are combined.
pub fn bake_groups(groups: &[(Arc<Scene>, BakeRequest)]) -> Result<BakeResult, String> {
    let status = Mutex::new(BakeStatus::default());
    bake_groups_with(groups, None, &status, Instant::now())
}

fn bake_groups_with(
    groups: &[(Arc<Scene>, BakeRequest)],
    cancel: Option<&AtomicBool>,
    status: &Mutex<BakeStatus>,
    started: Instant,
) -> Result<BakeResult, String> {
    let object_total: u32 = groups.iter().map(|(_, r)| r.objects.len() as u32).sum();
    let mut texel_total = 0u64;
    for (scene, request) in groups {
        let passes = resolve_passes(scene, request)?;
        texel_total += request.objects.len() as u64 * passes.len() as u64 * request.width.max(1) as u64 * request.height.max(1) as u64;
    }
    let mut combined = BakeResult::default();
    let mut object_base = 0u32;
    let mut texel_base = 0u64;
    for (i, (scene, request)) in groups.iter().enumerate() {
        if cancelled(cancel) {
            break;
        }
        let last = i + 1 == groups.len();
        let mut result = bake_with(scene, request, cancel, status, started, object_base, object_total, texel_base, Some(texel_total), last)?;
        let passes = resolve_passes(scene, request)?;
        object_base += request.objects.len() as u32;
        texel_base += request.objects.len() as u64 * passes.len() as u64 * request.width.max(1) as u64 * request.height.max(1) as u64;
        combined.files.append(&mut result.files);
        combined.manifests.append(&mut result.manifests);
        combined.warnings.append(&mut result.warnings);
    }
    {
        let mut st = status.lock().unwrap();
        st.warnings = combined.warnings.clone();
        if combined.files.is_empty() && !cancelled(cancel) {
            st.warnings.push("nothing was baked".into());
        }
    }
    if combined.files.is_empty() && !cancelled(cancel) {
        return Err(format!("nothing to bake: {}", combined.warnings.join("; ")));
    }
    Ok(combined)
}

fn bake_with(
    scene: &Scene,
    request: &BakeRequest,
    cancel: Option<&AtomicBool>,
    status: &Mutex<BakeStatus>,
    started: Instant,
    object_base: u32,
    objects_total: u32,
    texel_base: u64,
    texel_total: Option<u64>,
    finish: bool,
) -> Result<BakeResult, String> {
    let passes = resolve_passes(scene, request)?;
    if request.merge_passes {
        if passes.iter().any(|p| p.format != BakeFormat::Exr) {
            return Err("merge_passes needs EXR for every pass".into());
        }
    }
    let width = request.width.max(1);
    let height = request.height.max(1);
    let total = texel_total.unwrap_or(request.objects.len() as u64 * passes.len() as u64 * width as u64 * height as u64);
    {
        let mut st = status.lock().unwrap();
        st.objects = objects_total;
        st.passes = passes.len() as u32;
        st.texels_total = total;
        st.elapsed = started.elapsed();
    }
    if request.merge_passes && width * height > request.stream_threshold {
        return Err("merge_passes above the streaming threshold is not supported; use one file per pass".into());
    }
    let mut result = BakeResult::default();
    let mut used_folders = HashSet::new();
    for (oi, object) in request.objects.iter().enumerate() {
        if cancelled(cancel) {
            break;
        }
        let Some(instance) = scene.geo.instances.get(object.instance as usize) else {
            result.warnings.push(format!("no instance {}", object.instance));
            continue;
        };
        {
            let mut st = status.lock().unwrap();
            st.object = instance.name.clone();
            st.object_index = object_base + oi as u32;
            st.pass = passes.first().map(|p| p.pass.name().to_string()).unwrap_or_default();
            st.pass_index = 0;
            st.texels_done = (texel_base + oi as u64 * passes.len() as u64 * width as u64 * height as u64).min(total);
            st.elapsed = started.elapsed();
            st.warnings = result.warnings.clone();
        }
        let base = folder_name(&instance.name, object.instance);
        let mut folder = base.clone();
        let mut k = 1u32;
        while !used_folders.insert(folder.clone()) {
            folder = format!("{base}_{k}");
            k += 1;
        }
        let dir = request.output_folder.join(&folder);
        let progress = AtomicU64::new(0);
        let mut notify = |done: u64| {
            let mut st = status.lock().unwrap();
            let base = texel_base + oi as u64 * passes.len() as u64 * width as u64 * height as u64;
            st.texels_done = (base + done * passes.len() as u64).min(total);
            st.elapsed = started.elapsed();
        };
        let mut notify_pass = |name: &str, index: u32| {
            let mut st = status.lock().unwrap();
            st.pass = name.to_string();
            st.pass_index = index;
            st.elapsed = started.elapsed();
        };
        let streaming = width * height > request.stream_threshold;
        let (baked, streamed_files) = if streaming {
            match bake_object_streamed(scene, request, object, &passes, &dir, cancel, Some(&progress), Some(&mut notify), Some(&mut notify_pass)) {
                Ok(Some(streamed)) => (
                    BakedObject { width: streamed.width, height: streamed.height, pixels: Vec::new(), passes: streamed.passes, warnings: streamed.warnings },
                    Some(streamed.files),
                ),
                Ok(None) => break,
                Err(e) => {
                    result.warnings.push(e);
                    continue;
                }
            }
        } else {
            match bake_object_resolved(scene, request, object, &passes, cancel, Some(&progress), Some(&mut notify)) {
                Ok(ObjectBake::Done(b)) => (b, None),
                Ok(ObjectBake::Cancelled) => break,
                Err(e) => {
                    result.warnings.push(e);
                    continue;
                }
            }
        };
        result.warnings.extend(baked.warnings.iter().cloned());
        let materials: Vec<String> = instance
            .shaders
            .iter()
            .filter_map(|&i| scene.material_names.get(i as usize).cloned())
            .collect();
        let mut manifest_passes = Vec::new();
        if let Some(files) = streamed_files {
            for (p, path) in baked.passes.iter().zip(files.iter()) {
                let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("pass");
                result.files.push(path.clone());
                manifest_passes.push(pass_json(request, p, file_name));
            }
        } else if request.merge_passes {
            if cancelled(cancel) {
                break;
            }
            let depth = baked.passes.first().map_or(BitDepth::Sixteen, |p| p.depth);
            if baked.passes.iter().any(|p| p.depth != depth) {
                return Err(format!("{}: merge_passes needs one bit depth for every pass", instance.name));
            }
            let file_name = pass_file_name(request, "passes", BakeFormat::Exr);
            let path = dir.join(&file_name);
            let layers: Vec<ExrLayer<'_>> = baked
                .passes
                .iter()
                .map(|p| ExrLayer { pass: &p.pass, pixels: &p.pixels, channels: p.channels })
                .collect();
            write_exr_layers(&path, baked.width, baked.height, &layers, depth == BitDepth::Sixteen, true)?;
            result.files.push(path.clone());
            for p in &baked.passes {
                manifest_passes.push(pass_json(request, p, &file_name));
            }
            {
                let mut st = status.lock().unwrap();
                st.pass = "merged".into();
                st.pass_index = baked.passes.len() as u32;
                st.texels_done = (texel_base + (oi as u64 + 1) * passes.len() as u64 * width as u64 * height as u64).min(total);
                st.elapsed = started.elapsed();
                st.warnings = result.warnings.clone();
            }
        } else {
            for (pi, p) in baked.passes.iter().enumerate() {
                if cancelled(cancel) {
                    break;
                }
                {
                    let mut st = status.lock().unwrap();
                    st.pass = p.pass.name().to_string();
                    st.pass_index = pi as u32;
                    st.texels_done = (texel_base + oi as u64 * passes.len() as u64 * width as u64 * height as u64 + pi as u64 * width as u64 * height as u64).min(total);
                    st.elapsed = started.elapsed();
                    st.warnings = result.warnings.clone();
                }
                let file_name = pass_file_name(request, p.pass.name(), p.format);
                let path = dir.join(&file_name);
                write_pass(&path, baked.width, baked.height, &p.pass, &p.pixels, p.channels, p.format, p.depth, p.color_space)?;
                result.files.push(path.clone());
                manifest_passes.push(pass_json(request, p, &file_name));
            }
        }
        {
            let mut st = status.lock().unwrap();
            st.texels_done = (texel_base + (oi as u64 + 1) * passes.len() as u64 * width as u64 * height as u64).min(total);
            st.elapsed = started.elapsed();
            st.warnings = result.warnings.clone();
        }
        if cancelled(cancel) && manifest_passes.is_empty() {
            break;
        }
        let manifest = serde_json::json!({
            "object": {
                "name": instance.name.clone(),
                "instance": object.instance,
                "id": instance.id,
                "uv_set": object.uv_set.clone(),
                "uv_set_index": object.uv_set_index,
            },
            "resolution": [baked.width, baked.height],
            "samples": request.samples.max(1),
            "aa": request.aa,
            "padding": request.padding,
            "view": request.view.name(),
            "isolate": request.isolate,
            "merge": request.merge_passes,
            "materials": materials,
            "passes": manifest_passes,
        });
        let manifest_path = dir.join("bake.json");
        if let Some(parent) = manifest_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        result.manifests.push(manifest_path);
    }
    let was_cancelled = cancelled(cancel);
    {
        let mut st = status.lock().unwrap();
        if finish {
            st.done = true;
        }
        st.cancelled = was_cancelled;
        st.elapsed = started.elapsed();
        st.warnings = result.warnings.clone();
        if !was_cancelled && !result.files.is_empty() {
            st.texels_done = st.texels_total;
        }
    }
    if finish && result.files.is_empty() && !was_cancelled {
        return Err(format!("nothing to bake: {}", result.warnings.join("; ")));
    }
    Ok(result)
}

fn pass_json(request: &BakeRequest, pass: &BakedPass, file: &str) -> serde_json::Value {
    let (attribute, attribute_kind, normal_space) = match pass.attribute {
        Some((kind, space)) => (Some(pass.pass.name()), Some(kind.name()), if kind == AttributeKind::Normal { Some(space.name()) } else { None }),
        None => (None, None, None),
    };
    serde_json::json!({
        "pass": pass.pass.name(),
        "file": file,
        "value_kind": pass.pass.value_kind(),
        "attribute": attribute,
        "attribute_kind": attribute_kind,
        "normal_space": normal_space,
        "color_space": pass.color_space,
        "channels": channel_labels(&pass.pass, pass.channels, request.merge_passes),
        "format": format_name(pass.format),
        "bit_depth": pass.depth.bits(),
        "samples": request.samples.max(1),
    })
}

fn pass_file_name(request: &BakeRequest, stem: &str, format: BakeFormat) -> String {
    format!("{}{}.{}", request.name, sanitize_file(stem), format.extension())
}

fn sanitize_file(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.' {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() {
        "pass".into()
    } else {
        out
    }
}

fn folder_name(name: &str, instance: u32) -> String {
    let out = sanitize_file(name);
    if out == "pass" {
        format!("object_{instance}")
    } else {
        out
    }
}

fn format_name(format: BakeFormat) -> &'static str {
    match format {
        BakeFormat::Exr => "exr",
        BakeFormat::Png => "png",
        BakeFormat::Tiff => "tiff",
        BakeFormat::Jpeg => "jpeg",
        BakeFormat::Tga => "tga",
    }
}

fn channel_labels(pass: &BakePass, channels: Channels, merge: bool) -> Vec<String> {
    let name = pass.name();
    match channels {
        Channels::Scalar => {
            let label = if name == "Z" {
                "Z".to_string()
            } else if name == "A" {
                "A".to_string()
            } else if merge {
                format!("{name}.Y")
            } else {
                "Y".to_string()
            };
            vec![label]
        }
        Channels::Rgb => {
            if merge && !pass.is_beauty() {
                vec![format!("{name}.R"), format!("{name}.G"), format!("{name}.B")]
            } else {
                vec!["R".into(), "G".into(), "B".into()]
            }
        }
        Channels::Rgba => {
            if merge && !pass.is_beauty() {
                vec![format!("{name}.R"), format!("{name}.G"), format!("{name}.B"), format!("{name}.A")]
            } else {
                vec!["R".into(), "G".into(), "B".into(), "A".into()]
            }
        }
    }
}

struct ExrLayer<'a> {
    pass: &'a BakePass,
    pixels: &'a [Vec4],
    channels: Channels,
}

fn write_pass(
    path: &Path,
    width: u32,
    height: u32,
    pass: &BakePass,
    pixels: &[Vec4],
    channels: Channels,
    format: BakeFormat,
    depth: BitDepth,
    color_space: &str,
) -> Result<(), String> {
    if !supported_depths(format).contains(&depth) {
        return Err(format!("{} does not support {} bit output", format_name(format), depth.bits()));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if format == BakeFormat::Exr {
        let layer = ExrLayer { pass, pixels, channels };
        return write_exr_layers(path, width, height, &[layer], depth == BitDepth::Sixteen, false);
    }
    write_raster(path, width, height, pixels, channels, format, depth, color_space)
}

fn write_exr_layers(path: &Path, width: u32, height: u32, layers: &[ExrLayer<'_>], half: bool, merge: bool) -> Result<(), String> {
    use exr::prelude::*;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut channels: Vec<AnyChannel<FlatSamples>> = Vec::new();
    for layer in layers {
        let labels = channel_labels(layer.pass, layer.channels, merge);
        for (k, label) in labels.iter().enumerate() {
            let data: Vec<f32> = layer.pixels.iter().map(|p| p[k]).collect();
            let samples = if half {
                FlatSamples::F16(data.iter().map(|&x| f16::from_f32(x)).collect())
            } else {
                FlatSamples::F32(data)
            };
            channels.push(AnyChannel::new(label.as_str(), samples));
        }
    }
    let channels = AnyChannels::sort(channels.into());
    let layer = Layer::new((width as usize, height as usize), LayerAttributes::named("harold"), Encoding::FAST_LOSSLESS, channels);
    let image = Image::from_layer(layer);
    image.write().to_file(path).map_err(|e| e.to_string())
}

fn write_raster(
    path: &Path,
    width: u32,
    height: u32,
    pixels: &[Vec4],
    channels: Channels,
    format: BakeFormat,
    depth: BitDepth,
    color_space: &str,
) -> Result<(), String> {
    // JPEG has no alpha; a colour pass drops it instead of failing.
    let channels = if format == BakeFormat::Jpeg && channels == Channels::Rgba { Channels::Rgb } else { channels };
    if format == BakeFormat::Tiff && depth == BitDepth::ThirtyTwo && channels == Channels::Scalar {
        return write_tiff_scalar_f32(path, width, height, pixels, color_space);
    }
    if depth == BitDepth::Eight {
        let mut bytes = Vec::with_capacity(pixels.len() * channels.count());
        for p in pixels {
            for k in 0..channels.count() {
                let space = if channels == Channels::Rgba && k == 3 { "linear" } else { color_space };
                bytes.push(encode_8(p[k], space));
            }
        }
        let color = match channels {
            Channels::Scalar => image::ExtendedColorType::L8,
            Channels::Rgb => image::ExtendedColorType::Rgb8,
            Channels::Rgba => image::ExtendedColorType::Rgba8,
        };
        return image::save_buffer_with_format(path, &bytes, width, height, color, image_format(format)).map_err(|e| e.to_string());
    }
    if depth == BitDepth::Sixteen {
        let mut bytes = Vec::with_capacity(pixels.len() * channels.count() * 2);
        for p in pixels {
            for k in 0..channels.count() {
                let space = if channels == Channels::Rgba && k == 3 { "linear" } else { color_space };
                bytes.extend_from_slice(&encode_16(p[k], space).to_ne_bytes());
            }
        }
        let color = match channels {
            Channels::Scalar => image::ExtendedColorType::L16,
            Channels::Rgb => image::ExtendedColorType::Rgb16,
            Channels::Rgba => image::ExtendedColorType::Rgba16,
        };
        return image::save_buffer_with_format(path, &bytes, width, height, color, image_format(format)).map_err(|e| e.to_string());
    }
    let mut data: Vec<f32> = Vec::with_capacity(pixels.len() * channels.count());
    for p in pixels {
        for k in 0..channels.count() {
            let space = if channels == Channels::Rgba && k == 3 { "linear" } else { color_space };
            data.push(encode_f32(p[k], space));
        }
    }
    let bytes: &[u8] = bytemuck::cast_slice(&data);
    let color = match channels {
        Channels::Scalar => return Err("32-bit TIFF scalar uses the TIFF writer".into()),
        Channels::Rgb => image::ExtendedColorType::Rgb32F,
        Channels::Rgba => image::ExtendedColorType::Rgba32F,
    };
    image::save_buffer_with_format(path, bytes, width, height, color, image_format(format)).map_err(|e| e.to_string())
}

fn write_tiff_scalar_f32(path: &Path, width: u32, height: u32, pixels: &[Vec4], color_space: &str) -> Result<(), String> {
    use std::io::BufWriter;
    use tiff::encoder::{colortype, TiffEncoder};
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = TiffEncoder::new(BufWriter::new(file)).map_err(|e| e.to_string())?;
    let image = encoder.new_image::<colortype::Gray32Float>(width, height).map_err(|e| e.to_string())?;
    let data: Vec<f32> = pixels.iter().map(|p| encode_f32(p.x, color_space)).collect();
    image.write_data(&data).map_err(|e| e.to_string())
}

fn image_format(format: BakeFormat) -> image::ImageFormat {
    match format {
        BakeFormat::Png => image::ImageFormat::Png,
        BakeFormat::Tiff => image::ImageFormat::Tiff,
        BakeFormat::Jpeg => image::ImageFormat::Jpeg,
        BakeFormat::Tga => image::ImageFormat::Tga,
        BakeFormat::Exr => unreachable!("EXR uses the EXR writer"),
    }
}

fn encode_8(value: f32, color_space: &str) -> u8 {
    let v = if color_space == "sRGB" { linear_to_srgb(value.max(0.0)) } else { value };
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

fn encode_16(value: f32, color_space: &str) -> u16 {
    let v = if color_space == "sRGB" { linear_to_srgb(value.max(0.0)) } else { value };
    (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16
}

fn encode_f32(value: f32, color_space: &str) -> f32 {
    if color_space == "sRGB" {
        linear_to_srgb(value.max(0.0))
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use glam::Mat4;
    use image::GenericImageView;

    use crate::film::id_color;
    use crate::geom::{quad, Instance};
    use crate::lights::{Light, Shape};
    use crate::scene::Options;
    use crate::shader::{AttributeKind, BakeAttribute, Input, Material, Node, NormalSpace, Out, Place2d, Standard};
    use crate::texture::{ColorSpace, TexHandle, TextureKey};

    fn flat(color: Vec3) -> Material {
        Material::Flat { color: Input::Const(color), opacity: Input::c(1.0) }
    }

    fn attr(name: &str, input: Input, kind: AttributeKind) -> BakeAttribute {
        BakeAttribute { name: name.into(), input, kind, normal_space: NormalSpace::World }
    }

    fn file_node(scene: &mut Scene, path: &Path) -> u32 {
        let key = TextureKey { path: path.display().to_string(), space: ColorSpace::Raw };
        let tex = std::sync::Arc::new(TexHandle::new(key, scene.textures.clone()));
        scene.network.add(Node::File {
            tex,
            place: Place2d::default(),
            uv: None,
            default: Vec3::ZERO,
            gain: Vec3::ONE,
            offset: Vec3::ZERO,
            alpha_gain: 1.0,
            alpha_offset: 0.0,
            invert: false,
            alpha_is_luminance: false,
            exposure: 0.0,
        })
    }

    fn write_png(path: &Path, rgba: [u16; 4], bits: u8) {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).unwrap();
        }
        if bits == 16 {
            let mut bytes = Vec::new();
            for c in rgba {
                bytes.extend_from_slice(&c.to_ne_bytes());
            }
            image::save_buffer_with_format(path, &bytes, 1, 1, image::ExtendedColorType::Rgba16, image::ImageFormat::Png).unwrap();
        } else {
            let bytes: Vec<u8> = rgba.iter().map(|&c| (c >> 8) as u8).collect();
            image::save_buffer_with_format(path, &bytes, 1, 1, image::ExtendedColorType::Rgba8, image::ImageFormat::Png).unwrap();
        }
    }

    fn request(w: u32, h: u32) -> BakeRequest {
        let mut r = BakeRequest::beauty(0, std::env::temp_dir());
        r.width = w;
        r.height = h;
        r.samples = 1;
        r.aa = 1;
        r.padding = 0;
        r
    }

    fn plane_mesh() -> crate::geom::MeshData {
        quad(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        )
    }

    fn lit_plane() -> Scene {
        let mut scene = Scene::new(Options {
            diffuse_samples: 1,
            specular_samples: 1,
            diffuse_depth: 0,
            specular_depth: 0,
            total_depth: 0,
            low_light_threshold: 0.0,
            indirect_clamp: 1e9,
            ..Default::default()
        });
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material(
            "grey",
            Material::Standard(Box::new(Standard {
                base: Input::c(1.0),
                base_color: Input::c(0.5),
                specular: Input::c(0.0),
                ..Default::default()
            })),
        );
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.geo.instances[0].id = 3;
        scene.lights.push(Light::new(
            "pt",
            Shape::Point { pos: Vec3::new(0.0, 0.0, 2.0), radius: 0.0 },
            Vec3::splat(10.0),
        ));
        scene.prepare();
        scene
    }

    fn find<'a>(baked: &'a BakedObject, name: &str) -> &'a BakedPass {
        baked.passes.iter().find(|p| p.pass.name() == name).unwrap_or_else(|| panic!("no pass {name}"))
    }

    #[test]
    fn uv_rasterization_covers_the_image() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("flat", flat(Vec3::new(0.8, 0.2, 0.1)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let r = request(8, 8);
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        assert_eq!(baked.pixels.len(), 64);
        for (i, p) in baked.pixels.iter().enumerate() {
            assert!((p.x - 0.8).abs() < 1e-4, "pixel {i}: {p}");
            assert!((p.y - 0.2).abs() < 1e-4, "pixel {i}: {p}");
            assert!((p.z - 0.1).abs() < 1e-4, "pixel {i}: {p}");
            assert!((p.w - 1.0).abs() < 1e-4, "pixel {i} alpha: {p}");
        }
    }

    #[test]
    fn two_materials_on_one_mesh() {
        let mut mesh = plane_mesh();
        mesh.tri_shader = vec![0, 1];
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(mesh));
        let red = scene.add_material("red", flat(Vec3::new(1.0, 0.0, 0.0)));
        let green = scene.add_material("green", flat(Vec3::new(0.0, 1.0, 0.0)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![red, green]));
        scene.prepare();
        let r = request(8, 8);
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        // UV (0.75, 0.25) is on the first triangle, UV (0.25, 0.75) on the second.
        let a = baked.pixels[(6 * 8 + 6) as usize];
        let b = baked.pixels[(2 * 8 + 2) as usize];
        assert!((a.x - 1.0).abs() < 1e-4 && a.y < 1e-4, "first triangle: {a}");
        assert!((b.y - 1.0).abs() < 1e-4 && b.x < 1e-4, "second triangle: {b}");
    }

    #[test]
    fn plane_matches_a_known_shade() {
        let scene = lit_plane();
        let mut r = request(1, 1);
        r.samples = 1;
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        let p = baked.pixels[0];
        let expect = 0.5 / std::f32::consts::PI * 10.0 / 4.0;
        assert!((p.x - expect).abs() / expect < 1e-3, "{} vs {expect}", p.x);
        assert!((p.w - 1.0).abs() < 1e-4, "alpha: {p}");
    }

    #[test]
    fn padding_fills_the_gutter_and_leaves_the_far_background() {
        let mut mesh = plane_mesh();
        mesh.uvs = vec![
            glam::Vec2::new(0.0, 0.0),
            glam::Vec2::new(0.5, 0.0),
            glam::Vec2::new(0.5, 0.5),
            glam::Vec2::new(0.0, 0.5),
        ];
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(mesh));
        let m = scene.add_material("flat", flat(Vec3::new(0.25, 0.5, 0.75)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let mut r = request(8, 8);
        r.padding = 2;
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        // The quad covers u and v from 0 to 0.5, so the lower left of the image. Padding grows two texels.
        let gutter = baked.pixels[(5 * 8 + 5) as usize];
        assert!((gutter.x - 0.25).abs() < 1e-4, "gutter: {gutter}");
        assert!((gutter.w - 0.0).abs() < 1e-4, "gutter alpha: {gutter}");
        let far = baked.pixels[7];
        assert!(far.truncate().length() < 1e-6, "far background: {far}");
        assert!((far.w - 0.0).abs() < 1e-4, "far background alpha: {far}");
    }

    #[test]
    fn every_standard_aov_name_resolves() {
        let scene = lit_plane();
        let mut r = request(1, 1);
        r.passes = vec![BakePassSpec::beauty()];
        for name in crate::film::AOV_NAMES {
            if *name != "RGBA" {
                r.passes.push(BakePassSpec::aov(*name));
            }
        }
        let passes = resolve_passes(&scene, &r).unwrap();
        assert_eq!(passes.len(), crate::film::AOV_NAMES.len());
        assert!(passes[0].pass.is_beauty());
    }

    #[test]
    fn data_and_lit_aovs_on_a_known_plane() {
        let scene = lit_plane();
        let mut r = request(1, 1);
        r.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::aov("N"),
            BakePassSpec::aov("P"),
            BakePassSpec::aov("Z"),
            BakePassSpec::aov("albedo"),
            BakePassSpec::aov("object_id"),
            BakePassSpec::aov("material_id"),
            BakePassSpec::aov("diffuse_direct"),
            BakePassSpec::aov("diffuse_indirect"),
        ];
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        assert_eq!(baked.passes.len(), 9);
        assert!(baked.passes[0].pass.is_beauty());
        let n = find(&baked, "N").pixels[0];
        assert!((n.x).abs() < 1e-4 && (n.y).abs() < 1e-4 && (n.z - 1.0).abs() < 1e-4, "N: {n}");
        let p = find(&baked, "P").pixels[0];
        assert!(p.truncate().length() < 1e-4, "P: {p}");
        assert!(find(&baked, "Z").pixels[0].x.abs() < 1e-6, "Z: {:?}", find(&baked, "Z").pixels[0]);
        let albedo = find(&baked, "albedo").pixels[0];
        assert!((albedo.x - 0.5).abs() < 1e-4, "albedo: {albedo}");
        let object = find(&baked, "object_id").pixels[0];
        let expect_object = id_color(3);
        assert!((object.truncate() - expect_object).length() < 1e-5, "object id: {object}");
        let material = find(&baked, "material_id").pixels[0];
        let expect_material = id_color(1 + 7919);
        assert!((material.truncate() - expect_material).length() < 1e-5, "material id: {material}");
        let expect = 0.5 / std::f32::consts::PI * 10.0 / 4.0;
        let direct = find(&baked, "diffuse_direct").pixels[0];
        assert!((direct.x - expect).abs() / expect < 1e-3, "direct: {direct}");
        let indirect = find(&baked, "diffuse_indirect").pixels[0];
        assert!(indirect.truncate().length() < 1e-6, "indirect: {indirect}");
    }

    #[test]
    fn attributes_evaluate_and_choose_channels_and_default_depths() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("attr", Material::Standard(Box::default()));
        scene.bake_attributes[m as usize] = vec![
            attr("baseColor", Input::Const(Vec3::new(0.25, 0.5, 0.75)), AttributeKind::Color),
            attr("baseMetalness", Input::c(0.4), AttributeKind::Scalar),
            attr("coatDarkening", Input::c(0.6), AttributeKind::Scalar),
            attr("geometryThinWalled", Input::c(1.0), AttributeKind::Bool),
            attr("normalCamera", Input::Const(Vec3::new(0.5, 0.5, 1.0)), AttributeKind::Normal),
        ];
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let mut r = request(2, 2);
        r.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::attribute("baseColor"),
            BakePassSpec::attribute("baseMetalness"),
            BakePassSpec::attribute("coatDarkening"),
            BakePassSpec::attribute("geometryThinWalled"),
            BakePassSpec::attribute("normalCamera"),
        ];
        r.format = BakeFormat::Png;
        r.depth = BitDepth::Eight;
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        let color = find(&baked, "baseColor");
        assert_eq!(color.channels, Channels::Rgb);
        assert_eq!(color.depth, BitDepth::Eight);
        assert!((color.pixels[0].x - 0.25).abs() < 1e-6 && (color.pixels[0].y - 0.5).abs() < 1e-6 && (color.pixels[0].z - 0.75).abs() < 1e-6);
        let scalar = find(&baked, "baseMetalness");
        assert_eq!(scalar.channels, Channels::Scalar);
        assert_eq!(scalar.depth, BitDepth::Eight);
        assert!((scalar.pixels[0].x - 0.4).abs() < 1e-6);
        let data_only = find(&baked, "coatDarkening");
        assert_eq!(data_only.channels, Channels::Scalar);
        assert!((data_only.pixels[0].x - 0.6).abs() < 1e-6);
        let boolean = find(&baked, "geometryThinWalled");
        assert_eq!(boolean.channels, Channels::Scalar);
        assert!((boolean.pixels[0].x - 1.0).abs() < 1e-6);
        let normal = find(&baked, "normalCamera");
        assert_eq!(normal.channels, Channels::Rgb);
        assert_eq!(normal.depth, BitDepth::Sixteen);
        assert_eq!(normal.attribute, Some((AttributeKind::Normal, NormalSpace::World)));
        assert!((normal.pixels[0].x - 0.5).abs() < 1e-6 && (normal.pixels[0].z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn attribute_depth_follows_source_textures_and_per_pass_override() {
        let dir = temp_dir("attribute-depth");
        let eight = dir.join("red8.png");
        let sixteen = dir.join("green16.png");
        write_png(&eight, [65535, 0, 0, 65535], 8);
        write_png(&sixteen, [0, 65535, 0, 65535], 16);
        let mut mesh = plane_mesh();
        mesh.tri_shader = vec![0, 1];
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(mesh));
        let m8 = scene.add_material("eight", Material::Standard(Box::default()));
        let m16 = scene.add_material("sixteen", Material::Standard(Box::default()));
        let t8 = file_node(&mut scene, &eight);
        let t16 = file_node(&mut scene, &sixteen);
        scene.bake_attributes[m8 as usize] = vec![attr("baseColor", Input::Link(t8, Out::Rgb), AttributeKind::Color)];
        scene.bake_attributes[m16 as usize] = vec![attr("baseColor", Input::Link(t16, Out::Rgb), AttributeKind::Color)];
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m8, m16]));
        scene.prepare();
        let mut r = request(4, 4);
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::attribute("baseColor")];
        r.format = BakeFormat::Png;
        r.depth = BitDepth::Eight;
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        let pass = find(&baked, "baseColor");
        assert_eq!(pass.depth, BitDepth::Sixteen, "highest source depth wins");
        assert!(pass.pixels[(3 * 4 + 3) as usize].x > 0.9, "first face red: {:?}", pass.pixels[(3 * 4 + 3) as usize]);
        assert!(pass.pixels[0].y > 0.9, "second face green: {:?}", pass.pixels[0]);
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::attribute("baseColor").with_depth(BitDepth::Eight)];
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        assert_eq!(find(&baked, "baseColor").depth, BitDepth::Eight, "per-pass override wins");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn attribute_manifest_records_kind_space_and_depth() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("attr", Material::Standard(Box::default()));
        scene.bake_attributes[m as usize] = vec![
            attr("baseColor", Input::Const(Vec3::new(0.25, 0.5, 0.75)), AttributeKind::Color),
            attr("normalCamera", Input::Const(Vec3::new(0.5, 0.5, 1.0)), AttributeKind::Normal),
        ];
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let dir = temp_dir("attribute-manifest");
        let mut r = request(2, 2);
        r.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::attribute("baseColor"),
            BakePassSpec::attribute("normalCamera"),
        ];
        r.format = BakeFormat::Png;
        r.depth = BitDepth::Eight;
        r.output_folder = dir.clone();
        let result = bake(&scene, &r).unwrap();
        assert_eq!(result.files.len(), 3);
        let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&result.manifests[0]).unwrap()).unwrap();
        let color = &manifest["passes"][1];
        assert_eq!(color["pass"], "baseColor");
        assert_eq!(color["value_kind"], "attribute");
        assert_eq!(color["attribute_kind"], "color");
        assert_eq!(color["color_space"], "linear");
        assert_eq!(color["bit_depth"], 8);
        assert_eq!(color["channels"], serde_json::json!(["R", "G", "B"]));
        let normal = &manifest["passes"][2];
        assert_eq!(normal["pass"], "normalCamera");
        assert_eq!(normal["attribute_kind"], "normal");
        assert_eq!(normal["normal_space"], "world");
        assert_eq!(normal["bit_depth"], 16);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn attribute_pass_without_material_attribute_is_skipped() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("flat", flat(Vec3::ONE));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let mut r = request(2, 2);
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::attribute("baseColor")];
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        assert_eq!(baked.passes.len(), 1);
        assert!(baked.warnings.iter().any(|w| w.contains("no material has attribute baseColor")), "{:?}", baked.warnings);
    }

    #[test]
    fn light_group_pass_uses_only_its_light() {
        let mut scene = lit_plane();
        let key = scene.group_index("key");
        scene.lights[0].group = key;
        scene.lights.push(Light::new(
            "fill",
            Shape::Point { pos: Vec3::new(0.0, 0.0, 2.0), radius: 0.0 },
            Vec3::splat(5.0),
        ));
        scene.prepare();
        let mut r = request(1, 1);
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("RGBA_key")];
        let baked = bake_object(&scene, &r, &r.objects[0]).unwrap();
        let expect = 0.5 / std::f32::consts::PI * 10.0 / 4.0;
        let key_pass = find(&baked, "RGBA_key").pixels[0];
        assert!((key_pass.x - expect).abs() / expect < 1e-3, "key group: {key_pass}");
        let beauty = baked.pixels[0];
        assert!((beauty.x - expect * 1.5).abs() / (expect * 1.5) < 1e-3, "beauty: {beauty}");
    }

    #[test]
    fn format_and_depth_matrix_and_unsupported_pair() {
        let pixels = vec![Vec4::new(0.25, 0.5, 0.75, 1.0); 4];
        let matrix = [
            (BakeFormat::Exr, BitDepth::Sixteen),
            (BakeFormat::Exr, BitDepth::ThirtyTwo),
            (BakeFormat::Png, BitDepth::Eight),
            (BakeFormat::Png, BitDepth::Sixteen),
            (BakeFormat::Tiff, BitDepth::Eight),
            (BakeFormat::Tiff, BitDepth::Sixteen),
            (BakeFormat::Tiff, BitDepth::ThirtyTwo),
            (BakeFormat::Jpeg, BitDepth::Eight),
            (BakeFormat::Tga, BitDepth::Eight),
        ];
        for (format, depth) in matrix {
            let dir = temp_dir(&format!("matrix-{}-{}", format_name(format), depth.bits()));
            let rgb = dir.join(format!("N.{}", format.extension()));
            write_pass(&rgb, 2, 2, &BakePass::Aov("N".into()), &pixels, Channels::Rgb, format, depth, "linear").unwrap();
            assert!(rgb.is_file(), "{} {} RGB", format_name(format), depth.bits());
            if format == BakeFormat::Exr {
                let (w, h, ch) = read_exr_channels(&rgb);
                assert_eq!((w, h), (2, 2));
                assert_eq!(ch.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), vec!["B", "G", "R"]);
            } else {
                let img = image::ImageReader::open(&rgb).unwrap().with_guessed_format().unwrap().decode().unwrap();
                assert_eq!(img.dimensions(), (2, 2));
            }
            let scalar = dir.join(format!("Z.{}", format.extension()));
            write_pass(&scalar, 2, 2, &BakePass::Aov("Z".into()), &pixels, Channels::Scalar, format, depth, "linear").unwrap();
            assert!(scalar.is_file(), "{} {} scalar", format_name(format), depth.bits());
            if format == BakeFormat::Exr {
                let (_, _, ch) = read_exr_channels(&scalar);
                assert_eq!(ch.len(), 1);
                assert_eq!(ch[0].0, "Z");
            } else if format == BakeFormat::Tiff && depth == BitDepth::ThirtyTwo {
                let file = std::fs::File::open(&scalar).unwrap();
                let mut dec = tiff::decoder::Decoder::new(std::io::BufReader::new(file)).unwrap();
                assert_eq!(dec.dimensions().unwrap(), (2, 2));
                assert_eq!(dec.colortype().unwrap(), tiff::ColorType::Gray(32));
                assert!(matches!(dec.read_image().unwrap(), tiff::decoder::DecodingResult::F32(v) if v.len() == 4));
            } else {
                let img = image::ImageReader::open(&scalar).unwrap().with_guessed_format().unwrap().decode().unwrap();
                assert_eq!(img.dimensions(), (2, 2));
            }
            let _ = std::fs::remove_dir_all(&dir);
        }

        let scene = lit_plane();
        let dir = temp_dir("unsupported");
        let mut r = request(2, 2);
        r.format = BakeFormat::Png;
        r.depth = BitDepth::ThirtyTwo;
        r.output_folder = dir.clone();
        let err = bake(&scene, &r).unwrap_err();
        assert!(err.contains("32 bit"), "{err}");
        assert!(!dir.exists() || std::fs::read_dir(&dir).unwrap().next().is_none());
    }

    #[test]
    fn per_pass_override_and_manifest() {
        let scene = lit_plane();
        let dir = temp_dir("override");
        let mut r = request(2, 2);
        r.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::aov("N").with_format(BakeFormat::Tiff).with_depth(BitDepth::ThirtyTwo),
        ];
        r.format = BakeFormat::Png;
        r.depth = BitDepth::Eight;
        r.output_folder = dir.clone();
        let result = bake(&scene, &r).unwrap();
        assert_eq!(result.files.len(), 2);
        assert!(result.files.iter().any(|p| p.file_name().unwrap() == "beauty.png"));
        assert!(result.files.iter().any(|p| p.file_name().unwrap() == "N.tif"));
        let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&result.manifests[0]).unwrap()).unwrap();
        assert_eq!(manifest["passes"].as_array().unwrap().len(), 2);
        assert_eq!(manifest["passes"][0]["pass"], "beauty");
        assert_eq!(manifest["passes"][0]["format"], "png");
        assert_eq!(manifest["passes"][0]["bit_depth"], 8);
        assert_eq!(manifest["passes"][1]["format"], "tiff");
        assert_eq!(manifest["passes"][1]["bit_depth"], 32);
    }

    #[test]
    fn merged_exr_prefixes_channels() {
        let scene = lit_plane();
        let dir = temp_dir("merged");
        let mut r = request(2, 2);
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("N"), BakePassSpec::aov("Z")];
        r.merge_passes = true;
        r.output_folder = dir.clone();
        let result = bake(&scene, &r).unwrap();
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].file_name().unwrap(), "passes.exr");
        let (_, _, channels) = read_exr_channels(&result.files[0]);
        let names: Vec<&str> = channels.iter().map(|c| c.0.as_str()).collect();
        for name in ["R", "G", "B", "A", "N.R", "N.G", "N.B", "Z"] {
            assert!(names.contains(&name), "missing {name} in {names:?}");
        }
    }

    #[test]
    fn bake_job_runs_to_completion_and_reports_status() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("flat", flat(Vec3::new(0.2, 0.4, 0.6)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let dir = temp_dir("job-done");
        let mut r = request(8, 8);
        r.samples = 1;
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("N"), BakePassSpec::aov("Z"), BakePassSpec::aov("albedo")];
        r.output_folder = dir.clone();
        let mut job = Bake::start(Arc::new(scene), r, 1);
        job.wait();
        let status = job.status();
        assert!(status.done, "{status:?}");
        assert!(!status.cancelled, "{status:?}");
        assert_eq!(status.objects, 1);
        assert_eq!(status.passes, 4);
        assert_eq!(status.texels_total, 8 * 8 * 4);
        assert_eq!(status.texels_done, status.texels_total);
        assert!(!status.object.is_empty() && !status.pass.is_empty(), "{status:?}");
        let result = job.result().unwrap().unwrap();
        assert_eq!(result.files.len(), 4);
        assert_eq!(result.manifests.len(), 1);
        for f in &result.files {
            assert!(f.is_file(), "{}", f.display());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bake_job_reports_progress_while_running() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("flat", flat(Vec3::new(0.2, 0.4, 0.6)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let dir = temp_dir("job-progress");
        let mut r = request(512, 512);
        r.samples = 8;
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("N"), BakePassSpec::aov("Z"), BakePassSpec::aov("albedo")];
        r.output_folder = dir.clone();
        let mut job = Bake::start(Arc::new(scene), r, 1);
        let mut saw_running = false;
        let mut saw_progress = false;
        for _ in 0..1000 {
            let st = job.status();
            if !st.done {
                saw_running = true;
                if st.texels_done > 0 {
                    saw_progress = true;
                }
            }
            if st.done {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        job.wait();
        let st = job.status();
        assert!(saw_running, "the job finished before a status was read");
        assert!(saw_progress, "no progress was reported: {st:?}");
        assert!(st.done && !st.cancelled, "{st:?}");
        assert!(st.texels_done <= st.texels_total, "{st:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bake_job_cancels_and_keeps_only_complete_files() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("flat", flat(Vec3::new(0.2, 0.4, 0.6)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let dir = temp_dir("job-cancel");
        let mut r = request(1024, 1024);
        r.samples = 8;
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("N"), BakePassSpec::aov("Z"), BakePassSpec::aov("albedo")];
        r.output_folder = dir.clone();
        let mut job = Bake::start(Arc::new(scene), r, 1);
        job.cancel();
        let st = job.status();
        assert!(st.done, "{st:?}");
        assert!(st.cancelled, "{st:?}");
        if let Some(Ok(result)) = job.result() {
            for f in &result.files {
                assert!(f.is_file(), "a completed file is missing: {}", f.display());
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn attr_plane() -> Scene {
        let mut scene = lit_plane();
        let m = scene.geo.instances[0].shaders[0];
        scene.bake_attributes[m as usize] = vec![
            attr("baseColor", Input::Const(Vec3::new(0.2, 0.4, 0.6)), AttributeKind::Color),
            attr("baseMetalness", Input::c(0.35), AttributeKind::Scalar),
            attr("coatDarkening", Input::c(0.6), AttributeKind::Scalar),
        ];
        scene
    }

    #[test]
    fn serial_and_all_threads_are_bit_identical() {
        let dir_a = temp_dir("serial");
        let dir_b = temp_dir("parallel");
        let mut ra = request(64, 64);
        ra.samples = 2;
        ra.aa = 1;
        ra.padding = 2;
        ra.format = BakeFormat::Png;
        ra.depth = BitDepth::Eight;
        ra.stream_threshold = 1024 * 1024;
        ra.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::aov("N"),
            BakePassSpec::attribute("baseColor"),
            BakePassSpec::attribute("baseMetalness"),
        ];
        ra.output_folder = dir_a.clone();
        let mut rb = ra.clone();
        rb.output_folder = dir_b.clone();
        let serial = {
            let scene = attr_plane();
            let mut job = Bake::start(Arc::new(scene), ra, 1);
            job.wait();
            job.result().unwrap().unwrap()
        };
        let parallel = {
            let scene = attr_plane();
            let mut job = Bake::start(Arc::new(scene), rb, 0);
            job.wait();
            job.result().unwrap().unwrap()
        };
        assert_eq!(serial.files.len(), parallel.files.len());
        for (a, b) in serial.files.iter().zip(parallel.files.iter()) {
            assert_eq!(a.file_name(), b.file_name());
            assert_eq!(std::fs::read(a).unwrap(), std::fs::read(b).unwrap(), "{} differs", a.display());
        }
        assert_eq!(std::fs::read(&serial.manifests[0]).unwrap(), std::fs::read(&parallel.manifests[0]).unwrap());
        let _ = std::fs::remove_dir_all(&dir_a);
        let _ = std::fs::remove_dir_all(&dir_b);
    }

    #[test]
    fn streaming_path_matches_full_buffers() {
        let dir_stream = temp_dir("stream");
        let dir_full = temp_dir("full");
        let scene = attr_plane();
        let mut stream = request(32, 32);
        stream.samples = 2;
        stream.aa = 1;
        stream.padding = 2;
        stream.format = BakeFormat::Png;
        stream.depth = BitDepth::Eight;
        stream.stream_threshold = 1;
        stream.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::aov("N"),
            BakePassSpec::attribute("baseColor"),
            BakePassSpec::attribute("baseMetalness"),
        ];
        stream.output_folder = dir_stream.clone();
        let mut full = stream.clone();
        full.stream_threshold = 1024 * 1024;
        full.output_folder = dir_full.clone();
        let streamed = bake(&scene, &stream).unwrap();
        let buffered = bake(&scene, &full).unwrap();
        assert_eq!(streamed.files.len(), buffered.files.len());
        for (a, b) in streamed.files.iter().zip(buffered.files.iter()) {
            assert_eq!(a.file_name(), b.file_name());
            assert_eq!(std::fs::read(a).unwrap(), std::fs::read(b).unwrap(), "{} differs", a.display());
        }
        assert_eq!(std::fs::read(&streamed.manifests[0]).unwrap(), std::fs::read(&buffered.manifests[0]).unwrap());
        let mut merge = stream.clone();
        merge.merge_passes = true;
        merge.output_folder = temp_dir("stream-merge");
        assert!(bake(&scene, &merge).is_err(), "merge above the streaming threshold is refused");
        let _ = std::fs::remove_dir_all(&dir_stream);
        let _ = std::fs::remove_dir_all(&dir_full);
    }

    #[test]
    #[ignore]
    fn bake_scaling_measurement() {
        let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
        let mut request = request(512, 512);
        request.samples = 4;
        request.aa = 1;
        request.padding = 0;
        request.format = BakeFormat::Exr;
        request.depth = BitDepth::Sixteen;
        request.stream_threshold = 1024 * 1024;
        request.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("N"), BakePassSpec::aov("Z"), BakePassSpec::attribute("baseColor")];
        request.output_folder = temp_dir("scaling-serial");
        let t = std::time::Instant::now();
        let serial = {
            let scene = attr_plane();
            let mut job = Bake::start(Arc::new(scene), request.clone(), 1);
            job.wait();
            job.result().unwrap().unwrap()
        };
        let serial_time = t.elapsed().as_secs_f64();
        request.output_folder = temp_dir("scaling-parallel");
        let t = std::time::Instant::now();
        let parallel = {
            let scene = attr_plane();
            let mut job = Bake::start(Arc::new(scene), request.clone(), 0);
            job.wait();
            job.result().unwrap().unwrap()
        };
        let parallel_time = t.elapsed().as_secs_f64();
        println!(
            "bake scaling: {} threads, serial {:.3}s, parallel {:.3}s, speedup {:.2}x, {} files",
            threads,
            serial_time,
            parallel_time,
            serial_time / parallel_time.max(1e-9),
            parallel.files.len()
        );
        assert_eq!(serial.files.len(), parallel.files.len());
        let _ = std::fs::remove_dir_all(&request.output_folder);
    }

    #[test]
    fn streaming_cleans_temporary_files() {
        let scene = attr_plane();
        let dir = temp_dir("stream-clean");
        let mut r = request(32, 32);
        r.samples = 1;
        r.aa = 1;
        r.padding = 1;
        r.format = BakeFormat::Png;
        r.depth = BitDepth::Eight;
        r.stream_threshold = 1;
        r.passes = vec![BakePassSpec::beauty(), BakePassSpec::aov("N"), BakePassSpec::attribute("baseColor")];
        r.output_folder = dir.clone();
        bake(&scene, &r).unwrap();
        assert!(temp_entries(&dir).is_empty(), "successful streamed bake left temp files: {:?}", temp_entries(&dir));

        let cancel_dir = temp_dir("stream-clean-cancel");
        r.output_folder = cancel_dir.clone();
        r.width = 512;
        r.height = 512;
        r.samples = 8;
        let mut job = Bake::start(Arc::new(attr_plane()), r, 1);
        std::thread::sleep(Duration::from_millis(20));
        job.cancel();
        assert!(temp_entries(&cancel_dir).is_empty(), "cancelled streamed bake left temp files: {:?}", temp_entries(&cancel_dir));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&cancel_dir);
    }

    #[test]
    #[ignore]
    fn bake_streaming_memory_probe() {
        let mut request = request(2048, 2048);
        request.samples = 1;
        request.aa = 1;
        request.padding = 4;
        request.format = BakeFormat::Exr;
        request.depth = BitDepth::Sixteen;
        request.stream_threshold = 1;
        request.passes = vec![
            BakePassSpec::beauty(),
            BakePassSpec::aov("N"),
            BakePassSpec::aov("Z"),
            BakePassSpec::attribute("baseColor"),
            BakePassSpec::attribute("baseMetalness"),
            BakePassSpec::attribute("coatDarkening"),
        ];
        request.output_folder = probe_dir("streaming-memory");
        let root = request.output_folder.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let peak = Arc::new(AtomicU64::new(0));
        let stop_w = stop.clone();
        let peak_w = peak.clone();
        let root_w = root.clone();
        let watcher = std::thread::spawn(move || {
            while !stop_w.load(Ordering::Relaxed) {
                peak_w.fetch_max(temp_disk(&root_w), Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let scene = attr_plane();
        let t = std::time::Instant::now();
        let result = bake(&scene, &request).unwrap();
        stop.store(true, Ordering::Relaxed);
        watcher.join().unwrap();
        let peak_disk = peak.load(Ordering::Relaxed);
        println!(
            "streaming memory probe: {:.3}s, {} files, peak temp disk {:.1} MiB",
            t.elapsed().as_secs_f64(),
            result.files.len(),
            peak_disk as f64 / (1024.0 * 1024.0)
        );
        assert!(temp_entries(&request.output_folder).is_empty(), "streaming left temp files behind");
        let _ = std::fs::remove_dir_all(&request.output_folder);
    }

    #[test]
    fn exr_round_trip_writes_the_manifest() {
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(plane_mesh()));
        let m = scene.add_material("flat", flat(Vec3::new(0.3, 0.6, 0.9)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let dir = temp_dir("exr");
        let mut r = request(4, 4);
        r.output_folder = dir.clone();
        let result = bake(&scene, &r).unwrap();
        assert_eq!(result.files.len(), 1);
        assert!(result.files[0].is_file());
        assert!(result.manifests[0].is_file());
        let (w, h, px) = read_exr(&result.files[0]);
        assert_eq!((w, h), (4, 4));
        let p = px[0];
        assert!((p[0] - 0.3).abs() < 0.01, "{p:?}");
        assert!((p[1] - 0.6).abs() < 0.01, "{p:?}");
        assert!((p[2] - 0.9).abs() < 0.01, "{p:?}");
        assert!((p[3] - 1.0).abs() < 1e-4, "{p:?}");
        let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(&result.manifests[0]).unwrap()).unwrap();
        assert_eq!(manifest["object"]["name"], "target");
        assert_eq!(manifest["resolution"][0], 4);
        assert_eq!(manifest["passes"][0]["pass"], "beauty");
        // A second run with the same request and seed writes the same bytes.
        let dir2 = temp_dir("exr2");
        r.output_folder = dir2.clone();
        let result2 = bake(&scene, &r).unwrap();
        assert_eq!(std::fs::read(&result.files[0]).unwrap(), std::fs::read(&result2.files[0]).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("aztek-bake-aov-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn probe_dir(name: &str) -> PathBuf {
        let base = if Path::new("/var/tmp").is_dir() { PathBuf::from("/var/tmp") } else { std::env::temp_dir() };
        let dir = base.join(format!("aztek-bake-probe-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn temp_entries(root: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let Ok(entries) = std::fs::read_dir(root) else { return out };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(".aztek-bake-") || name.ends_with(".part") {
                out.push(path.clone());
            }
            if path.is_dir() {
                out.extend(temp_entries(&path));
            }
        }
        out
    }

    fn tree_size(path: &Path) -> u64 {
        let Ok(meta) = std::fs::metadata(path) else { return 0 };
        if meta.is_file() {
            return meta.len();
        }
        let Ok(entries) = std::fs::read_dir(path) else { return 0 };
        entries.flatten().map(|e| tree_size(&e.path())).sum()
    }

    fn temp_disk(root: &Path) -> u64 {
        let mut total = 0;
        let Ok(entries) = std::fs::read_dir(root) else { return 0 };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name.starts_with(".aztek-bake-") {
                    total += tree_size(&path);
                } else {
                    total += temp_disk(&path);
                }
            }
        }
        total
    }

    fn read_exr(path: &Path) -> (usize, usize, Vec<[f32; 4]>) {
        use exr::prelude::*;
        let img = read_first_rgba_layer_from_file(
            path,
            |res, _| {
                let (w, h) = (res.width(), res.height());
                (w, h, vec![[0.0f32; 4]; w * h])
            },
            |(w, _h, px), pos, (r, g, b, a): (f32, f32, f32, f32)| {
                px[pos.y() * *w + pos.x()] = [r, g, b, a];
            },
        )
        .unwrap();
        let (w, h, px) = img.layer_data.channel_data.pixels;
        (w, h, px)
    }

    fn read_exr_channels(path: &Path) -> (usize, usize, Vec<(String, Vec<f32>)>) {
        use exr::prelude::*;
        let image = read_first_flat_layer_from_file(path).unwrap();
        let layer = image.layer_data;
        let (w, h) = (layer.size.width(), layer.size.height());
        let channels = layer
            .channel_data
            .list
            .iter()
            .map(|c| (format!("{}", c.name), c.sample_data.values_as_f32().collect()))
            .collect();
        (w, h, channels)
    }
}
