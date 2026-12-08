//! The Python API 1.0 MFnSet members that finish the class: set union and intersection, the restriction state and
//! its flags, the intersection test and the annotation.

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

#[test]
fn python_api_mfnset_remaining_members() {
    aztek_init();
    fresh();
    expect(
        r#"
for n in ["a", "b", "c", "d"]: cmds.polyCube(n=n)
cmds.sets("a", "b", n="set1"); cmds.sets("b", "c", n="set2"); cmds.sets("c", "d", n="set3")
def obj(n):
    s = om.MSelectionList(); s.add(n); o = om.MObject(); s.getDependNode(0, o); return o
o1, o2, o3 = obj("set1"), obj("set2"), obj("set3")
f1 = om.MFnSet(o1)
f2 = om.MFnSet(o2)
print(f1.name(), f1.restriction(), f1.hasRestrictions(), f1.annotation())
r = om.MSelectionList()
print(f1.getUnion(o2, r) is None, sorted(r.getSelectionStrings()))
r = om.MSelectionList()
print(f1.getIntersection(o2, r) is None, sorted(r.getSelectionStrings()))
print(f1.intersectsWith(o2), f1.intersectsWith(o3))
arr = om.MObjectArray(); arr.append(o1); arr.append(o2)
r = om.MSelectionList(); f1.getUnion(arr, r)
print(sorted(r.getSelectionStrings()))
r = om.MSelectionList(); f1.getIntersection(arr, r)
print(sorted(r.getSelectionStrings()))
print(f1.setAnnotation("hello") is None, f1.annotation())
print(f1.hasRestrictions())
sel = om.MSelectionList(); sel.add("a"); sel.add("b")
f3 = om.MFnSet(); f3.create(sel, om.MFnSet.kVerticesOnly)
print(f3.hasRestrictions(), f3.restriction())
sel2 = om.MSelectionList(); sel2.add("c")
f4 = om.MFnSet(); f4.create(sel2, om.MFnSet.kEdgesOnly)
print(f4.restriction(), f4.intersectsWith(o2), f4.intersectsWith(o3))
names = "getIntersection getUnion hasRestrictions intersectsWith setAnnotation".split()
print(len([n for n in names if hasattr(f1, n)]), [n for n in names if not hasattr(f1, n)])
"#,
        &[
            "set1 0 False ",
            "True ['a', 'b', 'c']",
            "True ['b']",
            "True False",
            "['a', 'b', 'c']",
            "['b']",
            "True hello",
            "False",
            "True 1",
            "2 True True",
            "5 []",
        ],
    );
}
