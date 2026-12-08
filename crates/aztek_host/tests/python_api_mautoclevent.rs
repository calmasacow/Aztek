//! maya.OpenMaya.MAutoCLEvent: an OpenCL event handle's ownership calls. The host has no OpenCL device, so the handle
//! is owned by the Python object and nothing is retained or released.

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
fn python_api_mautoclevent() {
    aztek_init();
    expect("import maya.OpenMaya as om\nimport maya.cmds as cmds\ncmds.newScene()", &[]);
    expect(
        r#"
print(om.MAutoCLEvent.className())
ev = om.MAutoCLEvent()
print(ev.isNull(), ev.get(), bool(ev))
ev.attach(42)
print(ev.get(), ev.isNull(), bool(ev))
print(om.MScriptUtil.getInt(ev.getReadOnlyRef()))
print(om.MScriptUtil.getInt(ev.getReferenceForAssignment()))
same = om.MAutoCLEvent(42)
copy = om.MAutoCLEvent(ev)
print(ev == same, ev == 42, same == ev, ev != same)
print(copy.get(), copy == ev)
low = om.MAutoCLEvent(7)
print(low < ev, ev < low)
print(ev.detach(), ev.isNull(), ev.get())
ev.reset()
print(ev.isNull(), ev.get(), bool(ev))
ev.attach(5)
low.attach(2)
print(ev.swap(low) is None, ev.get(), low.get())
print(ev == om.MAutoCLEvent(), ev != om.MAutoCLEvent())
"#,
        &[
            "MAutoCLEvent",
            "True 0 False",
            "42 False True",
            "42",
            "42",
            "True True True False",
            "42 True",
            "True False",
            "42 True 0",
            "True 0 False",
            "True 2 5",
            "False True",
        ],
    );
}
