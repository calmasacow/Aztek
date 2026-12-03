//! Mesh > Booleans, the Hole face marking and the older Mesh > Transfer: performPolyBoolean, performPolyHoleFace and
//! performPolyTransfer with their option boxes.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn clear(c: &mut Core) {
    for v in ["polyBooleanOperation", "polyBooleanClassification", "polyHoleAssign", "polyTransferVertices", "polyTransferUVs", "polyTransferColors"] {
        ok(c, &format!("optionVar -remove {v};"));
    }
}

#[test]
fn boolean() {
    let mut c = Core::new();
    clear(&mut c);
    assert_eq!(ok(&mut c, "performPolyBoolean 2;"), json!("polyCBoolOp -operation 1 -classification 1"));
    ok(&mut c, "polyCube -n ba; polyCube -n bb; move 0.5 0.5 0.5 bb; select -r ba bb; performPolyBoolean 0;");
    assert_eq!(ok(&mut c, "ls -type polyCBoolOp;").as_array().unwrap().len(), 1);
    assert!(c.mel_checked("select -cl; performPolyBoolean 0;").is_err());
    ok(&mut c, "performPolyBoolean 1; radioButtonGrp -e -select 2 polyBooleanOperationRadio; performPolyBooleanCallback polyBooleanOptions 0;");
    assert_eq!(ok(&mut c, "performPolyBoolean 2;"), json!("polyCBoolOp -operation 2 -classification 1"));
    ok(&mut c, "performPolyBooleanSetup polyBooleanOptions 1;");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -select polyBooleanOperationRadio;"), json!(1));
    clear(&mut c);
}

#[test]
fn hole_and_transfer() {
    let mut c = Core::new();
    clear(&mut c);
    ok(&mut c, "polyPlane -n hp -sx 3 -sy 3; select -r hp.f[4];");
    assert_eq!(ok(&mut c, "performPolyHoleFace 0;"), json!("polyHole -assignHole 1"));
    ok(&mut c, "performPolyHoleFace 1; radioButtonGrp -e -select 2 polyHoleAssignRadio; select -r hp.f[4]; polyHoleCallback polyHoleOptions;");
    assert_eq!(ok(&mut c, "optionVar -q polyHoleAssign;"), json!(0));
    ok(&mut c, "polyHoleSetup polyHoleOptions 1;");
    assert!(c.mel_checked("select -cl; performPolyHoleFace 0;").is_err());

    assert_eq!(ok(&mut c, "performPolyTransfer 2;"), json!("polyTransfer -constructionHistory 1 -vertices 0 -uvSets 1 -vertexColor 0"));
    ok(&mut c, "polyPlane -n ta; polyPlane -n tb; polyEditUV -u 0.25 -v 0 tb.map[*];");
    ok(&mut c, "performPolyTransfer 1; checkBoxGrp -e -v1 1 polyTransferBoxes; performPolyTransferCallback polyTransferOptions 0;");
    ok(&mut c, "select -r ta tb; performPolyTransfer 0;");
    assert_eq!(ok(&mut c, "polyEditUV -q ta.map[0];"), ok(&mut c, "polyEditUV -q tb.map[0];"));
    assert!(c.mel_checked("select -r ta; performPolyTransfer 0;").is_err());
    ok(&mut c, "performPolyTransferSetup polyTransferOptions 1;");
    assert_eq!(ok(&mut c, "checkBoxGrp -q -v1 polyTransferBoxes;"), json!(false));
    clear(&mut c);
}
