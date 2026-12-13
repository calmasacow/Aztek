//! Wedge option box: setup and callback.
use aztek_host::Core;
use serde_json::json;
fn ok(c: &mut Core, s: &str) -> serde_json::Value { c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
#[test]
fn the_wedge_options_round_trip() {
    let mut c = Core::new();
    ok(&mut c, "source performPolyWedgeFace; performPolyWedgeFace 1;");
    assert_eq!(ok(&mut c, "control -exists polyWedgeFaceAngle;"), json!(true));
    ok(&mut c, "performPolyWedgeFaceSetup(\"polyWedgeFaceOptions\", 1);");
    assert_eq!(ok(&mut c, "optionVar -q polyWedgeFaceAngle;"), json!(90.0));
    ok(&mut c, "floatSliderGrp -e -v 45 polyWedgeFaceAngle; intSliderGrp -e -v 3 polyWedgeFaceDivisions; performPolyWedgeFaceCallback(\"polyWedgeFaceOptions\", 0);");
    assert_eq!(ok(&mut c, "optionVar -q polyWedgeFaceAngle;"), json!(45.0));
    assert_eq!(ok(&mut c, "optionVar -q polyWedgeFaceDivisions;"), json!(3));
    let cmd = ok(&mut c, "performPolyWedgeFace 2;");
    assert!(cmd.as_str().unwrap().contains("-wedgeAngle 45 -divisions 3"), "{cmd}");
}
