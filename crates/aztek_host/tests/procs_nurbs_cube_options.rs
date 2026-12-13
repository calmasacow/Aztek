//! The NURBS Cube option box accepts dimensions and saves ratios for the primitive command.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn nurbs_cube_option_box_uses_dimensions() {
    let mut c = Core::new();
    ok(&mut c, "performNurbsCube 1; nurbsCubeSetup nurbsCubeOptions 1;");
    for (field, min) in [("nurbsCubeWidth", 0.0001), ("nurbsCubeLengthRatio", 0.0), ("nurbsCubeHeightRatio", 0.0)] {
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fieldMinValue {field};")).as_f64(), Some(min));
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -fieldMaxValue {field};")).as_f64(), Some(1000.0));
        assert_eq!(ok(&mut c, &format!("floatSliderGrp -q -maxValue {field};")).as_f64(), Some(100.0));
    }
    ok(&mut c, "floatSliderGrp -e -v 2 nurbsCubeWidth; floatSliderGrp -e -v 3 nurbsCubeLengthRatio; floatSliderGrp -e -v 4 nurbsCubeHeightRatio;");
    ok(&mut c, "intSliderGrp -e -v 2 nurbsCubePatchesU; intSliderGrp -e -v 3 nurbsCubePatchesV; nurbsCubeCallback nurbsCubeOptions 1;");
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 1);
    let bounds = ok(&mut c, "xform -q -ws -bb nurbsCube1;");
    assert_eq!(bounds, json!([-1.0, -2.0, -1.5, 1.0, 2.0, 1.5]));
    assert_eq!(ok(&mut c, "getAttr makeNurbCube1.patchesU;"), json!(2));
    assert_eq!(ok(&mut c, "getAttr makeNurbCube1.patchesV;"), json!(3));

    ok(&mut c, "floatSliderGrp -e -v 8 nurbsCubeLengthRatio; nurbsCubeSetup nurbsCubeOptions 0;");
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsCubeLengthRatio;"), json!(3.0));
    assert_eq!(ok(&mut c, "floatSliderGrp -q -v nurbsCubeHeightRatio;"), json!(4.0));
    ok(&mut c, "nurbsCubeSetup nurbsCubeOptions 1;");
    assert_eq!(ok(&mut c, "performNurbsCube 2;"), json!("nurbsCube -ax 0 1 0 -w 1 -lr 1 -hr 1 -d 3 -u 1 -v 1 -ch 1"));
}
