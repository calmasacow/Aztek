//! Imagers: steps that change the finished beauty before it is shown or written, in the order the render options list
//! them, as the reference's renderer runs its own: a colour correction, a denoiser (Open Image Denoise) and lens effects
//! (vignetting and bloom).
//!
//! The colour correction was measured against the reference's renderer: luminance with fixed weights;
//! each of shadows, midtones and highlights is graded on the input and the three blended by weights of that luminance;
//! the whole image is graded after them. A grade is saturation about the luminance, contrast about 0.18, gamma, gain,
//! then offset, contrast and gamma leaving values at or below zero as they are.
//!
//! The lens effects were measured against the reference's renderer; see `LensEffects`.

use glam::{Vec3, Vec4};
use rayon::prelude::*;

/// The luminance weights the reference's colour correction uses.
pub const LUMA: Vec3 = Vec3::new(0.26604, 0.67588, 0.05798);

/// Contrast turns about this value.
pub const CONTRAST_PIVOT: f32 = 0.18;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub saturation: f32,
    pub contrast: f32,
    pub gamma: f32,
    pub gain: Vec3,
    pub offset: Vec3,
}

impl Default for Grade {
    fn default() -> Self {
        Grade { saturation: 1.0, contrast: 1.0, gamma: 1.0, gain: Vec3::ONE, offset: Vec3::ZERO }
    }
}

impl Grade {
    pub fn is_identity(&self) -> bool {
        *self == Grade::default()
    }

    pub fn apply(&self, c: Vec3) -> Vec3 {
        let mut c = c;
        // Skipped at 1, where the blend would only add rounding.
        if self.saturation != 1.0 {
            let l = Vec3::splat(c.dot(LUMA));
            c = l + self.saturation * (c - l);
        }
        if self.contrast != 1.0 {
            c = each(c, |x| if x > 0.0 { CONTRAST_PIVOT * (x / CONTRAST_PIVOT).powf(self.contrast) } else { x });
        }
        if self.gamma != 1.0 && self.gamma > 0.0 {
            let e = 1.0 / self.gamma;
            c = each(c, |x| if x > 0.0 { x.powf(e) } else { x });
        }
        c * self.gain + self.offset
    }
}

fn each(c: Vec3, f: impl Fn(f32) -> f32) -> Vec3 {
    Vec3::new(f(c.x), f(c.y), f(c.z))
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of shadows, midtones and highlights a luminance is. Shadows fall away by 0.09; highlights rise from 0.5 to
/// 1 and fall back to nothing at 1.25, as measured; midtones are the rest.
pub fn tonal_weights(l: f32) -> (f32, f32, f32) {
    let s = 1.0 - smoothstep(0.0, 0.09, l);
    let h = if l <= 1.0 {
        smoothstep(0.5, 1.0, l)
    } else {
        let t = ((l - 1.0) / 0.25).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 + t) / 4.0
    };
    (s, 1.0 - s - h, h)
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorCorrect {
    pub main: Grade,
    pub shadows: Grade,
    pub midtones: Grade,
    pub highlights: Grade,
}

impl ColorCorrect {
    pub fn apply(&self, c: Vec3) -> Vec3 {
        let bands = !(self.shadows.is_identity() && self.midtones.is_identity() && self.highlights.is_identity());
        let c = if bands {
            let (s, m, h) = tonal_weights(c.dot(LUMA));
            s * self.shadows.apply(c) + m * self.midtones.apply(c) + h * self.highlights.apply(c)
        } else {
            c
        };
        self.main.apply(c)
    }
}

/// What a lens does to the image, as the reference's lens effects imager does it, as measured.
///
/// Bloom first: a pixel whose luminance (`LUMA`) is above the threshold spreads its whole colour, nothing taken off,
/// over its neighbours, by the strength and the tint; one at or below it spreads nothing. The spread is a base blur
/// that holds the pixel's energy once and a level per step of the radius, each holding half of it and each wider than
/// the one before, so a flat bright field gains 1 + radius / 2 times the strength. The image takes as many levels as
/// it can halve its smaller side (7 at 200 pixels), and past its edges is black, so its border gains half as much.
/// Then vignetting darkens the image away from its centre, over a radius that reaches 1 at the middle of each edge (an
/// ellipse on a frame that isn't square), taken at a pixel's corner rather than its middle as the reference's is.
/// Alpha is kept.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct LensEffects {
    pub vignetting: f32,
    pub threshold: f32,
    pub tint: Vec3,
    pub radius: u32,
    pub strength: f32,
}

impl Default for LensEffects {
    fn default() -> Self {
        LensEffects { vignetting: 0.0, threshold: 0.9, tint: Vec3::ONE, radius: 4, strength: 0.0 }
    }
}

/// The bloom's base blur and its first level, in pixels, and how much wider each level is than the one before:
/// fitted to the reference's spread of a single pixel at radii 1 to 7.
const BLOOM_BASE: f32 = 1.58;
const BLOOM_FIRST: f32 = 2.83;
const BLOOM_STEP: f32 = 1.788;

impl LensEffects {
    /// The vignetting's factor at radius `r`: the cosine of the angle whose tangent is r / sqrt 3, to the power of
    /// the vignetting, which matched the reference's image to 1e-4 in its log.
    pub fn vignette(&self, r: f32) -> f32 {
        if self.vignetting <= 0.0 {
            return 1.0;
        }
        (1.0 + r * r / 3.0).powf(-0.5 * self.vignetting)
    }

    /// The blurs the bloom adds up, as (weight, width in pixels), for an image `w` by `h`.
    pub fn bloom_levels(&self, w: u32, h: u32) -> Vec<(f32, f32)> {
        let most = 31 - w.min(h).max(1).leading_zeros();
        let mut v = vec![(1.0, BLOOM_BASE)];
        for j in 0..self.radius.max(1).min(most) {
            v.push((0.5, BLOOM_FIRST * BLOOM_STEP.powi(j as i32)));
        }
        v
    }

    pub fn apply(&self, w: u32, h: u32, px: &mut [Vec4]) {
        let (wu, hu) = (w as usize, h as usize);
        if px.len() != wu * hu || wu == 0 || hu == 0 {
            return;
        }
        let k = self.tint * self.strength;
        if k.max_element() > 0.0 || k.min_element() < 0.0 {
            let bright: Vec<Vec3> = px
                .par_iter()
                .map(|p| {
                    let c = p.truncate();
                    if c.is_finite() && c.dot(LUMA) > self.threshold { c } else { Vec3::ZERO }
                })
                .collect();
            if bright.iter().any(|c| *c != Vec3::ZERO) {
                let mut sum = vec![Vec3::ZERO; bright.len()];
                for (i, (weight, sigma)) in self.bloom_levels(w, h).into_iter().enumerate() {
                    // The base blur repeats the edge pixels; the levels see black past them, each scaled so a flat
                    // field still gains its whole weight at the image's centre.
                    let edge = i == 0;
                    let b = blur(&bright, wu, hu, sigma, edge);
                    let scale = if edge { weight } else { weight / (line_centre(wu, sigma) * line_centre(hu, sigma)) };
                    sum.par_iter_mut().zip(b.par_iter()).for_each(|(s, x)| *s += *x * scale);
                }
                px.par_iter_mut().zip(sum.par_iter()).for_each(|(p, s)| {
                    let c = p.truncate() + *s * k;
                    *p = c.extend(p.w);
                });
            }
        }
        if self.vignetting > 0.0 {
            let (hw, hh) = (w as f32 * 0.5, h as f32 * 0.5);
            px.par_chunks_mut(wu).enumerate().for_each(|(y, row)| {
                let v = (y as f32 - hh) / hh;
                for (x, p) in row.iter_mut().enumerate() {
                    let u = (x as f32 - hw) / hw;
                    let f = self.vignette((u * u + v * v).sqrt());
                    *p = (p.truncate() * f).extend(p.w);
                }
            });
        }
    }
}

/// The passes a Gaussian blur of width `sigma` pixels takes along a line: its own taps when it is narrow, three box
/// blurs when it is wide.
fn passes(sigma: f32) -> Vec<Vec<f32>> {
    if sigma < 8.0 {
        let r = (3.0 * sigma).ceil() as i32;
        let mut k: Vec<f32> = (-r..=r).map(|x| (-(x * x) as f32 / (2.0 * sigma * sigma)).exp()).collect();
        let t: f32 = k.iter().sum();
        k.iter_mut().for_each(|x| *x /= t);
        vec![k]
    } else {
        box_radii(sigma).iter().map(|&r| vec![1.0 / (2 * r + 1) as f32; 2 * r + 1]).collect()
    }
}

/// A Gaussian blur, the pixels past the image's edges repeating the edge (`edge`) or black.
fn blur(src: &[Vec3], w: usize, h: usize, sigma: f32, edge: bool) -> Vec<Vec3> {
    let ps = passes(sigma);
    let mut a = src.to_vec();
    let mut b = vec![Vec3::ZERO; a.len()];
    for k in &ps {
        along_rows(&a, &mut b, w, k, edge);
        std::mem::swap(&mut a, &mut b);
    }
    let mut t = transpose(&a, w, h);
    let mut u = vec![Vec3::ZERO; t.len()];
    for k in &ps {
        along_rows(&t, &mut u, h, k, edge);
        std::mem::swap(&mut t, &mut u);
    }
    transpose(&t, h, w)
}

/// What a line of `n` ones blurred with black past its ends holds at its middle.
fn line_centre(n: usize, sigma: f32) -> f32 {
    let mut a = vec![Vec3::ONE; n];
    let mut b = vec![Vec3::ZERO; n];
    for k in &passes(sigma) {
        along_rows(&a, &mut b, n, k, false);
        std::mem::swap(&mut a, &mut b);
    }
    a[n / 2].x.max(1e-6)
}

/// The half-widths of three boxes whose sum of variances is closest to `sigma` squared.
fn box_radii(sigma: f32) -> [usize; 3] {
    let n = 3.0;
    let ideal = (12.0 * sigma * sigma / n + 1.0).sqrt();
    let mut lo = ideal.floor() as i32;
    if lo % 2 == 0 {
        lo -= 1;
    }
    let lo = lo.max(1);
    let hi = lo + 2;
    let (l, s2) = (lo as f32, sigma * sigma);
    let m = ((12.0 * s2 - n * l * l - 4.0 * n * l - 3.0 * n) / (-4.0 * l - 4.0)).round().clamp(0.0, 3.0) as usize;
    let mut out = [0; 3];
    for (i, o) in out.iter_mut().enumerate() {
        *o = ((if i < m { lo } else { hi }) as usize - 1) / 2;
    }
    out
}

/// Each row through the taps `k` (centred). A box of equal taps adds two sums already made, one from the box's start to
/// the end of a block as long as the box and one on from there. Nothing is ever taken off a sum: a running one keeps the
/// rounding of a very bright pixel for the rest of its line.
fn along_rows(src: &[Vec3], dst: &mut [Vec3], w: usize, k: &[f32], edge: bool) {
    let r = (k.len() / 2) as isize;
    let boxed = k.len() > 1 && k.iter().all(|x| *x == k[0]);
    dst.par_chunks_mut(w).zip(src.par_chunks(w)).for_each_init(|| (Vec::new(), Vec::new()), |(ahead, behind), (out, row)| {
        let at = |i: isize| -> Vec3 {
            if i >= 0 && (i as usize) < w {
                row[i as usize]
            } else if edge {
                row[i.clamp(0, w as isize - 1) as usize]
            } else {
                Vec3::ZERO
            }
        };
        if boxed {
            let n = k.len();
            // The line with what the boxes see past its ends, summed on from each block's start and back from its end.
            ahead.clear();
            ahead.extend((-r..w as isize + r).map(at));
            behind.clone_from(ahead);
            for i in 1..ahead.len() {
                if i % n != 0 {
                    let before: Vec3 = ahead[i - 1];
                    ahead[i] += before;
                }
            }
            for i in (0..behind.len() - 1).rev() {
                if (i + 1) % n != 0 {
                    let after: Vec3 = behind[i + 1];
                    behind[i] += after;
                }
            }
            for (x, o) in out.iter_mut().enumerate() {
                let sum = if x % n == 0 { ahead[x + n - 1] } else { behind[x] + ahead[x + n - 1] };
                *o = sum * k[0];
            }
        } else {
            for x in 0..w as isize {
                out[x as usize] = k.iter().enumerate().map(|(j, kv)| at(x + j as isize - r) * *kv).sum();
            }
        }
    });
}

fn transpose(src: &[Vec3], w: usize, h: usize) -> Vec<Vec3> {
    let mut out = vec![Vec3::ZERO; src.len()];
    out.par_chunks_mut(h).enumerate().for_each(|(x, col)| {
        for (y, c) in col.iter_mut().enumerate() {
            *c = src[y * w + x];
        }
    });
    out
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub enum Kind {
    ColorCorrect(ColorCorrect),
    LensEffects(LensEffects),
    /// Denoises the beauty, guided by the albedo and normals when the film has them, with Open Image Denoise on the
    /// device given when the program has it.
    Denoise(crate::oidn::Device),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Imager {
    pub name: String,
    pub kind: Kind,
}

impl Imager {
    /// Whether it takes its pixels from those around them, so that it runs on whole passes and not on the preview and the
    /// buckets of the first: a stray bright pixel or the edge of a bucket would show far from where it is.
    pub fn whole_passes(&self) -> bool {
        matches!(self.kind, Kind::LensEffects(_) | Kind::Denoise(_))
    }
}

/// The AOVs the imagers need beside the beauty.
pub fn needed_aovs(imagers: &[Imager]) -> Vec<&'static str> {
    if imagers.iter().any(|i| matches!(i.kind, Kind::Denoise(_))) {
        vec!["albedo", "N"]
    } else {
        Vec::new()
    }
}

/// Runs the imagers in order on the beauty. Alpha is kept.
pub fn apply(imagers: &[Imager], w: u32, h: u32, beauty: &mut Vec<Vec4>, albedo: Option<&[Vec4]>, normal: Option<&[Vec4]>) {
    for im in imagers {
        match &im.kind {
            Kind::ColorCorrect(cc) => beauty.par_iter_mut().for_each(|p| {
                let c = cc.apply(p.truncate());
                *p = c.extend(p.w);
            }),
            Kind::LensEffects(le) => le.apply(w, h, beauty),
            Kind::Denoise(device) => {
                *beauty = crate::denoise::best(w, h, beauty, albedo, normal, *device);
            }
        }
    }
}

/// The beauty of a film with the imagers run on it, or None when the film has no beauty.
pub fn beauty(film: &crate::film::Film, imagers: &[Imager]) -> Option<Vec<Vec4>> {
    let mut px = film.pixels(film.index_of("RGBA")?);
    if !imagers.is_empty() {
        let al = film.index_of("albedo").map(|i| film.pixels(i));
        let n = film.index_of("N").map(|i| film.pixels(i));
        apply(imagers, film.width, film.height, &mut px, al.as_deref(), n.as_deref());
    }
    Some(px)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3, tol: f32) -> bool {
        (a - b).abs().max_element() <= tol
    }

    #[test]
    fn grades_as_the_reference_measured() {
        // Values the reference's imager gave for these inputs.
        let g = |f: fn(&mut Grade)| {
            let mut x = Grade::default();
            f(&mut x);
            ColorCorrect { main: x, ..Default::default() }
        };
        let i = Vec3::new(0.78125, 1.40625, 0.5);
        assert!(close(g(|x| x.gamma = 2.0).apply(i), Vec3::new(0.88377, 1.18584, 0.70716), 1e-3));
        assert!(close(g(|x| x.saturation = 0.0).apply(i), Vec3::splat(1.18732), 1e-3));
        assert!(close(g(|x| x.saturation = 2.0).apply(i), Vec3::new(0.3749, 1.62492, -0.18737), 1e-3));
        assert!(close(g(|x| x.contrast = 2.0).apply(i), Vec3::new(3.38937, 10.98657, 1.38931), 5e-3));
        assert!(close(g(|x| x.gain = Vec3::new(2.0, 3.0, 4.0)).apply(i), Vec3::new(1.5622, 4.21896, 2.00026), 2e-3));
        assert!(close(g(|x| x.offset = Vec3::new(0.1, 0.2, 0.3)).apply(i), Vec3::new(0.8811, 1.60632, 0.80006), 2e-3));
    }

    fn flat(w: u32, h: u32, c: Vec3) -> Vec<Vec4> {
        vec![c.extend(1.0); (w * h) as usize]
    }

    #[test]
    fn a_very_bright_pixel_leaves_nothing_past_its_glow() {
        let (w, h) = (640usize, 480usize);
        let le = LensEffects { threshold: 1.0, radius: 6, strength: 0.35, ..Default::default() };
        let mut px = vec![Vec4::new(0.2, 0.2, 0.2, 1.0); w * h];
        px[100 * w + 300] = Vec4::new(3e9, 1e9, 2e9, 1.0);
        px[5] = Vec4::new(f32::INFINITY, f32::NAN, 1.0, 1.0);
        le.apply(w as u32, h as u32, &mut px);
        assert!(px[100 * w + 320].x > 1.0, "it glows");
        // The widest level reaches some 160 pixels: beyond it, below, above and beside, the image is as it was.
        for (x, y) in (0..w).map(|x| (x, 479)).chain((0..w).map(|x| (x, 300))).chain((0..h).map(|y| (620, y))).chain((0..h).map(|y| (20, y))) {
            assert_eq!(px[y * w + x], Vec4::new(0.2, 0.2, 0.2, 1.0), "at {x}, {y}");
        }
    }

    #[test]
    fn a_box_sums_what_it_covers() {
        let row: Vec<Vec3> = (0..23).map(|i| Vec3::splat((i * i % 7) as f32)).collect();
        for n in [3usize, 9, 41] {
            for edge in [true, false] {
                let mut out = vec![Vec3::ZERO; row.len()];
                along_rows(&row, &mut out, row.len(), &vec![1.0 / n as f32; n], edge);
                for x in 0..row.len() as i32 {
                    let r = n as i32 / 2;
                    let at = |i: i32| if (0..row.len() as i32).contains(&i) || edge { row[i.clamp(0, row.len() as i32 - 1) as usize].x } else { 0.0 };
                    let want = (x - r..=x + r).map(at).sum::<f32>() / n as f32;
                    assert!((out[x as usize].x - want).abs() < 1e-4, "{n} {edge} {x}: {} {want}", out[x as usize].x);
                }
            }
        }
    }

    #[test]
    fn bloom_gains_one_and_a_half_per_radius_step_as_measured() {
        // A flat field of 2 in the reference: 5, 8 and 11 at radii 1, 4 and 7 (200 pixels take 7 levels, so 8 is 7).
        for (radius, centre) in [(1, 5.0), (4, 8.0), (7, 11.0), (8, 11.0)] {
            let le = LensEffects { strength: 1.0, radius, ..Default::default() };
            let mut px = flat(200, 200, Vec3::splat(2.0));
            le.apply(200, 200, &mut px);
            let c = px[100 * 200 + 100];
            assert!((c.x - centre).abs() < 1e-2, "{radius}: {c}");
            assert_eq!(c.w, 1.0);
            // The reference's border: 4.5 at radius 1.
            if radius == 1 {
                assert!((px[100 * 200].x - 4.5).abs() < 0.1, "{}", px[100 * 200].x);
            }
        }
    }

    #[test]
    fn bloom_takes_only_what_is_above_the_threshold_by_its_luminance() {
        let le = LensEffects { strength: 1.0, radius: 1, ..Default::default() };
        // Measured: red 3.6 blooms, red 3.2, green 1.3 and blue 14 don't (luminance 0.9 as the colour correction's).
        for (c, blooms) in [(Vec3::new(3.6, 0.0, 0.0), true), (Vec3::new(3.2, 0.0, 0.0), false), (Vec3::new(0.0, 1.3, 0.0), false), (Vec3::new(0.0, 0.0, 14.0), false), (Vec3::new(0.2, 3.0, 0.2), true)] {
            let mut px = flat(32, 32, c);
            le.apply(32, 32, &mut px);
            let got = px[16 * 32 + 16].truncate();
            let want = if blooms { c * 2.5 } else { c };
            assert!((got - want).abs().max_element() < 1e-2 * want.max_element(), "{c}: {got}");
        }
        // The tint colours it; a single bright pixel spreads as the reference's does near it.
        let le = LensEffects { strength: 1.0, radius: 4, tint: Vec3::new(1.0, 0.0, 0.0), ..Default::default() };
        let mut px = vec![Vec4::new(0.0, 0.0, 0.0, 1.0); 200 * 200];
        px[99 * 200 + 100] = Vec4::new(100.0, 100.0, 100.0, 1.0);
        le.apply(200, 200, &mut px);
        let at = |dx: usize| px[99 * 200 + 100 + dx];
        assert_eq!(at(1).y, 0.0);
        for (dx, reference) in [(0, 7.686), (1, 6.552), (2, 4.129)] {
            let bloom = at(dx).x - if dx == 0 { 100.0 } else { 0.0 };
            assert!((bloom - reference).abs() < 0.06 * reference, "{dx}: {bloom}");
        }
    }

    #[test]
    fn vignetting_follows_the_measured_curve_over_each_axis() {
        // Vignetting 50 in the reference along the middle row of a square frame.
        let le = LensEffects { vignetting: 50.0, ..Default::default() };
        let mut px = flat(200, 200, Vec3::ONE);
        le.apply(200, 200, &mut px);
        for (x, want) in [(100, 1.0), (110, 0.920173), (125, 0.597212), (150, 0.135191), (175, 0.013619), (199, 0.000852)] {
            assert!((px[100 * 200 + x].x - want).abs() < 1e-4, "{x}: {}", px[100 * 200 + x].x);
        }
        // A wide frame reaches the same at the same share of its width; 100 squares the factor.
        let mut wide = flat(400, 200, Vec3::ONE);
        le.apply(400, 200, &mut wide);
        assert!((wide[100 * 400 + 220].x - 0.920173).abs() < 1e-4);
        assert!((wide[125 * 400 + 200].x - 0.597212).abs() < 1e-4);
        let twice = LensEffects { vignetting: 100.0, ..Default::default() };
        assert!((twice.vignette(0.3) - le.vignette(0.3).powi(2)).abs() < 1e-5);
    }

    #[test]
    fn contrast_and_gamma_leave_negatives_alone() {
        let g = Grade { contrast: 1.4, gamma: 1.6, ..Default::default() };
        assert_eq!(g.apply(Vec3::new(-0.3, 0.0, -2.0)), Vec3::new(-0.3, 0.0, -2.0));
    }

    #[test]
    fn tonal_weights_are_the_measured_ones() {
        for (l, s, h) in [(0.0039, 0.9948, 0.0), (0.043, 0.5337, 0.0), (0.7461, 0.0, 0.4881), (1.0, 0.0, 1.0), (1.16, 0.0, 0.62702), (1.2, 0.0, 0.39169), (1.25, 0.0, 0.0), (3.0, 0.0, 0.0)] {
            let (ws, wm, wh) = tonal_weights(l);
            assert!((ws - s).abs() < 2e-3 && (wh - h).abs() < 2e-3, "{l}: {ws} {wh}");
            assert!((ws + wm + wh - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn identity_changes_nothing_and_alpha_is_kept() {
        let mut px = vec![Vec4::new(0.2, 3.0, -0.1, 0.5)];
        let im = [Imager { name: "cc".into(), kind: Kind::ColorCorrect(ColorCorrect::default()) }];
        apply(&im, 1, 1, &mut px, None, None);
        assert_eq!(px[0], Vec4::new(0.2, 3.0, -0.1, 0.5));
        let mut cc = ColorCorrect::default();
        cc.main.gain = Vec3::splat(2.0);
        apply(&[Imager { name: "cc".into(), kind: Kind::ColorCorrect(cc) }], 1, 1, &mut px, None, None);
        assert_eq!(px[0], Vec4::new(0.4, 6.0, -0.2, 0.5));
    }
}
