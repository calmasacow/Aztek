//! maya.OpenMaya.MFnAnisotropyShader: creating and reading the anisotropic material.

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

fn shader() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
    expect(
        r#"
S = om.MFnAnisotropyShader
print(S.className(), S.__module__)
s = S()
status = om.MScriptUtil(); status.createFromInt(1); sp = status.asIntPtr()
obj = s.create(True, sp)
print(obj.isNull(), om.MScriptUtil.getInt(sp), s.type() == om.MFn.kAnisotropy, s.name() == "anisotropic1")
print([round(x, 4) for x in (s.tangentUCamera().r, s.tangentUCamera().g, s.tangentUCamera().b)], [round(x, 4) for x in (s.tangentVCamera().r, s.tangentVCamera().g, s.tangentVCamera().b)])
print(s.correlationX(), s.correlationY(), round(s.roughness(), 4), s.rotateAngle(), s.refractiveIndex(), s.anisotropicReflectivity())

print(s.setTangentUCamera(om.MColor(1.0, 0.25, 0.5)))
print(s.setTangentVCamera(om.MColor(0.1, 0.2, 0.3)))
print(s.setCorrelationX(0.75), s.setCorrelationY(-0.5), s.setRoughness(0.125), s.setRotateAngle(45.0), s.setRefractiveIndex(1.75), s.setAnisotropicReflectivity(True))
print(round(s.tangentUCamera().r, 4), round(s.tangentUCamera().g, 4), round(s.tangentUCamera().b, 4))
print(round(s.tangentVCamera().r, 4), round(s.tangentVCamera().g, 4), round(s.tangentVCamera().b, 4))
print(s.correlationX(), s.correlationY(), s.roughness(), s.rotateAngle(), s.refractiveIndex(), s.anisotropicReflectivity())
print(round(cmds.getAttr(s.name() + ".roughness"), 4), round(cmds.getAttr(s.name() + ".angle"), 4), round(cmds.getAttr(s.name() + ".refractiveIndex"), 4))

again = S(obj)
print(again.roughness(), again.rotateAngle(), again.correlationX())
try:
    S(om.MObject())
except RuntimeError as e:
    print("incompatible", "(kInvalidParameter)" in str(e))
count = om.MScriptUtil(); count.createFromInt(3); np = count.asIntPtr()
print(s.create(False, np).isNull(), om.MScriptUtil.getInt(np))
"#,
        &[
            "MFnAnisotropyShader aztek.OpenAztek",
            "False 0 True True",
            "[0.0, 0.0, 0.0] [0.0, 0.0, 0.0]",
            "0.0 0.0 0.7 0.0 1.0 False",
            "None",
            "None",
            "None None None None None None",
            "1.0 0.25 0.5",
            "0.1 0.2 0.3",
            "0.75 -0.5 0.125 45.0 1.75 True",
            "0.125 45.0 1.75",
            "0.125 45.0 0.75",
            "incompatible True",
            "False 0",
        ],
    );
}

#[test]
fn python_api_mfnanisotropyshader() {
    aztek_init();
    shader();
}
