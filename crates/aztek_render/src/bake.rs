//! Render to texture: rasterize an object's triangles in UV space and shade each texel with the renderer's own
//! materials and path tracer. RTT-1 writes beauty only; AOVs, attributes and commands come later.

use std::collections::HashSet;
use std::path::PathBuf;

use glam::{Vec3, Vec4};

use crate::first_hit::{SampleOut, Transparency};
use crate::integrator::Tracer;
use crate::math::Sampler;
use crate::scene::Scene;

/// A pass in a bake. Beauty is always present and is the only pass RTT-1 implements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BakePass {
    /// The shaded surface. Always first and always present.
    Beauty,
}

impl BakePass {
    pub fn name(self) -> &'static str {
        match self {
            BakePass::Beauty => "beauty",
        }
    }
    pub fn value_kind(self) -> &'static str {
        match self {
            BakePass::Beauty => "beauty",
        }
    }
    pub fn color_space(self) -> &'static str {
        match self {
            BakePass::Beauty => "linear",
        }
    }
    pub fn channels(self) -> &'static [&'static str] {
        match self {
            BakePass::Beauty => &["R", "G", "B", "A"],
        }
    }
}

/// The view a texel is shaded from. Beauty uses the shading normal at the texel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakeView {
    Normal,
}

/// One object in the bake. The row already carries the UV set that later issues will select.
#[derive(Clone, Debug)]
pub struct BakeObject {
    /// Instance index in the prepared scene.
    pub instance: u32,
    /// The UV set selected for this row. RTT-1 uses the mesh's only set.
    pub uv_set: String,
    /// The same set by index. RTT-1 uses 0.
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
    /// The requested passes. Beauty is always included.
    pub passes: Vec<BakePass>,
    pub view: BakeView,
    /// RGBA written where no triangle covers a texel.
    pub background: Vec4,
    pub output_folder: PathBuf,
    /// File name prefix; empty writes `beauty.exr`.
    pub name: String,
    /// Sampler seed. The same seed and request produce the same values.
    pub seed: u32,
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
            passes: vec![BakePass::Beauty],
            view: BakeView::Normal,
            background: Vec4::ZERO,
            output_folder: output_folder.into(),
            name: String::new(),
            seed: 0,
        }
    }
}

/// One object's pixels after rasterization and seam fill, top row first.
#[derive(Clone, Debug)]
pub struct BakedObject {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Vec4>,
    pub warnings: Vec<String>,
}

/// What a bake wrote.
#[derive(Clone, Debug, Default)]
pub struct BakeResult {
    pub files: Vec<PathBuf>,
    pub manifests: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

/// Rasterize one object's UV space. `scene` must have been prepared.
pub fn bake_object(scene: &Scene, request: &BakeRequest, object: &BakeObject) -> Result<BakedObject, String> {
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
        return Err(format!("{} is a curve object; RTT-1 bakes triangle meshes only", instance.name));
    }
    if mesh.uvs.is_empty() {
        return Err(format!("{} has no UVs", instance.name));
    }
    if !request.passes.is_empty() && !request.passes.contains(&BakePass::Beauty) {
        return Err("beauty is always required".into());
    }
    let _ = request.view;

    let n = (width * height) as usize;
    let mut sum = vec![Vec3::ZERO; n];
    let mut alpha = vec![0.0f32; n];
    let mut covered = vec![0u32; n];
    let mut shaded = vec![0u32; n];
    // One primitive per texel, to notice overlapping UV islands rather than silently keeping the last triangle.
    let mut owner = vec![u32::MAX; n];
    let mut overlap = vec![false; n];
    let mut warnings = Vec::new();

    if !object.uv_set.is_empty() || object.uv_set_index != 0 {
        warnings.push(format!(
            "{}: named UV sets are not implemented in RTT-1; using the mesh's only set",
            instance.name
        ));
    }

    let tracer = Tracer::new(scene);
    let time = 0.5f32;
    let footprint = 1.0 / width.max(height) as f32;
    let inv = 1.0 / (aa * aa) as f32;

    for prim in 0..mesh.tris.len() as u32 {
        let tri = mesh.tris[prim as usize];
        let uvs = [mesh.uvs[tri[0] as usize], mesh.uvs[tri[1] as usize], mesh.uvs[tri[2] as usize]];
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
        let y0 = ((1.0 - max_v) * height as f32).floor().max(0.0) as u32;
        let y1 = (((1.0 - min_v) * height as f32).ceil() as i64 - 1).clamp(0, height as i64 - 1) as u32;
        if x1 < x0 || y1 < y0 {
            continue;
        }
        for y in y0..=y1 {
            for x in x0..=x1 {
                let at = (y * width + x) as usize;
                for sy in 0..aa {
                    for sx in 0..aa {
                        let u = (x as f32 + (sx as f32 + 0.5) / aa as f32) / width as f32;
                        let v = 1.0 - (y as f32 + (sy as f32 + 0.5) / aa as f32) / height as f32;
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
                        let sp = scene.geo.surface_at(object.instance, prim, b1, b2, time);
                        let wo = if sp.n.length_squared() > 1e-20 { sp.n.normalize() } else { Vec3::Z };
                        for s in 0..samples {
                            let index = (((sy * aa + sx) as u32) * samples + s) as u32;
                            let mut sampler = Sampler::new(x, y, index, request.seed);
                            let mut out = SampleOut::default();
                            tracer.shade_surface(
                                &sp,
                                wo,
                                sp.p,
                                time,
                                footprint,
                                0.0,
                                Vec3::ONE,
                                &mut sampler,
                                &mut out,
                                Transparency::Coverage,
                            );
                            if out.color.is_finite() {
                                sum[at] += out.color;
                            }
                            alpha[at] += out.alpha;
                            shaded[at] += 1;
                        }
                    }
                }
            }
        }
    }

    let overlaps = overlap.iter().filter(|&&x| x).count();
    if overlaps > 0 {
        warnings.push(format!(
            "{}: UV islands overlap on {overlaps} texel{}; the last triangle wins",
            instance.name,
            if overlaps == 1 { "" } else { "s" }
        ));
    }

    let mut pixels = vec![request.background; n];
    let mut is_covered = vec![false; n];
    for i in 0..n {
        if covered[i] == 0 || shaded[i] == 0 {
            continue;
        }
        let mean = sum[i] / shaded[i] as f32;
        let a = (alpha[i] / shaded[i] as f32).clamp(0.0, 1.0) * covered[i] as f32 * inv;
        pixels[i] = mean.extend(a.clamp(0.0, 1.0));
        is_covered[i] = true;
    }

    fill_padding(&mut pixels, &is_covered, width, height, request.padding);

    Ok(BakedObject { width, height, pixels, warnings })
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

/// Run a bake and write one linear EXR per object plus a `bake.json` manifest in each object's folder.
pub fn bake(scene: &Scene, request: &BakeRequest) -> Result<BakeResult, String> {
    let mut result = BakeResult::default();
    let mut used_folders = HashSet::new();
    for object in &request.objects {
        let Some(instance) = scene.geo.instances.get(object.instance as usize) else {
            result.warnings.push(format!("no instance {}", object.instance));
            continue;
        };
        let baked = match bake_object(scene, request, object) {
            Ok(b) => b,
            Err(e) => {
                result.warnings.push(e);
                continue;
            }
        };
        result.warnings.extend(baked.warnings.iter().cloned());
        let base = folder_name(&instance.name, object.instance);
        let mut folder = base.clone();
        let mut k = 1u32;
        while !used_folders.insert(folder.clone()) {
            folder = format!("{base}_{k}");
            k += 1;
        }
        let dir = request.output_folder.join(&folder);
        let file_name = if request.name.is_empty() {
            "beauty.exr".to_string()
        } else {
            format!("{}beauty.exr", request.name)
        };
        let path = dir.join(&file_name);
        crate::output::write_exr(&path, baked.width, baked.height, &[("beauty".to_string(), baked.pixels.clone())], true)?;
        result.files.push(path.clone());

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
            "view": "normal",
            "passes": [{
                "pass": BakePass::Beauty.name(),
                "file": file_name,
                "value_kind": BakePass::Beauty.value_kind(),
                "color_space": BakePass::Beauty.color_space(),
                "channels": BakePass::Beauty.channels(),
                "format": "exr",
                "bit_depth": 16,
            }],
        });
        let manifest_path = dir.join("bake.json");
        if let Some(parent) = manifest_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        result.manifests.push(manifest_path);
    }
    if result.files.is_empty() {
        return Err(format!("nothing to bake: {}", result.warnings.join("; ")));
    }
    Ok(result)
}

fn folder_name(name: &str, instance: u32) -> String {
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
        format!("object_{instance}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::Path;
    use std::sync::Arc;

    use glam::Mat4;

    use crate::geom::{quad, Instance};
    use crate::lights::{Light, Shape};
    use crate::scene::Options;
    use crate::shader::{Input, Material, Standard};

    fn flat(color: Vec3) -> Material {
        Material::Flat { color: Input::Const(color), opacity: Input::c(1.0) }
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

    #[test]
    fn uv_rasterization_covers_the_image() {
        let mesh = quad(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        );
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(mesh));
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
        let mut mesh = quad(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        );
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
        let mesh = quad(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        );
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
        scene.geo.meshes.push(Arc::new(mesh));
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
        scene.lights.push(Light::new(
            "pt",
            Shape::Point { pos: Vec3::new(0.0, 0.0, 2.0), radius: 0.0 },
            Vec3::splat(10.0),
        ));
        scene.prepare();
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
        let mut mesh = quad(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        );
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
    fn exr_round_trip_writes_the_manifest() {
        let mesh = quad(
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        );
        let mut scene = Scene::new(Options::default());
        scene.geo.meshes.push(Arc::new(mesh));
        let m = scene.add_material("flat", flat(Vec3::new(0.3, 0.6, 0.9)));
        scene.geo.instances.push(Instance::new("target", 0, Mat4::IDENTITY, vec![m]));
        scene.prepare();
        let dir = std::env::temp_dir().join(format!("aztek-bake-exr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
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
        let dir2 = std::env::temp_dir().join(format!("aztek-bake-exr2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir2);
        r.output_folder = dir2.clone();
        let result2 = bake(&scene, &r).unwrap();
        assert_eq!(std::fs::read(&result.files[0]).unwrap(), std::fs::read(&result2.files[0]).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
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
}
