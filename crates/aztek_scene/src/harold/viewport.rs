//! Harold drawing a viewport: an interactive render of a view's own, apart from the render view's, framed exactly as the
//! view frames the scene so the view's guides (wireframes, manipulators, grid) lie on it. An edit translates the scene
//! again, as in the render view; moving the view's camera, or changing its size, renders the scene already translated
//! through the new camera. While the render view renders or a bake runs, this one gives way.

use std::sync::atomic::{AtomicBool, Ordering};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use aztek_render::camera::{Camera, FilmFit};
use aztek_render::imager::{Imager, Kind};
use aztek_render::render::{JobOptions, Render};
use aztek_render::scene::Scene;
use glam::{DMat4, DVec2, Vec2, Vec4};

use super::commands::{heard, hold, Heard};
use super::{camera_at, find_camera, Request};
use crate::plug::NodeId;
use crate::session::Session;

/// How a view looks at the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Framing {
    /// The camera node looked through, by name: its lens gives the depth of field.
    pub camera: String,
    /// World to view, the view looking down its -z.
    pub view: DMat4,
    /// The view's projection, y down as on the screen.
    pub proj: DMat4,
    /// In pixels.
    pub width: u32,
    pub height: u32,
    /// The part to render, as fractions of the view from its top left (x0, y0, x1, y1), or all of it.
    pub region: Option<[f64; 4]>,
    /// Test Resolution: the image's size over the view's.
    pub scale: f64,
}

impl Framing {
    /// The half extent of what the view shows at unit distance (perspective) or anywhere (orthographic), and its centre
    /// as a fraction of that, y up.
    fn window(&self) -> (DVec2, DVec2) {
        let p = &self.proj;
        let half = DVec2::new(1.0 / p.x_axis.x, -1.0 / p.y_axis.y);
        // Perspective divides by -z, so what is added per z comes out with its sign turned.
        let shift = if self.orthographic() { -p.w_axis } else { p.z_axis };
        (half, DVec2::new(shift.x, -shift.y))
    }

    /// The image's size in pixels.
    fn size(&self) -> (u32, u32) {
        let k = if self.scale > 0.0 { self.scale.min(1.0) } else { 1.0 };
        let side = |n: u32| ((n as f64 * k).round() as u32).max(1);
        (side(self.width), side(self.height))
    }

    /// The region in the image's pixels, whole ones.
    fn pixels(&self) -> Option<[u32; 4]> {
        let r = self.region?;
        let (w, h) = self.size();
        let lo = |f: f64, n: u32| ((f * n as f64).floor().max(0.0) as u32).min(n - 1);
        let hi = |f: f64, n: u32| (f * n as f64).ceil().clamp(0.0, n as f64) as u32;
        let (x, y) = (lo(r[0].min(r[2]), w), lo(r[1].min(r[3]), h));
        Some([x, y, hi(r[0].max(r[2]), w).max(x + 1), hi(r[1].max(r[3]), h).max(y + 1)])
    }

    fn orthographic(&self) -> bool {
        self.proj.w_axis.w != 0.0
    }

    /// The camera node's lens, framed as this view: its overscan, gates, pan and zoom are all in the projection.
    pub fn frame(&self, lens: Camera) -> Camera {
        let (half, centre) = self.window();
        let aspect = self.width.max(1) as f64 / self.height.max(1) as f64;
        Camera {
            name: self.camera.clone(),
            xforms: vec![self.view.inverse().as_mat4()],
            orthographic: self.orthographic(),
            ortho_width: (half.x * 2.0) as f32,
            h_aperture: (half.x * 2.0 * lens.focal_mm as f64 / 25.4) as f32,
            film_fit: FilmFit::Horizontal,
            film_translate: Vec2::new(centre.x as f32, (centre.y / aspect) as f32),
            focal_mm: lens.focal_mm,
            dof: lens.dof,
            f_stop: lens.f_stop,
            focus_distance: lens.focus_distance,
            units_per_cm: lens.units_per_cm,
            ..Camera::default()
        }
    }
}

/// What the view asks for beyond the scene's render settings, which stay as they are.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewOptions {
    pub subdivision: bool,
    pub displacement: bool,
    /// A scene with no lights is lit by the default ones, as the render settings say; off, it stays dark.
    pub default_light: bool,
    /// Camera (AA) samples and bucket size, None for the render settings'.
    pub samples: Option<u32>,
    pub bucket: Option<u32>,
    /// Imagers left out, by name.
    pub imagers_off: BTreeSet<String>,
}

impl Default for ViewOptions {
    fn default() -> Self {
        ViewOptions { subdivision: true, displacement: true, default_light: true, samples: None, bucket: None, imagers_off: BTreeSet::new() }
    }
}

/// What the graph's listener heard since the last look.
#[derive(Default)]
struct Flags {
    /// Something that renders changed.
    render: AtomicBool,
    /// Something changed that doesn't: a camera (the view's own is compared), or the view transform.
    other: AtomicBool,
}

/// One view's render.
pub struct ViewRender {
    job: Option<Render>,
    flags: Arc<Flags>,
    listener: i32,
    /// The graph version and time last looked at.
    seen: (u64, u64),
    /// The scene has to be translated again.
    edited: bool,
    camera: Camera,
    size: (u32, u32),
    region: Option<[u32; 4]>,
    /// The scene has no lights, so the default ones follow the camera.
    camera_lights: bool,
    translate_seconds: f64,
    /// The image count last taken, and when the next may be.
    taken: u64,
    /// The pass it was in then.
    taken_pass: u32,
    next: Option<Instant>,
    /// A change waits for the render under way to be seen.
    held: bool,
    /// Gave way to the render view or a bake.
    waiting: bool,
    /// The last translation failed: not tried again until something changes.
    failed: bool,
    options: ViewOptions,
    /// The samples, adaptive samples and bucket size of the render settings.
    settings: (u32, u32, u32),
    /// Asked to render again, or by options that need no translation.
    again: bool,
    paused: bool,
    /// The imagers changed: the image goes through them again.
    regrade: bool,
    /// The finished image with every imager, denoisers too, worked out on a thread of its own: they are slow. And whether
    /// it was started for this render.
    finish: Option<JoinHandle<(u32, u32, Vec<Vec4>)>>,
    finished: bool,
    /// Translations and renders so far, for the tests.
    pub translations: u32,
    pub renders: u32,
}

impl ViewRender {
    pub fn new(s: &mut Session) -> ViewRender {
        let flags = Arc::new(Flags::default());
        let told = flags.clone();
        let listener = s.graph.add_listener(
            Arc::new(move |g: &crate::graph::Graph, change: crate::graph::Change, id: NodeId| match heard(g, change, id) {
                Heard::Nothing => {}
                Heard::Shown | Heard::Camera => told.other.store(true, Ordering::Relaxed),
                Heard::Imager | Heard::Other => told.render.store(true, Ordering::Relaxed),
            }),
            true,
        );
        ViewRender {
            job: None,
            flags,
            listener,
            seen: (0, 0),
            edited: true,
            camera: Camera::default(),
            size: (0, 0),
            region: None,
            camera_lights: false,
            translate_seconds: 0.0,
            taken: 0,
            taken_pass: 0,
            next: None,
            held: false,
            waiting: false,
            failed: false,
            options: ViewOptions::default(),
            settings: (0, 0, 0),
            again: false,
            paused: false,
            regrade: false,
            finish: None,
            finished: false,
            translations: 0,
            renders: 0,
        }
    }

    /// Ends the render and stops listening.
    pub fn stop(mut self, s: &mut Session) {
        s.graph.remove_listener(self.listener);
        self.job = None;
    }

    /// The render starts again as needed at the next `update`; imagers run on the one there is.
    pub fn set_options(&mut self, o: &ViewOptions) {
        let was = &self.options;
        if was == o {
            return;
        }
        self.edited |= (was.subdivision, was.displacement, was.default_light) != (o.subdivision, o.displacement, o.default_light);
        self.again |= (was.samples, was.bucket) != (o.samples, o.bucket);
        if was.imagers_off != o.imagers_off {
            self.regrade = true;
            self.finish = None;
            self.finished = false;
        }
        self.failed = false;
        self.options = o.clone();
    }

    /// Paused, the render and its picture stay as they are, whatever changes; going on, it takes the changes up.
    pub fn set_paused(&mut self, on: bool) {
        if self.paused != on {
            self.paused = on;
            if let Some(j) = &self.job {
                j.pause(on);
            }
        }
    }

    /// Renders again from the start.
    pub fn again(&mut self) {
        self.again = true;
        self.failed = false;
    }

    /// The imagers of the scene as rendered, by name, and whether the view runs them.
    pub fn imagers(&self) -> Vec<(String, bool)> {
        let Some(job) = &self.job else { return Vec::new() };
        job.scene().options.imagers.iter().map(|i| (i.name.clone(), !self.options.imagers_off.contains(&i.name))).collect()
    }

    /// Whether the render is over.
    pub fn done(&self) -> bool {
        self.job.as_ref().is_some_and(|j| j.is_done())
    }

    /// Whether the render view or a bake has the processor.
    fn busy(s: &Session) -> bool {
        let st = &s.extras.harold;
        st.job.as_ref().is_some_and(|j| !j.is_done()) || st.bake.as_ref().is_some_and(|b| !b.is_done())
    }

    fn now(s: &Session) -> (u64, u64) {
        (s.graph.scene_version(), s.graph.time().to_bits())
    }

    /// Whether the scene has to be translated again since the last look.
    fn look(&mut self, s: &Session) {
        let now = Self::now(s);
        let render = self.flags.render.swap(false, Ordering::Relaxed);
        let other = self.flags.other.swap(false, Ordering::Relaxed);
        // A change the listener didn't hear counts as an edit.
        if render || now.1 != self.seen.1 || (now.0 != self.seen.0 && !other) {
            self.edited = true;
            self.failed = false;
        }
        self.seen = now;
    }

    /// Before each frame of the view: starts the render, or restarts it when the scene, the frame, the view's camera or its
    /// size or region changed. A render under way is left long enough to be seen (`commands::hold`), so a drag shows pictures.
    pub fn update(&mut self, s: &mut Session, framing: &Framing) -> Result<(), String> {
        self.look(s);
        if self.paused {
            self.held = false;
            return Ok(());
        }
        self.waiting = Self::busy(s);
        if self.waiting {
            self.held = false;
            self.job = None;
            return Ok(());
        }
        let shape = find_camera(&s.graph, Some(&framing.camera));
        let lens = shape.map(|c| camera_at(&mut s.graph, c)).unwrap_or_default();
        let camera = framing.frame(lens);
        let (size, region) = (framing.size(), framing.pixels());
        let moved = camera != self.camera || size != self.size || region != self.region;
        self.held = false;
        if self.failed || (self.job.is_some() && !self.edited && !moved && !self.again) {
            return Ok(());
        }
        let translate = self.edited;
        if let Some(job) = &self.job {
            let cost = if translate { self.translate_seconds } else { 0.0 };
            if job.age() < hold(self.taken > 0, cost) {
                self.held = true;
                return Ok(());
            }
        }
        let kept = if translate { None } else { self.job.take().and_then(super::take_scene) };
        self.job = None;
        let mut scene = match kept {
            Some(scene) => scene,
            None => match self.translate(s, shape.map(|_| framing.camera.clone()), size) {
                Ok(scene) => {
                    self.settings = (scene.options.aa_samples, scene.options.aa_samples_max, scene.options.bucket_size);
                    scene
                }
                Err(e) => {
                    self.failed = true;
                    return Err(e);
                }
            },
        };
        super::look_through(&mut scene, camera.clone(), self.camera_lights);
        (scene.options.width, scene.options.height) = size;
        scene.options.region = region;
        let (samples, most, bucket) = self.settings;
        scene.options.aa_samples = self.options.samples.unwrap_or(samples).max(1);
        scene.options.aa_samples_max = most.max(scene.options.aa_samples);
        scene.options.bucket_size = self.options.bucket.unwrap_or(bucket);
        let threads = scene.options.threads;
        self.job = Some(Render::start(Arc::new(scene), JobOptions { preview: true, threads }));
        self.renders += 1;
        self.camera = camera;
        self.size = size;
        self.region = region;
        self.taken = 0;
        self.taken_pass = 0;
        self.next = None;
        self.again = false;
        self.regrade = false;
        self.finish = None;
        self.finished = false;
        Ok(())
    }

    fn translate(&mut self, s: &mut Session, camera: Option<String>, size: (u32, u32)) -> Result<Scene, String> {
        let t = Instant::now();
        let mut tr = std::mem::take(&mut s.extras.harold.translator);
        let req = Request { camera, width: Some(size.0), height: Some(size.1), interactive: true, no_subdivision: !self.options.subdivision, no_displacement: !self.options.displacement, no_default_light: !self.options.default_light, ..Default::default() };
        let made = super::translate(s, &mut tr, &req);
        self.camera_lights = tr.camera_lights;
        s.extras.harold.translator = tr;
        self.translate_seconds = t.elapsed().as_secs_f64();
        self.translations += 1;
        // Evaluating the scene for the render is no change to it.
        self.edited = false;
        self.seen = Self::now(s);
        self.flags.render.store(false, Ordering::Relaxed);
        self.flags.other.store(false, Ordering::Relaxed);
        made.map(|m| m.0)
    }

    /// Whether a finished render has denoisers to run that haven't been started.
    fn unfinished(&self) -> bool {
        !self.finished && self.job.as_ref().is_some_and(|j| j.is_done() && j.scene().options.imagers.iter().any(|i| is_denoiser(i) && self.runs(i)))
    }

    fn runs(&self, i: &Imager) -> bool {
        !self.options.imagers_off.contains(&i.name)
    }

    fn ready(&self) -> bool {
        if self.finish.as_ref().is_some_and(|f| f.is_finished()) {
            return true;
        }
        let Some(job) = &self.job else { return false };
        let st = job.status();
        let image = st.image;
        // With lens effects a picture stays until the next pass is whole; without, or before the first is, buckets show.
        let whole = st.pass > 0 && job.scene().options.imagers.iter().any(|i| i.whole_passes() && !is_denoiser(i) && self.runs(i));
        let more = if whole { st.pass > self.taken_pass } else { image > self.taken };
        (more || (self.regrade && image > 0) || self.unfinished()) && self.next.is_none_or(|t| Instant::now() >= t)
    }

    /// Whether the view should draw again: more of the image is there, or a change waits.
    pub fn wants_frame(&self, s: &Session) -> bool {
        self.ready() || (!self.paused && (self.held || self.waiting != Self::busy(s)))
    }

    /// The image when there is more of it than last taken, in the rendering space, through the imagers. Denoisers
    /// come in once the render is done, a little after the rest.
    pub fn take_image(&mut self) -> Option<(u32, u32, Vec<Vec4>)> {
        if !self.ready() {
            return None;
        }
        if self.finish.as_ref().is_some_and(|f| f.is_finished()) {
            return self.finish.take()?.join().ok();
        }
        let t = Instant::now();
        let finish = self.unfinished();
        let job = self.job.as_ref()?;
        // Read before the image, which then holds at least that much.
        let image = job.status().image;
        let all: Vec<_> = job.scene().options.imagers.iter().filter(|i| self.runs(i)).cloned().collect();
        // Lens effects take a pass that is over: the film has buckets of the next one by now.
        let finished = job.finished_pass();
        let pass = finished.as_ref().map_or(0, |p| p.pass);
        let quick: Vec<_> = all.iter().filter(|i| !is_denoiser(i) && (pass > 0 || !i.whole_passes())).cloned().collect();
        let (w, h, mut px) = match &finished {
            Some(p) if quick.iter().any(|i| i.whole_passes()) => job.pass_image(p, "RGBA")?,
            _ => job.image("RGBA")?,
        };
        if finish {
            let guide = |name: &str| job.image(name).map(|x| x.2);
            let (mut whole, albedo, normal) = (px.clone(), guide("albedo"), guide("N"));
            self.finish = Some(std::thread::spawn(move || {
                aztek_render::imager::apply(&all, w, h, &mut whole, albedo.as_deref(), normal.as_deref());
                (w, h, whole)
            }));
            self.finished = true;
        }
        self.regrade = false;
        if !quick.is_empty() {
            aztek_render::imager::apply(&quick, w, h, &mut px, None, None);
        }
        self.taken = image;
        self.taken_pass = pass;
        // Fetching takes about a quarter of the interface's time at most, as in the render view.
        self.next = Some(Instant::now() + (t.elapsed() * 3).min(Duration::from_millis(500)));
        Some((w, h, px))
    }

    /// The part of the image the render covers, as fractions of it, or None for the whole.
    pub fn region(&self) -> Option<[f32; 4]> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        self.region.map(|r| [r[0] as f32 / w, r[1] as f32 / h, r[2] as f32 / w, r[3] as f32 / h])
    }

    /// The render to its end, for the tests.
    pub fn wait(&mut self) {
        if let Some(j) = self.job.as_mut() {
            j.wait();
        }
    }

    /// A line for the heads up display.
    pub fn status(&self) -> String {
        if self.waiting {
            return "Harold: waiting for the Render View".into();
        }
        let Some(job) = &self.job else { return "Harold".into() };
        let st = job.status();
        if self.paused && st.done {
            return "Harold: paused, done".into();
        }
        if self.paused {
            return format!("Harold: paused at pass {} of {}", st.pass + 1, st.passes.max(st.pass + 1));
        }
        if st.done { format!("Harold: done, {:.1} s", st.elapsed.as_secs_f64()) } else { format!("Harold: pass {} of {}", st.pass + 1, st.passes.max(st.pass + 1)) }
    }
}

fn is_denoiser(i: &Imager) -> bool {
    matches!(i.kind, Kind::Denoise(_))
}
