//! Surfaces > Reverse Direction and Surfaces > Loft as actions and as tools (performSurfaceReverse with
//! reverseSurfaceToolScript, performLoft with loftToolScript), Modify > Align Objects (performAlignObjects), and
//! performCreateSet and performCreatePartition.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn remove(c: &mut Core, names: &[&str]) {
    for n in names {
        ok(c, &format!("optionVar -remove {n};"));
    }
}

const REV: &[&str] = &["reverseSurfaceDirection", "reverseSurfaceKeepOriginal", "reverseSurfaceEuc", "reverseSurfaceLac", "modelWithToolReverseSurface"];
const LOFT: &[&str] = &["loftUniform", "loftAutoReverse", "loftClose", "loftDegree", "loftSectionSpans", "loftPolygon", "loftEuc", "loftLac", "modelWithToolLoft"];

#[test]
fn reverse_surface_procedures() {
    let mut c = Core::new();
    remove(&mut c, REV);
    assert_eq!(ok(&mut c, "performSurfaceReverse 2 \"\";"), json!("reverseSurface -constructionHistory 1 -replaceOriginal 1 -direction 0"));
    ok(&mut c, "nurbsPlane -n rs; select -r rs; reverseSurfaceToolScript 0;");
    assert_eq!(ok(&mut c, "size(`ls -type reverseSurface`);"), json!(1));

    ok(&mut c, "performSurfaceReverse 1 \"\"; radioButtonGrp -e -sl 3 reverseSurfaceDirectionButtons; reverseSurfaceCallback reverseSurfaceOptions 0 \"\";");
    assert_eq!(ok(&mut c, "performSurfaceReverse 2 \"\";"), json!("reverseSurface -constructionHistory 1 -replaceOriginal 1 -direction 2"));
    ok(&mut c, "reverseSurfaceSetup reverseSurfaceOptions 1 \"\";");
    assert_eq!(ok(&mut c, "radioButtonGrp -q -sl reverseSurfaceDirectionButtons;"), json!(1));

    ok(&mut c, "optionVar -iv modelWithToolReverseSurface 1; reverseSurfaceToolScript 4;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("reverseSurfaceContext"));
    assert!(c.mel_checked("select -cl; performSurfaceReverse 0 \"\";").is_err());
    remove(&mut c, REV);
}

#[test]
fn loft_procedures() {
    let mut c = Core::new();
    remove(&mut c, LOFT);
    assert_eq!(
        ok(&mut c, "performLoft 2 \"\";"),
        json!("loft -constructionHistory 1 -uniform 1 -close 0 -autoReverse 1 -degree 3 -sectionSpans 1 -range 0 -polygon 0 -reverseSurfaceNormals 1")
    );
    ok(&mut c, "circle -n lfA; circle -n lfB; move 0 0 2 lfB; circle -n lfC; move 0 0 4 lfC; select -r lfA lfB lfC; loftToolScript 0;");
    assert_eq!(ok(&mut c, "size(`ls -type loft`);"), json!(1));
    assert_eq!(ok(&mut c, "size(`ls -type nurbsSurface`);"), json!(1));

    ok(&mut c, "performLoft 1 \"\"; radioButtonGrp -e -sl 1 loftDegreeButtons; intSliderGrp -e -v 3 loftSpansSlider; checkBoxGrp -e -v2 1 loftReverseCloseBoxes;");
    ok(&mut c, "loftCallback loftOptions 0 \"\";");
    assert_eq!(
        ok(&mut c, "performLoft 2 \"\";"),
        json!("loft -constructionHistory 1 -uniform 1 -close 1 -autoReverse 1 -degree 1 -sectionSpans 3 -range 0 -polygon 0 -reverseSurfaceNormals 1")
    );
    ok(&mut c, "loftSetup loftOptions 1 \"\";");
    assert_eq!(ok(&mut c, "intSliderGrp -q -v loftSpansSlider;"), json!(1));

    ok(&mut c, "optionVar -iv modelWithToolLoft 1; loftToolScript 4;");
    assert_eq!(ok(&mut c, "currentCtx;"), json!("loftContext"));
    assert_eq!(ok(&mut c, "scriptCtx -q -fcs loftContext;"), json!("loftToolScript 0"));
    assert!(c.mel_checked("select -cl; performLoft 0 \"\";").is_err());
    remove(&mut c, LOFT);
}

const ALIGN: &[&str] = &["alignObjectsMode", "alignObjectsX", "alignObjectsY", "alignObjectsZ", "alignObjectsTo"];

#[test]
fn align_objects_procedure() {
    let mut c = Core::new();
    remove(&mut c, ALIGN);
    assert_eq!(ok(&mut c, "performAlignObjects 2;"), json!("align -x min"));
    ok(&mut c, "polyCube -n alA; move 0 0 0 alA; polyCube -n alB; move 4 2 0 alB; select -r alA alB; performAlignObjects 0;");
    assert_eq!(ok(&mut c, "getAttr alB.tx;"), json!(2.0));
    assert_eq!(ok(&mut c, "getAttr alA.tx;"), json!(2.0));

    ok(&mut c, "performAlignObjects 1; optionMenuGrp -e -sl 3 alignObjectsModeMenu; checkBoxGrp -e -v1 0 -v2 1 alignObjectsAxisBoxes; radioButtonGrp -e -sl 2 alignObjectsToButtons;");
    ok(&mut c, "performAlignObjectsCallback alignObjectsOptions 0;");
    assert_eq!(ok(&mut c, "performAlignObjects 2;"), json!("align -y max -alignToLead true"));
    ok(&mut c, "select -r alA alB; performAlignObjects 0;");
    assert_eq!(ok(&mut c, "getAttr alA.ty;"), json!(2.0));
    assert_eq!(ok(&mut c, "getAttr alB.ty;"), json!(2.0));
    ok(&mut c, "performAlignObjectsSetup alignObjectsOptions 1;");
    assert_eq!(ok(&mut c, "optionMenuGrp -q -sl alignObjectsModeMenu;"), json!(1));
    assert!(c.mel_checked("select -r alA; performAlignObjects 0;").is_err());
    remove(&mut c, ALIGN);
}

#[test]
fn create_set_and_partition_procedures() {
    let mut c = Core::new();
    remove(&mut c, &["createSetName", "createPartitionName"]);
    assert_eq!(ok(&mut c, "performCreateSet 2;"), json!("sets -name \"set\""));
    assert_eq!(ok(&mut c, "performCreatePartition 2;"), json!("partition -name \"partition\""));
    ok(&mut c, "polyCube -n csA; select -r csA; performCreateSet 1; textFieldGrp -e -tx \"mySet\" createSetNameField; createSetCallback createSetOptions 1;");
    assert_eq!(ok(&mut c, "sets -q mySet;"), json!(["csA"]));
    ok(&mut c, "select -r -ne mySet; performCreatePartition 0;");
    assert_eq!(ok(&mut c, "partition -q partition;"), json!(["mySet"]));
    ok(&mut c, "createSetSetup createSetOptions 1;");
    assert_eq!(ok(&mut c, "textFieldGrp -q -tx createSetNameField;"), json!("set"));
    remove(&mut c, &["createSetName", "createPartitionName"]);
}
