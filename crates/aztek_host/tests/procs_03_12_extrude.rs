//! Surfaces > Extrude and Surfaces > Bevel run: extrudeSetOptionVars, performSweepPreset, extrudePreset,
//! bevelSetOptionVars and bevelPreset.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core, ty: &str) -> usize {
    ok(c, &format!("ls -type {ty};")).as_array().map_or(0, |a| a.len())
}

const EXTRUDE_VARS: &[&str] = &[
    "Style", "PathFixed", "CurveRangePartial", "OutputPolygons", "UseComponentPivot", "UseProfileNormal",
    "DirectionType", "DirectionX", "DirectionY", "DirectionZ", "Length", "Rotation", "Scale", "DegreeAlongLength",
];

const BEVEL_VARS: &[&str] = &[
    "CurveRangePartial", "OutputPolygons", "UseGlobalTol", "Tolerance", "Width", "Depth", "ExtrudeHeight",
    "AttachSurfaces", "Corner", "NSides", "CapEdge",
];

#[test]
fn sweep_and_extrude_presets() {
    let mut c = Core::new();
    // Distance: each curve on its own, along the direction given.
    ok(&mut c, "circle -nr 0 1 0 -n prof1; circle -nr 0 1 0 -n prof2; move 3 0 0 prof2;");
    ok(&mut c, "select -r prof1 prof2; performSweepPreset 1 0 0 0 0 1 0 0 1 0 2.5 0 1 1;");
    assert_eq!(count(&mut c, "extrude"), 2);
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 2);
    assert_eq!(ok(&mut c, "getAttr extrude1.extrudeType;"), json!(0));
    assert_eq!(ok(&mut c, "getAttr extrude1.length;"), json!(2.5));
    assert!(c.mel_checked("select -cl; performSweepPreset 1 0 0 0 0 1 0 0 1 0 2.5 0 1 1;").is_err());

    // Tube: the profile swept along the path picked last, twisted and scaled.
    ok(&mut c, "curve -d 1 -p 0 0 0 -p 0 4 0 -n path;");
    ok(&mut c, "select -r prof1 path; performSweepPreset 1 0 0 2 0 1 1 0 0 0 1 45 0.5 3;");
    assert_eq!(count(&mut c, "extrude"), 3);
    assert_eq!(ok(&mut c, "getAttr extrude3.extrudeType;"), json!(2));
    assert_eq!(ok(&mut c, "getAttr extrude3.rotation;"), json!(45.0));
    assert_eq!(ok(&mut c, "getAttr extrude3.scale;"), json!(0.5));
    assert!(c.mel_checked("select -r path; performSweepPreset 1 0 0 2 0 1 1 0 0 0 1 0 1 3;").is_err());

    // extrudePreset: no twist or scale.
    ok(&mut c, "select -r prof2 path; extrudePreset 1 0 0 1 0 1 1 0 0 0 1;");
    assert_eq!(count(&mut c, "extrude"), 4);
    assert_eq!(ok(&mut c, "getAttr extrude4.extrudeType;"), json!(1));
    assert_eq!(ok(&mut c, "getAttr extrude4.scale;"), json!(1.0));
}

#[test]
fn perform_extrude_runs() {
    let mut c = Core::new();
    for v in EXTRUDE_VARS {
        ok(&mut c, &format!("optionVar -remove extrude{v};"));
    }
    ok(&mut c, "optionVar -fv extrudeLength 7; extrudeSetOptionVars 0;");
    assert_eq!(ok(&mut c, "optionVar -q extrudeLength;"), json!(7.0));
    ok(&mut c, "extrudeSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q extrudeLength;"), json!(1.0));
    assert_eq!(ok(&mut c, "optionVar -q extrudeStyle;"), json!(2));
    let cmd = ok(&mut c, "performExtrude 2 \"\";");
    assert!(cmd.as_str().unwrap().starts_with("performSweepPreset("), "{cmd}");

    ok(&mut c, "circle -nr 0 1 0 -n pe; curve -d 1 -p 0 0 0 -p 0 3 0 -n pp; select -r pe pp;");
    ok(&mut c, "performExtrude 0 \"\";");
    assert_eq!(count(&mut c, "extrude"), 1);
    assert_eq!(ok(&mut c, "getAttr extrude1.extrudeType;"), json!(2));
    for v in EXTRUDE_VARS {
        ok(&mut c, &format!("optionVar -remove extrude{v};"));
    }
}

#[test]
fn bevel_preset_and_perform_bevel() {
    let mut c = Core::new();
    for v in BEVEL_VARS {
        ok(&mut c, &format!("optionVar -remove bevel{v};"));
    }
    ok(&mut c, "circle -nr 0 1 0 -n bc;");
    ok(&mut c, "select -r bc; bevelPreset 1 0 0 0.01 3 1 0.2 0.3 2 1 2;");
    assert_eq!(count(&mut c, "bevel"), 1);
    assert_eq!(ok(&mut c, "getAttr bevel1.numberOfSides;"), json!(3));
    assert_eq!(ok(&mut c, "getAttr bevel1.width;"), json!(0.2));
    assert_eq!(ok(&mut c, "getAttr bevel1.extrudeDepth;"), json!(2.0));
    assert_eq!(ok(&mut c, "getAttr bevel1.cornerType;"), json!(1));
    assert_eq!(ok(&mut c, "getAttr bevel1.bevelShapeType;"), json!(2));
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; bevelPreset 1 0 0 0.01 3 1 0.2 0.3 2 1 2;").is_err());

    ok(&mut c, "bevelSetOptionVars 1;");
    assert_eq!(ok(&mut c, "optionVar -q bevelNSides;"), json!(4));
    let cmd = ok(&mut c, "performBevel 2 \"\";");
    assert!(cmd.as_str().unwrap().starts_with("bevelPreset("), "{cmd}");
    ok(&mut c, "optionVar -iv bevelNSides 2; select -r bc; performBevel 0 \"\";");
    assert_eq!(count(&mut c, "bevel"), 2);
    assert_eq!(ok(&mut c, "getAttr bevel2.numberOfSides;"), json!(2));
    for v in BEVEL_VARS {
        ok(&mut c, &format!("optionVar -remove bevel{v};"));
    }
}
