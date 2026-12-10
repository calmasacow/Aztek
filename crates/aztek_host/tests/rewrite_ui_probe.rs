//! Scratch probe: dumps the current surface of the agent 5 classes. Not a deliverable.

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

#[test]
fn probe() {
    aztek_init();
    let classes = [
        "MAddRemoveAttrEdit", "MAtomic", "MAttributeIndex", "MAttributePattern", "MAttributePatternArray",
        "MAttributeSpec", "MAttributeSpecArray", "MAutoCLEvent", "MAutoCLKernel", "MAutoCLMem", "MBoundingBox",
        "MCacheConfigRuleRegistry", "MCacheFormatDescription", "MComputation", "MConnectDisconnectAttrEdit",
        "MCurveAttribute", "MCustomEvaluatorClusterNode", "MDAGDrawOverrideInfo", "MDoubleArray", "MEdit",
        "MEulerRotation", "MEvaluationGraph", "MEvaluationManager", "MEvaluationNode", "MEvaluationNodeIterator",
        "MExternalContentInfoTable", "MExternalContentLocationTable", "MFcurveEdit", "MFloatArray",
        "MGraphNodeIterator", "MIffFile", "MIffTag", "MImage", "MImageFileInfo", "MInt64Array", "MIntArray",
        "MMeshIntersector", "MMeshSmoothOptions", "MMutexLock", "MNurbsIntersector", "MOpenCLBuffer", "MOpenCLInfo",
        "MParentingEdit", "MPlane", "MPointOnMesh", "MProfilingScope", "MQuaternion", "MRampAttribute",
        "MRichSelection", "MScriptUtil", "MSetAttrEdit", "MSharedPtr", "MSpinLock", "MStreamUtils", "MTemplateAction",
        "MTemplateCommand", "MTemplateCreateNodeCommand", "MTesselationParams", "MThreadAsync", "MThreadPool",
        "MThreadUtils", "MTimer", "MTopologyClusterNode", "MTransformationMatrix", "MTrimBoundaryArray",
        "MUint64Array", "MUintArray", "MUniqueString", "MUuid", "MWeight", "MaterialInputData",
    ];
    let mut src = String::from("import maya.OpenMaya as om\n");
    for c in classes {
        src.push_str(&format!("print(\"### {c}\")\ntry:\n    print([n for n in dir(om.{c}) if not n.startswith('_')])\nexcept Exception as e:\n    print(\"MISSING\", e)\n"));
    }
    src.push_str("print('### MEdit MRO')\nprint([c.__name__ for c in om.MAddRemoveAttrEdit.__mro__])\n");
    src.push_str("print('### sigs')\nimport inspect\nfor c in ['MImage','MTransformationMatrix','MQuaternion','MEulerRotation','MScriptUtil','MMeshSmoothOptions','MRampAttribute','MCurveAttribute','MTemplateAction','MTemplateCommand','MTemplateCreateNodeCommand']:\n    print(c, getattr(om, c).__dict__.get('__doc__','')[:0] or [n for n in dir(om.__dict__[c]) if not n.startswith('_')])\n");
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    for (k, t) in log() {
        if k == 2 {
            println!("ERR {t}");
        } else if k == 3 {
            println!("{t}");
        }
    }
}
