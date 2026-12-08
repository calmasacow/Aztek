//! maya.OpenMaya.MOpenCLInfo: the empty context and kernel forms, the error check and the message helper.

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
fn python_api_mopenclinfo() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
print(om.MOpenCLInfo.getOpenCLContext(), om.MOpenCLInfo.getMayaDefaultOpenCLCommandQueue(), om.MOpenCLInfo.createOpenCLCommandQueue(), om.MOpenCLInfo.getOpenCLDeviceId())
print(om.MOpenCLInfo.getOpenCLKernel("/tmp/k.cl", "add") is None, om.MOpenCLInfo.getOpenCLKernelFromString("src", "program", "k") is None)
print(om.MOpenCLInfo.releaseOpenCLKernel(None), om.MOpenCLInfo.supportsDoublePrecision())
msgs = om.MStringArray()
om.MOpenCLInfo.appendMessage(msgs, "value %d of %s", 3, "four")
om.MOpenCLInfo.appendMessage(msgs, "plain")
print(msgs.length(), list(msgs))
om.MOpenCLInfo.checkCLErrorStatus(0)
print("success accepted")
try:
    om.MOpenCLInfo.checkCLErrorStatus(-5)
    print("no raise")
except RuntimeError as e:
    print("raised", "OpenCL error -5" in str(e))
"#,
        &[
            "None None None None",
            "True True",
            "False False",
            "2 ['value 3 of four', 'plain']",
            "success accepted",
            "raised True",
        ],
    );
}
