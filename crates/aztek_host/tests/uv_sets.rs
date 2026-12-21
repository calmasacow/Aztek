//! UV sets: made, copied, renamed and deleted by polyUVSet, each with its own UVs and seams, kept in a scene file.

use aztek_host::Core;
use serde_json::json;

#[test]
fn each_set_has_its_own_uvs_and_seams() {
    let mut c = Core::new();
    c.mel("polyCube -n box;");
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1"]));
    let (uvs, shells) = (c.mel("polyEvaluate -uv box;"), c.mel("polyEvaluate -us box;"));
    assert_eq!(c.mel("polyUVSet -cr -uvs \"lightmap\" box;"), json!(["lightmap"]));
    // An unnamed set gets the next free name, and so does a second.
    assert_eq!(c.mel("polyUVSet -cr box;"), json!(["uvSet1"]));
    assert_eq!(c.mel("polyUVSet -cr box;"), json!(["uvSet2"]));
    assert_eq!(c.mel("polyUVSet -cp -uvs \"map1\" -nuv \"copy\" box;"), json!(["copy"]));
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "lightmap", "uvSet1", "uvSet2", "copy"]));

    c.mel("polyUVSet -cuv -uvs \"lightmap\" box;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["lightmap"]));
    c.mel("polyAutoProjection box.f[0:5];");
    assert_eq!(c.mel("polyEvaluate -us box;"), json!(6));
    // The first set is as it was: its UVs and where they are cut.
    c.mel("polyUVSet -cuv -uvs \"map1\" box;");
    assert_eq!(c.mel("polyEvaluate -uv box;"), uvs);
    assert_eq!(c.mel("polyEvaluate -us box;"), shells);
    c.mel("polyUVSet -cuv -uvs \"copy\" box;");
    assert_eq!(c.mel("polyEvaluate -us box;"), shells, "a copy is cut where its source is");
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["map1"]));

    c.mel("polyUVSet -rn -uvs \"copy\" -nuv \"second\" box;");
    assert!(c.mel_checked("polyUVSet -rn -uvs \"nope\" -nuv \"x\" box;").is_err());
    assert!(c.mel_checked("polyUVSet -cuv -uvs \"nope\" box;").is_err());
    c.mel("polyUVSet -d -uvs \"uvSet1\" box; polyUVSet -d -uvs \"uvSet2\" box;");
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "lightmap", "second"]));
    // The order does not follow the current set.
    c.mel("polyUVSet -cuv -uvs \"second\" box;");
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "lightmap", "second"]));

    // A scene file keeps every set, its name, the order and the current one.
    let file = std::env::temp_dir().join(format!("aztek_uv_sets_{}.ma", std::process::id()));
    let path = file.to_string_lossy().replace('\\', "/");
    c.mel("polyUVSet -cuv -uvs \"lightmap\" box;");
    c.mel(&format!("file -rename \"{path}\"; file -save -type \"mayaAscii\";"));
    c.mel(&format!("file -f -open \"{path}\";"));
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "lightmap", "second"]));
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["lightmap"]));
    assert_eq!(c.mel("polyEvaluate -us box;"), json!(6));
    c.mel("polyUVSet -cuv -uvs \"map1\" box;");
    assert_eq!(c.mel("polyEvaluate -uv box;"), uvs);
    assert_eq!(c.mel("polyEvaluate -us box;"), shells);
    // An evaluation between an edit and its undo left the edit on a mesh read from a file.
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["lightmap"]));
    c.mel("polyTriangulate box;");
    assert_eq!(c.mel("polyEvaluate -f box;"), json!(12));
    c.mel("undo;");
    assert_eq!(c.mel("polyEvaluate -f box;"), json!(6));
    let _ = std::fs::remove_file(file);
}

#[test]
fn switching_uv_sets_does_not_add_create_uv_set_history_nodes() {
    let mut c = Core::new();
    c.mel("polyCube -n box;");
    // Creating a set and duplicating it record createUVSet nodes.
    c.mel("polyUVSet -create -uvSet \"second\" box;");
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1"]));
    c.mel("polyUVSet -copy -uvSet \"map1\" -newUVSet \"copy\" box;");
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1", "createUVSet2"]));
    // Switching between existing sets only changes the current set: no new history node, undo still works.
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["map1"]));
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" box;");
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1", "createUVSet2"]));
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["second"]));
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["map1"]));
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1", "createUVSet2"]));
    c.mel("redo;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["second"]));
    c.mel("polyUVSet -currentUVSet -uvSet \"map1\" box;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["map1"]));
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1", "createUVSet2"]));
    // Renaming and deleting are state changes too, not new createUVSet nodes.
    c.mel("polyUVSet -rename -uvSet \"copy\" -newUVSet \"renamed\" box;");
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "second", "renamed"]));
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1", "createUVSet2"]));
    c.mel("polyUVSet -delete -uvSet \"renamed\" box;");
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "second"]));
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1", "createUVSet2"]));
}

#[test]
fn switching_renaming_and_deleting_apply_to_every_target_mesh() {
    let mut c = Core::new();
    c.mel("polyCube -n a; polyCube -n b; polyCube -n d;");
    c.mel("polyUVSet -create -uvSet \"second\" a; polyUVSet -create -uvSet \"second\" b;");
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" a b;");
    assert_eq!(c.mel("polyUVSet -q -cuv a;"), json!(["second"]));
    assert_eq!(c.mel("polyUVSet -q -cuv b;"), json!(["second"]));
    c.mel("polyUVSet -currentUVSet -uvSet \"map1\" a b;");
    assert_eq!(c.mel("polyUVSet -q -cuv a;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -cuv b;"), json!(["map1"]));

    // A fresh mesh without a history node takes the same state changes so all targets match.
    c.mel("polyUVSet -create -uvSet \"second\" d;");
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" a b d;");
    assert_eq!(c.mel("polyUVSet -q -cuv d;"), json!(["second"]));

    c.mel("polyUVSet -rename -uvSet \"second\" -newUVSet \"renamed\" a b d;");
    assert_eq!(c.mel("polyUVSet -q -auv a;"), json!(["map1", "renamed"]));
    assert_eq!(c.mel("polyUVSet -q -auv b;"), json!(["map1", "renamed"]));
    assert_eq!(c.mel("polyUVSet -q -auv d;"), json!(["map1", "renamed"]));
    assert_eq!(c.mel("polyUVSet -q -cuv b;"), json!(["renamed"]));
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -auv b;"), json!(["map1", "second"]));
    c.mel("redo;");
    assert_eq!(c.mel("polyUVSet -q -auv b;"), json!(["map1", "renamed"]));

    c.mel("polyUVSet -delete -uvSet \"renamed\" a b d;");
    assert_eq!(c.mel("polyUVSet -q -auv a;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -auv b;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -auv d;"), json!(["map1"]));
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -auv b;"), json!(["map1", "renamed"]));
    // Invalid names error without changing any target.
    assert!(c.mel_checked("polyUVSet -delete -uvSet \"nope\" a b;").is_err());
    assert_eq!(c.mel("polyUVSet -q -auv a;"), json!(["map1", "renamed"]));
    assert_eq!(c.mel("polyUVSet -q -auv b;"), json!(["map1", "renamed"]));
}

#[test]
fn uv_set_state_survives_projection_tweak_nodes_and_freeze() {
    let mut c = Core::new();
    c.mel("polyCube -n box;");
    c.mel("polyUVSet -create -uvSet \"second\" box;");
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" box;");
    c.mel("polyAutoProjection box.f[0:5];");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["second"]));
    c.mel("polyUVSet -currentUVSet -uvSet \"map1\" box;");
    c.mel("polyEditUV -u 0.1 -v 0.2 box.map[0];");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "second"]));
    // Repeating switches replaces the current-set action rather than growing it without bound.
    for _ in 0..8 {
        c.mel("polyUVSet -currentUVSet -uvSet \"second\" box;");
        c.mel("polyUVSet -currentUVSet -uvSet \"map1\" box;");
    }
    let tweak_state = c.mel("getAttr \"polyTweakUV1.uvState\";");
    let text = tweak_state.as_str().unwrap_or("");
    assert_eq!(text.matches("\"current\"").count(), 1, "polyTweakUV1 keeps only the latest current switch");
    assert!(text.contains("\"map1\""), "polyTweakUV1 holds the last switched-to set: {text}");
    for n in ["createUVSet1", "polyAutoProj1"] {
        let state = c.mel(&format!("getAttr \"{n}.uvState\";"));
        let text = state.as_str().unwrap_or("");
        assert!(text.matches("\"current\"").count() <= 1, "{n} keeps at most one current switch");
    }
    // Freezing an edit passes the mesh through, keeping the UV set state stored on it.
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" box;");
    c.mel("setAttr \"polyTweakUV1.nodeState\" 1;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["second"]));
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "second"]));
    c.mel("setAttr \"polyTweakUV1.nodeState\" 0;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["second"]));
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "second"]));
    // A saved scene keeps the uvState stored on its history nodes, even right after a pending switch.
    c.mel("polyUVSet -currentUVSet -uvSet \"map1\" box;");
    let file = std::env::temp_dir().join(format!("aztek_uv_state_{}.ma", std::process::id()));
    let path = file.to_string_lossy().replace('\\', "/");
    c.mel(&format!("file -rename \"{path}\"; file -save -type \"mayaAscii\";"));
    c.mel(&format!("file -f -open \"{path}\";"));
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -auv box;"), json!(["map1", "second"]));
    assert!(c.mel("getAttr \"polyTweakUV1.uvState\";").as_str().unwrap_or("").contains("\"map1\""));
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" box;");
    assert_eq!(c.mel("polyUVSet -q -cuv box;"), json!(["second"]));
    let _ = std::fs::remove_file(file);
}

#[test]
fn uv_set_switching_direct_path_and_mixed_undo() {
    let mut c = Core::new();
    // d has no history chain at all: its changes go directly into the mesh.
    c.mel("polyCube -n h; polyCube -n d -ch false;");
    c.mel("polyUVSet -create -uvSet \"second\" h;");
    c.mel("polyUVSet -create -ch false -uvSet \"second\" d;");
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1"]));
    assert_eq!(c.mel("polyUVSet -q -auv d;"), json!(["map1", "second"]));
    // One command changing a history-backed mesh and a direct mesh undoes as one step.
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" h d;");
    assert_eq!(c.mel("polyUVSet -q -cuv h;"), json!(["second"]));
    assert_eq!(c.mel("polyUVSet -q -cuv d;"), json!(["second"]));
    assert_eq!(c.mel("ls -type createUVSet;"), json!(["createUVSet1"]), "direct path adds no node");
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -cuv h;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -cuv d;"), json!(["map1"]));
    c.mel("redo;");
    assert_eq!(c.mel("polyUVSet -q -cuv h;"), json!(["second"]));
    assert_eq!(c.mel("polyUVSet -q -cuv d;"), json!(["second"]));
    // Renaming and deleting on the direct mesh work and survive undo too.
    c.mel("polyUVSet -rename -ch false -uvSet \"second\" -newUVSet \"renamed\" d;");
    assert_eq!(c.mel("polyUVSet -q -auv d;"), json!(["map1", "renamed"]));
    c.mel("polyUVSet -delete -ch false -uvSet \"renamed\" d;");
    assert_eq!(c.mel("polyUVSet -q -auv d;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -cuv d;"), json!(["map1"]));
    c.mel("undo;");
    assert_eq!(c.mel("polyUVSet -q -auv d;"), json!(["map1", "renamed"]));
}

#[test]
fn propagate_copies_uv_values_to_meshes_missing_the_set() {
    let mut c = Core::new();
    c.mel("polyCube -n src; polyCube -n dst;");
    c.mel("polyUVSet -create -uvSet \"lightmap\" src;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lightmap\" src;");
    c.mel("polyEditUV -r 0 -u 0.25 -v 0.75 src.map[0];");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lightmap\" -source src dst;"), json!(["dst"]));
    assert_eq!(c.mel("polyUVSet -q -auv dst;"), json!(["map1", "lightmap"]));
    assert_eq!(c.mel("polyUVSet -q -cuv dst;"), json!(["lightmap"]));
    assert_eq!(c.mel("polyEditUV -q dst.map[0];"), json!([0.25, 0.75]));
    // A mesh that already has the set is skipped and keeps its own UVs.
    c.mel("polyEditUV -r 0 -u 0.5 -v 0.5 dst.map[0];");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lightmap\" -source src dst;"), json!([]));
    assert_eq!(c.mel("polyEditUV -q dst.map[0];"), json!([0.5, 0.5]));
}

#[test]
fn propagate_preserves_history_and_existing_edits() {
    let mut c = Core::new();
    c.mel("polyCube -n srcH; polyCube -n dstH;");
    c.mel("polyUVSet -create -uvSet \"lm\" srcH;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcH;");
    c.mel("polyEditUV -r 0 -u 0.25 -v 0.75 srcH.map[0];");
    // Give the target history: an edit on map1, a created set and a current-set switch back to map1.
    c.mel("polyEditUV -r 0 -u 0.11 -v 0.22 dstH.map[0];");
    c.mel("polyUVSet -create -uvSet \"second\" dstH;");
    c.mel("polyUVSet -currentUVSet -uvSet \"second\" dstH;");
    c.mel("polyUVSet -currentUVSet -uvSet \"map1\" dstH;");
    let before = c.mel("listHistory \"dstH\";");
    let before_list = before.as_array().cloned().unwrap_or_default();
    assert!(before_list.iter().any(|x| x == "createUVSet2"), "{before:?}");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcH dstH;"), json!(["dstH"]));
    let after = c.mel("listHistory \"dstH\";");
    let after_list = after.as_array().cloned().unwrap_or_default();
    for old in &before_list {
        assert!(after_list.contains(old), "history node {old:?} kept: {after:?}");
    }
    assert_eq!(c.mel("ls -type meshSource;"), json!([]), "propagation did not bake history");
    assert_eq!(c.mel("polyUVSet -q -cuv dstH;"), json!(["lm"]));
    let uv_close = |v: serde_json::Value, u: f64, w: f64| {
        let a = v.as_array().cloned().unwrap_or_default();
        (a[0].as_f64().unwrap() - u).abs() < 1e-4 && (a[1].as_f64().unwrap() - w).abs() < 1e-4
    };
    assert!(uv_close(c.mel("polyEditUV -q dstH.map[0];"), 0.25, 0.75));
    // The original set's edit is still intact and the new set is a separate copy.
    c.mel("polyUVSet -currentUVSet -uvSet \"map1\" dstH;");
    assert!(uv_close(c.mel("polyEditUV -q dstH.map[0];"), 0.11, 0.22));
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" dstH;");
    assert_eq!(c.mel("polyUVSet -q -auv dstH;"), json!(["map1", "second", "lm"]));
    // Undo removes only the propagated state, leaving the old history chain intact; redo brings it back.
    c.mel("undo;"); // undo the current switch to lm
    c.mel("undo;"); // undo the current switch to map1
    c.mel("undo;"); // undo propagation
    assert_eq!(c.mel("listHistory \"dstH\";"), before);
    assert_eq!(c.mel("polyUVSet -q -cuv dstH;"), json!(["map1"]));
    assert_eq!(c.mel("polyUVSet -q -auv dstH;"), json!(["map1", "second"]));
    assert!(uv_close(c.mel("polyEditUV -q dstH.map[0];"), 0.11, 0.22));
    c.mel("redo;"); // redo propagation
    assert_eq!(c.mel("polyUVSet -q -cuv dstH;"), json!(["lm"]));
    assert_eq!(c.mel("polyUVSet -q -auv dstH;"), json!(["map1", "second", "lm"]));
    // A target that already has the set is skipped untouched, even with history.
    let skip_before = c.mel("listHistory \"dstH\";");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcH dstH;"), json!([]));
    assert_eq!(c.mel("listHistory \"dstH\";"), skip_before);
}

#[test]
fn propagate_skips_different_topology_and_maps_reordered_meshes() {
    let mut c = Core::new();
    c.mel("polyCube -n srcT; polyPlane -n dstPlane2;");
    c.mel("polyUVSet -create -uvSet \"lm\" srcT;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcT;");
    c.mel("polyEditUV -r 0 -u 0.9 -v 0.9 srcT.map[0];");
    let before_plane = c.mel("polyEditUV -q dstPlane2.map[0];");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcT dstPlane2;"), json!([]));
    assert_eq!(c.mel("polyUVSet -q -auv dstPlane2;"), json!(["map1"]));
    assert_eq!(c.mel("polyEditUV -q dstPlane2.map[0];"), before_plane);

    // A cube with reversed winding and reordered face corners maps by point position, not raw corner ids.
    c.mel("polyCube -n srcR; polyCube -n dstR;");
    c.mel("polyUVSet -create -uvSet \"lm\" srcR;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcR;");
    c.mel("polyEditUV -r 0 -u 0.9 -v 0.9 srcR.map[0];");
    c.mel("polyNormal -nm 0 -ch false dstR;");
    let src_vert = c.mel("polyListComponentConversion -fromUV -toVertex srcR.map[0];");
    let src_vert_name = match &src_vert {
        serde_json::Value::Array(a) => a.first().and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        serde_json::Value::String(s) => s.clone(),
        _ => String::new(),
    };
    let point: i64 = src_vert_name.rsplit('[').next().and_then(|s| s.trim_end_matches(']').parse().ok()).unwrap_or(-1);
    assert!(point >= 0, "source map vertex: {src_vert:?}");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcR dstR;"), json!(["dstR"]));
    assert_eq!(c.mel("polyUVSet -q -cuv dstR;"), json!(["lm"]));
    // The same vertex on the reversed target carries the copied UV.
    let target_maps = c.mel(&format!("polyListComponentConversion -fromVertex -toUV dstR.vtx[{point}];"));
    let names: Vec<String> = match &target_maps {
        serde_json::Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        serde_json::Value::String(s) => s.split_whitespace().map(str::to_string).collect(),
        _ => Vec::new(),
    };
    let mut found = false;
    for n in names {
        let uv = c.mel(&format!("polyEditUV -q {n};"));
        let arr = uv.as_array().cloned().unwrap_or_default();
        if arr.len() >= 2 && (arr[0].as_f64().unwrap_or(0.0) - 0.9).abs() < 1e-4 && (arr[1].as_f64().unwrap_or(0.0) - 0.9).abs() < 1e-4 {
            found = true;
        }
    }
    assert!(found, "copied UV landed on the matching vertex; maps: {target_maps:?}");

    // Two triangulated planes with different diagonals share capacities, face sizes and point positions but not
    // face connectivity: propagation must skip rather than fall back to raw corner ids.
    c.mel("polyPlane -sx 2 -sy 1 -n srcTri; polyTriangulate srcTri;");
    c.mel("polyPlane -sx 2 -sy 1 -n dstTri; polyTriangulate dstTri;");
    c.mel("polyFlipEdge dstTri.e[1];");
    c.mel("polyUVSet -create -uvSet \"lm\" srcTri;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcTri;");
    c.mel("polyEditUV -r 0 -u 0.2 -v 0.3 srcTri.map[0];");
    let dst_tri_uv = c.mel("polyEvaluate -uv dstTri;");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcTri dstTri;"), json!([]));
    assert_eq!(c.mel("polyUVSet -q -auv dstTri;"), json!(["map1"]));
    assert_eq!(c.mel("polyEvaluate -uv dstTri;"), dst_tri_uv);

    // Two pentagons with the same vertex set but different boundary order (edge AB is absent from dst): the
    // mapped face loop does not match even up to rotation and reversal, so propagation must skip.
    c.mel("polyCreateFacet -n srcP -p 0 0 0 -p 2 0 0 -p 2 0 2 -p 1 0 1 -p 0 0 2;");
    c.mel("polyCreateFacet -n dstP -p 0 0 0 -p 1 0 1 -p 2 0 0 -p 2 0 2 -p 0 0 2;");
    c.mel("polyUVSet -create -uvSet \"lm\" srcP;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcP;");
    c.mel("polyEditUV -r 0 -u 0.15 -v 0.45 srcP.map[0];");
    let dst_p_uv = c.mel("polyEvaluate -uv dstP;");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcP dstP;"), json!([]));
    assert_eq!(c.mel("polyUVSet -q -auv dstP;"), json!(["map1"]));
    assert_eq!(c.mel("polyEvaluate -uv dstP;"), dst_p_uv);

    // The indexed fallback still accepts identical face/vertex correspondence when positions differ.
    c.mel("polyCube -n srcF; polyCube -n dstF;");
    c.mel("polyUVSet -create -uvSet \"lm\" srcF;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcF;");
    c.mel("polyEditUV -r 0 -u 0.35 -v 0.65 srcF.map[0];");
    c.mel("polyMoveVertex -ty 0.25 dstF.vtx[0];");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcF dstF;"), json!(["dstF"]));
    assert_eq!(c.mel("polyUVSet -q -cuv dstF;"), json!(["lm"]));
    let uvf = c.mel("polyEditUV -q dstF.map[0];");
    let arr = uvf.as_array().cloned().unwrap_or_default();
    assert!((arr[0].as_f64().unwrap() - 0.35).abs() < 1e-4 && (arr[1].as_f64().unwrap() - 0.65).abs() < 1e-4, "{uvf:?}");
}

#[test]
fn propagate_direct_when_history_is_off() {
    let mut c = Core::new();
    c.mel("polyCube -n srcD; polyCube -n dstD -ch false;");
    c.mel("polyUVSet -create -uvSet \"lm\" srcD;");
    c.mel("polyUVSet -currentUVSet -uvSet \"lm\" srcD;");
    c.mel("polyEditUV -r 0 -u 0.4 -v 0.6 srcD.map[0];");
    c.mel("constructionHistory -state false;");
    assert_eq!(c.mel("texPropagateUVSet -uvSet \"lm\" -source srcD dstD;"), json!(["dstD"]));
    c.mel("constructionHistory -state true;");
    assert_eq!(c.mel("polyUVSet -q -auv dstD;"), json!(["map1", "lm"]));
    assert_eq!(c.mel("polyUVSet -q -cuv dstD;"), json!(["lm"]));
    let uv = c.mel("polyEditUV -q dstD.map[0];");
    let arr = uv.as_array().cloned().unwrap_or_default();
    assert!((arr[0].as_f64().unwrap() - 0.4).abs() < 1e-4 && (arr[1].as_f64().unwrap() - 0.6).abs() < 1e-4, "{uv:?}");
}

#[test]
fn distribute_shells_directions_use_the_asked_axis_and_sign() {
    fn bounds(c: &mut Core, mesh: &str) -> ((f64, f64), (f64, f64)) {
        let v = c.mel(&format!("polyEvaluate -boundingBox2d {mesh};"));
        let a = v.as_array().unwrap();
        let u = a[0].as_array().unwrap();
        let w = a[1].as_array().unwrap();
        ((u[0].as_f64().unwrap(), u[1].as_f64().unwrap()), (w[0].as_f64().unwrap(), w[1].as_f64().unwrap()))
    }
    let setup = || {
        let mut c = Core::new();
        c.mel("polyCube -n a; polyCube -n b; polyEditUV -u 2 -v 2 b;");
        c
    };
    let mut c = setup();
    let a0 = bounds(&mut c, "a");
    let b0 = bounds(&mut c, "b");
    c.mel("texDistributeShells -direction left -spacing 0.25 a b;");
    let a = bounds(&mut c, "a");
    let b = bounds(&mut c, "b");
    assert!(a.0 .0 > a0.0 .0 + 0.1, "left packs a towards the rightmost shell: {a:?} from {a0:?}");
    assert!((b.0 .0 - b0.0 .0).abs() < 1e-4, "b stays: {b:?}");

    let mut c = setup();
    let a0 = bounds(&mut c, "a");
    let b0 = bounds(&mut c, "b");
    c.mel("texDistributeShells -direction right -spacing 0.25 a b;");
    let a = bounds(&mut c, "a");
    let b = bounds(&mut c, "b");
    assert!((a.0 .0 - a0.0 .0).abs() < 1e-4, "a stays: {a:?}");
    assert!(b.0 .0 < b0.0 .0 - 0.1, "right packs b towards the leftmost shell: {b:?} from {b0:?}");

    let mut c = setup();
    let a0 = bounds(&mut c, "a");
    let b0 = bounds(&mut c, "b");
    c.mel("texDistributeShells -direction down -spacing 0.25 a b;");
    let a = bounds(&mut c, "a");
    let b = bounds(&mut c, "b");
    assert!(a.1 .0 > a0.1 .0 + 0.1, "down packs a towards the upper shell: {a:?} from {a0:?}");
    assert!((b.1 .0 - b0.1 .0).abs() < 1e-4, "b stays: {b:?}");

    let mut c = setup();
    let a0 = bounds(&mut c, "a");
    let b0 = bounds(&mut c, "b");
    c.mel("texDistributeShells -direction up -spacing 0.25 a b;");
    let a = bounds(&mut c, "a");
    let b = bounds(&mut c, "b");
    assert!((a.1 .0 - a0.1 .0).abs() < 1e-4, "a stays: {a:?}");
    assert!(b.1 .0 < b0.1 .0 - 0.1, "up packs b towards the lower shell: {b:?} from {b0:?}");
}

fn first_component_number(v: &serde_json::Value) -> Option<i64> {
    match v {
        serde_json::Value::String(s) => {
            let open = s.find('[')?;
            let close = s[open + 1..].find(']')? + open + 1;
            let run = &s[open + 1..close];
            run.split(':').next()?.parse().ok()
        }
        serde_json::Value::Array(a) => a.iter().find_map(first_component_number),
        _ => None,
    }
}

fn stitch_setup() -> (Core, String, String) {
    let mut c = Core::new();
    c.mel("polyCube -n box;");
    c.mel("polyMapCut box.f[0];");
    c.mel("polyEditUV -su 0.5 -sv 0.5 box.f[0];");
    let edges = c.mel("polyListComponentConversion -fromFace -toEdge box.f[0];");
    let edge = first_component_number(&edges).expect("face 0 edge");
    let faces = c.mel(&format!("polyListComponentConversion -fromEdge -toFace box.e[{edge}];"));
    let other = match &faces {
        serde_json::Value::Array(a) => a.iter().filter_map(first_component_number).find(|&f| f != 0),
        _ => first_component_number(&faces).filter(|&f| f != 0),
    }
    .expect("other face along the edge");
    (c, format!("box.e[{edge}]"), format!("box.f[{other}]"))
}

#[test]
fn multi_stitch_order_moves_the_requested_shell() {
    let bounds = |c: &mut Core, face: &str| -> Vec<f64> {
        c.mel(&format!("polyEvaluate -boundingBoxComponent2d {face};"))
            .as_array()
            .map(|a| a.iter().flat_map(|x| x.as_array().cloned().unwrap_or_default()).filter_map(|x| x.as_f64()).collect())
            .unwrap_or_default()
    };
    let changed = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).any(|(x, y)| (x - y).abs() > 1e-4);
    // A to B (order 0) moves the smaller shell (face 0) onto the larger one; the larger shell stays put.
    let (mut c, edge, other) = stitch_setup();
    let small_before = bounds(&mut c, "box.f[0]");
    let large_before = bounds(&mut c, &other);
    c.mel_checked(&format!("select -r {edge};")).unwrap();
    c.mel_checked("source \"texMultiStitch\"; texMultiStitch(0);").unwrap();
    let small_after = bounds(&mut c, "box.f[0]");
    let large_after = bounds(&mut c, &other);
    assert!(changed(&small_before, &small_after), "order 0 moves the smaller shell: {small_before:?} -> {small_after:?}");
    assert!(!changed(&large_before, &large_after), "order 0 keeps the larger shell: {large_before:?} -> {large_after:?}");

    // B to A (order 1) moves the larger shell onto the smaller one; the smaller shell stays put.
    let (mut c, edge, other) = stitch_setup();
    let small_before = bounds(&mut c, "box.f[0]");
    let large_before = bounds(&mut c, &other);
    c.mel_checked(&format!("select -r {edge};")).unwrap();
    c.mel_checked("source \"texMultiStitch\"; texMultiStitch(1);").unwrap();
    let small_after = bounds(&mut c, "box.f[0]");
    let large_after = bounds(&mut c, &other);
    assert!(!changed(&small_before, &small_after), "order 1 keeps the smaller shell: {small_before:?} -> {small_after:?}");
    assert!(changed(&large_before, &large_after), "order 1 moves the larger shell: {large_before:?} -> {large_after:?}");
}
