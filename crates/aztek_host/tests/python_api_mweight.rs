//! maya.OpenMaya.MWeight: the influence and seam numbers a component keeps per element.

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
fn python_api_mweight() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
w = om.MWeight()
print(om.MWeight.className(), w.influence(), w.seam())
w.setInfluence(0.25)
w.setSeam(0.75)
print(round(w.influence(), 4), round(w.seam(), 4))
copy = om.MWeight(w)
print(round(copy.influence(), 4), round(copy.seam(), 4))
w.setInfluence(1.0)
print(round(w.influence(), 4), round(copy.influence(), 4))
pair = om.MWeight(0.5, 0.125)
print(round(pair.influence(), 4), round(pair.seam(), 4))
print(w == om.MWeight(1.0, 0.75), w != pair)
fn = om.MFnSingleIndexedComponent()
fn.create(om.MFn.kMeshVertComponent)
fn.addElement(0)
fn.addElement(1)
stored = om.MWeight(0.4, 0.1)
fn.setWeight(0, stored)
got = fn.weight(0)
print(type(got).__name__, round(got.influence(), 4), round(got.seam(), 4), fn.hasWeights())
print(fn.setWeights(om.MWeight(0.2, 0.05)) is None, round(fn.weight(1).influence(), 4))
"#,
        &[
            "MWeight 0.0 0.0",
            "0.25 0.75",
            "0.25 0.75",
            "1.0 0.25",
            "0.5 0.125",
            "True True",
            "MWeight 0.4 0.1 True",
            "True 0.2",
        ],
    );
}
