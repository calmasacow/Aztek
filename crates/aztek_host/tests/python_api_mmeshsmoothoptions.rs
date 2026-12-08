//! The Python API 1.0 mesh smooth options: every switch, its bounds and its interaction with the mesh function set.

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
fn python_api_mmeshsmoothoptions() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
print(om.MMeshSmoothOptions.className())
o = om.MMeshSmoothOptions()
print(o.divisions(), o.smoothness(), o.smoothUVs(), o.propEdgeHardness())
print(o.keepBorderEdge(), o.keepHardEdge(), o.boundaryRule())
print(o.openSubdivVertexBoundary(), o.openSubdivFaceVaryingBoundary(), o.openSubdivSmoothTriangles(), o.openSubdivCreaseMethod())
print(o.subdivisionType())
o.setDivisions(3); o.setSmoothness(0.4); o.setSmoothUVs(False); o.setPropEdgeHardness(True)
o.setKeepBorderEdge(True); o.setKeepHardEdge(True); o.setBoundaryRule(o.kCreaseEdge)
o.setOpenSubdivVertexBoundary(o.kSharpEdges); o.setOpenSubdivFaceVaryingBoundary(o.kAlwaysSharp)
o.setOpenSubdivSmoothTriangles(True); o.setOpenSubdivCreaseMethod(o.kChaikin)
o.setSubdivisionType(o.kOpenSubdivCatmullClarkAdaptive)
print(o.divisions(), o.smoothness(), o.smoothUVs(), o.propEdgeHardness())
print(o.keepBorderEdge(), o.keepHardEdge(), o.boundaryRule())
print(o.openSubdivVertexBoundary(), o.openSubdivFaceVaryingBoundary(), o.openSubdivSmoothTriangles(), o.openSubdivCreaseMethod())
print(o.subdivisionType())
o.setDivisions(0); o.setDivisions(11); o.setSmoothness(-0.1); o.setSmoothness(1.1)
o.setBoundaryRule(99); o.setOpenSubdivVertexBoundary(99); o.setOpenSubdivCreaseMethod(99); o.setSubdivisionType(99)
print(o.divisions(), o.smoothness(), o.boundaryRule(), o.openSubdivVertexBoundary(), o.openSubdivCreaseMethod(), o.subdivisionType())
print(om.MMeshSmoothOptions.kInvalidSubdivision, om.MMeshSmoothOptions.kCatmullClark, om.MMeshSmoothOptions.kOpenSubdivCatmullClarkUniform)
print(om.MMeshSmoothOptions.kInvalid, om.MMeshSmoothOptions.kLegacy, om.MMeshSmoothOptions.kCreaseAll, om.MMeshSmoothOptions.kCreaseEdge, om.MMeshSmoothOptions.kLast)
print(om.MMeshSmoothOptions.kInvalidBoundary, om.MMeshSmoothOptions.kNone, om.MMeshSmoothOptions.kSharpEdgesAndCorners, om.MMeshSmoothOptions.kSharpEdges, om.MMeshSmoothOptions.kAlwaysSharp)
print(om.MMeshSmoothOptions.kInvalidCreaseMethod, om.MMeshSmoothOptions.kNormal, om.MMeshSmoothOptions.kChaikin)
mesh = om.MFnMesh()
made = mesh.create([(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)], [4], [0, 1, 2, 3])
mesh.getSmoothMeshDisplayOptions(o); print(o.divisions())
mesh.setSmoothMeshDisplayOptions(o)
got = mesh.getSmoothMeshDisplayOptions()
print(got.divisions(), got.openSubdivCreaseMethod())
"#,
        &[
            "MMeshSmoothOptions",
            "1 0.0 True False",
            "False False 0",
            "1 1 False 0",
            "0",
            "3 0.4 False True",
            "True True 2",
            "2 3 True 1",
            "3",
            "3 0.4 2 2 1 3",
            "-1 0 2",
            "-1 0 1 2 3",
            "-1 0 1 2 3",
            "-1 0 1",
            "3",
            "3 1",
        ],
    );
}
