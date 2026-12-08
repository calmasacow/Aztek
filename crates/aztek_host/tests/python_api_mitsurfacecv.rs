//! maya.OpenMaya.MItSurfaceCV: a NURBS surface's control vertices, walked a row at a time.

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

fn surface_cvs() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()\ncmds.nurbsPlane(n='pl', u=3, v=2, lr=1, w=4, ch=False)", &[]);
    expect(
        r#"
sel = om.MSelectionList(); sel.add('pl')
dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnNurbsSurface(dp)
print(fn.numCVsInU(), fn.numCVsInV())
it = om.MItSurfaceCV(dp)
print(om.MItSurfaceCV.className(), it.isDone(), it.isRowDone(), it.index(), it.getIndex())
print([round(x, 4) for x in it.position()], [round(x, 4) for x in fn.cvPosition(0, 0)])
rows = []
while not it.isDone():
    row = []
    while not it.isRowDone():
        row.append(it.index())
        it.next()
    rows.append(row)
    it.nextRow()
print(len(rows), rows[0], rows[1])
print(it.isDone(), it.index())
it.reset()
print(it.isDone(), it.isRowDone(), it.index())
u = om.MScriptUtil(); u.createFromInt(-1)
v = om.MScriptUtil(); v.createFromInt(-1)
print(it.getIndex(u.asIntPtr(), v.asIntPtr()), om.MScriptUtil.getInt(u.asIntPtr()), om.MScriptUtil.getInt(v.asIntPtr()))
it.next()
print(it.getIndex())
"#,
        &[
            "6 5",
            "MItSurfaceCV False False 0 (0, 0)",
            "[-0.0, 2.0, 2.0, 1.0] [-0.0, 2.0, 2.0, 1.0]",
            "5 [0, 5, 10, 15, 20, 25] [1, 6, 11, 16, 21, 26]",
            "True -1",
            "False False 0",
            "None 0 0",
            "(1, 0)",
        ],
    );
}

fn rows_along_v() {
    expect(
        r#"
it = om.MItSurfaceCV(dp, om.MObject(), False)
rows = []
while not it.isDone():
    row = []
    while not it.isRowDone():
        row.append(it.index())
        it.next()
    rows.append(row)
    it.nextRow()
print(len(rows), rows[0], rows[1], rows[-1])
it2 = om.MItSurfaceCV(dp, False)
print(it2.index(), it2.getIndex())
"#,
        &[
            "6 [0, 1, 2, 3, 4] [5, 6, 7, 8, 9] [25, 26, 27, 28, 29]",
            "0 (0, 0)",
        ],
    );
}

fn items_and_edits() {
    expect(
        r#"
it = om.MItSurfaceCV(dp)
c = it.cv(); i = it.currentItem()
print(c.apiType() == om.MFn.kSurfaceCVComponent, i.apiType() == om.MFn.kSurfaceCVComponent, c == i)
print(it.hasHistoryOnCreate(), it.updateSurface())
try:
    it.setPosition(om.MPoint(1, 2, 3))
    print("set ok")
except RuntimeError as e:
    print("set refused", "not in Aztek yet" in str(e))
try:
    it.translateBy(om.MVector(1, 0, 0))
    print("move ok")
except RuntimeError as e:
    print("move refused", "not in Aztek yet" in str(e))
print(it.position().x != 0.0 or it.position().y != 0.0)
obj = om.MObject(); sel.getDependNode(0, obj)
shape = om.MItSurfaceCV(dp.node())
print(shape.isDone(), shape.index())
"#,
        &[
            "True True True",
            "False None",
            "set refused True",
            "move refused True",
            "True",
            "False 0",
        ],
    );
}

fn history() {
    expect("cmds.nurbsPlane(n='pl2', u=2, v=2, ch=True)", &[]);
    expect(
        r#"
sel2 = om.MSelectionList(); sel2.add('pl2')
dp2 = om.MDagPath(); sel2.getDagPath(0, dp2); dp2.extendToShape()
it = om.MItSurfaceCV(dp2)
print(it.hasHistoryOnCreate(), it.isDone(), cmds.listHistory('pl2'))
try:
    bad = om.MItSurfaceCV(om.MObject())
    print("null accepted", bad.isDone())
except RuntimeError:
    print("null refused")
"#,
        &[
            "True False ['plShape2', 'makeNurbPlane1']",
            "null refused",
        ],
    );
}

#[test]
fn python_api_mitsurfacecv() {
    aztek_init();
    surface_cvs();
    rows_along_v();
    items_and_edits();
    history();
}
