//! Running a render: buckets over a thread pool of its own, so the caller's threads and the interface stay free.
//! Progressive: a preview in ever smaller blocks first, then one camera sample per pixel per pass, each pass refining the whole image,
//! until every pixel has its AA samples squared, or with adaptive sampling until its noise is under the threshold.
//! Each finished bucket can be seen at once: `Render::image` lays the buckets done so far over the preview.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use glam::{Vec2, Vec4};
use rayon::prelude::*;

use crate::film::{Film, FilterTable};
use crate::first_hit::SampleOut;
use crate::integrator::Tracer;
use crate::math::Sampler;
use crate::scene::Scene;

#[derive(Clone, Debug, Default)]
pub struct Status {
    /// Passes finished, of how many.
    pub pass: u32,
    pub passes: u32,
    pub done: bool,
    pub cancelled: bool,
    pub rays: u64,
    pub samples: u64,
    pub elapsed: Duration,
    /// Rays per second over the render so far.
    pub rays_per_second: f64,
    pub memory_bytes: usize,
    /// A coarse preview is all there is yet.
    pub preview: bool,
    /// Counts what was added to the image (a preview, a bucket): 0 while there is nothing to show.
    pub image: u64,
    pub warnings: Vec<String>,
}

/// A pass that is over, as it was before the next began: the film goes on changing under whoever reads it.
pub struct FinishedPass {
    /// How many passes were over.
    pub pass: u32,
    /// The beauty and a denoiser's guides, those the film has. None for the last pass: the film stays as it is.
    layers: Option<Vec<(&'static str, Vec<Vec4>)>>,
}

struct Shared {
    constants: Vec<Option<Box<crate::shade::Constant>>>,
    scene: Arc<Scene>,
    film: Mutex<Film>,
    /// The coarse image shown under the buckets of the first full pass: beauty only.
    preview: Mutex<Option<Arc<Vec<Vec4>>>>,
    finished: Mutex<Option<Arc<FinishedPass>>>,
    /// `Status::image`.
    image: AtomicU64,
    cancel: AtomicBool,
    paused: AtomicBool,
    /// When the pause under way began, and how long the ones before it took: no part of the render's time.
    pauses: Mutex<(Option<Instant>, Duration)>,
    rays: AtomicU64,
    samples: AtomicU64,
    status: Mutex<Status>,
    started: Instant,
}

pub struct Render {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

#[derive(Clone, Copy, Debug)]
pub struct JobOptions {
    /// Show a coarse image before the first pass.
    pub preview: bool,
    /// Threads; 0 for all cores but one, so the interface keeps a core.
    pub threads: usize,
}

impl Default for JobOptions {
    fn default() -> Self {
        JobOptions { preview: true, threads: 0 }
    }
}

/// The preview's block edges in pixels, coarsest first. Together about 8% of a pass's camera samples.
const PREVIEW_BLOCKS: [u32; 3] = [16, 8, 4];

/// Rows normalised per lock of the film when an image is read, so buckets wait for a band at most.
const READ_ROWS: usize = 64;

fn pixel_range(o: &crate::scene::Options) -> [u32; 4] {
    match o.region {
        Some([x0, y0, x1, y1]) => [x0.min(o.width), y0.min(o.height), x1.max(x0).min(o.width), y1.max(y0).min(o.height)],
        None => [0, 0, o.width, o.height],
    }
}

/// The tile edge in pixels. 8..=64: larger tiles measured slower and the per-worker tile buffer grows with the tile.
fn tile_size(o: &crate::scene::Options) -> u32 {
    o.bucket_size.clamp(8, 64)
}

fn tiles(o: &crate::scene::Options) -> Vec<[u32; 4]> {
    let [x0, y0, x1, y1] = pixel_range(o);
    let b = tile_size(o);
    let mut out = Vec::new();
    let mut y = y0;
    while y < y1 {
        let mut x = x0;
        while x < x1 {
            out.push([x, y, (x + b).min(x1), (y + b).min(y1)]);
            x += b;
        }
        y += b;
    }
    // Centre first, as buckets spiral out in other renderers: what is looked at arrives first.
    let (cx, cy) = ((x0 + x1) as f32 * 0.5, (y0 + y1) as f32 * 0.5);
    out.sort_by(|a, b| {
        let d = |t: &[u32; 4]| ((t[0] + t[2]) as f32 * 0.5 - cx).powi(2) + ((t[1] + t[3]) as f32 * 0.5 - cy).powi(2);
        d(a).total_cmp(&d(b))
    });
    out
}

/// The number of camera samples each pixel gets without adaptive sampling.
pub fn base_passes(o: &crate::scene::Options) -> u32 {
    (o.aa_samples * o.aa_samples).max(1)
}

fn max_passes(o: &crate::scene::Options) -> u32 {
    if o.adaptive {
        (o.aa_samples_max * o.aa_samples_max).max(base_passes(o))
    } else {
        base_passes(o)
    }
}

/// Marks the pixels whose 3x3 neighbourhood error is under `threshold`. The separable max is the same maximum as the
/// direct nine-neighbour scan, including its zero floor and NaN handling, and reuses the two scratch vectors.
fn adaptive_done(film: &mut Film, threshold: f32, err: &mut Vec<f32>, horiz: &mut Vec<f32>) -> usize {
    let n = film.counts.len();
    err.clear();
    err.extend((0..n).map(|i| film.error(i)));
    horiz.clear();
    horiz.resize(n, 0.0);
    let (w, h) = (film.width as usize, film.height as usize);
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let mut e = 0.0f32;
            if x > 0 {
                e = e.max(err[row + x - 1]);
            }
            e = e.max(err[row + x]);
            if x + 1 < w {
                e = e.max(err[row + x + 1]);
            }
            horiz[row + x] = e;
        }
    }
    let mut remaining = 0;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut e = 0.0f32;
            if y > 0 {
                e = e.max(horiz[i - w]);
            }
            e = e.max(horiz[i]);
            if y + 1 < h {
                e = e.max(horiz[i + w]);
            }
            film.done[i] = e < threshold;
            if !film.done[i] {
                remaining += 1;
            }
        }
    }
    remaining
}

impl Shared {
    /// Whether to stop. A paused render waits here, between two samples, until it goes on or is cancelled.
    fn cancelled(&self) -> bool {
        while self.paused.load(Ordering::Relaxed) && !self.cancel.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.cancel.load(Ordering::Relaxed)
    }

    /// Time rendering since the start.
    fn elapsed(&self) -> Duration {
        let (since, before) = *self.pauses.lock().unwrap();
        since.unwrap_or_else(Instant::now).saturating_duration_since(self.started).saturating_sub(before)
    }

    /// One camera sample of a pixel: what it saw, its filter weight, its distance from the centre and its offset.
    fn pixel_sample<const GROUPS: bool>(&self, tr: &Tracer<GROUPS>, filter: &FilterTable, x: u32, y: u32, index: u32) -> (SampleOut, f32, f32, (f32, f32)) {
        let s = &self.scene;
        let o = &s.options;
        let mut sampler = Sampler::new(x, y, index, o.seed);
        let u = sampler.next_2d();
        let (dx, sx) = filter.sample(u.x);
        let (dy, sy) = filter.sample(u.y);
        let ndc = Vec2::new((x as f32 + 0.5 + dx) / o.width as f32, (y as f32 + 0.5 + dy) / o.height as f32);
        let out = tr.camera_sample_cached(&self.constants, ndc, &mut sampler);
        (out, sx * sy, (dx * dx + dy * dy).sqrt(), (dx, dy))
    }

    /// Workers own disjoint buckets. Batch renders take all base samples together.
    /// Progressive and adaptive passes resume each pixel from its published state.
    fn passes<const GROUPS: bool>(&self, filter: &FilterTable, list: &[[u32; 4]], scratch: &mut [Film], indices: std::ops::Range<u32>) {
        let next = AtomicUsize::new(0);
        scratch.par_iter_mut().for_each(|tile| {
            let tr = Tracer::<GROUPS>::for_render(&self.scene);
            while let Some(&[x0, y0, x1, y1]) = list.get(next.fetch_add(1, Ordering::Relaxed)) {
                if self.cancelled() {
                    return;
                }
                let size = [x1 - x0, y1 - y0];
                if indices.start == 0 {
                    tile.clear();
                } else {
                    tile.copy_rect(&self.film.lock().unwrap(), [0, 0], [x0, y0], size);
                }
                let mut samples = 0;
                for y in y0..y1 {
                    for x in x0..x1 {
                        let i = ((y - y0) * tile.width + (x - x0)) as usize;
                        if tile.done[i] {
                            continue;
                        }
                        for index in indices.clone() {
                            if self.cancelled() {
                                return;
                            }
                            let (out, wt, d, offset) = self.pixel_sample(&tr, filter, x, y, index);
                            tile.add_at(i, &out, wt, d, Some(offset));
                            samples += 1;
                        }
                    }
                }
                if samples > 0 {
                    self.film.lock().unwrap().copy_rect(tile, [x0, y0], [0, 0], size);
                    self.samples.fetch_add(samples, Ordering::Relaxed);
                    self.image.fetch_add(1, Ordering::Release);
                }
                self.rays.fetch_add(tr.rays.replace(0), Ordering::Relaxed);
            }
        });
    }

    /// A coarse image: one sample per block of pixels, filling the block. Cancelled part way it is dropped.
    fn preview_pass(&self, block: u32) {
        let s = &self.scene;
        let o = &s.options;
        let [x0, y0, x1, y1] = pixel_range(o);
        let filter = FilterTable::new(crate::scene::FilterKind::Box, 1.0);
        let w = o.width as usize;
        let mut img = vec![Vec4::ZERO; w * o.height as usize];
        if w != 0 {
            img[y0 as usize * w..y1 as usize * w]
                .par_chunks_mut(w * block as usize)
                .enumerate()
                .for_each(|(row, band)| {
                    let y = y0 + row as u32 * block;
                    let tr = Tracer::<false>::for_render(s);
                    for x in (x0..x1).step_by(block as usize) {
                        if self.cancelled() {
                            break;
                        }
                        let cx = (x + block / 2).min(x1 - 1);
                        let cy = (y + block / 2).min(y1 - 1);
                        let (out, _, _, _) = self.pixel_sample(&tr, &filter, cx, cy, 0);
                        let end = (x + block).min(x1) as usize;
                        for pixels in band.chunks_exact_mut(w) {
                            pixels[x as usize..end].fill(out.color.extend(out.alpha));
                        }
                    }
                    self.rays.fetch_add(tr.rays.get(), Ordering::Relaxed);
                });
        }
        if self.cancelled() {
            return;
        }
        *self.preview.lock().unwrap() = Some(Arc::new(img));
        self.image.fetch_add(1, Ordering::Release);
    }

    /// Keeps the image of the pass just over. For between passes, with no bucket under way, and before the status counts
    /// the pass, so that who sees it counted finds it here.
    fn finish_pass(&self, pass: u32, last: bool) {
        let layers = (!last).then(|| {
            let film = self.film.lock().unwrap();
            ["RGBA", "albedo", "N"].into_iter().filter_map(|n| Some((n, film.pixels(film.index_of(n)?)))).collect()
        });
        *self.finished.lock().unwrap() = Some(Arc::new(FinishedPass { pass, layers }));
    }

    fn update_status(&self, pass: u32, passes: u32, done: bool, preview: bool) {
        let mut st = self.status.lock().unwrap();
        st.pass = pass;
        st.passes = passes;
        st.done = done;
        st.preview = preview;
        st.cancelled = self.cancel.load(Ordering::Relaxed);
        st.rays = self.rays.load(Ordering::Relaxed);
        st.samples = self.samples.load(Ordering::Relaxed);
        st.elapsed = self.elapsed();
        st.rays_per_second = st.rays as f64 / st.elapsed.as_secs_f64().max(1e-6);
        st.memory_bytes = self.scene.memory_bytes() + {
            let f = self.film.lock().unwrap();
            f.memory_bytes()
        } + {
            let kept = self.finished.lock().unwrap();
            kept.iter().flat_map(|p| p.layers.iter().flatten()).map(|(_, px)| std::mem::size_of_val(px.as_slice())).sum::<usize>()
        };
        let mut w = self.scene.textures.take_warnings();
        st.warnings.append(&mut w);
    }

    fn run(&self, job: JobOptions, progressive: bool) {
        let o = &self.scene.options;
        let filter = FilterTable::new(o.filter, o.filter_width);
        let list = tiles(o);
        let base = base_passes(o);
        let max = max_passes(o);
        let mut err = Vec::new();
        let mut horiz = Vec::new();
        self.update_status(0, base, false, false);
        if job.preview {
            for block in PREVIEW_BLOCKS {
                if self.cancelled() {
                    break;
                }
                self.preview_pass(block);
                self.update_status(0, base, false, true);
            }
        }
        let workers = rayon::current_num_threads().min(list.len());
        let edge = tile_size(o);
        let mut scratch: Vec<_> = (0..workers).map(|_| Film::new(edge, edge, &o.aovs, &o.light_groups).with_filters(o.filter, o.filter_width, &o.aov_filters)).collect();
        let groups = scratch.first().is_some_and(|tile| tile.aovs.iter().any(|(_, kind)| matches!(kind, crate::film::AovKind::Group(_))));
        let mut render = |indices| {
            if groups {
                self.passes::<true>(&filter, &list, &mut scratch, indices);
            } else {
                self.passes::<false>(&filter, &list, &mut scratch, indices);
            }
        };
        let mut pass = 0;
        if !progressive {
            render(0..base);
            pass = base;
            if !self.cancelled() {
                self.finish_pass(pass, pass >= max);
                self.update_status(pass, base, false, false);
            }
        }
        while pass < max && !self.cancelled() {
            render(pass..pass + 1);
            if self.cancelled() {
                break;
            }
            pass += 1;
            if pass == 1 {
                *self.preview.lock().unwrap() = None;
            }
            if o.adaptive && pass >= base {
                // Pixels whose neighbourhood is under the threshold stop.
                let mut film = self.film.lock().unwrap();
                let remaining = adaptive_done(&mut film, o.adaptive_threshold, &mut err, &mut horiz);
                drop(film);
                if remaining == 0 {
                    self.finish_pass(pass, true);
                    self.update_status(pass, pass, false, false);
                    break;
                }
            }
            self.finish_pass(pass, pass >= max);
            self.update_status(pass, if o.adaptive && pass >= base { max } else { base }, false, false);
        }
        let p = self.status.lock().unwrap().pass;
        self.update_status(p, p.max(base), true, false);
    }
}

impl Render {
    pub fn start(scene: Arc<Scene>, job: JobOptions) -> Render {
        Self::start_job(scene, job, job.preview)
    }

    /// Refine the whole image one pass at a time, with or without a coarse preview.
    pub fn start_progressive(scene: Arc<Scene>, job: JobOptions) -> Render {
        Self::start_job(scene, job, true)
    }

    fn start_job(scene: Arc<Scene>, job: JobOptions, progressive: bool) -> Render {
        let (w, h) = (scene.options.width, scene.options.height);
        let film = Film::new(w, h, &scene.options.aovs, &scene.options.light_groups).with_filters(scene.options.filter, scene.options.filter_width, &scene.options.aov_filters);
        let constants = scene.materials.iter().map(|m| crate::shade::constant(&scene, m)).collect();
        let shared = Arc::new(Shared { constants, scene, film: Mutex::new(film), preview: Mutex::new(None), finished: Mutex::new(None), image: AtomicU64::new(0), cancel: AtomicBool::new(false), paused: AtomicBool::new(false), pauses: Mutex::default(), rays: AtomicU64::new(0), samples: AtomicU64::new(0), status: Mutex::new(Status::default()), started: Instant::now() });
        let threads = if job.threads > 0 { job.threads } else { std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(1).max(1) };
        let sh = shared.clone();
        let thread = std::thread::Builder::new()
            .name("harold".into())
            .spawn(move || {
                let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).thread_name(|i| format!("harold-{i}")).build();
                match pool {
                    Ok(p) => p.install(|| sh.run(job, progressive)),
                    Err(_) => sh.run(job, progressive),
                }
            })
            .expect("render thread");
        Render { shared, thread: Some(thread) }
    }

    /// Stops at the next pixel and waits for the threads.
    pub fn cancel(&mut self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
        self.wait();
    }

    pub fn wait(&mut self) {
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }

    /// The status now: while the render runs, its counts and time are live rather than the last pass's.
    pub fn status(&self) -> Status {
        // Read first, so an image fetched after this holds at least what is counted here.
        let image = self.shared.image.load(Ordering::Acquire);
        let mut st = self.shared.status.lock().unwrap().clone();
        st.image = image;
        if !st.done {
            st.rays = self.shared.rays.load(Ordering::Relaxed);
            st.samples = self.shared.samples.load(Ordering::Relaxed);
            st.elapsed = self.age();
            st.rays_per_second = st.rays as f64 / st.elapsed.as_secs_f64().max(1e-6);
        }
        st
    }

    /// Holds the render where it is, or lets it go on. The image stays as far as it got.
    pub fn pause(&self, on: bool) {
        let mut p = self.shared.pauses.lock().unwrap();
        match (on, p.0) {
            (true, None) => p.0 = Some(Instant::now()),
            (false, Some(t)) => *p = (None, p.1 + t.elapsed()),
            _ => return,
        }
        self.shared.paused.store(on, Ordering::Relaxed);
    }

    /// Time since the render started, running or not, but for its pauses.
    pub fn age(&self) -> Duration {
        self.shared.elapsed()
    }

    pub fn is_done(&self) -> bool {
        self.status().done
    }

    pub fn scene(&self) -> &Arc<Scene> {
        &self.shared.scene
    }

    /// An AOV as it stands, normalised. Until the first pass is over the coarse preview fills the beauty where no bucket
    /// is done yet. The film is locked for a band of rows at a time, so the workers hardly wait for it.
    pub fn image(&self, aov: &str) -> Option<(u32, u32, Vec<Vec4>)> {
        let beauty = aov == "RGBA" || aov == "beauty";
        let preview = if beauty { self.shared.preview.lock().unwrap().clone() } else { None };
        let (w, h, i) = {
            let film = self.shared.film.lock().unwrap();
            (film.width, film.height, film.index_of(if beauty { "RGBA" } else { aov })?)
        };
        let n = w as usize * h as usize;
        let band = (w as usize * READ_ROWS).max(1);
        let mut out = Vec::with_capacity(n);
        for start in (0..n).step_by(band) {
            let range = start..(start + band).min(n);
            let film = self.shared.film.lock().unwrap();
            film.pixels_in(i, range.clone(), &mut out);
            if let Some(p) = &preview {
                for k in range {
                    if film.counts[k] == 0 {
                        out[k] = p[k];
                    }
                }
            }
        }
        Some((w, h, out))
    }

    /// The last pass that is over, None before the first is. It has at least the passes a status read before it counts.
    pub fn finished_pass(&self) -> Option<Arc<FinishedPass>> {
        self.shared.finished.lock().unwrap().clone()
    }

    /// The beauty, `albedo` or `N` as a pass left it, with nothing of the passes after it.
    pub fn pass_image(&self, of: &FinishedPass, aov: &str) -> Option<(u32, u32, Vec<Vec4>)> {
        let Some(layers) = &of.layers else { return self.image(aov) };
        let name = if aov == "beauty" { "RGBA" } else { aov };
        let o = &self.shared.scene.options;
        layers.iter().find(|(n, _)| *n == name).map(|(_, px)| (o.width, o.height, px.clone()))
    }

    pub fn aov_names(&self) -> Vec<String> {
        self.shared.film.lock().unwrap().aovs.iter().map(|a| a.0.clone()).collect()
    }

    pub fn film(&self) -> Film {
        self.shared.film.lock().unwrap().clone()
    }
}

impl Drop for Render {
    fn drop(&mut self) {
        self.shared.cancel.store(true, Ordering::Relaxed);
        self.wait();
    }
}

/// Renders to the end on the calling thread's behalf, for batch rendering and tests.
pub fn render(scene: Arc<Scene>, threads: usize) -> (Film, Status) {
    let mut r = Render::start(scene, JobOptions { preview: false, threads: if threads == 0 { std::thread::available_parallelism().map_or(2, |n| n.get()) } else { threads } });
    r.wait();
    (r.film(), r.status())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_size_is_the_documented_eight_to_sixty_four() {
        let mut o = crate::scene::Options::default();
        for (set, want) in [(7, 8), (8, 8), (32, 32), (64, 64), (128, 64)] {
            o.bucket_size = set;
            assert_eq!(tile_size(&o), want, "bucket {set}");
        }
    }

    /// Paused, no more is rendered and no time passes; going on, it ends as it would have. A paused render can be stopped.
    #[test]
    fn a_paused_render_waits_and_goes_on() {
        let scene = |aa| {
            Arc::new(Scene::new(crate::scene::Options { width: 160, height: 120, aa_samples: aa, ..Default::default() }))
        };
        let job = JobOptions { preview: false, threads: 2 };
        let mut r = Render::start_progressive(scene(12), job);
        r.pause(true);
        std::thread::sleep(Duration::from_millis(60));
        let (image, age) = (r.status().image, r.age());
        std::thread::sleep(Duration::from_millis(120));
        assert_eq!((r.status().image, r.age()), (image, age));
        assert!(!r.is_done());
        r.pause(false);
        r.wait();
        assert!(r.is_done() && !r.status().cancelled && r.status().image > image);
        let mut r = Render::start_progressive(scene(40), job);
        r.pause(true);
        r.cancel();
        assert!(r.status().cancelled);
    }

    /// A pass reads the same however late it is read, with buckets of the next one already in the film: as a render of so
    /// many passes ends.
    #[test]
    fn a_finished_pass_holds_nothing_of_the_next() {
        // A lit square with its corner in the middle, where the buckets begin: its edges change with every pass.
        let scene = |aa| {
            let mut s = Scene::new(crate::scene::Options { width: 320, height: 240, aa_samples: aa, bucket_size: 16, ..Default::default() });
            s.lights.push(crate::lights::Light::new("l", crate::lights::Shape::Quad { corner: glam::Vec3::new(0.0, 0.0, -5.0), u: glam::Vec3::X * 2.0, v: glam::Vec3::Y * 2.0, n: glam::Vec3::Z, two_sided: true, spread: 1.0 }, glam::Vec3::ONE));
            s.lights[0].camera = 1.0;
            s.prepare();
            Arc::new(s)
        };
        let job = JobOptions { preview: false, threads: 2 };
        let mut one = Render::start_progressive(scene(1), job);
        one.wait();
        let want = one.image("RGBA").unwrap().2;
        assert_eq!(one.finished_pass().unwrap().pass, 1);
        let buckets = one.status().image;
        // Tried again when the pass was over before the pause took.
        let ok = (0..20).any(|_| {
            let r = Render::start_progressive(scene(8), job);
            while r.status().image < buckets + 10 {
                std::hint::spin_loop();
            }
            r.pause(true);
            std::thread::sleep(Duration::from_millis(20));
            let p = r.finished_pass().unwrap();
            if p.pass != 1 || r.image("RGBA").unwrap().2 == want {
                return false;
            }
            assert!(r.pass_image(&p, "beauty").unwrap().2 == want);
            true
        });
        assert!(ok, "a pass was read with the next under way");
    }

    #[test]
    fn adaptive_separable_max_matches_the_nine_neighbour_scan() {
        let (w, h) = (7usize, 5usize);
        let mut film = Film::new(w as u32, h as u32, &[], &["default".to_string()]);
        for i in 0..w * h {
            film.counts[i] = 2;
            film.m2[i] = ((i * 37) % 13) as f32 * 0.01;
        }
        let mut err = Vec::new();
        let mut horiz = Vec::new();
        let threshold = 0.2;
        let remaining = adaptive_done(&mut film, threshold, &mut err, &mut horiz);
        let errs: Vec<f32> = (0..w * h).map(|i| film.error(i)).collect();
        let mut want_remaining = 0;
        for y in 0..h {
            for x in 0..w {
                let mut e = 0.0f32;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                        if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h {
                            e = e.max(errs[yy as usize * w + xx as usize]);
                        }
                    }
                }
                let done = e < threshold;
                assert_eq!(film.done[y * w + x], done, "pixel {x},{y}");
                if !done {
                    want_remaining += 1;
                }
            }
        }
        assert_eq!(remaining, want_remaining);
    }
}
