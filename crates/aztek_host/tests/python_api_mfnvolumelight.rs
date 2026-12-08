//! The Python API 1.0 MFnVolumeLight: the light's shape and direction, its cone and arc, ambient emission, the
//! colour and penumbra ramps, and the shadow angle.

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
fn python_api_mfnvolumelight() {
    aztek_init();
    expect(
        r#"
import maya.cmds as cmds
import maya.OpenMaya as om
cmds.newScene()
print(om.MFnVolumeLight.kXaxis, om.MFnVolumeLight.kYaxis, om.MFnVolumeLight.kZaxis, om.MFnVolumeLight.kBoxVolume, om.MFnVolumeLight.kSphereVolume, om.MFnVolumeLight.kCylinderVolume, om.MFnVolumeLight.kConeVolume)
print(om.MFnVolumeLight.kOutward, om.MFnVolumeLight.kInward, om.MFnVolumeLight.kDownAxis)
fn = om.MFnVolumeLight()
obj = fn.create()
name = om.MFnDependencyNode(obj).name()
print(cmds.nodeType(name), fn.type() == om.MFn.kVolumeLight, om.MFnDagNode(obj).parentCount())
print(fn.lightShape(), fn.volumeLightDirection(), round(fn.arc(), 4), round(fn.coneEndRadius(), 4), fn.emitAmbient())
print(fn.setLightShape(om.MFnVolumeLight.kConeVolume) is None, fn.lightShape(), cmds.getAttr(name + ".lightShape"))
print(fn.setVolumeLightDirection(om.MFnVolumeLight.kDownAxis) is None, fn.volumeLightDirection())
print(fn.setArc(180) is None, round(fn.arc(), 4), round(cmds.getAttr(name + ".arc"), 4))
print(fn.setConeEndRadius(2.5) is None, round(fn.coneEndRadius(), 4))
print(fn.setEmitAmbient(True) is None, fn.emitAmbient(), cmds.getAttr(name + ".emitAmbient"))
print(fn.setFaceAxis(om.MFnVolumeLight.kYaxis) is None, cmds.getAttr(name + ".faceAxis"))
try:
    fn.setFaceAxis(9)
    print("no failure")
except RuntimeError:
    print("axis refused")
print(round(fn.shadowAngle(), 4), fn.setShadowAngle(0.75) is None, round(fn.shadowAngle(), 4), round(cmds.getAttr(name + ".shadowAngle"), 4))
cr = fn.colorRamp()
print(cr.isColorRamp(), cr.isCurveRamp(), cr.numEntries(), round(cr.getColorAtPosition(0.0).r, 4))
cr.addEntries(om.MFloatArray([0.25, 0.75]), om.MColorArray([om.MColor(1, 0, 0), om.MColor(0, 0, 1)]), om.MIntArray([1, 1]))
print(cr.numEntries(), round(cr.getColorAtPosition(0.25).r, 4), round(cr.getColorAtPosition(0.5).r, 4), round(cr.getColorAtPosition(0.5).b, 4))
print(round(fn.colorRamp().numEntries(), 4))
pr = fn.penumbraRamp()
print(pr.isCurveRamp(), pr.isColorRamp(), pr.numEntries(), round(pr.getValueAtPosition(0.0), 4))
pr.addEntries(om.MFloatArray([0.5]), om.MFloatArray([0.25]), om.MIntArray([1]))
print(pr.numEntries(), round(pr.getValueAtPosition(0.5), 4))
sel = om.MSelectionList(); sel.add(name); dp = om.MDagPath(); sel.getDagPath(0, dp)
pf = om.MFnVolumeLight(dp)
print(pf.type() == om.MFn.kVolumeLight, pf.lightShape())
rig = cmds.createNode("transform", n="rig")
rs = om.MSelectionList(); rs.add("rig"); ro = om.MObject(); rs.getDependNode(0, ro)
child = om.MFnVolumeLight(); co = child.create(ro, True, False)
print(cmds.nodeType(om.MFnDependencyNode(co).name()), om.MFnDependencyNode(om.MFnDagNode(co).parent()).name())
child2 = om.MFnVolumeLight(); c2 = child2.create(ro, True, True)
tr = om.MFnDagNode(c2).parent()
print(cmds.nodeType(om.MFnDependencyNode(c2).name()), om.MFnDependencyNode(om.MFnDagNode(tr).parent()).name())
cmds.polyCube(n="cube")
cs = om.MSelectionList(); cs.add("cube"); co2 = om.MObject(); cs.getDependNode(0, co2)
try:
    om.MFnVolumeLight(co2)
    print("no failure")
except RuntimeError:
    print("not a light")
"#,
        &[
            "0 1 2 0 1 2 3",
            "0 1 2",
            "volumeLight True 1",
            "1 0 360.0 0.0 False",
            "True 3 3",
            "True 2",
            "True 180.0 180.0",
            "True 2.5",
            "True True True",
            "True 1",
            "axis refused",
            "0.0 True 0.75 0.75",
            "True False 1 1.0",
            "3 1.0 0.5 0.5",
            "3",
            "True False 1 1.0",
            "2 0.25",
            "True 3",
            "volumeLight rig",
            "volumeLight rig",
            "not a light",
        ],
    );
}
