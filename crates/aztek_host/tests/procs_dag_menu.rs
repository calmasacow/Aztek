//! The right-click menu's scene helpers: the component masks an object offers and their labels, radial positions,
//! spring component mode, motion trail key state, bounding box display and the mesh a UV or colour set menu edits.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn meshes_and_joints_offer_their_component_masks() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc; polyCube -n maskCube; joint -n maskJoint;");
    assert_eq!(
        ok(&mut c, "objectSelectMasks(\"maskCube\");"),
        json!(["edge", "vertex", "facet", "puv", "pvf", "meshComponents"])
    );
    assert_eq!(ok(&mut c, "objectSelectMasks(\"maskJoint\");"), json!(["joint"]));
    assert_eq!(ok(&mut c, "dagMenuProc_selectionMask_melToUI(\"edge\");"), json!("Edge"));
    assert_eq!(ok(&mut c, "dagMenuProc_selectionMask_melToUI(\"surfaceEdge\");"), json!("Trim Edge"));
    assert_eq!(ok(&mut c, "dagMenuProc_selectionMask_melToUI(\"meshComponents\");"), json!("Multi Component"));
}

#[test]
fn radial_positions_are_reported_once() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc;");
    assert_eq!(ok(&mut c, "isRadialPositionUsed({\"N\", \"W\"}, \"W\");"), json!(1));
    assert_eq!(ok(&mut c, "isRadialPositionUsed({\"N\", \"W\"}, \"SE\");"), json!(0));
    assert_eq!(ok(&mut c, "isRadialPositionUsed({}, \"N\");"), json!(0));
}

#[test]
fn a_motion_trail_key_becomes_a_breakdown_and_its_tangent_locks() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc; polyCube -n trailCube; setKeyframe -at tx -time 5 -value 1 trailCube;");
    assert_eq!(ok(&mut c, "keyframe -q -breakdown -at tx -time 5 trailCube;"), json!([]));
    ok(&mut c, "motionTrailToggleBreakdown(\"trailCube\", 5, 1);");
    assert_eq!(ok(&mut c, "keyframe -q -breakdown -at tx -time 5 trailCube;"), json!([5.0]));
    ok(&mut c, "motionTrailLockTangents(\"trailCube\", 5, 1);");
    assert_eq!(ok(&mut c, "keyTangent -q -lock -at tx -time 5 trailCube;"), json!([true]));
}

#[test]
fn bounding_box_display_toggles_on_the_shape() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc; polyCube -n boxCube;");
    ok(&mut c, "toggleBoundingBoxDisplay(\"boxCube\");");
    assert_eq!(ok(&mut c, "getAttr boxCubeShape.overrideEnabled;"), json!(true));
    assert_eq!(ok(&mut c, "getAttr boxCubeShape.overrideLevelOfDetail;"), json!(1));
    ok(&mut c, "toggleBoundingBoxDisplay(\"boxCube\");");
    assert_eq!(ok(&mut c, "getAttr boxCubeShape.overrideLevelOfDetail;"), json!(0));
}

#[test]
fn only_meshes_have_uv_and_colour_set_menus() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc; polyCube -n setCube; joint -n setJoint;");
    assert_eq!(ok(&mut c, "objectHandlesUvSets(\"setCube\");"), json!("setCubeShape"));
    assert_eq!(ok(&mut c, "objectHandlesColorSets(\"setCube\");"), json!("setCubeShape"));
    assert_eq!(ok(&mut c, "objectHandlesUvSets(\"setJoint\");"), json!(""));
    assert_eq!(ok(&mut c, "objectHandlesColorSets(\"setJoint\");"), json!(""));
}

fn ledger_names() -> Vec<String> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/mel_procs.tsv")).unwrap();
    text.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 4 && f[3] == "dagMenuProc.mel" && f[4] == "done").then(|| f[0].to_string())
        })
        .collect()
}

#[test]
fn every_ledger_procedure_is_defined() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc;");
    for name in ledger_names() {
        assert_eq!(ok(&mut c, &format!("exists {name};")), json!(1), "{name}");
    }
}

#[test]
fn the_right_click_menu_lists_the_object_items() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc; polyCube -n menuCube; polyColorSet -create -colorSet \"menuColors\" menuCube; polyUVSet -create -uvSet \"menuUvs\" menuCube;");
    ok(&mut c, "window -title \"dag\" dagWin; popupMenu dagTestMenu; dagMenuProc(\"dagTestMenu\", \"menuCube\");");
    let count = ok(&mut c, "menu -q -numberOfItems dagTestMenu;").as_i64().unwrap();
    assert!(count >= 6, "only {count} items");
    assert_eq!(ok(&mut c, "canMakeLive();"), json!(1));
    ok(&mut c, "polySphere -n notLive; select -clear;");
    assert_eq!(ok(&mut c, "canMakeLive();"), json!(0));
    ok(&mut c, "window -title \"dag\" dagWin2; popupMenu dagSelectMenu; createSelectMenuItems(\"dagSelectMenu\", \"menuCube\", 0);");
    let items = ok(&mut c, "menu -q -numberOfItems dagSelectMenu;").as_i64().unwrap();
    assert!(items >= 8, "only {items} select items");
    ok(&mut c, "window -title \"dag\" dagWin3; popupMenu dagSetMenu; createColorSetMenuItems(\"dagSetMenu\", \"menuCube\", \"\"); createUVsetMenuItems(\"dagSetMenu\", \"menuCube\", \"\");");
    let sets = ok(&mut c, "menu -q -numberOfItems dagSetMenu;").as_i64().unwrap();
    assert!(sets >= 2, "only {sets} set items");
    ok(&mut c, "window -title \"dag\" dagWin4; popupMenu dagOtherMenu; createActionsMenuItems(\"dagOtherMenu\", \"menuCube\"); createHistoryMenuItems(\"dagOtherMenu\", \"menuCube\"); createMemberList(\"dagOtherMenu\", \"menuCube\", \"\"); createMetadataMenuItems(\"dagOtherMenu\", \"menuCube\");");
    let other = ok(&mut c, "menu -q -numberOfItems dagOtherMenu;").as_i64().unwrap();
    assert!(other >= 7, "only {other} items");
}

#[test]
fn the_empty_host_menus_stay_empty_and_the_state_callbacks_work() {
    let mut c = Core::new();
    ok(&mut c, "source dagMenuProc; polyCube -n stateCube;");
    ok(&mut c, "window -title \"dag\" dagWin5; popupMenu dagEmptyMenu; createStreamList(\"dagEmptyMenu\", \"stateCube\"); createSceneAssemblyMenuItems(\"dagEmptyMenu\"); createSwitchProxyMenuItems(\"dagEmptyMenu\", \"stateCube\", \"\"); createTimeEditorMenuItems(\"dagEmptyMenu\"); createViewCubeMenuItems(\"dagEmptyMenu\"); createArtAttrMenuItems(\"dagEmptyMenu\", \"stateCube\");");
    assert_eq!(ok(&mut c, "menu -q -numberOfItems dagEmptyMenu;"), json!(0));
    assert_eq!(ok(&mut c, "getActiveModelPanel();").is_string(), true);
    ok(&mut c, "select -replace stateCube; addSelectedToIsolation();");
    ok(&mut c, "maintainActiveChangeSelectMode(\"stateCube\", 0); doMenuSpringComponentSelection(\"stateCube\", \"vertex\");");
    ok(&mut c, "paintSkinWeightsChangeSelectMode(\"stateCube\"); populateMMForPaintSkinWeights(\"stateCube\", {}); showSG(\"stateCube\"); timeEditorSelect(0, 0);");
    assert_eq!(ok(&mut c, "skinPaintUseColorFeedback();"), json!(1));
    assert_eq!(ok(&mut c, "skinPaintXrayJoints();"), json!(0));
    ok(&mut c, "toggleRightClickMenuMetadataCheckbox();");
    assert_eq!(ok(&mut c, "optionVar -q dagRightClickMetadata;"), json!(1));
    ok(&mut c, "toggleRightClickMenuMetadataCheckbox();");
    assert_eq!(ok(&mut c, "optionVar -q dagRightClickMetadata;"), json!(0));
}

#[test]
fn batch_check() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/dag_menu.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
