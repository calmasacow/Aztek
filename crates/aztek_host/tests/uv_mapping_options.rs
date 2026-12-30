//! UV mapping option windows' commands, the central projection helpers and the runtime names shared by shelves,
//! menus and the UV Toolkit.

use aztek_host::{runtime_names, Core};
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn find_item(c: &mut Core, parent: &str, label: &str) -> String {
    let items = ok(c, &format!("menuItem -query -itemArray {parent};"));
    for it in items.as_array().unwrap() {
        let name = it.as_str().unwrap();
        if ok(c, &format!("menuItem -query -label {name};")).as_str() == Some(label) {
            return name.to_string();
        }
    }
    panic!("{parent}: no item labelled {label}");
}

fn item_command(c: &mut Core, parent: &str, label: &str) -> String {
    let name = find_item(c, parent, label);
    ok(c, &format!("menuItem -query -command {name};")).as_str().unwrap_or("").to_string()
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

#[test]
fn camera_based_projection_follows_the_active_view_camera() {
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; polyCube -n b; lookThru front;");
    assert_eq!(ok(&mut c, "lookThru -q;"), json!("front"));
    ok(&mut c, "polyProjection -type planar -md c -cam front a.f[*];");
    ok(&mut c, "polyProjection -type planar -md c -cam persp b.f[*];");
    assert_ne!(ok(&mut c, "polyEditUV -q a.map[*];"), ok(&mut c, "polyEditUV -q b.map[*];"));
}

#[test]
fn every_uv_projection_entry_point_has_a_defined_runtime_name() {
    let mut c = Core::new();
    let table = runtime_names::table();
    let names: Vec<&str> = table.as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect();
    for base in [
        "UVPlanarProjection",
        "UVAutomaticProjection",
        "UVCylindricProjection",
        "UVSphericalProjection",
        "UVCameraBasedProjection",
        "UVNormalBasedProjection",
        "UVContourStretchProjection",
    ] {
        let options = format!("{base}Options");
        assert!(names.contains(&base), "{base} is not in runtimeNames");
        assert!(names.contains(&options.as_str()), "{options} is not in runtimeNames");
        assert_eq!(ok(&mut c, &format!("exists {base};")), json!(1));
        assert_eq!(ok(&mut c, &format!("exists {options};")), json!(1));
        assert_eq!(ok(&mut c, &format!("azMenuCall(\"{base}\");")), json!(format!("{base};")));
        assert_eq!(ok(&mut c, &format!("azMenuCall(\"{options}\");")), json!(format!("{options};")));
    }
    // The script-built menus, shelf and UV Toolkit all resolve their projection names.
    ok(&mut c, "window uvProjMenuWin; menu uvProjMenu; ModelingUVMenu(\"uvProjMenu\");");
    ok(&mut c, "menu uvProjCreateMenu; PolygonsCreateUVsMenu(\"uvProjCreateMenu\");");
    ok(&mut c, "menu uvProjMM; setParent -menu uvProjMM; contextPolyToolsUVMappingMM;");
    ok(&mut c, "columnLayout uvProjTkCol; string $tk = uvTkBuildCreateOptions(\"uvProjTkCol\");");
    ok(&mut c, "columnLayout uvProjShelfCol; shelf_UVEditing;");
    assert_eq!(
        ok(&mut c, "menuItem -query -command planarProjectionItem;"),
        json!("UVPlanarProjection;")
    );
    assert_eq!(
        ok(&mut c, "menuItem -query -command autoProjectionOptItem;"),
        json!("UVAutomaticProjectionOptions;")
    );
    ok(&mut c, "polyCube -n box; select -r box.f[*]; uvTkDoPlanarProjection(2);");
    assert_eq!(ok(&mut c, "size(`ls -type polyPlanarProj`);"), json!(1));
    ok(&mut c, "source contextPolyToolsMM; menu uvProjAxisMM; contextPolyToolsMappingMM;");
    assert_eq!(ok(&mut c, "exists polyProjectionDirectionCommand;"), json!(1));
    let mapping_menu = find_item(&mut c, "uvProjAxisMM", "Mapping");
    for (label, command) in [
        ("Planar Mapping X", "cpmmToFaces(); eval(polyProjectionDirectionCommand(\"x\")); setToolTo ShowManips"),
        ("Planar Mapping", "UVPlanarProjection"),
        ("Cylindrical Mapping", "cpmmToFaces(); UVCylindricProjection; setToolTo ShowManips"),
        ("Spherical Mapping", "cpmmToFaces(); UVSphericalProjection; setToolTo ShowManips"),
        ("Automatic Mapping", "UVAutomaticProjection"),
        ("Planar Mapping Options", "UVPlanarProjectionOptions"),
        ("Cylindrical Mapping Options", "UVCylindricProjectionOptions"),
        ("Spherical Mapping Options", "UVSphericalProjectionOptions"),
        ("Automatic Mapping Options", "UVAutomaticProjectionOptions"),
    ] {
        assert_eq!(item_command(&mut c, &mapping_menu, label), command, "{label}");
    }
    ok(&mut c, "menu uvPolyTexMenu; PolyTextureMenu(\"uvPolyTexMenu\", 0, \"ls -sl\");");
    for (label, command) in [
        ("Planar Mapping", "UVPlanarProjection"),
        ("Cylindrical Mapping", "UVCylindricProjection"),
        ("Spherical Mapping", "UVSphericalProjection"),
        ("Automatic Mapping", "UVAutomaticProjection"),
    ] {
        assert_eq!(item_command(&mut c, "uvPolyTexMenu", label), command, "PolyTextureMenu {label}");
    }
}

#[test]
fn central_projection_helpers_run_with_construction_history() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyProjectionArgList; polyCube -n box; select -r box.f[*];");
    assert_eq!(
        ok(&mut c, r#"eval("polyProjectionDirectionCommand(\"x\")");"#),
        json!("polyProjection -ch 1 -type Planar -md x")
    );
    ok(&mut c, "constructionHistory -state 0;");
    assert_eq!(
        ok(&mut c, r#"eval("polyProjectionDirectionCommand(\"y\")");"#),
        json!("polyProjection -ch 0 -type Planar -md y")
    );
    ok(&mut c, "constructionHistory -state 1;");
    let cmd = ok(&mut c, r#"eval("polyProjectionDirectionCommand(\"z\")");"#);
    assert_eq!(cmd.as_str().unwrap(), "polyProjection -ch 1 -type Planar -md z");
    ok(&mut c, &format!("eval(\"{}\");", cmd.as_str().unwrap()));
    for call in [
        "polyProjection -ch 1 -type cylindrical -sf on;",
        "polyProjection -ch 1 -type spherical -sf on;",
        "polyAutoProjection -planes 6 -optimize 1 -insertBeforeDeformers 1 -projectBothDirections 0 -layout 2 -layoutMethod 0 -scaleMode 1 -percentageSpace 0.2 -createNewMap 0;",
        "polyContourProjection -ch 1 -m 0 -s0 0 -s1 0 -s2 0 -s3 0 -o0 0 -o1 0 -o2 0 -o3 0 -udc off -cm 0 -ibd on;",
        "polyProjection -ch 1 -type planar -md n -kir 1 -ibd on;",
        "polyProjection -ch 1 -type planar -md c -cam persp -ibd on;",
    ] {
        ok(&mut c, call);
    }
    assert_eq!(ok(&mut c, "size(`ls -type polyCylProj`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type polySphProj`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type polyAutoProj`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type polyContourProj`);"), json!(1));
}
