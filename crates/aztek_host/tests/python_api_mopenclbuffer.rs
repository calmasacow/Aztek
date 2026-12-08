//! maya.OpenMaya.MOpenCLBuffer: the empty buffer, its error code, the null handle and the move form.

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
fn python_api_mopenclbuffer() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
b = om.MOpenCLBuffer()
print(b.buffer().isNull(), b.bufferReadyEvent() is None, b.ensureBufferSize(16))
err = om.MScriptUtil().asIntPtr()
b2 = om.MOpenCLBuffer(None, 1, 32, None, err)
print(om.MScriptUtil.getInt(err), b2.ensureBufferSize(32))
print(b2.uploadDataToGPU(None, 1, 0, 4, b"data", 0, None))
b2.reset()
print(b2.buffer().isNull())
c = om.MOpenCLBuffer(None, 2)
print(c.buffer().isNull())
moved = om.MOpenCLBuffer(c)
print(moved.buffer().isNull(), moved.bufferReadyEvent() is None)
"#,
        &["True True -1", "-1 -1", "-1", "True", "True", "True True"],
    );
}
