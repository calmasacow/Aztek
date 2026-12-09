//! The Python API 1.0 MSetAttrEdit: the plug, its name, the set-attribute edit kind and the inherited edit state.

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
fn python_api_msetattredit() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om

cmds.newScene()
cmds.polySphere(n="ball")
e = om.MSetAttrEdit("ball.translateX")
print(issubclass(om.MSetAttrEdit, om.MEdit))
print(e.plug().isNull(), e.plugName())
print(e.editType() == om.MEdit.kSetAttrEdit)
print(e.isApplied(), e.isFailed(), e.isTopLevel())
e.setApplied(True)
e.setFailed(True)
print(e.isApplied(), e.isFailed())
d = om.MSetAttrEdit()
print(d.plug().isNull(), str(d.plugName()), d.editType())
p = om.MPlug()
sel = om.MSelectionList()
om.MGlobal.getSelectionListByName("ball.translateY", sel)
sel.getPlug(0, p)
e2 = om.MSetAttrEdit(p)
print(e2.plug() == p, e2.plugName())
print(om.MSetAttrEdit.className(), e.className())
names = ["plug", "plugName", "editType"]
print(all(callable(getattr(om.MSetAttrEdit, n)) for n in names))
print("COUNT", len([n for n in dir(om.MSetAttrEdit) if not n.startswith("_")]))
"#,
        &[
            "True",
            "False ball.translateX",
            "True",
            "False False True",
            "True True",
            "True  1",
            "True ball.translateY",
            "MSetAttrEdit MSetAttrEdit",
            "True",
            "COUNT 18",
        ],
    );
}
