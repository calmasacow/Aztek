//! maya.OpenMayaMPx.MPxGeometryIterator: the component cursor, its point defaults and its opaque user geometry.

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
fn python_api_mpxgeometryiterator() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
comp = om.MFnSingleIndexedComponent().create(om.MFn.kMeshVertComponent)
comps = om.MObjectArray()
comps.append(comp)
comps.append(om.MObject())
it = mpx.MPxGeometryIterator("geometry", comps)
print(it.iteratorCount(), it.currentPoint(), it.maxPoints(), it.isDone(), it.hasPoints(), it.hasNormals())
print(it.index(), it.indexUnsimplified(), it.geometry())
p = it.point()
print(round(p.x, 1), round(p.y, 1), round(p.z, 1))
out = om.MObject()
it.component(out)
print(out.hasFn(om.MFn.kMeshVertComponent))
inp = om.MPoint(1.0, 2.0, 3.0)
print(it.setPointGetNext(inp), it.currentPoint())
print(it.next().statusCode(), it.currentPoint(), it.isDone())
it.reset()
print(it.currentPoint(), it.isDone())
it.setMaxPoints(3)
print(it.maxPoints(), it.iteratorCount(), it.isDone())
it.setCurrentPoint(3)
print(it.currentPoint(), it.isDone())
it.setObject(None)
print(mpx.MPxGeometryIterator.className())
one = mpx.MPxGeometryIterator(None, comp)
print(one.iteratorCount(), one.isDone(), one.geometry() is None)
"#,
        &[
            "2 0 2 False True False",
            "0 0 geometry",
            "0.0 0.0 0.0",
            "True",
            "0 1",
            "0 2 True",
            "0 False",
            "3 3 False",
            "3 True",
            "MPxGeometryIterator",
            "1 False True",
        ],
    );
}
