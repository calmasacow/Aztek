//! The Python API 1.0 matrix data: remembering whether the value came from a transformation.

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

fn shapes() {
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
fn = om.MFnMatrixData()
plain = fn.create(om.MMatrix())
print(fn.isTransformation(), fn.matrix()[0][0])
tm = om.MTransformationMatrix()
tm.setTranslation(om.MVector(1, 2, 3), om.MSpace.kTransform)
transformed = fn.create(tm)
print(fn.isTransformation(), fn.matrix()[3][0], fn.matrix()[3][1], fn.matrix()[3][2])
back = om.MFnMatrixData(transformed)
print(back.isTransformation(), back.matrix()[3][0], back.transformation().translation(om.MSpace.kTransform).y)
plain_fn = om.MFnMatrixData(plain)
print(plain_fn.isTransformation())
plain_fn.set(tm)
print(plain_fn.isTransformation(), plain_fn.matrix()[3][1])
plain_fn.set(om.MMatrix())
print(plain_fn.isTransformation(), plain_fn.matrix()[3][1])
print(om.MFnMatrixData.className())
"#,
        &[
            "False 1.0",
            "True 1.0 2.0 3.0",
            "True 1.0 2.0",
            "False",
            "True 2.0",
            "False 0.0",
            "MFnMatrixData",
        ],
    );
}

fn run() {
    shapes();
}

#[test]
fn python_api_mfnmatrixdata() {
    run();
}
