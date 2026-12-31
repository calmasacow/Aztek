//! The image being rendered: every AOV a render keeps, accumulated sample by sample with the pixel filter's weight,
//! and per pixel what adaptive sampling needs to know about its noise.

use glam::{Vec3, Vec4};

use crate::first_hit::{SampleOut, ALBEDO, BACKGROUND, DIRECT, EMISSION, INDIRECT, SHADOW_MATTE, VOLUME};
use crate::scene::FilterKind;

/// What an AOV holds, and how it is filled.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub enum AovKind {
    Beauty,
    /// Sum of light slots.
    Slots(Vec<usize>),
    Group(usize),
    Albedo,
    Z,
    N,
    P,
    /// An id as a colour, from the object or material: mattes without cryptomatte.
    ObjectId,
    MaterialId,
    ShadowMatte,
    /// The beauty's alpha alone, white where covered.
    Alpha,
}

impl AovKind {
    /// Data AOVs take the sample nearest the pixel centre rather than a filtered mean.
    pub fn closest(&self) -> bool {
        matches!(self, AovKind::Z | AovKind::N | AovKind::P | AovKind::ObjectId | AovKind::MaterialId)
    }
}

/// The AOV names Harold knows, the same as the reference renderer's, for the Render Settings list.
pub const AOV_NAMES: &[&str] = &[
    "RGBA", "direct", "indirect", "diffuse", "diffuse_direct", "diffuse_indirect", "specular", "specular_direct", "specular_indirect", "coat", "coat_direct", "coat_indirect", "sheen", "sheen_direct", "sheen_indirect", "sss",
    "sss_direct", "sss_indirect", "transmission", "transmission_direct", "transmission_indirect", "emission", "background", "volume", "albedo", "diffuse_albedo", "N", "P", "Z", "ID", "object_id", "material_id", "shadow_matte", "A",
];

pub fn aov_kind(name: &str, groups: &[String]) -> Option<AovKind> {
    let cat = |c: &str| -> Option<usize> {
        Some(match c {
            "diffuse" => 0,
            "specular" => 1,
            "coat" => 2,
            "sheen" => 3,
            "transmission" => 4,
            "sss" => 5,
            _ => return None,
        })
    };
    if let Some(g) = name.strip_prefix("RGBA_") {
        return groups.iter().position(|x| x == g).map(AovKind::Group);
    }
    Some(match name {
        "RGBA" | "beauty" => AovKind::Beauty,
        "direct" => AovKind::Slots((0..6).map(|c| DIRECT + c).collect()),
        "indirect" => AovKind::Slots((0..6).map(|c| INDIRECT + c).collect()),
        "emission" => AovKind::Slots(vec![EMISSION]),
        "background" => AovKind::Slots(vec![BACKGROUND]),
        "volume" => AovKind::Slots(vec![VOLUME]),
        "albedo" | "diffuse_albedo" => AovKind::Albedo,
        "N" => AovKind::N,
        "P" => AovKind::P,
        "Z" => AovKind::Z,
        "ID" | "object_id" => AovKind::ObjectId,
        "material_id" => AovKind::MaterialId,
        "shadow_matte" => AovKind::ShadowMatte,
        "A" => AovKind::Alpha,
        _ => {
            if let Some(c) = cat(name) {
                AovKind::Slots(vec![DIRECT + c, INDIRECT + c])
            } else if let Some((c, rest)) = name.rsplit_once('_') {
                let c = cat(c)?;
                match rest {
                    "direct" => AovKind::Slots(vec![DIRECT + c]),
                    "indirect" => AovKind::Slots(vec![INDIRECT + c]),
                    _ => return None,
                }
            } else {
                return None;
            }
        }
    })
}

/// A colour from an id: stable, distinct, for mattes.
pub fn id_color(id: u32) -> Vec3 {
    let h = crate::math::hash_u32(id.wrapping_mul(2654435761).wrapping_add(1));
    Vec3::new((h & 255) as f32, ((h >> 8) & 255) as f32, ((h >> 16) & 255) as f32) / 255.0
}

fn value_of(kind: &AovKind, s: &SampleOut) -> Vec4 {
    match kind {
        AovKind::Beauty => s.color.extend(s.alpha),
        AovKind::Slots(v) => v.iter().map(|&i| s.slots[i]).sum::<Vec3>().extend(s.alpha),
        AovKind::Group(g) => s.groups[*g % s.groups.len()].extend(s.alpha),
        AovKind::Albedo => s.slots[ALBEDO].extend(s.alpha),
        AovKind::Z => Vec4::new(s.z, s.z, s.z, 1.0),
        AovKind::N => s.n.extend(1.0),
        AovKind::P => s.p.extend(1.0),
        AovKind::ObjectId => if s.z.is_finite() { id_color(s.object).extend(1.0) } else { Vec4::ZERO },
        AovKind::MaterialId => if s.z.is_finite() { id_color(s.material + 7919).extend(1.0) } else { Vec4::ZERO },
        AovKind::ShadowMatte => s.slots[SHADOW_MATTE].extend(s.alpha),
        AovKind::Alpha => Vec4::splat(s.alpha),
    }
}

/// Offsets distributed as a filter, by inverting its tabulated cumulative.
#[derive(Clone, Debug)]
pub struct FilterTable {
    pub kind: FilterKind,
    pub width: f32,
    cdf: Vec<f32>,
    sign: Vec<f32>,
}

const FBINS: usize = 256;

impl FilterTable {
    pub fn new(kind: FilterKind, width: f32) -> FilterTable {
        let width = if kind == FilterKind::Closest { 1.0 } else { width.max(0.5) };
        let r = width * 0.5;
        let mut cdf = vec![0.0; FBINS + 1];
        let mut sign = vec![1.0; FBINS];
        for i in 0..FBINS {
            let x = -r + (i as f32 + 0.5) / FBINS as f32 * width;
            let f = kind.eval(x, width);
            sign[i] = if f < 0.0 { -1.0 } else { 1.0 };
            cdf[i + 1] = cdf[i] + f.abs();
        }
        let total = cdf[FBINS].max(1e-12);
        for c in &mut cdf {
            *c /= total;
        }
        FilterTable { kind, width, cdf, sign }
    }

    /// An offset from the pixel centre and the sign of its weight.
    pub fn sample(&self, u: f32) -> (f32, f32) {
        if self.kind == FilterKind::Closest {
            return (u - 0.5, 1.0);
        }
        let i = self.cdf.partition_point(|&c| c <= u).saturating_sub(1).min(FBINS - 1);
        let span = (self.cdf[i + 1] - self.cdf[i]).max(1e-12);
        let f = ((u - self.cdf[i]) / span).clamp(0.0, 1.0);
        (-self.width * 0.5 + (i as f32 + f) / FBINS as f32 * self.width, self.sign[i])
    }
}

/// How an AOV's samples are weighted into its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AovFilter {
    /// The render's own filter, whose shape the camera samples follow; data AOVs (Z, N, P, ids) keep the nearest sample.
    Main,
    /// The sample nearest the pixel centre.
    Closest,
    /// A filter of the AOV's own: each sample weighted by it over the main filter's density, so the mean is the AOV's
    /// filter's. Where the main filter is narrower, the AOV's filter is cut to it.
    Own(FilterKind, f32),
}

#[derive(Clone, Debug)]
pub struct Film {
    pub width: u32,
    pub height: u32,
    pub aovs: Vec<(String, AovKind)>,
    /// Per AOV, how it is filtered.
    pub filters: Vec<AovFilter>,
    /// Per AOV with a filter of its own, per pixel, its weight sums; empty for the others.
    pub own_weights: Vec<Vec<f32>>,
    /// The render's filter and width, which camera samples are distributed by.
    pub main_filter: (FilterKind, f32),
    /// Per AOV, per pixel, weighted sums.
    pub sums: Vec<Vec<Vec4>>,
    pub weights: Vec<f32>,
    /// For closest AOVs: how near the centre the kept sample was.
    pub nearest: Vec<f32>,
    pub counts: Vec<u32>,
    /// Running mean and sum of squares of the tone mapped luminance, for adaptive sampling.
    pub mean: Vec<f32>,
    pub m2: Vec<f32>,
    /// A pixel adaptive sampling has finished with.
    pub done: Vec<bool>,
}

impl Film {
    pub fn new(width: u32, height: u32, names: &[String], groups: &[String]) -> Film {
        let n = (width * height) as usize;
        let mut aovs = vec![("RGBA".to_string(), AovKind::Beauty)];
        for name in names {
            if aovs.iter().any(|(a, _)| a == name) {
                continue;
            }
            if let Some(k) = aov_kind(name, groups) {
                aovs.push((name.clone(), k));
            } else {
                log::warn!("Harold: no AOV named {name}");
            }
        }
        let sums = aovs.iter().map(|_| vec![Vec4::ZERO; n]).collect();
        let filters = vec![AovFilter::Main; aovs.len()];
        let own_weights = vec![Vec::new(); aovs.len()];
        Film { width, height, aovs, filters, own_weights, main_filter: (FilterKind::Gaussian, 2.0), sums, weights: vec![0.0; n], nearest: vec![f32::INFINITY; n], counts: vec![0; n], mean: vec![0.0; n], m2: vec![0.0; n], done: vec![false; n] }
    }

    /// The film with the render's filter and each named AOV's own: (AOV, filter kind, width). An AOV whose filter is the
    /// render's own stays on it, except a data AOV: on `Main` it would keep the nearest sample, so a filter named for it
    /// is kept as its own even when it matches the render's.
    pub fn with_filters(mut self, main: FilterKind, main_width: f32, own: &[(String, FilterKind, f32)]) -> Film {
        self.main_filter = (main, main_width);
        let n = (self.width * self.height) as usize;
        for (k, (name, aov)) in self.aovs.iter().enumerate() {
            let Some(&(_, kind, width)) = own.iter().find(|(a, _, _)| a == name) else { continue };
            self.filters[k] = if kind == FilterKind::Closest {
                AovFilter::Closest
            } else if kind == main && (width - main_width).abs() < 1e-6 && !aov.closest() {
                AovFilter::Main
            } else {
                AovFilter::Own(kind, width)
            };
            self.own_weights[k] = if matches!(self.filters[k], AovFilter::Own(..)) { vec![0.0; n] } else { Vec::new() };
        }
        self
    }

    /// Whether an AOV keeps the sample nearest each pixel's centre.
    fn keeps_nearest(&self, k: usize) -> bool {
        match self.filters[k] {
            AovFilter::Main => self.aovs[k].1.closest(),
            AovFilter::Closest => true,
            AovFilter::Own(..) => false,
        }
    }

    /// The film without the named AOVs; the beauty stays.
    pub fn without(mut self, names: &[String]) -> Film {
        let mut i = 0;
        while i < self.aovs.len() {
            if i > 0 && names.contains(&self.aovs[i].0) {
                self.aovs.remove(i);
                self.sums.remove(i);
                self.filters.remove(i);
                self.own_weights.remove(i);
            } else {
                i += 1;
            }
        }
        self
    }

    pub fn clear(&mut self) {
        for s in &mut self.sums {
            s.fill(Vec4::ZERO);
        }
        for w in &mut self.own_weights {
            w.fill(0.0);
        }
        self.weights.fill(0.0);
        self.nearest.fill(f32::INFINITY);
        self.counts.fill(0);
        self.mean.fill(0.0);
        self.m2.fill(0.0);
        self.done.fill(false);
    }

    /// Transfer a rectangle between the frame and a worker's film with the same AOV layout.
    /// Copy the running statistics too, so later passes continue in the same floating point order.
    pub(crate) fn copy_rect(&mut self, from: &Film, [x, y]: [u32; 2], [u, v]: [u32; 2], [w, h]: [u32; 2]) {
        debug_assert_eq!(self.aovs, from.aovs);
        for row in 0..h {
            let i = ((y + row) * self.width + x) as usize;
            let j = ((v + row) * from.width + u) as usize;
            let dst = i..i + w as usize;
            let src = j..j + w as usize;
            for (image, part) in self.sums.iter_mut().zip(&from.sums) {
                image[dst.clone()].copy_from_slice(&part[src.clone()]);
            }
            for (image, part) in self.own_weights.iter_mut().zip(&from.own_weights) {
                if !image.is_empty() && !part.is_empty() {
                    image[dst.clone()].copy_from_slice(&part[src.clone()]);
                }
            }
            self.weights[dst.clone()].copy_from_slice(&from.weights[src.clone()]);
            self.nearest[dst.clone()].copy_from_slice(&from.nearest[src.clone()]);
            self.counts[dst.clone()].copy_from_slice(&from.counts[src.clone()]);
            self.mean[dst.clone()].copy_from_slice(&from.mean[src.clone()]);
            self.m2[dst.clone()].copy_from_slice(&from.m2[src.clone()]);
            self.done[dst].copy_from_slice(&from.done[src]);
        }
    }

    /// Adds one camera sample to pixel i, with filter weight w at distance d from the centre. AOVs with a filter of their
    /// own take the render's weight here: `add_at` gives them the sample's offset.
    pub fn add(&mut self, i: usize, s: &SampleOut, w: f32, d: f32) {
        self.add_at(i, s, w, d, None);
    }

    /// `add` with the sample's offset from the pixel centre, in pixels, for the AOVs with filters of their own.
    pub fn add_at(&mut self, i: usize, s: &SampleOut, w: f32, d: f32, offset: Option<(f32, f32)>) {
        let closer = d < self.nearest[i];
        if closer {
            self.nearest[i] = d;
        }
        let (mk, mw) = self.main_filter;
        for k in 0..self.aovs.len() {
            let v = value_of(&self.aovs[k].1, s);
            if self.keeps_nearest(k) {
                if closer {
                    self.sums[k][i] = v;
                }
                continue;
            }
            let wk = match (self.filters[k], offset) {
                (AovFilter::Own(kind, width), Some((dx, dy))) => {
                    let density = (mk.eval(dx, mw) * mk.eval(dy, mw)).abs();
                    if density > 1e-8 { kind.eval(dx, width) * kind.eval(dy, width) / density } else { 0.0 }
                }
                _ => w,
            };
            if !self.own_weights[k].is_empty() {
                self.own_weights[k][i] += wk;
            }
            if v.is_finite() {
                self.sums[k][i] += v * wk;
            }
        }
        self.weights[i] += w;
        let l = crate::math::luminance(s.color);
        let t = if l.is_finite() { l.max(0.0) / (1.0 + l.max(0.0)) } else { 0.0 };
        self.counts[i] += 1;
        let n = self.counts[i] as f32;
        let delta = t - self.mean[i];
        self.mean[i] += delta / n;
        self.m2[i] += delta * (t - self.mean[i]);
    }

    /// Standard error of a pixel's mean, on tone mapped luminance.
    pub fn error(&self, i: usize) -> f32 {
        let n = self.counts[i] as f32;
        if n < 2.0 {
            return f32::INFINITY;
        }
        (self.m2[i] / (n - 1.0) / n).sqrt()
    }

    /// Bytes held by the film's pixel buffers: one `Vec4` per AOV per pixel, then the per-pixel weights and adaptive
    /// statistics.
    pub fn memory_bytes(&self) -> usize {
        let floats = std::mem::size_of::<f32>();
        self.sums.iter().map(|s| s.len() * std::mem::size_of::<Vec4>()).sum::<usize>()
            + self.own_weights.iter().map(|w| w.len() * floats).sum::<usize>()
            + (self.weights.len() + self.nearest.len() + self.mean.len() + self.m2.len()) * floats
            + self.counts.len() * std::mem::size_of::<u32>()
            + self.done.len()
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.aovs.iter().position(|(a, _)| a == name)
    }

    /// An AOV's pixels, normalised, top row first.
    pub fn pixels(&self, aov: usize) -> Vec<Vec4> {
        let mut out = Vec::with_capacity(self.weights.len());
        self.pixels_in(aov, 0..self.weights.len(), &mut out);
        out
    }

    /// A range of an AOV's pixels, normalised, added to `out`.
    pub(crate) fn pixels_in(&self, aov: usize, range: std::ops::Range<usize>, out: &mut Vec<Vec4>) {
        let closest = self.keeps_nearest(aov);
        let weights = if self.own_weights[aov].is_empty() { &self.weights } else { &self.own_weights[aov] };
        out.extend(self.sums[aov][range.clone()].iter().zip(&weights[range]).map(|(s, w)| {
            if closest {
                *s
            } else if w.abs() > 1e-12 {
                *s / *w
            } else {
                Vec4::ZERO
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_resolve() {
        let g = vec!["default".to_string(), "key".to_string()];
        assert_eq!(aov_kind("diffuse_direct", &g), Some(AovKind::Slots(vec![DIRECT])));
        assert_eq!(aov_kind("RGBA_key", &g), Some(AovKind::Group(1)));
        assert_eq!(aov_kind("specular", &g), Some(AovKind::Slots(vec![DIRECT + 1, INDIRECT + 1])));
        assert!(aov_kind("nonsense", &g).is_none());
        for n in AOV_NAMES {
            assert!(aov_kind(n, &g).is_some(), "{n}");
        }
    }

    #[test]
    fn memory_sums_the_real_pixel_buffers() {
        let film = Film::new(4, 3, &["N".to_string()], &["default".to_string()]);
        let n = 12usize;
        // Beauty plus N: two AOV vectors of 12 Vec4s, five per-pixel arrays, and done.
        let expected = 2 * n * std::mem::size_of::<Vec4>() + 5 * n * std::mem::size_of::<f32>() + n;
        assert_eq!(film.memory_bytes(), expected);
    }

    /// An AOV with a box filter of its own, under a wider gaussian: samples outside the box count for nothing, so the
    /// pixel is the mean inside it. Z with a filter of its own is filtered rather than the nearest sample, and the
    /// beauty with the closest filter keeps the nearest.
    #[test]
    fn an_aovs_own_filter_weights_the_samples() {
        let film = Film::new(1, 1, &["emission".to_string(), "Z".to_string()], &["default".to_string()]);
        let mut film = film.with_filters(FilterKind::Gaussian, 2.0, &[("emission".into(), FilterKind::Box, 1.0), ("Z".into(), FilterKind::Gaussian, 3.0), ("RGBA".into(), FilterKind::Closest, 1.0)]);
        assert_eq!(film.filters, vec![AovFilter::Closest, AovFilter::Own(FilterKind::Box, 1.0), AovFilter::Own(FilterKind::Gaussian, 3.0)]);
        let table = FilterTable::new(FilterKind::Gaussian, 2.0);
        let mut nearest = (f32::INFINITY, 0.0);
        for a in 0..40 {
            for b in 0..40 {
                let (dx, sx) = table.sample((a as f32 + 0.5) / 40.0);
                let (dy, sy) = table.sample((b as f32 + 0.5) / 40.0);
                let inside = dx.abs() <= 0.5 && dy.abs() <= 0.5;
                let mut out = SampleOut::default();
                out.slots[EMISSION] = Vec3::splat(if inside { 1.0 } else { 5.0 });
                out.z = 2.0 + dx;
                out.color = Vec3::splat(dx * dx + dy * dy);
                out.alpha = 1.0;
                let d = (dx * dx + dy * dy).sqrt();
                if d < nearest.0 {
                    nearest = (d, dx * dx + dy * dy);
                }
                film.add_at(0, &out, sx * sy, d, Some((dx, dy)));
            }
        }
        let e = film.pixels(film.index_of("emission").unwrap())[0].x;
        assert!((e - 1.0).abs() < 1e-4, "only the samples inside the box: {e}");
        let z = film.pixels(film.index_of("Z").unwrap())[0].x;
        assert!((z - 2.0).abs() < 0.02, "a filtered mean about the centre: {z}");
        let beauty = film.pixels(0)[0].x;
        assert!((beauty - nearest.1).abs() < 1e-6, "the nearest sample: {beauty}");
    }

    /// Z with a filter of its own that matches the render's is still filtered: depth 1 at the centre and 3 further out,
    /// with equal weights, give their mean 2 rather than the nearest sample's 1. An image AOV on the same filter stays on
    /// the render's.
    #[test]
    fn a_data_aov_on_the_renders_own_filter_is_still_filtered() {
        let film = Film::new(1, 1, &["emission".to_string(), "Z".to_string()], &["default".to_string()]);
        let mut film = film.with_filters(FilterKind::Gaussian, 2.0, &[("emission".into(), FilterKind::Gaussian, 2.0), ("Z".into(), FilterKind::Gaussian, 2.0)]);
        assert_eq!(film.filters, vec![AovFilter::Main, AovFilter::Main, AovFilter::Own(FilterKind::Gaussian, 2.0)]);
        for (z, dx) in [(1.0, 0.0), (3.0, 0.5)] {
            let mut out = SampleOut::default();
            out.z = z;
            out.alpha = 1.0;
            film.add_at(0, &out, 1.0, dx, Some((dx, 0.0)));
        }
        let z = film.pixels(film.index_of("Z").unwrap())[0].x;
        assert!((z - 2.0).abs() < 1e-5, "the filtered mean, not the nearest sample: {z}");
    }

    #[test]
    fn gaussian_offsets_centre() {
        let t = FilterTable::new(FilterKind::Gaussian, 2.0);
        let (mut sum, mut sq) = (0.0, 0.0);
        for i in 0..1000 {
            let (x, s) = t.sample((i as f32 + 0.5) / 1000.0);
            assert!(x.abs() <= 1.0 && s > 0.0);
            sum += x;
            sq += x * x;
        }
        assert!((sum / 1000.0).abs() < 1e-3);
        assert!(sq / 1000.0 < 0.2);
    }
}
