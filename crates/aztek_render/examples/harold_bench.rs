//! A reproducible performance harness for Harold, the baseline numbers the optimization work is measured against.
//!
//! It renders a small set of scenes built here (so no scene file or display is needed), reports render time and rays a
//! second, and can write the beauty as EXR so two builds can be compared for pixel differences. Micro probes separate
//! the parts of the cost: ray/hierarchy intersection, the sampler and material resolution.
//!
//! cargo run --release -p aztek_render --example harold_bench -- --scene all --size 640x360 --aa 2 --json
//! cargo run --release -p aztek_render --example harold_bench -- --hss path/scene.hss --size 640x360 --aa 2
//! cargo run --release -p aztek_render --example harold_bench -- --probe all
//! cargo run --release -p aztek_render --example harold_bench -- --scene cornell --out /tmp/ref
//!
//! `tools/harold_bench.sh` wraps the scene runs with a recorded baseline and a comparison.

use std::sync::Arc;
use std::time::{Duration, Instant};

use aztek_render::camera::Camera;
use aztek_render::geom::{quad, sphere, Instance, MeshData};
use aztek_render::lights::{Light, Shape};
use aztek_render::scene::{FilterKind, Options, Scene};
use aztek_render::shader::{Input, Material, Node, Out, Place2d, Standard};
use glam::{Mat4, Vec2, Vec3, Vec4};

struct Args {
    scene: String,
    probe: String,
    width: u32,
    height: u32,
    aa: u32,
    threads: usize,
    repeat: u32,
    out: Option<String>,
    aovs: Vec<String>,
    diffuse_depth: Option<u32>,
    specular_depth: Option<u32>,
    total_depth: Option<u32>,
    ignore_lights: bool,
    ignore_shadows: bool,
    adaptive: bool,
    bucket: u32,
    progressive: bool,
    preview: bool,
    hss: Vec<String>,
    json: bool,
    label: Option<String>,
}

impl Args {
    fn parse() -> Args {
        let mut a = Args {
            scene: "all".into(),
            probe: "none".into(),
            width: 640,
            height: 360,
            aa: 2,
            threads: 0,
            repeat: 3,
            out: None,
            aovs: Vec::new(),
            diffuse_depth: None,
            specular_depth: None,
            total_depth: None,
            ignore_lights: false,
            ignore_shadows: false,
            adaptive: false,
            bucket: 64,
            progressive: false,
            preview: false,
            hss: Vec::new(),
            json: false,
            label: None,
        };

        let v: Vec<String> = std::env::args().skip(1).collect();
        let mut i = 0;
        while i < v.len() {
            let next = |i: usize| v.get(i + 1).cloned().unwrap_or_default();
            match v[i].as_str() {
                "--scene" => {
                    a.scene = next(i);
                    i += 1;
                }
                "--probe" => {
                    a.probe = next(i);
                    i += 1;
                }
                "--size" => {
                    let s = next(i);
                    if let Some((w, h)) = s.split_once('x') {
                        a.width = w.parse().unwrap_or(a.width);
                        a.height = h.parse().unwrap_or(a.height);
                    }
                    i += 1;
                }
                "--aa" => {
                    a.aa = next(i).parse().unwrap_or(a.aa);
                    i += 1;
                }
                "--threads" => {
                    a.threads = next(i).parse().unwrap_or(0);
                    i += 1;
                }
                "--repeat" => {
                    a.repeat = next(i).parse().unwrap_or(1).max(1);
                    i += 1;
                }
                "--out" => {
                    a.out = Some(next(i));
                    i += 1;
                }
                "--aovs" => {
                    a.aovs = next(i)
                        .split(',')
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .collect();
                    i += 1;
                }
                "--diffuse-depth" => {
                    a.diffuse_depth = next(i).parse().ok();
                    i += 1;
                }
                "--specular-depth" => {
                    a.specular_depth = next(i).parse().ok();
                    i += 1;
                }
                "--total-depth" => {
                    a.total_depth = next(i).parse().ok();
                    i += 1;
                }
                "--ignore-lights" => a.ignore_lights = true,
                "--ignore-shadows" => a.ignore_shadows = true,
                "--adaptive" => a.adaptive = true,
                "--bucket" => {
                    a.bucket = next(i).parse().unwrap_or(a.bucket);
                    i += 1;
                }
                "--progressive" => a.progressive = true,
                "--preview" => a.preview = true,
                "--hss" => {
                    a.hss.push(next(i));
                    i += 1;
                }
                "--json" => a.json = true,
                "--label" => {
                    a.label = Some(next(i));
                    i += 1;
                }
                "-h" | "--help" => {
                    println!("harold_bench [--scene cornell|spheres|glass|textured|hair|all] [--hss file.hss] [--probe intersect|camera|sampler|params|shading|simd|all]\n            [--size 640x360] [--aa 2] [--threads 0] [--repeat 3] [--out DIR] [--json] [--label TEXT]\n            [--aovs a,b] [--diffuse-depth N] [--specular-depth N] [--total-depth N]\n            [--ignore-lights] [--ignore-shadows] [--adaptive] [--bucket N] [--progressive] [--preview]");
                    std::process::exit(0);
                }
                other => {
                    eprintln!("unknown argument {other}");
                    std::process::exit(2);
                }
            }
            i += 1;
        }
        a
    }
}

fn opts(a: &Args) -> Options {
    Options {
        width: a.width,
        height: a.height,
        aa_samples: a.aa,
        diffuse_samples: 2,
        specular_samples: 2,
        transmission_samples: 2,
        sss_samples: 2,
        diffuse_depth: a.diffuse_depth.unwrap_or(1),
        specular_depth: a.specular_depth.unwrap_or(1),
        transmission_depth: 8,
        total_depth: a.total_depth.unwrap_or(10),
        filter: FilterKind::Gaussian,
        filter_width: 2.0,
        seed: 7,
        aovs: a.aovs.clone(),
        ignore_lights: a.ignore_lights,
        ignore_shadows: a.ignore_shadows,
        adaptive: a.adaptive,
        bucket_size: a.bucket,
        ..Default::default()
    }
}

fn standard(f: impl FnOnce(&mut Standard)) -> Material {
    let mut m = Standard::default();
    f(&mut m);
    Material::Standard(Box::new(m))
}

fn diffuse(color: Vec3) -> Material {
    standard(|m| {
        m.base = Input::c(1.0);
        m.base_color = Input::Const(color);
        m.specular = Input::c(0.0);
    })
}

fn add_sphere(s: &mut Scene, name: &str, center: Vec3, radius: f32, rings: u32, segs: u32, m: u32) {
    let mesh = s.geo.meshes.len() as u32;
    s.geo
        .meshes
        .push(Arc::new(sphere(center, radius, rings, segs)));
    s.geo
        .instances
        .push(Instance::new(name, mesh, Mat4::IDENTITY, vec![m]));
}

/// The Cornell box: five diffuse walls, one area light, and a glass and a metal sphere inside.
fn cornell(a: &Args) -> Scene {
    let mut s = Scene::new(opts(a));
    s.camera = Camera::looking(Vec3::new(0.0, 1.0, 4.4), Vec3::new(0.0, 1.0, 0.0), 38.0);
    let wall = |s: &mut Scene, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Vec3| {
        let mi = s.geo.meshes.len() as u32;
        s.geo.meshes.push(Arc::new(quad(a, b, c, d)));
        let m = s.add_material("wall", diffuse(col));
        s.geo
            .instances
            .push(Instance::new("wall", mi, Mat4::IDENTITY, vec![m]));
    };
    let white = Vec3::splat(0.73);
    let (l, r, f, b, t) = (-1.0, 1.0, 0.0, -1.0, 2.0);
    wall(
        &mut s,
        Vec3::new(l, f, 1.0),
        Vec3::new(r, f, 1.0),
        Vec3::new(r, f, b),
        Vec3::new(l, f, b),
        white,
    );
    wall(
        &mut s,
        Vec3::new(l, t, b),
        Vec3::new(r, t, b),
        Vec3::new(r, t, 1.0),
        Vec3::new(l, t, 1.0),
        white,
    );
    wall(
        &mut s,
        Vec3::new(l, f, b),
        Vec3::new(r, f, b),
        Vec3::new(r, t, b),
        Vec3::new(l, t, b),
        white,
    );
    wall(
        &mut s,
        Vec3::new(l, f, 1.0),
        Vec3::new(l, f, b),
        Vec3::new(l, t, b),
        Vec3::new(l, t, 1.0),
        Vec3::new(0.63, 0.065, 0.05),
    );
    wall(
        &mut s,
        Vec3::new(r, f, b),
        Vec3::new(r, f, 1.0),
        Vec3::new(r, t, 1.0),
        Vec3::new(r, t, b),
        Vec3::new(0.14, 0.45, 0.091),
    );
    let glass = s.add_material(
        "glass",
        standard(|m| {
            m.base = Input::c(0.0);
            m.transmission = Input::c(1.0);
            m.specular_roughness = Input::c(0.0);
            m.transmission_color = Input::Const(Vec3::new(0.85, 0.95, 0.9));
        }),
    );
    let metal = s.add_material(
        "metal",
        standard(|m| {
            m.base = Input::c(1.0);
            m.metalness = Input::c(1.0);
            m.specular_roughness = Input::c(0.18);
            m.base_color = Input::Const(Vec3::new(0.95, 0.72, 0.3));
        }),
    );
    add_sphere(
        &mut s,
        "glass",
        Vec3::new(-0.36, 0.36, -0.1),
        0.34,
        64,
        128,
        glass,
    );
    add_sphere(
        &mut s,
        "metal",
        Vec3::new(0.38, 0.3, 0.25),
        0.28,
        64,
        128,
        metal,
    );
    let mut lamp = Light::new(
        "lamp",
        Shape::Quad {
            corner: Vec3::new(-0.3, 1.99, -0.3),
            u: Vec3::X * 0.6,
            v: Vec3::Z * 0.6,
            n: -Vec3::Y,
            two_sided: false,
            spread: 1.0,
        },
        Vec3::new(18.0, 13.0, 5.0),
    );
    lamp.samples = 1;
    s.lights.push(lamp);
    s.prepare();
    s
}

/// A row of spheres with the standard surface at different roughness, metalness and coat, under a dome and a quad.
fn spheres(a: &Args) -> Scene {
    let mut s = Scene::new(opts(a));
    s.camera = Camera::looking(Vec3::new(0.0, 2.2, 7.0), Vec3::new(0.0, 0.8, 0.0), 42.0);
    let floor = s.add_material(
        "floor",
        standard(|m| {
            m.base = Input::c(1.0);
            m.base_color = Input::Const(Vec3::splat(0.55));
            m.specular_roughness = Input::c(0.4);
        }),
    );
    s.geo.meshes.push(Arc::new(quad(
        Vec3::new(-8.0, 0.0, -6.0),
        Vec3::new(8.0, 0.0, -6.0),
        Vec3::new(8.0, 0.0, 6.0),
        Vec3::new(-8.0, 0.0, 6.0),
    )));
    s.geo
        .instances
        .push(Instance::new("floor", 0, Mat4::IDENTITY, vec![floor]));
    let colors = [
        Vec3::new(0.8, 0.2, 0.15),
        Vec3::new(0.2, 0.45, 0.8),
        Vec3::new(0.85, 0.7, 0.2),
        Vec3::new(0.3, 0.75, 0.4),
        Vec3::new(0.8, 0.8, 0.8),
    ];
    for (i, c) in colors.iter().enumerate() {
        let k = i as f32 / (colors.len() - 1) as f32;
        let m = s.add_material(
            "ball",
            standard(move |m| {
                m.base = Input::c(1.0);
                m.base_color = Input::Const(*c);
                m.metalness = Input::c(k);
                m.specular_roughness = Input::c(0.05 + 0.8 * k);
                m.coat = Input::c(if i == 2 { 0.5 } else { 0.0 });
                m.sheen = Input::c(if i == 4 { 0.4 } else { 0.0 });
            }),
        );
        add_sphere(
            &mut s,
            "ball",
            Vec3::new(-2.4 + i as f32 * 1.2, 0.6, 0.0),
            0.6,
            64,
            128,
            m,
        );
    }
    let mut key = Light::new(
        "key",
        Shape::Quad {
            corner: Vec3::new(-2.0, 4.0, 2.0),
            u: Vec3::X * 4.0,
            v: Vec3::Z * 2.0,
            n: -Vec3::Y,
            two_sided: false,
            spread: 1.0,
        },
        Vec3::splat(9.0),
    );
    key.samples = 2;
    s.lights.push(key);
    s.lights.push(Light::new(
        "sky",
        Shape::Dome {
            to_local: Mat4::IDENTITY,
            image: None,
            dist: None,
            physical_sky: None,
            physical_sky_params: None,
            source: None,
        },
        Vec3::new(0.35, 0.42, 0.5),
    ));
    s.prepare();
    s
}

/// Thick glass, tinted glass and a mirror on a floor: transmission, refraction and absorption.
fn glass(a: &Args) -> Scene {
    let mut s = Scene::new(opts(a));
    s.camera = Camera::looking(Vec3::new(1.0, 1.8, 6.5), Vec3::new(0.0, 0.8, 0.0), 45.0);
    let floor = s.add_material(
        "floor",
        standard(|m| {
            m.base = Input::c(1.0);
            m.base_color = Input::Const(Vec3::new(0.6, 0.6, 0.62));
            m.specular_roughness = Input::c(0.25);
        }),
    );
    s.geo.meshes.push(Arc::new(quad(
        Vec3::new(-8.0, 0.0, -6.0),
        Vec3::new(8.0, 0.0, -6.0),
        Vec3::new(8.0, 0.0, 6.0),
        Vec3::new(-8.0, 0.0, 6.0),
    )));
    s.geo
        .instances
        .push(Instance::new("floor", 0, Mat4::IDENTITY, vec![floor]));
    let clear = s.add_material(
        "clear",
        standard(|m| {
            m.base = Input::c(0.0);
            m.transmission = Input::c(1.0);
            m.specular_roughness = Input::c(0.02);
            m.specular_ior = Input::c(1.5);
        }),
    );
    let tinted = s.add_material(
        "tinted",
        standard(|m| {
            m.base = Input::c(0.0);
            m.transmission = Input::c(1.0);
            m.transmission_color = Input::Const(Vec3::new(0.35, 0.75, 0.45));
            m.transmission_depth = Input::c(0.6);
            m.specular_roughness = Input::c(0.05);
        }),
    );
    let mirror = s.add_material(
        "mirror",
        standard(|m| {
            m.base = Input::c(1.0);
            m.metalness = Input::c(1.0);
            m.specular_roughness = Input::c(0.01);
        }),
    );
    add_sphere(
        &mut s,
        "clear",
        Vec3::new(-1.5, 0.8, 0.0),
        0.8,
        96,
        192,
        clear,
    );
    add_sphere(
        &mut s,
        "tinted",
        Vec3::new(0.4, 0.75, 0.3),
        0.75,
        96,
        192,
        tinted,
    );
    add_sphere(
        &mut s,
        "mirror",
        Vec3::new(2.1, 0.6, -0.3),
        0.6,
        64,
        128,
        mirror,
    );
    let mut key = Light::new(
        "key",
        Shape::Quad {
            corner: Vec3::new(-3.0, 5.0, 2.0),
            u: Vec3::X * 6.0,
            v: Vec3::Z * 3.0,
            n: -Vec3::Y,
            two_sided: false,
            spread: 1.0,
        },
        Vec3::splat(12.0),
    );
    key.samples = 2;
    s.lights.push(key);
    s.lights.push(Light::new(
        "sky",
        Shape::Dome {
            to_local: Mat4::IDENTITY,
            image: None,
            dist: None,
            physical_sky: None,
            physical_sky_params: None,
            source: None,
        },
        Vec3::new(0.45, 0.5, 0.6),
    ));
    s.prepare();
    s
}

/// A checker node on every surface: shading-network evaluation and procedural texture work per sample.
fn textured(a: &Args) -> Scene {
    let mut s = Scene::new(opts(a));
    s.camera = Camera::looking(Vec3::new(0.0, 2.0, 7.0), Vec3::new(0.0, 0.7, 0.0), 42.0);
    let checker = s.network.add(Node::Checker {
        c1: Input::rgb(0.9, 0.85, 0.7),
        c2: Input::rgb(0.08, 0.12, 0.2),
        contrast: 1.0,
        place: Place2d {
            repeat: Vec2::splat(6.0),
            ..Default::default()
        },
        uv: None,
    });
    let noise = s.network.add(Node::Noise {
        threshold: 0.0,
        amplitude: 1.0,
        ratio: 0.5,
        freq_ratio: 2.0,
        depth: 4,
        frequency: 4.0,
        inflection: false,
        time: 0.0,
        place: Place2d {
            repeat: Vec2::splat(3.0),
            ..Default::default()
        },
        uv: None,
        gain: Vec3::splat(0.5),
        offset: Vec3::splat(0.25),
    });
    let floor = s.add_material(
        "floor",
        standard(move |m| {
            m.base = Input::c(1.0);
            m.base_color = Input::Link(checker, Out::Rgb);
            m.diffuse_roughness = Input::c(0.5);
            m.specular = Input::c(0.3);
        }),
    );
    let ball = s.add_material(
        "ball",
        standard(move |m| {
            m.base = Input::c(1.0);
            m.base_color = Input::Link(noise, Out::Rgb);
            m.specular_roughness = Input::Link(noise, Out::R);
            m.metalness = Input::c(0.2);
        }),
    );
    s.geo.meshes.push(Arc::new(quad(
        Vec3::new(-8.0, 0.0, -6.0),
        Vec3::new(8.0, 0.0, -6.0),
        Vec3::new(8.0, 0.0, 6.0),
        Vec3::new(-8.0, 0.0, 6.0),
    )));
    s.geo
        .instances
        .push(Instance::new("floor", 0, Mat4::IDENTITY, vec![floor]));
    for i in 0..3 {
        add_sphere(
            &mut s,
            "ball",
            Vec3::new(-1.4 + i as f32 * 1.4, 0.55, 0.0),
            0.55,
            64,
            128,
            ball,
        );
    }
    let mut key = Light::new(
        "key",
        Shape::Quad {
            corner: Vec3::new(-2.0, 4.0, 2.0),
            u: Vec3::X * 4.0,
            v: Vec3::Z * 2.0,
            n: -Vec3::Y,
            two_sided: false,
            spread: 1.0,
        },
        Vec3::splat(9.0),
    );
    key.samples = 2;
    s.lights.push(key);
    s.lights.push(Light::new(
        "sky",
        Shape::Dome {
            to_local: Mat4::IDENTITY,
            image: None,
            dist: None,
            physical_sky: None,
            physical_sky_params: None,
            source: None,
        },
        Vec3::new(0.35, 0.42, 0.5),
    ));
    s.prepare();
    s
}

/// Strands: curve segments, the hair shading path.
fn hair(a: &Args) -> Scene {
    let mut s = Scene::new(opts(a));
    s.camera = Camera::looking(Vec3::new(0.0, 1.6, 5.0), Vec3::new(0.0, 0.7, 0.0), 50.0);
    let floor = s.add_material("floor", diffuse(Vec3::splat(0.5)));
    s.geo.meshes.push(Arc::new(quad(
        Vec3::new(-6.0, 0.0, -6.0),
        Vec3::new(6.0, 0.0, -6.0),
        Vec3::new(6.0, 0.0, 6.0),
        Vec3::new(-6.0, 0.0, 6.0),
    )));
    s.geo
        .instances
        .push(Instance::new("floor", 0, Mat4::IDENTITY, vec![floor]));
    // A groom: a hundred strands arching over the origin, eight points each.
    let (strands, pts) = (100u32, 8u32);
    let mut points = Vec::new();
    let mut radius = Vec::new();
    for i in 0..strands {
        let a = i as f32 / strands as f32 * std::f32::consts::TAU;
        for k in 0..pts {
            let t = k as f32 / (pts - 1) as f32;
            let bend = t * t;
            points.push(Vec3::new(
                0.9 * a.cos() * (0.15 + 0.55 * bend),
                0.7 + 1.0 * t - 0.35 * bend,
                0.9 * a.sin() * (0.15 + 0.55 * bend),
            ));
            radius.push(0.006 * (1.0 - 0.7 * t));
        }
    }
    let counts = vec![pts; strands as usize];
    let mesh = MeshData::curves(
        "groom",
        points,
        radius,
        &counts,
        Vec::new(),
        vec![0],
        aztek_render::geom::CurveMode::Ribbon,
    );
    s.geo.meshes.push(Arc::new(mesh));
    let hair = s.add_material(
        "hair",
        Material::Standard(Box::new(Standard {
            hair: Some(Default::default()),
            base_color: Input::Const(Vec3::new(0.25, 0.13, 0.06)),
            ..Default::default()
        })),
    );
    s.geo
        .instances
        .push(Instance::new("groom", 1, Mat4::IDENTITY, vec![hair]));
    let mut key = Light::new(
        "key",
        Shape::Quad {
            corner: Vec3::new(-2.0, 4.0, 2.0),
            u: Vec3::X * 4.0,
            v: Vec3::Z * 2.0,
            n: -Vec3::Y,
            two_sided: false,
            spread: 1.0,
        },
        Vec3::splat(10.0),
    );
    key.samples = 2;
    s.lights.push(key);
    s.lights.push(Light::new(
        "sky",
        Shape::Dome {
            to_local: Mat4::IDENTITY,
            image: None,
            dist: None,
            physical_sky: None,
            physical_sky_params: None,
            source: None,
        },
        Vec3::new(0.3, 0.36, 0.42),
    ));
    s.prepare();
    s
}

fn scene_by_name(name: &str, a: &Args) -> Option<Scene> {
    match name {
        "cornell" => Some(cornell(a)),
        "spheres" => Some(spheres(a)),
        "glass" => Some(glass(a)),
        "textured" => Some(textured(a)),
        "hair" => Some(hair(a)),
        _ => None,
    }
}

/// The process's own user plus system CPU time in microseconds, from getrusage. Wall clock is unreliable on a loaded
/// or thermally throttled machine; the CPU time spent is the honest measure of the work an optimization removed.
#[cfg(target_os = "linux")]
fn cpu_us() -> u64 {
    #[repr(C)]
    struct Timeval {
        sec: i64,
        usec: i64,
    }
    #[repr(C)]
    struct Rusage {
        utime: Timeval,
        stime: Timeval,
        rest: [i64; 14],
    }
    extern "C" {
        fn getrusage(who: i32, usage: *mut Rusage) -> i32;
    }
    let mut r = Rusage {
        utime: Timeval { sec: 0, usec: 0 },
        stime: Timeval { sec: 0, usec: 0 },
        rest: [0; 14],
    };
    unsafe {
        getrusage(0, &mut r);
    }
    ((r.utime.sec + r.stime.sec) as u64) * 1_000_000 + (r.utime.usec + r.stime.usec) as u64
}

/// Elsewhere the harness still builds and runs, and reports wall time in the CPU field. The gate is for a Linux
/// machine; record and compare on the same system.
#[cfg(not(target_os = "linux"))]
fn cpu_us() -> u64 {
    0
}

fn median(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

/// Mean and mean square of the beauty, and an FNV hash of every float's bits: two builds that render the same image
/// report the same hash, so a change that only makes it faster can be told from one that changes the picture.
fn stats(film: &aztek_render::film::Film) -> (f64, f64, u64) {
    let px = film.pixels(film.index_of("RGBA").unwrap());
    let (mut s, mut q) = (0.0f64, 0.0f64);
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for p in &px {
        let l = p.truncate().length() as f64;
        s += l;
        q += l * l;
        for c in [p.x, p.y, p.z, p.w] {
            h ^= c.to_bits() as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    (s / px.len() as f64, q / px.len() as f64, h)
}

/// One scene's timing and image check, as the text table and the JSON both report it.
struct SceneResult {
    name: String,
    source: String,
    wall_ms: f64,
    cpu_ms: f64,
    wall_ms_min: f64,
    cpu_ms_min: f64,
    rays: u64,
    samples: u64,
    mean: f64,
    mean_square: f64,
    hash: u64,
    width: u32,
    height: u32,
}

fn load_hss(path: &str, a: &Args) -> Result<Scene, String> {
    let mut s = aztek_render::hss::read(std::path::Path::new(path))?;
    s.options.width = a.width.max(1);
    s.options.height = a.height.max(1);
    s.options.region = None;
    s.options.aa_samples = a.aa.max(1);
    s.options.aovs = a.aovs.clone();
    s.options.ignore_lights = a.ignore_lights;
    s.options.ignore_shadows = a.ignore_shadows;
    s.options.adaptive = a.adaptive;
    s.options.bucket_size = a.bucket;
    if let Some(d) = a.diffuse_depth {
        s.options.diffuse_depth = d;
    }
    if let Some(d) = a.specular_depth {
        s.options.specular_depth = d;
    }
    if let Some(d) = a.total_depth {
        s.options.total_depth = d;
    }
    Ok(s)
}

fn bench_scene(name: &str, source: &str, a: &Args) -> Result<SceneResult, String> {
    let mut times = Vec::new();
    let mut cpus = Vec::new();
    let mut last = None;
    for _ in 0..a.repeat {
        let scene = if source == "built-in" {
            scene_by_name(name, a).ok_or_else(|| format!("no built-in scene {name}"))?
        } else {
            load_hss(source, a)?
        };
        let t0 = Instant::now();
        let c0 = cpu_us();
        let (film, st) = if a.progressive {
            let mut r = aztek_render::render::Render::start_progressive(
                Arc::new(scene),
                aztek_render::render::JobOptions {
                    preview: a.preview,
                    threads: a.threads,
                },
            );
            r.wait();
            (r.film(), r.status())
        } else {
            aztek_render::render::render(Arc::new(scene), a.threads)
        };
        let wall = t0.elapsed();
        let cpu = cpu_us().saturating_sub(c0);
        cpus.push(if cpu == 0 { wall } else { Duration::from_micros(cpu) });
        if a.out.is_some() && last.is_none() {
            let dir = a.out.as_ref().unwrap();
            std::fs::create_dir_all(dir).ok();
            let px = film.pixels(film.index_of("RGBA").unwrap());
            let path = format!("{dir}/{name}.exr");
            aztek_render::output::write_exr(
                std::path::Path::new(&path),
                film.width,
                film.height,
                &[("RGBA".to_string(), px)],
                false,
            )
            .ok();
        }
        times.push(wall);
        last = Some((st, stats(&film)));
    }
    let (st, (mean, ms, hash)) = last.unwrap();
    let t_min = times.iter().min().copied().unwrap_or_default();
    let c_min = cpus.iter().min().copied().unwrap_or_default();
    let t = median(times);
    let c = median(cpus);
    // Only a file name, never a path: the JSON is meant to be checked in and compared across machines.
    let source_label = if source == "built-in" {
        "built-in".to_string()
    } else {
        std::path::Path::new(source)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(source)
            .to_string()
    };
    Ok(SceneResult {
        name: name.to_string(),
        source: source_label,
        wall_ms: t.as_secs_f64() * 1000.0,
        cpu_ms: c.as_secs_f64() * 1000.0,
        wall_ms_min: t_min.as_secs_f64() * 1000.0,
        cpu_ms_min: c_min.as_secs_f64() * 1000.0,
        rays: st.rays,
        samples: st.samples,
        mean,
        mean_square: ms,
        hash,
        width: a.width.max(1),
        height: a.height.max(1),
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// Micro probes: cost per operation, apart from the path tracer.

fn probe_intersect() {
    use aztek_render::math::Ray;
    // A sphere dense enough that a ray through it meets hundreds of triangles' leaves.
    let mesh = sphere(Vec3::ZERO, 1.0, 512, 1024);
    let tris = mesh.tris.len();
    let mut geo = aztek_render::geom::Geometry::default();
    geo.meshes.push(Arc::new(mesh));
    geo.instances
        .push(Instance::new("s", 0, Mat4::IDENTITY, vec![0]));
    geo.build();
    let n = 2_000_000u32;
    let mut hits = 0u64;
    let t0 = Instant::now();
    for i in 0..n {
        // Points on a shell around the sphere, looking across it; varied enough to miss some and hit most.
        let a = i as f32 * 2.399_963_1;
        let z = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
        let r = (1.0 - z * z).max(0.0).sqrt();
        let o = Vec3::new(r * a.cos(), r * a.sin(), z) * 2.4;
        let target = Vec3::new(0.3 * a.sin(), -0.4 * z, 0.2 * a.cos());
        let d = (target - o).normalize();
        if geo
            .intersect(&Ray::new(o, d, 0.5), f32::INFINITY, 255)
            .is_some()
        {
            hits += 1;
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "intersect  {} tris  {n} rays  {:.2} Mrays/s  {:.0} ns/ray  {:.0}% hit",
        tris,
        n as f64 / dt / 1e6,
        dt / n as f64 * 1e9,
        hits as f64 / n as f64 * 100.0
    );
}

fn probe_sampler() {
    use aztek_render::math::Sampler;
    let n = 1_000_000u32;
    let mut acc = 0.0f32;
    // The construction of a pixel sample's stream.
    let t0 = Instant::now();
    for i in 0..n {
        let mut s = Sampler::new(i & 1023, i >> 10, i, 7);
        acc += s.rng().next_f32();
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "sampler.new  {n} constructions  {:.1} ns each",
        dt / n as f64 * 1e9
    );
    // The sequence itself: 24 pairs is what a camera sample asks before the generator takes over.
    let mut smp;
    let t0 = Instant::now();
    for _ in 0..n {
        smp = Sampler::new((acc as u32) & 1023, 2, 3, 7);
        for _ in 0..23 {
            let u = smp.next_2d();
            acc += u.x + u.y;
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "sampler.next {:.1} ns per 2d sample [acc {acc:.0}]",
        dt / (n as f64 * 23.0) * 1e9
    );
    let t0 = Instant::now();
    for i in 0..n {
        let s = Sampler::new(i & 1023, i >> 10, i, 7);
        let q = s.split(i & 7, 4, 3);
        acc += q.clone().rng().next_f32();
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "sampler.split {:.1} ns each [acc {acc:.0}]",
        dt / n as f64 * 1e9
    );
}

/// Camera rays through a scene, with the surface point built but no shading: the geometry and camera part of a sample.
fn probe_camera(a: &Args) {
    use aztek_render::integrator::Tracer;
    let s = cornell(a);
    let tr = Tracer::new(&s);
    let n = 2_000_000u32;
    let (w, h) = (s.options.width.max(1), s.options.height.max(1));
    let ray_at = |i: u32| {
        let x = (i % w) as f32 + 0.5;
        let y = ((i / w) % h) as f32 + 0.5;
        s.camera.ray(
            Vec2::new(x / w as f32, y / h as f32),
            s.aspect(),
            Vec2::splat(0.5),
            0.5,
        )
    };
    let mut hits = 0u64;
    let mut acc = 0.0f32;
    // The camera's own work, then the hierarchy, then the surface point.
    let t0 = Instant::now();
    for i in 0..n {
        let r = ray_at(i);
        acc += r.d.x;
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "cam.ray    {n} rays  {:.1} ns each [acc {acc:.0}]",
        dt / n as f64 * 1e9
    );
    let t0 = Instant::now();
    for i in 0..n {
        if tr.intersect(&ray_at(i), f32::INFINITY, 255).is_some() {
            hits += 1;
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "cam.trace  {n} rays through cornell  {:.2} Mrays/s  {:.0} ns/ray  {:.0}% hit",
        n as f64 / dt / 1e6,
        dt / n as f64 * 1e9,
        hits as f64 / n as f64 * 100.0
    );
    let t0 = Instant::now();
    for i in 0..n {
        if let Some(hit) = tr.intersect(&ray_at(i), f32::INFINITY, 255) {
            let sp = s.geo.surface(&ray_at(i), &hit);
            acc += sp.uv.x;
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "cam.surf   {n} rays through cornell  {:.2} Mrays/s  {:.0} ns/ray [acc {acc:.0}]",
        n as f64 / dt / 1e6,
        dt / n as f64 * 1e9
    );
}

/// Shadow rays from the floor and the spheres towards the light: what the 3 or so casts a camera sample make cost.
fn probe_shadow(a: &Args) {
    use aztek_render::integrator::Tracer;
    use aztek_render::math::{Ray, Sampler};
    let s = cornell(a);
    let tr = Tracer::new(&s);
    let n = 2_000_000u32;
    let light = &s.lights[0];
    let mut smp = Sampler::new(3, 5, 1, 7);
    let mut acc = 0.0f32;
    let at = |i: u32| {
        let u = i as f32 * 2.399_963_1;
        let r = 0.9 * ((i as f32 + 0.5) / n as f32).sqrt();
        Vec3::new(r * u.cos(), 0.01, r * u.sin() * 0.5)
    };
    let t0 = Instant::now();
    for i in 0..n {
        let _ = light.sample(at(i), Vec3::Y, smp.next_2d());
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "light.sample {n} quad samples  {:.1} ns each [acc {:.0}]",
        dt / n as f64 * 1e9,
        acc
    );
    // The same segment as a nearest-hit ray and as an all-hits (occlusion) ray, with no light or sampler work.
    let dir = (Vec3::new(0.0, 1.97, 0.0) - at(0)).normalize();
    let t0 = Instant::now();
    let mut hit = 0u64;
    for i in 0..n {
        if s.geo
            .intersect(&Ray::new(at(i), dir, 0.5), 1.8, 255)
            .is_some()
        {
            hit += 1;
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "shadow.hit  {n} nearest rays  {:.2} Mray/s  {:.0} ns/ray  {:.0}% hit",
        n as f64 / dt / 1e6,
        dt / n as f64 * 1e9,
        hit as f64 / n as f64 * 100.0
    );
    let t0 = Instant::now();
    let mut any = 0u64;
    for i in 0..n {
        let _ = s
            .geo
            .intersect_all(&Ray::new(at(i), dir, 0.5), 1.8, 255, |_| {
                any += 1;
                false
            });
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "shadow.all  {n} any-hit rays  {:.2} Mray/s  {:.0} ns/ray  {any} prims",
        n as f64 / dt / 1e6,
        dt / n as f64 * 1e9
    );
    let t0 = Instant::now();
    for i in 0..n {
        let Some(ls) = light.sample(at(i), Vec3::Y, smp.next_2d()) else {
            continue;
        };
        let t = tr.transmittance(at(i), ls.wi, ls.dist, 0.5, smp.rng());
        acc += t.x;
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "transmittance {n} casts  {:.0} ns/cast [acc {acc:.0}]",
        dt / n as f64 * 1e9
    );
}

fn probe_params(a: &Args) {
    use aztek_render::shade;
    use aztek_render::shader::ShadeCtx;
    let mut s = Scene::new(opts(a));
    let m = s.add_material(
        "m",
        standard(|m| {
            m.base = Input::c(1.0);
            m.base_color = Input::Const(Vec3::new(0.6, 0.5, 0.4));
            m.specular_roughness = Input::c(0.35);
            m.metalness = Input::c(0.4);
            m.coat = Input::c(0.25);
            m.sheen = Input::c(0.2);
        }),
    );
    s.prepare();
    let Material::Standard(st) = &s.materials[m as usize] else {
        unreachable!()
    };
    let ctx = ShadeCtx {
        p: Vec3::new(0.2, 1.0, 0.3),
        p_obj: Vec3::new(0.2, 1.0, 0.3),
        n: Vec3::Y,
        ng: Vec3::Y,
        uv: Vec2::new(0.3, 0.7),
        dpdu: Vec3::X,
        dpdv: Vec3::Z,
        tangent: Vec4::ZERO,
        footprint: 0.001,
        wo: Vec3::Y,
        front: true,
        object_id: 0,
    };
    let n = 10_000_000u32;
    let mut acc = 0.0f32;
    let t0 = Instant::now();
    for _ in 0..n {
        acc += shade::params(&s, st, &ctx, 1.0).base_color.x;
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "params     {n} evaluations  {:.1} ns each  ({:.1} M/s) [acc {acc:.0}]",
        dt / n as f64 * 1e9,
        n as f64 / dt / 1e6
    );
}

/// The material costs at a hit: resolving a constant and a textured network, building the lobe list, sampling and
/// evaluating it. Counts from a render times these are the shading share of a camera sample.
fn probe_shading(a: &Args) {
    use aztek_render::bsdf::Bsdf;
    use aztek_render::shade;
    use aztek_render::shader::ShadeCtx;
    let ctx = ShadeCtx {
        p: Vec3::new(0.2, 1.0, 0.3),
        p_obj: Vec3::new(0.2, 1.0, 0.3),
        n: Vec3::Y,
        ng: Vec3::Y,
        uv: Vec2::new(0.31, 0.77),
        dpdu: Vec3::X,
        dpdv: Vec3::Z,
        tangent: Vec4::ZERO,
        footprint: 0.001,
        wo: Vec3::Y,
        front: true,
        object_id: 0,
    };
    let mut const_scene = Scene::new(opts(a));
    let cm = const_scene.add_material(
        "m",
        standard(|m| {
            m.base = Input::c(1.0);
            m.base_color = Input::Const(Vec3::new(0.6, 0.5, 0.4));
            m.specular_roughness = Input::c(0.35);
            m.metalness = Input::c(0.4);
            m.coat = Input::c(0.25);
            m.sheen = Input::c(0.2);
        }),
    );
    const_scene.prepare();
    let Material::Standard(cs) = &const_scene.materials[cm as usize] else {
        unreachable!()
    };
    let tex_scene = textured(a);
    let tm = 2; // the ball material after the floor in `textured`
    let Material::Standard(ts) = &tex_scene.materials[tm] else {
        unreachable!()
    };
    let n = 2_000_000u32;
    let mut acc = 0.0f32;
    for (label, scene, st) in [("constant", &const_scene, cs), ("linked", &tex_scene, ts)] {
        let t0 = Instant::now();
        for _ in 0..n {
            acc += shade::params(scene, st, &ctx, 1.0).base_color.x;
        }
        let dt = t0.elapsed().as_secs_f64();
        println!("params.{label:8} {:.1} ns each", dt / n as f64 * 1e9);
    }
    let p = shade::params(&const_scene, cs, &ctx, 1.0);
    let (wo, ng) = (Vec3::Y, Vec3::Y);
    let t0 = Instant::now();
    for _ in 0..n {
        let b = Bsdf::standard(&p, wo, ng, true);
        acc += b.count as f32 + b.albedo.x;
    }
    let dt = t0.elapsed().as_secs_f64();
    println!("bsdf.standard {:.1} ns each", dt / n as f64 * 1e9);
    let b = Bsdf::standard(&p, wo, ng, true);
    let mut smp = aztek_render::math::Sampler::new(1, 2, 3, 7);
    let t0 = Instant::now();
    let mut made = 0u32;
    for _ in 0..n {
        if let Some(s) = b.sample(wo, 255, smp.next_1d(), smp.next_2d()) {
            acc += s.weight.x + s.pdf;
            made += 1;
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "bsdf.sample   {:.1} ns each ({made} made) [acc {acc:.0}]",
        dt / n as f64 * 1e9
    );
    let t0 = Instant::now();
    for i in 0..n {
        let u = i as f32 * 0.618_034;
        let wi = Vec3::new((u * 6.283).cos() * 0.6, 0.8, (u * 6.283).sin() * 0.6);
        acc += b.eval(wo, wi, 255).pdf;
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "bsdf.eval     {:.1} ns each [acc {acc:.0}]",
        dt / n as f64 * 1e9
    );
}

/// Four AABBs and four triangles at once, as a 4-wide BVH would test them: the same work as four scalar calls, with
/// Vec4 lanes holding one box or triangle each. Gives the upper bound of what SIMD traversal can save.
fn probe_simd() {
    use aztek_render::bvh::Aabb;
    use aztek_render::math::hash_u32;
    let n = 4_000_000u32;
    let boxes: Vec<Aabb> = (0..4)
        .map(|i| {
            let c = Vec3::new(
                i as f32 * 2.0,
                (i as f32 * 0.7).sin(),
                (i as f32 * 0.3).cos(),
            );
            Aabb {
                min: c - Vec3::splat(0.6),
                max: c + Vec3::splat(0.6),
            }
        })
        .collect();
    let minx = Vec4::new(
        boxes[0].min.x,
        boxes[1].min.x,
        boxes[2].min.x,
        boxes[3].min.x,
    );
    let miny = Vec4::new(
        boxes[0].min.y,
        boxes[1].min.y,
        boxes[2].min.y,
        boxes[3].min.y,
    );
    let minz = Vec4::new(
        boxes[0].min.z,
        boxes[1].min.z,
        boxes[2].min.z,
        boxes[3].min.z,
    );
    let maxx = Vec4::new(
        boxes[0].max.x,
        boxes[1].max.x,
        boxes[2].max.x,
        boxes[3].max.x,
    );
    let maxy = Vec4::new(
        boxes[0].max.y,
        boxes[1].max.y,
        boxes[2].max.y,
        boxes[3].max.y,
    );
    let maxz = Vec4::new(
        boxes[0].max.z,
        boxes[1].max.z,
        boxes[2].max.z,
        boxes[3].max.z,
    );
    // Rays made once, so the traversal tests are measured without hashing and normalising in the loop.
    let rays: Vec<(Vec3, Vec3)> = (0..65536u32)
        .map(|i| {
            let h = hash_u32(i);
            let o = Vec3::new(
                ((h & 255) as f32 / 255.0 - 0.5) * 12.0,
                (((h >> 8) & 255) as f32 / 255.0 - 0.5) * 6.0,
                (((h >> 16) & 255) as f32 / 255.0 - 0.5) * 12.0,
            );
            let d = Vec3::new(
                ((h >> 4) & 255) as f32 / 255.0 - 0.5,
                ((h >> 12) & 255) as f32 / 255.0 - 0.5,
                ((h >> 20) & 255) as f32 / 255.0 - 0.5,
            )
            .normalize();
            (o, Vec3::ONE / d)
        })
        .collect();
    let mut acc = 0.0f32;
    let t0 = Instant::now();
    for i in 0..n {
        let (o, inv) = rays[i as usize & 65535];
        for b in &boxes {
            acc += b.hit(o, inv, 1e30).min(1000.0);
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!("aabb x4 scalar   {:.1} ns per 4 boxes", dt / n as f64 * 1e9);
    let t0 = Instant::now();
    for i in 0..n {
        let (o, inv) = rays[i as usize & 65535];
        let (ox, oy, oz, ix, iy, iz) = (
            Vec4::splat(o.x),
            Vec4::splat(o.y),
            Vec4::splat(o.z),
            Vec4::splat(inv.x),
            Vec4::splat(inv.y),
            Vec4::splat(inv.z),
        );
        let a = (minx - ox) * ix;
        let b = (maxx - ox) * ix;
        let c = (miny - oy) * iy;
        let e = (maxy - oy) * iy;
        let f = (minz - oz) * iz;
        let g = (maxz - oz) * iz;
        let tn = a.min(b).max(c.min(e)).max(f.min(g)).max(Vec4::ZERO);
        let tf = a.max(b).min(c.max(e)).min(f.max(g));
        let hit = tn.cmple(tf) & tn.cmple(Vec4::splat(1e30));
        if hit.any() {
            acc += tn.min_element().min(1000.0);
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "aabb 4-wide      {:.1} ns per 4 boxes [acc {acc:.1}]",
        dt / n as f64 * 1e9
    );

    // Four triangles sharing a leaf, against varying rays.
    let p = [
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.5, 0.0),
        Vec3::new(0.2, -0.3, 0.4),
    ];
    let q = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.4, 1.0),
        Vec3::new(-0.7, -0.8, 0.3),
        Vec3::new(1.0, 0.6, 0.2),
    ];
    let r = [
        Vec3::new(0.0, 1.0, 0.6),
        Vec3::new(0.1, 0.2, -0.9),
        Vec3::new(0.8, -0.1, 0.5),
        Vec3::new(-0.5, 0.9, 0.1),
    ];
    let tris: Vec<(Vec3, Vec3, Vec3)> = (0..4)
        .map(|i| (p[i] - p[i], q[i] - p[i], r[i] - p[i]))
        .collect();
    let tri_rays: Vec<(Vec3, Vec3)> = (0..65536u32)
        .map(|i| {
            let h = hash_u32(i ^ 0x517c_c1b7);
            let o = Vec3::new(
                ((h & 255) as f32 / 255.0 - 0.5) * 6.0,
                (((h >> 8) & 255) as f32 / 255.0 - 0.5) * 6.0,
                (((h >> 16) & 255) as f32 / 255.0 - 0.5) * 6.0,
            );
            (
                o,
                Vec3::new(
                    ((h >> 4) & 255) as f32 / 255.0 - 0.5,
                    ((h >> 12) & 255) as f32 / 255.0 - 0.5,
                    ((h >> 20) & 255) as f32 / 255.0 - 0.5,
                )
                .normalize(),
            )
        })
        .collect();
    let t0 = Instant::now();
    for i in 0..n {
        let (o, d) = tri_rays[i as usize & 65535];
        for (p0, e1, e2) in &tris {
            let pv = d.cross(*e2);
            let det = e1.dot(pv);
            if det.abs() < 1e-20 {
                continue;
            }
            let inv = 1.0 / det;
            let tv = o - *p0;
            let u = tv.dot(pv) * inv;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let qv = tv.cross(*e1);
            let v = d.dot(qv) * inv;
            if v < 0.0 || u + v > 1.0 {
                continue;
            }
            acc += (e2.dot(qv) * inv).min(1000.0);
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!("tri x4 scalar    {:.1} ns per 4 tris", dt / n as f64 * 1e9);
    let (e1x, e1y, e1z) = (
        Vec4::new(tris[0].1.x, tris[1].1.x, tris[2].1.x, tris[3].1.x),
        Vec4::new(tris[0].1.y, tris[1].1.y, tris[2].1.y, tris[3].1.y),
        Vec4::new(tris[0].1.z, tris[1].1.z, tris[2].1.z, tris[3].1.z),
    );
    let (e2x, e2y, e2z) = (
        Vec4::new(tris[0].2.x, tris[1].2.x, tris[2].2.x, tris[3].2.x),
        Vec4::new(tris[0].2.y, tris[1].2.y, tris[2].2.y, tris[3].2.y),
        Vec4::new(tris[0].2.z, tris[1].2.z, tris[2].2.z, tris[3].2.z),
    );
    let (p0x, p0y, p0z) = (
        Vec4::new(p[0].x, p[1].x, p[2].x, p[3].x),
        Vec4::new(p[0].y, p[1].y, p[2].y, p[3].y),
        Vec4::new(p[0].z, p[1].z, p[2].z, p[3].z),
    );
    let t0 = Instant::now();
    for i in 0..n {
        let (o, d) = tri_rays[i as usize & 65535];
        let (dx, dy, dz) = (Vec4::splat(d.x), Vec4::splat(d.y), Vec4::splat(d.z));
        let (ox, oy, oz) = (Vec4::splat(o.x), Vec4::splat(o.y), Vec4::splat(o.z));
        let pvx = dy * e2z - dz * e2y;
        let pvy = dz * e2x - dx * e2z;
        let pvz = dx * e2y - dy * e2x;
        let det = e1x * pvx + e1y * pvy + e1z * pvz;
        let inv = Vec4::ONE / det;
        let tvx = ox - p0x;
        let tvy = oy - p0y;
        let tvz = oz - p0z;
        let u = (tvx * pvx + tvy * pvy + tvz * pvz) * inv;
        let qvx = tvy * e1z - tvz * e1y;
        let qvy = tvz * e1x - tvx * e1z;
        let qvz = tvx * e1y - tvy * e1x;
        let vv = (dx * qvx + dy * qvy + dz * qvz) * inv;
        let tt = (e2x * qvx + e2y * qvy + e2z * qvz) * inv;
        let ok = det.abs().cmpgt(Vec4::splat(1e-20))
            & u.cmpge(Vec4::ZERO)
            & u.cmple(Vec4::ONE)
            & vv.cmpge(Vec4::ZERO)
            & (u + vv).cmple(Vec4::ONE)
            & tt.cmpgt(Vec4::ZERO);
        if ok.any() {
            acc += tt.min_element().min(1000.0);
        }
    }
    let dt = t0.elapsed().as_secs_f64();
    println!(
        "tri 4-wide       {:.1} ns per 4 tris [acc {acc:.1}]",
        dt / n as f64 * 1e9
    );
}

fn cpu_model() -> String {
    if let Ok(text) = std::fs::read_to_string("/proc/cpuinfo") {
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("model name") {
                if let Some((_, value)) = rest.split_once(':') {
                    return value.trim().to_string();
                }
            }
        }
    }
    std::env::consts::ARCH.to_string()
}

fn resolved_threads(a: &Args) -> usize {
    if a.threads > 0 {
        a.threads
    } else {
        std::thread::available_parallelism().map_or(1, |n| n.get())
    }
}

fn main() {
    let a = Args::parse();
    let scenes: Vec<&str> = match a.scene.as_str() {
        "all" => vec!["cornell", "spheres", "glass", "textured", "hair"],
        other => vec![other],
    };
    if a.probe == "none" {
        let mut results = Vec::new();
        for name in &scenes {
            match bench_scene(name, "built-in", &a) {
                Ok(r) => results.push(r),
                Err(e) => {
                    eprintln!("harold_bench: {name}: {e}");
                    std::process::exit(1);
                }
            }
        }
        for path in &a.hss {
            let name = std::path::Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(path)
                .to_string();
            match bench_scene(&name, path, &a) {
                Ok(r) => results.push(r),
                Err(e) => {
                    eprintln!("harold_bench: {path}: {e}");
                    std::process::exit(1);
                }
            }
        }
        if a.json {
            let generated = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let scenes: Vec<serde_json::Value> = results
                .iter()
                .map(|r| {
                    serde_json::json!({
                        "name": r.name,
                        "source": r.source,
                        "width": r.width,
                        "height": r.height,
                        "wall_ms": r.wall_ms,
                        "cpu_ms": r.cpu_ms,
                        "wall_ms_min": r.wall_ms_min,
                        "cpu_ms_min": r.cpu_ms_min,
                        "rays": r.rays,
                        "samples": r.samples,
                        "mrays_per_s_cpu": r.rays as f64 / (r.cpu_ms / 1000.0).max(1e-9) / 1e6,
                        "mean": r.mean,
                        "mean_square": r.mean_square,
                        "hash": format!("{:016x}", r.hash),
                    })
                })
                .collect();
            let doc = serde_json::json!({
                "format": 1,
                "label": a.label,
                "generated_unix": generated,
                "machine": {
                    "cpu": cpu_model(),
                    "logical_cpus": std::thread::available_parallelism().map_or(0, |n| n.get()),
                    "os": std::env::consts::OS,
                    "arch": std::env::consts::ARCH,
                },
                "settings": {
                    "size": format!("{}x{}", a.width, a.height),
                    "aa": a.aa,
                    "repeat": a.repeat,
                    "threads": resolved_threads(&a),
                    "bucket": a.bucket,
                    "progressive": a.progressive,
                    "preview": a.preview,
                    "aovs": a.aovs,
                },
                "scenes": scenes,
            });
            println!("{}", serde_json::to_string_pretty(&doc).unwrap());
        } else {
            println!("scene      wall / cpu        rays/s        rays  mean / mean square / hash");
            for r in &results {
                println!(
                    "{:10} wall {:>6.0} ms  cpu {:>6.0} ms  {:>8.2} Mrays/s  {:>10} rays  mean {:.6} ms {:.6} hash {:016x}",
                    r.name,
                    r.wall_ms,
                    r.cpu_ms,
                    r.rays as f64 / (r.wall_ms / 1000.0).max(1e-9) / 1e6,
                    r.rays,
                    r.mean,
                    r.mean_square,
                    r.hash
                );
            }
        }
    } else {
        if a.probe == "all" || a.probe == "intersect" {
            probe_intersect();
        }
        if a.probe == "all" || a.probe == "camera" {
            probe_camera(&a);
        }
        if a.probe == "all" || a.probe == "shadow" {
            probe_shadow(&a);
        }
        if a.probe == "all" || a.probe == "sampler" {
            probe_sampler();
        }
        if a.probe == "all" || a.probe == "params" {
            probe_params(&a);
        }
        if a.probe == "all" || a.probe == "shading" {
            probe_shading(&a);
        }
        if a.probe == "all" || a.probe == "simd" {
            probe_simd();
        }
    }
}
