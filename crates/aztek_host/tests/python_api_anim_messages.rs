//! The messages and API classes animation tools lean on: MAnimMessage with the keyframe deltas its callbacks are given,
//! MModelMessage, MConditionMessage, MUiMessage, MAnimUtil, MAnimCurveChange, the array data function sets, MUserData,
//! maya.OpenMayaRender, cacheEvaluator and $gToolBox. Python runs once per process, so one test walks through.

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
    let rest: Vec<String> = l.iter().filter(|(k, _)| *k != 3).map(|(k, t)| format!("[{k}] {t}")).collect();
    let got: Vec<String> = l.into_iter().filter(|(k, _)| *k == 3).map(|(_, t)| t).collect();
    assert_eq!(got, want, "running:\n{src}\nlog:\n{}", rest.join("\n"));
}

fn anim_messages() {
    expect(
        r#"
import maya.cmds as cmds
import maya.api.OpenMayaAnim as oma2
import maya.OpenMaya as om1
import maya.OpenMayaAnim as oma1
cmds.newScene()
cube = cmds.polyCube()[0]
cmds.setKeyframe(cube, attribute="tx", time=1, value=0)
curves, deltas = [], []

def on_curves(objs, cd):
    curves.append(sorted(om1.MFnDependencyNode(o).name() for o in objs))

def on_keys(objs, cd):
    for i in range(objs.length()):
        o = objs[i]
        if o.hasFn(om1.MFn.kKeyframeDeltaAddRemove):
            f = oma1.MFnKeyframeDeltaAddRemove(o)
            deltas.append(("added" if f.deltaType() == f.kAdded else "removed", f.keyIndex(), f.time().asUnits(om1.MTime.uiUnit()), f.value()))
        elif o.hasFn(om1.MFn.kKeyframeDeltaMove):
            f = oma1.MFnKeyframeDeltaMove(o)
            deltas.append(("move", f.previousTime().asUnits(om1.MTime.uiUnit()), f.currentTime().asUnits(om1.MTime.uiUnit()), f.previousValue(), f.currentValue()))
        elif o.hasFn(om1.MFn.kKeyframeDeltaBreakdown):
            f = oma1.MFnKeyframeDeltaBreakdown(o)
            deltas.append(("breakdown", f.wasBreakdown(), f.isBreakdown()))
        assert o.hasFn(om1.MFn.kKeyframeDelta)
        assert om1.MFnDependencyNode(oma1.MFnKeyframeDelta(o).paramCurve()).name() == "pCube1_translateX"

c1 = oma1.MAnimMessage.addAnimCurveEditedCallback(on_curves)
c2 = oma1.MAnimMessage.addAnimKeyframeEditedCallback(on_keys)
cmds.setKeyframe(cube, attribute="tx", time=10, value=5)
cmds.keyframe(cube, attribute="tx", time=(10, 10), valueChange=7, absolute=True)
cmds.keyframe(cube, attribute="tx", time=(10, 10), timeChange=12, absolute=True)
cmds.keyframe(cube, attribute="tx", time=(12, 12), breakdown=True)
cmds.cutKey(cube, attribute="tx", time=(12, 12), clear=True)
print(curves[0], len(curves))
for d in deltas:
    print(d)
om1.MMessage.removeCallback(c1)
om1.MMessage.removeCallback(c2)
cmds.setKeyframe(cube, attribute="tx", time=20, value=1)
print(len(curves), len(deltas))
print(oma2.MAnimMessage.__name__, oma2.MAnimMessage.flushAnimKeyframeEditedCallbacks())
"#,
        &[
            "['pCube1_translateX'] 5",
            "('added', 1, 10.0, 5.0)",
            "('move', 10.0, 10.0, 5.0, 7.0)",
            "('move', 10.0, 12.0, 7.0, 7.0)",
            "('breakdown', False, True)",
            "('removed', 1, 12.0, 7.0)",
            "5 5",
            "MAnimMessage None",
        ],
    );
    // A callback on a node hears only the curves animating it.
    expect(
        r#"
cmds.newScene()
a = cmds.polyCube()[0]
b = cmds.polyCube()[0]
heard = []
sel = om1.MSelectionList()
sel.add(b)
obj = om1.MObject()
sel.getDependNode(0, obj)
cid = oma1.MAnimMessage.addNodeAnimKeyframeEditedCallback(obj, lambda objs, cd: heard.append(objs.length()))
cmds.setKeyframe(a, attribute="ty", time=1, value=1)
cmds.setKeyframe(b, attribute="ty", time=1, value=1)
print(heard)
om1.MMessage.removeCallback(cid)
"#,
        &["[1]"],
    );
}

fn model_condition_ui() {
    expect(
        r#"
import maya.api.OpenMaya as om
import maya.api.OpenMayaUI as omui2
import maya.OpenMayaUI as omui1
cmds.newScene()
log = []
ids = [
    om.MModelMessage.addBeforeDuplicateCallback(lambda cd: log.append("before " + cd), "x"),
    om.MModelMessage.addAfterDuplicateCallback(lambda cd: log.append("after %d" % len(cmds.ls("pCube*", type="transform")))),
    om.MModelMessage.addCallback(om.MModelMessage.kActiveListModified, lambda cd: log.append("selection")),
]
c = cmds.polyCube()[0]
cmds.duplicate(c)
cmds.select(c)
cmds.flushIdleQueue()
for l in log:
    print(l)
for i in ids:
    om.MMessage.removeCallback(i)
print("SomethingSelected" in om.MConditionMessage.getConditionNames(), om.MConditionMessage.getConditionState("SomethingSelected"))
states = []
cid = om1.MConditionMessage.addConditionCallback("SomethingSelected", lambda state, cd: states.append(state))
cmds.select(clear=True)
cmds.flushIdleQueue()
print(states)
om1.MMessage.removeCallback(cid)
r = omui2.MUiMessage.add3dViewPreRenderMsgCallback("modelPanel4", lambda panel, cd: None)
om.MMessage.removeCallback(r)
print(omui1.MUiMessage.__module__, omui2.MUiMessage.__name__)
try:
    omui2.MUiMessage.add3dViewPostRenderMsgCallback("outlinerPanel1", lambda panel, cd: None)
except RuntimeError as e:
    print("refused")
"#,
        &["before x", "after 2", "selection", "True True", "[False]", "aztek.OpenAztekUI MUiMessage", "refused"],
    );
}

fn anim_util_and_data() {
    expect(
        r#"
cmds.newScene()
c = cmds.polyCube()[0]
cmds.setKeyframe(c, attribute="rx", time=1, value=0)
cmds.setKeyframe(c, attribute="rx", time=5, value=90)
d = cmds.polyCube()[0]
cmds.setDrivenKeyframe(d + ".tz", currentDriver=c + ".tx", driverValue=0, value=0)
sel = om.MSelectionList().add(c).add(d)
cobj, dobj = sel.getDependNode(0), sel.getDependNode(1)
print(oma2.MAnimUtil.isAnimated(cobj), oma2.MAnimUtil.isAnimated(om.MSelectionList().add("persp").getDependNode(0)))
print([p.name() for p in oma2.MAnimUtil.findAnimatedPlugs(cobj)])
fn = om.MFnDependencyNode(cobj)
rx = fn.findPlug("rotateX", False)
print([om.MFnDependencyNode(o).name() for o in oma2.MAnimUtil.findAnimation(rx)])
curves, drivers = oma2.MAnimUtil.findSetDrivenKeyAnimation(om.MFnDependencyNode(dobj).findPlug("translateZ", False))
print(len(curves), [p.name() for p in drivers])
plugs = om1.MPlugArray()
print(oma1.MAnimUtil.findAnimatedPlugs(om1.MObject(cobj), plugs, False), plugs.length())

curve = oma2.MFnAnimCurve(rx)
change = oma2.MAnimCurveChange()
import math
curve.setValue(1, math.radians(45.0), change)
curve.addKey(om.MTime(9.0, om.MTime.uiUnit()), math.radians(10.0), change=change)
rx_keys = lambda: [round(v, 6) for v in cmds.keyframe(c + ".rx", q=True, valueChange=True)]
print(rx_keys())
change.undoIt()
print(rx_keys())
change.redoIt()
print(rx_keys())

cmds.addAttr(c, longName="weights", dataType="doubleArray")
plug = fn.findPlug("weights", False)
made = om.MFnDoubleArrayData()
o = made.create([1.0, 2.5])
data = om.MFnDoubleArrayData(o)
print(list(data.array()), len(data))
made.set([3, 4, 5])
plug.setMObject(made.object())
print(cmds.getAttr(c + ".weights"))
ints = om.MFnIntArrayData()
ints.create([1, 2])
ints[1] = 7
print(list(ints.array()), ints.object().hasFn(om.MFn.kIntArrayData))
pts = om.MFnPointArrayData()
pts.create([om.MPoint(1, 2, 3)])
print(pts[0].x, pts.length())
u = om.MUserData(True)
print(u.deleteAfterUse(), om1.MUserData().deleteAfterUse())
"#,
        &[
            "True False",
            "['pCube1.rotateX']",
            "['pCube1_rotateX']",
            "1 ['pCube1.translateX']",
            "True 1",
            "[0.0, 45.0, 10.0]",
            "[0.0, 90.0]",
            "[0.0, 45.0, 10.0]",
            "[1.0, 2.5] 2",
            "[3.0, 4.0, 5.0]",
            "[1, 7] True",
            "1.0 1",
            "True False",
        ],
    );
}

fn render_cache_toolbox() {
    expect(
        r#"
import maya.OpenMayaRender as omr1
import maya.api.OpenMayaRender as omr2
import maya.mel as mel
print(omr1.MRenderer is omr2.MRenderer, omr1.MDrawRegistry is omr2.MDrawRegistry, omr1.MHardwareRenderer.__name__)
print(cmds.cacheEvaluator(q=True, cacheFillMode=True), cmds.cacheEvaluator(q=True, cachedFrames=True), cmds.cacheEvaluator(q=True, safeMode=True))
cmds.cacheEvaluator(cacheFillMode="synchronous", safeMode=False)
print(cmds.cacheEvaluator(q=True, cacheFillMode=True), cmds.cacheEvaluator(q=True, safeMode=True))
cmds.cacheEvaluator(flushCache="destroy")
print(mel.eval("global string $gToolBox; $gToolBox = $gToolBox;"))
"#,
        &["False False MHardwareRenderer", "asynchronous [] True", "synchronous False", "ToolBox"],
    );
}

#[test]
fn python_api_anim_messages() {
    aztek_init();
    anim_messages();
    model_condition_ui();
    anim_util_and_data();
    render_cache_toolbox();
}
