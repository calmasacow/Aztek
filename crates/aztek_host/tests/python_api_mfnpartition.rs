//! The Python API 1.0 MFnPartition: making a partition, its render flag and adding and removing sets.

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
fn python_api_mfnpartition() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()

fn = om.MFnPartition()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(fn.className(), name.startswith("partition"), om.MFnDependencyNode(obj).typeName(), fn.type() == om.MFn.kPartition)
print(fn.isRenderPartition())
render = om.MFnPartition()
robj = render.create(True)
rname = om.MFnDependencyNode(robj).name()
print(rname.startswith("partition"), render.isRenderPartition(), fn.isRenderPartition())

cmds.polyCube(n="a"); cmds.polyCube(n="b")
cmds.sets("a", n="s1"); cmds.sets("b", n="s2")
sel = om.MSelectionList(); sel.add("s1"); s1 = om.MObject(); sel.getDependNode(0, s1)
sel = om.MSelectionList(); sel.add("s2"); s2 = om.MObject(); sel.getDependNode(0, s2)
print(fn.addMember(s1) is None, sorted(cmds.partition(name, q=True)))
print(fn.addMember(s2) is None, sorted(cmds.partition(name, q=True)))
print(fn.removeMember(s1) is None, cmds.partition(name, q=True))

sel = om.MSelectionList(); sel.add(name); po = om.MObject(); sel.getDependNode(0, po)
again = om.MFnPartition(po)
print(again.isRenderPartition(), again.type() == om.MFn.kPartition)

cmds.polyCube(n="box")
sel = om.MSelectionList(); sel.add("box"); box = om.MObject(); sel.getDependNode(0, box)
try:
    om.MFnPartition(box)
    print("accepted")
except RuntimeError:
    print("not a partition")
"#,
        &[
            "MFnPartition True partition True",
            "False",
            "True True False",
            "True ['s1']",
            "True ['s1', 's2']",
            "True ['s2']",
            "False True",
            "not a partition",
        ],
    );
}
