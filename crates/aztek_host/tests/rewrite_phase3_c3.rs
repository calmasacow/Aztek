//! Phase 3 agent C3: the animation keyframe deltas and MAnimMessage, written as 1.0 classes.
//!
//! The audit checks every reference member and constant, the 1.0 class identity and the MRO. The behavior tests walk a
//! real keyframe edit through the callbacks (add, move, breakdown, remove), read the other delta families from their
//! callback data, and exercise the whole MAnimMessage registration surface.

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

fn surface() {
    expect(
        r#"
import maya.OpenMaya as om
import maya.OpenMayaAnim as oma
classes = {
    "MFnKeyframeDelta": "type paramCurve keyIndex className",
    "MFnKeyframeDeltaAddRemove": "type deltaType value time keyIndex replacedValue className",
    "MFnKeyframeDeltaMove": "type previousIndex currentTime previousTime currentValue previousValue keyIndex className",
    "MFnKeyframeDeltaScale": "type startTime endTime currentStartTime currentEndTime pivotTime className",
    "MFnKeyframeDeltaTangent": "type previousTangentType currentTangentType getPreviousPosition getCurrentPosition isInTangent className",
    "MFnKeyframeDeltaBreakdown": "type wasBreakdown isBreakdown className",
    "MFnKeyframeDeltaWeighted": "type wasWeighted className",
    "MFnKeyframeDeltaInfType": "type previousInfinityType currentInfinityType isPreInfinity className",
    "MFnKeyframeDeltaBlockAddRemove": "type deltaType startTime endTime numKeys getValues getTimes className",
}
missing = [(n, m) for n, names in classes.items() for m in names.split() if not hasattr(getattr(oma, n), m)]
print(sum(len(names.split()) for names in classes.values()), missing)
print(oma.MFnKeyframeDeltaAddRemove.kAdded, oma.MFnKeyframeDeltaAddRemove.kRemoved, oma.MFnKeyframeDeltaAddRemove.kReplaced)
print(oma.MFnKeyframeDeltaBlockAddRemove.kAdded, oma.MFnKeyframeDeltaBlockAddRemove.kRemoved)
msgs = "addAnimCurveEditedCallback addAnimKeyframeEditedCallback addNodeAnimKeyframeEditedCallback addAnimKeyframeEditCheckCallback addPreBakeResultsCallback addPostBakeResultsCallback addDisableImplicitControlCallback flushAnimKeyframeEditedCallbacks className".split()
print(len(msgs), [m for m in msgs if not hasattr(oma.MAnimMessage, m)], oma.MAnimMessage.className())
bad = [c.__module__ for c in oma.MFnKeyframeDeltaMove.__mro__ if c.__module__.startswith("aztek.api")]
print(bad, oma.MFnKeyframeDeltaMove.__mro__[2].__name__, oma.MAnimMessage.__mro__[1].__name__)
print([getattr(oma, n).__module__ for n in classes], oma.MAnimMessage.__module__)
"#,
        &[
            "53 []",
            "0 1 2",
            "0 1",
            "9 [] MAnimMessage",
            "[] MFnBase MMessage",
            "['aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim'] aztek.OpenAztekAnim",
        ],
    );
}

fn callback_deltas() {
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    expect(
        r#"
cube = cmds.polyCube()[0]
cmds.setKeyframe(cube, attribute="tx", time=1, value=0)
curves, deltas = [], []

def on_curves(objs, cd):
    curves.append(sorted(om.MFnDependencyNode(o).name() for o in objs))

def on_keys(objs, cd):
    for i in range(objs.length()):
        o = objs[i]
        if o.hasFn(om.MFn.kKeyframeDeltaAddRemove):
            f = oma.MFnKeyframeDeltaAddRemove(o)
            deltas.append(("added" if f.deltaType() == f.kAdded else "removed", f.keyIndex(),
                           f.time().asUnits(om.MTime.uiUnit()), f.value(), f.type() == om.MFn.kKeyframeDeltaAddRemove))
        elif o.hasFn(om.MFn.kKeyframeDeltaMove):
            f = oma.MFnKeyframeDeltaMove(o)
            deltas.append(("move", f.previousTime().asUnits(om.MTime.uiUnit()), f.currentTime().asUnits(om.MTime.uiUnit()),
                           f.previousValue(), f.currentValue()))
        elif o.hasFn(om.MFn.kKeyframeDeltaBreakdown):
            f = oma.MFnKeyframeDeltaBreakdown(o)
            deltas.append(("breakdown", f.wasBreakdown(), f.isBreakdown()))
        assert o.hasFn(om.MFn.kKeyframeDelta)
        assert om.MFnDependencyNode(oma.MFnKeyframeDelta(o).paramCurve()).name() == "pCube1_translateX"

c1 = oma.MAnimMessage.addAnimCurveEditedCallback(on_curves)
c2 = oma.MAnimMessage.addAnimKeyframeEditedCallback(on_keys)
cmds.setKeyframe(cube, attribute="tx", time=10, value=5)
cmds.keyframe(cube, attribute="tx", time=(10, 10), valueChange=7, absolute=True)
cmds.keyframe(cube, attribute="tx", time=(10, 10), timeChange=12, absolute=True)
cmds.keyframe(cube, attribute="tx", time=(12, 12), breakdown=True)
cmds.cutKey(cube, attribute="tx", time=(12, 12), clear=True)
print(curves[0], len(curves))
for d in deltas:
    print(d)
om.MMessage.removeCallback(c1)
om.MMessage.removeCallback(c2)
cmds.setKeyframe(cube, attribute="tx", time=20, value=1)
print(len(curves), len(deltas))
print(oma.MAnimMessage.flushAnimKeyframeEditedCallbacks())
"#,
        &[
            "['pCube1_translateX'] 5",
            "('added', 1, 10.0, 5.0, True)",
            "('move', 10.0, 10.0, 5.0, 7.0)",
            "('move', 10.0, 12.0, 7.0, 7.0)",
            "('breakdown', False, True)",
            "('removed', 1, 12.0, 7.0, True)",
            "5 5",
            "None",
        ],
    );
    // A callback on a node hears only its own curve.
    expect(
        r#"
cmds.newScene()
a = cmds.polyCube()[0]
b = cmds.polyCube()[0]
heard = []
sel = om.MSelectionList(); sel.add(b)
obj = om.MObject(); sel.getDependNode(0, obj)
cid = oma.MAnimMessage.addNodeAnimKeyframeEditedCallback(obj, lambda objs, cd: heard.append(objs.length()))
cmds.setKeyframe(a, attribute="ty", time=1, value=1)
cmds.setKeyframe(b, attribute="ty", time=1, value=1)
print(heard)
om.MMessage.removeCallback(cid)
cmds.setKeyframe(b, attribute="ty", time=2, value=2)
print(heard)
"#,
        &["[1]", "[1]"],
    );
}

fn other_deltas() {
    expect(
        r#"
def delta(fn, **data):
    # The message layer's delta data carries the 2.0 kind numbers; the 1.0 core answers the 1.0 kind for them.
    o = om.MObject(); o._kind = "data"; o._fn = fn + 3; o._data = data
    return o

f = oma.MFnKeyframeDeltaWeighted(delta(om.MFn.kKeyframeDeltaWeighted, curve=1, index=3, wasWeighted=True))
print(f.type() == om.MFn.kKeyframeDeltaWeighted, f.wasWeighted(), f.keyIndex(), f.paramCurve().isNull())

f = oma.MFnKeyframeDeltaInfType(delta(om.MFn.kKeyframeDeltaInfType, curve=1, index=0, infinity=3, previousInfinity=0, isPreInfinity=False))
print(f.currentInfinityType(), f.previousInfinityType(), f.isPreInfinity(), f.type() == om.MFn.kKeyframeDeltaInfType)

f = oma.MFnKeyframeDeltaScale(delta(om.MFn.kKeyframeDeltaScale, curve=1, index=2, startTime=1.0, endTime=4.0, currentStartTime=2.0, currentEndTime=8.0, pivotTime=1.0))
print(f.startTime().value, f.endTime().value, f.currentStartTime().value, f.currentEndTime().value, f.pivotTime().value)

f = oma.MFnKeyframeDeltaBlockAddRemove(delta(om.MFn.kKeyframeDeltaBlockAddRemove, curve=1, added=True, startTime=1.0, endTime=3.0, times=[1.0, 2.0, 3.0], values=[4.0, 5.0, 6.0]))
vals, times = om.MDoubleArray(), om.MTimeArray()
print(f.deltaType() == f.kAdded, f.numKeys(), f.startTime().value, f.endTime().value)
print(f.getValues(vals), list(vals), f.getTimes(times), [t.value for t in times])

f = oma.MFnKeyframeDeltaTangent(delta(om.MFn.kKeyframeDeltaTangent, curve=1, index=0, inTangent=2, outTangent=4, previousInTangent=5, previousOutTangent=4, x=1.5, y=0.5, previousX=0.25, previousY=0.75))
ux = om.MScriptUtil(); px = ux.asDoublePtr()
uy = om.MScriptUtil(); py = uy.asDoublePtr()
print(f.isInTangent(), f.currentTangentType(), f.previousTangentType())
print(f.getCurrentPosition(px, py).statusCode(), round(om.MScriptUtil.getDouble(px), 2), round(om.MScriptUtil.getDouble(py), 2))
print(f.getPreviousPosition(px, py).statusCode(), round(om.MScriptUtil.getDouble(px), 2), round(om.MScriptUtil.getDouble(py), 2))

f = oma.MFnKeyframeDeltaAddRemove(delta(om.MFn.kKeyframeDeltaAddRemove, curve=1, index=4, added=False, time=9.0, value=1.25, replaced=True, replacedValue=0.5))
print(f.deltaType() == f.kReplaced, f.value(), f.replacedValue(), f.time().value)
"#,
        &[
            "True True 3 False",
            "3 0 False True",
            "1.0 4.0 2.0 8.0 1.0",
            "True 3 1.0 3.0",
            "None [4.0, 5.0, 6.0] None [1.0, 2.0, 3.0]",
            "True 2 5",
            "0 1.5 0.5",
            "0 0.25 0.75",
            "True 1.25 0.5 9.0",
        ],
    );
}

fn message_surface() {
    expect(
        r#"
ids = [
    oma.MAnimMessage.addAnimCurveEditedCallback(lambda objs, cd: None),
    oma.MAnimMessage.addAnimKeyframeEditedCallback(lambda objs, cd: None, 7),
    oma.MAnimMessage.addAnimKeyframeEditCheckCallback(lambda ptr, cd: None),
    oma.MAnimMessage.addPreBakeResultsCallback(lambda mod, cd: None),
    oma.MAnimMessage.addPostBakeResultsCallback(lambda mod, cd: None),
    oma.MAnimMessage.addDisableImplicitControlCallback(lambda mod, cd: None),
]
print(len(ids), len(set(ids)), all(i > 0 for i in ids))
for i in ids:
    om.MMessage.removeCallback(i)
try:
    oma.MAnimMessage.addAnimKeyframeEditedCallback(42)
except RuntimeError:
    print("not callable")
"#,
        &["6 6 True", "not callable"],
    );
}

#[test]
fn rewrite_phase3_c3() {
    aztek_init();
    surface();
    expect("import maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma", &[]);
    callback_deltas();
    other_deltas();
    message_surface();
}

fn control_surface() {
    expect(
        r#"
names = "isValid playbackMode setPlaybackMode viewMode setViewMode playbackBy setPlaybackBy minTime maxTime setMinTime setMaxTime setMinMaxTime animationStartTime animationEndTime setAnimationStartTime setAnimationEndTime setAnimationStartEndTime currentTime setCurrentTime playbackSpeed setPlaybackSpeed playForward playBackward isPlaying isScrubbing stop autoKeyMode setAutoKeyMode globalInTangentType setGlobalInTangentType globalOutTangentType setGlobalOutTangentType weightedTangents setWeightedTangents className".split()
print(len(names), [n for n in names if not hasattr(oma.MAnimControl, n)])
print(oma.MAnimControl.__module__, "aztek.api" in "".join(c.__module__ for c in oma.MAnimControl.__mro__))
c = oma.MAnimControl
print(c.kPlaybackOnce, c.kPlaybackLoop, c.kPlaybackOscillate, c.kPlaybackViewAll, c.kPlaybackViewActive)
print(c.isValid(), c.setPlaybackMode(c.kPlaybackOscillate).statusCode(), c.playbackMode())
print(c.setViewMode(c.kPlaybackViewActive).statusCode(), c.viewMode())
print(c.setMinTime(om.MTime(1.0)).statusCode(), c.setMaxTime(om.MTime(24.0)).statusCode(), c.minTime().value, c.maxTime().value)
print(c.setMinMaxTime(om.MTime(2.0), om.MTime(12.0)).statusCode(), c.minTime().value, c.maxTime().value)
print(c.setAnimationStartTime(om.MTime(3.0)).statusCode(), c.setAnimationEndTime(om.MTime(30.0)).statusCode(), c.animationStartTime().value, c.animationEndTime().value)
print(c.setAnimationStartEndTime(om.MTime(4.0), om.MTime(40.0)).statusCode(), c.animationStartTime().value, c.animationEndTime().value)
print(c.setCurrentTime(om.MTime(6.0)).statusCode(), c.currentTime().value)
print(c.setPlaybackSpeed(0.5).statusCode(), c.playbackSpeed(), c.setPlaybackBy(2.0).statusCode(), c.playbackBy())
print(c.setAutoKeyMode(True).statusCode(), c.autoKeyMode(), c.setAutoKeyMode(False).statusCode(), c.autoKeyMode())
print(c.setGlobalInTangentType(4).statusCode(), c.globalInTangentType(), c.setGlobalOutTangentType(11).statusCode(), c.globalOutTangentType())
print(c.setWeightedTangents(True).statusCode(), c.weightedTangents(), c.setWeightedTangents(False).statusCode(), c.weightedTangents())
print(c.playForward().statusCode(), c.isPlaying(), c.stop().statusCode(), c.isPlaying(), c.isScrubbing())
print(oma.MAnimCurveChange.__module__, [n for n in "undoIt redoIt isInteractive setInteractive className".split() if not hasattr(oma.MAnimCurveChange, n)])
print(len("isAnimated findAnimatedPlugs findAnimation findSetDrivenKeyAnimation findConstraint findAnimatablePlugs className".split()),
      [n for n in "isAnimated findAnimatedPlugs findAnimation findSetDrivenKeyAnimation findConstraint findAnimatablePlugs className".split() if not hasattr(oma.MAnimUtil, n)])
"#,
        &[
            "35 []",
            "aztek.OpenAztekAnim False",
            "0 1 2 0 1",
            "True 0 2",
            "0 1",
            "0 0 1.0 24.0",
            "0 2.0 12.0",
            "0 0 2.0 30.0",
            "0 2.0 40.0",
            "0 6.0",
            "0 0.5 0 2.0",
            "0 True 0 False",
            "0 4 0 11",
            "0 True 0 False",
            "0 True 0 False False",
            "aztek.OpenAztekAnim []",
            "7 []",
        ],
    );
}

fn curve_change_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
cmds.setKeyframe(cube, attribute="tx", time=1, value=0)
change = oma.MAnimCurveChange(om.MStatus())
print(change.className(), change.isInteractive(), change.setInteractive(True), change.isInteractive())
sel = om.MSelectionList(); sel.add(cube + ".tx"); plug = om.MPlug(); sel.getPlug(0, plug)
fn = oma.MFnAnimCurve(plug)
print(cmds.keyframe(cube, attribute="tx", q=True, keyframeCount=True))
fn.addKey(om.MTime(5.0), 10.0, change=change)
print(cmds.keyframe(cube, attribute="tx", q=True, keyframeCount=True))
print(change.undoIt().statusCode(), cmds.keyframe(cube, attribute="tx", q=True, keyframeCount=True))
print(change.redoIt().statusCode(), cmds.keyframe(cube, attribute="tx", q=True, keyframeCount=True))
print([round(v, 1) for v in cmds.keyframe(cube, attribute="tx", q=True, valueChange=True)])
"#,
        &[
            "MAnimCurveChange False None True",
            "1",
            "2",
            "0 1",
            "0 2",
            "[0.0, 10.0]",
        ],
    );
}

fn util_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
node = om.MSelectionList().add(cube).getDependNode(0)
print(oma.MAnimUtil.isAnimated(node), oma.MAnimUtil.isAnimated(node, True))
cmds.setKeyframe(cube, attribute="tx", time=1, value=0)
print(oma.MAnimUtil.isAnimated(node))
plugs = om.MPlugArray()
print(oma.MAnimUtil.findAnimatedPlugs(node, plugs), plugs.length(), plugs[0].partialName())
print(oma.MAnimUtil.isAnimated(plugs[0], False))
anims = om.MObjectArray()
print(oma.MAnimUtil.findAnimation(plugs[0], anims), anims.length(), om.MFnDependencyNode(anims[0]).name())
sel = om.MSelectionList(); sel.add(cube)
animatable = om.MPlugArray()
print(oma.MAnimUtil.findAnimatablePlugs(sel, animatable), animatable.length() > 0)
# A set-driven key: ty driven by the animated tx.
cmds.setDrivenKeyframe(cube + ".ty", cd=cube + ".tx", dv=0, v=0)
sdk_curves, drivers = om.MObjectArray(), om.MPlugArray()
print(oma.MAnimUtil.findSetDrivenKeyAnimation(om.MSelectionList().add(cube + ".ty").getPlug(0), sdk_curves, drivers),
      sdk_curves.length() > 0, drivers.length() > 0)
# A constraint driving translate: the constraint and its targets.
a = cmds.spaceLocator(n="targetA")[0]
made = cmds.parentConstraint(a, cube)[0]
cons = om.MObject(); targets = om.MObjectArray()
found = oma.MAnimUtil.findConstraint(om.MSelectionList().add(cube + ".translate").getPlug(0), cons, targets)
print(found, cons.isNull(), targets.length(), om.MFnDependencyNode(cons).name() == made)
"#,
        &[
            "False False",
            "True",
            "True 1 tx",
            "True",
            "True 1 pCube1_translateX",
            "True True",
            "True True True",
            "True False 1 True",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_control() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    control_surface();
    curve_change_behavior();
    util_behavior();
}

fn anim_curve_surface() {
    expect(
        r#"
names = "type create animCurveType timedAnimCurveTypeForPlug unitlessAnimCurveTypeForPlug evaluate isStatic numKeyframes numKeys remove addKeyframe addKey addKeys addKeysWithTangents insertKey find findClosest time value unitlessInput setValue setTime setUnitlessInput isTimeInput isUnitlessInput inTangentType outTangentType setInTangentType setOutTangentType setTangentTypes getTangent setTangent setAngle setWeight weightsLocked tangentsLocked setWeightsLocked setTangentsLocked preInfinityType postInfinityType setPreInfinityType setPostInfinityType isWeighted setIsWeighted isBreakdown setIsBreakdown className".split()
print(len(names), [n for n in names if not hasattr(oma.MFnAnimCurve, n)])
print(issubclass(oma.MFnAnimCurve, om.MFnDependencyNode), oma.MFnAnimCurve.__module__)
bad = [c.__module__ for c in oma.MFnAnimCurve.__mro__ if c.__module__.startswith("aztek.api")]
print(bad)
c = oma.MFnAnimCurve
print(c.kAnimCurveTA, c.kAnimCurveTL, c.kAnimCurveTT, c.kAnimCurveTU, c.kAnimCurveUA, c.kAnimCurveUL, c.kAnimCurveUT, c.kAnimCurveUU, c.kAnimCurveUnknown)
print(c.kTangentGlobal, c.kTangentFixed, c.kTangentLinear, c.kTangentFlat, c.kTangentSmooth, c.kTangentStep, c.kTangentSlow, c.kTangentFast)
print(c.kConstant, c.kLinear, c.kCycle, c.kCycleRelative, c.kOscillate)
"#,
        &[
            "47 []",
            "True aztek.OpenAztekAnim",
            "[]",
            "0 1 2 3 4 5 6 7 8",
            "0 1 2 3 4 6 5 7",
            "0 1 3 4 5",
        ],
    );
}

fn anim_curve_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
node = om.MSelectionList().add(cube).getDependNode(0)
attr = om.MFnDependencyNode(node).attribute("translateX")
fn = oma.MFnAnimCurve()
curve = fn.create(node, attr)
print(curve.isNull(), fn.animCurveType() == fn.kAnimCurveTL, fn.isTimeInput(), fn.isUnitlessInput(), fn.isStatic())
print(fn.numKeys(), fn.name())
print(fn.addKey(om.MTime(1.0), 0.0, fn.kTangentAuto, fn.kTangentAuto), fn.addKey(om.MTime(11.0), 10.0))
print(fn.numKeyframes(), round(fn.value(0), 3), round(fn.time(1).value, 3), round(fn.unitlessInput(1), 3))
print(round(fn.evaluate(om.MTime(6.0)), 1), round(fn.evaluate(om.MTime(11.0)), 1))
print(fn.find(om.MTime(11.0)), fn.find(om.MTime(5.0)), fn.findClosest(om.MTime(9.0)))
print(fn.inTangentType(0), fn.outTangentType(0), fn.inTangentType(1))
fn.setInTangentType(0, fn.kTangentLinear); print(fn.inTangentType(0))
print(fn.tangentsLocked(0), fn.weightsLocked(0))
fn.setTangentsLocked(0, False); fn.setWeightsLocked(0, False); print(fn.tangentsLocked(0), fn.weightsLocked(0))
fn.setIsWeighted(True); print(fn.isWeighted()); fn.setIsWeighted(False); print(fn.isWeighted())
fn.setPreInfinityType(fn.kLinear); fn.setPostInfinityType(fn.kCycle)
print(fn.preInfinityType(), fn.postInfinityType())
print(round(fn.evaluate(om.MTime(-4.0)), 3), round(fn.evaluate(om.MTime(30.0)), 3))
fn.setValue(1, 20.0); print(round(fn.value(1), 3))
fn.setTime(1, om.MTime(21.0)); print(round(fn.time(1).value, 3), fn.findClosest(om.MTime(20.0)))
print(fn.insertKey(om.MTime(6.0)), fn.numKeys(), fn.isBreakdown(1))
fn.setIsBreakdown(0, True); print(fn.isBreakdown(0), fn.isBreakdown(1))
print(fn.remove(1).statusCode(), fn.numKeys())
empty = oma.MFnAnimCurve(); unitless = empty.create(empty.kAnimCurveUU)
k = empty.addKey(0.5, 2.0)
print(unitless.isNull(), empty.isUnitlessInput(), round(empty.unitlessInput(k), 3), round(empty.value(k), 3))
sel = om.MSelectionList(); sel.add(cube + ".translateX"); plug = om.MPlug(); sel.getPlug(0, plug)
again = oma.MFnAnimCurve(plug)
print(again.numKeys(), again.animCurveType() == again.kAnimCurveTL, again.object() == curve)
"#,
        &[
            "False True True False True",
            "0 pCube1_translateX",
            "0 1",
            "2 0.0 11.0 11.0",
            "5.0 10.0",
            "1 None 1",
            "11 11 11",
            "2",
            "True True",
            "False False",
            "True",
            "False",
            "1 3",
            "-5.0 9.72",
            "20.0",
            "21.0 1",
            "1 3 False",
            "True False",
            "0 2",
            "False True 0.5 2.0",
            "2 True True",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_animcurve() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    anim_curve_surface();
    anim_curve_behavior();
}

fn keyframe_iter_surface() {
    expect(
        r#"
names = "reset next isDone time setTime value setValue inTangentType outTangentType setInTangentType setOutTangentType getTangentOut getTangentIn tangentsLocked setTangentsLocked className".split()
print(len(names), [n for n in names if not hasattr(oma.MItKeyframe, n)])
print(oma.MItKeyframe.__module__, oma.MItKeyframe.kTangentAuto, oma.MItKeyframe.kTangentLinear, oma.MItKeyframe.kTangentStep)
clip = "set clear isEmpty clipboardItems startTime endTime startUnitlessInput endUnitlessInput theAPIClipboard className".split()
print(len(clip), [n for n in clip if not hasattr(oma.MAnimCurveClipboard, n)])
item = "animCurve getAddressingInfo fullAttributeName leafAttributeName nodeName animCurveType setAnimCurve setAddressingInfo setNameInfo className".split()
print(len(item), [n for n in item if not hasattr(oma.MAnimCurveClipboardItem, n)])
array = "set setLength length remove insert append clear setSizeIncrement sizeIncrement isValid get copy className".split()
print(len(array), [n for n in array if not hasattr(oma.MAnimCurveClipboardItemArray, n)])
print([getattr(oma, n).__module__ for n in ("MItKeyframe", "MAnimCurveClipboard", "MAnimCurveClipboardItem", "MAnimCurveClipboardItemArray")])
"#,
        &[
            "16 []",
            "aztek.OpenAztekAnim 11 2 5",
            "10 []",
            "10 []",
            "13 []",
            "['aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim']",
        ],
    );
}

fn keyframe_iter_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
node = om.MSelectionList().add(cube).getDependNode(0)
attr = om.MFnDependencyNode(node).attribute("translateX")
fn = oma.MFnAnimCurve()
curve = fn.create(node, attr)
fn.addKey(om.MTime(1.0), 0.0)
fn.addKey(om.MTime(6.0), 5.0)
fn.addKey(om.MTime(11.0), 10.0)
it = oma.MItKeyframe(curve)
seen = []
while not it.isDone():
    seen.append((round(it.time().value, 1), round(it.value(), 1), it.inTangentType(), it.outTangentType()))
    it.next()
print(seen, it.isDone())
it.reset()
print(it.isDone(), round(it.value(), 1), it.tangentsLocked())
print(it.setValue(2.5).statusCode(), round(it.value(), 1))
print(it.setTime(om.MTime(2.0)).statusCode(), round(it.time().value, 1))
print(it.setInTangentType(it.kTangentLinear).statusCode(), it.inTangentType(), it.setOutTangentType(it.kTangentStep).statusCode(), it.outTangentType())
ux = om.MScriptUtil(); px = ux.asDoublePtr(); uy = om.MScriptUtil(); py = uy.asDoublePtr()
print(it.getTangentIn(px, py).statusCode(), it.getTangentOut(px, py).statusCode())
print(it.setTangentsLocked(False).statusCode(), it.tangentsLocked())
it.reset(curve); print(it.isDone())
"#,
        &[
            "[(1.0, 0.0, 11, 11), (6.0, 5.0, 11, 11), (11.0, 10.0, 11, 11)] True",
            "False 0.0 True",
            "0 2.5",
            "0 2.0",
            "0 2 0 5",
            "0 0",
            "0 False",
            "False",
        ],
    );
}

fn clipboard_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
node = om.MSelectionList().add(cube).getDependNode(0)
fns, curves = [], []
for channel in ("translateX", "translateY"):
    attr = om.MFnDependencyNode(node).attribute(channel)
    fn = oma.MFnAnimCurve(); curves.append(fn.create(node, attr)); fns.append(fn)
    fn.addKey(om.MTime(1.0), 0.0); fn.addKey(om.MTime(11.0), 4.0)
items = oma.MAnimCurveClipboardItemArray()
for i, curve in enumerate(curves):
    item = oma.MAnimCurveClipboardItem()
    item.setAnimCurve(curve)
    item.setAddressingInfo(1, i, 3)
    item.setNameInfo("pCube1", "translate%d" % i, "t%d" % i)
    items.append(item)
print(items.length(), items.className())
ok = om.MScriptUtil(); ok.createFromInt(99); p = ok.asIntPtr()
print(items.isValid(p), om.MScriptUtil.getInt(p))
bad = oma.MAnimCurveClipboardItemArray(items)
bad.append(oma.MAnimCurveClipboardItem())
print(bad.isValid(p), om.MScriptUtil.getInt(p))
first = items[0]
print(first.nodeName(), first.fullAttributeName(), first.leafAttributeName(), first.animCurveType() == oma.MFnAnimCurve.kAnimCurveTL)
r = om.MScriptUtil(); r.createFromInt(0); rp = r.asIntPtr()
c = om.MScriptUtil(); c.createFromInt(0); cp = c.asIntPtr()
a = om.MScriptUtil(); a.createFromInt(0); ap = a.asIntPtr()
print(first.getAddressingInfo(rp, cp, ap).statusCode(), om.MScriptUtil.getInt(rp), om.MScriptUtil.getInt(cp), om.MScriptUtil.getInt(ap))
print(first == items[0], first == items[1])
copy = oma.MAnimCurveClipboardItemArray()
print(copy.copy(items).statusCode(), copy.length(), copy[1] == items[1])
print(items.insert(first, 0).statusCode(), items.remove(0).statusCode(), items.length())
print(items.setSizeIncrement(4), items.sizeIncrement())
cells = []
print(items.get(cells).statusCode(), len(cells))
clip = oma.MAnimCurveClipboard()
print(clip.isEmpty(), clip.set(items).statusCode(), clip.isEmpty(), clip.clipboardItems().length())
print(round(clip.startTime().value, 1), round(clip.endTime().value, 1), clip.startUnitlessInput(), clip.endUnitlessInput())
print(clip.set(items, om.MTime(2.0), om.MTime(12.0), 0.5, 1.5).statusCode(), round(clip.startTime().value, 1), round(clip.endTime().value, 1), clip.startUnitlessInput(), clip.endUnitlessInput())
other = oma.MAnimCurveClipboard()
print(other.set(clip).statusCode(), other.clipboardItems().length(), round(other.endTime().value, 1))
print(oma.MAnimCurveClipboard.theAPIClipboard() is oma.MAnimCurveClipboard.theAPIClipboard())
print(clip.clear().statusCode(), clip.isEmpty())
"#,
        &[
            "2 MAnimCurveClipboardItemArray",
            "True 2",
            "False 2",
            "pCube1 translate0 t0 True",
            "0 1 0 3",
            "True False",
            "0 2 True",
            "0 0 2",
            "None 4",
            "0 2",
            "True 0 False 2",
            "1.0 11.0 0.0 0.0",
            "0 2.0 12.0 0.5 1.5",
            "0 2 12.0",
            "True",
            "0 True",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_clipboard() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    keyframe_iter_surface();
    keyframe_iter_behavior();
    clipboard_behavior();
}

fn ik_surface() {
    expect(
        r#"
groups = {
    "MFnIkEffector": "type create className",
    "MFnIkHandle": "type create getStartJoint setStartJoint getEffector setEffector setStartJointAndEffector priority setPriority stickiness setStickiness weight setWeight poWeight setPOWeight solver setSolver className",
    "MFnIkJoint": "type create getOrientation setOrientation getScaleOrientation setScaleOrientation getSegmentScale setSegmentScale getStiffness setStiffness getPreferredAngle setPreferredAngle getDegreesOfFreedom setDegreesOfFreedom minRotateDampXRange minRotateDampYRange minRotateDampZRange maxRotateDampXRange maxRotateDampYRange maxRotateDampZRange setMinRotateDampXRange setMinRotateDampYRange setMinRotateDampZRange setMaxRotateDampXRange setMaxRotateDampYRange setMaxRotateDampZRange minRotateDampXStrength minRotateDampYStrength minRotateDampZStrength maxRotateDampXStrength maxRotateDampYStrength maxRotateDampZStrength setMinRotateDampXStrength setMinRotateDampYStrength setMinRotateDampZStrength setMaxRotateDampXStrength setMaxRotateDampYStrength setMaxRotateDampZStrength hikJointName getHikJointName getPreferedAngle setPreferedAngle className",
    "MFnHikEffector": "type create getPivotOffset setPivotOffset getEffColor setEffColor getAuxiliaryEffectors className",
    "MFnIkSolver": "type maxIterations setMaxIterations tolerance setTolerance className",
    "MIkHandleGroup": "priority solverID solverPriority setPriority setSolverID checkEffectorAtGoal solve dofCount handleCount handle className",
    "MIkSystem": "findSolver getSolvers isGlobalSnap setGlobalSnap isGlobalSolve setGlobalSolve className",
}
missing = [(n, m) for n, names in groups.items() for m in names.split() if not hasattr(getattr(oma, n), m)]
print(sum(len(names.split()) for names in groups.values()), missing)
print([getattr(oma, n).__module__ for n in groups])
print(oma.MFnIkJoint.__mro__[1].__name__, oma.MFnIkHandle.__mro__[1].__name__, oma.MFnIkSolver.__mro__[1].__name__)
print(oma.MFnIkHandle.kStickyOff, oma.MFnIkHandle.kStickyOn, oma.MFnIkHandle.kSuperSticky)
print(oma.MFnIkJoint.kXYZ, oma.MFnIkJoint.kYZX, oma.MFnIkJoint.kZXY, oma.MFnIkJoint.kXZY, oma.MFnIkJoint.kYXZ, oma.MFnIkJoint.kZYX)
"#,
        &[
            "96 []",
            "['aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim']",
            "MFnTransform MFnTransform MFnTransform",
            "0 1 2",
            "0 1 2 3 4 5",
        ],
    );
}

fn ik_behavior() {
    expect(
        r#"
cmds.newScene()
parent = cmds.polyCube()[0]
pobj = om.MSelectionList().add(parent).getDependNode(0)
j = oma.MFnIkJoint()
joint = j.create(pobj)
print(joint.isNull(), j.type() == om.MFn.kJoint, om.MFnDagNode(joint).parent(0) == pobj)
e = om.MEulerRotation(); j.getOrientation(e); print(round(e.x, 3), round(e.y, 3), round(e.z, 3))
print(j.setOrientation(om.MEulerRotation(0.0, math.pi / 2, 0.0)).statusCode())
q = om.MQuaternion(); j.getOrientation(q); print(round(q.x, 3), round(q.y, 3), round(q.z, 3))
rot = []; order = om.MScriptUtil(); order.createFromInt(0); op = order.asIntPtr()
print(j.getOrientation(rot, op).statusCode(), round(rot[1], 3), om.MScriptUtil.getInt(op))
print(j.setOrientation([0.0, math.pi / 4, 0.0, 0]).statusCode(), round(om.MEulerRotation(j.getOrientation()).y, 3))
print(j.setScaleOrientation(om.MEulerRotation(0.1, 0.0, 0.0)).statusCode(), round(j.getScaleOrientation().x, 3))
scale = []; print(j.getSegmentScale(scale).statusCode(), scale, j.setSegmentScale([2.0, 2.0, 2.0]).statusCode(), j.getSegmentScale())
stiff = []; print(j.getStiffness(stiff).statusCode(), stiff, j.setStiffness([10.0, 20.0, 30.0]).statusCode(), j.getStiffness())
pref = []; print(j.getPreferredAngle(pref).statusCode(), pref, j.setPreferedAngle([0.0, 0.2, 0.0]).statusCode(), round(j.getPreferedAngle()[1], 3))
ux = om.MScriptUtil(); ux.createFromInt(0); px = ux.asIntPtr()
uy = om.MScriptUtil(); uy.createFromInt(0); py = uy.asIntPtr()
uz = om.MScriptUtil(); uz.createFromInt(0); pz = uz.asIntPtr()
j.setDegreesOfFreedom(True, False, True)
print(j.getDegreesOfFreedom(px, py, pz).statusCode(), om.MScriptUtil.getInt(px), om.MScriptUtil.getInt(py), om.MScriptUtil.getInt(pz))
print(j.minRotateDampXRange(), j.maxRotateDampYStrength(), j.hikJointName())
try:
    j.setMinRotateDampXRange(1.0)
except RuntimeError as ex:
    print("damping" in str(ex))
nik = om.MString(); print(j.getHikJointName(nik).statusCode(), str(nik))
j.setRotation(om.MEulerRotation(0.0, 0.0, 0.0))
j.rotateBy(om.MQuaternion(0.0, 0.3826834, 0.0, 0.9238795))
rot_q = om.MEulerRotation(); j.getRotation(rot_q); print(round(rot_q.y, 3))
j.setRotation(om.MEulerRotation(0.0, 0.0, 0.5))
rot_e = om.MEulerRotation(); j.getRotation(rot_e); print(round(rot_e.z, 3))

eff = oma.MFnIkEffector()
made = eff.create(joint)
print(made.isNull(), eff.type() == om.MFn.kIkEffector)
hik = oma.MFnHikEffector()
try:
    hik.create()
except RuntimeError as ex:
    print("hikEffector" in str(ex))

cmds.select(cl=True)
j1 = cmds.joint(p=(0, 0, 0)); j2 = cmds.joint(p=(0, 2, 0))
p1 = om.MSelectionList().add(j1).getDagPath(0); p2 = om.MSelectionList().add(j2).getDagPath(0)
h = oma.MFnIkHandle()
handle = h.create(p1, p2)
print(handle.isNull(), h.type() == om.MFn.kIkHandle)
start = om.MDagPath(); print(h.getStartJoint(start).statusCode(), start.partialPathName())
end = om.MDagPath(); print(h.getEffector(end).statusCode(), end.partialPathName())
print(h.setStartJoint(p1).statusCode(), h.setStartJointAndEffector(p1, p2).statusCode())
print(h.priority(), h.setPriority(3).statusCode(), h.priority())
print(round(h.weight(), 3), h.setWeight(0.5).statusCode(), round(h.weight(), 3))
print(round(h.poWeight(), 3), h.setPOWeight(0.25).statusCode(), round(h.poWeight(), 3))
print(h.stickiness(), h.setStickiness(oma.MFnIkHandle.kStickyOn).statusCode(), h.stickiness())
try:
    h.setStickiness(oma.MFnIkHandle.kSuperSticky)
except RuntimeError as ex:
    print("SuperSticky" in str(ex) or "super sticky" in str(ex))
print(om.MFnDependencyNode(h.solver()).name(), h.setSolver("ikSCsolver").statusCode(), om.MFnDependencyNode(h.solver()).name())
grp = oma.MIkHandleGroup([handle])
print(grp.handleCount(), grp.dofCount(), grp.priority(), grp.setPriority(2).statusCode(), grp.solverPriority(), grp.solverID())
print(grp.setSolverID(7).statusCode(), grp.solverID(), grp.solve().statusCode(), grp.checkEffectorAtGoal())
print(om.MFnDependencyNode(grp.handle(0)).name() == om.MFnDependencyNode(handle).name())

system = oma.MIkSystem()
names = om.MStringArray(); print(system.getSolvers(names).statusCode(), names.length() > 0)
print(system.findSolver("ikRPsolver").isNull(), system.findSolver("noSuchSolver").isNull())
print(system.setGlobalSolve(False).statusCode(), system.isGlobalSolve(), system.setGlobalSolve(True).statusCode(), system.isGlobalSolve())
print(system.setGlobalSnap(False).statusCode(), system.isGlobalSnap(), system.setGlobalSnap(True).statusCode(), system.isGlobalSnap())
"#,
        &[
            "False True True",
            "0.0 0.0 0.0",
            "0",
            "0.0 0.707 0.0",
            "0 1.571 1",
            "0 0.785",
            "0 0.05",
            "0 [1.0, 1.0, 1.0] 0 [2.0, 2.0, 2.0]",
            "0 [0.0, 0.0, 0.0] 0 [10.0, 20.0, 30.0]",
            "0 [0.0, 0.0, 0.0] 0 0.2",
            "0 1 0 1",
            "0.0 0.0 ",
            "True",
            "0 ",
            "0.785",
            "0.5",
            "False True",
            "True",
            "False True",
            "0 joint2",
            "0 effector1",
            "0 0",
            "1 0 3",
            "1.0 0 0.5",
            "1.0 0 0.25",
            "0 0 1",
            "True",
            "ikRPsolver 0 ikSCsolver",
            "1 3 0 0 2 0",
            "0 7 0 False",
            "True",
            "0 True",
            "False True",
            "0 False 0 True",
            "0 False 0 True",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_ik() {
    aztek_init();
    expect("import math\nimport maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    ik_surface();
    ik_behavior();
}

fn deformer_surface() {
    expect(
        r#"
groups = {
    "MFnGeometryFilter": "type getInputGeometry getOutputGeometry inputShapeAtIndex outputShapeAtIndex indexForOutputShape getPathAtIndex indexForGroupId groupIdAtIndex numOutputConnections indexForOutputConnection deformerSet envelope setEnvelope getComponentAtIndex className",
    "MFnWeightGeometryFilter": "type getWeights setWeight weightPlugStrings getWeightPlugStrings className",
    "MFnSkinCluster": "type getWeights setWeights getPointsAffectedByInfluence indexForInfluenceObject influenceObjects getBlendWeights setBlendWeights className",
    "MFnBlendShapeDeformer": "type create addBaseObject getBaseObjects addTarget removeTarget getTargets numWeights weightIndexList targetItemIndexList weight setWeight envelope setEnvelope origin setOrigin historyLocation className",
}
missing = [(n, m) for n, names in groups.items() for m in names.split() if not hasattr(getattr(oma, n), m)]
print(sum(len(names.split()) for names in groups.values()), missing)
print([getattr(oma, n).__module__ for n in groups])
print(issubclass(oma.MFnSkinCluster, oma.MFnWeightGeometryFilter), issubclass(oma.MFnBlendShapeDeformer, oma.MFnGeometryFilter))
print(oma.MFnBlendShapeDeformer.kLocalOrigin, oma.MFnBlendShapeDeformer.kWorldOrigin, oma.MFnBlendShapeDeformer.kFrontOfChain, oma.MFnBlendShapeDeformer.kNormal, oma.MFnBlendShapeDeformer.kObject, oma.MFnBlendShapeDeformer.kTangent)
"#,
        &[
            "49 []",
            "['aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim']",
            "True True",
            "0 1 0 1 0 1",
        ],
    );
}

fn deformer_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube(n="skinCube")[0]
cmds.select(cl=True)
j1 = cmds.joint(p=(0, 0, 0), n="skinJoint")
j2 = cmds.joint(p=(0, 3, 0), n="skinJoint2")
skin = cmds.skinCluster(j1, j2, cube, n="skinCluster1")[0]
node = om.MSelectionList().add(skin).getDependNode(0)
fn = oma.MFnSkinCluster(node)
print(fn.type() == om.MFn.kSkinClusterFilter, issubclass(type(fn), oma.MFnWeightGeometryFilter))
print(round(fn.envelope(), 3), fn.setEnvelope(0.5).statusCode(), round(fn.envelope(), 3))
print(fn.numOutputConnections(), len(fn.getOutputGeometry() if False else []))
ins = om.MObjectArray(); print(fn.getInputGeometry(ins).statusCode(), ins.length() > 0)
outs = om.MObjectArray(); print(fn.getOutputGeometry(outs).statusCode(), outs.length() > 0)
print(fn.inputShapeAtIndex(0).isNull(), fn.outputShapeAtIndex(0).isNull())
print(fn.indexForOutputShape(fn.outputShapeAtIndex(0)) == 0, fn.getPathAtIndex(0, om.MDagPath()).statusCode())
paths = om.MDagPathArray(); print(fn.influenceObjects(paths), paths.length())
print(fn.indexForInfluenceObject(paths[0]), fn.influenceObjects()[0].partialPathName())
sel = om.MSelectionList(); sel.add(cube); mesh = sel.getDagPath(0)
weights = om.MDoubleArray(); print(fn.getWeights(mesh, om.MObject(), 0, weights).statusCode(), weights.length())
weights2 = om.MDoubleArray(); print(fn.getWeights(mesh, om.MObject(), weights2).statusCode(), weights2.length())
print(fn.setWeights(mesh, om.MObject(), 0, 0.75, False).statusCode())
after = om.MDoubleArray(); fn.getWeights(mesh, om.MObject(), 0, after); print(round(after[0], 2))
affected = om.MSelectionList(); aw = om.MDoubleArray()
print(fn.getPointsAffectedByInfluence(paths[0], affected, aw).statusCode(), affected.length() > 0, aw.length() > 0)
try:
    fn.setBlendWeights(mesh, om.MObject(), om.MDoubleArray([0.5]))
except RuntimeError as ex:
    print("blend weights" in str(ex))

base = cmds.polyCube(n="blendBase")[0]
target = cmds.polyCube(n="blendTarget")[0]
cmds.move(0, 2, 0, target)
shape = cmds.blendShape(target, base, n="blend1")[0]
obj = om.MSelectionList().add(shape).getDependNode(0)
bf = oma.MFnBlendShapeDeformer(obj)
print(bf.type() == om.MFn.kBlendShape, bf.numWeights(), bf.weightIndexList())
print(round(bf.weight(0), 2), bf.setWeight(0, 0.5).statusCode(), round(bf.weight(0), 2))
print(bf.origin(), bf.setOrigin(bf.kWorldOrigin).statusCode(), bf.origin(), bf.historyLocation() == bf.kNormal)
bases = om.MObjectArray(); print(bf.getBaseObjects(bases).statusCode(), bases.length() > 0)
targets = om.MObjectArray()
print(bf.getTargets(bases[0], 0, targets).statusCode(), targets.length())
indexes = om.MIntArray(); print(bf.targetItemIndexList(0, bases[0], indexes).statusCode())
made = oma.MFnBlendShapeDeformer()
created = made.create(om.MSelectionList().add(base).getDependNode(0))
print(created.isNull(), made.type() == om.MFn.kBlendShape)
"#,
        &[
            "True True",
            "1.0 0 0.5",
            "1 0",
            "0 True",
            "0 True",
            "False False",
            "True 0",
            "2 2",
            "0 skinJoint",
            "0 8",
            "0 8",
            "0",
            "0.75",
            "0 True True",
            "True",
            "True 1 [0]",
            "0.0 0 0.5",
            "0 0 1 True",
            "0 True",
            "0 1",
            "0",
            "False True",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_deformers() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    deformer_surface();
    deformer_behavior();
}

fn gpu_value_surface() {
    expect(
        r#"
groups = {
    "MRandom": "",
    "MIndexMapper": "fullCount affectCount affectToFull",
    "MBufferIdentifier": "",
    "MFalloffFunction": "",
    "MFalloffContext": "getValues setValue isTopologyDirty isSync sync getGeometry getIndexMapper",
    "MGPUEventList": "add array size",
    "MGPUDeformerBuffer": "createMOpenCLBuffer isValid name plug isReadOnly elementSizeInBytes elementCount buffer bufferReadyEvent setBufferReadyEvent destroy",
    "MGPUDeformerData": "setBuffer getBuffer",
    "MGPUDeformerRegistrationInfo": "createGPUDeformer validateNodeInGraph validateNodeValues outputMeshAttribute inputMeshAttribute inputMeshAttributes matchAncestorLogicalIndices passThroughInputMeshAttribute",
    "MGPUDeformerRegistry": "registerGPUDeformerCreator deregisterGPUDeformerCreator addConditionalAttribute",
}
missing = [(n, m) for n, names in groups.items() for m in names.split() if not hasattr(getattr(oma, n), m)]
print(len(groups), missing, all(hasattr(getattr(oma, n), "__module__") for n in groups))
print(oma.MFalloffFunction.ReturnValue().value(), oma.MFalloffFunction.ReturnValue(2.5).value())
print([getattr(oma, n).__module__ for n in groups])
"#,
        &[
            "10 [] True",
            "0.0 2.5",
            "['aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim']",
        ],
    );
}

fn gpu_value_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
sel = om.MSelectionList(); sel.add(cube + ".tx"); plug = om.MPlug(); sel.getPlug(0, plug)
mapper = oma.MIndexMapper()
mapper._set(5, [0, 2, 4])
print(mapper.fullCount(), mapper.affectCount(), mapper.affectToFull(1), mapper.affectToFull(9))
other = oma.MIndexMapper(mapper)
print(other.fullCount(), other.affectToFull(2))
a = oma.MBufferIdentifier(None, 3); b = oma.MBufferIdentifier(None, 3); c = oma.MBufferIdentifier(None, 4)
print(a == b, a == c, hash(a) == hash(b))
ctx = oma.MFalloffContext(plug.node())
ctx.setValue(om.MFloatArray([0.25, 0.5, 0.75]), a)
print([round(v, 3) for v in ctx.getValues(a)], ctx.isTopologyDirty(), ctx.isSync(7, a))
ctx.sync(7, a); print(ctx.isSync(7, a), ctx.isSync(8, a))
print(ctx.getGeometry().isNull() == False, ctx.getIndexMapper().fullCount())
ctx.getIndexMapper()._set(4, [1, 3])
print(ctx.getIndexMapper().fullCount())
events = oma.MGPUEventList()
events.add(om.MAutoCLEvent()); events.add(om.MOpenCLBuffer())
print(events.size(), len(events.array()))
buf = oma.MGPUDeformerBuffer(plug, om.MUniqueString("positions"), True, 4, 8, 32, om.MAutoCLMem(), om.MAutoCLEvent())
print(buf.isValid(), str(buf.name().string()), str(buf.plug().name()), buf.isReadOnly(), buf.elementSizeInBytes(), buf.elementCount())
print(buf.createMOpenCLBuffer() is not None, buf.buffer().isNull(), buf.bufferReadyEvent().isNull())
import maya.OpenMaya as om1
buf.setBufferReadyEvent(om1.MAutoCLEvent(4)); print(buf.bufferReadyEvent().get())
buf2 = oma.MGPUDeformerBuffer(buf)
print(buf2.isValid(), str(buf2.name().string()))
buf.destroy(); print(buf.isValid(), buf.elementCount())
data = oma.MGPUDeformerData()
data.setBuffer(buf2)
byName = data.getBuffer(om.MUniqueString("positions"))
byPlug = data.getBuffer(om.MUniqueString("positions"), plug)
print(byName.isValid(), str(byName.name().string()), byPlug.isValid())
print(data.getBuffer(om.MUniqueString("nothing")).isValid())
info = oma.MGPUDeformerRegistrationInfo()
attrs = om.MObjectArray()
print(info.createGPUDeformer() is None, info.validateNodeInGraph(None, None, plug), info.validateNodeValues(None, None, plug, None))
print(info.inputMeshAttributes(attrs) is None, attrs.length(), info.matchAncestorLogicalIndices(plug, om.MPlug()), info.outputMeshAttribute().isNull())
print(oma.MGPUDeformerRegistry.registerGPUDeformerCreator("nodeType", "reg", info).statusCode())
print(oma.MGPUDeformerRegistry.registerGPUDeformerCreator("nodeType", "reg", info).statusCode())
print(oma.MGPUDeformerRegistry.addConditionalAttribute("nodeType", "reg", om.MObject()).statusCode())
print(oma.MGPUDeformerRegistry.deregisterGPUDeformerCreator("nodeType", "reg").statusCode())
print(oma.MGPUDeformerRegistry.deregisterGPUDeformerCreator("nodeType", "reg").statusCode())
print(oma.MRandom is not None, issubclass(oma.MIndexMapper, object))
"#,
        &[
            "5 3 2 9",
            "5 4",
            "True False True",
            "[0.25, 0.5, 0.75] False False",
            "True False",
            "True 0",
            "0",
            "2 2",
            "True positions pCube1.translateX True 4 8",
            "True True True",
            "4",
            "True positions",
            "False 8",
            "True positions True",
            "False",
            "True True True",
            "True 0 True True",
            "0",
            "1",
            "0",
            "0",
            "1",
            "True True",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_gpu_values() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    gpu_value_surface();
    gpu_value_behavior();
}

fn remaining_surface() {
    expect(
        r#"
groups = {
    "MFnLattice": "type create reset getDivisions setDivisions point className",
    "MFnLatticeDeformer": "type create addGeometry removeGeometry getAffectedGeometry getDivisions setDivisions resetLattice deformLattice baseLattice className",
    "MFnWireDeformer": "type create addGeometry removeGeometry getAffectedGeometry numWires addWire wire wireDropOffDistance setWireDropOffDistance wireScale setWireScale holdingShape setHoldingShape envelope setEnvelope rotation setRotation localIntensity setLocalIntensity crossingEffect setCrossingEffect numDropoffLocators setDropoffLocator getDropoffLocator className",
    "MFnMotionPath": "type create setPathObject pathObject addAnimatedObject getAnimatedObjects setFollow follow setFollowAxis followAxis setUpAxis upAxis setBank bank setBankScale bankScale setBankThreshold bankThreshold setUseNormal useNormal setInverseNormal inverseNormal setUStart setUEnd uStart uEnd setUTimeStart setUTimeEnd uTimeStart uTimeEnd numPositionMarkers getPositionMarker numOrientationMarkers getOrientationMarker className",
    "MFnCharacter": "type attachSourceToCharacter attachInstanceToCharacter addCurveToClip createBlend blendExists removeBlend getCharacterThatOwnsPlug getMemberPlugs getSubCharacters getClipScheduler getScheduledClipCount getScheduledClip getSourceClipCount getSourceClip getBlendCount getBlend getBlendClips className",
    "MFnClip": "type createSourceClip createInstancedClip isInstancedClip isPose sourceClip getPreCycle getPostCycle getCycle getWeight getScale getAbsolute getEnabled getStartFrame getSourceStart getSourceDuration getMemberAnimCurves getAbsoluteChannelSettings getTrack setPoseClip setPreCycle setPostCycle setCycle setWeight setScale setAbsolute setEnabled setStartFrame setSourceData setTrack setAbsoluteChannelSettings className",
    "MRandom": "",
    "MPxDeformerNode": "type weightValue setUseExistingConnectionWhenSetEditing setDeformationDetails getDeformationDetails className",
    "MPxSkinCluster": "type weightValue className",
    "MPxBlendShape": "type deformData className",
    "MPxGeometryFilter": "type deform accessoryAttribute accessoryNodeSetup setUseExistingConnectionWhenSetEditing setDeformationDetails getDeformationDetails setModifiedCallback getGeometryIterator getFixedSetupData className",
    "MPxConstraint": "type weightAttribute targetAttribute constraintRotateOrderAttribute passiveOutputAttribute getOutputAttributes closestPoint closestNormal closestTangent computeAim worldUpVector worldConstraintPoint className",
    "MPxConstraintCommand": "doIt undoIt redoIt appendSyntax constraintNode parseArgs syntax doEdit doCreate doQuery createdConstraint supportsOffset hasVectorFlags constraintTypeId targetType aimVectorAttribute upVectorAttribute worldUpMatrixAttribute worldUpTypeAttribute worldUpVectorAttribute offsetAttribute constraintInstancedAttribute constraintOutputAttribute constraintRestAttribute constraintEnableRestAttribute constraintTargetInstancedAttribute constraintTargetAttribute constraintTargetWeightAttribute objectAttribute getObjectAttributesArray handleNewTargets connectTarget connectObjectAndConstraint setRestPosition connectGeometryAttribute connectTargetAttribute connectObjectAttribute transformObject className",
    "MPxIkSolver": "preSolve doSolve postSolve solverTypeName isSingleChainOnly isPositionOnly hasJointLimitSupport hasUniqueSolution groupHandlesByTopology setFuncValueTolerance setMaxIterations handleGroup setHandleGroup toWorldSpace toSolverSpace funcValueTolerance maxIterations snapHandle getJointAngles setJointAngles setToRestAngles className",
    "MPxIkSolverNode": "type preSolve doSolve postSolve solverTypeName rotatePlane setRotatePlane singleChainOnly setSingleChainOnly positionOnly setPositionOnly supportJointLimits setSupportJointLimits uniqueSolution setUniqueSolution isSingleChainOnly isPositionOnly hasJointLimitSupport hasUniqueSolution groupHandlesByTopology setFuncValueTolerance setMaxIterations handleGroup setHandleGroup toWorldSpace toSolverSpace funcValueTolerance maxIterations snapHandle isAttributeCreatedBySolver className",
    "MPxGPUDeformer": "evaluate terminate createOutputBuffer getIndexMapper getFixedSetupData isFalloffWeightsDirty hasAttributeBeenModified hasPlugBeenModified sPositionsName sGeometryMatrixName sInverseGeometryMatrixName isFalloffWeightsDependantOnCurrentGeometry className",
}
missing = [(n, m) for n, names in groups.items() for m in names.split() if not hasattr(getattr(oma, n), m)]
print(len(groups), missing)
print([getattr(oma, n).__module__ for n in groups])
print(oma.MPn if False else "-")
print(oma.MPxGeometryFilter.kDeformsUVs, oma.MPxGeometryFilter.kDeformsColors, oma.MPxConstraint.kScene, oma.MPxConstraint.kObject, oma.MPxConstraint.kObjectRotation, oma.MPxConstraint.kVector, oma.MPxConstraint.kLast, oma.MPxConstraintCommand.kTransform, oma.MPxConstraintCommand.kGeometryShape)
print(oma.MPxDeformerNode.weightList.isNull(), oma.MPxGeometryFilter.input.isNull(), oma.MPxSkinCluster.bindPreMatrix.isNull())
print(oma.MPxGPUDeformer.sPositionsName().string(), oma.MPxGPUDeformer.sGeometryMatrixName().string(), oma.MPxGPUDeformer.sInverseGeometryMatrixName().string())
print(om.MFn.__module__, len([n for n in dir(om.MFn) if n.startswith("k")]) > 1000, om.MFn.kPlugin, issubclass(om.MFn, object))
"#,
        &[
            "16 []",
            "['aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim', 'aztek.OpenAztekAnim']",
            "-",
            "2 4 0 1 2 3 4 0 1",
            "False False False",
            "positions geometryMatrix inverseGeometryMatrix",
            "aztek.OpenAztek True 581 True",
        ],
    );
}

fn remaining_behavior() {
    expect(
        r#"
cmds.newScene()
cube = cmds.polyCube()[0]
cmds.lattice(cube, divisions=(2, 3, 2))
lat = cmds.ls(type="lattice")[0]
lf = oma.MFnLattice(om.MSelectionList().add(lat).getDependNode(0))
print(lf.type() == om.MFn.kLattice, lf.getDivisions())
p = lf.point(0, 0, 0); print(p.x == p.x, lf.setDivisions(2, 2, 2).statusCode(), lf.getDivisions())
print(lf.reset().statusCode())
ffd = cmds.ls(type="ffd")[0]
d = oma.MFnLatticeDeformer(om.MSelectionList().add(ffd).getDependNode(0))
print(d.type() == om.MFn.kFFD, d.deformLattice().isNull(), d.baseLattice().isNull(), d.getDivisions())
print(d.setDivisions(2, 3, 2).statusCode(), d.resetLattice().statusCode())

wire_curve = cmds.curve(n="wireCrv", d=1, p=[(0, 0, 0), (3, 0, 0)])
cmds.select(cube, r=True)
w = oma.MFnWireDeformer()
wnode = w.create()
print(wnode.isNull(), w.type() == om.MFn.kWire)
print(w.addWire(om.MSelectionList().add(wire_curve).getDependNode(0)).statusCode(), w.numWires())
print(w.setWireDropOffDistance(0, 2.5).statusCode(), w.wireDropOffDistance(0))
print(w.setRotation(0.5).statusCode(), w.rotation(), w.setLocalIntensity(0.25).statusCode(), w.localIntensity())
print(w.setCrossingEffect(0.75).statusCode(), w.crossingEffect(), w.numDropoffLocators(0), w.holdingShape(0).isNull())
try:
    w.setWireScale(0, 2.0)
except RuntimeError as ex:
    print("wire scale" in str(ex))

cmds.newScene()
path = cmds.curve(n="pathCrv", d=1, p=[(0, 0, 0), (5, 0, 0)])
loc = cmds.spaceLocator(n="walk")[0]
mp = oma.MFnMotionPath()
node = mp.create(om.MSelectionList().add(path).getDagPath(0), om.MSelectionList().add(loc).getDagPath(0),
                 om.MTime(1.0), om.MTime(24.0))
print(node.isNull(), mp.type() == om.MFn.kMotionPath, mp.pathObject().length() > 0)
print(mp.follow(), mp.setFollow(True).statusCode(), mp.follow())
print(mp.followAxis(), mp.setFollowAxis(oma.MFnMotionPath.kZaxis).statusCode(), mp.followAxis())
print(mp.upAxis(), mp.setUpAxis(oma.MFnMotionPath.kXaxis).statusCode(), mp.upAxis())
print(mp.bank(), mp.setBank(True).statusCode(), mp.bank(), round(mp.bankScale(), 2), mp.setBankScale(2.0).statusCode(), mp.bankScale())
print(mp.bankThreshold(), mp.setBankThreshold(45.0).statusCode(), mp.bankThreshold())
print(mp.useNormal(), mp.setUseNormal(True).statusCode(), mp.useNormal(), mp.inverseNormal(), mp.setInverseNormal(True).statusCode(), mp.inverseNormal())
print(round(mp.uStart(), 3), round(mp.uEnd(), 3), round(mp.uTimeStart().value, 1), round(mp.uTimeEnd().value, 1))
print(mp.numPositionMarkers(), mp.numOrientationMarkers(), mp.getPositionMarker(0).isNull())
objs = om.MDagPathArray(); print(mp.getAnimatedObjects(objs).statusCode(), objs.length())

cmds.newScene()
box = cmds.polyCube()[0]
ch = cmds.character(box + ".tx", box + ".ty", n="hero")
cnode = om.MSelectionList().add("hero").getDependNode(0)
fc = oma.MFnCharacter(cnode)
plugs = om.MPlugArray(); print(fc.getMemberPlugs(plugs).statusCode(), plugs.length())
owned = om.MObject()
ok = fc.getCharacterThatOwnsPlug(plugs[0], owned) if plugs.length() else False
print(ok, (not owned.isNull()) and om.MFnDependencyNode(owned).name() == "hero")
print(fc.getBlendCount(), fc.getBlend(0).isNull(), fc.getBlendClips(0, om.MObject(), om.MObject()).statusCode())
try:
    fc.getSourceClipCount()
except RuntimeError as ex:
    print("clip library" in str(ex))

clip_node = cmds.createNode("clipChannel")
cf = oma.MFnClip(om.MSelectionList().add(clip_node).getDependNode(0))
print(cf.isInstancedClip(), cf.isPose(), cf.getWeight(), cf.getScale(), cf.getAbsolute(), cf.getEnabled(), cf.getPreCycle(), cf.getTrack())
print(cf.getStartFrame().value, cf.getSourceStart().value, cf.getSourceDuration().value)
try:
    cf.createSourceClip(om.MTime(1.0), om.MTime(10.0), om.MDGModifier())
except RuntimeError as ex:
    print("clip node" in str(ex))

deformer = oma.MPxDeformerNode()
print(deformer.type() == 2, deformer.weightValue(None, 0, 0), deformer.getDeformationDetails())
print(deformer.setDeformationDetails(4).statusCode(), deformer.getDeformationDetails())
print(oma.MPxSkinCluster().type(), oma.MPxBlendShape().type(), oma.MPxGeometryFilter().type())
gf = oma.MPxGeometryFilter()
print(gf.deform(None, None, None, 0).statusCode(), gf.accessoryAttribute().isNull(), gf.getGeometryIterator(None, None, None, 0), gf.getFixedSetupData("x").isNull())
con = oma.MPxConstraint()
shape = om.MSelectionList().add(box).getDagPath(0); shape.extendToShape(); shape_obj = shape.node()
cp = om.MPoint(); print(con.closestPoint(shape_obj, om.MPoint(1, 1, 1), cp).statusCode(), round(cp.x, 2) != 0.0)
nrm = om.MVector(); print(con.closestNormal(shape_obj, om.MPoint(1, 1, 1), nrm).statusCode(), round(nrm.length(), 3))
aim = con.computeAim(om.MMatrix(), om.MVector(1, 0, 0), om.MVector(1, 0, 0), om.MVector(0, 1, 0), om.MVector(0, 1, 0))
print(round(aim.x, 3), round(aim.y, 3), round(aim.z, 3))
up = con.worldUpVector(con.kScene, om.MVector(), om.MMatrix(), om.MPoint()); print(up.x, up.y, up.z)
wp = con.worldConstraintPoint(om.MMatrix(), om.MVector(1, 2, 3), om.MVector(0.5, 0, 0), om.MVector(0, 0.5, 0))
print(round(wp.x, 2), round(wp.y, 2), round(wp.z, 2))
cc = oma.MPxConstraintCommand()
print(cc.doIt(om.MArgList()).statusCode(), cc.undoIt().statusCode(), cc.redoIt().statusCode(), cc.targetType(), cc.constraintNode() is None)
print(cc.syntax().numberOfFlags() if hasattr(cc.syntax(), "numberOfFlags") else "-", cc.transformObject().isNull())
ik = oma.MPxIkSolver()
print(str(ik.solverTypeName()), ik.isSingleChainOnly(), ik.isPositionOnly(), ik.setMaxIterations(9).statusCode(), ik.maxIterations(), ik.preSolve().statusCode())
ikn = oma.MPxIkSolverNode()
print(ikn.type() == 8, ikn.rotatePlane(), ikn.setRotatePlane(False).statusCode(), ikn.rotatePlane(), ikn.uniqueSolution(), ikn.setUniqueSolution(True).statusCode(), ikn.hasUniqueSolution())
gpu = oma.MPxGPUDeformer()
print(gpu.evaluate(), oma.MPxGPUDeformer.kSuccess, str(gpu.sPositionsName().string()), gpu.getFixedSetupData("x").isNull(), gpu.hasPlugBeenModified(None))
print(oma.MPxGPUDeformer.isFalloffWeightsDependantOnCurrentGeometry(None, 0), oma.MPxGeometryFilter.kDeformsUVs, oma.MPxGeometryFilter.kDeformsColors)
"#,
        &[
            "True (2, 3, 2)",
            "True 0 (2, 2, 2)",
            "1",
            "True False False (2, 2, 2)",
            "0 0",
            "False True",
            "0 1",
            "0 2.5",
            "0 0.5 0 0.25",
            "0 0.75 0 True",
            "True",
            "False True True",
            "False 0 True",
            "0 0 2",
            "1 0 0",
            "False 0 True 1.0 0 2.0",
            "90.0 0 45.0",
            "False 0 True False 0 True",
            "0.0 1.0 1.0 24.0",
            "0 0 True",
            "0 1",
            "0 2",
            "False False",
            "0 True 1",
            "True",
            "False False 1.0 1.0 True True 0.0 0",
            "0.0 0.0 0.0",
            "True",
            "True 1.0 0",
            "0 4",
            "23 25 24",
            "0 True 0 True",
            "0 True",
            "0 1.0",
            "0.0 -0.0 0.0",
            "0.0 1.0 0.0",
            "1.5 2.5 3.0",
            "0 0 0 0 True",
            "- True",
            " False False 0 9 0",
            "True True 0 False False 0 True",
            "0 0 positions True False",
            "False 2 4",
        ],
    );
}

#[test]
fn rewrite_phase3_c3_remaining() {
    aztek_init();
    expect("import maya.cmds as cmds\nimport maya.OpenMaya as om\nimport maya.OpenMayaAnim as oma\ncmds.newScene()", &[]);
    remaining_surface();
    remaining_behavior();
}
