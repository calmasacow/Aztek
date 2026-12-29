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

#[derive(Default)]
pub struct State {
    pub translator: Translator,
    pub job: Option<Render>,
    pub bake: Option<Bake>,
    /// Interactive: restart when the scene changes.
    pub ipr: bool,
    /// The graph version and time the running render was made from.
    pub made_from: (u64, u64),
    pub request: Request,
    pub snapshots: Vec<Snapshot>,
    pub last_paths: Vec<String>,
    pub log: Vec<String>,
    /// Display settings of the render view.
    pub exposure: f32,
    pub gamma: f32,
    /// Seconds the last translation took, and the restart latency of the last interactive change.
    pub translate_seconds: f64,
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
    let mut tr = std::mem::take(&mut s.extras.harold.translator);
    let r = super::translate(s, &mut tr, &Request { interactive, ..req.clone() });
    s.extras.harold.translator = tr;
    let (scene, _) = r?;
    let made_from = (s.graph.version(), time_key(s));
    let st = &mut s.extras.harold;
    st.translate_seconds = t.elapsed().as_secs_f64();
    st.log.extend(scene.warnings.iter().cloned());
    st.request = req;
    let threads = scene.options.threads;
    st.job = Some(Render::start(Arc::new(scene), JobOptions { preview: interactive, threads }));
    st.made_from = made_from;
    Ok(())
}

/// For the render view's poll: restarts an interactive render when the scene or the frame changed. True if it did.
pub fn tick(s: &mut Session) -> bool {
    if !s.extras.harold.ipr {
        return false;
    }
    let now = (s.graph.version(), time_key(s));
    if now == s.extras.harold.made_from {
        return false;
    }
    let req = s.extras.harold.request.clone();
    if let Err(e) = start(s, req, true) {
        s.extras.harold.log.push(e);
    }
    true
}

pub fn status(s: &Session) -> Value {
    let st = &s.extras.harold;
    let status = st.job.as_ref().map(Render::status).unwrap_or_default();
    let (w, h) = st.job.as_ref().map_or((0, 0), |j| (j.scene().options.width, j.scene().options.height));
    json!({
        "running": st.job.as_ref().is_some_and(|_| !status.done),
        "ipr": st.ipr,
        "pass": status.pass,
        "passes": status.passes,
        "done": status.done,
        "preview": status.preview,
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
    })
}

/// The current image of an AOV, or of a snapshot by index.
pub fn image(s: &Session, aov: &str, snapshot: Option<usize>) -> Option<(u32, u32, Vec<Vec4>)> {
    let st = &s.extras.harold;
    if let Some(k) = snapshot {
        let sn = st.snapshots.get(k)?;
        return Some((sn.width, sn.height, sn.pixels.clone()));
    }
    let job = st.job.as_ref()?;
    if aov == "denoised" {
        let film = job.film();
        let c = film.pixels(film.index_of("RGBA")?);
        let al = film.index_of("albedo").map(|i| film.pixels(i));
        let n = film.index_of("N").map(|i| film.pixels(i));
        let out = aztek_render::denoise::denoise(film.width, film.height, &c, al.as_deref(), n.as_deref(), &Default::default());
        return Some((film.width, film.height, out));
    }
    job.image(aov)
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
    let mut extra = Vec::new();
    if job.scene().options.denoise {
        if let Some((_, _, px)) = image(s, "denoised", None) {
            extra.push(("denoised".to_string(), px));
        }
    }
    aztek_render::output::write_film(&film, p, fmt, false, &extra)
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
        let denoise = sc.options.denoise;
        let threads = sc.options.threads;
        let (film, status) = aztek_render::render::render(Arc::new(sc), threads);
        for w in &warnings {
            log::warn!("Harold: {w}");
        }
        let frame = if frames.len() > 1 || common.animation { Some(fr) } else { None };
        let path = settings::output_path(&common, &scene, &cam, "masterLayer", None, frame, &dir.display().to_string());
        let fmt = aztek_render::output::Format::from_name(&common.format).unwrap_or(aztek_render::output::Format::Exr);
        let mut extra = Vec::new();
        if denoise {
            let c = film.pixels(0);
            let al = film.index_of("albedo").map(|i| film.pixels(i));
            let n = film.index_of("N").map(|i| film.pixels(i));
            extra.push(("denoised".to_string(), aztek_render::denoise::denoise(film.width, film.height, &c, al.as_deref(), n.as_deref(), &Default::default())));
        }
        let files = aztek_render::output::write_film(&film, Path::new(&path), fmt, common.half, &extra)?;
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
        interactive: false,
        aovs: Vec::new(),
        uv_sets: HashMap::new(),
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
    if query {
        let q = crate::system_cmds::q_one(a).unwrap_or_default();
        let st = &s.extras.harold;
        return Ok(match q.as_str() {
            "nbImages" | "nim" => json!(st.snapshots.len()),
            "exposure" | "exp" => json!(st.exposure),
            "gamma" | "ga" => json!(if st.gamma > 0.0 { st.gamma } else { 1.0 }),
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

struct BakeTarget {
    name: String,
    path: String,
    uv_sets: Vec<String>,
    current_uv: String,
    uv_set: String,
    /// The selected set's index in the object's UV set list.
    uv_index: u32,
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

fn split_target(s: &Session, row: &str) -> (String, Option<String>) {
    if s.graph.find(row).ok().flatten().is_some() {
        return (row.to_string(), None);
    }
    if let Some((name, uv)) = row.rsplit_once(':') {
        if !name.is_empty() && !uv.is_empty() && s.graph.find(name).ok().flatten().is_some() {
            return (name.to_string(), Some(uv.to_string()));
        }
    }
    (row.to_string(), None)
}

fn bake_targets(s: &mut Session, rows: &[String], default_uv: Option<&str>, warnings: &mut Vec<String>) -> Result<Vec<BakeTarget>, String> {
    let list: Vec<String> = if rows.is_empty() {
        s.graph.selection().iter().map(|&id| s.graph.path(id)).collect()
    } else {
        rows.to_vec()
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for row in list {
        let (name, row_uv) = split_target(s, &row);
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
        let wanted = row_uv.or_else(|| default_uv.map(str::to_string)).unwrap_or_else(|| current.clone());
        let Some(index) = uv_sets.iter().position(|set| set == &wanted) else {
            warnings.push(format!("haroldBake: {name}: no UV set {wanted}; skipping it"));
            continue;
        };
        if !seen.insert(path.clone()) {
            continue;
        }
        out.push(BakeTarget { name, path, uv_sets, current_uv: current, uv_set: wanted, uv_index: index as u32 });
    }
    Ok(out)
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
    let mut warnings = Vec::new();
    let targets = bake_targets(s, &rows, default_uv, &mut warnings).map_err(aztek_ops::CommandError::new)?;
    if targets.is_empty() {
        fail!("haroldBake: no objects with a usable UV set to bake");
    }
    let width = a.int("width", 512).clamp(1, 16384) as u32;
    let height = a.int("height", 512).clamp(1, 16384) as u32;
    let samples = a.int("samples", 16).clamp(1, 1_000_000) as u32;
    let aa = a.int("aa", 1);
    if aa != 1 && aa != 4 {
        fail!("haroldBake: -aa takes 1 or 4");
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
    let mut specs = vec![BakePassSpec::beauty()];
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

    // One translation per distinct UV set name and index, so each object's render mesh carries its selected set.
    let mut groups: Vec<(String, u32, Vec<usize>)> = Vec::new();
    for (i, target) in targets.iter().enumerate() {
        match groups.iter_mut().find(|(name, index, _)| name == &target.uv_set && *index == target.uv_index) {
            Some((_, _, rows)) => rows.push(i),
            None => groups.push((target.uv_set.clone(), target.uv_index, vec![i])),
        }
    }

    let mut tr = std::mem::take(&mut s.extras.harold.translator);
    let mut translated_groups: Vec<(Arc<Scene>, Vec<BakeObject>)> = Vec::new();
    for (uv_set, _, members) in &groups {
        let uv_sets: HashMap<String, String> = members.iter().map(|&i| (targets[i].path.clone(), uv_set.clone())).collect();
        let translated = super::translate(s, &mut tr, &Request { width: Some(width), height: Some(height), uv_sets, ..Default::default() });
        let (mut scene, _) = translated.map_err(aztek_ops::CommandError::new)?;
        warnings.extend(scene.warnings.iter().cloned());
        let mut objects = Vec::new();
        for &i in members {
            let target = &targets[i];
            if let Some(instance) = instance_index(&scene, &target.path) {
                objects.push(BakeObject { instance, uv_set: target.uv_set.clone(), uv_set_index: target.uv_index });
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
        translated_groups.push((Arc::new(scene), objects));
    }
    s.extras.harold.translator = tr;
    if translated_groups.is_empty() {
        fail!("haroldBake: no rendered objects to bake");
    }
    for spec in &specs {
        if let BakePass::Aov(aov) = &spec.pass {
            if aov_kind(aov, &translated_groups[0].0.options.light_groups).is_none() {
                fail!("haroldBake: unknown AOV {aov}");
            }
        }
    }

    let mut available = Vec::new();
    for (scene, objects) in &translated_groups {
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

    if specs[0].format.unwrap_or(format) == BakeFormat::Exr {
        warnings.push("haroldBake: EXR beauty is linear; sRGB does not apply".into());
    }

    let requests: Vec<(Arc<Scene>, BakeRequest)> = translated_groups
        .into_iter()
        .map(|(scene, objects)| {
            let request = BakeRequest {
                objects,
                width,
                height,
                samples,
                aa,
                padding,
                passes: specs.clone(),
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
    let targets = bake_targets(s, &rows, default_uv, &mut warnings).map_err(aztek_ops::CommandError::new)?;
    let mut tr = std::mem::take(&mut s.extras.harold.translator);
    let translated = super::translate(s, &mut tr, &Request::default());
    s.extras.harold.translator = tr;
    let (scene, _) = translated.map_err(aztek_ops::CommandError::new)?;
    let mut attributes = Vec::new();
    let mut objects = Vec::new();
    for target in &targets {
        let Some(instance) = instance_index(&scene, &target.path) else { continue };
        let object = BakeObject { instance, uv_set: target.uv_set.clone(), uv_set_index: target.uv_index };
        for name in available_attributes(&scene, std::slice::from_ref(&object)) {
            if !attributes.contains(&name) {
                attributes.push(name);
            }
        }
        objects.push(json!({
            "name": target.name.clone(),
            "path": target.path.clone(),
            "uvSets": target.uv_sets.clone(),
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
            .flag(f("currentCamera", "crc", ArgType::Bool, "The camera rendered through."))
            .undoable(false),
    );
    c.register(
        Cmd::new("haroldBake", "Bakes beauty, AOVs and material attributes over object UVs into image files and a manifest. Beauty is always included. Returns the files, manifests and warnings.", harold_bake)
            .flag(f("objects", "obj", ArgType::List, "Objects to bake, each name or name:uvSet; the selection when empty."))
            .flag(f("aovs", "aovs", ArgType::List, "AOV names: N, Z, diffuse_direct, RGBA_key and the rest of the renderer's list."))
            .flag(f("attributes", "attr", ArgType::List, "OpenPBR, standard surface or translated attribute names."))
            .flag(f("width", "w", ArgType::Int, "Image width; 512 without it."))
            .flag(f("height", "h", ArgType::Int, "Image height; 512 without it."))
            .flag(f("samples", "s", ArgType::Int, "Path samples per texel; 16 without it."))
            .flag(f("aa", "aa", ArgType::Int, "Coverage samples: 1, or 4 for 2x2."))
            .flag(f("padding", "pad", ArgType::Int, "Texels of seam fill; 4 without it."))
            .flag(f("uvSet", "uv", ArgType::String, "Default UV set for rows without one; the object's current set without it."))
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
