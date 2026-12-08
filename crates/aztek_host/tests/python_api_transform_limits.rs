//! The Python API 1.0 transform function set: translation and matrix writes, quaternion turns, rest position and limits.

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

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

fn transform_members() {
    fresh();
    expect(
        r#"
import math
cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnTransform(dp)
print(om.MFnTransform.kScaleMinX, om.MFnTransform.kShearMaxYZ, om.MFnTransform.kRotateMaxX, om.MFnTransform.kTranslateMaxZ)
print(om.MFnTransform.kScaleMinX == 0, om.MFnTransform.kTranslateMaxZ == 23)
cmds.setAttr("box.t", 1, 2, 3)
print([round(x, 3) for x in fn.getTranslation(om.MSpace.kTransform)])
tm = om.MTransformationMatrix()
tm.setTranslation(om.MVector(4, 5, 6))
tm.setRotation(om.MEulerRotation(0, 0.5, 0))
tm.setScale([2, 3, 4])
print(fn.set(tm) is fn)
print([round(x, 3) for x in fn.getTranslation(om.MSpace.kTransform)])
print(round(cmds.getAttr("box.ry"), 4), cmds.getAttr("box.sx"), cmds.getAttr("box.sz"))
cmds.setAttr("box.r", 0, 0, 0)
s, c = math.sin(math.pi / 4), math.cos(math.pi / 4)
print(fn.rotateByQuaternion(0.0, s, 0.0, c) is None, round(cmds.getAttr("box.ry"), 3))
print(fn.isLimited(om.MFnTransform.kRotateMaxX), fn.limitValue(om.MFnTransform.kRotateMaxX))
print(fn.limitValue(om.MFnTransform.kScaleMinY), fn.limitValue(om.MFnTransform.kShearMaxXZ))
print(fn.setLimit(om.MFnTransform.kRotateMaxX, 45) is fn, fn.limitValue(om.MFnTransform.kRotateMaxX))
print(fn.isLimited(om.MFnTransform.kRotateMaxX))
print(fn.enableLimit(om.MFnTransform.kRotateMaxX, True) is fn, fn.isLimited(om.MFnTransform.kRotateMaxX))
print(fn.enableLimit(om.MFnTransform.kRotateMaxX, False) is fn, fn.isLimited(om.MFnTransform.kRotateMaxX))
fn.setTranslation(om.MVector(9, 8, 7))
rest = fn.restPosition()
print([round(x, 3) for x in rest.translation()])
rp = om.MTransformationMatrix(); rp.setTranslation(om.MVector(7, 8, 9))
print(fn.setRestPosition(rp) is fn)
fn.setTranslation(om.MVector(0, 0, 0))
print(fn.resetFromRestPosition() is fn, [round(x, 3) for x in fn.getTranslation(om.MSpace.kTransform)])
print(fn.clearRestPosition() is fn)
fn.setTranslation(om.MVector(1, 2, 3))
print([round(x, 3) for x in fn.restPosition().translation()])
"#,
        &[
            "0 11 13 23",
            "True True",
            "[1.0, 2.0, 3.0]",
            "True",
            "[4.0, 5.0, 6.0]",
            "28.6479 2.0 4.0",
            "True 90.0",
            "False 360.0",
            "0.001 1.0",
            "True 45.0",
            "False",
            "True True",
            "True False",
            "[9.0, 8.0, 7.0]",
            "True",
            "True [7.0, 8.0, 9.0]",
            "True",
            "[1.0, 2.0, 3.0]",
        ],
    );
}

#[test]
fn python_api_transform_limits() {
    aztek_init();
    transform_members();
}
