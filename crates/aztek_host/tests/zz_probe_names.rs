use std::ffi::{CStr, CString};
use aztek_host::*;

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: serde_json::Value = serde_json::from_str(&s).unwrap();
    v.as_array().unwrap().iter().map(|l| (l["kind"].as_i64().unwrap(), l["text"].as_str().unwrap().to_string())).collect()
}

#[test]
fn probe_names() {
    aztek_init();
    let c = CString::new(r#"
import maya.OpenMaya as om
for c in (om.MDataHandle, om.MTesselationParams, om.MDagPath, om.MFnNurbsCurve):
    print(c.__name__ + ":" + ",".join(sorted(n for n in dir(c) if not n.startswith("__"))))
"#).unwrap();
    aztek_python(c.as_ptr());
    for (k, t) in log() { println!("{k}: {t}"); }
}
