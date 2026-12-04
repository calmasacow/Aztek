//! Deform > Blend Shape: performBlendShape with its option box and getDeformerSet.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

const VARS: &[&str] = &["blendShapeName", "blendShapeEnvelope", "blendShapeOrigin", "blendShapeInBetween", "blendShapeTopologyCheck", "blendShapeDeformationOrder"];

#[test]
fn blend_shape() {
    let mut c = Core::new();
    for v in VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
    let def = "blendShape -envelope 1 -origin local -topologyCheck 1";
    assert_eq!(ok(&mut c, "performBlendShape(2, 1);"), json!(def));
    ok(&mut c, "polyCube -n base; polyCube -n tgt; move -r 0 1 0 tgt.vtx[2:5]; select -r tgt base;");
    ok(&mut c, "performBlendShape(0, 1);");
    let nodes = ok(&mut c, "ls -type blendShape;");
    assert_eq!(nodes.as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; performBlendShape(0, 1);").is_err());
    assert_eq!(ok(&mut c, "getDeformerSet nothingHere;"), json!(""));
    ok(&mut c, &format!("getDeformerSet {};", nodes[0].as_str().unwrap()));

    ok(&mut c, "performBlendShape(1, 1);");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex blendShapeTabs;"), json!(1));
    ok(&mut c, "textFieldGrp -e -text faceShapes blendShapeNameControl; radioButtonGrp -e -select 2 blendShapeOriginControl;");
    ok(&mut c, "optionMenuGrp -e -select 6 blendShapeDeformationOrderControl; blendShapeCallback blendShapeTabs 0;");
    assert_eq!(ok(&mut c, "performBlendShape(2, 1);"), json!("blendShape -name \"faceShapes\" -envelope 1 -origin world -frontOfChain -topologyCheck 1"));
    // Without respecting the options, the factory settings.
    assert_eq!(ok(&mut c, "performBlendShape(2, 0);"), json!(def));
    ok(&mut c, "polyCube -n base2; polyCube -n tgt2; select -r tgt2 base2; performBlendShape(0, 1);");
    assert_eq!(ok(&mut c, "objExists faceShapes;"), json!(true));
    ok(&mut c, "blendShapeSetup blendShapeTabs 1 2;");
    assert_eq!(ok(&mut c, "tabLayout -q -selectTabIndex blendShapeTabs;"), json!(2));
    assert_eq!(ok(&mut c, "performBlendShape(2, 1);"), json!(def));
    for v in VARS {
        ok(&mut c, &format!("optionVar -remove {v};"));
    }
}
