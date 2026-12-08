//! The Python API 1.0 MFnSpotLight: creating a light with and without a parent, its cone, penumbra, drop-off,
//! barn doors and decay regions, and the type check.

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
fn python_api_mfnspotlight() {
    aztek_init();
    expect(
        r#"
import math
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
print(om.MFnSpotLight.kLeft, om.MFnSpotLight.kRight, om.MFnSpotLight.kTop, om.MFnSpotLight.kBottom, om.MFnSpotLight.kFirst, om.MFnSpotLight.kSecond, om.MFnSpotLight.kThird)
fn = om.MFnSpotLight()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(cmds.nodeType(name), fn.type() == om.MFn.kSpotLight, om.MFnDagNode(obj).parentCount())
print(round(fn.coneAngle(), 4), round(fn.penumbraAngle(), 4), round(fn.dropOff(), 4), fn.barnDoors())
print([round(fn.barnDoorAngle(k), 4) for k in (om.MFnSpotLight.kLeft, om.MFnSpotLight.kRight, om.MFnSpotLight.kTop, om.MFnSpotLight.kBottom)])
print(fn.useDecayRegions(), [round(fn.startDistance(k), 4) for k in (0, 1, 2)], [round(fn.endDistance(k), 4) for k in (0, 1, 2)])
print(fn.setConeAngle(math.radians(45)) is None, round(fn.coneAngle(), 4), round(cmds.getAttr(name + ".coneAngle"), 1))
print(fn.setPenumbraAngle(-5) is None, round(fn.penumbraAngle(), 4))
print(fn.setDropOff(1.5) is None, round(fn.dropOff(), 4))
print(fn.setBarnDoors(True) is None, fn.barnDoors())
print(fn.setBarnDoorAngle(om.MFnSpotLight.kLeft, 30) is None, round(fn.barnDoorAngle(om.MFnSpotLight.kLeft), 4))
print(fn.setBarnDoorAngle(om.MFnSpotLight.kBottom, 12.5) is None, round(fn.barnDoorAngle(om.MFnSpotLight.kBottom), 4))
print(fn.setUseDecayRegions(True) is None, fn.useDecayRegions())
print(fn.setStartDistance(om.MFnSpotLight.kSecond, 4.5) is None, round(fn.startDistance(om.MFnSpotLight.kSecond), 4))
print(fn.setEndDistance(om.MFnSpotLight.kThird, 12.5) is None, round(fn.endDistance(om.MFnSpotLight.kThird), 4))
try:
    fn.barnDoorAngle(9)
    print("no failure")
except RuntimeError:
    print("door refused")
try:
    fn.startDistance(7)
    print("no failure")
except RuntimeError:
    print("region refused")
sel = om.MSelectionList(); sel.add(name); dp = om.MDagPath(); sel.getDagPath(0, dp)
pf = om.MFnSpotLight(dp)
print(pf.type() == om.MFn.kSpotLight, round(pf.coneAngle(), 4))
rig = cmds.createNode("transform", n="rig")
rs = om.MSelectionList(); rs.add("rig"); ro = om.MObject(); rs.getDependNode(0, ro)
child = om.MFnSpotLight(); co = child.create(ro, True, False)
print(om.MFnDependencyNode(co).typeName() if False else cmds.nodeType(om.MFnDependencyNode(co).name()), om.MFnDependencyNode(om.MFnDagNode(co).parent()).name())
child2 = om.MFnSpotLight(); c2 = child2.create(ro, True, True)
tr = om.MFnDagNode(c2).parent()
print(cmds.nodeType(om.MFnDependencyNode(c2).name()), om.MFnDependencyNode(om.MFnDagNode(tr).parent()).name())
plain = om.MFnSpotLight(); po = plain.create(False)
print(cmds.nodeType(om.MFnDependencyNode(po).name()))
cmds.polyCube(n="cube")
cs = om.MSelectionList(); cs.add("cube"); co2 = om.MObject(); cs.getDependNode(0, co2)
try:
    om.MFnSpotLight(co2)
    print("no failure")
except RuntimeError:
    print("not a light")
"#,
        &[
            "0 1 2 3 0 1 2",
            "spotLight True 1",
            "0.6981 0.0 0.0 False",
            "[20.0, 20.0, 20.0, 20.0]",
            "False [1.0, 3.0, 8.0] [2.0, 6.0, 10.0]",
            "True 0.7854 45.0",
            "True -5.0",
            "True 1.5",
            "True True",
            "True 30.0",
            "True 12.5",
            "True True",
            "True 4.5",
            "True 12.5",
            "door refused",
            "region refused",
            "True 0.7854",
            "spotLight rig",
            "spotLight rig",
            "spotLight",
            "not a light",
        ],
    );
}
