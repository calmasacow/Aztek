//! Render commands: `render` as the reference's, `hrender` as Harold's own, also under the reference renderer's name
//! (compat::RENDER_COMMAND) for scripts written for it, `renderSettings` for output names, and `renderWindowEditor` for the render view's images. The render view's
//! state lives here: the running render, interactive rendering, and kept snapshots.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aztek_ops::{fail, ArgType, Args, CmdResult, CommandDef, Commands, FlagDef};
use aztek_render::bake::{Bake, BakeFormat, BakeObject, BakePass, BakePassSpec, BakeRequest, BakeView, BitDepth};
use aztek_render::film::{aov_kind, AOV_NAMES};
use aztek_render::render::{JobOptions, Render};
use aztek_render::scene::Scene;
use glam::Vec4;
use serde_json::{json, Value};

use super::{settings, Request, Translator};
use crate::session::Session;

type Cmd = CommandDef<Session>;

fn swatch_cmd(s: &mut Session, a: &Args) -> CmdResult {
    let Some(name) = a.pos_str(0) else { fail!("haroldSwatch: name a node") };
    let Some(id) = s.graph.find(name).ok().flatten() else { fail!("haroldSwatch: no node {name}") };
    let sig = format!("{:x}", super::swatch::signature(&mut s.graph, id));
    if a.bool("signature") {
        return Ok(json!(sig));
    }
    let size = a.int("size", 128).clamp(8, 1024) as u32;
    let project = crate::shading::project_dir(s);
    let scene = s.scene_path.clone();
    let Some(pic) = super::swatch::of_node(&mut s.graph, id, size, scene.as_deref(), project.as_deref()) else { fail!("haroldSwatch: {name} has nothing to show") };
    let file = match a.get("file").and_then(Value::as_str) {
        Some(f) => PathBuf::from(f),
        None => std::env::temp_dir().join(format!("aztek_swatch_{}_{}_{size}.ppm", std::process::id(), name.replace(['|', ':', '/'], "_"))),
    };
    let mut bytes = format!("P6\n{} {}\n255\n", pic.width, pic.height).into_bytes();
    bytes.extend(pic.rgba.chunks(4).flat_map(|c| [c[0], c[1], c[2]]));
    if let Err(e) = std::fs::write(&file, bytes) {
        fail!("haroldSwatch: {}: {e}", file.display());
    }
    Ok(json!({"file": file.to_string_lossy(), "width": pic.width, "height": pic.height, "signature": sig, "mean": pic.mean}))
}

/// A kept image in the render view.
#[derive(Clone)]
pub struct Snapshot {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec4>,
    pub info: String,
}

/// How far a render was when its beauty went through the imagers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImagedAt {
    /// Before the first pass was over, at this count of its image, or stopped there.
    Coarse(u64),
    /// Later, at this count of its image.
    Image(u64),
    /// Later, at this pass: some imagers run on whole passes only (`Imager::whole_passes`).
    Pass(u32),
    Done,
}

/// The longest an interactive restart waits for the render under way to be seen.
const SHOW_FIRST: std::time::Duration = std::time::Duration::from_millis(150);

#[derive(Default)]
pub struct State {
    pub translator: Translator,
    pub job: Option<Render>,
    pub bake: Option<Bake>,
    /// Interactive: restart when the scene changes.
    pub ipr: bool,
    /// The render was stopped, or interactive rendering ended, and none has started since.
    pub stopped: bool,
    /// The graph version and time the running render was made from.
    pub made_from: (u64, u64),
    pub request: Request,
    pub snapshots: Vec<Snapshot>,
    pub last_paths: Vec<String>,
    pub log: Vec<String>,
    /// Display settings of the render view.
    pub exposure: f32,
    pub gamma: f32,
    /// The render view shows values as they are, not through the view transform: its colour management off.
    pub display_raw: bool,
    /// Seconds the last translation took, and the restart latency of the last interactive change.
    pub translate_seconds: f64,
    /// The beauty with the imagers run, and what it was made from: the render view asks often, a denoiser is slow.
    pub imaged: std::sync::Mutex<Option<(ImagedAt, Vec<Vec4>)>>,
    /// Something of the current render was fetched for display.
    pub shown: std::sync::atomic::AtomicBool,
    /// The imagers as they are now, when only they changed since the render started: run on its film in place of the
    /// ones it was started with, so an interactive render isn't restarted for a grade.
    pub live_imagers: Option<Vec<aztek_render::imager::Imager>>,
    /// Set by a graph listener on any change other than to an imager, to the options' list of them or to the view
    /// transform.
    pub other_change: Arc<std::sync::atomic::AtomicBool>,
    /// Set by the same listener when the view transform changed: how the picture is shown, not what is rendered.
    pub view_change: Arc<std::sync::atomic::AtomicBool>,
    /// Set by the same listener on a change to an imager or to the options' list of them.
    pub imager_change: Arc<std::sync::atomic::AtomicBool>,
    /// The cameras, and transforms that hold only cameras, changed since the render started.
    pub moved_cameras: Arc<std::sync::Mutex<std::collections::HashSet<crate::plug::NodeId>>>,
    /// The camera shape the render looks through.
    pub camera: Option<crate::plug::NodeId>,
    /// The render's scene is lit by the default lights, which follow that camera.
    pub camera_lights: bool,
    pub listener: Option<i32>,
    /// Counts imager chains run without a restart, so the render view knows to fetch the image again.
    pub imager_generation: u64,
}

impl State {
    /// The imagers the current render's beauty goes through.
    pub fn imagers(&self) -> Option<&Vec<aztek_render::imager::Imager>> {
        self.live_imagers.as_ref().or_else(|| self.job.as_ref().map(|j| &j.scene().options.imagers))
    }
}

/// Whether moving a node moves cameras and nothing else that renders: it is a camera's shape, or holds one at any depth,
/// with nothing beside it but what Harold doesn't draw (transforms, image planes, locators, curves with Render Curve off, constraints),
/// and nothing outside takes a value from any of it.
fn only_a_camera(g: &crate::graph::Graph, id: crate::plug::NodeId) -> bool {
    let mut all = vec![id];
    let mut cameras = false;
    let mut at = 0;
    while let Some(&n) = all.get(at) {
        let Some(node) = g.node(n) else { return false };
        let ty = node.ty().name.as_str();
        if ty == crate::cameras::TYPE {
            cameras = true;
        } else if ty == crate::curves::SHAPE_TYPE {
            if super::strands::may_render(g, n) {
                return false;
            }
        } else if !matches!(ty, "transform" | "locator") && ty != crate::image_plane::TYPE && !crate::constraint::CONSTRAINT_TYPES.contains(&ty) {
            return false;
        }
        all.extend(g.children(n));
        at += 1;
    }
    cameras && !g.drives_outside(&all)
}

/// What a change to the graph is to a render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Heard {
    /// None: a selection.
    Nothing,
    /// The view transform: how the picture is shown.
    Shown,
    /// An imager node, or the options' list of them.
    Imager,
    /// A camera, or a transform that holds only cameras.
    Camera,
    Other,
}

pub(super) fn heard(g: &crate::graph::Graph, change: crate::graph::Change, id: crate::plug::NodeId) -> Heard {
    if matches!(change, crate::graph::Change::Selection) {
        return Heard::Nothing;
    }
    let Some(n) = g.node(id) else { return Heard::Other };
    if crate::color_mgt::only_shown(g, n, change) {
        return Heard::Shown;
    }
    let slot = n.name() == settings::OPTIONS && g.changed_plug().is_some_and(|p| n.ty().attr_index("imagers") == Some(p.attr as usize));
    if n.ty().name.starts_with("aiImager") || slot {
        Heard::Imager
    } else if matches!(change, crate::graph::Change::Value) && only_a_camera(g, id) {
        Heard::Camera
    } else {
        Heard::Other
    }
}

/// Sorts changes into those to cameras, those to imagers, those to the view transform and the others.
fn listen_for_other_changes(s: &mut Session) {
    if s.extras.harold.listener.is_some() {
        return;
    }
    let flag = s.extras.harold.other_change.clone();
    let view = s.extras.harold.view_change.clone();
    let imagers = s.extras.harold.imager_change.clone();
    let cameras = s.extras.harold.moved_cameras.clone();
    let id = s.graph.add_listener(
        Arc::new(move |g: &crate::graph::Graph, change: crate::graph::Change, id: crate::plug::NodeId| match heard(g, change, id) {
            Heard::Nothing => {}
            Heard::Shown => view.store(true, std::sync::atomic::Ordering::Relaxed),
            Heard::Imager => imagers.store(true, std::sync::atomic::Ordering::Relaxed),
            Heard::Camera => {
                cameras.lock().unwrap().insert(id);
            }
            Heard::Other => flag.store(true, std::sync::atomic::Ordering::Relaxed),
        }),
        true,
    );
    s.extras.harold.listener = Some(id);
}

fn f(name: &str, short: &str, ty: ArgType, doc: &str) -> FlagDef {
    FlagDef::new(name, short, ty, Value::Null, doc)
}

fn scene_name(s: &Session) -> String {
    s.scene_path.as_deref().and_then(|p| Path::new(p).file_stem()).map_or("untitled".into(), |x| x.to_string_lossy().to_string())
}

/// Where images go: the project's images folder, the scene's folder's images, or a temporary folder.
pub fn images_dir(s: &mut Session) -> PathBuf {
    if let Some(p) = crate::shading::project_dir(s).filter(|p| !p.is_empty()) {
        return Path::new(&p).join("images");
    }
    if let Some(p) = s.scene_path.as_deref().and_then(|p| Path::new(p).parent()) {
        return p.join("images");
    }
    std::env::temp_dir().join("aztek_images")
}

fn time_key(s: &Session) -> u64 {
    s.graph.time().to_bits()
}

/// Starts a render of the current frame. Interactive renders leave a core free and show a preview first.
pub fn start(s: &mut Session, req: Request, interactive: bool) -> Result<(), String> {
    if let Some(mut j) = s.extras.harold.job.take() {
        j.cancel();
    }
    if let Some(mut b) = s.extras.harold.bake.take() {
        b.cancel();
    }
    let t = std::time::Instant::now();
    listen_for_other_changes(s);
    let mut tr = std::mem::take(&mut s.extras.harold.translator);
    let r = super::translate(s, &mut tr, &Request { interactive, ..req.clone() });
    s.extras.harold.translator = tr;
    let (scene, _) = r?;
    let made_from = (s.graph.scene_version(), time_key(s));
    let camera = super::find_camera(&s.graph, req.camera.as_deref());
    let st = &mut s.extras.harold;
    st.translate_seconds = t.elapsed().as_secs_f64();
    st.log.extend(scene.warnings.iter().cloned());
    st.request = req;
    let threads = scene.options.threads;
    *st.imaged.lock().unwrap() = None;
    st.live_imagers = None;
    st.stopped = false;
    st.job = Some(Render::start(Arc::new(scene), JobOptions { preview: interactive, threads }));
    st.made_from = made_from;
    st.shown.store(false, std::sync::atomic::Ordering::Relaxed);
    st.other_change.store(false, std::sync::atomic::Ordering::Relaxed);
    st.view_change.store(false, std::sync::atomic::Ordering::Relaxed);
    st.imager_change.store(false, std::sync::atomic::Ordering::Relaxed);
    st.moved_cameras.lock().unwrap().clear();
    st.camera = camera;
    st.camera_lights = st.translator.camera_lights;
    Ok(())
}

/// The reference's render view keeps its display settings in a string on the render options
/// (`Color Management.Gamma=2.2;Color Management.Exposure=0;...`). A scene that holds them opens with the render view's
/// exposure and gamma set from them; both apply to the display only, exposure before the view transform and gamma
/// after, as here.
pub fn scene_opened(s: &mut Session) {
    let g = &mut s.graph;
    let Ok(p) = g.plug(&format!("{}.ARV_options", super::settings::OPTIONS)) else { return };
    let Ok(crate::plug::PlugValue::String(text)) = g.value(&p) else { return };
    let (exposure, gamma) = view_options(&text);
    let st = &mut s.extras.harold;
    if let Some(e) = exposure {
        st.exposure = e;
    }
    if let Some(gm) = gamma.filter(|x| *x > 0.0) {
        st.gamma = gm;
    }
}

/// Exposure (stops) and gamma from the reference's render view settings string, where it names them.
pub fn view_options(text: &str) -> (Option<f32>, Option<f32>) {
    let mut out = (None, None);
    for item in text.split(';') {
        let Some((k, v)) = item.split_once('=') else { continue };
        let v = v.trim().parse::<f32>().ok().filter(|x| x.is_finite());
        match k.trim() {
            "Color Management.Exposure" => out.0 = v,
            "Color Management.Gamma" => out.1 = v,
            _ => {}
        }
    }
    out
}

/// How long after its start an interactive render is left alone when an edit waits: one that hasn't been shown gets
/// SHOW_FIRST to be, and one that has as long as the scene took to translate, up to the same.
pub fn hold(shown: bool, translate_seconds: f64) -> std::time::Duration {
    if shown {
        std::time::Duration::from_secs_f64(translate_seconds.max(0.0)).min(SHOW_FIRST)
    } else {
        SHOW_FIRST
    }
}

/// For the render view's poll: `tick`, held back while an edit goes on (`hold`). The view polls often, and restarting
/// each time would cancel every render before it could be seen. A render with nothing to show by the end of its hold is
/// restarted unseen.
pub fn poll(s: &mut Session) -> bool {
    let st = &s.extras.harold;
    if let Some(job) = st.job.as_ref().filter(|_| st.ipr) {
        if job.age() < hold(st.shown.load(std::sync::atomic::Ordering::Relaxed), st.translate_seconds) {
            return false;
        }
    }
    tick(s)
}

/// Restarts an interactive render when the scene or the frame changed. True if it did.
/// When only imagers changed, the render, interactive or finished, goes through them again without restarting. Moving a
/// camera other than the one rendered through is no change to the render, and nor is another view transform.
pub fn tick(s: &mut Session) -> bool {
    let now = (s.graph.scene_version(), time_key(s));
    if now == s.extras.harold.made_from {
        return false;
    }
    if now.1 == s.extras.harold.made_from.1 {
        let moved = cameras_moved(s);
        if moved == Moved::Rendered && s.extras.harold.ipr && look_again(s) {
            return true;
        }
        if moved == Moved::Others || regrade(s) {
            s.extras.harold.made_from = now;
            return false;
        }
    }
    if !s.extras.harold.ipr {
        return false;
    }
    let req = s.extras.harold.request.clone();
    if let Err(e) = start(s, req, true) {
        s.extras.harold.log.push(e);
        // Not tried again until something else changes.
        s.extras.harold.made_from = now;
    }
    true
}

/// What a change since the render started comes to, as far as cameras go.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Moved {
    /// Only cameras it doesn't look through.
    Others,
    /// Only cameras, the one it looks through among them.
    Rendered,
    /// Something else as well, or another camera is the one to render through.
    More,
}

/// Starts the render again through its camera as it is now, with the scene it has: only cameras changed. False, with the
/// render ended, when the scene can't be had and has to be translated.
fn look_again(s: &mut Session) -> bool {
    use std::sync::atomic::Ordering;
    let t = std::time::Instant::now();
    let Some(camera) = s.extras.harold.camera else { return false };
    s.graph.evaluate();
    let lens = super::camera_at(&mut s.graph, camera);
    let made_from = (s.graph.scene_version(), time_key(s));
    let st = &mut s.extras.harold;
    let Some(mut scene) = st.job.take().and_then(super::take_scene) else { return false };
    super::look_through(&mut scene, lens, st.camera_lights);
    // Imagers edited since it was translated ran on its film alone: they are the scene's from here.
    if let Some(now) = st.live_imagers.take() {
        scene.options.imagers = now;
    }
    let threads = scene.options.threads;
    *st.imaged.lock().unwrap() = None;
    st.stopped = false;
    st.job = Some(Render::start(Arc::new(scene), JobOptions { preview: true, threads }));
    st.made_from = made_from;
    st.translate_seconds = t.elapsed().as_secs_f64();
    for flag in [&*st.other_change, &*st.view_change, &*st.imager_change, &st.shown] {
        flag.store(false, Ordering::Relaxed);
    }
    true
}

/// Which cameras moved since the render started, and whether anything else changed. A move of the rendered camera or of
/// what holds it, or another camera becoming the one to render through, counts with the other changes from then on.
fn cameras_moved(s: &mut Session) -> Moved {
    use std::sync::atomic::Ordering;
    let st = &s.extras.harold;
    let g = &s.graph;
    let moved = std::mem::take(&mut *st.moved_cameras.lock().unwrap());
    if moved.is_empty() || st.job.is_none() {
        return Moved::More;
    }
    let alone = !st.other_change.load(Ordering::Relaxed) && !st.imager_change.load(Ordering::Relaxed);
    let camera = super::find_camera(g, st.request.camera.as_deref());
    let mut at = camera.unwrap_or(crate::plug::NO_NODE);
    let mut seen = camera.is_none() || st.camera != camera;
    while !seen && at != crate::plug::NO_NODE {
        seen = moved.contains(&at);
        at = g.parent(at);
    }
    if seen {
        st.other_change.store(true, Ordering::Relaxed);
        return if alone && camera.is_some() && st.camera == camera { Moved::Rendered } else { Moved::More };
    }
    if !alone {
        return Moved::More;
    }
    // The view transform may have changed with them: how the picture is shown, with nothing to run.
    st.view_change.store(false, Ordering::Relaxed);
    Moved::Others
}

/// When only imagers changed since the render started, and the film has every AOV they need: the new chain is run on
/// the render as it goes, with no restart. An imager the render doesn't use (not connected, or turned off) leaves the
/// chain as it was, and nothing is run; nor is it when only the view transform changed. False when the render has to
/// start again.
fn regrade(s: &mut Session) -> bool {
    use std::sync::atomic::Ordering;
    if s.extras.harold.other_change.load(Ordering::Relaxed) || s.extras.harold.job.is_none() {
        return false;
    }
    let mut warnings = Vec::new();
    let now = settings::current_imagers(&mut s.graph, &mut warnings);
    let st = &mut s.extras.harold;
    let view = st.view_change.swap(false, Ordering::Relaxed);
    let Some(job) = st.job.as_ref() else { return false };
    if st.imagers() == Some(&now) {
        // Heard from an imager that doesn't run, or the view transform: nothing to do. Neither: something the listener
        // didn't hear changed, so start again.
        return st.imager_change.swap(false, Ordering::Relaxed) || view;
    }
    let film_aovs = job.aov_names();
    if !aztek_render::imager::needed_aovs(&now).iter().all(|n| film_aovs.iter().any(|a| a == n)) {
        return false;
    }
    st.live_imagers = Some(now);
    st.imager_change.store(false, Ordering::Relaxed);
    st.imager_generation += 1;
    *st.imaged.lock().unwrap() = None;
    true
}

pub fn status(s: &Session) -> Value {
    let st = &s.extras.harold;
    let status = st.job.as_ref().map(Render::status).unwrap_or_default();
    let (w, h) = st.job.as_ref().map_or((0, 0), |j| (j.scene().options.width, j.scene().options.height));
    json!({
        "running": st.job.as_ref().is_some_and(|_| !status.done),
        "ipr": st.ipr,
        "stopped": st.stopped,
        "pass": status.pass,
        "passes": status.passes,
        "done": status.done,
        "preview": status.preview,
        "image": status.image,
        "samples": status.samples,
        "rays": status.rays,
        "raysPerSecond": status.rays_per_second,
        "seconds": status.elapsed.as_secs_f64(),
        "memoryMB": status.memory_bytes as f64 / 1048576.0,
        "translateSeconds": st.translate_seconds,
        "width": w,
        "height": h,
        "aovs": st.job.as_ref().map(Render::aov_names).unwrap_or_default(),
        "snapshots": st.snapshots.iter().map(|x| json!({"name": x.name, "info": x.info, "width": x.width, "height": x.height})).collect::<Vec<_>>(),
        "camera": st.job.as_ref().map(|j| j.scene().camera.name.clone()).unwrap_or_default(),
        "warnings": st.log.iter().rev().take(50).cloned().collect::<Vec<_>>(),
        "exposure": st.exposure,
        "gamma": if st.gamma > 0.0 { st.gamma } else { 1.0 },
        "imagerGeneration": st.imager_generation,
    })
}

/// The beauty of a finished pass through the imagers, a denoiser's guides from the same pass.
fn pass_beauty(job: &Render, pass: &aztek_render::render::FinishedPass, imagers: &[aztek_render::imager::Imager]) -> Option<(u32, u32, Vec<Vec4>)> {
    let (w, h, mut px) = job.pass_image(pass, "RGBA")?;
    let denoises = imagers.iter().any(|i| matches!(i.kind, aztek_render::imager::Kind::Denoise(_)));
    let guide = |name: &str| if denoises { job.pass_image(pass, name).map(|x| x.2) } else { None };
    let (albedo, normal) = (guide("albedo"), guide("N"));
    aztek_render::imager::apply(imagers, w, h, &mut px, albedo.as_deref(), normal.as_deref());
    Some((w, h, px))
}

/// The current image of an AOV, or of a snapshot by index.
pub fn image(s: &Session, aov: &str, snapshot: Option<usize>) -> Option<(u32, u32, Vec<Vec4>)> {
    let st = &s.extras.harold;
    if let Some(k) = snapshot {
        let sn = st.snapshots.get(k)?;
        return Some((sn.width, sn.height, sn.pixels.clone()));
    }
    let job = st.job.as_ref()?;
    let status = job.status();
    if status.image > 0 {
        st.shown.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // Before the first pass is over there are no whole guides to denoise by.
    let coarse = status.pass == 0;
    if aov == "denoised" && coarse {
        return job.image("RGBA");
    }
    if aov == "denoised" {
        let film = job.film();
        let c = film.pixels(film.index_of("RGBA")?);
        let al = film.index_of("albedo").map(|i| film.pixels(i));
        let n = film.index_of("N").map(|i| film.pixels(i));
        let out = aztek_render::denoise::best(film.width, film.height, &c, al.as_deref(), n.as_deref(), Default::default());
        return Some((film.width, film.height, out));
    }
    let imagers = st.imagers().unwrap_or(&job.scene().options.imagers);
    if (aov == "RGBA" || aov == "beauty") && !imagers.is_empty() {
        let whole = aztek_render::imager::Imager::whole_passes;
        // The pass and its pixels together: the film has buckets of the next one by now.
        let finished = job.finished_pass().filter(|_| !coarse && imagers.iter().any(whole));
        // A finished render is imaged once; one in progress again when there is more of it.
        let key = if coarse {
            ImagedAt::Coarse(status.image)
        } else if status.done {
            ImagedAt::Done
        } else if let Some(p) = &finished {
            ImagedAt::Pass(p.pass)
        } else {
            ImagedAt::Image(status.image)
        };
        let mut cache = st.imaged.lock().unwrap();
        if let Some((k, px)) = cache.as_ref() {
            if *k == key {
                let o = &job.scene().options;
                return Some((o.width, o.height, px.clone()));
            }
        }
        let (w, h, px) = match &finished {
            Some(p) => pass_beauty(job, p, imagers)?,
            None => {
                // Those that grade each pixel by itself run on the preview and the first buckets too, so the colours hold
                // when the first pass is over.
                let (w, h, mut px) = job.image("RGBA")?;
                let quick: Vec<_> = imagers.iter().filter(|i| !whole(i)).cloned().collect();
                aztek_render::imager::apply(&quick, w, h, &mut px, None, None);
                (w, h, px)
            }
        };
        *cache = Some((key, px.clone()));
        return Some((w, h, px));
    }
    job.image(aov)
}

/// The layers to write beside a film: the beauty through the imagers, and the denoised beauty when asked for.
fn written_extra(film: &aztek_render::film::Film, options: &aztek_render::scene::Options) -> Vec<(String, Vec<Vec4>)> {
    let mut extra = Vec::new();
    if !options.imagers.is_empty() {
        if let Some(px) = aztek_render::imager::beauty(film, &options.imagers) {
            extra.push(("RGBA".to_string(), px));
        }
    }
    if options.denoise {
        if let Some(i) = film.index_of("RGBA") {
            let c = film.pixels(i);
            let al = film.index_of("albedo").map(|i| film.pixels(i));
            let n = film.index_of("N").map(|i| film.pixels(i));
            extra.push(("denoised".to_string(), aztek_render::denoise::best(film.width, film.height, &c, al.as_deref(), n.as_deref(), Default::default())));
        }
    }
    extra
}

/// A film without the AOVs only the imagers needed.
fn without_imager_aovs(film: aztek_render::film::Film, options: &aztek_render::scene::Options) -> aztek_render::film::Film {
    if options.imager_aovs.is_empty() {
        return film;
    }
    film.without(&options.imager_aovs)
}

/// Keeps the current image in the render view's list.
pub fn snapshot(s: &mut Session) -> Option<usize> {
    let (w, h, px) = image(s, "RGBA", None)?;
    let st = &mut s.extras.harold;
    let status = st.job.as_ref().map(Render::status).unwrap_or_default();
    let cam = st.job.as_ref().map(|j| j.scene().camera.name.clone()).unwrap_or_default();
    let n = st.snapshots.len() + 1;
    st.snapshots.push(Snapshot { name: format!("Snapshot {n}"), width: w, height: h, pixels: px, info: format!("{cam}, {:.1}s", status.elapsed.as_secs_f64()) });
    Some(st.snapshots.len() - 1)
}

/// Writes the current render: every AOV into an EXR, or the beauty and each AOV beside it for other formats.
pub fn write_current(s: &mut Session, path: &str) -> Result<Vec<String>, String> {
    let st = &s.extras.harold;
    let Some(job) = st.job.as_ref() else { return Err("nothing rendered yet".into()) };
    let film = job.film();
    let p = Path::new(path);
    let fmt = aztek_render::output::Format::of_path(p).ok_or_else(|| format!("{path}: no image format for that extension"))?;
    let mut options = job.scene().options.clone();
    if let Some(live) = &st.live_imagers {
        options.imagers = live.clone();
    }
    let mut beauty = None;
    if options.imagers.iter().any(|i| i.whole_passes()) {
        match job.finished_pass() {
            Some(p) => {
                beauty = pass_beauty(job, &p, &options.imagers).map(|x| x.2);
                options.imagers.clear();
            }
            None => options.imagers.retain(|i| !i.whole_passes()),
        }
    }
    let mut extra = written_extra(&film, &options);
    extra.extend(beauty.map(|px| ("RGBA".to_string(), px)));
    aztek_render::output::write_film(&without_imager_aovs(film, &options), p, fmt, false, &extra)
}

/// An aiAOVDriver of an AOV's own writes its AOVs: in its format and precision, under its prefix or the scene's, one EXR
/// named after the driver when it merges them, else a file each named after the AOV.
#[allow(clippy::too_many_arguments)]
fn write_driver(film: &aztek_render::film::Film, extra: &[(String, Vec<Vec4>)], d: &settings::Driver, common: &settings::Common, scene: &str, cam: &str, frame: Option<f64>, dir: &str) -> Result<Vec<String>, String> {
    let mut layers = Vec::new();
    for aov in &d.aovs {
        // The beauty after the imagers, when they ran.
        if let Some((_, px)) = extra.iter().find(|(n, _)| n == aov) {
            layers.push((aov.clone(), px.clone()));
        } else if let Some(i) = film.index_of(aov) {
            layers.push((aov.clone(), film.pixels(i)));
        }
    }
    if layers.is_empty() {
        return Ok(Vec::new());
    }
    let mut c = common.clone();
    c.format = d.format.clone();
    if !d.prefix.is_empty() {
        c.prefix = d.prefix.clone();
    }
    let fmt = aztek_render::output::Format::from_name(&d.format).unwrap_or(aztek_render::output::Format::Exr);
    let merged = d.merge.then(|| settings::output_path(&c, scene, cam, "masterLayer", Some(&d.node), frame, dir));
    aztek_render::output::write_layers(film.width, film.height, &layers, fmt, d.half, merged.as_deref().map(Path::new), |aov| {
        std::path::PathBuf::from(settings::output_path(&c, scene, cam, "masterLayer", Some(aov), frame, dir))
    })
}

/// Renders frames to completion and writes them, as batch rendering does. Returns the files written.
pub fn render_frames(s: &mut Session, req: &Request, frames: &[f64]) -> Result<Vec<String>, String> {
    let fps = crate::anim::fps();
    let dir = images_dir(s);
    let scene = scene_name(s);
    let mut written = Vec::new();
    let original = s.graph.time();
    for &fr in frames {
        s.graph.set_time(fr / fps);
        s.graph.evaluate();
        let mut tr = std::mem::take(&mut s.extras.harold.translator);
        let r = super::translate(s, &mut tr, req);
        s.extras.harold.translator = tr;
        let (sc, common) = r?;
        let warnings = sc.warnings.clone();
        let cam = sc.camera.name.clone();
        let options = sc.options.clone();
        let threads = sc.options.threads;
        let (film, status) = aztek_render::render::render(Arc::new(sc), threads);
        for w in &warnings {
            log::warn!("Harold: {w}");
        }
        let frame = if frames.len() > 1 || common.animation { Some(fr) } else { None };
        let path = settings::output_path(&common, &scene, &cam, "masterLayer", None, frame, &dir.display().to_string());
        let fmt = aztek_render::output::Format::from_name(&common.format).unwrap_or(aztek_render::output::Format::Exr);
        let extra = written_extra(&film, &options);
        // AOVs on drivers of their own: written by each of those, and left out of the default driver's files when
        // that is the only place they go.
        let mut files = Vec::new();
        for d in &common.drivers {
            files.extend(write_driver(&film, &extra, d, &common, &scene, &cam, frame, &dir.display().to_string())?);
        }
        let default_film = without_imager_aovs(film, &options).without(&common.elsewhere);
        files.splice(0..0, aztek_render::output::write_film(&default_film, Path::new(&path), fmt, common.half, &extra)?);
        s.extras.harold.log.push(format!("frame {fr}: {:.2}s, {:.1} M rays/s, {}", status.elapsed.as_secs_f64(), status.rays_per_second / 1e6, files.join(", ")));
        written.extend(files);
    }
    s.graph.set_time(original);
    s.graph.evaluate();
    s.extras.harold.last_paths = written.clone();
    Ok(written)
}

/// haroldExportHss: the scene as Harold renders it, written to a Harold scene file for the `harold` program, as the
/// reference's renderer writes `.ass` files for its own. With -startFrame and -endFrame, a file per frame:
/// `name.0001.hss`.
fn export_hss(s: &mut Session, a: &Args) -> CmdResult {
    let Some(file) = a.get("filename").and_then(Value::as_str).filter(|f| !f.is_empty()).map(str::to_string) else { fail!("haroldExportHss: -filename is needed") };
    let path = if Path::new(&file).extension().is_none() { format!("{file}.hss") } else { file };
    let req = request_from(a);
    let fps = crate::anim::fps();
    let now = s.graph.time() * fps;
    let (start, end) = (a.get("startFrame").and_then(Value::as_f64), a.get("endFrame").and_then(Value::as_f64));
    let step = a.get("frameStep").and_then(Value::as_f64).filter(|x| *x > 0.0).unwrap_or(1.0);
    let list = match (start, end) {
        (Some(a0), Some(b0)) => frames(a0, b0, step),
        (Some(a0), None) => vec![a0],
        _ => vec![now],
    };
    let sequence = start.is_some() && end.is_some();
    let original = s.graph.time();
    let mut written = Vec::new();
    for &fr in &list {
        s.graph.set_time(fr / fps);
        s.graph.evaluate();
        let mut tr = std::mem::take(&mut s.extras.harold.translator);
        let r = super::translate(s, &mut tr, &req);
        s.extras.harold.translator = tr;
        let (scene, _) = r.map_err(aztek_ops::CommandError::new)?;
        for w in &scene.warnings {
            log::warn!("Harold: {w}");
        }
        let out = if sequence {
            let p = Path::new(&path);
            let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or("scene");
            p.with_file_name(format!("{stem}.{:04}.hss", fr.round() as i64)).display().to_string()
        } else {
            path.clone()
        };
        aztek_render::hss::write(&scene, Path::new(&out)).map_err(aztek_ops::CommandError::new)?;
        written.push(out);
    }
    s.graph.set_time(original);
    s.graph.evaluate();
    Ok(json!(written))
}

fn request_from(a: &Args) -> Request {
    let num = |k: &str| a.get(k).and_then(Value::as_f64).filter(|x| *x > 0.0).map(|x| x as u32);
    let region = a.get("region").and_then(Value::as_array).filter(|v| v.len() == 4).map(|v| {
        let n: Vec<u32> = v.iter().map(|x| x.as_f64().unwrap_or(0.0).max(0.0) as u32).collect();
        [n[0], n[1], n[2], n[3]]
    });
    Request {
        camera: a.get("camera").and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_string).or_else(|| a.pos_str(0).map(str::to_string)),
        width: num("width"),
        height: num("height"),
        region,
        ..Default::default()
    }
}

/// "1 10", "1-10", "1..10 2", "5": the frames of a sequence flag.
fn parse_sequence(text: &str) -> Vec<f64> {
    let t = text.replace("..", " ").replace(['-', ':'], " ");
    let n: Vec<f64> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    match n.as_slice() {
        [a] => vec![*a],
        [a, b] => frames(*a, *b, 1.0),
        [a, b, step, ..] => frames(*a, *b, *step),
        _ => Vec::new(),
    }
}

fn frames(a: f64, b: f64, step: f64) -> Vec<f64> {
    let step = step.abs().max(1e-3);
    let mut out = Vec::new();
    let mut x = a;
    while x <= b + 1e-9 && out.len() < 100_000 {
        out.push(x);
        x += step;
    }
    out
}

fn hrender(s: &mut Session, a: &Args) -> CmdResult {
    if let Some(mode) = a.get("ipr").and_then(Value::as_str) {
        match mode {
            "start" | "refresh" => {
                let mut req = request_from(a);
                req.interactive = true;
                s.extras.harold.ipr = true;
                start(s, req, true).map_err(aztek_ops::CommandError::new)?;
            }
            "stop" => {
                s.extras.harold.ipr = false;
                s.extras.harold.stopped = true;
                if let Some(mut j) = s.extras.harold.job.take() {
                    j.cancel();
                    s.extras.harold.job = Some(j);
                }
            }
            "pause" => s.extras.harold.ipr = false,
            other => fail!("hrender: -ipr takes start, stop, refresh or pause, not {other}"),
        }
        return Ok(json!(true));
    }
    let req = request_from(a);
    let seq = a.get("seq").and_then(|v| v.as_str().map(str::to_string).or_else(|| v.as_f64().map(|x| x.to_string())));
    let batch = a.bool("batch");
    let frames = match seq {
        Some(t) => parse_sequence(&t),
        None if batch => {
            let (_, common, _) = settings::read(&mut s.graph, &mut Vec::new());
            if common.animation {
                frames(common.start, common.end, common.by)
            } else {
                vec![s.graph.time() * crate::anim::fps()]
            }
        }
        None => Vec::new(),
    };
    if frames.is_empty() && a.bool("async") {
        // The render view's Render Current Frame: start and come back at once; the view polls.
        s.extras.harold.ipr = false;
        start(s, req, false).map_err(aztek_ops::CommandError::new)?;
        return Ok(json!(true));
    }
    if frames.is_empty() {
        // The current frame into the render view: wait for it, as `render` does.
        start(s, req, false).map_err(aztek_ops::CommandError::new)?;
        if let Some(j) = s.extras.harold.job.as_mut() {
            j.wait();
        }
        let dir = images_dir(s);
        let (_, common, _) = settings::read(&mut s.graph, &mut Vec::new());
        let cam = s.extras.harold.job.as_ref().map(|j| j.scene().camera.name.clone()).unwrap_or_default();
        let name = scene_name(s);
        let path = settings::output_path(&common, &name, &cam, "masterLayer", None, None, &dir.join("tmp").display().to_string());
        let files = write_current(s, &path).map_err(aztek_ops::CommandError::new)?;
        s.extras.harold.last_paths = files.clone();
        return Ok(json!(files.first().cloned().unwrap_or_default()));
    }
    let files = render_frames(s, &req, &frames).map_err(aztek_ops::CommandError::new)?;
    Ok(json!(files))
}

/// The reference's `render`: the current frame through the given camera, waiting, returning the image's path.
fn render_cmd(s: &mut Session, a: &Args) -> CmdResult {
    let r = hrender(s, a)?;
    Ok(match r {
        Value::Array(v) => v.into_iter().next().unwrap_or(Value::String(String::new())),
        other => other,
    })
}

fn render_settings(s: &mut Session, a: &Args) -> CmdResult {
    let (_, common, _) = settings::read(&mut s.graph, &mut Vec::new());
    let name = scene_name(s);
    let cam = a.get("camera").and_then(Value::as_str).map(str::to_string).or_else(|| super::find_camera(&s.graph, None).and_then(|c| s.graph.node(c).map(|n| n.name().to_string()))).unwrap_or_default();
    let dir = if a.bool("fullPath") { images_dir(s).display().to_string() } else { String::new() };
    let frame = |f: f64| if common.animation { Some(f) } else { None };
    let one = |f: Option<f64>| settings::output_path(&common, &name, &cam, "masterLayer", None, f, &dir);
    if a.bool("firstImageName") {
        return Ok(json!([one(frame(common.start))]));
    }
    if a.bool("lastImageName") {
        return Ok(json!([one(frame(common.end))]));
    }
    if a.bool("imageGenericName") {
        let mut c = common.clone();
        c.padding = 1;
        let p = settings::output_path(&c, &name, &cam, "masterLayer", None, frame(0.0), &dir);
        return Ok(json!([p.replace(".0.", ".#.")]));
    }
    if a.bool("fullPathTemp") {
        return Ok(json!([images_dir(s).join("tmp").display().to_string()]));
    }
    Ok(json!([one(frame(common.start))]))
}

fn render_window_editor(s: &mut Session, a: &Args) -> CmdResult {
    let query = a.bool("query");
    if let Some(p) = a.get("writeImage").and_then(Value::as_str) {
        let files = write_current(s, p).map_err(aztek_ops::CommandError::new)?;
        return Ok(json!(files));
    }
    if a.bool("snapShot") && !query {
        return Ok(json!(snapshot(s).map_or(-1, |k| k as i64)));
    }
    if a.bool("removeAllImages") {
        s.extras.harold.snapshots.clear();
        return Ok(json!(true));
    }
    if let Some(k) = a.get("removeImage").and_then(Value::as_i64) {
        let v = &mut s.extras.harold.snapshots;
        if (k as usize) < v.len() {
            v.remove(k as usize);
        }
        return Ok(json!(true));
    }
    if let Some(e) = a.get("exposure").and_then(Value::as_f64).filter(|_| !query) {
        s.extras.harold.exposure = e as f32;
    }
    if let Some(gm) = a.get("gamma").and_then(Value::as_f64).filter(|_| !query) {
        s.extras.harold.gamma = gm as f32;
    }
    if !query && a.has("colorManage") {
        s.extras.harold.display_raw = !a.bool("colorManage");
    }
    if let Some(name) = a.get("viewTransformName").and_then(Value::as_str).filter(|_| !query) {
        crate::color_mgt::choose_in_render_view(s, name)?;
    }
    if query {
        let q = crate::system_cmds::q_one(a).unwrap_or_default();
        let view_transform = crate::color_mgt::view_transform(&mut s.graph);
        let st = &s.extras.harold;
        return Ok(match q.as_str() {
            "viewTransformName" | "vtn" => json!(view_transform),
            "nbImages" | "nim" => json!(st.snapshots.len()),
            "exposure" | "exp" => json!(st.exposure),
            "gamma" | "ga" => json!(if st.gamma > 0.0 { st.gamma } else { 1.0 }),
            "colorManage" | "cme" => json!(!st.display_raw),
            "currentCamera" | "crc" => json!(st.job.as_ref().map(|j| j.scene().camera.name.clone()).unwrap_or_default()),
            _ => json!(status(s)),
        });
    }
    Ok(json!("renderView"))
}

const DEFAULT_BAKE_ATTRIBUTES: &[&str] = &[
    "baseColor",
    "baseMetalness",
    "baseDiffuseRoughness",
    "specularColor",
    "specularRoughness",
    "specularIOR",
    "coatRoughness",
    "emissionColor",
    "emissionLuminance",
    "geometryOpacity",
];

struct BakeRow {
    head: String,
    children: Vec<String>,
}

#[derive(Clone, Debug)]
struct BakeTarget {
    name: String,
    path: String,
    uv_sets: Vec<String>,
    current_uv: String,
    /// Target UV set: lays out the output texels.
    uv_set: String,
    uv_set_index: u32,
    /// Source UV set: drives shader, AOV and attribute evaluation.
    source_uv: String,
    source_index: u32,
    /// Compartment id; targets in one compartment bake into a single image per pass.
    group: u32,
    is_head: bool,
}

fn push_parts(out: &mut Vec<String>, s: &str) {
    for part in s.split(|c: char| c == ',' || c.is_whitespace()) {
        if !part.is_empty() {
            out.push(part.to_string());
        }
    }
}

fn arg_list(v: Option<&Value>) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(v) = v {
        match v {
            Value::String(s) => push_parts(&mut out, s),
            Value::Array(items) => {
                for item in items {
                    if let Some(s) = item.as_str() {
                        push_parts(&mut out, s);
                    } else if let Some(n) = item.as_i64() {
                        out.push(n.to_string());
                    }
                }
            }
            other => {
                if let Some(s) = other.as_str() {
                    push_parts(&mut out, s);
                } else if let Some(n) = other.as_i64() {
                    out.push(n.to_string());
                }
            }
        }
    }
    out
}

fn arg_pairs(v: Option<&Value>) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for item in arg_list(v) {
        let (name, value) = item.split_once('=').ok_or_else(|| format!("expected pass=value, not {item}"))?;
        if name.is_empty() || value.is_empty() {
            return Err(format!("expected pass=value, not {item}"));
        }
        out.push((name.to_string(), value.to_string()));
    }
    Ok(out)
}

fn parse_bake_format(s: &str) -> Result<BakeFormat, String> {
    BakeFormat::from_name(s).ok_or_else(|| format!("haroldBake: unknown format {s}"))
}

fn parse_bake_depth(s: &str) -> Result<BitDepth, String> {
    match s.trim() {
        "8" => Ok(BitDepth::Eight),
        "16" => Ok(BitDepth::Sixteen),
        "32" => Ok(BitDepth::ThirtyTwo),
        "24" => Err("haroldBake: 24-bit output is not supported".into()),
        other => Err(format!("haroldBake: unknown bit depth {other}; use 8, 16 or 32")),
    }
}

fn parse_background(s: &str) -> Result<Vec4, String> {
    let parts: Vec<&str> = s.split(|c: char| c == ',' || c.is_whitespace()).filter(|p| !p.is_empty()).collect();
    if parts.len() != 4 {
        return Err("haroldBake: -background takes four numbers, red green blue alpha".into());
    }
    let mut v = [0.0f32; 4];
    for (i, p) in parts.iter().enumerate() {
        v[i] = p.parse().map_err(|_| format!("haroldBake: -background: {p} is not a number"))?;
    }
    Ok(Vec4::from_array(v))
}

fn depth_value(v: &Value) -> Result<BitDepth, String> {
    if let Some(i) = v.as_i64() {
        parse_bake_depth(&i.to_string())
    } else if let Some(s) = v.as_str() {
        parse_bake_depth(s)
    } else {
        Err("haroldBake: -depth takes 8, 16 or 32".into())
    }
}

/// `object`, `object:target` or `object:source>target`. Returns (name, source, target).
fn split_target(s: &Session, row: &str) -> (String, Option<String>, Option<String>) {
    let (base, sets) = match row.rsplit_once(':') {
        Some((name, sets)) if !name.is_empty() && !sets.is_empty() && s.graph.find(name).ok().flatten().is_some() => (name, Some(sets)),
        _ => (row, None),
    };
    let (name, source, target) = match sets {
        Some(sets) => match sets.split_once('>') {
            Some((src, tgt)) if !src.is_empty() && !tgt.is_empty() => (base, Some(src.to_string()), Some(tgt.to_string())),
            _ => (base, None, Some(sets.to_string())),
        },
        None => (base, None, None),
    };
    if s.graph.find(name).ok().flatten().is_some() {
        return (name.to_string(), source, target);
    }
    if let Some((prefix, uv)) = row.rsplit_once(':') {
        if !prefix.is_empty() && !uv.is_empty() {
            let (n, _, _) = split_target(s, prefix);
            if s.graph.find(&n).ok().flatten().is_some() {
                let (src, tgt) = match uv.split_once('>') {
                    Some((a, b)) if !a.is_empty() && !b.is_empty() => (Some(a.to_string()), Some(b.to_string())),
                    _ => (None, Some(uv.to_string())),
                };
                return (n, src, tgt);
            }
        }
    }
    (row.to_string(), None, None)
}

fn parse_rows(rows: &[String]) -> Vec<BakeRow> {
    rows.iter()
        .map(|r| {
            let mut parts = r.split('+');
            let head = parts.next().unwrap_or("").trim().to_string();
            let children = parts.filter(|p| !p.trim().is_empty()).map(|p| p.trim().to_string()).collect();
            BakeRow { head, children }
        })
        .filter(|r| !r.head.is_empty())
        .collect()
}

fn resolve_target(s: &mut Session, row: &str, default_target: Option<&str>, default_source: Option<&str>, inherited: Option<(&str, &str)>, warnings: &mut Vec<String>) -> Result<Option<BakeTarget>, String> {
    let (name, row_source, row_target) = split_target(s, row);
    if name.contains(".f[") {
        return Err(format!("haroldBake: component names are not supported: {name}"));
    }
    let Some(id) = s.graph.find(&name).ok().flatten() else {
        return Err(format!("haroldBake: no object {name}"));
    };
    let Some(shape) = crate::components::as_mesh(&s.graph, id) else {
        return Err(format!("haroldBake: {name} is not a mesh"));
    };
    let path = s.graph.path(shape);
    let mesh = crate::components::mesh_of(&mut s.graph, shape).ok_or_else(|| format!("haroldBake: {name} has no mesh"))?;
    let uv_sets = crate::uv_sets::all(&mesh);
    let current = crate::uv_sets::current(&mesh);
    let wanted = row_target.or_else(|| inherited.map(|(_, t)| t.to_string())).or_else(|| default_target.map(str::to_string)).unwrap_or_else(|| current.clone());
    let Some(uv_set_index) = uv_sets.iter().position(|set| set == &wanted) else {
        warnings.push(format!("haroldBake: {name}: no UV set {wanted}; skipping it"));
        return Ok(None);
    };
    let source_wanted = row_source.or_else(|| inherited.map(|(s, _)| s.to_string())).or_else(|| default_source.map(str::to_string)).unwrap_or_else(|| wanted.clone());
    let Some(source_index) = uv_sets.iter().position(|set| set == &source_wanted) else {
        warnings.push(format!("haroldBake: {name}: no source UV set {source_wanted}; skipping it"));
        return Ok(None);
    };
    Ok(Some(BakeTarget {
        name,
        path,
        uv_sets,
        current_uv: current,
        uv_set: wanted,
        uv_set_index: uv_set_index as u32,
        source_uv: source_wanted,
        source_index: source_index as u32,
        group: BakeObject::NO_GROUP,
        is_head: false,
    }))
}

fn bake_targets(s: &mut Session, rows: &[String], default_uv: Option<&str>, default_source: Option<&str>, consolidated: bool, warnings: &mut Vec<String>) -> Result<Vec<BakeTarget>, String> {
    let list: Vec<String> = if rows.is_empty() {
        s.graph.selection().iter().map(|&id| s.graph.path(id)).collect()
    } else {
        rows.to_vec()
    };
    let parsed = parse_rows(&list);
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut next_group = 0u32;
    for row in &parsed {
        let Some(mut head) = resolve_target(s, &row.head, default_uv, default_source, None, warnings)? else { continue };
        if !seen.insert(head.path.clone()) {
            continue;
        }
        let compartment = consolidated && !row.children.is_empty();
        if compartment {
            head.group = next_group;
            head.is_head = true;
            next_group = next_group.wrapping_add(1);
        }
        if !consolidated && !row.children.is_empty() {
            warnings.push(format!("haroldBake: {} has children but consolidated baking is off; baking it alone", head.name));
        }
        let inherited = Some((head.source_uv.as_str(), head.uv_set.as_str()));
        out.push(head.clone());
        if compartment {
            for child_row in &row.children {
                let Some(mut child) = resolve_target(s, child_row, None, None, inherited, warnings)? else { continue };
                if !seen.insert(child.path.clone()) {
                    continue;
                }
                child.group = head.group;
                out.push(child);
            }
        }
    }
    Ok(out)
}

fn uv_links_of(s: &mut Session) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for (plug, tex) in &s.extras.more.uv_links {
        let mut set = plug.rsplit('.').next().unwrap_or(plug).to_string();
        if let Some((shape, rest)) = plug.split_once(".uvSet[") {
            if let Some((idx, _)) = rest.split_once(']') {
                if let Ok(idx) = idx.trim().parse::<usize>() {
                    let resolved = s.graph.find(shape).ok().flatten().and_then(|id| crate::components::as_mesh(&s.graph, id))
                        .and_then(|shape| crate::components::mesh_of(&mut s.graph, shape))
                        .and_then(|mesh| crate::uv_sets::all(&mesh).get(idx).cloned());
                    if let Some(name) = resolved {
                        set = name;
                    }
                }
            }
        }
        let node = tex.split('.').next().unwrap_or(tex).to_string();
        if s.graph.find(&node).ok().flatten().is_some() {
            out.insert(node, set);
        }
    }
    // A file or placement node with a `uvSet` string attribute uses that set explicitly.
    for id in s.graph.nodes() {
        let Some((name, a)) = s.graph.node(id).and_then(|n| {
            if matches!(n.ty().name.as_str(), "file" | "psdFileTex" | "aiImage" | "place2dTexture") {
                n.ty().attr_index("uvSet").map(|a| (n.name().to_string(), a))
            } else {
                None
            }
        }) else { continue };
        if let Ok(crate::plug::PlugValue::String(v)) = s.graph.value(&crate::plug::PlugRef::new(id, a as i32)) {
            if !v.is_empty() {
                out.insert(name, v);
            }
        }
    }
    out
}

fn instance_index(scene: &Scene, path: &str) -> Option<u32> {
    scene.geo.instances.iter().position(|i| i.name == path).map(|i| i as u32)
}

fn available_attributes(scene: &Scene, objects: &[BakeObject]) -> Vec<String> {
    let mut out = Vec::new();
    for object in objects {
        if let Some(instance) = scene.geo.instances.get(object.instance as usize) {
            for &m in &instance.shaders {
                if let Some(attrs) = scene.bake_attributes.get(m as usize) {
                    for a in attrs {
                        if !out.contains(&a.name) {
                            out.push(a.name.clone());
                        }
                    }
                }
            }
        }
    }
    out
}

fn find_spec<'a>(specs: &'a mut [BakePassSpec], name: &str) -> Result<&'a mut BakePassSpec, String> {
    specs.iter_mut().find(|s| s.pass.name() == name).ok_or_else(|| format!("haroldBake: no pass named {name}"))
}

fn bake_status_json(s: &Session) -> Value {
    let Some(job) = &s.extras.harold.bake else {
        return json!({
            "running": false,
            "done": true,
            "cancelled": false,
            "object": "",
            "objectIndex": 0,
            "objects": 0,
            "pass": "",
            "passIndex": 0,
            "passes": 0,
            "texelsDone": 0,
            "texelsTotal": 0,
            "elapsed": 0.0,
            "warnings": [],
            "files": [],
            "manifests": [],
        });
    };
    let st = job.status();
    let (files, manifests, error) = match job.result() {
        Some(Ok(r)) => (
            r.files.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
            r.manifests.iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>(),
            Value::Null,
        ),
        Some(Err(e)) => (Vec::new(), Vec::new(), Value::String(e)),
        None => (Vec::new(), Vec::new(), Value::Null),
    };
    json!({
        "running": !st.done,
        "done": st.done,
        "cancelled": st.cancelled,
        "object": st.object,
        "objectIndex": st.object_index,
        "objects": st.objects,
        "pass": st.pass,
        "passIndex": st.pass_index,
        "passes": st.passes,
        "texelsDone": st.texels_done,
        "texelsTotal": st.texels_total,
        "elapsed": st.elapsed.as_secs_f64(),
        "warnings": st.warnings,
        "files": files,
        "manifests": manifests,
        "error": error,
    })
}

/// A pass's UV pair override, resolved on a target's own UV set list.
fn pass_pair(override_src: Option<&str>, override_tgt: Option<&str>, target: &BakeTarget) -> (String, u32, String, u32) {
    let src_name = override_src.unwrap_or(&target.source_uv);
    let tgt_name = override_tgt.unwrap_or(&target.uv_set);
    let si = target.uv_sets.iter().position(|s| s == src_name).map(|i| i as u32).unwrap_or(target.source_index);
    let ti = target.uv_sets.iter().position(|s| s == tgt_name).map(|i| i as u32).unwrap_or(target.uv_set_index);
    (src_name.to_string(), si, tgt_name.to_string(), ti)
}

fn harold_bake(s: &mut Session, a: &Args) -> CmdResult {
    if a.bool("cancel") {
        if let Some(job) = s.extras.harold.bake.as_mut() {
            job.cancel();
        }
        return Ok(json!(true));
    }
    if a.bool("status") {
        return Ok(bake_status_json(s));
    }
    let rows = arg_list(a.get("objects"));
    let default_uv = a.get("uvSet").and_then(Value::as_str).filter(|s| !s.is_empty());
    let default_source = a.get("sourceUv").and_then(Value::as_str).filter(|s| !s.is_empty());
    let consolidated = a.bool("consolidated");
    let mut warnings = Vec::new();
    let targets = bake_targets(s, &rows, default_uv, default_source, consolidated, &mut warnings).map_err(aztek_ops::CommandError::new)?;
    if targets.is_empty() {
        fail!("haroldBake: no objects with a usable UV set to bake");
    }
    let width = a.int("width", 512).clamp(1, 16384) as u32;
    let height = a.int("height", 512).clamp(1, 16384) as u32;
    let samples = a.int("samples", 16).clamp(1, 1_000_000) as u32;
    let aa = a.int("aa", 1);
    if aa != 1 && aa != 4 {
        fail!("haroldBake: -aa takes 1 or 4 coverage subpixels");
    }
    let aa = aa as u32;
    let padding = a.int("padding", 4).clamp(0, 1024) as u32;
    let folder = PathBuf::from(a.string("folder", "textures"));
    let name = a.string("name", "");
    let background = parse_background(&a.string("background", "0 0 0 0")).map_err(aztek_ops::CommandError::new)?;
    let format = parse_bake_format(&a.string("format", "exr")).map_err(aztek_ops::CommandError::new)?;
    let global_depth = a.get("depth").map(depth_value).transpose().map_err(aztek_ops::CommandError::new)?;
    let view = match a.string("view", "normal").as_str() {
        "normal" => BakeView::Normal,
        "camera" => BakeView::Camera,
        other => fail!("haroldBake: -view takes normal or camera, not {other}"),
    };
    let isolate = a.bool("isolate");
    let merge = a.bool("mergePasses");
    let beauty = !a.has("beauty") || a.bool("beauty");
    let mut specs: Vec<BakePassSpec> = Vec::new();
    if beauty {
        specs.push(BakePassSpec::beauty());
    }
    for n in arg_list(a.get("aovs")) {
        specs.push(BakePassSpec::aov(n));
    }
    for n in arg_list(a.get("attributes")) {
        specs.push(BakePassSpec::attribute(n));
    }
    for (pass, value) in arg_pairs(a.get("passFormat")).map_err(aztek_ops::CommandError::new)? {
        let f = parse_bake_format(&value).map_err(aztek_ops::CommandError::new)?;
        find_spec(&mut specs, &pass).map_err(aztek_ops::CommandError::new)?.format = Some(f);
    }
    for (pass, value) in arg_pairs(a.get("passDepth")).map_err(aztek_ops::CommandError::new)? {
        let d = parse_bake_depth(&value).map_err(aztek_ops::CommandError::new)?;
        find_spec(&mut specs, &pass).map_err(aztek_ops::CommandError::new)?.depth = Some(d);
    }
    if specs.is_empty() {
        fail!("haroldBake: no passes selected; enable beauty or choose AOVs and attributes");
    }
    let mut pass_src: HashMap<String, String> = HashMap::new();
    let mut pass_tgt: HashMap<String, String> = HashMap::new();
    for (pass, value) in arg_pairs(a.get("passUvSource")).map_err(aztek_ops::CommandError::new)? {
        find_spec(&mut specs, &pass).map_err(aztek_ops::CommandError::new)?;
        pass_src.insert(pass, value);
    }
    for (pass, value) in arg_pairs(a.get("passUvTarget")).map_err(aztek_ops::CommandError::new)? {
        find_spec(&mut specs, &pass).map_err(aztek_ops::CommandError::new)?;
        pass_tgt.insert(pass, value);
    }
    for name in pass_src.values().chain(pass_tgt.values()) {
        if !targets.iter().any(|t| t.uv_sets.contains(name)) {
            fail!("haroldBake: no selected object has UV set {name}");
        }
    }
    if global_depth.is_none() {
        for spec in &mut specs {
            if spec.depth.is_some() {
                continue;
            }
            spec.depth = match &spec.pass {
                BakePass::Beauty => Some(if spec.format.unwrap_or(format) == BakeFormat::Exr { BitDepth::Sixteen } else { BitDepth::Eight }),
                BakePass::Aov(_) => {
                    let f = spec.format.unwrap_or(format);
                    Some(if matches!(f, BakeFormat::Jpeg | BakeFormat::Tga) { BitDepth::Eight } else { BitDepth::Sixteen })
                }
                BakePass::Attribute(_) => None,
            };
        }
    }

    // Group by distinct (source UV, target UV) pairs, and within a pair by the subset of passes that uses it. One
    // translation per group carries both UV layers; output folders, manifests and merged EXRs are combined.
    let mut combinations: Vec<((String, u32, String, u32), Vec<usize>, Vec<usize>)> = Vec::new();
    for (ti, target) in targets.iter().enumerate() {
        let mut by_pair: Vec<((String, u32, String, u32), Vec<usize>)> = Vec::new();
        for (pi, spec) in specs.iter().enumerate() {
            let pname = spec.pass.name();
            let src_override = pass_src.get(pname).map(String::as_str);
            let tgt_override = pass_tgt.get(pname).map(String::as_str);
            let missing = src_override.filter(|s| !target.uv_sets.iter().any(|u| u == s))
                .or_else(|| tgt_override.filter(|s| !target.uv_sets.iter().any(|u| u == s)));
            if let Some(set) = missing {
                let warning = format!("haroldBake: {}: no UV set {set}; skipping pass {pname}", target.name);
                if !warnings.contains(&warning) {
                    warnings.push(warning);
                }
                continue;
            }
            let pair = pass_pair(src_override, tgt_override, target);
            if let Some((_, list)) = by_pair.iter_mut().find(|(k, _)| *k == pair) {
                list.push(pi);
            } else {
                by_pair.push((pair, vec![pi]));
            }
        }
        for (key, pass_indices) in by_pair {
            if let Some((_, obj_list, _)) = combinations.iter_mut().find(|(k, _, p)| *k == key && *p == pass_indices) {
                if !obj_list.contains(&ti) {
                    obj_list.push(ti);
                }
            } else {
                combinations.push((key, vec![ti], pass_indices));
            }
        }
    }

    let uv_links = uv_links_of(s);
    let mut tr = std::mem::take(&mut s.extras.harold.translator);
    let mut translated_groups: Vec<(Arc<Scene>, Vec<BakeObject>, Vec<BakePassSpec>)> = Vec::new();
    for (pair, members, pass_indices) in &combinations {
        let uv_sets: HashMap<String, String> = members.iter().map(|&i| (targets[i].path.clone(), pair.2.clone())).collect();
        let uv_pairs: HashMap<String, (String, String)> = members.iter().map(|&i| (targets[i].path.clone(), (pair.0.clone(), pair.2.clone()))).collect();
        let req = Request { width: Some(width), height: Some(height), uv_sets, uv_pairs, uv_links: uv_links.clone(), ..Default::default() };
        let translated = super::translate(s, &mut tr, &req);
        let (mut scene, _) = translated.map_err(aztek_ops::CommandError::new)?;
        warnings.extend(scene.warnings.iter().cloned());
        let mut objects = Vec::new();
        for &i in members {
            let target = &targets[i];
            if let Some(instance) = instance_index(&scene, &target.path) {
                let obj = BakeObject {
                    instance,
                    uv_set: pair.2.clone(),
                    uv_set_index: pair.3,
                    source_uv_set: pair.0.clone(),
                    source_uv_index: pair.1,
                    group: if consolidated { target.group } else { BakeObject::NO_GROUP },
                };
                objects.push(obj);
            } else {
                warnings.push(format!("haroldBake: {} is not rendered", target.name));
            }
        }
        if objects.is_empty() {
            continue;
        }
        if isolate {
            let keep: HashSet<u32> = objects.iter().map(|o| o.instance).collect();
            for (i, instance) in scene.geo.instances.iter_mut().enumerate() {
                if !keep.contains(&(i as u32)) {
                    instance.visibility = 0;
                }
            }
        }
        let group_specs: Vec<BakePassSpec> = pass_indices.iter().map(|&pi| specs[pi].clone()).collect();
        translated_groups.push((Arc::new(scene), objects, group_specs));
    }
    s.extras.harold.translator = tr;
    if translated_groups.is_empty() {
        fail!("haroldBake: no rendered objects to bake");
    }
    for group in &translated_groups {
        for spec in &group.2 {
            if let BakePass::Aov(aov) = &spec.pass {
                if aov_kind(aov, &group.0.options.light_groups).is_none() {
                    fail!("haroldBake: unknown AOV {aov}");
                }
            }
        }
    }

    let mut available = Vec::new();
    for (scene, objects, _) in &translated_groups {
        for name in available_attributes(scene, objects) {
            if !available.contains(&name) {
                available.push(name);
            }
        }
    }
    for spec in &specs {
        if let BakePass::Attribute(attr) = &spec.pass {
            if !available.contains(attr) {
                fail!("haroldBake: no selected material has attribute {attr}");
            }
        }
    }

    let beauty_exr = specs.iter().find(|s| s.pass.is_beauty()).is_some_and(|s| s.format.unwrap_or(format) == BakeFormat::Exr);
    if beauty_exr {
        warnings.push("haroldBake: EXR beauty is linear; sRGB does not apply".into());
    }

    let requests: Vec<(Arc<Scene>, BakeRequest)> = translated_groups
        .into_iter()
        .map(|(scene, objects, group_specs)| {
            let request = BakeRequest {
                objects,
                width,
                height,
                samples,
                aa,
                padding,
                passes: group_specs,
                view,
                format,
                depth: global_depth.unwrap_or(BitDepth::Sixteen),
                background,
                output_folder: folder.clone(),
                name: name.clone(),
                seed: 0,
                merge_passes: merge,
                isolate,
                stream_threshold: 1024 * 1024,
                adaptive_threshold: 0.01,
            };
            (scene, request)
        })
        .collect();
    if let Some(mut j) = s.extras.harold.job.take() {
        j.cancel();
    }
    if let Some(mut b) = s.extras.harold.bake.take() {
        b.cancel();
    }
    if a.bool("async") {
        let job = Bake::start_groups(requests, 0);
        for w in warnings {
            job.add_warning(w);
        }
        s.extras.harold.bake = Some(job);
        return Ok(json!({"started": true}));
    }
    let result = aztek_render::bake::bake_groups(&requests).map_err(aztek_ops::CommandError::new)?;
    warnings.extend(result.warnings);
    let files: Vec<String> = result.files.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    let manifests: Vec<String> = result.manifests.iter().map(|p| p.to_string_lossy().into_owned()).collect();
    Ok(json!({"files": files, "manifests": manifests, "warnings": warnings}))
}

fn harold_bake_info(s: &mut Session, a: &Args) -> CmdResult {
    let rows = arg_list(a.get("objects"));
    let default_uv = a.get("uvSet").and_then(Value::as_str).filter(|s| !s.is_empty());
    let mut warnings = Vec::new();
    let targets = bake_targets(s, &rows, default_uv, None, true, &mut warnings).map_err(aztek_ops::CommandError::new)?;
    let mut tr = std::mem::take(&mut s.extras.harold.translator);
    let translated = super::translate(s, &mut tr, &Request::default());
    s.extras.harold.translator = tr;
    let (scene, _) = translated.map_err(aztek_ops::CommandError::new)?;
    let mut attributes = Vec::new();
    let mut objects = Vec::new();
    for target in &targets {
        let Some(instance) = instance_index(&scene, &target.path) else { continue };
        let object = BakeObject { instance, uv_set: target.uv_set.clone(), uv_set_index: target.uv_set_index, source_uv_set: target.source_uv.clone(), source_uv_index: target.source_index, group: BakeObject::NO_GROUP };
        for name in available_attributes(&scene, std::slice::from_ref(&object)) {
            if !attributes.contains(&name) {
                attributes.push(name);
            }
        }
        objects.push(json!({
            "name": target.name.clone(),
            "path": target.path.clone(),
            "uvSets": target.uv_sets.clone(),
            "uvSetIndices": (0..target.uv_sets.len() as u32).collect::<Vec<_>>(),
            "currentUvSet": target.current_uv.clone(),
        }));
    }
    let aovs: Vec<&str> = AOV_NAMES.iter().copied().filter(|n| *n != "RGBA").collect();
    Ok(json!({
        "aovs": aovs,
        "attributes": attributes,
        "defaultAttributes": DEFAULT_BAKE_ATTRIBUTES,
        "objects": objects,
    }))
}

pub fn register(c: &mut Commands<Session>) {
    let common = |cmd: Cmd| {
        cmd.flag(f("camera", "cam", ArgType::String, "Camera to render through."))
            .flag(f("width", "w", ArgType::Int, "Image width."))
            .flag(f("height", "h", ArgType::Int, "Image height."))
            .flag(f("region", "reg", ArgType::List, "x0 y0 x1 y1, pixels from the top left."))
    };
    c.register(
        Cmd::new("haroldSwatch", "A shading node as a small picture rendered by Harold: a material on a ball, a texture or utility flat over the UV square. Writes a .ppm file and returns its path, size and the node's signature; -signature alone gives the signature, which changes when the node or anything connected into it does.", swatch_cmd)
            .positional("node")
            .flag(f("size", "s", ArgType::Int, "Pixels a side; 128 without it."))
            .flag(f("file", "f", ArgType::String, "Where to write the picture; a temporary file without it."))
            .flag(f("signature", "sig", ArgType::Bool, "Only the signature."))
            .undoable(false),
    );
    for (name, doc) in [("hrender", "Renders with Harold: the current frame, a sequence (-seq), every frame the settings name (-batch), or interactively (-ipr start)."), (super::compat::RENDER_COMMAND, "hrender under the name scripts written for the reference use.")] {
        c.register(
            common(Cmd::new(name, doc, hrender).positional("camera"))
                .flag(f("seq", "seq", ArgType::Any, "Frames: \"1 10\", \"1 10 2\" or one frame."))
                .flag(f("batch", "b", ArgType::Bool, "Render the frames the render settings name and write them."))
                .flag(f("ipr", "ipr", ArgType::String, "start, stop, refresh or pause interactive rendering."))
                .flag(f("async", "as", ArgType::Bool, "Start the current frame and return at once; the render view shows it as it refines."))
                .undoable(false),
        );
    }
    c.register(
        Cmd::new("haroldDiagnostics", "Render Diagnostics: what in the scene Harold can't render as it stands, or renders another way. Returns a line for each.", |s, _a| {
            s.graph.evaluate();
            let mut tr = std::mem::take(&mut s.extras.harold.translator);
            let r = super::translate(s, &mut tr, &Request::default());
            s.extras.harold.translator = tr;
            let mut lines = match r {
                Ok((scene, _)) => scene.warnings.clone(),
                Err(e) => vec![e],
            };
            lines.dedup();
            if lines.is_empty() {
                log::info!("Render Diagnostics: nothing to report.");
            }
            for l in &lines {
                log::warn!("Render Diagnostics: {l}");
            }
            Ok(json!(lines))
        })
        .undoable(false),
    );
    c.register(
        common(Cmd::new("haroldExportHss", "Writes the scene as Harold renders it to a Harold scene file (.hss) for the harold program; a file per frame with -startFrame and -endFrame. Returns the files written.", export_hss))
            .flag(f("filename", "f", ArgType::String, "The file; .hss is added when it has no extension."))
            .flag(f("startFrame", "sf", ArgType::Float, "First frame; the current frame without it."))
            .flag(f("endFrame", "ef", ArgType::Float, "Last frame."))
            .flag(f("frameStep", "fs", ArgType::Float, "Frames between files."))
            .undoable(false),
    );
    c.register(common(Cmd::new("render", "Renders the current frame and returns the image's path.", render_cmd).positional("camera")).flag(f("batch", "b", ArgType::Bool, "Render the frames the render settings name.")).undoable(false));
    c.register(
        crate::system_cmds::q_flags(Cmd::new("renderSettings", "Output file names the render settings give.", render_settings))
            .flag(f("firstImageName", "fin", ArgType::Bool, "The first frame's file name."))
            .flag(f("lastImageName", "lin", ArgType::Bool, "The last frame's file name."))
            .flag(f("imageGenericName", "ign", ArgType::Bool, "The file name with # for the frame."))
            .flag(f("fullPath", "fp", ArgType::Bool, "With the images folder."))
            .flag(f("fullPathTemp", "fpt", ArgType::Bool, "The folder of images the render view keeps."))
            .flag(f("camera", "cam", ArgType::String, "For this camera."))
            .flag(f("layer", "lyr", ArgType::String, "For this render layer."))
            .undoable(false),
    );
    c.register(
        crate::system_cmds::q_flags(Cmd::new("renderWindowEditor", "The render view's images: write, keep, remove, exposure and gamma.", render_window_editor).positional("editor"))
            .flag(f("writeImage", "wi", ArgType::String, "Write the current image to a file."))
            .flag(f("snapShot", "snp", ArgType::Bool, "Keep the current image."))
            .flag(f("removeAllImages", "ra", ArgType::Bool, "Forget kept images."))
            .flag(f("removeImage", "ri", ArgType::Int, "Forget one kept image."))
            .flag(f("nbImages", "nim", ArgType::Bool, "How many images are kept."))
            .flag(f("exposure", "exp", ArgType::Float, "Display exposure, stops."))
            .flag(f("gamma", "ga", ArgType::Float, "Display gamma."))
            .flag(f("colorManage", "cme", ArgType::Bool, "Show the image through the view transform (on), or its values as they are."))
            .flag(f("viewTransformName", "vtn", ArgType::String, "The view transform the image is shown through, which the preferences show too; the viewports keep theirs. An empty name goes back to the viewports'."))
            .flag(f("currentCamera", "crc", ArgType::Bool, "The camera rendered through."))
            .undoable(false),
    );
    c.register(
        Cmd::new("haroldBake", "Bakes beauty, AOVs and material attributes over object UVs into image files and a manifest. Beauty is optional and on by default. Returns the files, manifests and warnings.", harold_bake)
            .flag(f("objects", "obj", ArgType::List, "Objects to bake: name, name:target or name:source>target; name:src>tgt+child1+child2 makes a consolidated compartment."))
            .flag(f("beauty", "bt", ArgType::Bool, "Include the beauty pass; true by default."))
            .flag(f("consolidated", "cs", ArgType::Bool, "Bake compartments into one image per pass for head and children; off by default."))
            .flag(f("aovs", "aovs", ArgType::List, "AOV names: N, Z, diffuse_direct, RGBA_key and the rest of the renderer's list."))
            .flag(f("attributes", "attr", ArgType::List, "OpenPBR, standard surface or translated attribute names."))
            .flag(f("width", "w", ArgType::Int, "Image width; 512 without it."))
            .flag(f("height", "h", ArgType::Int, "Image height; 512 without it."))
            .flag(f("samples", "s", ArgType::Int, "Total path samples per texel, shared across coverage subpixels; 16 without it."))
            .flag(f("aa", "aa", ArgType::Int, "Coverage subpixels per texel: 1, or 4 for a 2x2 stratified grid."))
            .flag(f("padding", "pad", ArgType::Int, "Texels of seam fill; 4 without it."))
            .flag(f("uvSet", "uv", ArgType::String, "Default target UV set for rows without one; the object's current set without it."))
            .flag(f("sourceUv", "suv", ArgType::String, "Default source UV set for rows without a source; the target set without it."))
            .flag(f("passUvSource", "pus", ArgType::List, "Per-pass source UV overrides: pass=uvSet pairs."))
            .flag(f("passUvTarget", "put", ArgType::List, "Per-pass target UV overrides: pass=uvSet pairs."))
            .flag(f("folder", "f", ArgType::String, "Output folder; textures without it."))
            .flag(f("name", "n", ArgType::String, "File name prefix."))
            .flag(f("background", "bg", ArgType::String, "Background outside coverage: red green blue alpha."))
            .flag(f("format", "fmt", ArgType::String, "Global format: exr, png, tif, jpg or tga."))
            .flag(f("depth", "d", ArgType::Int, "Global bit depth: 8, 16 or 32. 24 is not supported."))
            .flag(f("passFormat", "pf", ArgType::List, "Per-pass formats: pass=format pairs."))
            .flag(f("passDepth", "pd", ArgType::List, "Per-pass bit depths: pass=depth pairs."))
            .flag(f("view", "v", ArgType::String, "normal, the default, or camera."))
            .flag(f("isolate", "iso", ArgType::Bool, "Remove surrounding geometry from the bake; keep lights, IBL, sky and atmosphere."))
            .flag(f("mergePasses", "mp", ArgType::Bool, "One EXR per object with every pass as channels."))
            .flag(f("async", "as", ArgType::Bool, "Start the bake and return at once; poll -status."))
            .flag(f("status", "st", ArgType::Bool, "The running or last bake's status."))
            .flag(f("cancel", "c", ArgType::Bool, "Stop the running bake and wait for it."))
            .undoable(false),
    );
    c.register(
        Cmd::new("haroldBakeInfo", "The AOV names, the attributes present on the selected objects' materials, the default attribute subset and each object's UV sets.", harold_bake_info)
            .flag(f("objects", "obj", ArgType::List, "Objects to inspect, each name or name:uvSet; the selection when empty."))
            .flag(f("uvSet", "uv", ArgType::String, "Default UV set for rows without one."))
            .undoable(false),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn sequences() {
        assert_eq!(super::parse_sequence("1 3"), vec![1.0, 2.0, 3.0]);
        assert_eq!(super::parse_sequence("1..5 2"), vec![1.0, 3.0, 5.0]);
        assert_eq!(super::parse_sequence("7"), vec![7.0]);
    }
}
