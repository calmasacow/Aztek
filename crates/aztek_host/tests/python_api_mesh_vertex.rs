//! The Python API 1.0 mesh vertex iterator: the members that read and write a vertex's colours, UVs and neighbours.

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

fn mesh_vertex_members() {
    fresh();
    expect(
        r#"
cmds.polyPlane(n="pl", sx=1, sy=1)
cmds.polyColorSet("pl", create=True, colorSet="paint")
cmds.polyColorPerVertex("pl.vtx[*]", rgb=(0.25, 0.5, 0.75))
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
it = om.MItMeshVertex(dp)
print(it.count(), it.index(), it.geomChanged() is it)
print(it.vertex() == it.currentItem(), it.vertex().apiType() == om.MFn.kMeshVertComponent)
faces = it.numConnectedFaces()
ni = it.getNormalIndices()
print(len(ni), len(ni) == faces, min(ni) >= 0)
print(it.hasColor(), it.hasColor(0))
colors = it.getColors()
ci = it.getColorIndices()
print(len(colors), len(ci), len(ci) == faces, round(colors[0].r, 4), round(colors[0].g, 4), round(colors[0].b, 4))
print(min(ci) >= 0, ci[0] == ci[0])
ui = it.getUVIndices()
print(len(ui) == faces, min(ui) >= 0)
e = it.getConnectedEdges()[0]
other = it.getOppositeVertex(e)
print(other != it.index(), other in list(it.getConnectedVertices()))
u = om.MScriptUtil(); u.createFromInt(-1); ip = u.asIntPtr()
it.getOppositeVertex(ip, e)
print(om.MScriptUtil.getInt(ip) == other)
ni2 = om.MIntArray(); print(it.getNormalIndices(ni2) is None, list(ni2) == list(ni))
ca = om.MColorArray(); print(it.getColors(ca) is None, len(ca) == len(colors), round(ca[0].b, 4))
ci2 = om.MIntArray(); print(it.getColorIndices(ci2, "paint") is None, list(ci2) == list(ci))
ui2 = om.MIntArray(); print(it.getUVIndices(ui2) is None, list(ui2) == list(ui))
it.setUV((0.125, 0.375))
print([round(x, 4) for x in it.getUV()] == [0.125, 0.375])
iv = om.MIntArray([0]); uu = om.MFloatArray([0.5]); vv = om.MFloatArray([0.75])
it.setUVs(uu, vv, iv)
print([round(x, 4) for x in it.getUV()] == [0.5, 0.75], it.getUVIndices()[0] >= 0)
cmds.polyCube(n="plain")
sel2 = om.MSelectionList(); sel2.add("plain"); dp2 = om.MDagPath(); sel2.getDagPath(0, dp2); dp2.extendToShape()
plain = om.MItMeshVertex(dp2)
print(plain.hasColor(), len(plain.getColors()), len(plain.getColorIndices()))
"#,
        &[
            "4 0 True",
            "True True",
            "1 True True",
            "True True",
            "1 1 True 0.25 0.5 0.75",
            "True True",
            "True True",
            "True True",
            "True",
            "True True",
            "True True 0.75",
            "True True",
            "True True",
            "True",
            "True True",
            "False 0 0",
        ],
    );
}

#[test]
fn python_api_mesh_vertex() {
    aztek_init();
    mesh_vertex_members();
}
