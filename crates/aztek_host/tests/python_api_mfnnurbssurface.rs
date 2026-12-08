//! The Python API 1.0 NURBS surface function set: its knots, components, UV tables, trim queries and copies.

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

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn surface_members() {
    fresh();
    expect(
        r#"
cmds.nurbsPlane(n="surf", w=4, lr=2, d=2, u=4, v=4)
sel = om.MSelectionList(); sel.add("surf"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
fn = om.MFnNurbsSurface(dp)
print(fn.numCVsInU(), fn.numCVsInV(), fn.numSpansInU(), fn.numSpansInV())
print(fn.hasHistoryOnCreate(), fn.isBezier(), fn.isUniform())
print(fn.numNonZeroSpansInU(), fn.numNonZeroSpansInV())
print(fn.isKnotU(0.25), fn.isKnotU(0.1), fn.isKnotV(0.5), fn.isKnotV(1.0))
print(fn.isFoldedOnBispan(), fn.isPointInTrimmedRegion(0.5, 0.5))
print(fn.numRegions(), fn.numBoundaries(0), fn.numEdges(0, 0), fn.boundaryType(0, 0) == om.MFnNurbsSurface.kInvalidBoundary, fn.isFlipNorm(0))
print(fn.numUVs())
su = om.MScriptUtil(); eu = om.MScriptUtil(); sv = om.MScriptUtil(); ev = om.MScriptUtil()
su.createFromDouble(0); eu.createFromDouble(0); sv.createFromDouble(0); ev.createFromDouble(0)
fn.getKnotDomain(su.asDoublePtr(), eu.asDoublePtr(), sv.asDoublePtr(), ev.asDoublePtr())
print(om.MScriptUtil.getDouble(su.asDoublePtr()), om.MScriptUtil.getDouble(eu.asDoublePtr()), om.MScriptUtil.getDouble(sv.asDoublePtr()), om.MScriptUtil.getDouble(ev.asDoublePtr()))
ku = om.MDoubleArray(); kv = om.MDoubleArray(); fn.getKnotsInU(ku, om.MStatus()); fn.getKnotsInV(kv)
print(list(ku), list(kv))
a = om.MVector(); b = om.MVector()
print(fn.getTangents(1.0, 1.0, a, b) is None, round(a.z, 3), round(b.y, 3))
print(fn.cv(0, 0).apiType() == om.MFn.kSurfaceCVComponent, fn.cvsInU(0, 1, 0).apiType() == om.MFn.kSurfaceCVComponent, fn.cvsInV(0, 1, 0).apiType() == om.MFn.kSurfaceCVComponent)
print(fn.getDataObject().apiType() == om.MFn.kNurbsSurface)
u = om.MFloatArray([0.0, 1.0, 0.0]); v = om.MFloatArray([0.0, 0.0, 1.0])
print(fn.setUVs(u, v) is None, fn.numUVs())
uu = om.MFloatArray(); vv = om.MFloatArray(); fn.getUVs(uu, vv)
print(list(uu), list(vv))
print(fn.setUV(4, 0.25, 0.75) is None)
up = om.MScriptUtil(); vp = om.MScriptUtil(); up.createFromDouble(0); vp.createFromDouble(0)
fn.getUV(4, up.asFloatPtr(), vp.asFloatPtr())
print(om.MScriptUtil.getFloat(up.asFloatPtr()), om.MScriptUtil.getFloat(vp.asFloatPtr()))
print(fn.assignUV(0, 0, 4) is None)
print(fn.assignUVs(om.MIntArray([4]), om.MIntArray([0, 1, 2, 3])) is None)
cnt = om.MIntArray(); ids = om.MIntArray(); fn.getAssignedUVs(cnt, ids)
print(list(cnt)[:2], list(ids)[:4])
pu = om.MScriptUtil(); pv = om.MScriptUtil(); pu.createFromDouble(0); pv.createFromDouble(0)
fn.getPatchUV(0, 0, pu.asFloatPtr(), pv.asFloatPtr())
print(round(om.MScriptUtil.getFloat(pu.asFloatPtr()), 4), round(om.MScriptUtil.getFloat(pv.asFloatPtr()), 4))
pid = om.MScriptUtil(); pid.createFromInt(-1); fn.getPatchUVid(0, 0, pid.asIntPtr())
print(om.MScriptUtil.getInt(pid.asIntPtr()))
pu2 = om.MFloatArray(); pv2 = om.MFloatArray(); fn.getPatchUVs(0, pu2, pv2)
print(list(pu2), list(pv2))
print(fn.clearUVs() is None, fn.numUVs())
print(fn.updateSurface() is None)
copy = fn.copy(dp.node())
print(copy != dp.node(), copy.hasFn(om.MFn.kNurbsSurface))
shaders = om.MObjectArray(); indices = om.MIntArray()
print(fn.getConnectedShaders(0, shaders, indices) is None, len(shaders), len(indices))
tr = om.MDoubleArray(); fn.getTrimBoundaries(tr, 0)
print(len(tr))
print(fn.intersect(om.MPoint(0, 0, 5), om.MVector(0, 0, -1), om.MScriptUtil().asDoublePtr(), om.MScriptUtil().asDoublePtr(), om.MPoint()))
mesh = fn.tesselate()
print(mesh.hasFn(om.MFn.kMesh))
cmds.circle(n="ring", r=1)
csel = om.MSelectionList(); csel.add("ring"); cdp = om.MDagPath(); csel.getDagPath(0, cdp)
print(fn.projectCurve(cdp) is None)
print(len([n for n in ["assignUV", "assignUVs", "boundaryType", "clearUVs", "copy", "cv", "cvsInU", "cvsInV", "edge", "getAssignedUVs", "getConnectedShaders", "getDataObject", "getKnotDomain", "getKnotsInU", "getKnotsInV", "getPatchUV", "getPatchUVid", "getPatchUVs", "getTangents", "getTrimBoundaries", "getUV", "getUVs", "hasHistoryOnCreate", "intersect", "isBezier", "isFlipNorm", "isFoldedOnBispan", "isKnotU", "isKnotV", "isPointInTrimmedRegion", "isUniform", "numBoundaries", "numEdges", "numNonZeroSpansInU", "numNonZeroSpansInV", "numRegions", "numUVs", "projectCurve", "removeKnotInU", "removeKnotInV", "removeOneKnotInU", "removeOneKnotInV", "setCV", "setCVs", "setKnotInU", "setKnotInV", "setKnotsInU", "setKnotsInV", "setUV", "setUVs", "tesselate", "trim", "trimWithBoundaries", "updateSurface"] if hasattr(fn, n)]))
for call in ["fn.setCV(0, 0, om.MPoint())", "fn.setCVs(om.MPointArray())", "fn.setKnotInU(0, 0.5)", "fn.removeKnotInU(0.5)", "fn.setKnotsInU(om.MDoubleArray(), 0, 1)", "fn.trim(om.MDoubleArray(), om.MDoubleArray())", "fn.trimWithBoundaries([])"]:
    try:
        eval(call)
        print("no failure")
    except RuntimeError as e:
        print(str(e).startswith("(kNotImplemented)"))
"#,
        &[
            "6 6 4 4",
            "True False True",
            "4 4",
            "False False False True",
            "False False",
            "1 0 0 True False",
            "0",
            "0.0 4.0 0.0 4.0",
            "[0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0] [0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.0]",
            "True 0.0 0.0",
            "True True True",
            "True",
            "True 3",
            "[0.0, 1.0, 0.0] [0.0, 0.0, 1.0]",
            "True",
            "0.25 0.75",
            "True",
            "True",
            "[4, 4] [0, 1, 2, 3]",
            "0.0 0.0",
            "0",
            "[0.0, 1.0, 0.0, 0.0] [0.0, 0.0, 1.0, 0.0]",
            "True 0",
            "True",
            "True True",
            "True 1 1",
            "0",
            "False",
            "True",
            "True",
            "54",
            "True",
            "True",
            "True",
            "True",
            "True",
            "True",
            "True",
        ],
    );
}

#[test]
fn python_api_mfnnurbssurface() {
    aztek_init();
    surface_members();
}
