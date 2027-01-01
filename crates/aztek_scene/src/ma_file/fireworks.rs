//! The reference's fireworks, read into Aztek's own (`crate::fireworks`). There they are particles whose expressions emit
//! the bursts, instancers that put cones on them, and the cones. Before the scene is built, the rockets are taken from
//! what the particles stored and the nodes that only made the effect, told by how they are connected, are dropped; the
//! group with its settings, the materials and their expressions stay, and so does anything else put in the group. Once it is built, the effect is made under the group.

use super::*;
use crate::fireworks::{Plan, Rocket, Tint, FORCES};

/// One effect found in a file, by the document's nodes.
#[derive(Debug)]
pub(super) struct Found {
    group: usize,
    rockets: Vec<Rocket>,
    /// Each colour, with the shading group its cone was in.
    sparks: Vec<(DVec3, Option<usize>)>,
    trails: Vec<(DVec3, Option<usize>)>,
    forces: [f64; 4],
}

/// A stored array: its count, then its numbers.
fn stored(n: &MaNode, names: &[&str]) -> Vec<f64> {
    let Some(set) = n.set_of(names) else { return Vec::new() };
    let nums: Vec<f64> = set.values.iter().filter_map(Tok::num).collect();
    nums.split_first().map(|(_, rest)| rest.to_vec()).unwrap_or_default()
}

/// The colours a rocket's particles list, by index.
fn listed(n: &MaNode, name: &str) -> BTreeMap<usize, DVec3> {
    let mut out = BTreeMap::new();
    for s in &n.sets {
        let [Seg { name: found, range: Some((a, _)) }] = s.path.as_slice() else { continue };
        let c: Vec<f64> = s.values.iter().filter_map(Tok::num).collect();
        if found == name && c.len() == 3 {
            out.insert(*a as usize, DVec3::new(c[0], c[1], c[2]));
        }
    }
    out
}

fn under(doc: &Doc, mut i: usize, group: usize) -> bool {
    while let Some(p) = doc.nodes[i].parent {
        if p == group {
            return true;
        }
        i = p;
    }
    false
}

/// The colours an instancer's cones have, in its order.
fn cones(doc: &Doc, instancer: usize, colors: &BTreeMap<usize, DVec3>) -> Vec<(DVec3, Option<usize>)> {
    let mut out: BTreeMap<usize, (DVec3, Option<usize>)> = colors.iter().map(|(k, c)| (*k, (*c, None))).collect();
    for c in doc.conns.iter().filter(|c| c.dst == instancer && matches!(plain_attr(&c.dst_attr).as_str(), "inh" | "inputHierarchy")) {
        let Some(k) = first_index(&c.dst_attr) else { continue };
        let group = doc.conns.iter().find(|s| doc.nodes[s.src].parent == Some(c.src) && doc.nodes[s.dst].ty == "shadingEngine").map(|s| s.dst);
        out.entry(k as usize).or_insert((DVec3::ONE, None)).1 = group;
    }
    out.into_values().collect()
}

/// The magnitudes of the gravity and the drag on some particles, or the ones a new effect has.
fn forces(doc: &Doc, particles: usize, or: [f64; 2]) -> [f64; 2] {
    let mut out = [0.0; 2];
    let mut any = false;
    for c in doc.conns.iter().filter(|c| c.dst == particles) {
        let n = &doc.nodes[c.src];
        let k = match n.ty.as_str() {
            "gravityField" => 0,
            "dragField" => 1,
            _ => continue,
        };
        out[k] = n.num(&["mag", "magnitude"]).unwrap_or(or[k]);
        any = true;
    }
    if any { out } else { or }
}

/// The groups the reference puts an effect's parts in, by how their names end. Nothing is connected to them.
const HOLDERS: [&str; 5] = ["RocketsGroup", "BurstSparksGroup", "BurstSparksColorCones", "TrailSparksGroup", "RocketTrailsColorCones"];

/// What makes one effect, found from its rockets by connection and never by name.
struct Parts {
    /// The instancers of the sparks and of the trails: each tells its particles how many cones it has.
    sparks: Option<usize>,
    trails: Option<usize>,
    /// Everything the effect does without once it is Aztek's.
    all: BTreeSet<usize>,
}

fn parts(doc: &Doc, rockets: usize, group: usize) -> Parts {
    let into = |dst: usize, ty: &str| doc.conns.iter().filter(|c| c.dst == dst && doc.nodes[c.src].ty == ty).map(|c| c.src).collect::<Vec<_>>();
    let out_of = |src: usize, ty: &str| doc.conns.iter().filter(|c| c.src == src && doc.nodes[c.dst].ty == ty).map(|c| c.dst).collect::<Vec<_>>();
    let shapes = |of: usize, ty: &str| (0..doc.nodes.len()).filter(|&i| doc.nodes[i].parent == Some(of) && doc.nodes[i].ty == ty).collect::<Vec<_>>();
    let mut all = BTreeSet::from([rockets]);
    let mut particles = BTreeSet::from([rockets]);

    // The rockets emit the trails.
    let emitters = out_of(rockets, "pointEmitter");
    let trailing: Vec<usize> = emitters.iter().flat_map(|&e| into(e, "particle")).filter(|&p| p != rockets).collect();
    let sparks = into(rockets, "instancer").first().copied();
    let trails = trailing.iter().flat_map(|&p| into(p, "instancer")).next();
    particles.extend(&trailing);
    particles.extend(sparks.iter().flat_map(|&i| into(i, "particle")));
    // The marks at the launch and burst positions.
    particles.extend(doc.conns.iter().filter(|c| c.src == rockets && doc.nodes[c.dst].ty == "particle" && matches!(plain_attr(&c.src_attr).as_str(), "launchPositionPP0" | "burstPositionPP0")).map(|c| c.dst));
    all.extend(&emitters);
    all.extend(&particles);
    all.extend(particles.iter().filter_map(|&p| doc.nodes[p].parent));

    // Their fields, unless one works on other particles too.
    for &p in &particles {
        for ty in ["gravityField", "dragField"] {
            all.extend(into(p, ty).into_iter().filter(|&f| out_of(f, "particle").iter().all(|q| particles.contains(q))));
        }
    }
    // The cones, made for the instancers. Any other thing put on the particles in their place stays, and so does a cone
    // another instancer has.
    let instancers = [sparks, trails];
    for i in instancers.into_iter().flatten() {
        all.insert(i);
        for cone in into(i, "transform") {
            let surfaces = shapes(cone, "nurbsSurface");
            let made = !surfaces.is_empty() && surfaces.iter().all(|&s| !into(s, "makeNurbCone").is_empty());
            if made && out_of(cone, "instancer").iter().all(|&o| instancers.contains(&Some(o))) {
                all.insert(cone);
                all.extend(surfaces);
            }
        }
    }
    // The locators: two to place the rockets by, and those that tell the rockets which way gravity goes.
    let mut locators: Vec<usize> = doc.conns.iter().filter(|c| c.dst == rockets && matches!(c.dst_attr.as_str(), "launchPositionManipMessage" | "burstPositionManipMessage")).map(|c| c.src).collect();
    for way in into(rockets, "plusMinusAverage") {
        for end in into(way, "transform") {
            locators.push(end);
            for hold in into(end, "pointConstraint") {
                all.insert(hold);
                locators.extend(into(hold, "transform"));
            }
        }
    }
    for l in locators {
        let marks = shapes(l, "locator");
        if !marks.is_empty() {
            all.insert(l);
            all.extend(marks);
        }
    }
    // The groups that hold them.
    for i in all.clone() {
        let mut at = doc.nodes[i].parent;
        while let Some(p) = at.filter(|&p| p != group) {
            if doc.nodes[p].ty == "transform" && HOLDERS.iter().any(|h| doc.nodes[p].name.ends_with(h)) {
                all.insert(p);
            }
            at = doc.nodes[p].parent;
        }
    }
    all.retain(|&i| under(doc, i, group));
    Parts { sparks, trails, all }
}

/// Takes the document's fireworks out of it.
pub(super) fn take(doc: &mut Doc) -> Vec<Found> {
    let mut found = Vec::new();
    let mut gone = vec![false; doc.nodes.len()];
    for r in 0..doc.nodes.len() {
        if doc.nodes[r].ty != "particle" || !doc.nodes[r].adds.iter().any(|a| a.long == "_fireworksRocket") {
            continue;
        }
        let Some(group) = doc.conns.iter().find(|c| c.dst == r && matches!(c.dst_attr.as_str(), "rocketsMessage")).map(|c| c.src) else { continue };
        let n = &doc.nodes[r];
        let points = |name: &str| stored(n, &[name]).chunks_exact(3).map(DVec3::from_slice).collect::<Vec<_>>();
        let (launch, burst) = (points("launchPositionPP0"), points("burstPositionPP0"));
        let (from, to, color) = (stored(n, &["launchFramePP0"]), stored(n, &["burstFramePP0"]), stored(n, &["burstColorIndex0"]));
        let rockets: Vec<Rocket> = (0..launch.len().min(burst.len()).min(from.len()).min(to.len()))
            .map(|k| Rocket { launch: launch[k], burst: burst[k], launch_frame: from[k], burst_frame: to[k], color: color.get(k).map_or(0, |c| *c as i64) })
            .collect();
        if rockets.is_empty() {
            continue;
        }
        let Parts { sparks, trails, all } = parts(doc, r, group);
        all.into_iter().for_each(|i| gone[i] = true);
        let fed_by = |i: usize| doc.conns.iter().find(|c| c.dst == i && doc.nodes[c.src].ty == "particle").map(|c| c.src);
        let mut both = [Vec::new(), Vec::new()];
        let mut pull = [[FORCES[0], FORCES[1]], [FORCES[2], FORCES[3]]];
        for (k, (inst, name)) in [(sparks, "fireworksColors"), (trails, "rocketTrailColors")].into_iter().enumerate() {
            let list = listed(n, name);
            both[k] = match inst {
                Some(i) => cones(doc, i, &list),
                None => list.into_values().map(|c| (c, None)).collect(),
            };
            if let Some(p) = inst.and_then(fed_by) {
                pull[k] = forces(doc, p, pull[k]);
            }
        }
        let [sparks, trails] = both;
        found.push(Found { group, rockets, sparks, trails, forces: [pull[0][0], pull[0][1], pull[1][0], pull[1][1]] });
    }
    if found.is_empty() {
        return found;
    }
    // A transform that something staying hangs from stays.
    for i in 0..doc.nodes.len() {
        if gone[i] {
            continue;
        }
        let mut at = doc.nodes[i].parent;
        while let Some(p) = at {
            gone[p] = false;
            at = doc.nodes[p].parent;
        }
    }
    // And the nodes that only fed those: the cones' makers, the expressions on the locators.
    loop {
        let more: Vec<usize> = (0..doc.nodes.len())
            .filter(|&i| !gone[i] && matches!(doc.nodes[i].ty.as_str(), "makeNurbCone" | "expression" | "plusMinusAverage"))
            .filter(|&i| {
                let mut out = doc.conns.iter().filter(|c| c.src == i && !matches!(plain_attr(&c.src_attr).as_str(), "msg" | "message")).peekable();
                out.peek().is_some() && out.all(|c| gone[c.dst])
            })
            .collect();
        if more.is_empty() {
            break;
        }
        more.into_iter().for_each(|i| gone[i] = true);
    }
    for (i, n) in doc.nodes.iter_mut().enumerate() {
        if gone[i] {
            n.ty = String::new();
            n.sets.clear();
            n.adds.clear();
        }
    }
    doc.conns.retain(|c| !gone[c.src] && !gone[c.dst]);
    found
}

impl Build<'_> {
    pub(super) fn make_fireworks(&mut self) {
        let doc = self.doc;
        // Aztek's own, saved: each mesh and the output it is.
        for c in doc.conns.iter().filter(|c| doc.nodes[c.src].ty == crate::fireworks::TYPE && doc.nodes[c.dst].ty == "mesh") {
            let (Some(src), Some(dst)) = (self.id(c.src), self.id(c.dst)) else { continue };
            let Some(a) = self.s.graph.node(src).and_then(|n| n.ty().attr_index(&plain_attr(&c.src_attr))) else { continue };
            let from = match first_index(&c.src_attr) {
                Some(k) => PlugRef::element(src, a as i32, k as i32),
                None => PlugRef::new(src, a as i32),
            };
            if let Err(e) = self.s.graph.connect(&from, &PlugRef::new(dst, MeshNode::IN_MESH as i32), true) {
                self.warnings.push(format!("{}: {e}", doc.nodes[c.dst].name));
            }
        }
        for f in &doc.fireworks {
            let Some(group) = self.id(f.group) else { continue };
            let tints = |list: &[(DVec3, Option<usize>)]| list.iter().map(|&(rgb, sg)| Tint { rgb, group: sg.and_then(|i| self.id(i)) }).collect::<Vec<_>>();
            let plan = Plan { rockets: f.rockets.clone(), sparks: tints(&f.sparks), trails: tints(&f.trails), seed: 1, forces: f.forces };
            if let Err(e) = crate::fireworks::build(self.s, group, &plan) {
                self.warnings.push(format!("{}: fireworks not made: {e}", doc.nodes[f.group].name));
            }
        }
    }
}
