//! maya.OpenMaya.MStreamUtils: text and binary writes, reads into out arguments, and the two standard streams.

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
fn python_api_mstreamutils() {
    aztek_init();
    expect(
        r#"
import io
import sys
import maya.OpenMaya as om
s = io.StringIO()
print(om.MStreamUtils.writeChar(s, "a").statusCode(), om.MStreamUtils.writeCharBuffer(s, "bc").statusCode())
print(om.MStreamUtils.writeInt(s, -42).statusCode(), om.MStreamUtils.writeFloat(s, 1.5).statusCode(), om.MStreamUtils.writeDouble(s, 2.25).statusCode())
print(s.getvalue())
b = io.BytesIO()
om.MStreamUtils.writeInt(b, 7, True)
om.MStreamUtils.writeChar(b, 65, True)
om.MStreamUtils.writeDouble(b, 0.5, True)
print(b.getvalue().hex())
u = om.MScriptUtil(); p = u.asUintPtr()
print(om.MStreamUtils.readInt(io.BytesIO(b"1234"), p).statusCode(), om.MScriptUtil.getInt(p))
f = om.MScriptUtil().asFloatPtr()
print(om.MStreamUtils.readFloat(io.StringIO(" 2.5 "), f).statusCode(), om.MScriptUtil.getFloat(f))
d = om.MScriptUtil().asDoublePtr()
print(om.MStreamUtils.readDouble(io.BytesIO(bytes.fromhex("000000000000e03f")), d, True).statusCode(), om.MScriptUtil.getDouble(d))
q = om.MScriptUtil(); c = q.asCharPtr()
print(om.MStreamUtils.readChar(io.StringIO("Z"), c).statusCode(), om.MScriptUtil.getChar(c))
buf = [0, 0, 0, 0]
print(om.MStreamUtils.readCharBuffer(io.BytesIO(b"wxyz"), buf, 4, True).statusCode(), buf)
print(repr(om.MStreamUtils.readCharBuffer(io.StringIO("hi"), None, 2)))
print(om.MStreamUtils.stdOutStream() is sys.stdout, om.MStreamUtils.stdErrorStream() is sys.stderr)
print(om.MStreamUtils.readChar(io.StringIO(""), q.asCharPtr()).statusCode())
"#,
        &[
            "0 0",
            "0 0 0",
            "abc-421.52.25",
            "0700000041000000000000e03f",
            "0 1234",
            "0 2.5",
            "0 0.5",
            "0 90",
            "0 [119, 120, 121, 122]",
            "'hi'",
            "True True",
            "1",
        ],
    );
}
