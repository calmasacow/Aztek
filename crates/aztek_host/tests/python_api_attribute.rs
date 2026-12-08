//! MFnAttribute's Python 1.0 surface: accepted data and attribute kinds, categories, the addAttr command, the
//! internal and proxy flags, the parent attribute and extension detection.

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
fn python_api_attribute() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
cmds.polyCube(n="cube")
sel = om.MSelectionList(); sel.add("cube"); node = om.MObject(); sel.getDependNode(0, node)
fn = om.MFnDependencyNode(node)

na = om.MFnNumericAttribute()
a = na.create("amount", "amt", om.MFnNumericData.kLong, 3)
na.setKeyable(True); na.setChannelBox(True)
fn.addAttribute(a)
f = om.MFnAttribute(a)
print(f.isChannelBoxFlagSet(), f.internal(), f.isExtension(), f.isProxyAttribute())
print(f.accepts(om.MFnData.kNumeric), f.accepts(om.MFnData.kString), f.accepts(om.MFnData.kInvalid), f.accepts(om.MTypeId(1)))

nb = om.MFnNumericAttribute(); b = nb.create("other", "oth", om.MFnNumericData.kDouble, 1.0)
print(f.acceptsAttribute(om.MFnAttribute(b)), om.MFnAttribute(b).acceptsAttribute(f))
ta = om.MFnTypedAttribute(); s = ta.create("label", "lbl", om.MFnData.kString)
print(f.acceptsAttribute(om.MFnAttribute(s)), om.MFnAttribute(s).acceptsAttribute(om.MFnAttribute(s)))

print(f.hasCategory("x"), f.hasCategory("y"))
f.addToCategory("x"); f.addToCategory("y"); f.addToCategory("x")
print(f.hasCategory("x"), f.hasCategory("y"))
arr = om.MStringArray(); f.getCategories(arr)
print(arr.length(), list(arr))
cmd = f.getAddAttrCmd()
print(cmd.startswith("\taddAttr"), '-ci true' in cmd, '-k true' in cmd, '-sn "amt"' in cmd, '-ln "amount"' in cmd, '-ct "x"' in cmd, '-ct "y"' in cmd, '-dv 3' in cmd, '-at "long"' in cmd)
longcmd = f.getAddAttrCmd(True)
print('-cachedInternally true' in longcmd, '-keyable true' in longcmd, '-shortName "amt"' in longcmd, '-longName "amount"' in longcmd, '-attributeType "long"' in longcmd)
f.removeFromCategory("x")
print(f.hasCategory("x"))
try:
    f.removeFromCategory("x")
    print("accepted")
except RuntimeError as exc:
    print("removed", "kInvalidParameter" in str(exc))

f.setInternal(True); print(f.internal())
f.setInternal(False); print(f.internal())
f.setProxyAttribute(True); print(f.isProxyAttribute())
f.setProxyAttribute(False); print(f.isProxyAttribute())

ca = om.MFnCompoundAttribute(); comp = ca.create("comp", "cmp")
nc = om.MFnNumericAttribute(); kid = nc.create("kid", "kd", om.MFnNumericData.kLong, 1)
ca.addChild(kid)
fn.addAttribute(comp)
parent = om.MFnAttribute(kid).parent()
print(parent.isNull(), om.MFnAttribute(parent).name())
print(om.MFnAttribute(comp).parent().isNull())

ext = om.MFnNumericAttribute(); extension = ext.create("extLong", "extShort", om.MFnNumericData.kLong, 5)
add = om.MDGModifier(); add.addExtensionAttribute("transform", extension); add.doIt()
print(om.MFnAttribute(fn.attribute("extLong")).isExtension())
add.undoIt()
print(fn.hasAttribute("extLong"))
"#,
        &[
            "True False False False",
            "True False False False",
            "True True",
            "False True",
            "False False",
            "True True",
            "2 ['x', 'y']",
            "True True True True True True True True True",
            "True True True True True",
            "False",
            "removed True",
            "True",
            "False",
            "True",
            "False",
            "False comp",
            "True",
            "True",
            "False",
        ],
    );
}
