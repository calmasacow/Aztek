//! The Python API 1.0 curve attribute: indexed entries, interpolation, sampling, sorting and packing.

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
fn python_api_mcurveattribute() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
node = cmds.createNode("transform")
sel = om.MSelectionList(); sel.add(node)
obj = om.MObject(); sel.getDependNode(0, obj)
pos = om.MFloatArray()
for p in (0.0, 1.0, 2.0):
    pos.append(p)
val = om.MFloatArray()
for v in (10.0, 20.0, 15.0):
    val.append(v)
attr = om.MCurveAttribute.createCurve("curveA", "ca", obj, val, pos)
print(om.MFnAttribute(attr).name())
c = om.MCurveAttribute(obj, attr)
print(c.getNumEntries())
idx = om.MIntArray(); pp = om.MFloatArray(); vv = om.MFloatArray()
c.getEntries(idx, pp, vv)
print(list(idx), list(pp), list(vv))
c.addEntries(om.MFloatArray([3.0]), om.MFloatArray([30.0]))
print(c.getNumEntries(), c.hasIndex(3), c.hasIndex(9))
c.setValueAtIndex(99.0, 1); c.setPositionAtIndex(5.0, 3)
p = om.MScriptUtil(); vp = p.asFloatPtr()
c.getValueAtPosition(2.0, vp); print(round(om.MScriptUtil.getFloat(vp), 2))
qs = om.MFloatArray()
for q in (0.0, 0.5, 2.0, 5.0):
    qs.append(q)
out = om.MFloatArray(); c.getValuesAtPositions(qs, out); print(list(out))
samples = om.MFloatArray(); c.sampleValueCurve(3, samples); print(list(samples))
c.setPositionAtIndex(6.0, 0); c.sort(True)
c.getEntries(idx, pp, vv); print(list(pp))
c.deleteEntries(om.MIntArray([1])); c.pack()
c.getEntries(idx, pp, vv); print(list(idx), list(pp))
c.setCurve(om.MFloatArray([1.0, 2.0]), om.MFloatArray([0.0, 1.0]))
print(c.getNumEntries())
copy = om.MCurveAttribute(c); print(copy.getNumEntries())
loose = om.MCurveAttribute.createCurveAttr("curveB", "cb")
print(loose.apiType() == om.MFn.kAttribute, om.MFnAttribute(loose).shortName())
"#,
        &[
            "curveA",
            "3",
            "[0, 1, 2] [0.0, 1.0, 2.0] [10.0, 20.0, 15.0]",
            "4 True False",
            "15.0",
            "[10.0, 54.5, 15.0, 30.0]",
            "[10.0, 17.5, 30.0]",
            "[1.0, 2.0, 5.0, 6.0]",
            "[0, 1, 2] [1.0, 5.0, 6.0]",
            "2",
            "2",
            "True cb",
        ],
    );
}
