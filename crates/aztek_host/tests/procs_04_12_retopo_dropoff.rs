//! performPolyRetopo with its option box, and the wire dropoff locator procedures (performDropoffLocator,
//! createDropoffLocator, whichWire).

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn retopologize_from_settings() {
    let mut c = Core::new();
    let cmd = ok(&mut c, "performPolyRetopo 2;");
    let cmd = cmd.as_str().unwrap();
    assert!(cmd.starts_with("polyRetopo -constructionHistory 1 -targetFaceCount 1000"), "{cmd}");
    assert!(!cmd.contains("-axis "), "{cmd}");
    ok(&mut c, "optionVar -iv polyRetopoSymmetry 1 -iv polyRetopoAxis 2 -iv polyRetopoTargetFaceCount 200;");
    let cmd = ok(&mut c, "performPolyRetopo 2;");
    assert!(cmd.as_str().unwrap().contains("-symmetry 1 -axis 2 -axisPosition 0"), "{cmd}");
    ok(&mut c, "polySphere -n ball; select -r ball; performPolyRetopo 0;");
    assert!(!ok(&mut c, "ls -type polyRetopo;").as_array().unwrap().is_empty());
    // The option box.
    ok(&mut c, "performPolyRetopo 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable polyRetopoAxisButtons;"), json!(true));
    ok(&mut c, "checkBoxGrp -e -value1 0 polyRetopoSymmetryBox; polyRetopoUpdateSymmetryOptionsUI polyRetopoOptions;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -enable polyRetopoAxisButtons;"), json!(false));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polyRetopoAngleSlider;"), json!(false));
    ok(&mut c, "checkBoxGrp -e -value2 1 polyRetopoFeatureBoxes; polyRetopoUpdatePreserveFeaturesState polyRetopoOptions;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -enable polyRetopoAngleSlider;"), json!(true));
    ok(&mut c, "performPolyRetopoCallback polyRetopoOptions 0;");
    assert_eq!(ok(&mut c, "optionVar -q polyRetopoEdgesByAngle;"), json!(1));
    assert_eq!(ok(&mut c, "optionVar -q polyRetopoSymmetry;"), json!(0));
    ok(&mut c, "performPolyRetopoSetup polyRetopoOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q polyRetopoTargetFaceCount;"), json!(1000));
}

#[test]
fn wire_dropoff_locators() {
    let mut c = Core::new();
    ok(&mut c, "polyPlane -sx 10 -sy 10 -w 10 -h 10 -n sheet; curve -n guide -d 1 -p -5 0 0 -p 5 0 0;");
    ok(&mut c, "wire -w guide sheet; source createDropoffLocator;");
    ok(&mut c, "select -r guide.u[0.5];");
    assert_eq!(ok(&mut c, "whichWire();"), json!("wire1"));
    assert_eq!(ok(&mut c, "performDropoffLocator 2;"), json!("createDropoffLocator 1 1 \"\""));
    ok(&mut c, "optionVar -fv dropoffLocatorEnvelope 0.5; performDropoffLocator 0;");
    assert_eq!(ok(&mut c, "size(`ls -type dropoffLocator`);"), json!(1));
    ok(&mut c, "select -r guide.u[0.25]; createDropoffLocator 1 0.5 \"notThatWire\";");
    assert_eq!(ok(&mut c, "size(`ls -type dropoffLocator`);"), json!(1));
    ok(&mut c, "createDropoffLocator 1 0.5 \"wire1\";");
    assert_eq!(ok(&mut c, "size(`ls -type dropoffLocator`);"), json!(2));
    ok(&mut c, "select -cl;");
    assert_eq!(ok(&mut c, "whichWire();"), json!(""));
    ok(&mut c, "performDropoffLocator 1;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -value dropoffLocatorEnvelopeSlider;"), json!(0.5));
    ok(&mut c, "dropoffLocatorSetup dropoffLocatorOptions 1;");
    assert_eq!(ok(&mut c, "optionVar -q dropoffLocatorEnvelope;"), json!(1.0));
}
