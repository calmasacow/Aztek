//! The Python API 1.0 light function set: colour, intensity, shadow values, directions and output flags.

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

fn light_members() {
    fresh();
    expect(
        r#"
print(om.MFnLight.className() == "MFnLight")
cmds.shadingNode("directionalLight", asLight=True, n="key")
sel = om.MSelectionList(); sel.add("key"); dp = om.MDagPath(); sel.getDagPath(0, dp)
fn = om.MFnLight(dp)
print(fn.name().endswith("Shape"), fn.typeName(), fn.object().hasFn(om.MFn.kLight))
print(round(fn.color().r, 3), round(fn.color().g, 3), round(fn.color().b, 3))
print(round(fn.intensity(), 3), fn.useRayTraceShadows(), round(fn.shadowColor().r, 3), round(fn.centerOfIllumination(), 3))
print(fn.numShadowSamples(), fn.rayDepthLimit(), round(fn.opticalFXvisibility().r, 3))
print(round(fn.lightIntensity().r, 3), round(fn.lightIntensity().g, 3), round(fn.lightIntensity().b, 3))
print(fn.lightDirection(0, om.MSpace.kObject).z, round(fn.lightDirection(0, om.MSpace.kWorld).length(), 3))
print(fn.lightAmbient(), fn.lightDiffuse(), fn.lightSpecular())
print(fn.setColor(om.MColor(0.2, 0.4, 0.6)) is None, round(fn.color().r, 3), round(fn.color().b, 3))
print(fn.setIntensity(2.5) is None, round(cmds.getAttr("key.intensity"), 3))
print(fn.setUseRayTraceShadows(False) is None, cmds.getAttr("key.useRayTraceShadows"))
print(fn.setShadowColor(om.MColor(0.1, 0.2, 0.3)) is None)
print(fn.setCenterOfIllumination(7.5) is None, round(cmds.getAttr("key.centerOfIllumination"), 3))
print(fn.setNumShadowSamples(4) is None, fn.numShadowSamples())
print(fn.setRayDepthLimit(6) is None, fn.rayDepthLimit())
print(fn.setOpticalFXvisibility(om.MColor(0.5, 0.6, 0.7)) is None, round(fn.opticalFXvisibility().b, 3))
cmds.shadingNode("ambientLight", asLight=True, n="amb")
asel = om.MSelectionList(); asel.add("amb"); adp = om.MDagPath(); asel.getDagPath(0, adp)
afn = om.MFnLight(adp)
print(round(afn.lightIntensity().r, 3), afn.lightAmbient(), afn.lightDiffuse(), afn.lightSpecular())
"#,
        &[
            "True",
            "True directionalLight True",
            "1.0 1.0 1.0",
            "1.0 True 0.0 5.0",
            "1 3 1.0",
            "1.0 1.0 1.0",
            "-1.0 1.0",
            "False True True",
            "True 0.2 0.6",
            "True 2.5",
            "True False",
            "True",
            "True 7.5",
            "True 4",
            "True 6",
            "True 0.7",
            "0.0 True False False",
        ],
    );
}

#[test]
fn python_api_mfnlight() {
    aztek_init();
    light_members();
}
