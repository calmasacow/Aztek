//! The Python API 1.0 numeric data: its type, the typed two/three/four-value writers and their readers.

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
fn python_api_mfnnumericdata() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
for kind in (om.MFnNumericData.kBoolean, om.MFnNumericData.kShort, om.MFnNumericData.k2Short,
             om.MFnNumericData.k3Int, om.MFnNumericData.kFloat, om.MFnNumericData.k2Float,
             om.MFnNumericData.k3Double, om.MFnNumericData.k4Double, om.MFnNumericData.kAddr):
    d = om.MFnNumericData(); d.create(kind); print(d.numericType() == kind, d.numericType())
d = om.MFnNumericData(); d.create(om.MFnNumericData.k2Double)
d.setData2Double(1.25, -2.5)
a = om.MScriptUtil(); pa = a.asDoublePtr()
b = om.MScriptUtil(); pb = b.asDoublePtr()
print(d.getData2Double(pa, pb).statusCode(), round(om.MScriptUtil.getDouble(pa), 3), round(om.MScriptUtil.getDouble(pb), 3))
print(d.getData())
d2 = om.MFnNumericData(); d2.create(om.MFnNumericData.k2Short)
d2.setData2Short(3, 7)
s1 = om.MScriptUtil(); ps1 = s1.asShortPtr(); s2 = om.MScriptUtil(); ps2 = s2.asShortPtr()
d2.getData2Short(ps1, ps2)
print(om.MScriptUtil.getShort(ps1), om.MScriptUtil.getShort(ps2), d2.numericType() == om.MFnNumericData.k2Short)
d3 = om.MFnNumericData(); d3.create(om.MFnNumericData.k3Float)
d3.setData3Float(0.5, 1.5, 2.5)
f1 = om.MScriptUtil(); pf1 = f1.asFloatPtr(); f2 = om.MScriptUtil(); pf2 = f2.asFloatPtr(); f3 = om.MScriptUtil(); pf3 = f3.asFloatPtr()
d3.getData3Float(pf1, pf2, pf3)
print(round(om.MScriptUtil.getFloat(pf1), 2), round(om.MScriptUtil.getFloat(pf2), 2), round(om.MScriptUtil.getFloat(pf3), 2))
d3.setData3Int(1, 2, 3)
i1 = om.MScriptUtil(); pi1 = i1.asIntPtr(); i2 = om.MScriptUtil(); pi2 = i2.asIntPtr(); i3 = om.MScriptUtil(); pi3 = i3.asIntPtr()
d3.getData3Int(pi1, pi2, pi3)
print(om.MScriptUtil.getInt(pi1), om.MScriptUtil.getInt(pi2), om.MScriptUtil.getInt(pi3))
d4 = om.MFnNumericData(); d4.create(om.MFnNumericData.k4Double)
d4.setData4Double(4.0, 5.0, 6.0, 7.0)
q1 = om.MScriptUtil(); pq1 = q1.asDoublePtr(); q2 = om.MScriptUtil(); pq2 = q2.asDoublePtr()
q3 = om.MScriptUtil(); pq3 = q3.asDoublePtr(); q4 = om.MScriptUtil(); pq4 = q4.asDoublePtr()
d4.getData4Double(pq1, pq2, pq3, pq4)
print(om.MScriptUtil.getDouble(pq1), om.MScriptUtil.getDouble(pq2), om.MScriptUtil.getDouble(pq3), om.MScriptUtil.getDouble(pq4))
d5 = om.MFnNumericData(); d5.create(om.MFnNumericData.k3Int)
d5.setData3Short(8, 9, 10)
u1 = om.MScriptUtil(); pu1 = u1.asShortPtr(); u2 = om.MScriptUtil(); pu2 = u2.asShortPtr(); u3 = om.MScriptUtil(); pu3 = u3.asShortPtr()
d5.getData3Short(pu1, pu2, pu3)
print(om.MScriptUtil.getShort(pu1), om.MScriptUtil.getShort(pu2), om.MScriptUtil.getShort(pu3))
d6 = om.MFnNumericData(); d6.create(om.MFnNumericData.k2Int)
d6.setData2Int(-4, 4)
v1 = om.MScriptUtil(); pv1 = v1.asIntPtr(); v2 = om.MScriptUtil(); pv2 = v2.asIntPtr()
d6.getData2Int(pv1, pv2)
print(om.MScriptUtil.getInt(pv1), om.MScriptUtil.getInt(pv2))
"#,
        &[
            "True 1",
            "True 4",
            "True 5",
            "True 9",
            "True 11",
            "True 12",
            "True 16",
            "True 17",
            "True 18",
            "0 1.25 -2.5",
            "[1.25, -2.5]",
            "3 7 True",
            "0.5 1.5 2.5",
            "1 2 3",
            "4.0 5.0 6.0 7.0",
            "8 9 10",
            "-4 4",
        ],
    );
}
