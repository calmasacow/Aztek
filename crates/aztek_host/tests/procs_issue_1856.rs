//! NURBS Plane option box: setup, callback and the primitive.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
#[test]
fn the_nurbs_plane_options_make_a_plane() {
    let mut c = Core::new();
    ok(&mut c, "source performNurbsPlane; performNurbsPlane 1;");
    for w in ["nurbsPlaneAxis", "nurbsPlaneWidth", "nurbsPlaneLengthRatio", "nurbsPlaneDegree", "nurbsPlanePatchesU", "nurbsPlanePatchesV"] {
        assert_eq!(ok(&mut c, &format!("control -exists {w};")), json!(true), "{w}");
    }
    ok(&mut c, "nurbsPlaneSetup(\"nurbsPlaneOptions\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q nurbsPlaneAxis;"), json!(2));
    ok(&mut c, "radioButtonGrp -e -select 1 nurbsPlaneAxis; floatSliderGrp -e -v 4 nurbsPlaneWidth; intSliderGrp -e -v 3 nurbsPlanePatchesU; nurbsPlaneCallback(\"nurbsPlaneOptions\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q nurbsPlaneAxis;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q nurbsPlaneWidth;"), json!(4.0));
    let cmd = ok(&mut c, "performNurbsPlane 2;");
    assert!(cmd.as_str().unwrap().contains("-ax 1 0 0 -w 4"), "{cmd}");
    ok(&mut c, "performNurbsPlane 0;");
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(1));
}
