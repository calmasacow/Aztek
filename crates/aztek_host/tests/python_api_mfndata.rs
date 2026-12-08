//! maya.OpenMaya.MFnData: the data kind of a value object and the documented kinds.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::Value;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

fn expect(src: &str, want: &[&str]) {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

fn data_kinds() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
print([getattr(om.MFnData, n) for n in ("kMatrixArray", "kDynSweptGeometry", "kSubdSurface", "kNObject", "kNId", "kAny", "kFalloffFunction", "kLast")])

string_value = om.MFnStringData().create("hello")
print(om.MFnData(string_value).type() == om.MFnData.kString)
matrix_value = om.MFnMatrixData().create(om.MMatrix())
print(om.MFnData(matrix_value).type() == om.MFnData.kMatrix)
numeric_value = om.MFnNumericData().create(om.MFnNumericData.kDouble)
print(om.MFnData(numeric_value).type() == om.MFnData.kNumeric)

empty = om.MFnData()
print(empty.type() == om.MFnData.kInvalid, empty.object().isNull())
empty.setObject(string_value)
print(empty.type() == om.MFnData.kString, empty.object().isNull())

cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); node = om.MObject(); sel.getDependNode(0, node)
try:
    om.MFnData(node)
except RuntimeError as e:
    print(type(e).__name__, "incompatible" in str(e))
"#,
        &[
            "[12, 20, 21, 22, 23, 24, 25, 26]",
            "True",
            "True",
            "True",
            "True True",
            "True False",
            "RuntimeError True",
        ],
    );
}

#[test]
fn fn_data_types() {
    data_kinds();
}
