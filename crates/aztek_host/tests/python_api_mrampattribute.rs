//! maya.OpenMaya.MRampAttribute: the entry count and the sampled value and colour ramps.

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

fn samples() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
fn = om.MFnVolumeLight()
obj = fn.create()
r = fn.penumbraRamp()
print(r.isCurveRamp(), r.getNumEntries())
r.setRamp(om.MFloatArray([2.0, 10.0]), om.MFloatArray([0.0, 1.0]), om.MIntArray([1, 1]))
print(r.getNumEntries(), r.numEntries())

out = om.MFloatArray()
print(r.sampleValueRamp(3, out) is None, [round(out[i], 2) for i in range(out.length())])
out5 = om.MFloatArray()
print(r.sampleValueRamp(5, out5) is None, [round(out5[i], 2) for i in range(out5.length())])
try:
    r.sampleValueRamp(1, om.MFloatArray())
except RuntimeError as e:
    print(type(e).__name__, "parameter" in str(e))

c = fn.colorRamp()
print(c.isColorRamp(), c.getNumEntries())
values = om.MColorArray(); values.append(om.MColor(0, 0, 0)); values.append(om.MColor(1, 1, 1))
c.setRamp(values, om.MFloatArray([0.0, 1.0]), om.MIntArray([2, 2]))
print(c.getNumEntries())
cols = om.MColorArray()
print(c.sampleColorRamp(3, cols) is None, [(round(cols[i].r, 2), round(cols[i].g, 2), round(cols[i].b, 2)) for i in range(cols.length())])
cols2 = om.MColorArray()
print(c.sampleColorRamp(2, cols2) is None, [round(cols2[i].r, 2) for i in range(cols2.length())])
print(list(r.getEntries()[0]))
"#,
        &[
            "True 1",
            "2 2",
            "True [2.0, 6.0, 10.0]",
            "True [2.0, 4.0, 6.0, 8.0, 10.0]",
            "RuntimeError True",
            "True 1",
            "2",
            "True [(0.0, 0.0, 0.0), (0.5, 0.5, 0.5), (1.0, 1.0, 1.0)]",
            "True [0.0, 1.0]",
            "[0, 1]",
        ],
    );
}

#[test]
fn ramp_samples() {
    samples();
}
