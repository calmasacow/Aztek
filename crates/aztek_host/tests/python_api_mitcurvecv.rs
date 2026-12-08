//! maya.OpenMaya.MItCurveCV: a NURBS curve's control vertices walked in order, with their position and the CV
//! component that stands for the current one.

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
fn python_api_mitcurvecv() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()\ncmds.curve(n='c1', d=3, p=[(0,0,0),(0,5,0),(5,5,0),(5,0,0)])", &[]);
    expect(
        r#"
sel = om.MSelectionList(); sel.add('c1')
dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnNurbsCurve(dp)
it = om.MItCurveCV(dp)
print(om.MItCurveCV.className(), fn.numCVs(), it.isDone())
print(it.index(), [round(x, 4) for x in it.position()], [round(x, 4) for x in fn.cvPosition(0)])
cv = it.cv()
print(cv.apiType() == om.MFn.kCurveCVComponent, cv == it.currentItem())
seen = []
while not it.isDone():
    seen.append(it.index())
    print(it.next() is None)
print(seen, it.isDone(), it.index() == -1)
print(it.position() == om.MPoint())
print(it.hasHistoryOnCreate())
print(it.updateCurve() is None)
"#,
        &[
            "MItCurveCV 4 False",
            "0 [0.0, 0.0, 0.0, 1.0] [0.0, 0.0, 0.0, 1.0]",
            "True True",
            "True",
            "True",
            "True",
            "True",
            "[0, 1, 2, 3] True True",
            "True",
            "False",
            "True",
        ],
    );
    expect(
        r#"
print(it.reset() is None, it.isDone(), it.index())
print(it.reset(dp) is None, it.index())
obj = dp.node()
it2 = om.MItCurveCV(obj)
print(it2.isDone(), it.index(), it.position().y)
print(it2.setPosition(om.MPoint(1, 2, 3)) is None)
print([round(x, 4) for x in it2.position()])
print(it2.translateBy(om.MVector(1, 0, 4)) is None)
print([round(x, 4) for x in om.MFnNurbsCurve(dp).cvPosition(0)])
print(it2.updateCurve() is None, [round(x, 4) for x in it2.position()])
"#,
        &[
            "True False 0",
            "True 0",
            "False 0 0.0",
            "True",
            "[1.0, 2.0, 3.0, 1.0]",
            "True",
            "[2.0, 2.0, 7.0, 1.0]",
            "True [2.0, 2.0, 7.0, 1.0]",
        ],
    );
    expect(
        r#"
fncomp = om.MFnSingleIndexedComponent()
comp = fncomp.create(om.MFn.kCurveCVComponent)
fncomp.addElement(2)
it3 = om.MItCurveCV(dp, comp)
print(it3.index(), [round(x, 4) for x in it3.position()], it3.isDone())
it3.next()
print(it3.isDone(), it3.index())
try:
    bad = om.MFnSingleIndexedComponent().create(om.MFn.kMeshVertComponent)
    om.MItCurveCV(dp, bad)
    print("accepted")
except RuntimeError as e:
    print("refused", "component" in str(e))
try:
    om.MItCurveCV(om.MObject())
    print("null accepted")
except RuntimeError as e:
    print("null refused", type(e).__name__)
"#,
        &[
            "2 [5.0, 5.0, 0.0, 1.0] False",
            "True -1",
            "refused True",
            "null refused RuntimeError",
        ],
    );
}
