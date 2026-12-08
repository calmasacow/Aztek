//! The Python API 1.0 rich selection: its selection list, symmetry list, symmetry matrix and plane.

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

#[test]
fn python_api_mrichselection() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="cube")
cmds.polySphere(n="ball")
sel = om.MSelectionList(); sel.add("cube")
r = om.MRichSelection()
print(r.className())
r.setSelection(sel)
out = om.MSelectionList(); r.getSelection(out)
print(out.length(), out.getSelectionStrings())
head = om.MSelectionList(); head.add("ball")
r.setHeadSelection(head)
sym = om.MSelectionList()
print(r.getSymmetry(sym).statusCode(), sym.length(), sym.getSelectionStrings())
mat = om.MMatrix(); sp = om.MScriptUtil(); psp = sp.asIntPtr()
print(r.getSymmetryMatrix(mat, psp).statusCode(), mat.getElement(0, 0), om.MScriptUtil.getInt(psp) == om.MSpace.kObject)
dp = om.MDagPath(); out.getDagPath(0, dp)
mat2 = om.MMatrix()
print(r.getSymmetryMatrix(dp, om.MSpace.kWorld, mat2).statusCode(), mat2.getElement(0, 0), mat2.getElement(1, 1))
plane = om.MPlane()
print(r.getSymmetryPlane(dp, om.MSpace.kObject, plane).statusCode(), plane.normal().x, plane.distance())
copy = om.MRichSelection(r)
out2 = om.MSelectionList(); copy.getSelection(out2)
print(out2.length(), out2.getSelectionStrings())
print(r.clear().statusCode(), out.length())
r.getSelection(out); print(out.length())
r.getSymmetry(sym); print(sym.length())
print(r == r, isinstance(r, om.MRichSelection))
"#,
        &[
            "MRichSelection",
            "1 ['cube']",
            "0 1 ['ball']",
            "0 -1.0 True",
            "0 -1.0 1.0",
            "0 1.0 0.0",
            "1 ['cube']",
            "0 1",
            "0",
            "0",
            "True True",
        ],
    );
}
