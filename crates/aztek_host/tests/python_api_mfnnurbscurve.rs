//! maya.OpenMaya.MFnNurbsCurve: measurement, copying, rebuilding and the curve's shape queries.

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
    let errors: Vec<&String> = l
        .iter()
        .filter(|(k, _)| *k == 2)
        .map(|(_, t)| t)
        .filter(|t| !t.starts_with("# Error: RuntimeError: (kNotImplemented): The host"))
        .collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}");
}

fn curves() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
doc = "type create createWithEditPoints copy reverse makeMultipleEndKnots cv getCV setCV form degree numCVs numSpans numKnots getKnotDomain getKnots setKnots setKnot cvs getCVs setCVs knot removeKnot isPointOnCurve getPointAtParam getParamAtPoint isParamOnCurve normal tangent getDerivativesAtParm isPlanar closestPoint distanceToPoint area length findParamFromLength findLengthFromParam hasHistoryOnCreate updateCurve rebuild className".split()
print(all(hasattr(om.MFnNurbsCurve, n) for n in doc), [n for n in doc if not hasattr(om.MFnNurbsCurve, n)])

def as_fn(name):
    sel = om.MSelectionList(); sel.add(name)
    dp = om.MDagPath(); sel.getDagPath(0, dp)
    return om.MFnNurbsCurve(dp)

circle = cmds.circle(r=2)[0]
cf = as_fn(circle)
print(round(cf.area(), 1))

line = cmds.curve(d=1, p=[(0, 0, 0), (4, 0, 0)])
lf = as_fn(line)
print(lf.hasHistoryOnCreate(), cf.hasHistoryOnCreate())

src = lf.object()
cp = om.MFnNurbsCurve()
made = cp.copy(src)
print(made.isNull(), cp.numCVs(), cp.form() == om.MFnNurbsCurve.kOpen)

ep = om.MFnNurbsCurve()
pts = om.MPointArray()
pts.append(om.MPoint(0, 0, 0)); pts.append(om.MPoint(0, 2, 0)); pts.append(om.MPoint(2, 2, 0)); pts.append(om.MPoint(2, 0, 0))
epo = ep.createWithEditPoints(pts, 3, om.MFnNurbsCurve.kOpen, False, False, True)
print(epo.isNull(), ep.numCVs() > 0, ep.degree())

print(round(lf.distanceToPoint(om.MPoint(2, 3, 0)), 4))

pos = om.MPoint(); du = om.MVector(); duu = om.MVector()
lo = om.MScriptUtil(); lo.createFromDouble(0); lp = lo.asDoublePtr()
hi = om.MScriptUtil(); hi.createFromDouble(0); hp = hi.asDoublePtr()
lf.getKnotDomain(lp, hp)
mid = (om.MScriptUtil.getDouble(lp) + om.MScriptUtil.getDouble(hp)) * 0.5
print(lf.getDerivativesAtParm(mid, pos, du, om.MSpace.kObject, duu), round(pos.x, 4), du.x > 0, round(duu.length(), 4))

planar = cmds.curve(d=1, p=[(0, 0, 0), (1, 2, 0), (3, 1, 0), (4, 0, 0)])
pf = as_fn(planar)
pn = om.MVector()
print(pf.isPlanar(pn), round(abs(pn.z), 4))
twisted = cmds.curve(d=3, p=[(0, 0, 0), (1, 2, 1), (2, 2, -1), (3, 0, 0)])
tf = as_fn(twisted)
print(tf.isPlanar(om.MVector()))

n = tf.normal(mid)
print(round(n.length(), 4))

print(lf.makeMultipleEndKnots(), lf.numSpans())
rebuilt = lf.rebuild(2, 1, 1, 0, True, True, False, 0.01)
print(rebuilt.isNull(), lf.numSpans())

before = lf.cvPositions()
print(lf.reverse(), round(lf.cvPositions()[0].x, 4), round(before[0].x, 4))

try:
    lf.cv(0)
except RuntimeError as e:
    print("cv", "(kNotImplemented)" in str(e))
try:
    lf.cvs(0, 1)
except RuntimeError as e:
    print("cvs", "(kNotImplemented)" in str(e))
try:
    lf.setKnot(0, 0.5)
except RuntimeError as e:
    print("setKnot", "(kNotImplemented)" in str(e))
try:
    lf.setKnots(lf.knots(), 0, 1)
except RuntimeError as e:
    print("setKnots", "(kNotImplemented)" in str(e))
try:
    lf.removeKnot(0.5)
except RuntimeError as e:
    print("removeKnot", "(kNotImplemented)" in str(e))
"#,
        &[
            "True []",
            "12.5",
            "False True",
            "False 2 True",
            "False True 3",
            "3.0",
            "None 2.0 True 0.0",
            "True 1.0",
            "False",
            "1.0",
            "None 1",
            "False 2",
            "None 4.0 0.0",
            "cv True",
            "cvs True",
            "setKnot True",
            "setKnots True",
            "removeKnot True",
        ],
    );
}

#[test]
fn python_api_mfnnurbscurve() {
    aztek_init();
    curves();
}
