//! Modify > Replace Objects: replaceObjects and performReplaceObjects with its option box.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn near(v: &Value, want: &[f64]) {
    let got: Vec<f64> = v.as_array().unwrap_or_else(|| panic!("{v}")).iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(got.len(), want.len(), "{v}");
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() < 1e-4, "{got:?} vs {want:?}");
    }
}

fn scene(c: &mut Core) {
    ok(c, "spaceLocator -n m1; move -a 1 2 3 m1; rotate -a 0 45 0 m1; scale -a 2 2 2 m1;");
    ok(c, "spaceLocator -n m2; move -a -4 0 0 m2; group -n grp m2;");
    ok(c, "polyCone -n src; move -a 0 9 0 src; rotate -a 10 0 0 src;");
}

#[test]
fn copies_take_place_rotation_and_scale() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "select -r m1 m2 src; replaceObjects 1 1 0 0;");
    let made: Vec<String> = serde_json::from_value(ok(&mut c, "ls -sl -l;")).unwrap();
    assert_eq!(made.len(), 2, "{made:?}");
    assert_eq!(ok(&mut c, "objExists m1;"), json!(false));
    assert_eq!(ok(&mut c, "objExists m2;"), json!(false));
    near(&ok(&mut c, &format!("xform -q -ws -t \"{}\";", made[0])), &[1.0, 2.0, 3.0]);
    near(&ok(&mut c, &format!("getAttr \"{}.rotate\";", made[0])), &[0.0, 45.0, 0.0]);
    near(&ok(&mut c, &format!("getAttr \"{}.scale\";", made[0])), &[2.0, 2.0, 2.0]);
    assert!(made[1].starts_with("|grp|"), "{made:?}");
    near(&ok(&mut c, &format!("xform -q -ws -t \"{}\";", made[1])), &[-4.0, 0.0, 0.0]);
    // The source stays as it was.
    near(&ok(&mut c, "getAttr src.translate;"), &[0.0, 9.0, 0.0]);
}

#[test]
fn instances_keep_source_rotation_and_originals() {
    let mut c = Core::new();
    scene(&mut c);
    ok(&mut c, "select -r m1 src; replaceObjects 0 0 1 1;");
    let made: Vec<String> = serde_json::from_value(ok(&mut c, "ls -sl -l;")).unwrap();
    assert_eq!(ok(&mut c, "objExists m1;"), json!(true));
    near(&ok(&mut c, &format!("getAttr \"{}.rotate\";", made[0])), &[10.0, 0.0, 0.0]);
    near(&ok(&mut c, &format!("getAttr \"{}.scale\";", made[0])), &[1.0, 1.0, 1.0]);
    near(&ok(&mut c, &format!("xform -q -ws -t \"{}\";", made[0])), &[1.0, 2.0, 3.0]);
    let shapes = ok(&mut c, &format!("listRelatives -s -f \"{}\";", made[0]));
    let shape = shapes[0].as_str().unwrap().to_string();
    let parents = ok(&mut c, &format!("listRelatives -ap -f \"{shape}\";"));
    assert_eq!(parents.as_array().unwrap().len(), 2, "{parents}");
    assert!(c.mel_checked("select -r src; replaceObjects 1 1 0 0;").is_err());
}

#[test]
fn perform_and_option_box() {
    let mut c = Core::new();
    for v in ["Rotation", "Scale", "Instance", "KeepOriginal"] {
        ok(&mut c, &format!("optionVar -remove replaceObjects{v};"));
    }
    assert_eq!(ok(&mut c, "performReplaceObjects 2;"), json!("replaceObjects 1 1 0 0"));
    ok(&mut c, "performReplaceObjects 1;");
    ok(&mut c, "checkBoxGrp -e -v2 0 replaceObjectsTransformControl; radioButtonGrp -e -sl 2 replaceObjectsTypeControl;");
    ok(&mut c, "checkBoxGrp -e -v1 1 replaceObjectsKeepControl; replaceObjectsCallback replaceObjectsOptions 0;");
    assert_eq!(ok(&mut c, "performReplaceObjects 2;"), json!("replaceObjects 1 0 1 1"));
    ok(&mut c, "replaceObjectsSetup replaceObjectsOptions 1; replaceObjectsCallback replaceObjectsOptions 0; hideOptionBox;");
    assert_eq!(ok(&mut c, "performReplaceObjects 2;"), json!("replaceObjects 1 1 0 0"));
    scene(&mut c);
    ok(&mut c, "select -r m1 src; performReplaceObjects 0;");
    assert_eq!(ok(&mut c, "objExists m1;"), json!(false));
}
