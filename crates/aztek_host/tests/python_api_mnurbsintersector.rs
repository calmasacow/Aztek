//! maya.OpenMaya.MNurbsIntersector: closest points and ray hits on a NURBS surface, including a transformed one.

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
fn python_api_mnurbsintersector() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()\ncmds.nurbsPlane(n='plane', u=3, v=3, lr=1, w=4)", &[]);
    expect(
        r#"
sel = om.MSelectionList(); sel.add('plane')
dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
shape = dp.node()
surface = om.MFnNurbsSurface(dp)
domu = surface.knotDomainInU()
domv = surface.knotDomainInV()
print(om.MNurbsIntersector.className())
it = om.MNurbsIntersector()
print(it.isCreated())
print(it.create(shape) is None, it.isCreated())
np = om.MPointOnNurbs()
print(it.getClosestPoint(om.MPoint(0.5, 0.5, 0.5), np) is None)
print([round(x, 3) for x in np.point], domu[0] <= np.u <= domu[1], domv[0] <= np.v <= domv[1], round(abs(np.normal.x), 3))
try:
    it.getClosestPoint(om.MPoint(0.5, 0.5, 0.5), np, 0.1)
    print("far accepted")
except RuntimeError as e:
    print("far refused", "maximum distance" in str(e))
us = om.MDoubleArray(); vs = om.MDoubleArray(); pts = om.MPointArray()
print(it.getIntersects(om.MPoint(5, 0.5, 0.5), om.MVector(-1, 0, 0), us, vs, pts, 0.001) is None)
print(len(us), len(vs), len(pts), len(us) == len(vs) == len(pts))
print([round(x, 3) for x in pts[0]], round(us[0], 3), round(vs[0], 3))
u = om.MScriptUtil(); u.createFromDouble(-1.0)
v = om.MScriptUtil(); v.createFromDouble(-1.0)
hit = om.MPoint()
print(it.getIntersect(om.MPoint(5, 0.5, 0.5), om.MVector(-1, 0, 0), u.asDoublePtr(), v.asDoublePtr(), hit, 0.001) is None)
print([round(x, 3) for x in hit], domu[0] <= om.MScriptUtil.getDouble(u.asDoublePtr()) <= domu[1], domv[0] <= om.MScriptUtil.getDouble(v.asDoublePtr()) <= domv[1])
print([round(x, 3) for x in hit] == [round(x, 3) for x in pts[0]])
us2 = om.MDoubleArray(); vs2 = om.MDoubleArray(); pts2 = om.MPointArray()
print(it.getIntersects(om.MPoint(5, 0.5, 0.5), om.MVector(1, 0, 0), us2, vs2, pts2, 0.001) is None, len(pts2) == 0)
try:
    it.getIntersect(om.MPoint(5, 0.5, 0.5), om.MVector(1, 0, 0), u.asDoublePtr(), v.asDoublePtr(), hit, 0.001)
    print("miss accepted")
except RuntimeError as e:
    print("miss refused", "does not hit" in str(e))
m = om.MMatrix()
m.setElement(3, 1, 5.0)
it2 = om.MNurbsIntersector()
print(it2.create(shape, m) is None, it2.isCreated())
np2 = om.MPointOnNurbs()
it2.getClosestPoint(om.MPoint(0.5, 9, 0.5), np2)
print([round(x, 3) for x in np2.point])
try:
    it2.create(om.MObject())
    print("bad accepted")
except RuntimeError as e:
    print("bad refused", "not a NURBS surface" in str(e))
print(om.MNurbsIntersector().isCreated())
"#,
        &[
            "MNurbsIntersector",
            "False",
            "True True",
            "True",
            "[-0.0, 0.5, 0.5, 1.0] True True 1.0",
            "far refused True",
            "True",
            "1 1 1 True",
            "[0.0, 0.5, 0.5, 1.0] 1.125 1.125",
            "True",
            "[0.0, 0.5, 0.5, 1.0] True True",
            "True",
            "True True",
            "miss refused True",
            "True True",
            "[-0.0, 7.0, 0.5, 1.0]",
            "bad refused True",
            "False",
        ],
    );
}
