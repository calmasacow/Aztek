//! UV mapping option windows' commands: automatic and contour projections create the chosen UV set, and the Auto Seams
//! options' flags are accepted by the command.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn automatic_and_contour_projections_make_the_chosen_uv_set() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box.f[*];");
    ok(
        &mut c,
        "polyAutoProjection -planes 6 -optimize 1 -insertBeforeDeformers 1 -projectBothDirections 0 -layout 2 -layoutMethod 0 -scaleMode 1 -percentageSpace 0.2 -createNewMap 1 -uvSetName \"autoNew\" box.f[*];",
    );
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets box;"), json!(["map1", "autoNew"]));
    assert_eq!(ok(&mut c, "polyUVSet -q -currentUVSet box;"), json!(["map1"]));

    ok(&mut c, "polyContourProjection -ibd on -m 0 -s0 0 -s1 0 -s2 0 -s3 0 -o0 0 -o1 0 -o2 0 -o3 0 -udc off -cm on -uvSetName \"contourNew\" box.f[*];");
    assert_eq!(ok(&mut c, "polyUVSet -q -allUVSets box;"), json!(["map1", "autoNew", "contourNew"]));
    assert_eq!(ok(&mut c, "polyUVSet -q -currentUVSet box;"), json!(["map1"]));
}

#[test]
fn projection_uv_set_failure_leaves_current_sets_alone() {
    let mut c = Core::new();
    ok(
        &mut c,
        "polyCube -n a; polyCube -n b; polyUVSet -create -uvSet \"detail\" a; polyUVSet -currentUVSet -uvSet \"map1\" a b;",
    );
    for cmd in [
        "polyAutoProjection -uvSetName \"detail\" a b;",
        "polyProjection -uvSetName \"detail\" a b;",
        "polyContourProjection -uvSetName \"detail\" a b;",
    ] {
        assert!(c.mel_checked(cmd).is_err(), "{cmd}");
        assert_eq!(ok(&mut c, "polyUVSet -q -currentUVSet a;"), json!(["map1"]));
        assert_eq!(ok(&mut c, "polyUVSet -q -currentUVSet b;"), json!(["map1"]));
    }
}

#[test]
fn auto_seams_accepts_the_option_window_flags() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; select -r box.f[*];");
    ok(
        &mut c,
        "u3dAutoSeam -fixNonManifold false -seams \"cut\" -method \"automatic\" -splitShells 0 -connectHoles true -cutPipes 1 box.f[*];",
    );
    assert_eq!(ok(&mut c, "size(`ls -type polyMapCut`);"), json!(1));
}

#[test]
fn auto_seams_select_only_selects_edges_without_changing_uvs() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; polyAutoProjection box.f[*];");
    let uvs = ok(&mut c, "polyEditUV -q box.map[*];");
    let shells = ok(&mut c, "polyEvaluate -uvShell box;");
    let edges = ok(&mut c, "u3dAutoSeam -seams \"select\" -method \"automatic\" -splitShells 0 box.f[*];");
    assert_eq!(ok(&mut c, "size(`ls -type polyMapCut`);"), json!(0));
    assert_eq!(ok(&mut c, "polyEditUV -q box.map[*];"), uvs);
    assert_eq!(ok(&mut c, "polyEvaluate -uvShell box;"), shells);
    assert_eq!(ok(&mut c, "selectMode -q;"), json!("edge"));
    let picked = ok(&mut c, "getEdges;");
    assert_eq!(picked.as_array().map(Vec::len), Some(12));
    assert!(!edges.as_array().unwrap().is_empty());
}

#[test]
fn auto_seams_hard_edges_method_selects_only_hard_edges() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n box; polySoftEdge -a 180; select -r box.e[0]; polySoftEdge -a 0;");
    ok(&mut c, "u3dAutoSeam -seams \"select\" -method \"hardEdges\" -splitShells 0 box.f[*];");
    assert_eq!(ok(&mut c, "getEdges;"), json!(["box.e[0]"]));
    assert_eq!(ok(&mut c, "selectMode -q;"), json!("edge"));
}
