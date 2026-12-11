//! Phase 3, agent C4: the 65 OpenMayaUI classes, their reference surface and their behaviour.
//!
//! The expected names come from `docs/openmaya_work/reference/OpenMayaUI.md` at compile time, so this is a gate on the
//! reference itself, not a copy that can drift from it. The four C++ operators map to their Python names.

use std::ffi::{CStr, CString};

use aztek_host::*;
use serde_json::{json, Value};

fn log() -> Vec<(i64, String)> {
    let p = aztek_take_log();
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    let v: Value = serde_json::from_str(&s).unwrap();
    v.as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["kind"].as_i64().unwrap(),
                l["text"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn py(src: &str) -> Vec<String> {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    let l = log();
    let errors: Vec<&String> = l.iter().filter(|(k, _)| *k == 2).map(|(_, t)| t).collect();
    assert!(
        errors.is_empty(),
        "Python failed:\n{}\nrunning:\n{src}",
        errors
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    l.into_iter()
        .filter(|(k, _)| *k == 3)
        .map(|(_, t)| t)
        .collect()
}

fn class_name(section: &str) -> String {
    let name = section.lines().next().unwrap_or("");
    name.split("&lt;")
        .next()
        .unwrap_or(name)
        .split('<')
        .next()
        .unwrap_or(name)
        .trim()
        .to_string()
}

fn method_name(sig: &str) -> Option<String> {
    if sig.starts_with("typedef ") || !sig.contains('(') {
        return None;
    }
    let before = sig.split('(').next()?.trim();
    let name = before.split_whitespace().last()?;
    if name.starts_with('~')
        || !name.chars().next()?.is_ascii_alphabetic()
            && !name.starts_with('_')
            && !name.starts_with("operator")
    {
        return None;
    }
    Some(match name {
        "operator=" => "__copy__".to_string(),
        "operator==" => "__eq__".to_string(),
        "operator!=" => "__ne__".to_string(),
        "operator[]" => "__getitem__".to_string(),
        other => other.to_string(),
    })
}

fn reference_classes() -> Vec<Value> {
    let text = include_str!("../../../docs/openmaya_work/reference/OpenMayaUI.md");
    let mut out = Vec::new();
    for section in text.split("\n### ").skip(1) {
        let name = class_name(section);
        let mut methods = Vec::new();
        let mut statics = Vec::new();
        let mut constants = Vec::new();
        let mut static_part = false;
        for line in section.lines() {
            if line.starts_with("**") {
                static_part = line.contains("Static");
                continue;
            }
            let Some(sig) = line
                .strip_prefix("- `")
                .and_then(|line| line.strip_suffix('`'))
            else {
                continue;
            };
            if sig.starts_with("enum ") {
                let Some(body) = sig
                    .find('{')
                    .and_then(|start| sig.rfind('}').map(|end| &sig[start + 1..end]))
                else {
                    continue;
                };
                for item in body.split(',') {
                    let lhs = item.split('=').next().unwrap_or("").trim();
                    if lhs.starts_with('k')
                        && lhs.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && !constants.contains(&lhs.to_string())
                    {
                        constants.push(lhs.to_string());
                    }
                }
                continue;
            }
            let Some(method) = method_name(sig) else {
                continue;
            };
            if method == name {
                continue;
            }
            let list = if static_part {
                &mut statics
            } else {
                &mut methods
            };
            if !list.contains(&method) {
                list.push(method);
            }
        }
        out.push(
            json!({"name": name, "methods": methods, "statics": statics, "constants": constants}),
        );
    }
    out
}

#[test]
fn rewrite_phase3_c4() {
    aztek_init();

    let spec = reference_classes();
    assert_eq!(spec.len(), 65, "the reference has 65 OpenMayaUI classes");
    let spec_json = serde_json::to_string(&spec).unwrap();

    let script = format!(
        r#"
import json
import maya.OpenMayaUI as ui

spec = {spec_json}
missing_classes = []
missing_methods = []
missing_statics = []
missing_constants = []
backed = []
for entry in spec:
    name = entry["name"]
    cls = getattr(ui, name, None)
    if not isinstance(cls, type):
        missing_classes.append(name)
        continue
    for method in entry["methods"]:
        if not callable(getattr(cls, method, None)):
            missing_methods.append(name + "." + method)
    for method in entry["statics"]:
        if not callable(getattr(cls, method, None)):
            missing_statics.append(name + "." + method)
    for constant in entry["constants"]:
        if not hasattr(cls, constant):
            missing_constants.append(name + "." + constant)
    for base in cls.__mro__:
        module = getattr(base, "__module__", "") or ""
        if module.startswith("aztek.api.") or module.startswith("maya.api."):
            backed.append(name + " <- " + base.__name__ + "@" + module)
            break

checks = {{
    "M3dView": "o = ui.M3dView(); assert o.className() == 'M3dView'; assert isinstance(o.portWidth(), int); assert ui.M3dView.numberOf3dViews() >= 0",
    "MCharBuffer": "o = ui.MCharBuffer(); assert o.ptr() == 0 and o.size() == 0",
    "MCursor": "o = ui.MCursor(); assert (o == o) and not (o != o)",
    "MDeviceChannel": "o = ui.MDeviceChannel(); assert o.name() is not None and o.numChildren() == 0",
    "MDeviceState": "o = ui.MDeviceState(); o.setDevicePosition(3); assert o.devicePosition() == 3 and not o.isNull()",
    "MDrawData": "o = ui.MDrawData(); assert o.className() == 'MDrawData' and o.geometry() is None",
    "MDrawInfo": "o = ui.MDrawInfo(); o.setMultiPath(2); assert o.multiPath() == 2 and o.className() == 'MDrawInfo'",
    "MDrawRequest": "o = ui.MDrawRequest(); o.setView(1); assert o.view() == 1 and o.className() == 'MDrawRequest'",
    "MDrawRequestQueue": "o = ui.MDrawRequestQueue(); assert o.isEmpty() is False; o.add(1); assert o.className() == 'MDrawRequestQueue'",
    "MDrawTraversal": "o = ui.MDrawTraversal(); o.setLeafLevelCulling(True); assert o.leafLevelCulling() is True",
    "MEvent": "o = ui.MEvent(); o.setPosition(3, 4); assert o.getPosition() == (3, 4); o.setModifiers(5); assert o.isModifierShift() and o.isModifierControl()",
    "MExternalDropCallback": "o = ui.MExternalDropCallback(); cid = o.addCallback(lambda *a: None); assert o.externalDropCallback(True, 'x', None) == o.kMayaDefault; assert o.removeCallback(cid)",
    "MExternalDropData": "o = ui.MExternalDropData(text='hi', urls=['a'], formats=['text/plain']); assert o.hasText() and o.text() == 'hi' and o.hasFormat('text/plain')",
    "MFeedbackLine": "ui.MFeedbackLine.setShowFeedback(True); assert ui.MFeedbackLine.showFeedback() is True",
    "MGraphEditorInfo": "o = ui.MGraphEditorInfo(); assert o.isStackedViewportMode() is False and isinstance(o.getAnimCurveNodes(), list)",
    "MHWShaderSwatchGenerator": "assert ui.MHWShaderSwatchGenerator.createObj() is not None; assert ui.MHWShaderSwatchGenerator.getSwatchBackgroundColor() is not None",
    "MManipData": "o = ui.MManipData(); assert o.isSimple() is False and o.className() == 'MManipData'",
    "MMaterial": "o = ui.MMaterial(); assert o.materialIsTextured() is False and isinstance(o.defaultMaterial(), ui.MMaterial)",
    "MMaterialArray": "o = ui.MMaterialArray(); o.append(1); assert o.length() == 1 and o[0] == 1",
    "MObjectListFilter": "o = ui.MObjectListFilter(); o.setFilterType(o.kExclusionList); assert o.filterType() == o.kExclusionList; assert ui.MObjectListFilter.registerFilter('x', None) is not False",
    "MPanelCanvas": "o = ui.MPanelCanvas('panel'); assert o.isAutoRefresh() is False; o.setAutoRefresh(True); assert o.isAutoRefresh() is True",
    "MPanelCanvasInfo": "o = ui.MPanelCanvasInfo(); o.setViewportBounds(1, 2, 3, 4); assert o.getViewportBounds() == (1, 2, 3, 4)",
    "MProgressWindow": "ui.MProgressWindow.setProgressRange(0, 10); ui.MProgressWindow.setProgress(4); assert ui.MProgressWindow.progressMin() == 0 and ui.MProgressWindow.progressMax() == 10 and ui.MProgressWindow.progress() == 4",
    "MPx3dModelView": "o = ui.MPx3dModelView(); o.setMultipleDrawEnable(True); assert o.multipleDrawEnabled() is True",
    "MPxClientDeviceNode": "o = ui.MPxClientDeviceNode(); assert o.type() == 20 and o.clientType() == 0",
    "MPxContext": "o = ui.MPxContext(); o.setImage('a', 0); assert str(o.image(0)) == 'a'",
    "MPxContextCommand": "o = ui.MPxContextCommand(); assert o.syntax() is None and o.className() == 'MPxContextCommand'",
    "MPxControlCommand": "o = ui.MPxControlCommand(); o.setResult(1); assert o.className() == 'MPxControlCommand'",
    "MPxDragAndDropBehavior": "o = ui.MPxDragAndDropBehavior(); assert o.className() == 'MPxDragAndDropBehavior'",
    "MPxGlBuffer": "o = ui.MPxGlBuffer(); assert o.openFbo() is not None and o.className() == 'MPxGlBuffer'",
    "MPxHardwareShader": "o = ui.MPxHardwareShader(); assert o.type() == 9",
    "MPxHwShaderNode": "o = ui.MPxHwShaderNode(); assert o.type() == 10 and o.hasTransparency() is False",
    "MPxLocatorNode": "o = ui.MPxLocatorNode(); assert o.type() == 1 and o.isBounded() is False",
    "MPxManipContainer": "o = ui.MPxManipContainer(); assert o.isManipActive(0) is False",
    "MPxManipulatorNode": "o = ui.MPxManipulatorNode(); assert o.className() == 'MPxManipulatorNode'",
    "MPxMidiInputDevice": "o = ui.MPxMidiInputDevice(); assert o.nameAxes() == 0 and o.className() == 'MPxMidiInputDevice'",
    "MPxModelEditorCommand": "o = ui.MPxModelEditorCommand(); assert str(o.editorCommandName()) == '' and o.syntax() is None",
    "MPxPolyTweakUVInteractiveCommand": "o = ui.MPxPolyTweakUVInteractiveCommand(); assert o.isUndoable() is False",
    "MPxSelectionContext": "o = ui.MPxSelectionContext(); assert o.isSelecting() is False and o.className() == 'MPxSelectionContext'",
    "MPxSurfaceShapeUI": "o = ui.MPxSurfaceShapeUI(); assert o.className() == 'MPxSurfaceShapeUI'",
    "MPxTexContext": "o = ui.MPxTexContext(); assert o.className() == 'MPxTexContext'",
    "MPxThreadedDeviceNode": "o = ui.MPxThreadedDeviceNode(); assert o.type() == 21 and o.isLive() is False",
    "MPxToolCommand": "o = ui.MPxToolCommand(); assert o.doIt(1) is not None",
    "MPxUIControl": "assert ui.MPxUIControl.className() == 'MPxUIControl'",
    "MPxUITableControl": "o = ui.MPxUITableControl(); o.setNumberOfRows(3); assert o.numberOfRows() == 3",
    "MQtUtil": "assert str(ui.MQtUtil.toMString('x')) == 'x' and ui.MQtUtil.dpiScale(96) == 96",
    "MSelectInfo": "o = ui.MSelectInfo(); o.setHighestPriority(True); assert o.highestPriority() is True",
    "MTemplateContextCommand": "assert ui.MTemplateContextCommand.className() == 'MTemplateContextCommand' and callable(ui.MTemplateContextCommand.creator)",
    "MTemplateSelectionContext": "o = ui.MTemplateSelectionContext(); assert o.validGeometrySelected() is False",
    "MTextureEditorDrawInfo": "o = ui.MTextureEditorDrawInfo(); o.setDrawingFunction(2); assert o.drawingFunction() == 2",
    "MToolsInfo": "ui.MToolsInfo.resetDirtyFlag(); assert ui.MToolsInfo.isDirty() is False; ui.MToolsInfo.setDirtyFlag(); assert ui.MToolsInfo.isDirty() is True",
    "MUiMessage": "import maya.cmds as cmds; panel = (cmds.getPanel(type='modelPanel') or ['modelPanel4'])[0]; cid = ui.MUiMessage.add3dViewPreRenderMsgCallback(panel, lambda *a: None); assert cid > 0",
}}

# The manipulation function sets create a manipulator and report their MFn kind.
for name in ('MFnCircleSweepManip', 'MFnCurveSegmentManip', 'MFnDirectionManip', 'MFnDiscManip',
             'MFnDistanceManip', 'MFnFreePointTriadManip', 'MFnPointOnCurveManip',
             'MFnPointOnSurfaceManip', 'MFnRotateManip', 'MFnScaleManip', 'MFnStateManip', 'MFnToggleManip'):
    checks[name] = "o = ui.%s(); assert isinstance(o.type(), int); assert o.create() is not None" % name
checks["MFnManip3D"] = "o = ui.MFnManip3D(); o.setManipScale(2); assert o.manipScale() == 2 and isinstance(o.type(), int)"

behaviour_fail = []
for entry in spec:
    name = entry["name"]
    code = checks.get(name)
    if not code:
        behaviour_fail.append(name + ": no behaviour check")
        continue
    try:
        exec(code, {{"ui": ui, "__name__": "audit"}})
    except Exception as exc:
        behaviour_fail.append(name + ": " + type(exc).__name__ + ": " + str(exc))

extra = sorted(set(checks) - {{entry["name"] for entry in spec}})
for name in extra:
    behaviour_fail.append(name + ": check for a class not in the reference")

print(json.dumps({{
    "missing_classes": missing_classes,
    "missing_methods": missing_methods,
    "missing_statics": missing_statics,
    "missing_constants": missing_constants,
    "backed": backed,
    "behaviour_fail": behaviour_fail,
}}))
"#
    );

    let out = py(&script);
    let result: Value =
        serde_json::from_str(out.last().expect("the surface audit result")).unwrap();
    let mut failures = Vec::new();
    for key in [
        "missing_classes",
        "missing_methods",
        "missing_statics",
        "missing_constants",
        "backed",
        "behaviour_fail",
    ] {
        let items: Vec<&str> = result[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap())
            .collect();
        if !items.is_empty() {
            failures.push(format!("{key} ({}):\n{}", items.len(), items.join("\n")));
        }
    }
    assert!(
        failures.is_empty(),
        "OpenMayaUI surface audit failed:\n{}",
        failures.join("\n\n")
    );
}
