//! Fireworks: Effects > Fireworks. One `fireworks` node holds every rocket (where and when it is launched, where and when
//! it bursts, its colour) and works out from the time alone where each spark is, so the time slider can be dragged either
//! way with nothing cached, and a frame is the same whenever it is drawn. The sparks and the rockets' trails leave it as
//! meshes, one for each colour, so every view, Harold and the exporters have them as they have any mesh.
//!
//! The effect is a group with the settings on it, under the names the reference gives them, and the materials beside it.
//! `aztekFireworks` makes one; `ma_file::fireworks` reads the reference's own into the same thing.

use std::any::Any;
use std::sync::Arc;

use aztek_geo::Mesh;
use aztek_ops::{fail, ArgType, Args, CmdResult, Commands};
use glam::DVec3;
use serde_json::{json, Value};

use crate::attr_defs::{bool_attr, float_attr, matrix_attr, mesh_attr, vec3_attr, STORED_FLAGS};
use crate::deform::{f, int_attr, Cmd};
use crate::graph::{Graph, SelectMode};
use crate::node::{types, EvalContext, NodeBehavior, NodeData, NodeType};
use crate::plug::{flags, AttrDef, NodeId, PlugRef, PlugType, PlugValue, NO_NODE};
use crate::session::Session;

pub const TYPE: &str = "fireworks";

const TIME: usize = 0;
const WORLD_INVERSE: usize = 1;
const LAUNCH_POSITION: usize = 2;
const BURST_POSITION: usize = 3;
const LAUNCH_FRAME: usize = 4;
const BURST_FRAME: usize = 5;
const BURST_COLOR: usize = 6;
const SPARK_COLORS: usize = 7;
const TRAIL_COLORS: usize = 8;
const SEED: usize = 9;
const SPARKS_GRAVITY: usize = 10;
const SPARKS_DRAG: usize = 11;
const TRAIL_GRAVITY: usize = 12;
const TRAIL_DRAG: usize = 13;
const SETTINGS: usize = 14;

/// The settings on the group, in the reference's names and with its defaults: (name, default, a switch, what it is).
/// They are the node's too, connected to it.
const GROUP: &[(&str, f64, bool, &str)] = &[
    ("maxBurstSpeed", 20.0, false, "How fast the fastest sparks leave a burst."),
    ("minSparksCount", 100.0, false, "The fewest sparks a burst has."),
    ("maxSparksCount", 200.0, false, "The most sparks a burst has."),
    ("sparksColorSpread", 3.0, false, "How many colours either side of its own a burst also uses."),
    ("rocketGravity", 9.8, false, "Gravity on the rockets: more bends their flight more. They reach their bursts all the same."),
    ("showAllBurstPositions", 0.0, true, "Mark where every rocket bursts."),
    ("showAllLaunchPositions", 0.0, true, "Mark where every rocket is launched."),
    ("trailEmitRate", 150.0, false, "Sparks a second in a rocket's trail."),
    ("trailEmitSpeed", 0.5, false, "How fast sparks leave the trail."),
    ("trailEmitSpread", 0.5, false, "How wide sparks leave the trail: 0 straight, 1 any way."),
    ("trailMinTailSize", 0.5, false, "The shortest a trail's sparks are."),
    ("trailMaxTailSize", 2.0, false, "The longest a trail's sparks are."),
    ("sparksMinTailSize", 0.5, false, "The shortest a burst's sparks are."),
    ("sparksMaxTailSize", 2.0, false, "The longest a burst's sparks are."),
    ("displayGeometry", 1.0, true, "On: sparks are cones. Off: thin streaks."),
    ("trailGlow", 0.3, false, "Added to how bright the trails are."),
    ("trailIncandescence", 0.25, false, "How bright the trails are of themselves. Above 1 they light a render."),
    ("sparksGlow", 0.3, false, "Added to how bright the sparks are."),
    ("sparksIncandescence", 0.25, false, "How bright the sparks are of themselves. Above 1 they light a render."),
];

/// The settings' short names as aztekFireworks's flags.
const SHORT: [&str; 19] = ["mbs", "msc", "xsc", "scs", "rg", "sbp", "slp", "ter", "tes", "tsp", "tmn", "tmx", "smn", "smx", "dg", "tg", "ti", "sg", "si"];

const MAX_SPEED: usize = SETTINGS;
const MIN_COUNT: usize = SETTINGS + 1;
const MAX_COUNT: usize = SETTINGS + 2;
const SPREAD: usize = SETTINGS + 3;
const ROCKET_GRAVITY: usize = SETTINGS + 4;
const SHOW_BURSTS: usize = SETTINGS + 5;
const SHOW_LAUNCHES: usize = SETTINGS + 6;
const TRAIL_RATE: usize = SETTINGS + 7;
const TRAIL_SPEED: usize = SETTINGS + 8;
const TRAIL_SPREAD: usize = SETTINGS + 9;
const TRAIL_MIN: usize = SETTINGS + 10;
const TRAIL_MAX: usize = SETTINGS + 11;
const SPARKS_MIN: usize = SETTINGS + 12;
const SPARKS_MAX: usize = SETTINGS + 13;
const GEOMETRY: usize = SETTINGS + 14;
const TRAIL_GLOW: usize = SETTINGS + 15;
const TRAIL_LIGHT: usize = SETTINGS + 16;
const SPARKS_GLOW: usize = SETTINGS + 17;
const SPARKS_LIGHT: usize = SETTINGS + 18;

const OUT_SPARKS: usize = SETTINGS + GROUP.len();
const OUT_TRAILS: usize = OUT_SPARKS + 1;
const OUT_BURSTS: usize = OUT_SPARKS + 2;
const OUT_LAUNCHES: usize = OUT_SPARKS + 3;
const OUT_SPARKS_EMISSION: usize = OUT_SPARKS + 4;
const OUT_TRAILS_EMISSION: usize = OUT_SPARKS + 5;

/// Seconds the longest lived spark of a burst, and of a trail, lasts.
const SPARK_LIFE: (f64, f64) = (3.0, 4.0);
const TRAIL_LIFE: (f64, f64) = (0.5, 1.5);
/// The most sparks one burst, and one trail, is worked out with, whatever is asked for.
const MOST: usize = 20_000;

/// One rocket, in the group's space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rocket {
    pub launch: DVec3,
    pub burst: DVec3,
    pub launch_frame: f64,
    pub burst_frame: f64,
    pub color: i64,
}

/// A number from 0 up to 1 that is always the same for the same four.
fn rand(seed: u64, a: u64, b: u64, c: u64) -> f64 {
    let mut x = seed ^ a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ c.wrapping_mul(0x1656_67B1_9E37_79F9);
    for m in [0xBF58_476D_1CE4_E5B9u64, 0x94D0_49BB_1331_11EB] {
        x = (x ^ (x >> 30)).wrapping_mul(m);
    }
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// A direction any way at all, from two numbers from 0 to 1.
fn any_way(u: f64, v: f64) -> DVec3 {
    let z = 2.0 * u - 1.0;
    let r = (1.0 - z * z).max(0.0).sqrt();
    let a = std::f64::consts::TAU * v;
    DVec3::new(r * a.cos(), r * a.sin(), z)
}

fn smoothstep(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where something thrown is after `t` seconds, and how fast it goes, with a drag of `k` on it.
fn thrown(p: DVec3, v: DVec3, g: DVec3, k: f64, t: f64) -> (DVec3, DVec3) {
    if k < 1e-6 {
        return (p + v * t + g * (0.5 * t * t), v + g * t);
    }
    let (end, e) = (g / k, (-k * t).exp());
    (p + end * t + (v - end) * ((1.0 - e) / k), end + (v - end) * e)
}

/// Faces being gathered into one mesh.
#[derive(Default)]
struct Shape {
    points: Vec<DVec3>,
    sizes: Vec<aztek_geo::Index>,
    corners: Vec<aztek_geo::Index>,
}

impl Shape {
    fn face(&mut self, at: i32, of: &[i32]) {
        self.sizes.push(of.len() as aztek_geo::Index);
        self.corners.extend(of.iter().map(|k| (at + k) as aztek_geo::Index));
    }
    /// A cone round `c`, its point `half` ahead along `d` and its base as far behind.
    fn cone(&mut self, c: DVec3, d: DVec3, half: f64, radius: f64, sides: usize) {
        let at = self.points.len() as i32;
        let (u, v) = d.any_orthonormal_pair();
        self.points.push(c + d * half);
        for k in 0..sides {
            let a = std::f64::consts::TAU * k as f64 / sides as f64;
            self.points.push(c - d * half + (u * a.cos() + v * a.sin()) * radius);
        }
        let n = sides as i32;
        for k in 0..n {
            self.face(at, &[0, 1 + k, 1 + (k + 1) % n]);
        }
        let base: Vec<i32> = (1..=n).rev().collect();
        self.face(at, &base);
    }
    /// An eight sided marker.
    fn marker(&mut self, c: DVec3, r: f64) {
        let at = self.points.len() as i32;
        self.points.extend([DVec3::X, DVec3::Y, DVec3::NEG_X, DVec3::NEG_Y, DVec3::Z, DVec3::NEG_Z].map(|a| c + a * r));
        for k in 0..4 {
            self.face(at, &[k, (k + 1) % 4, 4]);
            self.face(at, &[(k + 1) % 4, k, 5]);
        }
    }
    fn mesh(self) -> PlugValue {
        PlugValue::Mesh(Some(Arc::new(if self.points.is_empty() { Mesh::new() } else { Mesh::from_polygons(&self.points, &self.sizes, &self.corners) })))
    }
}

#[derive(Default)]
struct Fireworks;

impl NodeBehavior for Fireworks {
    fn compute(&mut self, _ctx: &EvalContext, d: &mut NodeData) {
        let fps = crate::anim::fps().max(1e-3);
        let frame = d.float(TIME);
        let seed = d.int(SEED) as u64;
        // Gravity is down in the world, whichever way the group is turned.
        let inverse = d.matrix(WORLD_INVERSE);
        let down = inverse.transform_vector3(if crate::world::up_z() { DVec3::NEG_Z } else { DVec3::NEG_Y });
        let solid = d.bool(GEOMETRY);
        let (sides, thin) = if solid { (6, 1.0) } else { (3, 0.2) };

        let rockets: Vec<(usize, Rocket)> = d
            .elements(BURST_POSITION)
            .iter()
            .map(|(k, burst)| {
                let number = |a: usize| d.element_or(a, *k).scalar().unwrap_or(0.0);
                let launch_frame = number(LAUNCH_FRAME);
                let r = Rocket { launch: d.element_or(LAUNCH_POSITION, *k).as_vec3(), burst: burst.as_vec3(), launch_frame, burst_frame: number(BURST_FRAME).max(launch_frame + 1.0), color: number(BURST_COLOR) as i64 };
                (*k as usize, r)
            })
            .collect();
        let count_of = |a: usize| d.elements(a).iter().map(|(k, _)| *k as usize + 1).max().unwrap_or(0);
        let (n_sparks, n_trails) = (count_of(SPARK_COLORS), count_of(TRAIL_COLORS));
        let mut sparks: Vec<Shape> = (0..n_sparks).map(|_| Shape::default()).collect();
        let mut trails: Vec<Shape> = (0..n_trails).map(|_| Shape::default()).collect();

        let gravity = down * d.float(ROCKET_GRAVITY);
        let max_speed = d.float(MAX_SPEED);
        let fewest = d.float(MIN_COUNT).max(0.0);
        let most = d.float(MAX_COUNT).max(fewest);
        let spread = (d.float(SPREAD).max(0.0) as i64).min(n_sparks.saturating_sub(1) as i64 / 2);
        for (r, rocket) in &rockets {
            let id = *r as u64;
            // Aimed so that it is at its burst when it bursts.
            let flight = (rocket.burst_frame - rocket.launch_frame) / fps;
            let start = (rocket.burst - rocket.launch) / flight - gravity * (0.5 * flight);
            let since_burst = (frame - rocket.burst_frame) / fps;
            if n_sparks > 0 && since_burst >= 0.0 && since_burst < SPARK_LIFE.1 {
                let count = ((fewest + (most - fewest) * rand(seed, id, 0, 0)) as usize).min(MOST);
                let carried = start + gravity * flight;
                let (fall, drag) = (down * d.float(SPARKS_GRAVITY), d.float(SPARKS_DRAG).max(0.0));
                let (shortest, longest) = (d.float(SPARKS_MIN), d.float(SPARKS_MAX));
                for k in 1..=count as u64 {
                    let life = SPARK_LIFE.0 + (SPARK_LIFE.1 - SPARK_LIFE.0) * rand(seed, id, k, 1);
                    if since_burst >= life {
                        continue;
                    }
                    let way = any_way(rand(seed, id, k, 2), rand(seed, id, k, 3)) * rand(seed, id, k, 4).cbrt();
                    let (p, v) = thrown(rocket.burst, way * max_speed + carried, fall, drag, since_burst);
                    let speed = v.length();
                    let size = shortest.max(longest.min(speed * 0.05)) * (1.0 - smoothstep(0.9, 1.0, since_burst / life));
                    if size <= 1e-6 {
                        continue;
                    }
                    let off = (rand(seed, id, k, 5) * (spread * 2 + 1) as f64) as i64 - spread;
                    let color = (rocket.color + off).rem_euclid(n_sparks as i64) as usize;
                    sparks[color].cone(p, v.normalize_or(DVec3::Y), size, 0.1 * thin, sides);
                }
            }
            let rate = d.float(TRAIL_RATE);
            let since_launch = (frame - rocket.launch_frame) / fps;
            if n_trails > 0 && rate > 0.0 && since_launch >= 0.0 && since_launch < flight + TRAIL_LIFE.1 {
                let (fall, drag) = (down * d.float(TRAIL_GRAVITY), d.float(TRAIL_DRAG).max(0.0));
                let (shortest, longest) = (d.float(TRAIL_MIN), d.float(TRAIL_MAX));
                let first = ((since_launch - TRAIL_LIFE.1) * rate).ceil().max(0.0) as u64;
                let last = (since_launch.min(flight) * rate).floor() as u64;
                for k in first.max(last.saturating_sub(MOST as u64))..=last {
                    let out = k as f64 / rate;
                    let age = since_launch - out;
                    let life = TRAIL_LIFE.0 + (TRAIL_LIFE.1 - TRAIL_LIFE.0) * rand(seed, id, k, 11);
                    if age >= life {
                        continue;
                    }
                    let (from, _) = thrown(rocket.launch, start, gravity, 0.0, out);
                    let open = d.float(TRAIL_SPREAD).clamp(0.0, 1.0);
                    let way = (-down.normalize_or(DVec3::NEG_Y)).lerp(any_way(rand(seed, id, k, 12), rand(seed, id, k, 13)), open).normalize_or(DVec3::Y);
                    let (p, v) = thrown(from, way * d.float(TRAIL_SPEED), fall, drag, age);
                    let size = shortest.max(longest.min(v.length() * 5.0)) * (1.0 - smoothstep(0.5, 1.0, age / life));
                    if size <= 1e-6 {
                        continue;
                    }
                    let color = (rand(seed, id, k, 14) * n_trails as f64) as usize % n_trails;
                    trails[color].cone(p, v.normalize_or(DVec3::Y), size * 0.3, 0.05 * thin, sides);
                }
            }
        }
        let marks = |on: bool, at: fn(&Rocket) -> DVec3| {
            let mut s = Shape::default();
            if on {
                rockets.iter().for_each(|(_, r)| s.marker(at(r), 0.25));
            }
            s.mesh()
        };
        let (bursts, launches) = (marks(d.bool(SHOW_BURSTS), |r| r.burst), marks(d.bool(SHOW_LAUNCHES), |r| r.launch));
        let all = |list: Vec<Shape>| list.into_iter().enumerate().map(|(k, s)| (k as i32, s.mesh())).collect();
        d.set_output_elements(OUT_SPARKS, all(sparks));
        d.set_output_elements(OUT_TRAILS, all(trails));
        d.set_output(OUT_BURSTS, bursts);
        d.set_output(OUT_LAUNCHES, launches);
        d.set_output(OUT_SPARKS_EMISSION, PlugValue::Float(d.float(SPARKS_LIGHT) + d.float(SPARKS_GLOW)));
        d.set_output(OUT_TRAILS_EMISSION, PlugValue::Float(d.float(TRAIL_LIGHT) + d.float(TRAIL_GLOW)));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn many(mut a: AttrDef) -> AttrDef {
    a.flags |= flags::ARRAY;
    a
}

fn setting(&(name, def, switch, doc): &(&str, f64, bool, &str)) -> AttrDef {
    AttrDef { flags: STORED_FLAGS | flags::KEYABLE, ..if switch { bool_attr(name, def != 0.0, doc) } else { float_attr(name, def, doc, Some(0.0), None) } }
}

pub fn register_types() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        types::register_builtins();
        let number = |name: &str, def: f64, doc: &str| float_attr(name, def, doc, None, None);
        let place = |name: &str, doc: &str| many(vec3_attr(name, "", DVec3::ZERO, STORED_FLAGS, doc));
        let mesh = |name: &str, doc: &str| mesh_attr(name, "", flags::OUTPUT | flags::HIDDEN, doc);
        let mut attrs = vec![
            AttrDef { name: "time".into(), short_name: "tim".into(), ty: PlugType::Float, default_value: PlugValue::Float(0.0), flags: flags::INPUT | flags::HIDDEN, doc: "The frame: time1.outTime.".into(), ..Default::default() },
            matrix_attr("worldInverse", flags::INPUT | flags::HIDDEN, "The group's worldInverseMatrix: gravity stays down when the group is turned."),
            place("launchPosition", "Where each rocket is launched, in the group's space."),
            place("burstPosition", "Where each rocket bursts. There are as many rockets as bursts."),
            many(number("launchFrame", 1.0, "The frame each rocket is launched on.")),
            many(number("burstFrame", 30.0, "The frame each rocket bursts on.")),
            many(int_attr("burstColorIndex", "", 0, "Which of the spark colours each burst has.", Some(0.0))),
            place("sparkColor", "The colours the sparks were made with, one mesh and material each. The material's emission colour is the one that shows."),
            place("trailColor", "The same for the trails."),
            int_attr("seed", "", 1, "Another number, other sparks.", None),
            number("sparksGravity", 9.8, "Gravity on a burst's sparks."),
            number("sparksDrag", 2.0, "What slows a burst's sparks: more makes smaller bursts that hang longer."),
            number("trailGravity", 2.5, "Gravity on a trail's sparks."),
            number("trailDrag", 2.0, "What slows a trail's sparks."),
        ];
        attrs.extend(GROUP.iter().map(setting));
        attrs.extend([
            many(mesh("outSparks", "The bursts' sparks, a mesh for each colour.")),
            many(mesh("outTrails", "The trails' sparks, a mesh for each colour.")),
            mesh("outBurstPositions", "A marker at each burst, when they are shown."),
            mesh("outLaunchPositions", "A marker at each launch, when they are shown."),
            AttrDef { flags: flags::OUTPUT, ..number("outSparksEmission", 0.0, "How bright the sparks are: sparksIncandescence and sparksGlow. The materials' emission.") },
            AttrDef { flags: flags::OUTPUT, ..number("outTrailEmission", 0.0, "The same for the trails.") },
        ]);
        types::register_type(NodeType {
            name: TYPE.into(),
            icon: "sparkles".into(),
            doc: "Fireworks: rockets, their trails and their bursts, worked out from the time alone.".into(),
            own_attrs: attrs,
            create: Some(Arc::new(|| Box::new(Fireworks))),
            ..Default::default()
        })
        .expect(TYPE);
    });
}

// ---------------------------------------------------------------------------------------------------------------------
// Making one

/// A colour, and the shading group that has it when there is one already.
#[derive(Clone, Copy, Debug)]
pub struct Tint {
    pub rgb: DVec3,
    pub group: Option<NodeId>,
}

/// What an effect is made from.
#[derive(Clone, Debug)]
pub struct Plan {
    pub rockets: Vec<Rocket>,
    pub sparks: Vec<Tint>,
    pub trails: Vec<Tint>,
    pub seed: i64,
    /// sparksGravity, sparksDrag, trailGravity and trailDrag.
    pub forces: [f64; 4],
}

pub const FORCES: [f64; 4] = [9.8, 2.0, 2.5, 2.0];

/// Puts the effect under `group`: its node, and a mesh for each colour with a material where none is given. Returns the node.
pub fn build(s: &mut Session, group: NodeId, plan: &Plan) -> CmdResult<NodeId> {
    register_types();
    let base = s.graph.node(group).map(|n| n.name().to_string()).unwrap_or_default();
    let g = &mut s.graph;
    let node = g.create_node(&types::find(TYPE).expect(TYPE), &format!("{base}Effect"), NO_NODE, true)?;
    let at = |a: usize| PlugRef::new(node, a as i32);
    let rockets = |v: fn(&Rocket) -> PlugValue| plan.rockets.iter().map(v).collect::<Vec<_>>();
    g.set_elements(&at(LAUNCH_POSITION), &rockets(|r| PlugValue::Vec3(r.launch)))?;
    g.set_elements(&at(BURST_POSITION), &rockets(|r| PlugValue::Vec3(r.burst)))?;
    g.set_elements(&at(LAUNCH_FRAME), &rockets(|r| PlugValue::Float(r.launch_frame)))?;
    g.set_elements(&at(BURST_FRAME), &rockets(|r| PlugValue::Float(r.burst_frame)))?;
    g.set_elements(&at(BURST_COLOR), &rockets(|r| PlugValue::Int(r.color)))?;
    let colors = |t: &[Tint]| t.iter().map(|t| PlugValue::Vec3(t.rgb)).collect::<Vec<_>>();
    g.set_elements(&at(SPARK_COLORS), &colors(&plan.sparks))?;
    g.set_elements(&at(TRAIL_COLORS), &colors(&plan.trails))?;
    g.set_value(at(SEED), PlugValue::Int(plan.seed))?;
    for (k, v) in plan.forces.iter().enumerate() {
        g.set_value(at(SPARKS_GRAVITY + k), PlugValue::Float(*v))?;
    }
    for (k, row) in GROUP.iter().enumerate() {
        let has = g.node(group).and_then(|n| n.ty().attr_index(row.0));
        let a = match has {
            Some(a) => a,
            None => g.add_attr(group, AttrDef { flags: STORED_FLAGS | flags::KEYABLE | flags::USER, ..setting(row) })?,
        };
        g.connect(&PlugRef::new(group, a as i32), &at(SETTINGS + k), true)?;
    }
    let (group_path, node_path) = (g.path(group), g.path(node));
    let link = |s: &mut Session, from: String, to: String| s.run("connectAttr", json!({"args": [from, to], "force": true})).map(|_| ());
    link(s, "time1.outTime".into(), format!("{node_path}.time"))?;
    link(s, format!("{group_path}.worldInverseMatrix"), format!("{node_path}.worldInverse"))?;

    for (part, inside, out, tints, light) in [("BurstSparks", "BurstSparksGroup", OUT_SPARKS, &plan.sparks, "outSparksEmission"), ("RocketTrails", "TrailSparksGroup", OUT_TRAILS, &plan.trails, "outTrailEmission")] {
        let holder = s.graph.create_node(&types::find("transform").expect("transform"), &format!("{base}{inside}"), group, true)?;
        for (k, tint) in tints.iter().enumerate() {
            let (_, shape) = crate::dag::create_with_shape(&mut s.graph, "mesh", &format!("{base}{part}{k}"), holder)?;
            s.graph.connect(&PlugRef::element(node, out as i32, k as i32), &PlugRef::new(shape, crate::mesh_nodes::MeshNode::IN_MESH as i32), true)?;
            let sg = match tint.group {
                Some(sg) => sg,
                None => {
                    let mat = s.graph.create_node(&types::find("standardSurface").expect("standardSurface"), &format!("{base}{part}Color{k}"), NO_NODE, true)?;
                    let m = s.graph.path(mat);
                    // Only what it gives out: a lit surface would grey the colour.
                    s.run("setAttr", json!({"args": [format!("{m}.emissionColor"), tint.rgb.x, tint.rgb.y, tint.rgb.z]}))?;
                    for off in ["base", "specular"] {
                        s.run("setAttr", json!({"args": [format!("{m}.{off}"), 0]}))?;
                    }
                    link(s, format!("{node_path}.{light}"), format!("{m}.emission"))?;
                    crate::shading::group_of_material(&mut s.graph, mat, true)?.expect("a shading group")
                }
            };
            crate::shading::assign(&mut s.graph, sg, &[crate::object_sets::Member::object(shape)])?;
        }
    }
    for (name, out) in [("BurstPositions", OUT_BURSTS), ("LaunchPositions", OUT_LAUNCHES)] {
        let (_, shape) = crate::dag::create_with_shape(&mut s.graph, "mesh", &format!("{base}{name}"), group)?;
        s.graph.connect(&at(out), &PlugRef::new(shape, crate::mesh_nodes::MeshNode::IN_MESH as i32), true)?;
        let shape = s.graph.path(shape);
        // Markers are for the views, not for a render.
        for off in ["primaryVisibility", "castsShadows", "receiveShadows", "visibleInReflections", "visibleInRefractions"] {
            let _ = s.run("setAttr", json!({"args": [format!("{shape}.{off}"), 0]}));
        }
    }
    Ok(node)
}

fn colors(a: &Args, flag: &str) -> Vec<DVec3> {
    let list = a.get(flag).and_then(Value::as_array).cloned().unwrap_or_default();
    list.iter().filter_map(Value::as_array).filter(|c| c.len() >= 3).map(|c| DVec3::from_array([0, 1, 2].map(|k| c[k].as_f64().unwrap_or(0.0)))).collect()
}

/// `count` colours round the wheel from red back to red, as the reference's sparks have.
pub fn rainbow(count: usize) -> Vec<DVec3> {
    (0..count).map(|k| DVec3::from_array(crate::expression::hsv_rgb([k as f64 / (count.max(2) - 1) as f64, 1.0, 1.0]))).collect()
}

fn command(s: &mut Session, a: &Args) -> CmdResult {
    let whole = |name: &str, def: i64| a.int(name, def);
    let count = whole("rockets", 10);
    if !(1..=1000).contains(&count) {
        fail!("aztekFireworks: -rockets takes 1 to 1000");
    }
    let place = |name: &str, def: DVec3| a.vec3(name).map_or(def, DVec3::from_array);
    let (launch, center, extent) = (place("launchPosition", DVec3::ZERO), place("burstCenter", DVec3::new(0.0, 15.0, 0.0)), place("burstExtent", DVec3::new(10.0, 5.0, 10.0)));
    let (first, rate) = (a.float("firstLaunchFrame", 1.0), a.float("launchRate", 3.0));
    let (shortest, longest) = (a.float("minFlightTime", 20.0).max(1.0), a.float("maxFlightTime", 40.0));
    let longest = longest.max(shortest);
    if rate <= 0.0 {
        fail!("aztekFireworks: -launchRate must be more than 0");
    }
    let tints = |given: Vec<DVec3>, def: Vec<DVec3>| -> Vec<Tint> { if given.is_empty() { def } else { given }.into_iter().map(|rgb| Tint { rgb, group: None }).collect() };
    let many = |name: &str, def: i64| whole(name, def).clamp(1, 256) as usize;
    let sparks = tints(colors(a, "sparkColor"), rainbow(many("sparkColors", 32)));
    let trails = tints(colors(a, "trailColor"), vec![DVec3::new(1.0, 1.0, 0.5); many("trailColors", 5)]);
    let seed = whole("seed", 1);
    let fps = crate::anim::fps();
    let rockets = (0..count as u64)
        .map(|k| {
            let r = |c: u64| rand(seed as u64, k, 0, 20 + c);
            let launch_frame = (first + k as f64 * fps / rate).round();
            Rocket {
                launch,
                burst: center + extent * (DVec3::new(r(0), r(1), r(2)) - 0.5),
                launch_frame,
                burst_frame: (launch_frame + shortest + (longest - shortest) * r(3)).round(),
                color: (r(4) * sparks.len() as f64) as i64,
            }
        })
        .collect();
    let plan = Plan { rockets, sparks, trails, seed, forces: FORCES };
    let name = a.string("name", "");
    // time1, in a session no scene was opened in.
    crate::defaults::make(&mut s.graph);
    s.graph.open_chunk("Create Fireworks");
    let r = (|| -> CmdResult {
        let group = s.graph.create_node(&types::find("transform").expect("transform"), if name.is_empty() { "fireworks1" } else { &name }, NO_NODE, true)?;
        let node = build(s, group, &plan)?;
        // Bright enough to light what is near them, which the reference's materials did not.
        for (setting, def, switch, _) in GROUP {
            let v = match *setting {
                "sparksIncandescence" => a.float(setting, 3.0),
                "trailIncandescence" => a.float(setting, 2.0),
                _ if *switch => a.has(setting).then(|| a.bool(setting)).unwrap_or(*def != 0.0) as i64 as f64,
                _ => a.float(setting, *def),
            };
            if v != *def {
                let plug = format!("{}.{setting}", s.graph.path(group));
                s.run("setAttr", json!({"args": [plug, v]}))?;
            }
        }
        s.graph.select(&[group], SelectMode::Replace);
        Ok(json!([s.graph.path(group), s.graph.path(node)]))
    })();
    s.graph.close_chunk();
    r
}

/// The `fireworks` node of an effect's group.
pub fn node_of(g: &Graph, group: NodeId) -> Option<NodeId> {
    let a = g.node(group)?.ty().attr_index(GROUP[0].0)?;
    g.destinations(&PlugRef::new(group, a as i32)).into_iter().map(|p| p.node).find(|&n| g.node(n).is_some_and(|n| n.ty().name == TYPE))
}

pub fn register(c: &mut Commands<Session>) {
    register_types();
    let float = |name: &str, short: &str, doc: &str| f(name, short, ArgType::Float, doc);
    let mut cmd =
        Cmd::new(
            "aztekFireworks",
            "Makes fireworks: rockets launched one after another, their trails and their bursts, and the materials they are in. Effects > Fireworks and the fireworks procedure go through it. Returns [group, node]: the settings are on the group, the rockets on the node.",
            command,
        )
        .flag(f("name", "n", ArgType::String, "The group's name: fireworks1."))
        .flag(f("rockets", "nr", ArgType::Int, "How many rockets: 10."))
        .flag(f("sparkColors", "nsc", ArgType::Int, "How many colours the bursts use, round the colour wheel: 32."))
        .flag(f("trailColors", "ntc", ArgType::Int, "How many materials the trails use, pale yellow: 5."))
        .flag(f("sparkColor", "sc", ArgType::List, "A colour the bursts use in place of those. Given again for each.").multi(3))
        .flag(f("trailColor", "tc", ArgType::List, "A colour the trails use in place of those. Given again for each.").multi(3))
        .flag(f("launchPosition", "lp", ArgType::Vec3, "Where rockets are launched: 0 0 0."))
        .flag(f("burstCenter", "bc", ArgType::Vec3, "The middle of the box the bursts are in: 0 15 0."))
        .flag(f("burstExtent", "be", ArgType::Vec3, "That box's size: 10 5 10."))
        .flag(float("firstLaunchFrame", "flf", "The frame the first rocket is launched on: 1."))
        .flag(float("launchRate", "lr", "Rockets launched a second: 3."))
        .flag(float("minFlightTime", "mnf", "The fewest frames a rocket flies: 20."))
        .flag(float("maxFlightTime", "mxf", "The most frames a rocket flies: 40."))
        .flag(f("seed", "sd", ArgType::Int, "Another number, other fireworks: 1."));
    // The group's settings, each a flag of its name.
    for (k, (name, _, switch, doc)) in GROUP.iter().enumerate() {
        cmd = cmd.flag(f(name, SHORT[k], if *switch { ArgType::Bool } else { ArgType::Float }, doc));
    }
    c.register(cmd);
}
