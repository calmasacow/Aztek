//! The Python API 1.0 MGlobal: the selection, masks, option variables, model membership and the script calls.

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

fn run(src: &str) -> Vec<String> {
    log();
    let c = CString::new(src).unwrap();
    aztek_python(c.as_ptr());
    log().into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect()
}

fn fresh() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\ncmds.newScene()", &[]);
}

#[test]
fn python_api_mglobal_members() {
    aztek_init();
    fresh();
    expect(
        r#"
import os
os.makedirs("build", exist_ok=True)
print(om.MGlobal.kSelectRootMode, om.MGlobal.kSelectLeafMode, om.MGlobal.kSelectTemplateMode, om.MGlobal.kSurfaceSelectMethod, om.MGlobal.kWireframeSelectMethod, om.MGlobal.kHighIdlePriority, om.MGlobal.kLowIdlePriority, om.MGlobal.kVeryLowIdlePriority)
cmds.polyCube(n="box"); cmds.polySphere(n="ball")
sel = om.MSelectionList(); sel.add("box"); sel.add("ball")
om.MGlobal.selectCommand(sel)
active = om.MSelectionList(); om.MGlobal.getActiveSelectionList(active); print(active.length())
print(om.MGlobal.isSelected("box"), om.MGlobal.isSelected("nope"))
om.MGlobal.unselectByName("ball"); a2 = om.MSelectionList(); om.MGlobal.getActiveSelectionList(a2); print(a2.length())
om.MGlobal.select("ball", None, om.MGlobal.kAddToList); a3 = om.MSelectionList(); om.MGlobal.getActiveSelectionList(a3); print("ball" in a3.getSelectionStrings())
o = om.MObject(); s2 = om.MSelectionList(); s2.add("box"); s2.getDependNode(0, o)
om.MGlobal.unselect(o); a4 = om.MSelectionList(); om.MGlobal.getActiveSelectionList(a4); print(a4.length())
print(om.MGlobal.selectionMode(), om.MGlobal.kSelectObjectMode)
om.MGlobal.setSelectionMode(om.MGlobal.kSelectComponentMode); print(om.MGlobal.selectionMode())
om.MGlobal.setSelectionMode(om.MGlobal.kSelectObjectMode)
om.MGlobal.setObjectSelectionMask(om.MSelectionMask(["polymesh"])); m = om.MGlobal.objectSelectionMask(); print(m.intersects(om.MSelectionMask(["polymesh"])))
om.MGlobal.setComponentSelectionMask(om.MSelectionMask(["vertex"])); cm = om.MGlobal.componentSelectionMask(); print(cm.intersects(om.MSelectionMask(["vertex"])))
om.MGlobal.setAnimSelectionMask(om.MSelectionMask(["animCurve"])); print(om.MGlobal.animSelectionMask().intersects(om.MSelectionMask(["animCurve"])))
om.MGlobal.setMiscSelectionMask(om.MSelectionMask(["imagePlane"])); print(om.MGlobal.miscSelectionMask().intersects(om.MSelectionMask(["imagePlane"])))
print(om.MGlobal.selectionMethod() == om.MGlobal.kWireframeSelectMethod)
om.MGlobal.setTrackSelectionOrderEnabled(True); print(om.MGlobal.trackSelectionOrderEnabled()); om.MGlobal.setTrackSelectionOrderEnabled(False)
print(om.MGlobal.setOptionVarValue("mglobalInt", 7), om.MGlobal.optionVarExists("mglobalInt"), om.MGlobal.optionVarIntValue("mglobalInt"))
print(om.MGlobal.setOptionVarValue("mglobalDouble", 1.5), om.MGlobal.optionVarDoubleValue("mglobalDouble"))
print(om.MGlobal.setOptionVarValue("mglobalString", "hi"), om.MGlobal.optionVarStringValue("mglobalString"))
out = [0]; print(om.MGlobal.getOptionVarValue("mglobalInt", out), out[0])
out2 = [0.0]; print(om.MGlobal.getOptionVarValue("mglobalDouble", out2), out2[0])
out3 = [""]; print(om.MGlobal.getOptionVarValue("mglobalString", out3), out3[0])
print(om.MGlobal.getOptionVarValue("missingVar", [0]))
om.MGlobal.removeOptionVar("mglobalInt"); print(om.MGlobal.optionVarExists("mglobalInt"))
print(om.MGlobal.addToModel(o)); print(om.MGlobal.addToModelAt(o, om.MPoint(1, 2, 3)))
print(cmds.getAttr("box.tx"))
print(om.MGlobal.removeFromModel(o))
print(om.MGlobal.deleteNode(o)); print(cmds.objExists("box"))
print(om.MGlobal.currentToolContext().isNull())
print(om.MGlobal.viewFrame(5.0), cmds.currentTime(q=True))
print(om.MGlobal.setDisableStow(True), om.MGlobal.disableStow())
print(om.MGlobal.defaultErrorLogPathName(), om.MGlobal.errorLogPathName())
om.MGlobal.setErrorLogPathName("build/mglobal_test.log"); print(om.MGlobal.startErrorLogging(), om.MGlobal.errorLoggingIsOn(), om.MGlobal.doErrorLogEntry("one"))
print(om.MGlobal.stopErrorLogging(), om.MGlobal.errorLoggingIsOn())
print(om.MGlobal.closeErrorLog()); print(om.MGlobal.errorLogPathName())
om.MGlobal.resetToDefaultErrorLogPathName(); print(om.MGlobal.errorLogPathName())
print(om.MGlobal.isCustomVersion(), om.MGlobal.customVersionString(), om.MGlobal.customVersionMajor(), om.MGlobal.customVersionMinor(), om.MGlobal.customVersionClient(), om.MGlobal.customVersion())
print(om.MGlobal.isDefaultLanguage(), om.MGlobal.getUILanguage())
print(len(om.MGlobal.getAbsolutePathToResources()) > 0)
print(om.MGlobal.formatPythonError(Exception("bad"), "problem: %s"))
"#,
        &[
            "2 3 4 0 1 0 1 2",
            "2",
            "True False",
            "1",
            "True",
            "1",
            "0 0",
            "1",
            "True",
            "True",
            "True",
            "True",
            "True",
            "True",
            "True True 7",
            "True 1.5",
            "True hi",
            "True 7",
            "True 1.5",
            "True hi",
            "False",
            "False",
            "True",
            "True",
            "1.0",
            "False",
            "True",
            "False",
            "True",
            "True 5",
            "None True",
            "OpenMayaErrorLog OpenMayaErrorLog",
            "True True True",
            "True False",
            "True",
            "build/mglobal_test.log",
            "OpenMayaErrorLog",
            "False  0 0  0",
            "True en",
            "True",
            "problem: bad",
        ],
    );
    // Reporting an exception writes the traceback and leaves the script running.
    let caught = run(
        r#"print(om.MGlobal.callPythonFunction(lambda a, b: a + b, (2, 3)))
def boom():
    raise ValueError("boom")
try:
    boom()
except Exception:
    om.MGlobal.catchAndReportPythonException()
print("caught")
"#,
    );
    assert_eq!(caught, vec!["5".to_string(), "caught".to_string()]);
    expect(
        r#"cmds.polyCube(n="setObj"); cmds.sets("setObj", n="mySet")
s3 = om.MSelectionList(); s3.add("setObj"); sets = om.MGlobal.getAssociatedSets(s3); print(sets.length() if hasattr(sets, "length") else len(sets))
hil = om.MSelectionList(); om.MGlobal.setHiliteList(s3); print(om.MGlobal.getHiliteList(hil), hil.length())
pre = om.MSelectionList(); om.MGlobal.setPreselectionHiliteList(s3); print(om.MGlobal.getPreselectionHiliteList(pre), pre.length())
rich = om.MRichSelection(); om.MGlobal.setRichSelection(rich.setSelection(s3)); gotr = om.MRichSelection(); om.MGlobal.getRichSelection(gotr); print(gotr.getSelection().length())
print(om.MGlobal.setDisplayCVs(s3, True))
print(om.MGlobal.selectFromScreen(1, 2))
open("mglobal_source.mel", "w").write("// a sourced file\n")
print(om.MGlobal.sourceFile("mglobal_source.mel"))
om.MGlobal.executeTaskOnIdle(lambda: None)
import os
os.remove("build/mglobal_test.log")
os.remove("mglobal_source.mel")
"#,
        &[
            "1",
            "None 1",
            "None 1",
            "1",
            "None",
            "False",
            "True",
        ],
    );
}
