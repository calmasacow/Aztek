//! The Python API 1.0 dependency node function set: classes, flags, aliases, timers, UUIDs and external content.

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

fn dependency_node_members() {
    fresh();
    expect(
        r#"
print(om.MFnDependencyNode.kLocalDynamicAttr, om.MFnDependencyNode.kNormalAttr, om.MFnDependencyNode.kExtensionAttr, om.MFnDependencyNode.kInvalidAttr)
print(om.MFnDependencyNode.kTimerOff, om.MFnDependencyNode.kTimerOn, om.MFnDependencyNode.kTimerUninitialized, om.MFnDependencyNode.kTimerInvalidState)
print(om.MFnDependencyNode.kTimerMetric_callback, om.MFnDependencyNode.kTimerMetric_compute, om.MFnDependencyNode.kTimerMetric_dirty, om.MFnDependencyNode.kTimerMetric_draw, om.MFnDependencyNode.kTimerMetric_fetch, om.MFnDependencyNode.kTimerMetrics)
print(om.MFnDependencyNode.kTimerType_self, om.MFnDependencyNode.kTimerType_inclusive, om.MFnDependencyNode.kTimerType_count, om.MFnDependencyNode.kTimerTypes)
print(om.MFnDependencyNode.classification("transform"), om.MFnDependencyNode.classification("mesh"), om.MFnDependencyNode.classification("notANode") == "")
print(om.MFnDependencyNode.allocateFlag("plug"), om.MFnDependencyNode.allocateFlag("plug"))
print(om.MFnDependencyNode.deallocateFlag("plug", 1) is None, om.MFnDependencyNode.allocateFlag("plug"))
print(om.MFnDependencyNode.deallocateAllFlags("plug") is None, om.MFnDependencyNode.allocateFlag("plug"))
print(om.MFnDependencyNode.enableDGTiming(True) is None)
cmds.polyCube(n="box")
cmds.addAttr("box", ln="myAttr", at="double", dv=2.0)
sel = om.MSelectionList(); sel.add("box"); obj = om.MObject(); sel.getDependNode(0, obj)
fn = om.MFnDependencyNode(obj)
print(fn.name(), fn.uniqueName(), fn.hasUniqueName(), fn.parentNamespace() == "", fn.isTrackingEdits())
print(fn.attributeClass(fn.attribute("translate")), fn.attributeClass(fn.attribute("myAttr")), fn.attributeClass(om.MObject()))
print(fn.isNewAttribute(fn.attribute("translate")), fn.isNewAttribute(fn.attribute("myAttr")))
print(fn.reorderedAttribute(0).apiType() == fn.attribute(0).apiType())
print(fn.affectsAnimation(), fn.setAffectsAnimation() is None, fn.affectsAnimation())
print(fn.canBeWritten(), fn.setDoNotWrite(True) is None, fn.canBeWritten(), fn.setDoNotWrite(False) is None, fn.canBeWritten())
print(fn.setFlag(4, True) is None, fn.isFlagSet(4), fn.isFlagSet(5), fn.setFlag(4, False) is None, fn.isFlagSet(4))
print(fn.icon(), fn.setIcon("crate.png") is None, fn.icon())
print(fn.setLocked(True) is None, fn.isLocked(), fn.setLocked(False) is None, fn.isLocked())
u = om.MUuid(); u.generate(); print(fn.setUuid(u) is None, fn.uuid().asString() == u.asString())
print(fn.setAlias("shortAttr", "myAttr", fn.findPlug("myAttr")) is True)
print(fn.plugsAlias(fn.findPlug("myAttr")), fn.getPlugsAlias(fn.findPlug("myAttr"), None))
names = om.MStringArray(); print(fn.getAliasList(names) is None, list(names))
print(fn.getAliasAttr(False).apiType() == fn.attribute("myAttr").apiType())
print(fn.getPlugsAlias(fn.findPlug("translate"), None) == "")
print(fn.dgTimerQueryState(), fn.dgTimerOn() is None, fn.dgTimerQueryState(), fn.dgTimerOff() is None, fn.dgTimerQueryState(), fn.dgTimerReset() is None)
print(fn.dgTimer(om.MFnDependencyNode.kTimerMetric_compute, om.MFnDependencyNode.kTimerType_inclusive))
cbn = om.MStringArray(); cbv = om.MDoubleArray(); print(fn.dgCallbacks(om.MFnDependencyNode.kTimerType_self, cbn, cbv) is None, len(cbn), len(cbv))
cbi = om.MCallbackIdArray(); cbv2 = om.MDoubleArray(); print(fn.dgCallbackIds(om.MFnDependencyNode.kTimerType_self, "cb", cbi, cbv2) is None, len(cbi), len(cbv2))
print(fn.metadata(), fn.setMetadata(None) is None, fn.deleteMetadata() is None)
err = om.MStringArray(); print(fn.validateMetadata(err) is None, list(err))
affected = om.MObjectArray(); print(fn.getAffectedByAttributes(fn.attribute("myAttr"), affected) is None, len(affected))
content = [("x", "y")]; print(fn.getExternalContent(content) is None, content)
content2 = [("x", "y")]; print(fn.addExternalContentForFileAttr(content2, fn.attribute("myAttr")) is None, content2)
print(fn.setExternalContent([]) is None, fn.setExternalContentForFileAttr(fn.attribute("myAttr"), []) is None)
"#,
        &[
            "1 2 3 4",
            "0 1 2 3",
            "0 1 2 3 4 9",
            "0 1 2 3",
            "drawdb/geometry/transform drawdb/geometry/mesh True",
            "1 2",
            "True 1",
            "True 1",
            "True",
            "box box True True False",
            "2 1 4",
            "False True",
            "True",
            "False True True",
            "True True False True True",
            "True True False True False",
            " True crate.png",
            "True True True False",
            "True True",
            "True",
            " False",
            "True ['shortAttr']",
            "True",
            "False",
            "2 True 1 True 0 True",
            "0.0",
            "True 0 0",
            "True 0 0",
            "None True True",
            "True ['']",
            "True 0",
            "True []",
            "True []",
            "True True",
        ],
    );
}

#[test]
fn python_api_mfndependencynode() {
    aztek_init();
    dependency_node_members();
}
