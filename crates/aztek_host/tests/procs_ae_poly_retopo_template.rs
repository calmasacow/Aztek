//! The polyRetopo Attribute Editor page: the retopology statistics, the live-update switch, the feature-preservation
//! rows and the axis-position radio group.

use aztek_host::Core;
use serde_json::json;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn rig(c: &mut Core) {
    ok(c, "source AEpolyRetopoTemplate;");
    ok(c, "string $node = `createNode polyRetopo -name retopo1`; window -title \"Retopology\" retopoTestWindow; formLayout retopoTestForm;");
}

#[test]
fn template_and_realtime_switch() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);

    ok(&mut c, "AEpolyRetopoTemplate(\"retopo1\");");
    assert_eq!(ok(&mut c, "iconTextStaticLabel -exists ReformStats;"), json!(true));
    assert_eq!(ok(&mut c, "text -exists FaceCountLabel;"), json!(true));
    assert_eq!(ok(&mut c, "symbolButton -exists RealTimeUpdate;"), json!(true));
    ok(&mut c, "AEpolyRetopoTemplate_New(\"retopo1\"); AEpolyRetopoTemplate_Replace(\"retopo1\");");
    ok(&mut c, "AEpolyRetopoTemplate_Update(\"retopo1\", \"retopoTestWindow|retopoTestForm\");");
    assert!(text(&mut c, "text -query -label FaceCountLabel;").contains("Faces"));

    ok(&mut c, "setAttr \"retopo1.nodeState\" 2; AEpolyRetopoTemplate__ToggleRealtime(\"retopo1\");");
    assert_eq!(int(&mut c, "getAttr \"retopo1.nodeState\";"), 0);
    ok(&mut c, "AEpolyRetopoTemplate__ToggleRealtime(\"retopo1\");");
    assert_eq!(int(&mut c, "getAttr \"retopo1.nodeState\";"), 2);

    ok(&mut c, "AEpolyRetopo_ToggleEdgesByAngle(\"retopo1\");");
    ok(&mut c, "AEpolyRetopo_ToggleSymmetry(\"retopo1\");");
    ok(&mut c, "AEpolyRetopo_ToggleUseTags(\"retopo1\");");
    ok(&mut c, "AEpolyRetopo_FeatureTagsChanged(\"retopo1\");");
    ok(&mut c, "AEpolyRetopoTargetFaceCountChanged(\"retopo1\");");
}

#[test]
fn preserve_and_axis_controls() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    rig(&mut c);
    ok(&mut c, "AEpolyRetopoTemplate(\"retopo1\");");

    ok(&mut c, "AERetopoPreserveAttrsNew(\"retopo1.preserveHardEdges\"); AERetopoPreserveAttrsReplace(\"retopo1.preserveHardEdges\");");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists preserveHardEdgesCtrlGrp;"), json!(true));

    ok(&mut c, "setAttr \"retopo1.axisPosition\" 2; AERetopoAxisPositionAttrsNew(\"retopo1.axisPosition\");");
    assert_eq!(ok(&mut c, "radioButtonGrp -exists axisPosition_RBG;"), json!(true));
    assert_eq!(int(&mut c, "radioButtonGrp -query -select axisPosition_RBG;"), 2);
    ok(&mut c, "AERetopoAxisPositionAttrsEnableState(0);");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -enable axisPosition_RBG;"), json!(false));
    ok(&mut c, "AERetopoAxisPositionAttrsEnableState(1);");
    assert_eq!(ok(&mut c, "radioButtonGrp -query -enable axisPosition_RBG;"), json!(true));
    ok(&mut c, "setAttr \"retopo1.axisPosition\" 1; AERetopoAxisPositionAttrsReplace(\"retopo1.axisPosition\");");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select axisPosition_RBG;"), 1);
    ok(&mut c, "setAttr \"retopo1.axisPosition\" 0; AERetopoAxisPositionSync(\"retopo1.axisPosition\", \"axisPosition_RBG\");");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select axisPosition_RBG;"), 0);
    ok(&mut c, "radioButtonGrp -edit -select 2 axisPosition_RBG; AERetopoAxisPositionAttrChangeFromUI(\"retopo1.axisPosition\", \"axisPosition_RBG\");");
    assert_eq!(int(&mut c, "getAttr \"retopo1.axisPosition\";"), 2);
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/ae_poly_retopo_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
