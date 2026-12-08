//! The 1.0 node base: its scheduling constants, evaluation hooks and documented defaults.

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
fn python_api_mpxnode() {
    aztek_init();
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaMPx as mpx
print(mpx.MPxNode.kDefaultScheduling == mpx.MPxNode.kSerial, mpx.MPxNode.kSerialize == mpx.MPxNode.kSerial)
print(mpx.MPxNode.kGloballySerialize == mpx.MPxNode.kGloballySerial, mpx.MPxNode.kParallel != mpx.MPxNode.kSerial)
names = "getInternalValue setInternalValue internalArrayCount copyInternalData legalConnection legalDisconnection setDependentsDirty preEvaluation postEvaluation schedulingType getCacheSetup configCache transformInvalidationRange hasInvalidationRangeTransformation connectionMade connectionBroken dependsOn isPassiveOutput shouldSave passThroughToOne passThroughToMany type isTrackingTopology getFilesToArchive getExternalContent addExternalContentForFileAttr setExternalContentForFileAttr setExternalContent setExistWithoutInConnections existWithoutInConnections setExistWithoutOutConnections existWithoutOutConnections _setMPSafe _forceCache getInternalValueInContext setInternalValueInContext".split()
n = mpx.MPxNode()
print(all(callable(getattr(n, name, None)) for name in names), len(names))
print(n.type() == mpx.MPxNode.kDependNode, n.schedulingType() == mpx.MPxNode.kParallel, n.isAbstractClass(), n.isTrackingTopology())
print(n.setExistWithoutInConnections(False) is None, n.existWithoutInConnections())
print(n.setExistWithoutOutConnections(False) is None, n.existWithoutOutConnections())
out = [None]
print(n.dependsOn(None, None, out), out[0])
print(n.shouldSave(None, out), out[0])
print(n.legalConnection(None, None, True, out), out[0])
print(n.legalDisconnection(None, None, True, out), out[0])
print(n.passThroughToMany(None, om.MPlugArray()), n.isPassiveOutput(None))
print(n.getFilesToArchive().length(), n.getExternalContent(None) is None, n.setExternalContent(None) is None)
print(n.addExternalContentForFileAttr(None, None), n.setExternalContentForFileAttr(None, None))
print(n.getCacheSetup(None, None, None, None) is None, n.configCache(None, None) is None)
print(n.hasInvalidationRangeTransformation(), n.transformInvalidationRange(None, "range"))
print(n._setMPSafe(True) is None, isinstance(n._forceCache(om.MDGContext()), om.MDataBlock))
print(n.preEvaluation(om.MDGContext(), om.MEvaluationNode()) is None, n.postEvaluation(om.MDGContext(), om.MEvaluationNode(), 0) is None)
"#,
        &["True True","True True","True 36","True True False False","True False","True False","None False","None True","None True","None True","False False","0 True True","False False","True True","False range","True True","True True"],
    );
}
