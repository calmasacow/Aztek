//! The Python API 1.0 MSetAttrEdit: an attribute-set edit carries the plug it was made for.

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
cmds.polyCube(n="box")
sel = om.MSelectionList()
sel.add("box.tx")
plug = om.MPlug()
sel.getPlug(0, plug)
e = om.MSetAttrEdit(plug)
print(e.className(), e.editType() == om.MEdit.kSetAttrEdit, e.plugName())
got = e.plug()
print(got.name() == "box.translateX", got.name())
st = om.MStatus()
print(e.plugName(st), st.error())
empty = om.MSetAttrEdit()
print(repr(str(empty.plugName())), empty.plug().isNull(), empty.editType() == om.MEdit.kSetAttrEdit)
print(isinstance(e, om.MEdit), e.isApplied(), e.isFailed())
names = ["plug", "plugName", "editType", "className", "setApplied"]
print(all(callable(getattr(e, n)) for n in names))
print("COUNT", len([n for n in dir(om.MSetAttrEdit) if not n.startswith("_")]))
"#,
        &[
            "MSetAttrEdit True box.translateX",
            "True box.translateX",
            "box.translateX False",
            "'' True True",
            "True False False",
            "True",
            "COUNT 18",
        ],
    );
}
