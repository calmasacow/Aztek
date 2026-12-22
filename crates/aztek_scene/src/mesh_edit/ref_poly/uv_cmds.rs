//! UV commands under their reference names: polyMergeUV, polyMoveUV, polyLayoutUV, polyCopyUV, polyForceUV, polyPinUV,
//! polyContourProjection, and polyTransfer.

use std::collections::BTreeSet;

use aztek_geo::{colors, names, Index, Mesh};
use aztek_ops::{execute, fail, ArgType as T, CallSource, CmdResult, Commands};
use glam::{DVec2, DVec3};
use serde_json::{json, Value};

use super::*;
use crate::uv_ops::{self, Target, UvTopo};

/// The corners a UV target covers, with its faces' and its maps'.
fn corners_of(m: &Mesh, t: &Target, tp: &UvTopo) -> Vec<Index> {
    let faces = if t.whole { components::all_ids(m, K::Face) } else { t.faces.clone() };
    let mut out: BTreeSet<Index> = faces.iter().filter(|&&f| m.face_valid(f)).flat_map(|&f| m.face_corners(f)).collect();
    for &mp in &t.maps {
        if let Some(cs) = tp.maps.get(mp as usize) {
            out.extend(cs.iter().copied());
        }
    }
    out.into_iter().collect()
}

/// Canonical form of a polygon's vertex loop, up to cyclic rotation and reversal. Two faces with the same vertex set
/// but different boundary edges (for example A B C D E and A D B C E) get different keys.
fn canonical_face_loop(pts: &[Index]) -> Vec<Index> {
    if pts.is_empty() {
        return Vec::new();
    }
    let n = pts.len();
    let min = *pts.iter().min().unwrap();
    let cyclic = |start: usize, reversed: bool, k: usize| -> Index {
        let raw = if reversed { start + n - k } else { start + k };
        pts[if raw >= n { raw - n } else { raw }]
    };
    // Both orientations of the lexicographically smallest rotation start at an occurrence of the minimum vertex.
    // Compare those lazily and allocate only the winning loop, so an ordinary simple polygon is linear.
    let better = |(start, reversed): (usize, bool), (best_start, best_reversed): (usize, bool)| -> bool {
        for k in 0..n {
            let a = cyclic(start, reversed, k);
            let b = cyclic(best_start, best_reversed, k);
            if a != b {
                return a < b;
            }
        }
        false
    };
    let mut best: Option<(usize, bool)> = None;
    for reversed in [false, true] {
        for (start, &p) in pts.iter().enumerate() {
            if p != min {
                continue;
            }
            let candidate = (start, reversed);
            if best.is_none_or(|b| better(candidate, b)) {
                best = Some(candidate);
            }
        }
    }
    let (start, reversed) = best.unwrap();
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        out.push(cyclic(start, reversed, k));
    }
    out
}

/// Maps a source UV set onto a target mesh of the same topology, returning the target corners with their UVs.
/// Reordered faces or vertices and reversed corner order are matched by point position; identical indexing falls back
/// to the corner ids only after verifying each face's corners and vertices still correspond. None when the target's
/// topology, face sizes or face connectivity differ.
fn propagated_uv_corners(src: &Mesh, src_uv: &[[f32; 2]], dst: &Mesh) -> Option<Vec<(Index, [f32; 2])>> {
    let valid_faces = |m: &Mesh| -> Vec<Index> { (0..m.face_capacity()).filter(|&f| m.face_valid(f)).collect() };
    let (sf, df) = (valid_faces(src), valid_faces(dst));
    if sf.len() != df.len() {
        return None;
    }
    let mut sc: Vec<usize> = sf.iter().map(|&f| src.face_corners(f).len()).collect();
    let mut dc: Vec<usize> = df.iter().map(|&f| dst.face_corners(f).len()).collect();
    sc.sort_unstable();
    dc.sort_unstable();
    if sc != dc {
        return None;
    }
    let valid_points = |m: &Mesh| -> Vec<Index> { (0..m.point_capacity()).filter(|&p| m.point_valid(p)).collect() };
    let (sp, dp) = (valid_points(src), valid_points(dst));
    if sp.len() != dp.len() {
        return None;
    }
    // Try matching points by object-space position: handles a target whose vertices or faces were reordered/reversed.
    let mut lo = DVec3::splat(f64::MAX);
    let mut hi = DVec3::splat(f64::MIN);
    for &p in &sp {
        let q = src.position(p);
        lo = lo.min(q);
        hi = hi.max(q);
    }
    let extent = (hi - lo).length().max(1.0);
    let eps2 = (extent * 1e-5).max(1e-5).powi(2);
    let mut point_map: Vec<Option<Index>> = vec![None; dst.point_capacity() as usize];
    let mut used = BTreeSet::new();
    let mut all_matched = true;
    for &p in &dp {
        let q = dst.position(p);
        let mut hit: Option<Index> = None;
        for &s in &sp {
            let r = src.position(s);
            if (q - r).length_squared() <= eps2 {
                if hit.is_some() {
                    hit = Some(aztek_geo::INVALID);
                    break;
                }
                hit = Some(s);
            }
        }
        match hit {
            Some(s) if s != aztek_geo::INVALID && used.insert(s) => point_map[p as usize] = Some(s),
            _ => {
                all_matched = false;
                break;
            }
        }
    }
    if all_matched && used.len() == sp.len() {
        // Every point has a unique positional partner. That confirms the vertex correspondence, so a face that
        // cannot be matched against the source means the topology genuinely differs: reject rather than falling
        // back to raw corner indices.
        let mut src_face_of: std::collections::BTreeMap<Vec<Index>, Index> = Default::default();
        for &f in &sf {
            let pts: Vec<Index> = src.face_corners(f).into_iter().map(|c| src.corner_point(c)).collect();
            if src_face_of.insert(canonical_face_loop(&pts), f).is_some() {
                return None;
            }
        }
        let mut out = Vec::new();
        let mut matched_src_faces = BTreeSet::new();
        for &f in &df {
            let pts: Vec<Index> = dst
                .face_corners(f)
                .into_iter()
                .map(|c| point_map.get(dst.corner_point(c) as usize).copied().flatten())
                .collect::<Option<Vec<Index>>>()?;
            let &sf_id = src_face_of.get(&canonical_face_loop(&pts))?;
            if !matched_src_faces.insert(sf_id) {
                return None;
            }
            let sc = src.face_corners(sf_id);
            for c in dst.face_corners(f) {
                let sp = point_map.get(dst.corner_point(c) as usize).copied().flatten()?;
                let &src_c = sc.iter().find(|&&k| src.corner_point(k) == sp)?;
                out.push((c, *src_uv.get(src_c as usize)?));
            }
        }
        if matched_src_faces.len() != sf.len() {
            return None;
        }
        out.sort_unstable_by_key(|x| x.0);
        return Some(out);
    }
    // Same indexing: the common case of two identical meshes; still requires matching faces, corners, vertex
    // correspondence on every face and counts. A different triangulation can share capacities, counts and face
    // sizes, so compare each face's corners and their points before trusting raw corner ids.
    if dst.face_capacity() != src.face_capacity() || dst.point_capacity() != src.point_capacity() {
        return None;
    }
    for f in 0..dst.face_capacity() {
        if dst.face_valid(f) != src.face_valid(f) {
            return None;
        }
        if !dst.face_valid(f) {
            continue;
        }
        let (dc, sc) = (dst.face_corners(f), src.face_corners(f));
        if dc != sc {
            return None;
        }
        for &c in &dc {
            if dst.corner_point(c) != src.corner_point(c) {
                return None;
            }
        }
    }
    let mut out = Vec::new();
    for f in 0..dst.face_capacity() {
        if !dst.face_valid(f) {
            continue;
        }
        for c in dst.face_corners(f) {
            out.push((c, *src_uv.get(c as usize)?));
        }
    }
    out.sort_unstable_by_key(|x| x.0);
    Some(out)
}

pub(super) fn register(c: &mut Commands<Session>) {
    c.register(with_table(
        Cmd::new(
            "polyMoveUV",
            "Move UVs: -t -tu -tv, -ra degrees, -s -su -sv, about -pvt. Returns the node.",
            |s, a| {
                let two = |flag: &str, x: &str, y: &str, def: f64| -> DVec2 {
                    let list: Vec<f64> = a.get(flag).and_then(Value::as_array).map(|v| v.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
                    DVec2::new(a.float(x, list.first().copied().unwrap_or(def)), a.float(y, list.get(1).copied().unwrap_or(def)))
                };
                let (t, sc, pv) = (two("translate", "translateU", "translateV", 0.0), two("scale", "scaleU", "scaleV", 1.0), two("pivot", "pivotU", "pivotV", 0.0));
                let angle = a.float("rotationAngle", 0.0);
                uv_ops::each_with_soft_seeds(s, a, "polyMoveUV", "Move UVs", "polyMoveUV", |m, target, tp, seeds| {
                    let corners = corners_of(m, target, tp);
                    let (affected, weights) = uv_ops::soft_corner_weights(m, tp, &corners, seeds);
                    uv_ops::transform_weighted(m, &affected, Some(&weights), t, sc, angle, pv);
                })
            },
        )
        .flag(fl("translate", "t", T::List, Value::Null, "U and V offset."))
        .flag(fl("scale", "s", T::List, Value::Null, "U and V scale."))
        .flag(fl("pivot", "pvt", T::List, Value::Null, "U and V pivot.")),
        "polyMoveUV",
        &[],
    ));
    c.register(ref_cmd(
        "polyMergeUV",
        "Merge UVs closer than -d into one, where they share a vertex. Returns the node.",
        &[("distance", json!(0.0))],
        |s, a| {
            let d = a.float("distance", 0.0).max(1e-7);
            uv_ops::each(s, a, "polyMergeUV", "Merge UVs", "polyMergeUV", move |m, target, tp| {
                let corners = corners_of(m, target, tp);
                let mut by_point: std::collections::BTreeMap<Index, Vec<Index>> = Default::default();
                for &c in &corners {
                    by_point.entry(m.corner_point(c)).or_default().push(c);
                }
                let name = names::uv(0);
                let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(name.as_str());
                for group in by_point.values() {
                    let mut used = vec![false; group.len()];
                    for i in 0..group.len() {
                        if used[i] {
                            continue;
                        }
                        let (mut su, mut sv, mut n) = (0.0f64, 0.0f64, 0.0f64);
                        let mut members = Vec::new();
                        let base = uv[group[i] as usize];
                        for (j, &c) in group.iter().enumerate() {
                            let q = uv[c as usize];
                            let dist = ((q[0] - base[0]) as f64).hypot((q[1] - base[1]) as f64);
                            if !used[j] && dist <= d {
                                used[j] = true;
                                su += q[0] as f64;
                                sv += q[1] as f64;
                                n += 1.0;
                                members.push(c);
                            }
                        }
                        for c in members {
                            uv[c as usize] = [(su / n) as f32, (sv / n) as f32];
                        }
                    }
                }
            })
        },
    ));
    c.register(ref_cmd(
        "polyLayoutUV",
        "Pack UV shells into 0 to 1: -ps percent space between them, -rbf 0 keeps them unturned. Returns the node.",
        &[("percentageSpace", json!(0.2)), ("rotateForBestFit", json!(1))],
        |s, a| {
            let spacing = (a.float("percentageSpace", 0.2) / 100.0).max(0.002);
            let rotate = a.int("rotateForBestFit", 1) != 0;
            uv_ops::each(s, a, "polyLayoutUV", "Layout", "polyLayoutUV", move |m, target, tp| {
                let faces = uv_ops::target_faces(m, target, tp);
                let shells = uv_ops::shells_of(tp, &faces).concat();
                uv_ops::layout(m, &shells, spacing * 2.0, rotate);
            })
        },
    ));
    extend(c, "polyFlipUV", "polyFlipUV", &[], |_, _| None);
    c.register(ref_cmd(
        "polyCopyUV",
        "Copy the UVs of the faces given from one UV set to another: -uvi the set to read, -uvs the set to write (both the \
         current one by default), -cnm making -uvs when the mesh hasn't got it. Returns the node.",
        &[],
        |s, a| {
            let from_flag = a.string("uvSetNameInput", "");
            let to_flag = a.string("uvSetName", "");
            let create_new = a.bool("createNewMap");
            uv_ops::each(s, a, "polyCopyUV", "Copy UVs", "polyCopyUV", move |m, target, tp| {
                let corners = corners_of(m, target, tp);
                let from = if from_flag.is_empty() { crate::uv_sets::current(m) } else { from_flag.clone() };
                let to = if to_flag.is_empty() { crate::uv_sets::current(m) } else { to_flag.clone() };
                let Some(layer) = crate::uv_sets::layer(m, &from) else { return };
                let src: Vec<[f32; 2]> = m.corner_attrs().get::<[f32; 2]>(&layer).to_vec();
                if crate::uv_sets::layer(m, &to).is_none() {
                    if !create_new {
                        return;
                    }
                    crate::uv_sets::create(m, &to);
                }
                let Some(name) = crate::uv_sets::layer(m, &to) else { return };
                let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(name.as_str());
                for c in corners {
                    if let Some(v) = src.get(c as usize) {
                        uv[c as usize] = *v;
                    }
                }
            })
        },
    ));
    c.register(
        Cmd::new(
            "texPropagateUVSet",
            "Copy a UV set's UVs to target meshes that do not have a set of that name yet, creating it there and making it current. -uvSet names the set; -source names the mesh to copy from (the first target with the set by default). Returns the target meshes changed.",
            |s, a| {
                let set_name = a.string("uvSet", "");
                if set_name.is_empty() {
                    fail!("texPropagateUVSet: name the UV set with -uvSet");
                }
                let sources = uv_ops::targets(s, a, "texPropagateUVSet")?;
                let mut target_ids: Vec<NodeId> = sources.keys().copied().collect();
                let requested_source = a.string("source", "");
                s.graph.evaluate();
                let source_id = if !requested_source.is_empty() {
                    let id = crate::mesh_edit::mesh_arg(&s.graph, &requested_source, "texPropagateUVSet")?;
                    Some(id)
                } else {
                    target_ids.iter().copied().find(|&id| {
                        crate::modifiers::cage(&mut s.graph, id).is_some_and(|m| crate::uv_sets::all(&m).iter().any(|n| n == &set_name))
                    })
                };
                let Some(source_id) = source_id else { fail!("texPropagateUVSet: no mesh has UV set {set_name}") };
                s.graph.evaluate();
                let src_mesh = crate::modifiers::cage(&mut s.graph, source_id).map(|m| (*m).clone()).ok_or_else(|| aztek_ops::CommandError::new("texPropagateUVSet: source is not a mesh"))?;
                let Some(src_layer_name) = crate::uv_sets::layer(&src_mesh, &set_name) else { fail!("texPropagateUVSet: source has no UV set {set_name}") };
                let src_uv: Vec<[f32; 2]> = src_mesh.corner_attrs().get::<[f32; 2]>(src_layer_name.as_str()).to_vec();
                // Resolve every target read-only first: a target that already has the set is skipped without touching
                // its history or mesh, and topology mismatches are skipped with a warning rather than corrupting UVs.
                let targets_and_cages: Vec<(NodeId, Mesh)> = target_ids
                    .drain(..)
                    .filter(|&target| target != source_id)
                    .filter_map(|target| crate::modifiers::cage(&mut s.graph, target).map(|m| (target, (*m).clone())))
                    .collect();
                let mut work = Vec::new();
                for (target, cage) in targets_and_cages {
                    if crate::uv_sets::all(&cage).iter().any(|n| n == &set_name) {
                        continue;
                    }
                    let Some(corners) = propagated_uv_corners(&src_mesh, &src_uv, &cage) else {
                        log::warn!(
                            "texPropagateUVSet: {} does not share topology with the source; skipped",
                            crate::components::display_path(&s.graph, crate::dag::transform_of(&s.graph, target))
                        );
                        continue;
                    };
                    let uv: Vec<Value> = corners.iter().map(|(c, p)| json!([c, p[0], p[1]])).collect();
                    let action = json!({"op": "copySet", "set": set_name, "uv": uv});
                    work.push((target, action));
                }
                let mut changed = Vec::new();
                if work.is_empty() {
                    return Ok(Value::Array(changed));
                }
                let g = &mut s.graph;
                g.open_chunk("Propagate UV Set");
                let result = (|| -> CmdResult<()> {
                    let mut updated_history = false;
                    for (target, action) in work {
                        // Keep existing history: append the copy to the nearest history node's uvState when there is
                        // one, or add a createUVSet node above the chain when history can record. Only a mesh with no
                        // history at all is changed directly.
                        let top = crate::history::history_of(g, target)
                            .into_iter()
                            .find(|&id| g.node(id).is_some_and(|n| n.ty().attr_index("uvState").is_some()));
                        if let Some(h) = top {
                            let idx = g
                                .node(h)
                                .and_then(|n| n.ty().attr_index("uvState"))
                                .ok_or_else(|| aztek_ops::CommandError::new("texPropagateUVSet: history node cannot hold UV set state"))?;
                            let old = g.node(h).map(|n| n.data().string(idx).to_string()).unwrap_or_default();
                            let next = crate::history::push_uv_state(&old, &action);
                            g.set_value(crate::plug::PlugRef::new(h, idx as i32), crate::plug::PlugValue::String(next))?;
                            updated_history = true;
                        } else if crate::history::can_record(g, target) || !crate::history::history_of(g, target).is_empty() {
                            let op = crate::history::op("createUVSet").ok_or_else(|| aztek_ops::CommandError::new("texPropagateUVSet: no createUVSet history op"))?;
                            let mut args = aztek_ops::Args { positional: Vec::new(), flags: Default::default() };
                            args.flags.insert("create".into(), json!(true));
                            args.flags.insert("uvSet".into(), json!(set_name));
                            let h = crate::history::insert(g, target, &op, &args, &[], None)?;
                            let idx = g
                                .node(h)
                                .and_then(|n| n.ty().attr_index("uvState"))
                                .ok_or_else(|| aztek_ops::CommandError::new("texPropagateUVSet: createUVSet node cannot hold UV set state"))?;
                            let next = crate::history::push_uv_state("", &action);
                            g.set_value(crate::plug::PlugRef::new(h, idx as i32), crate::plug::PlugValue::String(next))?;
                            updated_history = true;
                        } else {
                            // No history to preserve (construction history off or a non-recordable mesh).
                            let base = crate::mesh_edit::base_plug(g, target)?;
                            let mut m = crate::mesh_edit::base_mesh(g, &base);
                            let state = Value::Array(vec![action]).to_string();
                            crate::history::apply_uv_state(&mut m, &state);
                            g.set_value(base, crate::plug::PlugValue::Mesh(Some(std::sync::Arc::new(m))))?;
                        }
                        changed.push(json!(crate::components::display_path(g, crate::dag::transform_of(g, target))));
                    }
                    if updated_history {
                        let _ = g.evaluate();
                    }
                    Ok(())
                })();
                g.close_chunk();
                result?;
                Ok(Value::Array(changed))
            },
        )
        .positional("target meshes (the selection when none)")
        .flag(fl("uvSet", "uvs", T::String, Value::String(String::new()), "The UV set to propagate."))
        .flag(fl("source", "src", T::String, Value::String(String::new()), "The mesh whose UV set values are copied.")),
    );
    c.register(ref_cmd(
        "polyForceUV",
        "Change UVs in place: -u gives each face round the UVs its own (UV > Split), -fh -fv flip about their middle, -uni gives each face all of 0 to 1, -nor \"transform\" or \"unitize\" fits them. Returns the node.",
        &[],
        |s, a| {
            let (fh, fv) = (a.bool("flipHorizontal"), a.bool("flipVertical"));
            let unitize = a.bool("unitize") || a.string("normalize", "") == "unitize";
            let fit = a.string("normalize", "") == "transform";
            let unshare = a.bool("unshare");
            uv_ops::each(s, a, "polyForceUV", "Force UVs", "polyForceUV", move |m, target, tp| {
                let corners = corners_of(m, target, tp);
                if unshare {
                    // Each face round the UVs gets its own: the face edges at their corners are cut.
                    let mut edges: Vec<Index> = corners.iter().flat_map(|&k| [m.corner_edge(k), m.corner_edge(m.corner_prev(k))]).collect();
                    edges.sort_unstable();
                    edges.dedup();
                    uv_ops::cut(m, &edges);
                    return;
                }
                let name = names::uv(0);
                if unitize {
                    let faces = uv_ops::target_faces(m, target, tp);
                    // Each face a shell of its own.
                    let edges: Vec<Index> = faces.iter().flat_map(|&f| m.face_corners(f)).map(|k| m.corner_edge(k)).collect();
                    uv_ops::cut(m, &edges);
                    for f in faces {
                        let cs = m.face_corners(f);
                        let n = cs.len() as f64;
                        let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(name.as_str());
                        for (i, &k) in cs.iter().enumerate() {
                            let a = std::f64::consts::TAU * (i as f64 / n) + std::f64::consts::FRAC_PI_4 * 5.0;
                            uv[k as usize] = [(0.5 + a.cos() * std::f64::consts::FRAC_1_SQRT_2) as f32, (0.5 + a.sin() * std::f64::consts::FRAC_1_SQRT_2) as f32];
                        }
                    }
                    return;
                }
                let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(name.as_str());
                let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
                for &k in &corners {
                    for i in 0..2 {
                        lo[i] = lo[i].min(uv[k as usize][i]);
                        hi[i] = hi[i].max(uv[k as usize][i]);
                    }
                }
                for &k in &corners {
                    let q = &mut uv[k as usize];
                    if fh {
                        q[0] = lo[0] + hi[0] - q[0];
                    }
                    if fv {
                        q[1] = lo[1] + hi[1] - q[1];
                    }
                    if fit {
                        for i in 0..2 {
                            q[i] = (q[i] - lo[i]) / (hi[i] - lo[i]).max(1e-6);
                        }
                    }
                }
            })
        },
    ));
    c.register(ref_cmd(
        "polyContourProjection",
        "Contour stretch: fits UVs of a run of quads across 0 to 1 by their arc lengths along the rows, from the faces' own order. -ps accepted. Returns the node.",
        &[],
        |s, a| {
            let names = uv_ops::target_object_names(s, a, "polyContourProjection")?;
            let restore = uv_ops::enter_named_uv_set(s, a, "polyContourProjection", &names)?;
            let r = uv_ops::each(s, a, "polyContourProjection", "Contour Projection", "polyContourProj", move |m, target, tp| {
                let faces = uv_ops::target_faces(m, target, tp);
                uv_ops::project_faces(m, &faces, aztek_uv::project::Projection::Planar, aztek_uv::project::ProjectAxis::BestFit);
                uv_ops::unfold(m, &faces);
            });
            uv_ops::leave_named_uv_set(s, restore);
            r
        },
    ));
    c.register(ref_cmd(
        "polyPinUV",
        "Pin UVs so transforms, unfold and relaxation hold them: -v 1 pins, 0 unpins, partial weights paint a gradient; -op 2 unpins all; -unp inverts the selected UVs' pinning. Records a polyPinUV history node.",
        &[],
        |s, a| {
            let value = match a.get("value") {
                Some(Value::Array(l)) => l.first().and_then(Value::as_f64).unwrap_or(1.0),
                Some(v) => v.as_f64().unwrap_or(1.0),
                None => 1.0,
            } as f32;
            let targets = uv_ops::targets(s, a, "polyPinUV")?;
            let clear = a.int("operation", 0) == 2;
            let unpinned = a.bool("unpinned");
            let g = &mut s.graph;
            g.open_chunk("Pin UVs");
            let r = (|| -> CmdResult<()> {
                for (n, t) in targets {
                    let base = crate::mesh_edit::base_plug(g, n)?;
                    let mut m = crate::mesh_edit::base_mesh(g, &base);
                    let tp = uv_ops::topo(&m);
                    let corners = corners_of(&m, &t, &tp);
                    let layer = m.corner_attrs_mut().get_or_add::<f32>("uvPin");
                    if clear {
                        layer.iter_mut().for_each(|x| *x = 0.0);
                    } else if unpinned {
                        let set: BTreeSet<Index> = corners.iter().copied().collect();
                        for (i, x) in layer.iter_mut().enumerate() {
                            if !set.contains(&(i as Index)) {
                                *x = value;
                            }
                        }
                    } else {
                        for k in corners {
                            layer[k as usize] = value;
                        }
                    }
                    g.set_value(base, crate::plug::PlugValue::Mesh(Some(std::sync::Arc::new(m))))?;
                }
                Ok(())
            })();
            g.close_chunk();
            r?;
            Ok(Value::Null)
        },
    ).flag(aztek_ops::FlagDef::new(
        "allSelected",
        "all",
        T::Bool,
        Value::Null,
        "The Pin UVs option box passes it; the selected UVs are pinned either way.",
    )));
    c.register(ref_cmd(
        "polyTransfer",
        "Copy from another mesh of the same topology, -ao names it: -uv UVs (on by default), -v vertices, -vc colours. UVs go through a polyTransfer node; vertices and \
         colours change the mesh directly. Returns the node when there is one.",
        &[("uvSets", json!(true)), ("vertices", json!(false)), ("vertexColor", json!(false))],
        |s, a| {
            let from = a.string("alternateObject", "");
            if from.is_empty() {
                fail!("polyTransfer: name the other mesh with -ao");
            }
            let g = &mut s.graph;
            let source = crate::mesh_edit::mesh_arg(g, &from, "polyTransfer")?;
            let Some(src) = crate::modifiers::cage(g, source) else { fail!("polyTransfer: {from} has no mesh") };
            let (want_v, want_c, want_uv) = (a.bool("vertices"), a.bool("vertexColor"), on(a, "uvSets", true));
            let name = names::uv(0);
            let src_uv: Vec<[f32; 2]> = src.corner_attrs().get::<[f32; 2]>(name.as_str()).to_vec();
            let out = if want_uv {
                let src_uv = src_uv.clone();
                uv_ops::each(s, a, "polyTransfer", "Transfer", "polyTransfer", move |m, _t, _tp| {
                    let uv = m.corner_attrs_mut().get_or_add::<[f32; 2]>(names::uv(0).as_str());
                    let n = uv.len().min(src_uv.len());
                    uv[..n].copy_from_slice(&src_uv[..n]);
                })?
            } else {
                Value::Null
            };
            if want_v || want_c {
                let targets = uv_ops::targets(s, a, "polyTransfer")?;
                for n in targets.into_keys() {
                    if want_v {
                        let pts: Vec<Value> = (0..src.point_capacity()).filter(|&p| src.point_valid(p)).map(|p| {
                            let q = src.position(p);
                            json!([q.x, q.y, q.z])
                        }).collect();
                        let path = components::display_path(&s.graph, n);
                        execute(s, "setMeshPoints", &json!({"args": [path], "points": pts}), CallSource::Script)?;
                    }
                    if want_c {
                        let g = &mut s.graph;
                        let base = crate::mesh_edit::base_plug(g, n)?;
                        let mut m = crate::mesh_edit::base_mesh(g, &base);
                        for set in colors::sets(&src) {
                            let vals = colors::values(&src, &set).to_vec();
                            colors::add_white(&mut m, &set);
                            let layer = colors::values_mut(&mut m, &set);
                            let k = layer.len().min(vals.len());
                            layer[..k].copy_from_slice(&vals[..k]);
                        }
                        g.set_value(base, crate::plug::PlugValue::Mesh(Some(std::sync::Arc::new(m))))?;
                    }
                }
            }
            Ok(out)
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_face_loop_handles_large_and_reordered_polygons() {
        let n = 10_000usize;
        let forward: Vec<Index> = (0..n as Index).collect();
        let canonical = canonical_face_loop(&forward);
        assert_eq!(canonical, forward);

        let mut rotated = forward.clone();
        rotated.rotate_left(4321);
        assert_eq!(canonical_face_loop(&rotated), canonical);

        let reversed: Vec<Index> = forward.iter().rev().copied().collect();
        assert_eq!(canonical_face_loop(&reversed), canonical);

        // Same vertex set in a different boundary order (the pentagon case) is not the same key.
        let pentagon: [Index; 5] = [0, 1, 2, 3, 4];
        let other: [Index; 5] = [0, 3, 1, 2, 4];
        assert_ne!(canonical_face_loop(&pentagon), canonical_face_loop(&other));

        // Repeated minimum values keep the canonical cyclic rotation.
        let repeated: [Index; 4] = [0, 2, 0, 1];
        assert_eq!(canonical_face_loop(&repeated), vec![0, 1, 0, 2]);
    }
}
