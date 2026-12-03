//! Surfaces > Bevel Plus: performBevelPlus with its option box, bevelPlusPreset, bevelPlusSetOptionVars and the
//! tool script. Smooth Curve's tool script too.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &[
    "Attach", "OutputPolygons", "Tolerance", "Sides", "Width", "Depth", "ExtrudeDepth", "Caps", "InsideCurves",
    "OuterStyle", "InnerStyle", "SameStyle", "PolyFormat", "PolyCount", "PolyTypeU", "PolyNumberU", "PolyTypeV",
    "PolyNumberV",
];

fn reset(c: &mut Core) {
    for v in VARS {
        ok(c, &format!("optionVar -remove bevelPlus{v};"));
    }
}

#[test]
fn bevel_plus_preset_and_perform() {
    let mut c = Core::new();
    reset(&mut c);
    ok(&mut c, "circle -nr 0 1 0 -n bp1; circle -nr 0 1 0 -n bp2; move 3 0 0 bp2;");
    assert!(c.mel_checked("select -cl; bevelPlusPreset 1 1 1 0.01 4 0.1 0.1 0.5 4 0 1 1 3 200 1 1 1 1;").is_err());
    ok(&mut c, "select -r bp1 bp2; bevelPlusPreset 1 1 1 0.01 2 0.2 0.1 0.5 3 0 1 1 3 200 1 1 1 1;");
    assert_eq!(ok(&mut c, "ls -type bevelPlus;").as_array().unwrap().len(), 2);
    assert_eq!(ok(&mut c, "ls -sl;").as_array().unwrap().len(), 2);
    assert_eq!(ok(&mut c, "getAttr bevelPlus1.numberOfSides;"), json!(2));
    assert_eq!(ok(&mut c, "getAttr bevelPlus1.capSides;"), json!(3));
    assert_eq!(ok(&mut c, "getAttr bevelPlus1.width;"), json!(0.2));

    let cmd = ok(&mut c, "performBevelPlus 2 \"\";");
    assert_eq!(cmd, json!("bevelPlusPreset(1,1,1,0.01,4,0.1,0.1,0.25,4,0,1,1,3,200,1,1,1,1)"));
    ok(&mut c, "select -r bp1; performBevelPlus 0 \"\";");
    assert_eq!(ok(&mut c, "ls -type bevelPlus;").as_array().unwrap().len(), 3);

    // The option box: only the start bevelled, no caps, a separate inner style.
    ok(&mut c, "performBevelPlus 1 \"\"; checkBoxGrp -e -v2 0 bevelPlusSidesControl; BevelSideCheckBoxChange;");
    ok(&mut c, "checkBoxGrp -e -v1 0 -v2 0 bevelPlusCapsControl; checkBoxGrp -e -v1 0 bevelPlusSameStyleControl;");
    ok(&mut c, "intFieldGrp -e -v1 2 bevelPlusInnerStyleControl; BevelInnerStyleCheckBoxChange;");
    ok(&mut c, "radioButtonGrp -e -sl 1 bevelPlusOutputControl; bevelPlusCallback bevelPlusOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performBevelPlus 2 \"\";"),
        json!("bevelPlusPreset(1,0,1,0.01,2,0.1,0.1,0.25,1,0,1,2,3,200,1,1,1,1)")
    );
    ok(&mut c, "bevelPlusPolyVisibility bevelPlusOptions 0; bevelPlusVisibility;");
    ok(&mut c, "bevelPlusSetup bevelPlusOptions 1 \"\";");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v2 bevelPlusSidesControl;"), json!(true));
    reset(&mut c);
}

#[test]
fn bevel_plus_and_smooth_curve_tool_scripts() {
    let mut c = Core::new();
    reset(&mut c);
    for (kind, perf) in [("bevelPlus", "performBevelPlus"), ("smoothCurve", "performSmoothCurve")] {
        let cap = format!("{}{}", kind[..1].to_uppercase(), &kind[1..]);
        ok(&mut c, &format!("optionVar -iv modelWithTool{cap} 0;"));
        assert_eq!(ok(&mut c, &format!("{kind}ToolScript 2;")), ok(&mut c, &format!("{perf} 2 \"\";")));
        ok(&mut c, &format!("optionVar -iv modelWithTool{cap} 1; {kind}ToolScript 4;"));
        assert_eq!(ok(&mut c, "currentCtx;"), json!(format!("{kind}Context")));
        ok(&mut c, &format!("{kind}ToolSetup 1 {kind}Context; {kind}Properties; {kind}Values {kind}Context;"));
        ok(&mut c, &format!("optionVar -remove modelWithTool{cap}; optionVar -remove {kind}Euc; optionVar -remove {kind}Lac;"));
    }
    reset(&mut c);
    ok(&mut c, "optionVar -remove smoothCurveSmoothness; optionVar -remove smoothCurveKeepOriginal;");
}
