//! The Python API 1.0 standard surface shader: the material's parameters read and written through the function set.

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

fn standard_surface_defaults() {
    fresh();
    expect(
        r#"
fn = om.MFnStandardSurfaceShader()
obj = fn.create()
first = fn.name()
print(fn.typeName(), fn.type() == om.MFn.kStandardSurface, obj.apiType() == om.MFn.kStandardSurface)
print(type(obj).__name__, fn.name().startswith("standardSurface"))
print(round(fn.base(), 4), round(fn.specular(), 4), round(fn.specularRoughness(), 4), round(fn.specularIOR(), 4))
print(round(fn.metalness(), 4), round(fn.coatRoughness(), 4), fn.thinWalled())
c = fn.baseColor()
print(type(c).__name__, round(c.r, 4), round(c.g, 4), round(c.b, 4), round(fn.opacity().a, 4))
second = fn.create(False)
print(second != obj, om.MFnDependencyNode(second).name() != first)
"#,
        &[
            "standardSurface True True",
            "MObject True",
            "1.0 1.0 0.2 1.5",
            "0.0 0.1 False",
            "MColor 0.8 0.8 0.8 1.0",
            "True True",
        ],
    );
}

fn standard_surface_writes() {
    fresh();
    expect(
        r#"
fn = om.MFnStandardSurfaceShader()
fn.create()
name = fn.name()
print(fn.setBase(0.25) is fn, round(fn.base(), 4), round(cmds.getAttr(name + ".base"), 4))
print(fn.setMetalness(0.75) is fn, round(fn.metalness(), 4))
print(fn.setSpecularRoughness(0.4) is fn, round(fn.specularRoughness(), 4))
print(fn.setThinWalled(True) is fn, fn.thinWalled())
print(fn.setBaseColor(om.MColor(0.1, 0.2, 0.3)) is fn)
c = fn.baseColor()
print(round(c.r, 4), round(c.g, 4), round(c.b, 4), round(c.a, 4))
fn.setTransmissionColor(om.MColor(0.4, 0.5, 0.6))
t = fn.transmissionColor()
print(round(t.r, 4), round(t.g, 4), round(t.b, 4))
fn.setOpacity(om.MColor(0.7, 0.8, 0.9))
o = fn.opacity()
print(round(o.r, 4), round(o.g, 4), round(o.b, 4))
fn.setEmission(2.0); fn.setEmissionColor(om.MColor(1.0, 0.5, 0.25))
e = fn.emissionColor()
print(round(fn.emission(), 4), round(e.r, 4), round(e.g, 4))
print(fn.setCoat(1.0) is fn, round(fn.coat(), 4), round(fn.setCoatIOR(1.7).coatIOR(), 4))
print(round(fn.setSubsurfaceRadius(om.MColor(0.2, 0.3, 0.4)).subsurfaceRadius().g, 4))
"#,
        &[
            "True 0.25 0.25",
            "True 0.75",
            "True 0.4",
            "True True",
            "True",
            "0.1 0.2 0.3 1.0",
            "0.4 0.5 0.6",
            "0.7 0.8 0.9",
            "2.0 1.0 0.5",
            "True 1.0 1.7",
            "0.3",
        ],
    );
}

fn standard_surface_members() {
    fresh();
    expect(
        r#"
fn = om.MFnStandardSurfaceShader()
fn.create()
names = ["base", "diffuseRoughness", "metalness", "specular", "specularRoughness", "specularIOR",
         "specularAnisotropy", "specularRotation", "transmission", "transmissionDepth",
         "transmissionScatterAnisotropy", "transmissionDispersion", "transmissionExtraRoughness",
         "subsurface", "subsurfaceScale", "subsurfaceAnisotropy", "sheen", "sheenRoughness", "coat",
         "coatRoughness", "coatIOR", "coatAnisotropy", "coatRotation", "coatAffectColor",
         "coatAffectRoughness", "emission", "thinFilmThickness", "thinFilmIOR"]
colors = ["baseColor", "specularColor", "transmissionColor", "transmissionScatter", "subsurfaceColor",
          "subsurfaceRadius", "sheenColor", "coatColor", "emissionColor", "opacity"]
missing = []
for n in names:
    for prefix in ("", "set"):
        if not callable(getattr(fn, prefix + n[0].upper() + n[1:] if prefix else n, None)):
            missing.append(prefix + n)
for n in colors:
    for prefix in ("", "set"):
        if not callable(getattr(fn, prefix + n[0].upper() + n[1:] if prefix else n, None)):
            missing.append(prefix + n)
print(len(missing), missing)
print(callable(fn.create), callable(fn.className), fn.className())
"#,
        &["0 []", "True True MFnStandardSurfaceShader"],
    );
}

fn standard_surface_rejects_other_nodes() {
    fresh();
    expect(
        r#"
fn = om.MFnStandardSurfaceShader()
fn.create()
node = om.MFnDagNode()
node.create("transform")
failed = False
try:
    om.MFnStandardSurfaceShader(node.object())
except RuntimeError:
    failed = True
print(failed)
"#,
        &["True"],
    );
}

#[test]
fn standard_surface_shader_python1() {
    standard_surface_defaults();
    standard_surface_writes();
    standard_surface_members();
    standard_surface_rejects_other_nodes();
}
