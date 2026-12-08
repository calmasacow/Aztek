//! The Python API 1.0 MPlug members that finish the class: attribute replacement, 64-bit values and data handles,
//! the setAttr command list, caching and channel-box flags, free-to-change, array resizing and the connected counts.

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
fn python_api_mplug_remaining_members() {
    aztek_init();
    fresh();
    expect(
        r#"
cmds.polyCube(n="a"); cmds.polyCube(n="b")
def fn(n):
    s = om.MSelectionList(); s.add(n); o = om.MObject(); s.getDependNode(0, o)
    return om.MFnDependencyNode(o)
fa = fn("a"); fb = fn("b")
p = fa.findPlug("tx")
print(p.name(), p.asInt64(), p.asDouble())
print(p.setInt64(7) is None, p.asInt64(), cmds.getAttr("a.tx"))
h = p.asMDataHandle()
print(type(h).__name__, h.asDouble())
h.setDouble(9.0)
print(p.asDouble(), cmds.getAttr("a.tx"))
h2 = p.constructHandle(None)
print(h2.asDouble(), p.destructHandle(h2) is None)
print(p.setAttribute(fa.attribute("translateY")) is None, p.name(), p.asDouble())
p.setAttribute(fa.attribute("translateX"))
cmds.setAttr("a.tx", 0.0)
arr = om.MStringArray(); print(p.getSetAttrCmds(arr, om.MPlug.kNonDefault) is None, arr.length())
cmds.setAttr("a.tx", 3.0)
arr = om.MStringArray(); p.getSetAttrCmds(arr, om.MPlug.kAll)
print(arr.length(), arr[0])
arr = om.MStringArray(); p.getSetAttrCmds(arr, om.MPlug.kNonDefault)
print(arr.length(), arr[0])
print(p.isCachingFlagSet(), p.setCaching(True) is None, p.isChannelBoxFlagSet())
cmds.addAttr("a", longName="weights", attributeType="double", multi=True)
cmds.addAttr("a", longName="flag", attributeType="double")
fp = fa.findPlug("flag")
print(fp.setChannelBox(True) is None, fp.isChannelBoxFlagSet())
w = fa.findPlug("weights")
print(w.isArray(), w.numElements())
print(w.setNumElements(3) is None, w.numElements(), w.getExistingArrayAttributeIndices().length())
e = w.elementByLogicalIndex(1)
print(e.selectAncestorLogicalIndex(5) is None, e.name())
cmds.connectAttr("a.weights[0]", "b.tx")
print(w.numConnectedElements(), w.elementByLogicalIndex(0).isSource())
print(w.setNumElements(1) is None, w.numElements())
cmds.connectAttr("a.tx", "b.ty")
dest = fb.findPlug("ty")
print(dest.isDestination(), dest.isFreeToChange() == om.MPlug.kNotFreeToChange)
src = dest.connectionByPhysicalIndex(0)
print(src.name(), dest.connectionByPhysicalIndex(1).isNull())
print(p.isFreeToChange() == om.MPlug.kFreeToChange)
cmds.setAttr("a.tx", lock=True)
print(fa.findPlug("translate").numConnectedChildren(), fa.findPlug("translate").isFreeToChange() == om.MPlug.kChildrenNotFreeToChange)
cmds.setAttr("a.tx", lock=False)
m = om.MStringArray(); print(p.getSetAttrCmds(m, om.MPlug.kChanged, True) is None, m.length())
names = "asInt64 asMDataHandle connectionByPhysicalIndex constructHandle destructHandle getSetAttrCmds isCachingFlagSet isChannelBoxFlagSet isFreeToChange numConnectedChildren numConnectedElements selectAncestorLogicalIndex setAttribute setCaching setInt64 setMDataHandle setMPxData setNumElements".split()
print(len([n for n in names if hasattr(p, n)]), [n for n in names if not hasattr(p, n)])
try:
    p.setMPxData(None); print("mpx ok")
except RuntimeError:
    print("mpx refused")
"#,
        &[
            "a.translateX 0 0.0",
            "True 7 7.0",
            "MDataHandle 7.0",
            "9.0 9.0",
            "9.0 True",
            "True a.translateY 0.0",
            "True 0",
            "1 setAttr \"a.translateX\" 3.0;",
            "1 setAttr \"a.translateX\" 3.0;",
            "False True False",
            "True True",
            "True 0",
            "True 3 3",
            "True a.weights[5]",
            "1 True",
            "True 1",
            "True True",
            "a.translateX True",
            "True",
            "1 True",
            "True 1",
            "18 []",
            "mpx refused",
        ],
    );
}
