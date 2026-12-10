//! Phase 2 gate, agent B4: the 267 concrete target classes are 1.0-owned and the three remaining surfaces are whole.
//!
//! The class list is the reference matrix without the four class templates. `MFn`'s expected constants come from the
//! reference's `Type` enum. The audit names the missing class, constant or method, so a merge can wait on the exact gap.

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

/// Runs Python on a clean log; what it printed comes back. A Python error fails the test with the traceback in view.
fn py(src: &str) -> Vec<String> {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(errors.is_empty(), "Python failed:\n{}\nrunning:\n{src}", errors.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect()
}

/// The 267 concrete target classes: every reference matrix class except the four templates.
fn target_classes() -> Vec<String> {
    include_str!("../../../docs/openmaya_1_0/reference_class_matrix.tsv")
        .lines()
        .skip(1)
        .filter_map(|line| line.split('\t').next())
        .filter(|name| !name.is_empty() && !name.contains('<'))
        .map(str::to_string)
        .collect()
}

/// The 1,128 `MFn::Type` names in the reference enum.
fn mfn_constants() -> Vec<String> {
    let line = include_str!("../../../docs/openmaya_work/reference/OpenMaya.md")
        .lines()
        .find(|line| line.starts_with("- `enum Type { kInvalid = 0") && line.contains("kAISEnvFacade"))
        .expect("the reference MFn::Type enum is in OpenMaya.md");
    let body = &line[line.find('{').expect("the enum body")..];
    let mut names = Vec::new();
    for token in body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if token.len() > 1 && token.starts_with('k') && !names.iter().any(|name| name == token) {
            names.push(token.to_string());
        }
    }
    names
}

const MODEL_MESSAGE_METHODS: &[&str] = &[
    "addCallback",
    "addBeforeDuplicateCallback",
    "addAfterDuplicateCallback",
    "addNodeAddedToModelCallback",
    "addNodeRemovedFromModelCallback",
    "className",
];

const PLUGIN_METHODS: &[&str] = &[
    "type", "vendor", "version", "apiVersion", "name", "loadPath", "setName", "setVersion", "registerCommand",
    "deregisterCommand", "registerControlCommand", "deregisterControlCommand", "registerModelEditorCommand",
    "deregisterModelEditorCommand", "registerConstraintCommand", "deregisterConstraintCommand",
    "registerContextCommand", "deregisterContextCommand", "registerNode", "deregisterNode", "registerEvaluator",
    "deregisterEvaluator", "registerTopologyEvaluator", "deregisterTopologyEvaluator", "registerShape",
    "registerTransform", "registerData", "deregisterData", "registerDevice", "deregisterDevice",
    "registerFileTranslator", "deregisterFileTranslator", "registerURIFileResolver", "deregisterURIFileResolver",
    "registerIkSolver", "deregisterIkSolver", "registerCacheFormat", "deregisterCacheFormat", "registerUIStrings",
    "registerUI", "registerDragAndDropBehavior", "deregisterDragAndDropBehavior", "registerImageFile",
    "deregisterImageFile", "registerRenderPassImpl", "deregisterRenderPassImpl", "registerAttributePatternFactory",
    "deregisterAttributePatternFactory", "registerAnimCurveInterpolator", "deregisterAnimCurveInterpolator",
    "registerDisplayFilter", "deregisterDisplayFilter", "registerRenderer", "deregisterRenderer",
    "matrixTypeIdFromXformId", "addMenuItem", "removeMenuItem", "registerMaterialInfo", "unregisterMaterialInfo",
    "registerBakeEngine", "unregisterBakeEngine", "setCallableInfo", "getCallableInfo", "findPlugin",
    "isNodeRegistered", "setRegisteringCallableScript", "registeringCallableScript", "className",
];

fn list(v: &Value, key: &str) -> Vec<String> {
    v.get(key).and_then(Value::as_array).unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn expect_empty(failures: &mut Vec<String>, v: &Value, key: &str, what: &str) {
    let items = list(v, key);
    if !items.is_empty() {
        failures.push(format!("{what} ({}):\n{}", items.len(), items.join("\n")));
    }
}

#[test]
fn rewrite_phase2_audit() {
    aztek_init();

    let classes = target_classes();
    assert_eq!(classes.len(), 267, "the target is the 267 concrete reference classes");
    let mfn = mfn_constants();
    assert_eq!(mfn.len(), 1128, "the reference MFn::Type enum has 1,128 names");

    let script = format!(
        r#"
import json
import sys

import maya.OpenMaya as om
import maya.OpenMayaAnim as oma
import maya.OpenMayaMPx as mpx
import maya.OpenMayaUI as omui
import maya.OpenMayaRender as omr
import maya.api.OpenMaya as om2
import maya.api.OpenMayaAnim as om2a
import maya.api.OpenMayaUI as om2ui
import maya.api.OpenMayaRender as om2r

classes = {classes}
mfn_expected = {mfn}
model_methods = {model_methods}
plugin_methods = {plugin_methods}

modules = [
    ("maya.OpenMaya", om),
    ("maya.OpenMayaAnim", oma),
    ("maya.OpenMayaMPx", mpx),
    ("maya.OpenMayaUI", omui),
    ("maya.OpenMayaRender", omr),
]
two_modules = {{m.__name__ for m in (om2, om2a, om2ui, om2r)}}


def from_two(cls):
    module = getattr(cls, "__module__", "") or ""
    return module in two_modules or module.startswith("aztek.api.") or module.startswith("maya.api.")


def two_owner(cls):
    for base in cls.__mro__:
        if base is object:
            continue
        if from_two(base):
            return "%s@%s" % (base.__name__, getattr(base, "__module__", ""))
    return ""


home = {{"MFnPlugin": "maya.OpenMayaMPx"}}


def find(name):
    for label, module in modules:
        if home.get(name, label) != label:
            continue
        cls = getattr(module, name, None)
        if isinstance(cls, type):
            return label, cls
    return None, None


missing_classes = []
backed_classes = []
for name in classes:
    label, cls = find(name)
    if cls is None:
        missing_classes.append(name)
        continue
    owner = two_owner(cls)
    if owner:
        backed_classes.append("%s in %s: %s" % (name, label, owner))

mfn = om.MFn
mfn_actual = {{name for name in dir(mfn) if name.startswith("k") and isinstance(getattr(mfn, name), int)}}
mfn_missing = sorted(set(mfn_expected) - mfn_actual)
mfn_owner = two_owner(mfn)

mm = getattr(om, "MModelMessage", None)
if not isinstance(mm, type):
    model_missing = ["MModelMessage"]
    model_missing_methods = list(model_methods)
    model_missing_constants = ["kActiveListModified"]
    model_owner = ""
else:
    model_missing = []
    model_missing_methods = [name for name in model_methods if not callable(getattr(mm, name, None))]
    model_missing_constants = [name for name in ["kActiveListModified"] if not hasattr(mm, name)]
    model_owner = two_owner(mm)

plugin = getattr(mpx, "MFnPlugin", None)
if not isinstance(plugin, type):
    plugin_missing = ["MFnPlugin"]
    plugin_missing_methods = list(plugin_methods)
    plugin_owner = ""
else:
    plugin_missing = []
    plugin_missing_methods = [name for name in plugin_methods if not callable(getattr(plugin, name, None))]
    plugin_owner = two_owner(plugin)

print(json.dumps({{
    "class_count": len(classes),
    "module_count": len(modules),
    "missing_classes": missing_classes,
    "backed_classes": backed_classes,
    "mfn_expected": len(mfn_expected),
    "mfn_actual": len(mfn_actual),
    "mfn_missing": mfn_missing,
    "mfn_owner": mfn_owner,
    "model_missing": model_missing,
    "model_missing_methods": model_missing_methods,
    "model_missing_constants": model_missing_constants,
    "model_owner": model_owner,
    "plugin_missing": plugin_missing,
    "plugin_missing_methods": plugin_missing_methods,
    "plugin_owner": plugin_owner,
}}))
"#,
        classes = serde_json::to_string(&classes).unwrap(),
        mfn = serde_json::to_string(&mfn).unwrap(),
        model_methods = serde_json::to_string(MODEL_MESSAGE_METHODS).unwrap(),
        plugin_methods = serde_json::to_string(PLUGIN_METHODS).unwrap(),
    );

    let out = py(&script);
    let result: Value = serde_json::from_str(out.last().expect("the audit result")).unwrap();

    assert_eq!(result["class_count"].as_u64(), Some(267), "the audit walks the 267 concrete classes");
    let mut failures = Vec::new();
    expect_empty(&mut failures, &result, "missing_classes", "missing target classes");
    expect_empty(&mut failures, &result, "backed_classes", "target classes still backed by 2.0");
    expect_empty(&mut failures, &result, "mfn_missing", "missing MFn::Type constants");
    if !result["mfn_owner"].as_str().unwrap_or("").is_empty() {
        failures.push(format!("MFn is still 2.0-backed: {}", result["mfn_owner"]));
    }
    expect_empty(&mut failures, &result, "model_missing", "missing MModelMessage class");
    expect_empty(&mut failures, &result, "model_missing_methods", "missing MModelMessage methods");
    expect_empty(&mut failures, &result, "model_missing_constants", "missing MModelMessage constants");
    if !result["model_owner"].as_str().unwrap_or("").is_empty() {
        failures.push(format!("MModelMessage is still 2.0-backed: {}", result["model_owner"]));
    }
    expect_empty(&mut failures, &result, "plugin_missing", "missing maya.OpenMayaMPx.MFnPlugin");
    expect_empty(&mut failures, &result, "plugin_missing_methods", "missing MFnPlugin methods");
    if !result["plugin_owner"].as_str().unwrap_or("").is_empty() {
        failures.push(format!("MFnPlugin is still 2.0-backed: {}", result["plugin_owner"]));
    }
    assert!(failures.is_empty(), "Phase 2 audit failed:\n{}", failures.join("\n\n"));
}
