//! The camera: the reference's camera model of focal length over a film back in inches, film fit, orthographic width, and a thin
//! lens for depth of field from the f-stop and focus distance.

use glam::{Mat4, Vec2, Vec3};

use crate::geom::lerp_mat;
use crate::math::{concentric_disk, Ray};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FilmFit {
    #[default]
    Fill,
    Horizontal,
    Vertical,
    Overscan,
}

impl FilmFit {
    pub fn from_index(i: i64) -> FilmFit {
        match i {
            1 => FilmFit::Horizontal,
            2 => FilmFit::Vertical,
            3 => FilmFit::Overscan,
            _ => FilmFit::Fill,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Camera {
    pub name: String,
    /// Camera to world, per motion key. The camera looks down its -z.
    pub xforms: Vec<Mat4>,
    pub orthographic: bool,
    pub ortho_width: f32,
    pub focal_mm: f32,
    /// Film back, inches.
    pub h_aperture: f32,
    pub v_aperture: f32,
    pub film_offset: Vec2,
    pub film_fit: FilmFit,
    pub lens_squeeze: f32,
    pub dof: bool,
    pub f_stop: f32,
    pub focus_distance: f32,
    /// Scene units per centimetre: the lens radius is in millimetres.
    pub units_per_cm: f32,
    pub near: f32,
    /// Widens the film back, offsets with it; perspective only.
    #[serde(default = "one")]
    pub camera_scale: f32,
    /// Screen scales: the image narrows by their product.
    #[serde(default = "one")]
    pub pre_scale: f32,
    #[serde(default = "one")]
    pub post_scale: f32,
    /// Moves the image by fractions of its half width, the vertical scaled by the image aspect.
    #[serde(default)]
    pub film_translate: Vec2,
    /// The 2D pan in inches and the zoom, when they render; (0, 0) and 1 otherwise.
    #[serde(default)]
    pub pan: Vec2,
    #[serde(default = "one")]
    pub zoom: f32,
    /// Slides the image along the side it overhangs the film, as a fraction of the overhang, with horizontal or
    /// vertical fit.
    #[serde(default)]
    pub fit_offset: f32,
}

fn one() -> f32 {
    1.0
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            name: "persp".into(),
            xforms: vec![Mat4::IDENTITY],
            orthographic: false,
            ortho_width: 30.0,
            focal_mm: 35.0,
            h_aperture: 1.41732,
            v_aperture: 0.94488,
            film_offset: Vec2::ZERO,
            film_fit: FilmFit::Fill,
            lens_squeeze: 1.0,
            dof: false,
            f_stop: 5.6,
            focus_distance: 5.0,
            units_per_cm: 1.0,
            near: 0.0,
            camera_scale: 1.0,
            pre_scale: 1.0,
            post_scale: 1.0,
            film_translate: Vec2::ZERO,
            pan: Vec2::ZERO,
            zoom: 1.0,
            fit_offset: 0.0,
        }
    }
}

impl Camera {
    pub fn looking(from: Vec3, at: Vec3, focal_mm: f32) -> Camera {
        let view = Mat4::look_at_rh(from, at, Vec3::Y);
        Camera { xforms: vec![view.inverse()], focal_mm, ..Default::default() }
    }

    /// Whether the film's width fits the image's, for an image of the given aspect (width over height).
    fn fits_width(&self, aspect: f32) -> bool {
        let film_aspect = self.h_aperture * self.lens_squeeze / self.v_aperture.max(1e-9);
        match self.film_fit {
            FilmFit::Horizontal => true,
            FilmFit::Vertical => false,
            FilmFit::Fill => film_aspect < aspect,
            FilmFit::Overscan => film_aspect >= aspect,
        }
    }

    /// Half the image's extent on a film of this size (inches) as (x, y).
    fn image_half(&self, film: Vec2, aspect: f32) -> Vec2 {
        if self.fits_width(aspect) {
            Vec2::new(film.x * 0.5, film.x * 0.5 / aspect)
        } else {
            Vec2::new(film.y * 0.5 * aspect, film.y * 0.5)
        }
    }

    /// Half the film's extent at unit distance, as (x, y), for an image of the given aspect (width over height), before
    /// the screen scales, translations and pan.
    pub fn window(&self, aspect: f32) -> Vec2 {
        let film = Vec2::new(self.h_aperture * self.lens_squeeze, self.v_aperture) * self.camera_scale;
        // Inches to millimetres: 25.4.
        self.image_half(film, aspect) * 25.4 / self.focal_mm
    }

    /// The image as the camera frames it, as (half extent, centre): a point s of [-1, 1]^2 across the image is the
    /// direction (centre + s * half, -1) of a perspective camera, or the position centre + s * half of an orthographic
    /// one. Measured against the reference's translation of its cameras.
    pub fn frame(&self, aspect: f32) -> (Vec2, Vec2) {
        let k = self.zoom / (self.pre_scale * self.post_scale).max(1e-9);
        let translate = self.zoom * Vec2::new(self.film_translate.x, self.film_translate.y * aspect) / self.pre_scale.max(1e-9);
        // Offsets and pan in inches, as fractions of the image's half extent on the film before the camera scale; the
        // horizontal film offset is squeezed, the pan is not.
        let plain = self.image_half(Vec2::new(self.h_aperture * self.lens_squeeze, self.v_aperture), aspect).max(Vec2::splat(1e-9));
        let pan = self.pan / plain;
        if self.orthographic {
            let w = self.ortho_width * 0.5;
            let half = if self.fits_width(aspect) { Vec2::new(w, w / aspect) } else { Vec2::new(w * aspect, w) };
            // The reference adds the pan in fractions of the plain film's half width, not scaled by the camera's width.
            return (half * k, half * translate + Vec2::new(pan.x, pan.y / aspect));
        }
        let win = self.window(aspect);
        let mut centre = translate + pan + Vec2::new(self.film_offset.x * self.lens_squeeze, self.film_offset.y) / plain;
        // The image overhanging the film on the side not fitted.
        if matches!(self.film_fit, FilmFit::Horizontal | FilmFit::Vertical) && self.fit_offset != 0.0 {
            let film = Vec2::new(self.h_aperture * self.lens_squeeze, self.v_aperture) * 0.5;
            let image = self.image_half(film * 2.0, aspect);
            if self.film_fit == FilmFit::Vertical {
                let over = 1.0 - film.x / image.x;
                if over > 0.0 {
                    centre.x -= self.fit_offset * over;
                }
            } else {
                let over = 1.0 - film.y / image.y;
                if over > 0.0 {
                    centre.y -= self.fit_offset * over;
                }
            }
        }
        (win * k, win * centre)
    }

    pub fn xform_at(&self, time: f32) -> Mat4 {
        if self.xforms.len() == 1 {
            return self.xforms[0];
        }
        let (a, b, f) = crate::geom::key_span(self.xforms.len(), time);
        lerp_mat(&self.xforms[a], &self.xforms[b], f)
    }

    /// The lens's radius in scene units and the distance in focus, with depth of field on; None for a pinhole.
    /// Orthographic cameras have no depth of field.
    pub fn lens(&self) -> Option<(f32, f32)> {
        if !self.dof || self.orthographic || self.f_stop <= 0.0 || self.focus_distance <= 0.0 {
            return None;
        }
        // Aperture diameter = focal length / f-stop, in mm, into scene units.
        Some((0.5 * self.focal_mm / self.f_stop * 0.1 * self.units_per_cm, self.focus_distance))
    }

    /// A ray through a point of the image in [0,1]^2 from the top left, with a lens sample and a shutter time.
    pub fn ray(&self, ndc: Vec2, aspect: f32, lens: Vec2, time: f32) -> Ray {
        let m = self.xform_at(time);
        let sx = ndc.x * 2.0 - 1.0;
        let sy = 1.0 - ndc.y * 2.0;
        let (half, centre) = self.frame(aspect);
        if self.orthographic {
            let o = Vec3::new(centre.x + sx * half.x, centre.y + sy * half.y, 0.0);
            return Ray::new(m.transform_point3(o), m.transform_vector3(-Vec3::Z).normalize(), time);
        }
        let dir = Vec3::new(centre.x + sx * half.x, centre.y + sy * half.y, -1.0);
        if let Some((radius, focus_distance)) = self.lens() {
            let d = concentric_disk(lens) * radius;
            let focus = dir * focus_distance;
            let o = Vec3::new(d.x, d.y, 0.0);
            let nd = (focus - o).normalize();
            return Ray::new(m.transform_point3(o), m.transform_vector3(nd).normalize(), time);
        }
        let mut r = Ray::new(m.transform_point3(Vec3::ZERO), m.transform_vector3(dir.normalize()).normalize(), time);
        if self.near > 0.0 {
            r.o += r.d * self.near;
        }
        r
    }

    /// Where a world point lands on the image, in [0,1]^2 from the top left; None behind the camera.
    pub fn project(&self, p: Vec3, aspect: f32) -> Option<Vec2> {
        let inv = self.xform_at(0.5).inverse();
        let q = inv.transform_point3(p);
        let (half, centre) = self.frame(aspect);
        if self.orthographic {
            return Some(Vec2::new(((q.x - centre.x) / half.x + 1.0) * 0.5, (1.0 - (q.y - centre.y) / half.y) * 0.5));
        }
        if q.z >= 0.0 {
            return None;
        }
        let x = (q.x / -q.z - centre.x) / half.x;
        let y = (q.y / -q.z - centre.y) / half.y;
        Some(Vec2::new((x + 1.0) * 0.5, (1.0 - y) * 0.5))
    }

    /// The angle one pixel spans at the centre: for texture filtering.
    pub fn pixel_angle(&self, width: u32, aspect: f32) -> f32 {
        if self.orthographic {
            return 0.0;
        }
        2.0 * self.frame(aspect).0.x / width.max(1) as f32
    }

    /// The width of a pixel at distance zero for an orthographic camera.
    pub fn pixel_width(&self, width: u32, aspect: f32) -> f32 {
        if self.orthographic {
            2.0 * self.frame(aspect).0.x / width.max(1) as f32
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_ray_looks_down_minus_z_and_projects_back() {
        let c = Camera::default();
        let r = c.ray(Vec2::splat(0.5), 1.5, Vec2::splat(0.5), 0.0);
        assert!((r.d - -Vec3::Z).length() < 1e-5);
        let r = c.ray(Vec2::new(0.2, 0.7), 1.5, Vec2::splat(0.5), 0.0);
        let p = r.at(10.0);
        let back = c.project(p, 1.5).unwrap();
        assert!((back - Vec2::new(0.2, 0.7)).length() < 1e-4, "{back}");
        // 35 mm on a 1.417 in film back: about 54.4 degrees across.
        let fov = 2.0 * c.window(1.5).x.atan();
        assert!((fov.to_degrees() - 54.43).abs() < 0.1, "{}", fov.to_degrees());
    }

    /// Cameras as the reference hands them to its renderer: (case, camera, image aspect, half extent,
    /// centre), the extents at unit distance for perspective cameras and in scene units for orthographic ones.
    #[test]
    fn frames_as_the_reference_does() {
        let cases: Vec<(&str, Camera, f32, [f32; 2], [f32; 2])> = vec![
        ("base", Camera { film_fit: FilmFit::Horizontal, ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.0, 0.0]),
        ("horiz_tall", Camera { film_fit: FilmFit::Horizontal, ..Default::default() }, 0.5, [0.5142857, 1.028571], [0.0, 0.0]),
        ("vert_wide", Camera { film_fit: FilmFit::Vertical, ..Default::default() }, 1.7777777777777777, [0.6095238, 0.3428571], [0.0, 0.0]),
        ("overscan_wide", Camera { film_fit: FilmFit::Overscan, ..Default::default() }, 1.7777777777777777, [0.6095238, 0.3428571], [0.0, 0.0]),
        ("overscan_tall", Camera { film_fit: FilmFit::Overscan, ..Default::default() }, 0.5, [0.5142857, 1.028571], [0.0, 0.0]),
        ("fill_wide", Camera { film_fit: FilmFit::Fill, ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.0, 0.0]),
        ("fill_tall", Camera { film_fit: FilmFit::Fill, ..Default::default() }, 0.5, [0.1714286, 0.3428572], [0.0, 0.0]),
        ("focal85", Camera { film_fit: FilmFit::Horizontal, focal_mm: 85.0, ..Default::default() }, 1.7777777777777777, [0.2117647, 0.1191176], [0.0, 0.0]),
        ("aperture", Camera { film_fit: FilmFit::Horizontal, h_aperture: 1.0, v_aperture: 0.8, ..Default::default() }, 1.7777777777777777, [0.3628579, 0.2041075], [0.0, 0.0]),
        ("squeeze", Camera { film_fit: FilmFit::Horizontal, lens_squeeze: 2.0, ..Default::default() }, 1.7777777777777777, [1.028571, 0.5785715], [0.0, 0.0]),
        ("offset", Camera { film_fit: FilmFit::Horizontal, film_offset: Vec2::new(0.2, -0.1), ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.1451431, -0.07257158]),
        ("camscale", Camera { film_fit: FilmFit::Horizontal, camera_scale: 2.0, ..Default::default() }, 1.7777777777777777, [1.028571, 0.5785715], [0.0, 0.0]),
        ("prescale", Camera { film_fit: FilmFit::Horizontal, pre_scale: 1.5, ..Default::default() }, 1.7777777777777777, [0.3428572, 0.1928572], [0.0, 0.0]),
        ("postscale", Camera { film_fit: FilmFit::Horizontal, post_scale: 1.5, ..Default::default() }, 1.7777777777777777, [0.3428572, 0.1928572], [0.0, 0.0]),
        ("filmtranslate", Camera { film_fit: FilmFit::Horizontal, film_translate: Vec2::new(0.3, 0.2), ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.1542857, 0.1028571]),
        ("pan", Camera { film_fit: FilmFit::Horizontal, pan: Vec2::new(0.2, 0.1), zoom: 0.5, ..Default::default() }, 1.7777777777777777, [0.2571429, 0.1446429], [0.1451432, 0.07257157]),
        ("pan_norender", Camera { film_fit: FilmFit::Horizontal, ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.0, 0.0]),
        ("shake", Camera { film_fit: FilmFit::Horizontal, film_offset: Vec2::new(0.1, 0.05), ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.07257156, 0.03628579]),
        ("fitoffset", Camera { film_fit: FilmFit::Horizontal, fit_offset: 0.3, ..Default::default() }, 1.7777777777777777, [0.5142857, 0.2892857], [0.0, 0.0]),
        ("fitoffset_vert", Camera { film_fit: FilmFit::Vertical, fit_offset: 0.3, ..Default::default() }, 1.7777777777777777, [0.6095238, 0.3428571], [-0.02857143, 0.0]),
        ("pixaspect_vert", Camera { film_fit: FilmFit::Vertical, ..Default::default() }, 3.5555555555555554, [1.219048, 0.3428571], [0.0, 0.0]),
        ("pixaspect_fill", Camera { film_fit: FilmFit::Fill, ..Default::default() }, 0.8888888888888888, [0.3047619, 0.3428571], [0.0, 0.0]),
        ("ortho", Camera { film_fit: FilmFit::Horizontal, ortho_width: 12.0, orthographic: true, ..Default::default() }, 1.7777777777777777, [6.0, 3.375], [0.0, 0.0]),
        ("ortho_vert", Camera { film_fit: FilmFit::Vertical, ortho_width: 12.0, orthographic: true, ..Default::default() }, 1.7777777777777777, [10.66667, 6.0], [0.0, 0.0]),
        ("ortho_fill_tall", Camera { film_fit: FilmFit::Fill, ortho_width: 12.0, orthographic: true, ..Default::default() }, 0.5, [3.0, 6.0], [0.0, 0.0]),
        ("ortho_over_wide", Camera { film_fit: FilmFit::Overscan, ortho_width: 12.0, orthographic: true, ..Default::default() }, 1.7777777777777777, [10.66667, 6.0], [0.0, 0.0]),
        ("ortho_mix", Camera { film_fit: FilmFit::Horizontal, camera_scale: 2.0, pre_scale: 1.5, ortho_width: 12.0, orthographic: true, film_offset: Vec2::new(0.2, 0.0), film_translate: Vec2::new(0.3, 0.0), ..Default::default() }, 1.7777777777777777, [4.0, 2.25], [1.2, 0.0]),
        ("ortho_pan", Camera { film_fit: FilmFit::Horizontal, ortho_width: 12.0, orthographic: true, pan: Vec2::new(0.2, 0.1), zoom: 0.5, ..Default::default() }, 1.7777777777777777, [3.0, 1.6875], [0.2822227, 0.1411114]),
        ("ortho_vert_translate", Camera { film_fit: FilmFit::Vertical, post_scale: 1.25, ortho_width: 12.0, orthographic: true, film_translate: Vec2::new(0.3, 0.2), ..Default::default() }, 1.7777777777777777, [8.533334, 4.8], [3.2, 2.133333]),
        ("camscale_vert", Camera { film_fit: FilmFit::Vertical, camera_scale: 2.0, ..Default::default() }, 1.7777777777777777, [1.219048, 0.6857143], [0.0, 0.0]),
        ("camscale_offset", Camera { film_fit: FilmFit::Horizontal, camera_scale: 2.0, film_offset: Vec2::new(0.2, 0.0), ..Default::default() }, 1.7777777777777777, [1.028571, 0.5785715], [0.2902863, 0.0]),
        ("pre_translate", Camera { film_fit: FilmFit::Horizontal, pre_scale: 1.5, film_translate: Vec2::new(0.3, 0.0), ..Default::default() }, 1.7777777777777777, [0.3428572, 0.1928572], [0.1028571, 0.0]),
        ("post_translate", Camera { film_fit: FilmFit::Horizontal, post_scale: 1.5, film_translate: Vec2::new(0.3, 0.0), ..Default::default() }, 1.7777777777777777, [0.3428571, 0.1928572], [0.1542857, 0.0]),
        ("pan_pre_post", Camera { film_fit: FilmFit::Horizontal, pre_scale: 1.5, post_scale: 1.25, film_offset: Vec2::new(0.1, 0.0), film_translate: Vec2::new(0.3, 0.0), pan: Vec2::new(0.2, 0.0), zoom: 0.5, ..Default::default() }, 1.7777777777777777, [0.1371429, 0.07714286], [0.2691433, 0.0]),
        ("squeeze_offset", Camera { film_fit: FilmFit::Horizontal, lens_squeeze: 2.0, film_offset: Vec2::new(0.2, 0.0), ..Default::default() }, 1.7777777777777777, [1.028571, 0.5785715], [0.2902863, 0.0]),
        ("vert_offset", Camera { film_fit: FilmFit::Vertical, film_offset: Vec2::new(0.2, 0.1), ..Default::default() }, 1.7777777777777777, [0.6095238, 0.3428571], [0.1451431, 0.07257156]),
        ("tall_translate", Camera { film_fit: FilmFit::Horizontal, film_translate: Vec2::new(0.3, 0.2), ..Default::default() }, 0.5, [0.5142857, 1.028571], [0.1542857, 0.1028572]),
        ("fitoffset_horiz_tall", Camera { film_fit: FilmFit::Horizontal, fit_offset: 0.3, ..Default::default() }, 0.5, [0.5142857, 1.028571], [0.0, -0.2057143]),
        ("fitoffset_over", Camera { film_fit: FilmFit::Overscan, fit_offset: 0.3, ..Default::default() }, 1.7777777777777777, [0.6095238, 0.3428571], [0.0, 0.0]),
        ("fitoffset_neg", Camera { film_fit: FilmFit::Vertical, fit_offset: -0.5, ..Default::default() }, 1.7777777777777777, [0.6095238, 0.3428571], [0.04761905, 0.0]),
        ("everything", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, lens_squeeze: 1.3, camera_scale: 1.2, pre_scale: 1.1, post_scale: 0.9, fit_offset: 0.4, film_offset: Vec2::new(-0.13, 0.1), film_translate: Vec2::new(-0.1, 0.15), pan: Vec2::new(0.05, -0.04), zoom: 0.8, ..Default::default() }, 1.7777777777777777, [0.4137374, 0.2327273], [-0.1097789, 0.09243062]),
        ("e_base", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, ..Default::default() }, 1.7777777777777777, [0.4266667, 0.24], [0.0, 0.0]),
        ("e_sq_fo", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, lens_squeeze: 1.3, fit_offset: 0.4, ..Default::default() }, 1.7777777777777777, [0.4266667, 0.24], [0.0, 0.0]),
        ("e_cs_fo", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, camera_scale: 1.2, fit_offset: 0.4, ..Default::default() }, 1.7777777777777777, [0.512, 0.288], [-0.032, 0.0]),
        ("e_sq_off", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, lens_squeeze: 1.3, film_offset: Vec2::new(-0.13, 0.0), ..Default::default() }, 1.7777777777777777, [0.4266667, 0.24], [-0.08585217, 0.0]),
        ("e_cs_off", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, camera_scale: 1.2, film_offset: Vec2::new(-0.13, 0.0), ..Default::default() }, 1.7777777777777777, [0.512, 0.288], [-0.07924817, 0.0]),
        ("e_pan_zoom", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, pan: Vec2::new(0.05, 0.0), zoom: 0.8, ..Default::default() }, 1.7777777777777777, [0.3413333, 0.192], [0.02540005, 0.0]),
        ("e_pan_pre", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, pre_scale: 1.1, post_scale: 0.9, pan: Vec2::new(0.05, 0.0), zoom: 1.0, ..Default::default() }, 1.7777777777777777, [0.4309764, 0.2424242], [0.02540006, 0.0]),
        ("e_off_pre", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, pre_scale: 1.1, post_scale: 0.9, film_offset: Vec2::new(-0.13, 0.0), pan: Vec2::new(0.0, 0.0), zoom: 0.8, ..Default::default() }, 1.7777777777777777, [0.3447812, 0.1939394], [-0.06604013, 0.0]),
        ("e_fo_pre", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, pre_scale: 1.1, post_scale: 0.9, fit_offset: 0.4, pan: Vec2::new(0.0, 0.0), zoom: 0.8, ..Default::default() }, 1.7777777777777777, [0.3447811, 0.1939394], [-0.02666667, 0.0]),
        ("e_fo_tr", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, fit_offset: 0.4, film_translate: Vec2::new(-0.1, 0.0), ..Default::default() }, 1.7777777777777777, [0.4266667, 0.24], [-0.06933334, 0.0]),
        ("e_sq_cs_fo", Camera { film_fit: FilmFit::Vertical, focal_mm: 50.0, lens_squeeze: 1.3, camera_scale: 1.2, fit_offset: 0.4, ..Default::default() }, 1.7777777777777777, [0.512, 0.288], [0.0, 0.0]),
        ];
        for (name, cam, aspect, half, centre) in cases {
            let (h, c) = cam.frame(aspect);
            let tol = 1e-4 * half[0].abs().max(half[1].abs());
            assert!((h.x - half[0]).abs() <= tol && (h.y - half[1]).abs() <= tol, "{name}: half {h} against {half:?}");
            assert!((c.x - centre[0]).abs() <= tol && (c.y - centre[1]).abs() <= tol, "{name}: centre {c} against {centre:?}");
        }
    }

    #[test]
    fn the_framed_image_projects_back() {
        let cam = Camera { film_fit: FilmFit::Vertical, camera_scale: 1.2, lens_squeeze: 1.3, film_offset: Vec2::new(0.1, -0.05), pre_scale: 1.1, film_translate: Vec2::new(0.2, 0.1), pan: Vec2::new(0.05, 0.02), zoom: 0.8, fit_offset: 0.4, ..Default::default() };
        for ortho in [false, true] {
            let c = Camera { orthographic: ortho, ortho_width: 12.0, ..cam.clone() };
            let r = c.ray(Vec2::new(0.3, 0.8), 1.6, Vec2::splat(0.5), 0.0);
            let back = c.project(r.at(7.0), 1.6).unwrap();
            assert!((back - Vec2::new(0.3, 0.8)).length() < 1e-4, "{ortho}: {back}");
        }
    }
}
