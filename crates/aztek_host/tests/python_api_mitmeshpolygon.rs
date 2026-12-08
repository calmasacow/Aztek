//! The Python API 1.0 mesh polygon iterator: colours, UV-space queries and the face's shape.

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

fn polygon_colours() {
    fresh();
    expect(
        r#"
cmds.polyPlane(n="pl", sx=1, sy=1, w=2, h=2)
cmds.polyColorSet("pl", create=True, colorSet="paint")
cmds.polyColorPerVertex("pl.vtx[*]", rgb=(0.25, 0.5, 0.75))
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
it = om.MItMeshPolygon(dp)
print(it.polygon().apiType() == om.MFn.kMeshPolygonComponent, it.polygon().apiType() == it.currentItem().apiType())
print(it.geomChanged() is it)
print(it.hasColor(), it.hasColor(0), it.hasColor(3))
print(it.numColors(), it.numColors("paint"), it.polygonVertexCount())
c = om.MColor(); print(it.getColor(c) is None, round(c.r, 4), round(c.g, 4), round(c.b, 4))
c2 = om.MColor(); print(it.getColor(c2, 2) is None, round(c2.b, 4))
colors = om.MColorArray(); print(it.getColors(colors) is None, colors.length(), round(colors[0].r, 4))
print(len(it.getColors("paint")))
idx = om.MScriptUtil(); idx.createFromInt(-1); ptr = idx.asIntPtr()
print(it.getColorIndex(0, ptr) is None, om.MScriptUtil.getInt(ptr))
indices = om.MIntArray(); print(it.getColorIndices(indices) is None, indices.length())
print(len(it.getColorIndices("paint")))
n = om.MScriptUtil(); n.createFromInt(-1); np = n.asIntPtr()
print(it.numColors(np) is None, om.MScriptUtil.getInt(np))
"#,
        &[
            "True True",
            "True",
            "True True True",
            "4 4 4",
            "True 0.25 0.5 0.75",
            "True 0.75",
            "True 4 0.25",
            "4",
            "True 0",
            "True 4",
            "4",
            "True 4",
        ],
    );
}

fn polygon_uvs() {
    fresh();
    expect(
        r#"
cmds.polyPlane(n="pl", sx=1, sy=1, w=2, h=2)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
it = om.MItMeshPolygon(dp)
names = []
print(it.getUVSetNames(names) is None, names)
print(len(it.getUVSetNames()), it.hasUVs())
area = om.MScriptUtil(); area.createFromDouble(-1); ap = area.asDoublePtr()
print(it.getUVArea(ap) is None, round(om.MScriptUtil.getDouble(ap), 4))
print(round(it.getUVArea(), 4), round(it.getUVArea("map1"), 4))
print(it.zeroUVArea(), it.zeroUVArea("map1"), it.isUVReversed())
center = it.center()
uv = om.MScriptUtil(); uv.createFromList([0.0, 0.0], 2); up = uv.asFloat2Ptr()
print(it.getUVAtPoint(center, up) is None, round(om.MScriptUtil.getFloatArrayItem(up, 0), 3), round(om.MScriptUtil.getFloatArrayItem(up, 1), 3))
p = om.MPoint()
uv2 = om.MScriptUtil(); uv2.createFromList([0.5, 0.5], 2); up2 = uv2.asFloat2Ptr()
print(it.getPointAtUV(p, up2) is None, round(p.x, 3), round(p.y, 3), round(p.z, 3))
n = om.MVector(); ta = om.MVector(); tb = om.MVector()
print(it.getAxisAtUV(n, ta, tb, up2) is None)
print(round(n.x, 3), round(n.y, 3), round(n.z, 3))
print(round(ta.x, 3), round(ta.y, 3), round(ta.z, 3), round(tb.x, 3), round(tb.y, 3), round(tb.z, 3))
print(round(abs(ta * n), 6), round(abs(tb * n), 6), round(abs(ta * tb), 6))
print(it.hasValidTriangulation(), it.isHoled(), it.isLamina(), it.isStarlike())
"#,
        &[
            "True ['map1']",
            "1 True",
            "True 1.0",
            "1.0 1.0",
            "False False False",
            "True 0.5 0.5",
            "True 0.0 0.0 0.0",
            "True",
            "0.0 1.0 0.0",
            "1.0 0.0 0.0 0.0 0.0 -1.0",
            "0.0 0.0 0.0",
            "True False False True",
        ],
    );
}

fn polygon_uv_writes() {
    fresh();
    expect(
        r#"
cmds.polyPlane(n="pl", sx=1, sy=1, w=2, h=2)
sel = om.MSelectionList(); sel.add("pl"); dp = om.MDagPath(); sel.getDagPath(0, dp); dp.extendToShape()
it = om.MItMeshPolygon(dp)
uv = om.MScriptUtil(); uv.createFromList([0.125, 0.375], 2); up = uv.asFloat2Ptr()
print(it.setUV(0, up) is it)
out = om.MScriptUtil(); out.createFromList([0.0, 0.0], 2); op = out.asFloat2Ptr()
print(it.getUV(0, op) is None, round(om.MScriptUtil.getFloatArrayItem(op, 0), 4), round(om.MScriptUtil.getFloatArrayItem(op, 1), 4))
us = om.MFloatArray([0.9, 0.8, 0.7, 0.6]); vs = om.MFloatArray([0.1, 0.2, 0.3, 0.4])
print(it.setUVs(us, vs) is it)
print(round(it.getUVArea(), 4), it.isUVReversed())
got = om.MFloatArray(); gv = om.MFloatArray(); it.getUVs(got, gv)
print([round(got[i], 2) for i in range(got.length())])
print([round(gv[i], 2) for i in range(gv.length())])
print(it.tangentIndex(0), it.tangentIndex(0) >= 0)
"#,
        &[
            "True",
            "True 0.125 0.375",
            "True",
            "0.0 False",
            "[0.9, 0.8, 0.7, 0.6]",
            "[0.1, 0.2, 0.3, 0.4]",
            "0 True",
        ],
    );
}

#[test]
fn mesh_polygon_python1() {
    polygon_colours();
    polygon_uvs();
    polygon_uv_writes();
}
