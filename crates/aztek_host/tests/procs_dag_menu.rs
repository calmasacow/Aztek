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
