//! Lights, each sampled for direct lighting and, where it has a surface, found by rays so that its light is weighted by
//! multiple importance sampling against the material's own samples. A light's colour is radiant intensity for point
//! lights (radiance for lights with a surface); `decay` is the exponent of its falloff with distance. The scene's
//! translation sets these so a light lights a matte surface as the viewport's lighting does.

use std::sync::Arc;

use glam::{Mat4, Vec2, Vec3};

use crate::math::{uniform_cone, uniform_sphere, uniform_triangle, Frame, Ray, PI, TAU};
use crate::texture::Image;

/// A photometric profile: candela by vertical and horizontal angle (degrees), read from an IES file.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Ies {
    pub vertical: Vec<f32>,
    pub horizontal: Vec<f32>,
    /// candela[h][v]
    pub candela: Vec<Vec<f32>>,
    pub max: f32,
}

impl Ies {
    /// Reads LM-63 text with TILT=NONE.
    pub fn parse(text: &str) -> Option<Ies> {
        let at = text.find("TILT=")?;
        let rest = &text[at..];
        let line_end = rest.find('\n')?;
        if !rest[..line_end].contains("NONE") {
            return None;
        }
        let nums: Vec<f32> = rest[line_end..].split(|c: char| c.is_whitespace() || c == ',').filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect();
        if nums.len() < 13 {
            return None;
        }
        let multiplier = nums[2];
        let (nv, nh) = (nums[3] as usize, nums[4] as usize);
        let mut k = 13;
        let vertical: Vec<f32> = nums.get(k..k + nv)?.to_vec();
        k += nv;
        let horizontal: Vec<f32> = nums.get(k..k + nh)?.to_vec();
        k += nh;
        let mut candela = Vec::with_capacity(nh);
        for _ in 0..nh {
            candela.push(nums.get(k..k + nv)?.iter().map(|c| c * multiplier).collect::<Vec<f32>>());
            k += nv;
        }
        let max = candela.iter().flatten().fold(0.0f32, |a, &b| a.max(b));
        Some(Ies { vertical, horizontal, candela, max })
    }

    /// Relative intensity, 0 to 1, for a direction in the light's frame (-z down the beam).
    pub fn at(&self, d: Vec3) -> f32 {
        if self.max <= 0.0 {
            return 0.0;
        }
        let v = (-d.z).clamp(-1.0, 1.0).acos().to_degrees();
        let mut h = d.y.atan2(d.x).to_degrees().rem_euclid(360.0);
        let hmax = *self.horizontal.last().unwrap_or(&0.0);
        if hmax <= 0.0 {
            h = 0.0;
        } else if hmax <= 90.0 {
            h = if h > 180.0 { 360.0 - h } else { h };
            h = if h > 90.0 { 180.0 - h } else { h };
        } else if hmax <= 180.0 && h > 180.0 {
            h = 360.0 - h;
        }
        let interp = |xs: &[f32], x: f32| -> (usize, usize, f32) {
            if xs.len() < 2 || x <= xs[0] {
                return (0, 0, 0.0);
            }
            for i in 1..xs.len() {
                if x <= xs[i] {
                    return (i - 1, i, (x - xs[i - 1]) / (xs[i] - xs[i - 1]).max(1e-6));
                }
            }
            (xs.len() - 1, xs.len() - 1, 0.0)
        };
        let (va, vb, vf) = interp(&self.vertical, v);
        if v > *self.vertical.last().unwrap_or(&180.0) {
            return 0.0;
        }
        let (ha, hb, hf) = interp(&self.horizontal, h);
        let c = |hi: usize| self.candela[hi][va] * (1.0 - vf) + self.candela[hi][vb] * vf;
        (c(ha) * (1.0 - hf) + c(hb) * hf) / self.max
    }
}

/// A piecewise constant 2D distribution over an image's pixels, for importance sampling the dome.
#[derive(Clone, Debug)]
pub struct Distribution2d {
    pub w: usize,
    pub h: usize,
    /// Per row, the cumulative of its columns, normalised.
    cond: Vec<Vec<f32>>,
    marg: Vec<f32>,
    total: f32,
    func: Vec<f32>,
}

fn cdf_of(f: &[f32]) -> (Vec<f32>, f32) {
    let mut c = Vec::with_capacity(f.len() + 1);
    c.push(0.0);
    let mut s = 0.0;
    for &x in f {
        s += x;
        c.push(s);
    }
    if s > 0.0 {
        for x in &mut c {
            *x /= s;
        }
    } else {
        for (i, x) in c.iter_mut().enumerate() {
            *x = i as f32 / f.len() as f32;
        }
    }
    (c, s)
}

fn sample_cdf(c: &[f32], u: f32) -> (usize, f32) {
    let n = c.len() - 1;
    let i = c.partition_point(|&x| x <= u).saturating_sub(1).min(n - 1);
    let span = (c[i + 1] - c[i]).max(1e-12);
    (i, ((u - c[i]) / span).clamp(0.0, 0.999_999))
}

impl Distribution2d {
    pub fn new(func: Vec<f32>, w: usize, h: usize) -> Distribution2d {
        let mut cond = Vec::with_capacity(h);
        let mut rows = Vec::with_capacity(h);
        for y in 0..h {
            let (c, s) = cdf_of(&func[y * w..(y + 1) * w]);
            cond.push(c);
            rows.push(s);
        }
        let (marg, total) = cdf_of(&rows);
        Distribution2d { w, h, cond, marg, total, func }
    }
    /// A point in [0,1]^2 and its density there.
    pub fn sample(&self, u: Vec2) -> (Vec2, f32) {
        let (y, fy) = sample_cdf(&self.marg, u.y);
        let (x, fx) = sample_cdf(&self.cond[y], u.x);
        let p = Vec2::new((x as f32 + fx) / self.w as f32, (y as f32 + fy) / self.h as f32);
        (p, self.pdf(p))
    }
    pub fn pdf(&self, p: Vec2) -> f32 {
        if self.total <= 0.0 {
            return 1.0;
        }
        let x = ((p.x * self.w as f32) as usize).min(self.w - 1);
        let y = ((p.y * self.h as f32) as usize).min(self.h - 1);
        self.func[y * self.w + x] * (self.w * self.h) as f32 / self.total
    }
}

/// The opening a spot's beam comes through.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct SpotGate {
    /// The beam's height by its width (or, above 1, width by height: the same beam).
    pub aspect: f32,
    /// 1 is round, 0 square, between them a superellipse.
    pub roundness: f32,
    /// The beam's radius where it leaves the light: its cone starts that much wider, from an apex behind the light.
    pub lens_radius: f32,
    /// The penumbra is a smoothstep across its angle, as the reference's renderer has it, not the viewport's linear one.
    pub smooth: bool,
}

impl Default for SpotGate {
    fn default() -> Self {
        SpotGate { aspect: 1.0, roundness: 1.0, lens_radius: 0.0, smooth: false }
    }
}

impl SpotGate {
    /// How much of the beam passes in a direction (x and y across, z down the beam), for cones of the given cosines.
    /// Measured against the reference's renderer.
    pub fn passes(&self, d: Vec3, cos_outer: f32, cos_inner: f32) -> f32 {
        let smooth = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let aspect = if self.aspect > 1.0 { 1.0 / self.aspect } else { self.aspect };
        if aspect <= 0.0 {
            return 0.0;
        }
        let (outer, inner) = (cos_outer.clamp(-1.0, 1.0).acos(), cos_inner.clamp(-1.0, 1.0).acos());
        // Past a right angle there is no flat opening to shape.
        if cos_outer < 0.01 {
            return smooth((outer - d.z.clamp(-1.0, 1.0).acos()) / (outer - inner).max(1e-5));
        }
        if d.z <= 0.0 {
            return 0.0;
        }
        let (x, y) = (d.x.abs() / d.z, d.y.abs() / d.z / aspect);
        if self.roundness >= 1.0 {
            return smooth((outer - x.hypot(y).atan()) / (outer - inner).max(1e-5));
        }
        let (w, h) = (inner.tan(), outer.tan());
        let soft = |v: f32| 1.0 - smooth((v - w) / (h - w).max(1e-6));
        if self.roundness < 1e-3 {
            return soft(x) * soft(y);
        }
        // The superellipse through the point: its half width, between the inner opening's and the outer's.
        let m = x.max(y);
        if m <= 0.0 {
            return 1.0;
        }
        let e = 2.0 / self.roundness;
        soft(m * ((x / m).powf(e) + (y / m).powf(e)).powf(1.0 / e))
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Shape {
    /// A sphere of the radius, or a point at radius 0.
    Point { pos: Vec3, radius: f32 },
    Spot { pos: Vec3, radius: f32, frame: Frame, cos_outer: f32, cos_inner: f32, dropoff: f32, gate: SpotGate },
    /// Light arriving from `dir` (towards the light) across a cone of the given cosine.
    Distant { dir: Vec3, cos_half: f32 },
    /// A parallelogram from `corner` along `u` and `v`, emitting along `n`.
    Quad { corner: Vec3, u: Vec3, v: Vec3, n: Vec3, two_sided: bool, spread: f32 },
    Disk { center: Vec3, frame: Frame, radius: f32, two_sided: bool },
    /// From a to b (the axis) at the radius, emitting outward.
    Cylinder { a: Vec3, b: Vec3, radius: f32 },
    /// The environment: rotation, an image, a physical sky, or a constant colour.
    /// Runtime image/sky data is rebuilt when a scene is prepared.
    Dome {
        to_local: Mat4,
        #[serde(skip)]
        image: Option<Arc<Image>>,
        #[serde(skip)]
        dist: Option<Arc<Distribution2d>>,
        #[serde(skip)]
        physical_sky: Option<Arc<crate::physical_sky::PhysicalSky>>,
        /// Parameters are serialized so an HSS scene can rebuild the runtime sky state.
        #[serde(default)]
        physical_sky_params: Option<crate::physical_sky::PhysicalSkyParams>,
        #[serde(default)]
        source: Option<crate::texture::TextureKey>,
    },
    /// Emitting triangles of an instance, chosen by area.
    Mesh { inst: u32, tris: Vec<u32>, cdf: Vec<f32>, area: f32 },
    /// The reference's ambient light: light from all around unshadowed, and the shade part from its position.
    Ambient { pos: Vec3, shade: f32 },
    /// The reference's volume light: light inside a box, sphere, cylinder or cone (shape 0 to 3) in the unit space of
    /// `to_unit`, fading from the middle to the boundary; coming from the centre (mode 0), towards it (1) or down the
    /// axis (2); or from all round, unshadowed, when `ambient`.
    Volume { pos: Vec3, to_unit: Mat4, shape: i32, mode: i32, ambient: bool, axis: Vec3 },
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Light {
    pub name: String,
    pub shape: Shape,
    /// Colour times intensity times 2^exposure; radiance for area lights after normalising.
    pub color: Vec3,
    /// The light's own colour from a texture (a dome's image is its own shape's).
    pub samples: u32,
    pub cast_shadows: bool,
    /// Whether shapes shadow its light in fog.
    #[serde(default = "yes")]
    pub cast_volumetric_shadows: bool,
    /// Samples of a light with a size at each point in fog; 0 keeps the light out of it.
    #[serde(default = "two")]
    pub volume_samples: u32,
    pub shadow_color: Vec3,
    pub shadow_density: f32,
    pub diffuse: f32,
    pub specular: f32,
    pub sss: f32,
    pub transmission: f32,
    pub volume: f32,
    pub max_bounces: u32,
    /// Which light group AOV gets its light.
    pub group: u16,
    /// Seen directly by camera rays (domes are; area lights are not, by default).
    pub camera: f32,
    pub ies: Option<Arc<Ies>>,
    /// Decay exponent: 2 physical, 0 none.
    pub decay: f32,
    /// The windows a dome's light comes in by, for the dome and for its physical sky's sun.
    #[serde(default)]
    pub portals: Option<Arc<Portals>>,
    /// Its light filters, in order: each scales the light reaching a point.
    #[serde(default)]
    pub filters: Vec<LightFilter>,
}

fn yes() -> bool {
    true
}

fn two() -> u32 {
    2
}

/// What a blocker is: a volume darkens the points inside it, a plane the light that crosses it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockerShape {
    Box,
    Sphere,
    Plane,
    Cylinder,
}

/// A light filter, as the reference's renderer has them (measured against it).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum LightFilter {
    /// Near and far attenuation by the distance from the light: a smoothstep up from `near.0` to `near.1`, down from
    /// `far.0` to `far.1`.
    Decay { near: Option<(f32, f32)>, far: Option<(f32, f32)> },
    /// A blocker: a unit box, sphere (radius 0.5), cylinder (radius 0.5 round Y, one high) or plane (one square in
    /// XY) centred in its own space. The box, sphere and cylinder take light from points inside them; the plane from
    /// light that passes through it. Light is scaled by 1 - density * mask: the mask is 1 inside the shape, falls to 0
    /// by a smoothstep over `width_edge` past its X border and `height_edge` past its Y border, and with a ramp rises
    /// linearly from 0 at -0.5 along the ramp axis to 1 at -0.5 + ramp.
    Blocker { shape: BlockerShape, to_local: Mat4, density: f32, roundness: f32, width_edge: f32, height_edge: f32, ramp: f32, ramp_axis: u8 },
    /// A spot light's slide: an image, or a colour, over the cone. See [`Gobo`].
    Gobo(Box<Gobo>),
    /// A spot light's four flaps. See [`Barndoor`].
    Barndoor(Barndoor),
}

/// Where a point lies across a spot light's cone, as its gobo and barn doors take it (measured against it):
/// s from 0 on the light's -X side to 1 on its +X side and t from 0 on its +Y side to 1 on its -Y side,
/// flat across the cone, 0 and 1 where the cone's edge is. None behind the light.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug)]
pub struct ConeFrame {
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    /// Tangent of half the cone angle.
    pub tan_half: f32,
}

impl ConeFrame {
    pub fn st(&self, wi: Vec3) -> Option<Vec2> {
        let d = -wi;
        let z = d.dot(self.fwd);
        if z <= 1e-6 {
            return None;
        }
        let k = 0.5 / (z * self.tan_half.max(1e-6));
        Some(Vec2::new(0.5 + d.dot(self.right) * k, 0.5 - d.dot(self.up) * k))
    }
}

/// The gobo: its slide's colour at the point's place in the cone, the slide turned by `rotate` degrees, scaled by
/// `scale` about its centre and moved by `offset`, wrapped past its edges by `wrap` (periodic, black, clamp, mirror,
/// file: clamp and file give the file's default colour, as measured), then put on the light by the filter mode with
/// density d: blend and replace c (1 - d), add 1 + c (1 - d), sub 1 - c (1 - d), mix 1 + (c - 1) d.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Gobo {
    pub frame: ConeFrame,
    /// The slide's colour where no image is.
    pub color: Vec3,
    pub source: Option<crate::texture::TextureKey>,
    #[serde(skip)]
    pub image: Option<Arc<Image>>,
    /// What the image gives outside itself when clamped.
    pub default_color: Vec3,
    pub rotate: f32,
    pub offset: Vec2,
    pub scale: Vec2,
    pub density: f32,
    pub mode: u8,
    pub wrap: [u8; 2],
}

impl Gobo {
    pub fn tint(&self, wi: Vec3) -> Vec3 {
        let Some(st) = self.frame.st(wi) else { return Vec3::ONE };
        let c = match &self.image {
            None => self.color,
            Some(img) => {
                let (sn, cs) = self.rotate.to_radians().sin_cos();
                let d = st - Vec2::splat(0.5);
                let r = Vec2::new(d.x * cs - d.y * sn, d.x * sn + d.y * cs) * self.scale;
                let st = r + Vec2::splat(0.5) + Vec2::new(-self.offset.x, self.offset.y);
                let mut uv = [st.x, st.y];
                let mut out = None;
                for k in 0..2 {
                    let a = uv[k];
                    if (0.0..=1.0).contains(&a) {
                        continue;
                    }
                    match self.wrap[k] {
                        0 => uv[k] = a.rem_euclid(1.0),
                        1 => out = Some(Vec3::ZERO),
                        3 => {
                            let m = a.rem_euclid(2.0);
                            uv[k] = if m > 1.0 { 2.0 - m } else { m };
                        }
                        _ => out = out.or(Some(self.default_color)),
                    }
                }
                // The image's t runs down from its top; its lookup's v up from its bottom.
                out.unwrap_or_else(|| img.sample(Vec2::new(uv[0], 1.0 - uv[1]), 0.0).truncate())
            }
        };
        let d = self.density;
        match self.mode {
            2 => Vec3::ONE + c * (1.0 - d),
            3 => (Vec3::ONE - c * (1.0 - d)).max(Vec3::ZERO),
            4 => Vec3::ONE + (c - Vec3::ONE) * d,
            _ => c * (1.0 - d),
        }
    }
}

/// Barn doors: four flaps over the cone in its s, t (see [`ConeFrame`]). Each flap is a line between its two ends,
/// the top one at t from `top.0` at s = 0 to `top.1` at s = 1, keeping out what lies past it (the top flap t less than
/// its line), with a linear fade over its edge on the flap's side, as measured.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug)]
pub struct Barndoor {
    pub frame: ConeFrame,
    /// (left end, right end, edge) for top and bottom; (top end, bottom end, edge) for left and right.
    pub top: (f32, f32, f32),
    pub right: (f32, f32, f32),
    pub bottom: (f32, f32, f32),
    pub left: (f32, f32, f32),
}

impl Barndoor {
    pub fn factor(&self, wi: Vec3) -> f32 {
        let Some(st) = self.frame.st(wi) else { return 1.0 };
        let (s, t) = (st.x, st.y);
        // How far inside the open side a point is, faded over the edge.
        let open = |past: f32, edge: f32| if edge > 0.0 { (past / edge + 1.0).clamp(0.0, 1.0) } else if past >= 0.0 { 1.0 } else { 0.0 };
        let lerp = |a: f32, b: f32, x: f32| a + (b - a) * x;
        open(t - lerp(self.top.0, self.top.1, s), self.top.2)
            * open(lerp(self.bottom.0, self.bottom.1, s) - t, self.bottom.2)
            * open(s - lerp(self.left.0, self.left.1, t), self.left.2)
            * open(lerp(self.right.0, self.right.1, t) - s, self.right.2)
    }
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The fade past a border at 0.5 over `edge`: 1 inside, 0 past 0.5 + edge.
fn edge_fade(a: f32, edge: f32) -> f32 {
    let out = a.abs() - 0.5;
    if out <= 0.0 {
        1.0
    } else if edge <= 0.0 {
        0.0
    } else {
        1.0 - smoothstep(out / edge)
    }
}

impl LightFilter {
    /// How much of the light reaching `p` from direction `wi`, a light `dist` away (infinite for distant lights and
    /// domes), gets through.
    /// What the filter lets through, in colour: a gobo tints, the others scale.
    pub fn tint(&self, p: Vec3, wi: Vec3, dist: f32) -> Vec3 {
        match self {
            LightFilter::Gobo(g) => g.tint(wi),
            _ => Vec3::splat(self.factor(p, wi, dist)),
        }
    }

    /// What the filter lets through; a gobo's colour is [`LightFilter::tint`]'s.
    pub fn factor(&self, p: Vec3, wi: Vec3, dist: f32) -> f32 {
        match self {
            LightFilter::Gobo(_) => 1.0,
            LightFilter::Barndoor(b) => b.factor(wi),
            LightFilter::Decay { near, far } => {
                if !dist.is_finite() {
                    return 1.0;
                }
                let mut k = 1.0;
                if let Some((a, b)) = near {
                    k *= if b > a { smoothstep((dist - a) / (b - a)) } else if dist < *b { 0.0 } else { 1.0 };
                }
                if let Some((a, b)) = far {
                    k *= if b > a { 1.0 - smoothstep((dist - a) / (b - a)) } else if dist > *a { 0.0 } else { 1.0 };
                }
                k
            }
            LightFilter::Blocker { shape, to_local, density, roundness, width_edge, height_edge, ramp, ramp_axis } => {
                let q = to_local.transform_point3(p);
                let local = match shape {
                    BlockerShape::Plane => {
                        let d = to_local.transform_vector3(wi);
                        if d.z.abs() < 1e-12 {
                            return 1.0;
                        }
                        // The parameter along wi, a unit vector, is the distance in the world: the plane counts only
                        // between the point and the light.
                        let t = -q.z / d.z;
                        if t <= 0.0 || t > dist {
                            return 1.0;
                        }
                        q + d * t
                    }
                    _ => q,
                };
                let mut mask = match shape {
                    BlockerShape::Box => {
                        if local.z.abs() > 0.5 {
                            0.0
                        } else {
                            Self::rect_mask(local.x, local.y, *roundness, *width_edge, *height_edge)
                        }
                    }
                    BlockerShape::Plane => Self::rect_mask(local.x, local.y, *roundness, *width_edge, *height_edge),
                    BlockerShape::Sphere => edge_fade(local.length(), *width_edge),
                    BlockerShape::Cylinder => edge_fade(Vec2::new(local.x, local.z).length(), *width_edge) * edge_fade(local.y, *height_edge),
                };
                if mask <= 0.0 {
                    return 1.0;
                }
                if *ramp > 0.0 {
                    let a = local[(*ramp_axis).min(2) as usize];
                    mask *= ((a + 0.5) / ramp).clamp(0.0, 1.0);
                }
                (1.0 - density * mask).max(0.0)
            }
        }
    }

    /// A rectangle one across with its corners rounded by `roundness` (0 square, 1 an ellipse), faded past its
    /// borders by the edges.
    fn rect_mask(x: f32, y: f32, roundness: f32, width_edge: f32, height_edge: f32) -> f32 {
        let r = roundness.clamp(0.0, 1.0) * 0.5;
        let (ax, ay) = (x.abs(), y.abs());
        if r > 0.0 && ax > 0.5 - r && ay > 0.5 - r {
            // In a corner: the distance past the rounded border, spread over the edge that way.
            let (cx, cy) = (ax - (0.5 - r), ay - (0.5 - r));
            let len = (cx * cx + cy * cy).sqrt();
            let out = len - r;
            if out <= 0.0 {
                return 1.0;
            }
            let edge = (width_edge * cx + height_edge * cy) / len.max(1e-12);
            return if edge <= 0.0 { 0.0 } else { 1.0 - smoothstep(out / edge) };
        }
        edge_fade(x, width_edge) * edge_fade(y, height_edge)
    }
}

/// A light portal: a parallelogram the sky's light passes through along `n`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug)]
pub struct PortalQuad {
    pub corner: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    /// The way light goes through, unit length.
    pub n: Vec3,
}

/// The light portals of a dome, as the reference's renderer uses them (measured): with `mode` 1, interior
/// only, the dome lights a surface only through portals, along their direction, and the camera still sees it; with 2,
/// interior and exterior, it lights as with no portals, the portals only help find it; with 0 or no portals they are
/// not used.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct Portals {
    pub mode: u8,
    pub quads: Vec<PortalQuad>,
    area: f32,
}

impl Portals {
    pub fn new(mode: u8, quads: Vec<PortalQuad>) -> Portals {
        let area = quads.iter().map(|q| q.u.cross(q.v).length()).sum();
        Portals { mode, quads, area }
    }

    /// In use: a mode on and a portal with an area.
    pub fn active(&self) -> bool {
        self.mode > 0 && self.area > 0.0
    }

    /// Light from direction `wi` at `p` is kept out: interior only, and not through a portal.
    pub fn blocks(&self, p: Vec3, wi: Vec3) -> bool {
        self.active() && self.mode == 1 && self.pdf(p, wi) <= 0.0
    }

    /// A direction from `p` through a point of a portal, chosen by area. None when that portal lets no light to `p`.
    pub fn sample(&self, p: Vec3, u: Vec2) -> Option<Vec3> {
        let mut pick = u.x * self.area;
        let mut ux = 0.0;
        let mut chosen = None;
        for q in &self.quads {
            let a = q.u.cross(q.v).length();
            if pick < a || chosen.is_none() {
                chosen = Some(q);
                ux = (pick / a.max(1e-30)).clamp(0.0, 1.0);
                if pick < a {
                    break;
                }
            }
            pick -= a;
        }
        let q = chosen?;
        let to = q.corner + q.u * ux + q.v * u.y - p;
        let wi = to.normalize_or_zero();
        (wi.dot(q.n) < 0.0).then_some(wi)
    }

    /// The density, over solid angle at `p`, of `sample` choosing `wi`: every portal the ray crosses against its
    /// direction counts.
    pub fn pdf(&self, p: Vec3, wi: Vec3) -> f32 {
        if self.area <= 0.0 {
            return 0.0;
        }
        let mut s = 0.0;
        for q in &self.quads {
            let c = wi.dot(q.n);
            if c >= -1e-6 {
                continue;
            }
            let nn = q.u.cross(q.v);
            let denom = wi.dot(nn);
            if denom.abs() < 1e-20 {
                continue;
            }
            let t = (q.corner - p).dot(nn) / denom;
            if t <= 1e-6 {
                continue;
            }
            let h = p + wi * t - q.corner;
            let (uu, uv, vv) = (q.u.dot(q.u), q.u.dot(q.v), q.v.dot(q.v));
            let det = uu * vv - uv * uv;
            if det.abs() < 1e-20 {
                continue;
            }
            let a = (h.dot(q.u) * vv - h.dot(q.v) * uv) / det;
            let b = (h.dot(q.v) * uu - h.dot(q.u) * uv) / det;
            if (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) {
                s += t * t / (-c) / self.area;
            }
        }
        s
    }
}

impl Light {
    pub fn new(name: &str, shape: Shape, color: Vec3) -> Light {
        let camera = if matches!(shape, Shape::Dome { .. }) { 1.0 } else { 0.0 };
        Light { name: name.into(), shape, color, samples: 1, cast_shadows: true, cast_volumetric_shadows: true, volume_samples: 2, shadow_color: Vec3::ZERO, shadow_density: 1.0, diffuse: 1.0, specular: 1.0, sss: 1.0, transmission: 1.0, volume: 1.0, max_bounces: 999, group: 0, camera, ies: None, decay: 2.0, portals: None, filters: Vec::new() }
    }

    /// What the light's filters let through to `p` from `wi`, the light `dist` away.
    pub fn filtered(&self, p: Vec3, wi: Vec3, dist: f32) -> Vec3 {
        self.filters.iter().fold(Vec3::ONE, |k, f| k * f.tint(p, wi, dist))
    }

    fn filter_sample(&self, p: Vec3, ls: Option<LightSample>) -> Option<LightSample> {
        let mut ls = ls?;
        if !self.filters.is_empty() {
            ls.le *= self.filtered(p, ls.wi, ls.dist);
        }
        Some(ls)
    }

    /// Samples a direction from point p (normal n, for lights from all around) towards the light, through its
    /// filters.
    pub fn sample(&self, p: Vec3, n: Vec3, u: Vec2) -> Option<LightSample> {
        self.filter_sample(p, self.sample_unfiltered(p, n, u))
    }

    /// A mesh light's sample, through its filters.
    pub fn sample_mesh(&self, geo: &crate::geom::Geometry, p: Vec3, time: f32, u: Vec2, u2: f32) -> Option<LightSample> {
        self.filter_sample(p, self.sample_mesh_unfiltered(geo, p, time, u, u2))
    }

    /// Where a ray meets this light, through its filters: distance, radiance and sampling density.
    pub fn intersect(&self, ray: &Ray, tmax: f32) -> Option<(f32, Vec3, f32)> {
        let (t, le, pdf) = self.intersect_unfiltered(ray, tmax)?;
        let k = if self.filters.is_empty() { Vec3::ONE } else { self.filtered(ray.o, ray.d, t) };
        Some((t, le * k, pdf))
    }

    /// The dome's radiance and density in `d` from `o`; the camera sees it unfiltered.
    pub fn dome_eval(&self, o: Vec3, d: Vec3, n: Vec3, camera: bool) -> Option<(Vec3, f32)> {
        let (le, pdf) = self.dome_eval_unfiltered(o, d, n, camera)?;
        let k = if camera || self.filters.is_empty() { Vec3::ONE } else { self.filtered(o, d, f32::INFINITY) };
        Some((le * k, pdf))
    }

    pub fn is_delta(&self) -> bool {
        match &self.shape {
            Shape::Point { radius, .. } | Shape::Spot { radius, .. } => *radius <= 0.0,
            Shape::Distant { cos_half, .. } => *cos_half >= 1.0,
            Shape::Volume { ambient, .. } => !ambient,
            _ => false,
        }
    }

    /// Lights with a surface fall off with the square of distance by geometry; another decay rate takes the
    /// difference, so the light falls off by its rate as a point light of the same rate does.
    pub fn surface_decay(&self, d: f32) -> f32 {
        if (self.decay - 2.0).abs() < 1e-6 {
            1.0
        } else {
            d.max(1e-3).powf(2.0 - self.decay)
        }
    }

    pub fn is_dome(&self) -> bool {
        matches!(self.shape, Shape::Dome { .. })
    }

    /// The weight a material lobe category gives this light.
    pub fn weight_for(&self, cat: crate::bsdf::Category) -> f32 {
        use crate::bsdf::Category::*;
        match cat {
            Diffuse | Sheen => self.diffuse,
            Specular | Coat => self.specular,
            Transmission => self.transmission,
            Sss => self.sss,
        }
    }
}

/// A sampled direction towards a light.
#[derive(Clone, Copy, Debug)]
pub struct LightSample {
    pub wi: Vec3,
    pub dist: f32,
    /// Incoming radiance before shadowing; for mesh lights the emission is looked up by the caller.
    pub le: Vec3,
    /// Solid angle density; for delta lights 1 with `delta` set.
    pub pdf: f32,
    pub delta: bool,
    /// Skip the shadow ray.
    pub unshadowed: bool,
    /// A mesh light's point: instance, triangle and barycentrics, for the caller to shade.
    pub mesh: Option<(u32, u32, f32, f32)>,
}

/// How a dome's image wraps the sphere, by the index of the reference's skydome `format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomeFormat {
    MirroredBall,
    Angular,
    LatLong,
}

impl DomeFormat {
    pub fn from_index(i: i64) -> DomeFormat {
        match i {
            0 => DomeFormat::MirroredBall,
            1 => DomeFormat::Angular,
            _ => DomeFormat::LatLong,
        }
    }
}

/// Where in a mirrored-ball or angular image a world direction is, UV with V up. Angular: the centre is straight
/// ahead (-Z), the angle from it growing linearly to the rim, which is straight behind. Mirrored ball: a chrome ball
/// seen from +Z, so the centre is the direction back to the viewer and the rim straight behind the ball.
pub fn probe_uv(format: DomeFormat, d: Vec3) -> Vec2 {
    match format {
        DomeFormat::LatLong => {
            let uv = latlong_uv(d);
            Vec2::new(uv.x, 1.0 - uv.y)
        }
        DomeFormat::Angular => {
            let r = (-d.z).clamp(-1.0, 1.0).acos() / PI;
            let phi = d.y.atan2(d.x);
            Vec2::new(0.5 + 0.5 * r * phi.cos(), 0.5 + 0.5 * r * phi.sin())
        }
        DomeFormat::MirroredBall => {
            // The ball's normal is halfway between the direction seen and the direction to the viewer.
            let h = d + Vec3::Z;
            let n = if h.length_squared() < 1e-8 { Vec3::new(d.x, d.y, 0.0).try_normalize().unwrap_or(Vec3::X) } else { h.normalize() };
            Vec2::new(0.5 + 0.5 * n.x, 0.5 + 0.5 * n.y)
        }
    }
}

/// A mirrored-ball or angular image as a latlong one, so the rest of the dome (lookup, importance sampling) is as it
/// is for a latlong image. A latlong image comes back as it is.
pub fn dome_to_latlong(img: &Arc<Image>, format: DomeFormat) -> Arc<Image> {
    if format == DomeFormat::LatLong {
        return img.clone();
    }
    let h = img.width.max(img.height).clamp(64, 1024);
    Arc::new(img.resampled(2 * h, h, |uv| {
        // The latlong lookup's own direction for this texel (it takes V down).
        probe_uv(format, latlong_dir(Vec2::new(uv.x, 1.0 - uv.y)))
    }))
}


pub fn latlong_uv(d: Vec3) -> Vec2 {
    let u = 0.5 + d.x.atan2(-d.z) / TAU;
    let v = d.y.clamp(-1.0, 1.0).acos() / PI;
    Vec2::new(u.rem_euclid(1.0), v)
}

pub fn latlong_dir(uv: Vec2) -> Vec3 {
    let phi = (uv.x - 0.5) * TAU;
    let th = uv.y * PI;
    Vec3::new(th.sin() * phi.sin(), th.cos(), -th.sin() * phi.cos())
}

/// Dome radiance for a world direction, image looked up at the given width in UV.
pub fn dome_radiance(
    to_local: &Mat4,
    image: &Option<Arc<Image>>,
    physical_sky: &Option<Arc<crate::physical_sky::PhysicalSky>>,
    color: Vec3,
    d: Vec3,
) -> Vec3 {
    let local = to_local.transform_vector3(d).normalize_or_zero();
    if let Some(sky) = physical_sky {
        return sky.radiance(local) * color;
    }
    match image {
        None => color,
        Some(img) => {
            let uv = latlong_uv(local);
            // Image rows go down with v; sample() takes v up.
            img.sample(Vec2::new(uv.x, 1.0 - uv.y), 0.0).truncate() * color
        }
    }
}

/// The distribution of a dome image's light over directions, at a size cheap enough to build.
pub fn dome_distribution(img: &Image) -> Distribution2d {
    let w = img.width.clamp(8, 512) as usize;
    let h = (w / 2).max(4);
    let mut lum = vec![0.0f32; w * h];
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let c = img.sample(Vec2::new(u, 1.0 - v), 1.0 / w as f32).truncate();
            lum[y * w + x] = crate::math::luminance(c).max(0.0);
        }
    }
    // Each cell takes the brightest of its neighbours: radiance is looked up between texels, and a dim cell beside the
    // sun must not be sampled too rarely for the light that spills into it.
    let mut f = vec![0.0; w * h];
    for y in 0..h {
        let s = ((y as f32 + 0.5) / h as f32 * PI).sin();
        for x in 0..w {
            let mut m = 0.0f32;
            for dy in -1i32..=1 {
                let yy = (y as i32 + dy).clamp(0, h as i32 - 1) as usize;
                for dx in -1i32..=1 {
                    let xx = (x as i32 + dx).rem_euclid(w as i32) as usize;
                    m = m.max(lum[yy * w + xx]);
                }
            }
            f[y * w + x] = (m + 1e-4) * s;
        }
    }
    Distribution2d::new(f, w, h)
}

/// Importance distribution for a procedural physical sky. The lat-long grid
/// includes the spherical Jacobian so sampling is proportional to solid angle.
pub fn dome_physical_distribution(sky: &crate::physical_sky::PhysicalSky) -> Distribution2d {
    let w = 256usize;
    let h = 128usize;
    let mut weights = vec![0.0f32; w * h];
    for y in 0..h {
        let v = (y as f32 + 0.5) / h as f32;
        let sin_theta = (v * PI).sin().max(0.0);
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            let radiance = sky.radiance(latlong_dir(Vec2::new(u, v)));
            weights[y * w + x] = crate::math::luminance(radiance).max(0.0) * sin_theta + 1.0e-6 * sin_theta;
        }
    }
    Distribution2d::new(weights, w, h)
}

fn sphere_sample(c: Vec3, r: f32, p: Vec3, u: Vec2) -> Option<(Vec3, f32, f32)> {
    let to = c - p;
    let d2 = to.length_squared();
    if d2 <= r * r {
        return None;
    }
    let d = d2.sqrt();
    let sin2 = r * r / d2;
    let cos_max = (1.0 - sin2).max(0.0).sqrt();
    let f = Frame::from_n(to / d);
    let wi = f.to_world(uniform_cone(u, cos_max));
    // Distance to the sphere's near side along wi.
    let b = wi.dot(to);
    let disc = (b * b - (d2 - r * r)).max(0.0);
    let t = b - disc.sqrt();
    Some((wi, t.max(0.0), 1.0 / (TAU * (1.0 - cos_max)).max(1e-12)))
}

fn sphere_pdf(c: Vec3, r: f32, p: Vec3) -> f32 {
    let d2 = (c - p).length_squared();
    if d2 <= r * r {
        return 0.0;
    }
    let cos_max = (1.0 - r * r / d2).max(0.0).sqrt();
    1.0 / (TAU * (1.0 - cos_max)).max(1e-12)
}

fn ray_sphere(c: Vec3, r: f32, ray: &Ray, tmax: f32) -> Option<f32> {
    let oc = ray.o - c;
    let b = oc.dot(ray.d);
    let cc = oc.length_squared() - r * r;
    let disc = b * b - cc;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let t = if -b - s > 1e-5 { -b - s } else { -b + s };
    (t > 1e-5 && t < tmax).then_some(t)
}

impl Light {
    fn sample_unfiltered(&self, p: Vec3, n: Vec3, u: Vec2) -> Option<LightSample> {
        let none = |wi: Vec3, dist: f32, le: Vec3, pdf: f32, delta: bool| Some(LightSample { wi, dist, le, pdf, delta, unshadowed: false, mesh: None });
        match &self.shape {
            Shape::Point { pos, radius } => {
                if *radius > 0.0 {
                    let (wi, t, pdf) = sphere_sample(*pos, *radius, p, u)?;
                    let le = self.color / (PI * radius * radius) * self.surface_decay(t);
                    return none(wi, t, le, pdf, false);
                }
                let to = *pos - p;
                let d = to.length();
                none(to / d, d, self.color / d.powf(self.decay).max(1e-12), 1.0, true)
            }
            Shape::Spot { pos, radius, frame, cos_outer, cos_inner, dropoff, gate } => {
                // The beam's apex is behind the light where it leaves through a lens with a radius.
                let tan = (1.0 - cos_outer * cos_outer).max(0.0).sqrt() / cos_outer.max(1e-6);
                let back = if gate.lens_radius > 0.0 && *cos_outer > 0.0 && tan > 1e-6 { gate.lens_radius / tan } else { 0.0 };
                let on_disk = if *radius > 0.0 {
                    // A disk facing down the beam.
                    let d = crate::math::concentric_disk(u) * *radius;
                    frame.t * d.x + frame.b * d.y
                } else {
                    Vec3::ZERO
                };
                let to = *pos + on_disk - frame.n * back - p;
                let d = to.length();
                let wi = to / d;
                let c = (-wi).dot(frame.n);
                // The light starts at the lens, not at the apex.
                let dist = if back > 0.0 { d - back / c.max(1e-6) } else { d };
                if dist <= 0.0 || (*radius > 0.0 && c <= 0.0) {
                    return None;
                }
                let (mut le, pdf, delta) = if *radius > 0.0 {
                    let area = PI * radius * radius;
                    (self.color / area * self.surface_decay(d), d * d / (c * area), false)
                } else {
                    (self.color / d.powf(self.decay).max(1e-12), 1.0, true)
                };
                le *= if gate.smooth {
                    let drop = if *dropoff > 0.0 { c.max(0.0).powf(*dropoff) } else { 1.0 };
                    gate.passes(frame.to_local(-wi), *cos_outer, *cos_inner) * drop
                } else {
                    spot_falloff(c, *cos_outer, *cos_inner, *dropoff)
                };
                if let Some(ies) = &self.ies {
                    le *= ies.at(frame.to_local(-wi) * Vec3::new(1.0, 1.0, -1.0));
                }
                if le.max_element() <= 0.0 {
                    return None;
                }
                none(wi, dist, le, pdf, delta)
            }
            Shape::Distant { dir, cos_half } => {
                // A physical sky's sun comes in only through its dome's portals, when the dome takes light only so.
                let blocked = |wi: Vec3| self.portals.as_deref().is_some_and(|pt| pt.blocks(p, wi));
                if *cos_half >= 1.0 {
                    if blocked(*dir) {
                        return None;
                    }
                    return none(*dir, f32::INFINITY, self.color, 1.0, true);
                }
                let f = Frame::from_n(*dir);
                let wi = f.to_world(uniform_cone(u, *cos_half));
                if blocked(wi) {
                    return None;
                }
                let solid = TAU * (1.0 - cos_half);
                // Irradiance from the cone equals the light's intensity, as the reference renderer's distant light.
                none(wi, f32::INFINITY, self.color / solid, 1.0 / solid, false)
            }
            Shape::Quad { corner, u: eu, v: ev, n: ln, two_sided, spread } => {
                let q = *corner + *eu * u.x + *ev * u.y;
                let to = q - p;
                let dist = to.length();
                let wi = to / dist;
                let mut cos_l = (-wi).dot(*ln);
                if *two_sided {
                    cos_l = cos_l.abs();
                }
                if cos_l <= 1e-6 {
                    return None;
                }
                let area = eu.cross(*ev).length();
                let le = self.color * spread_falloff(cos_l, *spread) * self.surface_decay(dist);
                none(wi, dist, le, dist * dist / (cos_l * area), false)
            }
            Shape::Disk { center, frame, radius, two_sided } => {
                let d = crate::math::concentric_disk(u) * *radius;
                let q = *center + frame.t * d.x + frame.b * d.y;
                let to = q - p;
                let dist = to.length();
                let wi = to / dist;
                let mut cos_l = (-wi).dot(frame.n);
                if *two_sided {
                    cos_l = cos_l.abs();
                }
                if cos_l <= 1e-6 {
                    return None;
                }
                let area = PI * radius * radius;
                none(wi, dist, self.color * self.surface_decay(dist), dist * dist / (cos_l * area), false)
            }
            Shape::Cylinder { a, b, radius } => {
                let axis = *b - *a;
                let len = axis.length();
                let f = Frame::from_n(axis / len.max(1e-9));
                let phi = TAU * u.y;
                let nrm = f.t * phi.cos() + f.b * phi.sin();
                let q = *a + axis * u.x + nrm * *radius;
                let to = q - p;
                let dist = to.length();
                let wi = to / dist;
                let cos_l = (-wi).dot(nrm);
                if cos_l <= 1e-6 {
                    return None;
                }
                let area = TAU * radius * len;
                none(wi, dist, self.color * self.surface_decay(dist), dist * dist / (cos_l * area), false)
            }
            Shape::Dome { to_local, image, physical_sky, .. } => {
                // Through the portals only (interior only), or half through them and half as without (interior and
                // exterior); the density is the mixture's.
                let wi = match self.portals.as_deref().filter(|pt| pt.active()) {
                    Some(pt) if pt.mode == 1 => pt.sample(p, u)?,
                    Some(pt) if u.x < 0.5 => pt.sample(p, Vec2::new(u.x * 2.0, u.y))?,
                    Some(_) => self.dome_base_dir(Vec2::new((u.x - 0.5) * 2.0, u.y), n)?,
                    None => self.dome_base_dir(u, n)?,
                };
                let pdf = self.dome_pdf(p, wi, n);
                if pdf <= 0.0 {
                    return None;
                }
                let le = dome_radiance(to_local, image, physical_sky, self.color, wi);
                none(wi, f32::INFINITY, le, pdf, false)
            }
            Shape::Mesh { .. } => None,
            Shape::Ambient { pos, shade } => {
                if u.x < 0.5 {
                    let f = Frame::from_n(n);
                    let d = crate::math::cosine_hemisphere(Vec2::new(u.x * 2.0, u.y));
                    // No ray finds this light, so its own samples are the only ones: full weight, as a delta light's.
                    let s = LightSample { wi: f.to_world(d), dist: f32::INFINITY, le: self.color * (1.0 - shade) / PI, pdf: d.z / PI * 0.5, delta: true, unshadowed: true, mesh: None };
                    return Some(s);
                }
                let to = *pos - p;
                let dist = to.length();
                Some(LightSample { wi: to / dist, dist, le: self.color * *shade * 2.0, pdf: 1.0, delta: true, unshadowed: true, mesh: None })
            }
            Shape::Volume { pos, to_unit, shape, mode, ambient, axis } => {
                let fade = (1.0 - volume_reach(to_unit.transform_point3(p), *shape)).clamp(0.0, 1.0);
                if fade <= 0.0 {
                    return None;
                }
                if *ambient {
                    let f = Frame::from_n(n);
                    let d = crate::math::cosine_hemisphere(u);
                    return Some(LightSample { wi: f.to_world(d), dist: f32::INFINITY, le: self.color * fade / PI, pdf: d.z / PI, delta: true, unshadowed: true, mesh: None });
                }
                let to = *pos - p;
                let d = to.length();
                let toward = if d > 1e-4 { to / d } else { n };
                match mode {
                    1 => Some(LightSample { wi: -toward, dist: f32::INFINITY, le: self.color * fade, pdf: 1.0, delta: true, unshadowed: true, mesh: None }),
                    2 => Some(LightSample { wi: -*axis, dist: f32::INFINITY, le: self.color * fade, pdf: 1.0, delta: true, unshadowed: true, mesh: None }),
                    _ => none(toward, d, self.color * fade, 1.0, true),
                }
            }
        }
    }

    /// A mesh light's sample: a point on one of its triangles. The caller has the geometry.
    fn sample_mesh_unfiltered(&self, geo: &crate::geom::Geometry, p: Vec3, time: f32, u: Vec2, u2: f32) -> Option<LightSample> {
        let Shape::Mesh { inst, tris, cdf, area } = &self.shape else { return None };
        let k = cdf.partition_point(|&c| c <= u2).min(tris.len().saturating_sub(1));
        let prim = *tris.get(k)?;
        let ins = &geo.instances[*inst as usize];
        let mesh = &geo.meshes[ins.mesh as usize];
        let (m, _) = ins.xform_at(time);
        let (a, b, c) = mesh.tri_points(prim, time);
        let (a, b, c) = (m.transform_point3(a), m.transform_point3(b), m.transform_point3(c));
        let (b1, b2) = uniform_triangle(u);
        let q = a * (1.0 - b1 - b2) + b * b1 + c * b2;
        let ng = (b - a).cross(c - a).normalize_or_zero();
        let to = q - p;
        let dist = to.length();
        let wi = to / dist;
        let cos_l = wi.dot(ng).abs();
        if cos_l <= 1e-6 || *area <= 0.0 {
            return None;
        }
        Some(LightSample { wi, dist, le: self.color * self.surface_decay(dist), pdf: dist * dist / (cos_l * area), delta: false, unshadowed: false, mesh: Some((*inst, prim, b1, b2)) })
    }

    /// Density, per solid angle from p, of this light's sampling having picked direction wi that met it at distance t
    /// with surface cosine cos_l (for area and mesh lights).
    pub fn pdf_area(&self, dist: f32, cos_l: f32) -> f32 {
        let area = match &self.shape {
            Shape::Quad { u, v, .. } => u.cross(*v).length(),
            Shape::Disk { radius, .. } => PI * radius * radius,
            Shape::Cylinder { a, b, radius } => TAU * radius * (*b - *a).length(),
            Shape::Mesh { area, .. } => *area,
            Shape::Spot { radius, .. } => PI * radius * radius,
            _ => return 0.0,
        };
        if area <= 0.0 || cos_l <= 0.0 {
            return 0.0;
        }
        dist * dist / (cos_l * area)
    }

    /// Where a ray meets this light's own surface: distance, radiance, and the solid angle density of sampling it.
    /// Mesh lights are part of the geometry and are found there instead.
    fn intersect_unfiltered(&self, ray: &Ray, tmax: f32) -> Option<(f32, Vec3, f32)> {
        match &self.shape {
            // A distant light with an angle is met by rays that escape the scene inside its cone, as the sun is seen.
            Shape::Distant { dir, cos_half } if *cos_half < 1.0 => {
                if tmax.is_finite() || ray.d.dot(*dir) < *cos_half || self.portals.as_deref().is_some_and(|pt| pt.blocks(ray.o, ray.d)) {
                    return None;
                }
                let solid = TAU * (1.0 - cos_half);
                Some((f32::INFINITY, self.color / solid, 1.0 / solid))
            }
            Shape::Point { pos, radius } if *radius > 0.0 => {
                let t = ray_sphere(*pos, *radius, ray, tmax)?;
                Some((t, self.color / (PI * radius * radius) * self.surface_decay(t), sphere_pdf(*pos, *radius, ray.o)))
            }
            Shape::Quad { corner, u, v, n, two_sided, spread } => {
                let denom = ray.d.dot(*n);
                if denom.abs() < 1e-9 {
                    return None;
                }
                let t = (*corner - ray.o).dot(*n) / denom;
                if t <= 1e-5 || t >= tmax {
                    return None;
                }
                let q = ray.at(t) - *corner;
                let (uu, vv) = (u.dot(*u), v.dot(*v));
                let (a, b) = (q.dot(*u) / uu, q.dot(*v) / vv);
                if !(0.0..=1.0).contains(&a) || !(0.0..=1.0).contains(&b) {
                    return None;
                }
                let mut cos_l = -denom;
                if *two_sided {
                    cos_l = cos_l.abs();
                }
                if cos_l <= 0.0 {
                    return None;
                }
                Some((t, self.color * spread_falloff(cos_l, *spread) * self.surface_decay(t), self.pdf_area(t, cos_l)))
            }
            Shape::Disk { center, frame, radius, two_sided } => {
                let denom = ray.d.dot(frame.n);
                if denom.abs() < 1e-9 {
                    return None;
                }
                let t = (*center - ray.o).dot(frame.n) / denom;
                if t <= 1e-5 || t >= tmax || (ray.at(t) - *center).length_squared() > radius * radius {
                    return None;
                }
                let mut cos_l = -denom;
                if *two_sided {
                    cos_l = cos_l.abs();
                }
                if cos_l <= 0.0 {
                    return None;
                }
                Some((t, self.color * self.surface_decay(t), self.pdf_area(t, cos_l)))
            }
            Shape::Cylinder { a, b, radius } => {
                let axis = (*b - *a).normalize();
                let len = (*b - *a).length();
                let oc = ray.o - *a;
                let d = ray.d - axis * ray.d.dot(axis);
                let o = oc - axis * oc.dot(axis);
                let qa = d.dot(d);
                let qb = 2.0 * d.dot(o);
                let qc = o.dot(o) - radius * radius;
                let disc = qb * qb - 4.0 * qa * qc;
                if qa < 1e-12 || disc < 0.0 {
                    return None;
                }
                let s = disc.sqrt();
                for t in [(-qb - s) / (2.0 * qa), (-qb + s) / (2.0 * qa)] {
                    if t <= 1e-5 || t >= tmax {
                        continue;
                    }
                    let h = (ray.at(t) - *a).dot(axis);
                    if h < 0.0 || h > len {
                        continue;
                    }
                    let nrm = (ray.at(t) - *a - axis * h).normalize();
                    let cos_l = -ray.d.dot(nrm);
                    if cos_l <= 0.0 {
                        return None;
                    }
                    return Some((t, self.color * self.surface_decay(t), self.pdf_area(t, cos_l)));
                }
                None
            }
            _ => None,
        }
    }

    /// The dome's radiance in a direction `d` seen from `o`, and its sampling density there. With portals for the
    /// interior only, light that does not come through one reaches only the camera.
    fn dome_eval_unfiltered(&self, o: Vec3, d: Vec3, n: Vec3, camera: bool) -> Option<(Vec3, f32)> {
        let Shape::Dome { to_local, image, physical_sky, .. } = &self.shape else { return None };
        if !camera && self.portals.as_deref().is_some_and(|pt| pt.blocks(o, d)) {
            return None;
        }
        let le = dome_radiance(to_local, image, physical_sky, self.color, d);
        Some((le, self.dome_pdf(o, d, n)))
    }

    /// A direction from the dome's own sampling: its image's distribution, or cosine about the normal.
    fn dome_base_dir(&self, u: Vec2, n: Vec3) -> Option<Vec3> {
        let Shape::Dome { to_local, dist, .. } = &self.shape else { return None };
        match dist {
            Some(d) => {
                let (uv, _) = d.sample(u);
                let s = (uv.y * PI).sin();
                if s <= 1e-6 {
                    return None;
                }
                Some(to_local.inverse().transform_vector3(latlong_dir(uv)).normalize())
            }
            None => {
                // Cosine about the normal for a constant dome: less noise than uniform.
                Some(Frame::from_n(n).to_world(crate::math::cosine_hemisphere(u)))
            }
        }
    }

    /// The density of the dome's sampling at `p` choosing `d`, portals included.
    fn dome_pdf(&self, p: Vec3, d: Vec3, n: Vec3) -> f32 {
        match self.portals.as_deref().filter(|pt| pt.active()) {
            Some(pt) if pt.mode == 1 => pt.pdf(p, d),
            Some(pt) => 0.5 * self.dome_base_pdf(d, n) + 0.5 * pt.pdf(p, d),
            None => self.dome_base_pdf(d, n),
        }
    }

    fn dome_base_pdf(&self, d: Vec3, n: Vec3) -> f32 {
        let Shape::Dome { to_local, dist, .. } = &self.shape else { return 0.0 };
        match dist {
            Some(dd) => {
                let uv = latlong_uv(to_local.transform_vector3(d).normalize_or_zero());
                let s = (uv.y * PI).sin();
                if s <= 1e-6 {
                    0.0
                } else {
                    dd.pdf(uv) / (2.0 * PI * PI * s)
                }
            }
            None => d.dot(n).max(0.0) / PI,
        }
    }

    /// Total power, roughly: for choosing lights and for statistics.
    pub fn power(&self) -> f32 {
        crate::math::luminance(self.color)
    }
}

/// A spot's falloff: full inside the inner cone, linear to nothing at the outer, and cos^dropoff.
pub fn spot_falloff(c: f32, cos_outer: f32, cos_inner: f32, dropoff: f32) -> f32 {
    if c <= cos_outer {
        return 0.0;
    }
    // Linear across the penumbra, as the viewport's.
    let mut f = ((c - cos_outer) / (cos_inner - cos_outer).max(1e-5)).clamp(0.0, 1.0);
    if dropoff > 0.0 {
        f *= c.max(0.0).powf(dropoff);
    }
    f
}

/// How far through a volume light's shape a unit space point is: 0 at its middle, 1 at its boundary.
pub fn volume_reach(u: Vec3, shape: i32) -> f32 {
    match shape {
        0 => u.x.abs().max(u.y.abs()).max(u.z.abs()),
        1 => u.length(),
        _ => {
            let radius = if shape == 2 { 1.0 } else { (1.0 - (u.z + 1.0) * 0.5).clamp(0.0, 1.0) };
            (glam::Vec2::new(u.x, u.y).length() / radius.max(0.001)).max(u.z.abs())
        }
    }
}

/// Quad light spread, as the reference's renderer has it: 1 is diffuse, smaller focuses the light along the normal.
fn spread_falloff(cos_l: f32, spread: f32) -> f32 {
    if spread >= 1.0 {
        return 1.0;
    }
    let s = spread.max(1e-3);
    let p = (1.0 / s - 1.0).max(0.0) * 2.0;
    cos_l.powf(p) * (p + 2.0) / 2.0
}

/// A mesh light's triangles by area.
pub fn mesh_light_shape(geo: &crate::geom::Geometry, inst: u32, tris: Option<Vec<u32>>) -> Shape {
    let ins = &geo.instances[inst as usize];
    let mesh = &geo.meshes[ins.mesh as usize];
    let (m, _) = ins.xform_at(0.5);
    let tris = tris.unwrap_or_else(|| (0..mesh.tris.len() as u32).collect());
    let mut cdf = Vec::with_capacity(tris.len());
    let mut total = 0.0;
    for &t in &tris {
        let (a, b, c) = mesh.tri_points(t, 0.5);
        let (a, b, c) = (m.transform_point3(a), m.transform_point3(b), m.transform_point3(c));
        total += 0.5 * (b - a).cross(c - a).length();
        cdf.push(total);
    }
    for c in &mut cdf {
        *c /= total.max(1e-30);
    }
    Shape::Mesh { inst, tris, cdf, area: total }
}

pub fn sample_sphere_dir(u: Vec2) -> Vec3 {
    uniform_sphere(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distribution_follows_function() {
        let d = Distribution2d::new(vec![1.0, 3.0, 0.0, 0.0], 2, 2);
        let mut right = 0;
        let mut rng = crate::math::Pcg::new(3);
        for _ in 0..10000 {
            let (p, pdf) = d.sample(rng.next_2d());
            assert!(p.y < 0.5 && pdf > 0.0);
            if p.x > 0.5 {
                right += 1;
            }
        }
        assert!((right as f32 / 10000.0 - 0.75).abs() < 0.02);
        assert!((d.pdf(Vec2::new(0.75, 0.25)) - 3.0).abs() < 1e-5);
    }

    #[test]
    fn latlong_round_trip() {
        for d in [Vec3::X, -Vec3::Z, Vec3::new(0.3, 0.5, 0.2).normalize()] {
            let back = latlong_dir(latlong_uv(d));
            assert!((back - d).length() < 1e-4, "{d} {back}");
        }
    }

    #[test]
    fn physical_sky_dome_evaluates_procedural_radiance() {
        let sky = Arc::new(crate::physical_sky::PhysicalSky::new(
            crate::physical_sky::PhysicalSkyParams::default(),
        ).unwrap());
        let dome = Light::new(
            "physical",
            Shape::Dome {
                to_local: Mat4::IDENTITY,
                image: None,
                dist: None,
                physical_sky: Some(sky.clone()),
                physical_sky_params: Some(crate::physical_sky::PhysicalSkyParams::default()),
                source: None,
            },
            Vec3::ONE,
        );
        let (radiance, _) = dome.dome_eval(Vec3::ZERO, Vec3::Y, Vec3::Y, false).unwrap();
        assert!(radiance.is_finite());
        assert!(radiance.max_element() > 0.0);
        // Below the horizon the sky goes on as the horizon's, not black.
        let below = dome_radiance(&Mat4::IDENTITY, &None, &Some(sky.clone()), Vec3::ONE, Vec3::NEG_Y);
        assert!(below.is_finite() && below.min_element() > 0.0, "{below}");
        assert_eq!(below, sky.radiance(Vec3::NEG_Y));
    }

    #[test]
    fn physical_sky_survives_scene_serialization_and_prepare() {
        let params = crate::physical_sky::PhysicalSkyParams::default();
        let shape = Shape::Dome {
            to_local: Mat4::IDENTITY,
            image: None,
            dist: None,
            physical_sky: Some(Arc::new(crate::physical_sky::PhysicalSky::new(params).unwrap())),
            physical_sky_params: Some(params),
            source: None,
        };
        let encoded = serde_json::to_vec(&shape).unwrap();
        let decoded: Shape = serde_json::from_slice(&encoded).unwrap();
        let mut scene = crate::scene::Scene::new(crate::scene::Options::default());
        scene.lights.push(Light::new("physical", decoded, Vec3::ONE));
        scene.prepare();
        let Shape::Dome { physical_sky: Some(_), dist: Some(_), .. } = &scene.lights[0].shape else {
            panic!("physical sky runtime state and importance distribution were not rebuilt");
        };
    }

    #[test]
    fn physical_sky_distribution_has_nonzero_density() {
        let sky = crate::physical_sky::PhysicalSky::new(
            crate::physical_sky::PhysicalSkyParams::default(),
        ).unwrap();
        let distribution = dome_physical_distribution(&sky);
        let (uv, pdf) = distribution.sample(Vec2::new(0.37, 0.42));
        assert!(uv.x >= 0.0 && uv.x <= 1.0);
        assert!(uv.y >= 0.0 && uv.y <= 1.0);
        assert!(pdf.is_finite() && pdf > 0.0);
    }

    #[test]
    fn sphere_light_irradiance_matches_point() {
        // A sphere light of intensity I gives I / d^2 at distance d, the same as a point light.
        let l = Light::new("s", Shape::Point { pos: Vec3::new(0.0, 0.0, 10.0), radius: 1.0 }, Vec3::ONE * 100.0);
        let mut rng = crate::math::Pcg::new(9);
        let n = 20000;
        let mut e = 0.0;
        for _ in 0..n {
            if let Some(s) = l.sample(Vec3::ZERO, Vec3::Z, rng.next_2d()) {
                e += s.le.x * s.wi.z / s.pdf;
            }
        }
        let e = e / n as f32;
        assert!((e - 1.0).abs() < 0.01, "{e}");
    }

    #[test]
    fn ies_reads() {
        let text = "IESNA:LM-63-2002\nTILT=NONE\n1 1000 1 3 1 1 2 0 0 0\n1 1 100\n0 45 90\n0\n100 50 0\n";
        let ies = Ies::parse(text).unwrap();
        assert!((ies.at(Vec3::new(0.0, 0.0, -1.0)) - 1.0).abs() < 1e-4);
        assert!((ies.at(Vec3::new(1.0, 0.0, 0.0)) - 0.0).abs() < 1e-4);
    }
}

#[cfg(test)]
mod dome_format_tests {
    use super::*;

    #[test]
    fn probe_centres_face_where_the_formats_say() {
        let c = Vec2::splat(0.5);
        assert!((probe_uv(DomeFormat::Angular, -Vec3::Z) - c).length() < 1e-5);
        assert!((probe_uv(DomeFormat::MirroredBall, Vec3::Z) - c).length() < 1e-5);
        let up = probe_uv(DomeFormat::Angular, Vec3::Y);
        assert!((up - Vec2::new(0.5, 0.75)).length() < 1e-4, "{up:?}");
        let rim = probe_uv(DomeFormat::MirroredBall, -Vec3::Z);
        assert!(((rim - c).length() - 0.5).abs() < 1e-4, "{rim:?}");
    }
}

#[cfg(test)]
mod portal_tests {
    use super::*;

    /// A square window two across, centred on the origin in the XY plane, light going through along +Z.
    fn window(mode: u8) -> Portals {
        Portals::new(mode, vec![PortalQuad { corner: Vec3::new(-1.0, -1.0, 0.0), u: Vec3::X * 2.0, v: Vec3::Y * 2.0, n: Vec3::Z }])
    }

    #[test]
    fn sampling_and_density_agree_on_the_windows_solid_angle() {
        // One unit in front of the window on its axis it covers 4 asin(4 / 8) = 2 pi / 3 steradians.
        let pt = window(1);
        let p = Vec3::new(0.0, 0.0, 1.0);
        let n = 20000;
        let mut sum = 0.0f64;
        for k in 0..n {
            let u = Vec2::new(((k as f32 + 0.5) / n as f32).fract(), ((k as f32 * 0.618_034) + 0.5).fract());
            let wi = pt.sample(p, u).expect("seen from inside");
            sum += 1.0 / pt.pdf(p, wi) as f64;
        }
        let omega = sum / n as f64;
        assert!((omega - std::f64::consts::TAU / 3.0).abs() < 0.01, "{omega}");
    }

    #[test]
    fn interior_only_lets_the_sky_in_through_the_window_and_nowhere_else() {
        let pt = window(1);
        let inside = Vec3::new(0.2, -0.3, 2.0);
        assert!(!pt.blocks(inside, -Vec3::Z), "out through the window");
        assert!(pt.blocks(inside, Vec3::Z), "away from it");
        assert!(pt.blocks(inside, (Vec3::new(5.0, 0.0, 0.0) - inside).normalize()), "beside it");
        // From the other side light would go against the portal's direction: kept out.
        assert!(pt.blocks(Vec3::new(0.0, 0.0, -2.0), Vec3::Z));
        // Interior and exterior blocks nothing; off is not in use.
        assert!(!window(2).blocks(inside, Vec3::Z));
        assert!(!window(0).active());
    }

    #[test]
    fn a_dome_with_portals_lights_only_through_them_but_the_camera_sees_it_all() {
        let mut dome = Light::new("dome", Shape::Dome { to_local: Mat4::IDENTITY, image: None, dist: None, physical_sky: None, physical_sky_params: None, source: None }, Vec3::ONE);
        dome.portals = Some(Arc::new(window(1)));
        let inside = Vec3::new(0.0, 0.0, 2.0);
        assert!(dome.dome_eval(inside, Vec3::Y, Vec3::Y, false).is_none(), "the ceiling's way, not lit");
        assert!(dome.dome_eval(inside, Vec3::Y, Vec3::Y, true).is_some(), "but seen");
        let (le, pdf) = dome.dome_eval(inside, -Vec3::Z, -Vec3::Z, false).unwrap();
        assert!(le == Vec3::ONE && pdf > 0.0);
        let s = dome.sample(inside, -Vec3::Z, Vec2::new(0.3, 0.6)).expect("a sample through the window");
        assert!(s.wi.z < 0.0 && (s.pdf - dome.dome_eval(inside, s.wi, -Vec3::Z, false).unwrap().1).abs() < 1e-4);
    }
}

#[cfg(test)]
mod filter_tests {
    use super::*;

    /// The measurements against the reference's renderer: a point light over a matte floor, filtered against unfiltered.
    #[test]
    fn decay_is_a_smoothstep_between_start_and_end() {
        let near = LightFilter::Decay { near: Some((2.0, 6.0)), far: None };
        let far = LightFilter::Decay { near: None, far: Some((4.0, 12.0)) };
        let at = |f: &LightFilter, d: f32| f.factor(Vec3::ZERO, Vec3::Y, d);
        assert_eq!(at(&near, 1.0), 0.0);
        assert!((at(&near, 3.329) - 0.2621).abs() < 0.01, "{}", at(&near, 3.329));
        assert!((at(&near, 4.628) - 0.7321).abs() < 0.01);
        assert_eq!(at(&near, 7.0), 1.0);
        assert!((at(&far, 7.280) - 0.6287).abs() < 0.01);
        assert!((at(&far, 9.959) - 0.1579).abs() < 0.01);
        assert_eq!(at(&far, 13.0), 0.0);
        assert_eq!(at(&far, f32::INFINITY), 1.0, "a light with no distance is not decayed");
    }

    fn blocker(shape: BlockerShape, m: Mat4) -> LightFilter {
        LightFilter::Blocker { shape, to_local: m.inverse(), density: 1.0, roundness: 0.0, width_edge: 0.0, height_edge: 0.0, ramp: 0.0, ramp_axis: 0 }
    }

    #[test]
    fn a_box_darkens_points_inside_it_and_a_plane_the_light_crossing_it() {
        // A box 4 x 2 x 4 round the origin: the floor inside is dark, a ray to the light through a box elsewhere is not.
        let b = blocker(BlockerShape::Box, Mat4::from_scale(Vec3::new(4.0, 2.0, 4.0)));
        assert_eq!(b.factor(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, 10.0), 0.0);
        assert_eq!(b.factor(Vec3::new(3.0, 0.0, 0.0), Vec3::Y, 10.0), 1.0);
        assert_eq!(b.factor(Vec3::new(0.0, -5.0, 0.0), Vec3::Y, 10.0), 1.0);
        // A plane 4 across at height 5, facing up: light from above it is blocked, from below it is not.
        let p = blocker(BlockerShape::Plane, Mat4::from_translation(Vec3::new(0.0, 5.0, 0.0)) * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2) * Mat4::from_scale(Vec3::splat(4.0)));
        assert_eq!(p.factor(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, 10.0), 0.0);
        assert_eq!(p.factor(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, 3.0), 1.0, "the light is under the plane");
        assert_eq!(p.factor(Vec3::new(3.0, 0.0, 0.0), Vec3::Y, 10.0), 1.0);
    }

    #[test]
    fn edges_fade_out_past_the_border_and_the_ramp_rises_along_its_axis() {
        let mk = |width_edge: f32, ramp: f32, density: f32| LightFilter::Blocker {
            shape: BlockerShape::Box,
            to_local: Mat4::IDENTITY,
            density,
            roundness: 0.0,
            width_edge,
            height_edge: 0.0,
            ramp,
            ramp_axis: 0,
        };
        let at = |f: &LightFilter, x: f32| f.factor(Vec3::new(x, 0.0, 0.0), Vec3::Y, 10.0);
        // Measured: width edge 0.5, 0.74 across from the centre, lets through 0.474.
        assert!((at(&mk(0.5, 0.0, 1.0), 0.74) - 0.474).abs() < 0.01);
        assert_eq!(at(&mk(0.5, 0.0, 1.0), 1.0), 1.0);
        // Ramp 0.25: 0.368 of the way blocked at -0.407; ramp 1 halfway at the centre; density halves what is blocked.
        assert!((at(&mk(0.0, 0.25, 1.0), -0.407) - 0.628).abs() < 0.01);
        assert!((at(&mk(0.0, 1.0, 1.0), 0.0) - 0.5).abs() < 1e-5);
        assert!((at(&mk(0.0, 0.0, 0.5), 0.0) - 0.5).abs() < 1e-5);
    }

    /// The spot of those measurements: 10 above the floor pointing down, its +Y towards -Z, a 60 degree cone.
    fn down_cone() -> ConeFrame {
        ConeFrame { right: Vec3::X, up: -Vec3::Z, fwd: -Vec3::Y, tan_half: 30f32.to_radians().tan() }
    }

    /// wi from the floor point (x, 0, z) to the light at (0, 10, 0).
    fn to_light(x: f32, z: f32) -> Vec3 {
        (Vec3::new(0.0, 10.0, 0.0) - Vec3::new(x, 0.0, z)).normalize()
    }

    #[test]
    fn the_cone_frame_runs_s_along_x_and_t_down_the_lights_up() {
        let f = down_cone();
        let edge = 10.0 * 30f32.to_radians().tan();
        let st = f.st(to_light(edge, 0.0)).unwrap();
        assert!((st.x - 1.0).abs() < 1e-4 && (st.y - 0.5).abs() < 1e-4, "{st}");
        // The light's +Y is the world's -Z: the slide's top.
        let st = f.st(to_light(0.0, -edge * 0.5)).unwrap();
        assert!((st.y - 0.25).abs() < 1e-4, "{st}");
    }

    #[test]
    fn barn_doors_cut_along_their_lines_and_fade_over_their_edges() {
        let edge = 10.0 * 30f32.to_radians().tan();
        let at = |b: &Barndoor, s: f32, t: f32| b.factor(to_light((s - 0.5) * 2.0 * edge, (t - 0.5) * 2.0 * edge));
        let open = Barndoor { frame: down_cone(), top: (0.0, 0.0, 0.0), right: (1.0, 1.0, 0.0), bottom: (1.0, 1.0, 0.0), left: (0.0, 0.0, 0.0) };
        assert_eq!(at(&open, 0.5, 0.5), 1.0);
        // Measured: top from 0.1 to 0.5 cuts at t 0.3 halfway across.
        let slant = Barndoor { top: (0.1, 0.5, 0.0), ..open };
        assert_eq!(at(&slant, 0.5, 0.29), 0.0);
        assert_eq!(at(&slant, 0.5, 0.31), 1.0);
        // An edge of 0.5 on a top flap at 0.3: half the light at t 0.05.
        let soft = Barndoor { top: (0.3, 0.3, 0.5), ..open };
        assert!((at(&soft, 0.5, 0.05) - 0.5).abs() < 0.01);
        let right = Barndoor { right: (0.7, 0.7, 0.0), ..open };
        assert_eq!(at(&right, 0.72, 0.5), 0.0);
        assert_eq!(at(&right, 0.68, 0.5), 1.0);
    }

    #[test]
    fn a_gobos_colour_goes_on_by_its_mode() {
        let gobo = |mode: u8, density: f32| Gobo {
            frame: down_cone(),
            color: Vec3::new(0.5, 0.25, 1.0),
            source: None,
            image: None,
            default_color: Vec3::splat(0.5),
            rotate: 0.0,
            offset: Vec2::ZERO,
            scale: Vec2::ONE,
            density,
            mode,
            wrap: [2, 2],
        };
        let wi = to_light(0.0, 0.0);
        // The measured numbers at the cone's centre, over the light without the filter.
        for (mode, d, want) in [
            (0, 0.0, Vec3::new(0.5, 0.25, 1.0)),
            (0, 0.5, Vec3::new(0.25, 0.125, 0.5)),
            (2, 0.5, Vec3::new(1.25, 1.125, 1.5)),
            (3, 0.0, Vec3::new(0.5, 0.75, 0.0)),
            (4, 0.0, Vec3::ONE),
            (4, 0.5, Vec3::new(0.75, 0.625, 1.0)),
        ] {
            assert!(gobo(mode, d).tint(wi).abs_diff_eq(want, 1e-5), "mode {mode} density {d}: {}", gobo(mode, d).tint(wi));
        }
    }

    /// Against the reference's renderer: beams of 40 degrees with 10 of penumbra on a wall, by where the direction
    /// meets it.
    #[test]
    fn a_spots_opening_is_the_references() {
        let cos = |d: f32| d.to_radians().cos();
        let pass = |aspect, roundness, x: f32, y: f32| super::SpotGate { aspect, roundness, lens_radius: 0.0, smooth: true }.passes(Vec3::new(x, y, 1.0).normalize(), cos(20.0), cos(10.0));
        let across = |deg: f32| deg.to_radians().tan();
        for (deg, round, square) in [(12.401, 0.8541, 0.8627), (14.905, 0.5139, 0.5313), (17.352, 0.1733, 0.1846), (19.735, 0.0024, 0.0026)] {
            for (r, want) in [(1.0, round), (0.0, square), (0.5, square)] {
                let got = pass(1.0, r, across(deg), 0.0);
                assert!((got - want).abs() < 2e-3, "{deg} degrees, roundness {r}: {got}, not {want}");
            }
        }
        // Half as high as wide, and the same beam by the inverse.
        assert_eq!(pass(0.5, 1.0, 0.0, across(20.0) * 0.51), 0.0);
        assert!(pass(0.5, 1.0, 0.0, across(20.0) * 0.4) > 0.0);
        assert_eq!(pass(2.0, 1.0, 0.1, 0.1), pass(0.5, 1.0, 0.1, 0.1));
        // A square beam reaches into its corners, nothing passes a closed one.
        assert!(pass(1.0, 0.0, 0.3, 0.3) > 0.0 && pass(1.0, 1.0, 0.3, 0.3) == 0.0);
        assert_eq!(pass(0.0, 1.0, 0.0, 0.0), 0.0);
        // A lens half a unit wide: the light as if from 1.374 behind it.
        let mut l = Light::new("l", Shape::Spot { pos: Vec3::new(0.0, 0.0, 5.0), radius: 0.0, frame: crate::math::Frame::from_n(-Vec3::Z), cos_outer: cos(20.0), cos_inner: cos(20.0), dropoff: 0.0, gate: super::SpotGate { lens_radius: 0.5, smooth: true, ..Default::default() } }, Vec3::splat(100.0));
        let ls = l.sample(Vec3::ZERO, Vec3::Z, glam::Vec2::ZERO).unwrap();
        assert!((ls.le.x / std::f32::consts::PI - 0.7833).abs() < 2e-3, "{}", ls.le.x);
        assert!((ls.dist - 5.0).abs() < 1e-3, "shadowed from the lens, not from behind it");
        l.decay = 0.0;
        assert_eq!(l.sample(Vec3::new(0.0, 0.0, 5.5), Vec3::Z, glam::Vec2::ZERO).map(|l| l.le), None, "nothing behind the lens");
    }
}
