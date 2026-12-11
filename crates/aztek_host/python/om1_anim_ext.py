# aztek.OpenAztekAnim (maya.OpenMayaAnim), the Phase 3 classes written from scratch.
#
# Loaded after om1_anim, so every class here is the 1.0 class. It reads the host through maya.cmds and _api, and
# hands values back through the 1.0 classes: no 2.0 class is imported, subclassed or converted.
#
# The keyframe deltas a MAnimMessage callback is given are MObject data; their kind table is the 1.0 one, and this
# module repairs the delta kind on the way in so hasFn answers the reference's families.

import itertools as _itertools
import json as _json
import math as _math
import sys as _sys

import maya.cmds as _cmds


def _anim_fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


def _anim_status(status, code=0):
    """Answer an MStatus out argument, or nothing when the caller passed none."""
    if status is None:
        return None
    if hasattr(status, "statusCode"):
        status._code = int(code)
    return None


def _anim_fill(array, values):
    """Fill a 1.0 out array with the values the reference writes into it."""
    if array is None:
        return None
    values = list(values)
    if hasattr(array, "setLength") and hasattr(array, "set"):
        array.setLength(len(values))
        for i, value in enumerate(values):
            array.set(value, i)
    return None


def _anim_node(node_id):
    if type(node_id).__name__ == "MDagPath":
        return node_id.node()
    if hasattr(node_id, "_kind"):
        return _om1.MObject(node_id)
    o = _om1.MObject()
    if node_id:
        o._kind, o._id = "node", int(node_id)
    return o


def _anim_time(frame):
    return _om1.MTime(float(frame), _om1.MTime.uiUnit())


def _anim_data(fn, obj):
    """The delta record a function set reads: callback data on an MObject."""
    if not hasattr(obj, "_kind") or obj._kind != "data":
        _anim_fail()
    return getattr(obj, "_data", None) or {}


# The 1.0 kind table's keyframe-delta families. MObject.hasFn answers MFn::kKeyframeDelta from any of them.
_FN_PARENTS = getattr(_om1, "_FN_PARENTS", None)
if isinstance(_FN_PARENTS, dict):
    for _delta in (
        "kKeyframeDeltaMove", "kKeyframeDeltaScale", "kKeyframeDeltaAddRemove", "kKeyframeDeltaBlockAddRemove",
        "kKeyframeDeltaInfType", "kKeyframeDeltaTangent", "kKeyframeDeltaWeighted", "kKeyframeDeltaBreakdown",
    ):
        _FN_PARENTS.setdefault(_delta, ("kKeyframeDelta",))
    del _delta

# The host's deformer and character node types, as the 1.0 kind table names the reference's kinds.
for _type, _kind in (
    ("ffd", "kFFD"), ("wire", "kWire"), ("lattice", "kLattice"), ("baseLattice", "kBaseLattice"),
    ("motionPath", "kMotionPath"), ("character", "kCharacter"), ("clipChannel", "kClip"),
):
    _kind_value = getattr(_om1.MFn, _kind, None)
    if _kind_value is None:
        continue
    _table = getattr(_om1, "_FN_FOR_TYPE", None)
    if isinstance(_table, dict):
        _table.setdefault(_type, _kind_value)
    _special = getattr(_om1, "_SPECIAL_TYPE_FN", None)
    if isinstance(_special, dict):
        _special.setdefault(_type, _kind)
del _type, _kind, _kind_value, _table, _special


# ---------------------------------------------------------------------------------------------------------------------
# The keyframe deltas, as the reference's function sets over the callback data.


class MFnKeyframeDelta(_om1.MFnBase):
    """A keyframe edit: the curve it changed and which key."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDelta):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDelta

    def paramCurve(self, status=None):
        _anim_status(status)
        return _anim_node(_anim_data(None, self._obj).get("curve", 0))

    def keyIndex(self, status=None):
        _anim_status(status)
        return int(_anim_data(None, self._obj).get("index", 0))

    @staticmethod
    def className():
        return "MFnKeyframeDelta"


class MFnKeyframeDeltaAddRemove(MFnKeyframeDelta):
    """A key added, removed or replaced."""

    kAdded = 0
    kRemoved = 1
    kReplaced = 2

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaAddRemove):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaAddRemove

    def deltaType(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        if data.get("replaced"):
            return self.kReplaced
        return self.kAdded if data.get("added") else self.kRemoved

    def value(self, status=None):
        _anim_status(status)
        return float(_anim_data(None, self._obj).get("value", 0.0))

    def time(self, status=None):
        _anim_status(status)
        return _anim_time(_anim_data(None, self._obj).get("time", 0.0))

    def keyIndex(self, status=None):
        _anim_status(status)
        return int(_anim_data(None, self._obj).get("index", 0))

    def replacedValue(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        return float(data.get("replacedValue", data.get("value", 0.0)))

    @staticmethod
    def className():
        return "MFnKeyframeDeltaAddRemove"


class MFnKeyframeDeltaMove(MFnKeyframeDelta):
    """A key whose time or value changed."""

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaMove):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaMove

    def previousIndex(self, status=None):
        _anim_status(status)
        return int(_anim_data(None, self._obj).get("previousIndex", 0))

    def currentTime(self, status=None):
        _anim_status(status)
        return _anim_time(_anim_data(None, self._obj).get("time", 0.0))

    def previousTime(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        return _anim_time(data.get("previousTime", data.get("time", 0.0)))

    def currentValue(self, status=None):
        _anim_status(status)
        return float(_anim_data(None, self._obj).get("value", 0.0))

    def previousValue(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        return float(data.get("previousValue", data.get("value", 0.0)))

    @staticmethod
    def className():
        return "MFnKeyframeDeltaMove"


class MFnKeyframeDeltaScale(MFnKeyframeDelta):
    """Keys scaled about a pivot."""

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaScale):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaScale

    def _field(self, name, status):
        _anim_status(status)
        return _anim_time(_anim_data(None, self._obj).get(name, 0.0))

    def startTime(self, status=None):
        return self._field("startTime", status)

    def endTime(self, status=None):
        return self._field("endTime", status)

    def currentStartTime(self, status=None):
        return self._field("currentStartTime", status)

    def currentEndTime(self, status=None):
        return self._field("currentEndTime", status)

    def pivotTime(self, status=None):
        return self._field("pivotTime", status)

    @staticmethod
    def className():
        return "MFnKeyframeDeltaScale"


class MFnKeyframeDeltaTangent(MFnKeyframeDelta):
    """A key's in or out tangent that changed."""

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaTangent):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaTangent

    def previousTangentType(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        return int(data.get("previousInTangent" if data.get("inTangent") is not None else "previousOutTangent", 0))

    def currentTangentType(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        return int(data.get("inTangent" if data.get("inTangent") is not None else "outTangent", 0))

    def getPreviousPosition(self, x, y):
        data = _anim_data(None, self._obj)
        _put(x, float(data.get("previousX", 0.0)))
        _put(y, float(data.get("previousY", 0.0)))
        return _om1.MStatus()

    def getCurrentPosition(self, x, y):
        data = _anim_data(None, self._obj)
        _put(x, float(data.get("x", 0.0)))
        _put(y, float(data.get("y", 0.0)))
        return _om1.MStatus()

    def isInTangent(self, status=None):
        _anim_status(status)
        data = _anim_data(None, self._obj)
        return data.get("inTangent") is not None

    @staticmethod
    def className():
        return "MFnKeyframeDeltaTangent"


class MFnKeyframeDeltaBreakdown(MFnKeyframeDelta):
    """A key made or unmade a breakdown."""

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaBreakdown):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaBreakdown

    def wasBreakdown(self, status=None):
        _anim_status(status)
        return bool(_anim_data(None, self._obj).get("wasBreakdown"))

    def isBreakdown(self, status=None):
        _anim_status(status)
        return bool(_anim_data(None, self._obj).get("isBreakdown"))

    @staticmethod
    def className():
        return "MFnKeyframeDeltaBreakdown"


class MFnKeyframeDeltaWeighted(MFnKeyframeDelta):
    """A curve changed between weighted and unweighted tangents."""

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaWeighted):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaWeighted

    def wasWeighted(self, status=None):
        _anim_status(status)
        return bool(_anim_data(None, self._obj).get("wasWeighted"))

    @staticmethod
    def className():
        return "MFnKeyframeDeltaWeighted"


class MFnKeyframeDeltaInfType(MFnKeyframeDelta):
    """A curve's pre- or post-infinity type changed."""

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaInfType):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaInfType

    def previousInfinityType(self, status=None):
        _anim_status(status)
        return int(_anim_data(None, self._obj).get("previousInfinity", 0))

    def currentInfinityType(self, status=None):
        _anim_status(status)
        return int(_anim_data(None, self._obj).get("infinity", 0))

    def isPreInfinity(self, status=None):
        _anim_status(status)
        return bool(_anim_data(None, self._obj).get("isPreInfinity"))

    @staticmethod
    def className():
        return "MFnKeyframeDeltaInfType"


class MFnKeyframeDeltaBlockAddRemove(MFnKeyframeDelta):
    """A whole run of keys added or removed at once."""

    kAdded = 0
    kRemoved = 1

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kKeyframeDeltaBlockAddRemove):
            _anim_fail()

    def type(self):
        return _om1.MFn.kKeyframeDeltaBlockAddRemove

    def deltaType(self, status=None):
        _anim_status(status)
        return self.kAdded if _anim_data(None, self._obj).get("added") else self.kRemoved

    def startTime(self, status=None):
        _anim_status(status)
        return _anim_time(_anim_data(None, self._obj).get("startTime", 0.0))

    def endTime(self, status=None):
        _anim_status(status)
        return _anim_time(_anim_data(None, self._obj).get("endTime", 0.0))

    def numKeys(self, status=None):
        _anim_status(status)
        return len(_anim_data(None, self._obj).get("times") or [])

    def getValues(self, values, status=None):
        _anim_status(status)
        _anim_fill(values, [float(v) for v in _anim_data(None, self._obj).get("values") or []])
        return None

    def getTimes(self, times, status=None):
        _anim_status(status)
        _anim_fill(times, [_anim_time(t) for t in _anim_data(None, self._obj).get("times") or []])
        return None

    @staticmethod
    def className():
        return "MFnKeyframeDeltaBlockAddRemove"


# ---------------------------------------------------------------------------------------------------------------------
# MAnimMessage: the animation callbacks, and the keyframe deltas they are given.


_ANIM_DELTA_FN = {
    # The kind numbers the message layer's delta data carries (the 2.0 numbers); the 1.0 core maps them to the
    # reference's 1.0 kinds, so a delta object made here answers the same hasFn as one converted by _to1.
    "move": 951,
    "addRemove": 953,
    "tangent": 956,
    "breakdown": 958,
}
_ANIM_DELTA_FN_DEFAULT = 950


def _anim_delta_object(record):
    """One delta from the host as an MObject the 1.0 delta function sets read."""
    o = _om1.MObject()
    o._kind = "data"
    o._fn = _ANIM_DELTA_FN.get(record.get("type"), _ANIM_DELTA_FN_DEFAULT)
    o._data = dict(record)
    return o


_anim_watches = {}
_anim_watch_ids = _itertools.count(1 << 42)
_anim_previous_hook = [None]


def _anim_callback(kind, function, client, node=-1, local=False):
    """Register one callback: a host watch for the events it hears, an id MMessage.removeCallback can take back."""
    if not callable(function):
        _anim_fail("(kInvalidParameter): The callback is not callable")
    if local:
        return _om1._cb_local(kind, function, client)
    watch = {"kind": "animCurveEdited" if kind == "curves" else "animKeyframeEdited", "msg": -1, "node": int(node)}
    id = _om1._cb_add("anim1", function, client, watch, node=node)
    _anim_watches[id] = {"kind": kind, "fn": function, "client": client}
    return id


def _anim_dispatch(hooks, id, payload):
    """The host's message hook: answer this module's ids, hand the rest to the hook already installed."""
    record = _anim_watches.get(id)
    if record is None:
        previous = _anim_previous_hook[0]
        return previous(hooks, id, payload) if previous is not None else ""
    try:
        data = _json.loads(payload or "{}")
        if record["kind"] == "curves":
            objs = _om1.MObjectArray([_anim_node(n) for n in data.get("nodes") or []])
            record["fn"](objs, record["client"])
        else:
            objs = _om1.MObjectArray([_anim_delta_object(d) for d in data.get("deltas") or []])
            record["fn"](objs, record["client"])
    except Exception as exc:
        try:
            _om1._cb_show_error(exc)
        except Exception:
            pass
    return ""


def _anim_install_hook():
    module = _sys.modules.get("aztek.api.OpenAztek")
    hooks = getattr(module, "_Hooks", None) if module is not None else None
    if hooks is None:
        return
    previous = getattr(hooks, "message", None)
    if previous is None or previous is _anim_dispatch:
        return
    _anim_previous_hook[0] = previous
    hooks.message = _anim_dispatch


class MAnimMessage(_om1.MMessage):
    """The animation messages: curve edits, their keyframe deltas, and the callbacks that check or bake results."""

    __module__ = "aztek.OpenAztekAnim"

    @staticmethod
    def className():
        return "MAnimMessage"

    @staticmethod
    def addAnimCurveEditedCallback(function, clientData=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_callback("curves", function, clientData)

    @staticmethod
    def addAnimKeyframeEditedCallback(*args):
        # (function, clientData=, ReturnStatus=) or (node, function, clientData=, ReturnStatus=)
        if args and hasattr(args[0], "_kind"):
            node, function = args[0], args[1] if len(args) > 1 else None
            client = args[2] if len(args) > 2 else None
            status = args[3] if len(args) > 3 else None
            _anim_status(status)
            return _anim_callback("deltas", function, client, node=_om1._cb_node_id(node))
        function = args[0] if args else None
        client = args[1] if len(args) > 1 else None
        status = args[2] if len(args) > 2 else None
        _anim_status(status)
        return _anim_callback("deltas", function, client)

    @staticmethod
    def addNodeAnimKeyframeEditedCallback(animNode, function, clientData=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_callback("deltas", function, clientData, node=_om1._cb_node_id(animNode))

    @staticmethod
    def addAnimKeyframeEditCheckCallback(function, clientData=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_callback("check", function, clientData, local=True)

    @staticmethod
    def addPreBakeResultsCallback(function, clientData=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_callback("bake", function, clientData, local=True)

    @staticmethod
    def addPostBakeResultsCallback(function, clientData=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_callback("bake", function, clientData, local=True)

    @staticmethod
    def addDisableImplicitControlCallback(function, clientData=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_callback("bake", function, clientData, local=True)

    @staticmethod
    def flushAnimKeyframeEditedCallbacks():
        """Keyframe callbacks are called when each command ends, so none are waiting."""
        return None


_anim_install_hook()


# ---------------------------------------------------------------------------------------------------------------------
# MAnimControl: the playback clock, its range and its defaults, through playbackOptions and play.


def _one(value, default=None):
    """A command's one answer, whether it comes as a value or a one-element list."""
    if isinstance(value, (list, tuple)):
        return value[0] if value else default
    return default if value is None else value


_TANGENT_BY_NAME = {
    "fixed": 1, "linear": 2, "flat": 3, "spline": 4, "smooth": 4, "step": 5, "slow": 6, "fast": 7,
    "clamped": 8, "plateau": 9, "stepnext": 10, "auto": 11, "automix": 12, "autoease": 13, "autocustom": 14,
}
_TANGENT_NAMES = {1: "fixed", 2: "linear", 3: "flat", 4: "spline", 5: "step", 6: "slow", 7: "fast", 8: "clamped",
                  9: "plateau", 10: "stepnext", 11: "auto", 12: "automix", 13: "autoease", 14: "autocustom"}


class MAnimControl:
    """The animation clock: the current time, the playback and animation ranges, looping, speed and the key defaults."""

    __module__ = "aztek.OpenAztekAnim"

    kPlaybackOnce = 0
    kPlaybackLoop = 1
    kPlaybackOscillate = 2
    # The 2.0 spellings a 1.0 script may still carry.
    kPlayOnce = 0
    kPlayLoop = 1
    kPlayOscillate = 2

    kPlaybackViewAll = 0
    kPlaybackViewActive = 1

    _PLAY = {0: "once", 1: "continuous", 2: "oscillate"}
    _PLAY_NAMES = {"once": 0, "continuous": 1, "loop": 1, "oscillate": 2}
    _VIEW = {0: "all", 1: "active"}
    _VIEW_NAMES = {"all": 0, "active": 1}

    @staticmethod
    def className():
        return "MAnimControl"

    @staticmethod
    def isValid():
        return True

    @staticmethod
    def playbackMode():
        return MAnimControl._PLAY_NAMES.get(str(_one(_cmds.playbackOptions(q=True, loop=True))), MAnimControl.kPlaybackLoop)

    @staticmethod
    def setPlaybackMode(newMode):
        _cmds.playbackOptions(loop=MAnimControl._PLAY[int(newMode)])
        return _om1.MStatus()

    @staticmethod
    def viewMode():
        return MAnimControl._VIEW_NAMES.get(str(_one(_cmds.playbackOptions(q=True, view=True))), MAnimControl.kPlaybackViewAll)

    @staticmethod
    def setViewMode(newMode):
        _cmds.playbackOptions(view=MAnimControl._VIEW[int(newMode)])
        return _om1.MStatus()

    @staticmethod
    def playbackBy():
        return float(_one(_cmds.playbackOptions(q=True, by=True), 1.0))

    @staticmethod
    def setPlaybackBy(newTime):
        _cmds.playbackOptions(by=float(newTime))
        return _om1.MStatus()

    @staticmethod
    def minTime():
        return _anim_time(_one(_cmds.playbackOptions(q=True, minTime=True), 0.0))

    @staticmethod
    def maxTime():
        return _anim_time(_one(_cmds.playbackOptions(q=True, maxTime=True), 0.0))

    @staticmethod
    def setMinTime(newMinTime):
        _cmds.playbackOptions(minTime=newMinTime.asUnits(_om1.MTime.uiUnit()))
        return _om1.MStatus()

    @staticmethod
    def setMaxTime(newMaxTime):
        _cmds.playbackOptions(maxTime=newMaxTime.asUnits(_om1.MTime.uiUnit()))
        return _om1.MStatus()

    @staticmethod
    def setMinMaxTime(minTime, maxTime):
        _cmds.playbackOptions(
            minTime=minTime.asUnits(_om1.MTime.uiUnit()), maxTime=maxTime.asUnits(_om1.MTime.uiUnit())
        )
        return _om1.MStatus()

    @staticmethod
    def animationStartTime():
        return _anim_time(_one(_cmds.playbackOptions(q=True, animationStartTime=True), 0.0))

    @staticmethod
    def animationEndTime():
        return _anim_time(_one(_cmds.playbackOptions(q=True, animationEndTime=True), 0.0))

    @staticmethod
    def setAnimationStartTime(newStartTime):
        _cmds.playbackOptions(animationStartTime=newStartTime.asUnits(_om1.MTime.uiUnit()))
        return _om1.MStatus()

    @staticmethod
    def setAnimationEndTime(newEndTime):
        _cmds.playbackOptions(animationEndTime=newEndTime.asUnits(_om1.MTime.uiUnit()))
        return _om1.MStatus()

    @staticmethod
    def setAnimationStartEndTime(newStartTime, newEndTime):
        _cmds.playbackOptions(
            animationStartTime=newStartTime.asUnits(_om1.MTime.uiUnit()),
            animationEndTime=newEndTime.asUnits(_om1.MTime.uiUnit()),
        )
        return _om1.MStatus()

    @staticmethod
    def currentTime():
        return _anim_time(_one(_cmds.currentTime(q=True), 0.0))

    @staticmethod
    def setCurrentTime(newTime):
        _cmds.currentTime(newTime.asUnits(_om1.MTime.uiUnit()))
        return _om1.MStatus()

    @staticmethod
    def playbackSpeed():
        return float(_one(_cmds.playbackOptions(q=True, playbackSpeed=True), 1.0))

    @staticmethod
    def setPlaybackSpeed(newSpeed):
        _cmds.playbackOptions(playbackSpeed=float(newSpeed))
        return _om1.MStatus()

    @staticmethod
    def playForward():
        _cmds.play(state=True, forward=True)
        return _om1.MStatus()

    @staticmethod
    def playBackward():
        _cmds.play(state=True, forward=False)
        return _om1.MStatus()

    @staticmethod
    def isPlaying():
        return bool(_one(_cmds.play(q=True, state=True), False))

    @staticmethod
    def isScrubbing():
        return False

    @staticmethod
    def stop():
        _cmds.play(state=False)
        return _om1.MStatus()

    @staticmethod
    def autoKeyMode():
        return bool(_one(_cmds.autoKeyframe(q=True, state=True), False))

    @staticmethod
    def setAutoKeyMode(mode):
        _cmds.autoKeyframe(state=bool(mode))
        return _om1.MStatus()

    @staticmethod
    def _tangent_global(flag):
        value = _one(_cmds.keyTangent(g=True, q=True, **{flag: True}), "auto")
        return _TANGENT_BY_NAME.get(str(value).lower(), 11)

    @staticmethod
    def globalInTangentType(ReturnStatus=None):
        _anim_status(ReturnStatus)
        return MAnimControl._tangent_global("inTangentType")

    @staticmethod
    def setGlobalInTangentType(tangentType):
        _cmds.keyTangent(g=True, inTangentType=_TANGENT_NAMES[int(tangentType)])
        return _om1.MStatus()

    @staticmethod
    def globalOutTangentType(ReturnStatus=None):
        _anim_status(ReturnStatus)
        return MAnimControl._tangent_global("outTangentType")

    @staticmethod
    def setGlobalOutTangentType(tangentType):
        _cmds.keyTangent(g=True, outTangentType=_TANGENT_NAMES[int(tangentType)])
        return _om1.MStatus()

    @staticmethod
    def weightedTangents(ReturnStatus=None):
        _anim_status(ReturnStatus)
        return bool(_one(_cmds.keyTangent(g=True, q=True, weightedTangents=True), False))

    @staticmethod
    def setWeightedTangents(weightState):
        _cmds.keyTangent(g=True, weightedTangents=bool(weightState))
        return _om1.MStatus()


# ---------------------------------------------------------------------------------------------------------------------
# MAnimCurveChange: the keys a curve had before an edit, to undo and redo it.


class MAnimCurveChange:
    """What the edits given this object did: each curve's keys before the first of them, and after the last when undone."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, ReturnStatus=None):
        self._before = {}
        self._after = {}
        self._interactive = False
        _anim_status(ReturnStatus)

    @staticmethod
    def className():
        return "MAnimCurveChange"

    def _keep(self, curve):
        curve = int(curve)
        if curve not in self._before:
            self._before[curve] = _om1._api("anim.keys", id=curve)
            self._after.pop(curve, None)

    def undoIt(self):
        for curve, keys in list(self._before.items()):
            self._after[curve] = _om1._api("anim.keys", id=curve)
            _om1._api("anim.setKeys", id=curve, keys=keys)
        return _om1.MStatus()

    def redoIt(self):
        for curve, keys in list(self._after.items()):
            _om1._api("anim.setKeys", id=curve, keys=keys)
        return _om1.MStatus()

    def isInteractive(self):
        return bool(self._interactive)

    def setInteractive(self, value):
        self._interactive = bool(value)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# MAnimUtil: which plugs are animated, by which curves or constraints.


def _anim_node_object(obj):
    return obj.node() if type(obj).__name__ == "MDagPath" else obj


def _anim_node_id(obj):
    node = _anim_node_object(obj)
    return int(node._id) if getattr(node, "_kind", None) in ("node", "world") else 0


def _anim_node_exists(node_id):
    try:
        return bool(_om1._api("node.exists", id=node_id))
    except Exception:
        return False


def _anim_plug_named(name):
    try:
        return _om1.MSelectionList().add(str(name)).getPlug(0)
    except Exception:
        return _om1.MPlug()


def _anim_same_plug(name, plug):
    try:
        return str(name) == str(plug.name()) or _anim_plug_named(name) == plug
    except Exception:
        return False


def _anim_curves_on(node_id, prefix):
    """(plug name, curve id) for the curves of one kind animating a node."""
    if not node_id:
        return []
    try:
        pairs = _om1._api("anim.curves", id=int(node_id))
    except Exception:
        return []
    out = []
    for pair in pairs:
        try:
            plug, curve = pair
            info = _om1._api("node.info", id=int(curve))
        except Exception:
            continue
        if info and str(info.get("type", "")).startswith(prefix):
            out.append((str(plug), int(curve)))
    return out


class MAnimUtil:
    """The animation queries a tool makes: what is animated, by which curve, set-driven key or constraint."""

    __module__ = "aztek.OpenAztekAnim"

    @staticmethod
    def className():
        return "MAnimUtil"

    @staticmethod
    def _nodes(obj, check_parent):
        if type(obj).__name__ == "MSelectionList":
            return [obj.getDependNode(i) for i in range(obj.length())]
        nodes = [_anim_node_object(obj)]
        if check_parent and type(obj).__name__ == "MDagPath":
            path = _om1.MDagPath(obj)
            while path.length() > 1:
                path.pop()
                nodes.append(path.node())
        return nodes

    @staticmethod
    def isAnimated(obj, checkParent=False, ReturnStatus=None):
        _anim_status(ReturnStatus)
        if type(obj).__name__ == "MPlug":
            return len(MAnimUtil._animation_of(obj)) > 0
        return any(_anim_curves_on(_anim_node_id(node), "animCurveT") for node in MAnimUtil._nodes(obj, checkParent))

    @staticmethod
    def _animation_of(plug):
        node = plug.node()
        node_id = int(node._id) if getattr(node, "_kind", None) == "node" else 0
        name = str(plug.name())
        return [curve for curve_name, curve in _anim_curves_on(node_id, "animCurveT") if _anim_same_plug(curve_name, plug)]

    @staticmethod
    def findAnimatedPlugs(obj, animatedPlugs=None, checkParent=False, ReturnStatus=None):
        _anim_status(ReturnStatus)
        array = animatedPlugs if animatedPlugs is not None else _om1.MPlugArray()
        for node in MAnimUtil._nodes(obj, checkParent):
            for plug_name, _curve in _anim_curves_on(_anim_node_id(node), "animCurveT"):
                array.append(_anim_plug_named(plug_name))
        return (len(array) > 0) if animatedPlugs is not None else array

    @staticmethod
    def findAnimation(plug, animation=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        array = animation if animation is not None else _om1.MObjectArray()
        for curve in MAnimUtil._animation_of(plug):
            array.append(_anim_node(curve))
        return (len(array) > 0) if animation is not None else array

    @staticmethod
    def findSetDrivenKeyAnimation(plug, animation=None, drivers=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        curves = animation if animation is not None else _om1.MObjectArray()
        driven = drivers if drivers is not None else _om1.MPlugArray()
        node = plug.node()
        node_id = int(node._id) if getattr(node, "_kind", None) == "node" else 0
        for plug_name, curve in _anim_curves_on(node_id, "animCurveU"):
            if not _anim_same_plug(plug_name, plug):
                continue
            curves.append(_anim_node(curve))
            try:
                input_plug = _om1.MFnDependencyNode(_anim_node(curve)).findPlug("input", False)
                source = input_plug.source()
            except Exception:
                source = _om1.MPlug()
            if not source.isNull():
                driven.append(source)
        found = len(curves) > 0
        return found if animation is not None else (curves, driven)

    @staticmethod
    def findConstraint(plug, constraint=None, targets=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        source = plug.source()
        node = source.node() if not source.isNull() else _om1.MObject()
        is_constraint = not node.isNull() and node.hasFn(_om1.MFn.kConstraint)
        out_constraint = node if is_constraint else _om1.MObject()
        out_targets = targets if targets is not None else _om1.MObjectArray()
        if is_constraint:
            node_id = int(node._id)
            prefix = None
            try:
                prefix = _om1.MFnDependencyNode(node).name() + "."
            except Exception:
                prefix = None
            seen = []
            if prefix:
                for src, dst in _om1._api("node.connections", id=node_id) or []:
                    if not str(dst).startswith(prefix + "target"):
                        continue
                    try:
                        target_node = _om1.MSelectionList().add(str(src)).getPlug(0).node()
                    except Exception:
                        continue
                    if not target_node.isNull() and target_node not in seen:
                        seen.append(target_node)
                        out_targets.append(target_node)
        if constraint is not None:
            _copy(constraint, out_constraint)
            return is_constraint
        return (out_constraint, out_targets)

    @staticmethod
    def findAnimatablePlugs(selectionList, animatablePlugs=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        array = animatablePlugs if animatablePlugs is not None else _om1.MPlugArray()
        for i in range(selectionList.length()):
            node = selectionList.getDependNode(i)
            try:
                name = _om1.MFnDependencyNode(node).name()
                keyable = _cmds.listAttr(name, keyable=True) or []
            except Exception:
                continue
            for attr in keyable:
                try:
                    array.append(_om1.MSelectionList().add(name + "." + str(attr)).getPlug(0))
                except Exception:
                    pass
        return (len(array) > 0) if animatablePlugs is not None else array


# ---------------------------------------------------------------------------------------------------------------------
# MFnAnimCurve: a curve's keys, the plug it drives, and the key defaults around them.

# MObject.hasFn answers MFn::kAnimCurve from any of the curve kinds.
_FN_PARENTS = getattr(_om1, "_FN_PARENTS", None)
if isinstance(_FN_PARENTS, dict):
    for _curve in (
        "kAnimCurveTimeToAngular", "kAnimCurveTimeToDistance", "kAnimCurveTimeToTime", "kAnimCurveTimeToUnitless",
        "kAnimCurveUnitlessToAngular", "kAnimCurveUnitlessToDistance", "kAnimCurveUnitlessToTime",
        "kAnimCurveUnitlessToUnitless",
    ):
        _FN_PARENTS.setdefault(_curve, ("kAnimCurve",))
    del _curve

_CURVE_NODE_NAMES = ["animCurveTA", "animCurveTL", "animCurveTT", "animCurveTU",
                     "animCurveUA", "animCurveUL", "animCurveUT", "animCurveUU"]
_CURVE_FN = {
    "animCurveTA": 0, "animCurveTL": 1, "animCurveTT": 2, "animCurveTU": 3,
    "animCurveUA": 4, "animCurveUL": 5, "animCurveUT": 6, "animCurveUU": 7,
}
_INFINITY_BY_NAME = {"constant": 0, "linear": 1, "cycle": 3, "cycleRelative": 4, "oscillate": 5}
_INFINITY_NAME = {0: "constant", 1: "linear", 3: "cycle", 4: "cycleRelative", 5: "oscillate"}


def _anim_curve_node(name):
    o = _om1.MObject()
    o._kind, o._id = "node", int(name)
    return o


def _anim_curve_node_id(obj):
    if type(obj).__name__ == "MPlug":
        obj = obj.node()
    if type(obj).__name__ == "MDagPath":
        obj = obj.node()
    return int(obj._id) if getattr(obj, "_kind", None) == "node" else 0


def _anim_curve_json(curve):
    return [list(k) for k in _om1._api("anim.keys", id=curve).get("keys") or []]


def _anim_curve_full_keys(curve):
    return _om1._api("anim.keys", id=curve)


def _anim_curve_set(curve, keys, weighted=None):
    data = {"keys": keys}
    _om1._api("anim.setKeys", id=curve, keys=data)
    if weighted is not None:
        _cmds.keyTangent(_om1.MFnDependencyNode(_anim_curve_node(curve)).name(), edit=True, weightedTangents=bool(weighted))


def _anim_curve_attr_name(attr):
    spec = getattr(attr, "_attr", None)
    if isinstance(spec, dict):
        return spec.get("name") or spec.get("short") or ""
    return str(spec or "")


def _anim_curve_time_value(value):
    return float(value.asUnits(_om1.MTime.uiUnit())) if isinstance(value, _om1.MTime) else float(value)


class MFnAnimCurve(_om1.MFnDependencyNode):
    """An animation curve: its keyframes, their tangents and locks, its infinities, and the plug it drives."""

    __module__ = "aztek.OpenAztekAnim"

    kAnimCurveTA = 0
    kAnimCurveTL = 1
    kAnimCurveTT = 2
    kAnimCurveTU = 3
    kAnimCurveUA = 4
    kAnimCurveUL = 5
    kAnimCurveUT = 6
    kAnimCurveUU = 7
    kAnimCurveUnknown = 8

    kTangentGlobal = 0
    kTangentFixed = 1
    kTangentLinear = 2
    kTangentFlat = 3
    kTangentSmooth = 4
    kTangentSlow = 5
    kTangentStep = 6
    kTangentFast = 7
    kTangentClamped = 8
    kTangentPlateau = 9
    kTangentStepNext = 10
    kTangentAuto = 11
    kTangentAutoMix = 12
    kTangentAutoEase = 13
    kTangentAutoCustom = 14

    kConstant = 0
    kLinear = 1
    kCycle = 3
    kCycleRelative = 4
    kOscillate = 5

    def __init__(self, obj=None, ReturnStatus=None):
        self._target = None
        self._obj = _om1.MObject()
        self._path = None
        if obj is not None:
            if isinstance(obj, _om1.MPlug):
                self._target = _om1.MPlug(obj)
                source = obj.source()
                if not source.isNull() and source.node().hasFn(_om1.MFn.kAnimCurve):
                    self._obj = source.node()
                else:
                    self._obj = _om1.MObject()
            else:
                self.setObject(obj)
        _anim_status(ReturnStatus)

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kAnimCurve):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnAnimCurve"

    # The curve's keys, as the host keeps them.

    def _keys(self):
        return _anim_curve_json(self._id())

    def _set_keys(self, keys):
        _anim_curve_set(self._id(), keys)

    def _keep(self, change):
        if change is not None:
            change._keep(self._id())

    def _driven_plug(self):
        if self._target is not None:
            return self._target
        curve_name = None
        try:
            curve_name = str(_om1.MFnDependencyNode(self._obj).name())
        except Exception:
            return None
        for source, dest in _om1._api("node.connections", id=self._id()) or []:
            if str(source).startswith(curve_name + ".") and not str(dest).startswith(curve_name + "."):
                return _anim_plug_named(dest)
        return None

    def _type_for_plug(self, plug, timed):
        try:
            name = str(plug.name())
            node, _, attr = name.rpartition(".")
            kind = str(_cmds.getAttr(name, type=True))
            if kind in ("double", "float", "long", "short", "bool", "string", "time", "double3", "float3"):
                exact = str(_cmds.attributeQuery(attr, node=node, attributeType=True))
                kind = exact if exact.endswith("Angle") or exact.endswith("Linear") or exact == "time" else kind
        except Exception:
            kind = "double"
        if timed:
            return 0 if kind in ("doubleAngle", "floatAngle") else 1 if kind in ("doubleLinear", "floatLinear") else 2 if kind == "time" else 3
        return 4 if kind in ("doubleAngle", "floatAngle") else 5 if kind in ("doubleLinear", "floatLinear") else 6 if kind == "time" else 7

    def _create_curve(self, curve_type, name=None):
        kw = {"skipSelect": True}
        if name:
            kw["name"] = str(name)
        made = _cmds.createNode(_CURVE_NODE_NAMES[int(curve_type)], **kw)
        self._obj = _om1.MSelectionList().add(made).getDependNode(0)
        return made

    def _ensure_curve(self):
        if not self._obj.isNull():
            return
        if self._target is None:
            _anim_fail("(kFailure): The curve drives no plug")
        plug = self._target
        plug_name = str(plug.name())
        node, _, attr = plug_name.rpartition(".")
        curve_name = node.replace("|", "_").rsplit(":", 1)[-1] + "_" + attr
        curve_type = self._type_for_plug(plug, True)
        made = self._create_curve(curve_type, curve_name)
        _cmds.connectAttr(made + ".output", plug_name, force=True)

    # Creation.

    def create(self, *args):
        args = list(args)
        modifier = None
        if args and type(args[-1]).__name__ in ("MDGModifier", "MDagModifier"):
            modifier = args.pop()
        curve_type = None
        plug = None
        if args and isinstance(args[0], int):
            curve_type = int(args[0])
        elif args and isinstance(args[0], _om1.MPlug):
            plug = _om1.MPlug(args[0])
            if len(args) > 1 and isinstance(args[1], int):
                curve_type = int(args[1])
        else:
            node = args[0]
            attr = args[1] if len(args) > 1 else None
            if len(args) > 2 and isinstance(args[2], int):
                curve_type = int(args[2])
            try:
                node_name = str(_om1.MFnDependencyNode(node).name())
                plug = _anim_plug_named(node_name + "." + _anim_curve_attr_name(attr))
            except Exception:
                plug = None
        if plug is not None and not plug.isNull():
            self._target = _om1.MPlug(plug)
            source = plug.source()
            if not source.isNull() and source.node().hasFn(_om1.MFn.kAnimCurve):
                self._obj = source.node()
                return self.object()
            self._obj = _om1.MObject()
            if curve_type is not None:
                plug_name = str(plug.name())
                node, _, attr = plug_name.rpartition(".")
                made = self._create_curve(curve_type, node.replace("|", "_").rsplit(":", 1)[-1] + "_" + attr)
                _cmds.connectAttr(made + ".output", plug_name, force=True)
            else:
                self._ensure_curve()
            return self.object()
        self._create_curve(curve_type if curve_type is not None else self.kAnimCurveTU)
        return self.object()

    # The curve's kind and its values.

    def animCurveType(self, status=None):
        _anim_status(status)
        try:
            info = _om1._api("node.info", id=self._id())
            for entry in info.get("chain") or []:
                if entry in _CURVE_FN:
                    return _CURVE_FN[entry]
        except Exception:
            pass
        return self.kAnimCurveUnknown

    def timedAnimCurveTypeForPlug(self, plug, status=None):
        _anim_status(status)
        curve_type = self._type_for_plug(plug, True)
        return curve_type

    def unitlessAnimCurveTypeForPlug(self, plug, status=None):
        _anim_status(status)
        curve_type = self._type_for_plug(plug, False)
        return curve_type

    def isStatic(self, status=None):
        _anim_status(status)
        return not self._keys()

    def numKeyframes(self, status=None):
        _anim_status(status)
        return len(self._keys())

    def numKeys(self, status=None):
        _anim_status(status)
        return len(self._keys())

    def isTimeInput(self, status=None):
        _anim_status(status)
        return self.animCurveType() <= self.kAnimCurveTU

    def isUnitlessInput(self, status=None):
        _anim_status(status)
        return self.animCurveType() > self.kAnimCurveTU

    def evaluate(self, *args):
        if not args:
            _anim_fail()
        at = args[0]
        value = self._evaluate(at)
        if len(args) == 1:
            return value
        out = args[1]
        if out is None:
            return _om1.MStatus()
        if type(out).__name__ == "MTime":
            _copy(out, _anim_time(value))
        else:
            _put(out, float(value))
        return _om1.MStatus()

    def _evaluate(self, at):
        keys = self._keys()
        if not keys:
            return 0.0
        frame = _anim_curve_time_value(at)
        first, last = float(keys[0][0]), float(keys[-1][0])
        span = last - first
        if span <= 0.0:
            return float(keys[0][1])
        if frame < first:
            mode = self.preInfinityType()
            if mode == self.kLinear:
                if len(keys) < 2:
                    return float(keys[0][1])
                slope = (float(keys[1][1]) - float(keys[0][1])) / (float(keys[1][0]) - first)
                return float(keys[0][1]) + (frame - first) * slope
            if mode == self.kCycle:
                frame = first + ((frame - first) % span)
            elif mode == self.kCycleRelative:
                cycles = int((frame - first) // span)
                frame = first + ((frame - first) % span)
                extra = cycles * (float(keys[-1][1]) - float(keys[0][1]))
                return extra + float(_om1._api("anim.eval", id=self._id(), frame=frame))
            elif mode == self.kOscillate:
                period = 2.0 * span
                pos = (frame - first) % period
                frame = first + (pos if pos <= span else period - pos)
            else:
                return float(keys[0][1])
        elif frame > last:
            mode = self.postInfinityType()
            if mode == self.kLinear:
                if len(keys) < 2:
                    return float(keys[-1][1])
                slope = (float(keys[-1][1]) - float(keys[-2][1])) / (last - float(keys[-2][0]))
                return float(keys[-1][1]) + (frame - last) * slope
            if mode == self.kCycle:
                frame = first + ((frame - first) % span)
            elif mode == self.kCycleRelative:
                cycles = int((frame - first) // span)
                frame = first + ((frame - first) % span)
                extra = cycles * (float(keys[-1][1]) - float(keys[0][1]))
                return extra + float(_om1._api("anim.eval", id=self._id(), frame=frame))
            elif mode == self.kOscillate:
                period = 2.0 * span
                pos = (frame - first) % period
                frame = first + (pos if pos <= span else period - pos)
            else:
                return float(keys[-1][1])
        return float(_om1._api("anim.eval", id=self._id(), frame=frame))

    def _at(self, index):
        keys = self._keys()
        index = int(index)
        if not 0 <= index < len(keys):
            raise IndexError("MFnAnimCurve key index out of range")
        return keys

    def time(self, index, status=None):
        _anim_status(status)
        return _anim_time(self._at(index)[index][0])

    def value(self, index, status=None):
        _anim_status(status)
        return float(self._at(index)[index][1])

    def unitlessInput(self, index, status=None):
        _anim_status(status)
        return float(self._at(index)[index][0])

    def setValue(self, index, value, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][1] = float(value)
        self._set_keys(keys)
        return _om1.MStatus()

    def setTime(self, index, time, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][0] = _anim_curve_time_value(time)
        keys.sort(key=lambda k: float(k[0]))
        self._set_keys(keys)
        return _om1.MStatus()

    def setUnitlessInput(self, index, unitlessInput, change=None):
        return self.setTime(index, float(unitlessInput), change)

    # Keys.

    def _new_key(self, frame, value, tangent_in=0, tangent_out=0):
        return [float(frame), float(value), _TANGENT_NAMES.get(int(tangent_in), "auto"),
                _TANGENT_NAMES.get(int(tangent_out), "auto"), 0.0, 0.0, False, 1.0, 1.0, True, True, False]

    def _insert(self, frame, value, tangent_in=0, tangent_out=0):
        keys = self._keys()
        for i, key in enumerate(keys):
            if abs(float(key[0]) - frame) < 1e-9:
                keys[i][1] = float(value)
                keys[i][2] = _TANGENT_NAMES.get(int(tangent_in), keys[i][2])
                keys[i][3] = _TANGENT_NAMES.get(int(tangent_out), keys[i][3])
                self._set_keys(keys)
                return i
        keys.append(self._new_key(frame, value, tangent_in, tangent_out))
        keys.sort(key=lambda k: float(k[0]))
        self._set_keys(keys)
        return next(i for i, key in enumerate(keys) if abs(float(key[0]) - frame) < 1e-9)

    def addKeyframe(self, time, value, tangentInType=0, tangentOutType=0, change=None):
        self._keep(change)
        self._ensure_curve()
        self._insert(_anim_curve_time_value(time), value, tangentInType, tangentOutType)
        return _om1.MStatus()

    def addKey(self, *args, **kwargs):
        if not len(args) >= 2:
            _anim_fail()
        first, second = args[0], args[1]
        rest = list(args[2:])
        change = kwargs.pop("change", None)
        if rest and type(rest[-1]).__name__ == "MAnimCurveChange":
            change = rest.pop()
        tangent_in = int(rest[0]) if len(rest) > 0 and isinstance(rest[0], int) else 0
        tangent_out = int(rest[1]) if len(rest) > 1 and isinstance(rest[1], int) else 0
        if isinstance(first, _om1.MTime):
            frame = _anim_curve_time_value(first)
            value = _anim_curve_time_value(second) if isinstance(second, _om1.MTime) else float(second)
        else:
            frame = float(first)
            value = _anim_curve_time_value(second) if isinstance(second, _om1.MTime) else float(second)
        self._keep(change)
        self._ensure_curve()
        return self._insert(frame, value, tangent_in, tangent_out)

    def addKeys(self, timeArray, valueArray, tangentInType=0, tangentOutType=0, keepExistingKeys=False, change=None):
        times = list(timeArray)
        values = list(valueArray)
        for t, v in zip(times, values):
            if not keepExistingKeys or self.find(t) is None:
                self.addKey(t, v, tangentInType, tangentOutType, change)
        return _om1.MStatus()

    def addKeysWithTangents(self, timeArray, valueArray, tangentInType=0, tangentOutType=0,
                            tangentInTypeArray=None, tangentOutTypeArray=None, tangentInXArray=None,
                            tangentInYArray=None, tangentOutXArray=None, tangentOutYArray=None,
                            tangentsLockedArray=None, weightsLockedArray=None, convertUnits=True,
                            keepExistingKeys=False, change=None):
        times, values = list(timeArray), list(valueArray)
        indices = []
        for i, (t, v) in enumerate(zip(times, values)):
            it = tangentInTypeArray[i] if tangentInTypeArray is not None and i < len(tangentInTypeArray) else tangentInType
            ot = tangentOutTypeArray[i] if tangentOutTypeArray is not None and i < len(tangentOutTypeArray) else tangentOutType
            indices.append(self.addKey(t, v, it, ot, change))
            index = indices[-1]
            if tangentInXArray is not None and tangentInYArray is not None and i < len(tangentInXArray) and i < len(tangentInYArray):
                keys = self._keys()
                keys[index][4] = float(tangentInYArray[i]) / float(tangentInXArray[i]) if float(tangentInXArray[i]) else 0.0
                keys[index][7] = float(tangentInXArray[i])
                self._set_keys(keys)
            if tangentOutXArray is not None and tangentOutYArray is not None and i < len(tangentOutXArray) and i < len(tangentOutYArray):
                keys = self._keys()
                keys[index][5] = float(tangentOutYArray[i]) / float(tangentOutXArray[i]) if float(tangentOutXArray[i]) else 0.0
                keys[index][8] = float(tangentOutXArray[i])
                self._set_keys(keys)
            if tangentsLockedArray is not None and i < len(tangentsLockedArray):
                self.setTangentsLocked(index, bool(tangentsLockedArray[i]), change)
            if weightsLockedArray is not None and i < len(weightsLockedArray):
                self.setWeightsLocked(index, bool(weightsLockedArray[i]), change)
        return _om1.MStatus()

    def insertKey(self, time, breakdown=False, change=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        frame = _anim_curve_time_value(time)
        value = self._evaluate(time)
        self._keep(change)
        keys = self._keys()
        keys.append(self._new_key(frame, value))
        keys.sort(key=lambda k: float(k[0]))
        index = next(i for i, key in enumerate(keys) if abs(float(key[0]) - frame) < 1e-9)
        keys[index][6] = bool(breakdown)
        self._set_keys(keys)
        return index

    def remove(self, index, change=None):
        self._keep(change)
        keys = self._at(index)
        del keys[int(index)]
        self._set_keys(keys)
        return _om1.MStatus()

    def find(self, *args):
        if not args:
            _anim_fail()
        at = args[0]
        out = args[1] if len(args) > 1 else None
        status = args[2] if len(args) > 2 else None
        _anim_status(status)
        frame = _anim_curve_time_value(at)
        for i, key in enumerate(self._keys()):
            if abs(float(key[0]) - frame) < 1e-6:
                if out is not None:
                    _put(out, i)
                    return True
                return i
        if out is not None:
            return False
        return None

    def findClosest(self, at, status=None):
        _anim_status(status)
        keys = self._keys()
        if not keys:
            _anim_fail("(kFailure): The curve has no keys")
        frame = _anim_curve_time_value(at)
        return min(range(len(keys)), key=lambda i: abs(float(keys[i][0]) - frame))

    # Tangents, their locks and the curve's infinities.

    def inTangentType(self, index, status=None):
        _anim_status(status)
        return _TANGENT_BY_NAME.get(str(self._at(index)[index][2]).lower(), self.kTangentGlobal)

    def outTangentType(self, index, status=None):
        _anim_status(status)
        return _TANGENT_BY_NAME.get(str(self._at(index)[index][3]).lower(), self.kTangentGlobal)

    def setInTangentType(self, index, tangentType, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][2] = _TANGENT_NAMES[int(tangentType)]
        self._set_keys(keys)
        return _om1.MStatus()

    def setOutTangentType(self, index, tangentType, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][3] = _TANGENT_NAMES[int(tangentType)]
        self._set_keys(keys)
        return _om1.MStatus()

    def setTangentTypes(self, indexArray, tangentInType=0, tangentOutType=0, change=None):
        for index in list(indexArray):
            self.setInTangentType(index, tangentInType, change)
            self.setOutTangentType(index, tangentOutType, change)
        return _om1.MStatus()

    def _tangent(self, index, inTangent):
        key = self._at(index)[index]
        return float(key[4] if inTangent else key[5]), float(key[7] if inTangent else key[8])

    def getTangent(self, index, *args):
        # getTangent(index, x, y, inTangent) or getTangent(index, angle, weight, inTangent)
        if len(args) < 3:
            _anim_fail()
        first, second, in_tangent = args[0], args[1], bool(args[2])
        slope, weight = self._tangent(index, in_tangent)
        fps = 24.0
        if type(first).__name__ == "MAngle":
            frames = max(weight, 1e-9)
            _copy(first, _om1.MAngle(_math_atan2(slope * frames, frames)))
            _put(second, float(_math_hypot(frames, slope * frames)) / fps)
        else:
            x = weight / fps
            _put(first, x)
            _put(second, slope * weight)
        return _om1.MStatus()

    def setTangent(self, index, *args):
        # setTangent(index, x, y, inTangent, change=None, convertUnits=True) or (index, angle, weight, ...)
        if len(args) < 3:
            _anim_fail()
        first, second, in_tangent = args[0], args[1], bool(args[2])
        rest = list(args[3:])
        change = next((a for a in rest if type(a).__name__ == "MAnimCurveChange"), None)
        self._keep(change)
        keys = self._at(index)
        fps = 24.0
        if type(first).__name__ == "MAngle":
            weight = float(second)
            frames = max(weight, 1e-9)
            slope = _math_tan(first.asRadians()) if abs(_math_cos(first.asRadians())) > 1e-12 else 0.0
            keys[int(index)][4 if in_tangent else 5] = slope
            keys[int(index)][7 if in_tangent else 8] = frames
        else:
            x, y = float(first), float(second)
            frames = x * fps
            keys[int(index)][4 if in_tangent else 5] = (y / frames) if abs(frames) > 1e-12 else 0.0
            keys[int(index)][7 if in_tangent else 8] = frames
        keys[int(index)][2 if in_tangent else 3] = "fixed"
        self._set_keys(keys)
        return _om1.MStatus()

    def setAngle(self, index, angle, inTangent, change=None):
        self._keep(change)
        keys = self._at(index)
        slope = _math_tan(angle.asRadians()) if abs(_math_cos(angle.asRadians())) > 1e-12 else 0.0
        keys[int(index)][4 if inTangent else 5] = slope
        keys[int(index)][2 if inTangent else 3] = "fixed"
        self._set_keys(keys)
        return _om1.MStatus()

    def setWeight(self, index, weight, inTangent, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][7 if inTangent else 8] = float(weight)
        self._set_keys(keys)
        return _om1.MStatus()

    def weightsLocked(self, index, status=None):
        _anim_status(status)
        return bool(self._at(index)[index][10])

    def tangentsLocked(self, index, status=None):
        _anim_status(status)
        return bool(self._at(index)[index][9])

    def setWeightsLocked(self, index, locked, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][10] = bool(locked)
        self._set_keys(keys)
        return _om1.MStatus()

    def setTangentsLocked(self, index, locked, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][9] = bool(locked)
        self._set_keys(keys)
        return _om1.MStatus()

    def _infinity(self, pre):
        try:
            name = _one(_cmds.setInfinity(self._nm(), q=True, **{"preInfinite" if pre else "postInfinite": True}), "constant")
        except Exception:
            name = "constant"
        return _INFINITY_BY_NAME.get(str(name), self.kConstant)

    def preInfinityType(self, status=None):
        _anim_status(status)
        return self._infinity(True)

    def postInfinityType(self, status=None):
        _anim_status(status)
        return self._infinity(False)

    def setPreInfinityType(self, infinityType, change=None):
        self._keep(change)
        _cmds.setInfinity(self._nm(), preInfinite=_INFINITY_NAME[int(infinityType)])
        return _om1.MStatus()

    def setPostInfinityType(self, infinityType, change=None):
        self._keep(change)
        _cmds.setInfinity(self._nm(), postInfinite=_INFINITY_NAME[int(infinityType)])
        return _om1.MStatus()

    def isWeighted(self, status=None):
        _anim_status(status)
        return bool(_one(_cmds.keyTangent(self._nm(), q=True, weightedTangents=True), False))

    def setIsWeighted(self, isWeighted, change=None):
        self._keep(change)
        _cmds.keyTangent(self._nm(), edit=True, weightedTangents=bool(isWeighted))
        return _om1.MStatus()

    def isBreakdown(self, index, status=None):
        _anim_status(status)
        return bool(self._at(index)[index][6])

    def setIsBreakdown(self, index, isBreakdown, change=None):
        self._keep(change)
        keys = self._at(index)
        keys[int(index)][6] = bool(isBreakdown)
        self._set_keys(keys)
        return _om1.MStatus()


# ---------------------------------------------------------------------------------------------------------------------
# MItKeyframe: a walk over one curve's keys.


class MItKeyframe:
    """A walk over an anim curve's keys, with the edits the reference gives at the current key."""

    __module__ = "aztek.OpenAztekAnim"

    kTangentGlobal = 0
    kTangentFixed = 1
    kTangentLinear = 2
    kTangentFlat = 3
    kTangentSmooth = 4
    kTangentStep = 5
    kTangentSlow = 6
    kTangentFast = 7
    kTangentClamped = 8
    kTangentPlateau = 9
    kTangentStepNext = 10
    kTangentAuto = 11
    kTangentAutoMix = 12
    kTangentAutoEase = 13
    kTangentAutoCustom = 14

    def __init__(self, animCurveNode=None, ReturnStatus=None):
        self._curve = MFnAnimCurve(animCurveNode) if animCurveNode is not None else MFnAnimCurve()
        self._at = 0
        _anim_status(ReturnStatus)

    @staticmethod
    def className():
        return "MItKeyframe"

    def reset(self, animCurveNode=None):
        if animCurveNode is not None:
            self._curve = MFnAnimCurve(animCurveNode)
        self._at = 0
        return _om1.MStatus()

    def next(self):
        self._at += 1
        return _om1.MStatus()

    def isDone(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._at >= self._curve.numKeys()

    def time(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._curve.time(self._at)

    def setTime(self, time):
        return self._curve.setTime(self._at, time)

    def value(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._curve.value(self._at)

    def setValue(self, value):
        return self._curve.setValue(self._at, value)

    def inTangentType(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._curve.inTangentType(self._at)

    def outTangentType(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._curve.outTangentType(self._at)

    def setInTangentType(self, tangentType):
        return self._curve.setInTangentType(self._at, tangentType)

    def setOutTangentType(self, tangentType):
        return self._curve.setOutTangentType(self._at, tangentType)

    def getTangentOut(self, x, y):
        return self._curve.getTangent(self._at, x, y, False)

    def getTangentIn(self, x, y):
        return self._curve.getTangent(self._at, x, y, True)

    def tangentsLocked(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._curve.tangentsLocked(self._at)

    def setTangentsLocked(self, locked):
        return self._curve.setTangentsLocked(self._at, locked)


# ---------------------------------------------------------------------------------------------------------------------
# The anim curve clipboard: its items, their addressing, and the clipboard the reference shares.


class MAnimCurveClipboardItem:
    """One curve on the clipboard: the curve, the attribute it drives, its names and its addressing."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, other=None):
        self._curve = _om1.MObject()
        self._row, self._child, self._attribute = 0, 0, 0
        self._node_name = _om1.MString("")
        self._full_name = _om1.MString("")
        self._leaf_name = _om1.MString("")
        if other is not None:
            self._curve = _om1.MObject(other._curve)
            self._row, self._child, self._attribute = other._row, other._child, other._attribute
            self._node_name = _om1.MString(str(other._node_name))
            self._full_name = _om1.MString(str(other._full_name))
            self._leaf_name = _om1.MString(str(other._leaf_name))

    @staticmethod
    def className():
        return "MAnimCurveClipboardItem"

    def animCurve(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MObject(self._curve)

    def getAddressingInfo(self, rowCount, childCount, attributeCount):
        _put(rowCount, self._row)
        _put(childCount, self._child)
        _put(attributeCount, self._attribute)
        return _om1.MStatus()

    def fullAttributeName(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MString(str(self._full_name))

    def leafAttributeName(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MString(str(self._leaf_name))

    def nodeName(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MString(str(self._node_name))

    def animCurveType(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        if self._curve.isNull():
            return MFnAnimCurve.kAnimCurveUnknown
        try:
            return MFnAnimCurve(self._curve).animCurveType()
        except Exception:
            return MFnAnimCurve.kAnimCurveUnknown

    def setAnimCurve(self, curve):
        self._curve = _om1.MObject(curve)
        return _om1.MStatus()

    def setAddressingInfo(self, rowCount, childCount, attributeCount):
        self._row, self._child, self._attribute = int(rowCount), int(childCount), int(attributeCount)
        return _om1.MStatus()

    def setNameInfo(self, nodeName, fullName, leafName):
        self._node_name = _om1.MString(str(nodeName))
        self._full_name = _om1.MString(str(fullName))
        self._leaf_name = _om1.MString(str(leafName))
        return _om1.MStatus()

    def __eq__(self, other):
        if not isinstance(other, MAnimCurveClipboardItem):
            return NotImplemented
        return (self._curve == other._curve and (self._row, self._child, self._attribute)
                == (other._row, other._child, other._attribute)
                and str(self._full_name) == str(other._full_name))

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    __hash__ = None


class MAnimCurveClipboardItemArray(list):
    """A run of clipboard items, with the reference's array spellings and its validation."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, *args):
        self._inc = 1
        list.__init__(self)
        if not args:
            return
        if len(args) == 2:
            if isinstance(args[0], int):
                list.extend(self, [MAnimCurveClipboardItem(args[1]) for _ in range(int(args[0]))])
            else:
                list.extend(self, [MAnimCurveClipboardItem(x) for x in list(args[0])[: int(args[1])]])
        elif isinstance(args[0], int):
            list.extend(self, [MAnimCurveClipboardItem() for _ in range(int(args[0]))])
        else:
            list.extend(self, [MAnimCurveClipboardItem(x) for x in args[0]])

    @staticmethod
    def className():
        return "MAnimCurveClipboardItemArray"

    def length(self):
        return len(self)

    def set(self, element, index):
        self[int(index)] = element
        return _om1.MStatus()

    def setLength(self, length):
        length = int(length)
        if length < len(self):
            del self[length:]
        else:
            list.extend(self, [MAnimCurveClipboardItem() for _ in range(length - len(self))])
        return _om1.MStatus()

    def remove(self, index):
        del self[int(index)]
        return _om1.MStatus()

    def insert(self, element, index):
        list.insert(self, int(index), MAnimCurveClipboardItem(element))
        return _om1.MStatus()

    def append(self, element):
        list.append(self, MAnimCurveClipboardItem(element))
        return _om1.MStatus()

    def clear(self):
        list.clear(self)
        return _om1.MStatus()

    def setSizeIncrement(self, newIncrement):
        self._inc = max(int(newIncrement), 1)
        return None

    def sizeIncrement(self):
        return self._inc

    def isValid(self, failedIndex):
        for i, item in enumerate(self):
            if item._curve.isNull():
                _put(failedIndex, i)
                return False
        _put(failedIndex, len(self))
        return True

    def get(self, pointer):
        if isinstance(pointer, list):
            pointer[:] = list(self)
        else:
            _put(pointer, *self)
        return _om1.MStatus()

    def copy(self, source):
        self[:] = [MAnimCurveClipboardItem(x) for x in source]
        return _om1.MStatus()

    def __setitem__(self, index, value):
        if isinstance(index, slice):
            list.__setitem__(self, index, [MAnimCurveClipboardItem(v) for v in value])
        else:
            list.__setitem__(self, index, MAnimCurveClipboardItem(value))

    def __getitem__(self, index):
        result = list.__getitem__(self, index)
        return MAnimCurveClipboardItemArray(result) if isinstance(index, slice) else result


class MAnimCurveClipboard:
    """The animation keys copied from one set of curves: the items and the range they span."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self):
        self._items = MAnimCurveClipboardItemArray()
        self._start = _anim_time(0.0)
        self._end = _anim_time(0.0)
        self._start_unitless = 0.0
        self._end_unitless = 0.0

    @staticmethod
    def className():
        return "MAnimCurveClipboard"

    @staticmethod
    def theAPIClipboard():
        if getattr(MAnimCurveClipboard, "_api_clipboard", None) is None:
            MAnimCurveClipboard._api_clipboard = MAnimCurveClipboard()
        return MAnimCurveClipboard._api_clipboard

    def set(self, *args):
        if len(args) == 1 and isinstance(args[0], MAnimCurveClipboard):
            other = args[0]
            self._items = MAnimCurveClipboardItemArray(other._items)
            self._start, self._end = _om1.MTime(other._start), _om1.MTime(other._end)
            self._start_unitless, self._end_unitless = other._start_unitless, other._end_unitless
            return _om1.MStatus()
        if not args:
            _anim_fail()
        items = args[0]
        self._items = MAnimCurveClipboardItemArray(items)
        if len(args) >= 5:
            self._start = _om1.MTime(args[1])
            self._end = _om1.MTime(args[2])
            self._start_unitless = float(args[3])
            self._end_unitless = float(args[4])
            return _om1.MStatus()
        firsts, lasts = [], []
        for item in self._items:
            if item._curve.isNull():
                continue
            try:
                fn = MFnAnimCurve(item._curve)
                if fn.numKeys():
                    firsts.append(fn.time(0).value)
                    lasts.append(fn.time(fn.numKeys() - 1).value)
            except Exception:
                pass
        if firsts:
            self._start = _anim_time(min(firsts))
            self._end = _anim_time(max(lasts))
        return _om1.MStatus()

    def clear(self):
        self._items = MAnimCurveClipboardItemArray()
        self._start = self._end = _anim_time(0.0)
        self._start_unitless = self._end_unitless = 0.0
        return _om1.MStatus()

    def isEmpty(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return len(self._items) == 0

    def clipboardItems(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return MAnimCurveClipboardItemArray(self._items)

    def startTime(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MTime(self._start)

    def endTime(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MTime(self._end)

    def startUnitlessInput(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._start_unitless)

    def endUnitlessInput(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._end_unitless)


# ---------------------------------------------------------------------------------------------------------------------
# IK: effectors, handles, joints, solvers, the handle groups solvers see and the global solver switches.


def _ik_name(node):
    try:
        return str(_om1.MFnDagNode(node).fullPathName())
    except Exception:
        return str(_om1.MFnDependencyNode(node).name())


def _ik_get(node, attr, default=None):
    name = _ik_name(node)
    try:
        value = _om1._cmds.getAttr(name + "." + attr)
        if isinstance(value, (list, tuple)) and len(value) == 1 and isinstance(value[0], (list, tuple)):
            return list(value[0])
        return value
    except Exception:
        if default is not None:
            return default
        _anim_fail("(kFailure): %s has no %s" % (name, attr))


def _ik_set(node, attr, *values):
    name = _ik_name(node)
    try:
        _om1._cmds.setAttr(name + "." + attr, *values)
    except Exception:
        _anim_fail("(kFailure): %s has no settable %s" % (name, attr))


def _ik_vec_out(out, values):
    if out is None:
        return list(values)
    if isinstance(out, list):
        out[:] = list(values)
    else:
        _put(out, *values)
    return None


class MFnIkEffector(_om1.MFnTransform):
    """An IK effector: the end of a chain, made under a parent."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kIkEffector):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnIkEffector"

    def create(self, parent=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        kw = {"skipSelect": True}
        if parent is not None and not parent.isNull():
            kw["parent"] = _ik_name(parent)
        made = _cmds.createNode("ikEffector", **kw)
        self._obj = _om1.MSelectionList().add(made).getDependNode(0)
        return self.object()


class MFnIkHandle(_om1.MFnTransform):
    """An IK handle: the chain it drives, its effector, its solver and its weights."""

    __module__ = "aztek.OpenAztekAnim"

    kStickyOff = 0
    kStickyOn = 1
    kSuperSticky = 2

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kIkHandle):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnIkHandle"

    def create(self, startJoint, effector, ReturnStatus=None):
        _anim_status(ReturnStatus)
        made = _cmds.ikHandle(startJoint=str(startJoint.fullPathName()), endEffector=str(effector.fullPathName()))
        names = made if isinstance(made, (list, tuple)) else [made]
        self._obj = _om1.MSelectionList().add(str(names[0])).getDependNode(0)
        return self.object()

    def _query(self, flag):
        got = _cmds.ikHandle(_ik_name(self._obj), q=True, **{flag: True})
        return _one(got)

    def _ik_path_of(self, flag, out):
        name = self._query(flag)
        path = _om1.MSelectionList().add(str(name)).getDagPath(0) if name else _om1.MDagPath()
        if out is None:
            return path
        _copy(out, path)
        return _om1.MStatus()

    def getStartJoint(self, jointPath=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._ik_path_of("startJoint", jointPath)

    def setStartJoint(self, jointPath):
        _cmds.ikHandle(_ik_name(self._obj), edit=True, startJoint=str(jointPath.fullPathName()))
        return _om1.MStatus()

    def getEffector(self, effectorPath=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._ik_path_of("endEffector", effectorPath)

    def setEffector(self, effectorPath):
        _cmds.ikHandle(_ik_name(self._obj), edit=True, endEffector=str(effectorPath.fullPathName()))
        return _om1.MStatus()

    def setStartJointAndEffector(self, jointPath, effectorPath):
        _cmds.ikHandle(_ik_name(self._obj), edit=True, startJoint=str(jointPath.fullPathName()),
                       endEffector=str(effectorPath.fullPathName()))
        return _om1.MStatus()

    def priority(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(_ik_get(self._obj, "priority", 0))

    def setPriority(self, priority):
        _ik_set(self._obj, "priority", int(priority))
        return _om1.MStatus()

    def stickiness(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        value = int(_ik_get(self._obj, "stickiness", 0))
        return self.kStickyOn if value else self.kStickyOff

    def setStickiness(self, stickiness):
        if int(stickiness) == self.kSuperSticky:
            _anim_fail("(kNotImplemented): The host has no super sticky IK handle")
        _ik_set(self._obj, "stickiness", 1 if int(stickiness) == self.kStickyOn else 0)
        return _om1.MStatus()

    def weight(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_ik_get(self._obj, "weight", 1.0))

    def setWeight(self, weight):
        _ik_set(self._obj, "weight", float(weight))
        return _om1.MStatus()

    def poWeight(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_ik_get(self._obj, "poWeight", 1.0))

    def setPOWeight(self, weight):
        _ik_set(self._obj, "poWeight", float(weight))
        return _om1.MStatus()

    def solver(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        name = self._query("solver")
        try:
            return _om1.MSelectionList().add(str(name)).getDependNode(0)
        except Exception:
            return _om1.MObject()

    def setSolver(self, solver):
        name = str(solver) if isinstance(solver, _om1.MString) else None
        if name is None:
            try:
                name = str(_om1.MFnDependencyNode(solver).name())
            except Exception:
                name = str(solver)
        _cmds.ikHandle(_ik_name(self._obj), edit=True, solver=name)
        return _om1.MStatus()


class MFnHikEffector(_om1.MFnTransform):
    """A HumanIK effector: its pivot offset, colour and auxiliary effectors."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kHikEffector):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnHikEffector"

    def create(self, parent=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        _anim_fail("(kNotImplemented): The host has no hikEffector node type")

    def getPivotOffset(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MVector(*[float(v) for v in _ik_get(self._obj, "pivotOffset")])

    def setPivotOffset(self, vector):
        _ik_set(self._obj, "pivotOffset", vector.x, vector.y, vector.z)
        return _om1.MStatus()

    def getEffColor(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        v = _ik_get(self._obj, "effColor")
        return _om1.MColor(float(v[0]), float(v[1]), float(v[2]), float(v[3]) if len(v) > 3 else 1.0)

    def setEffColor(self, color):
        _ik_set(self._obj, "effColor", color.r, color.g, color.b)
        return _om1.MStatus()

    def getAuxiliaryEffectors(self, effs):
        name = _ik_name(self._obj)
        found = 0
        for source, dest in _om1._api("node.connections", id=self._id()) or []:
            if str(source) == name and "auxiliaryEffector" in str(dest):
                try:
                    effs.append(_om1.MSelectionList().add(str(dest).rpartition(".")[0]).getDependNode(0))
                    found += 1
                except Exception:
                    pass
        return _om1.MStatus()


class MFnIkJoint(_om1.MFnTransform):
    """A joint: a transform with a joint orientation, a scale orientation, stiffness and its degrees of freedom."""

    __module__ = "aztek.OpenAztekAnim"

    kXYZ = 0
    kYZX = 1
    kZXY = 2
    kXZY = 3
    kYXZ = 4
    kZYX = 5
    kNone = 0
    kSmooth = 1
    kRigid = 2

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kJoint):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnIkJoint"

    def create(self, parent=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        kw = {"skipSelect": True}
        if parent is not None and not parent.isNull():
            kw["parent"] = _ik_name(parent)
        made = _cmds.createNode("joint", **kw)
        self._obj = _om1.MSelectionList().add(made).getDependNode(0)
        return self.object()

    def _joint_euler(self, attr):
        v = _ik_get(self._obj, attr, [0.0, 0.0, 0.0])
        return _om1.MEulerRotation(float(v[0]), float(v[1]), float(v[2]))

    def _set_joint_euler(self, attr, rotation):
        if isinstance(rotation, _om1.MQuaternion):
            e = rotation.asEulerRotation()
        elif isinstance(rotation, _om1.MEulerRotation):
            e = rotation
        else:
            values = list(rotation)
            e = _om1.MEulerRotation(float(values[0]), float(values[1]), float(values[2]),
                                    order=int(values[3]) if len(values) > 3 else 0)
        _ik_set(self._obj, attr, e.x, e.y, e.z)
        return _om1.MStatus()

    def getOrientation(self, *args):
        e = self._joint_euler("jointOrient")
        if not args:
            return e.asQuaternion()
        out = args[0]
        if type(out).__name__ == "MQuaternion":
            _copy(out, e.asQuaternion())
        elif type(out).__name__ == "MEulerRotation":
            _copy(out, e)
        else:
            _ik_vec_out(out, (e.x, e.y, e.z))
            if len(args) > 1:
                _put(args[1], _om1.MTransformationMatrix.kXYZ)
        return _om1.MStatus()

    def setOrientation(self, *args):
        return self._set_joint_euler("jointOrient", args[0])

    def getScaleOrientation(self, *args):
        e = self._joint_euler("rotateAxis")
        if not args:
            return e.asQuaternion()
        out = args[0]
        if type(out).__name__ == "MQuaternion":
            _copy(out, e.asQuaternion())
        elif type(out).__name__ == "MEulerRotation":
            _copy(out, e)
        else:
            _ik_vec_out(out, (e.x, e.y, e.z))
            if len(args) > 1:
                _put(args[1], _om1.MTransformationMatrix.kXYZ)
        return _om1.MStatus()

    def setScaleOrientation(self, *args):
        return self._set_joint_euler("rotateAxis", args[0])

    def getSegmentScale(self, scale=None):
        values = [float(v) for v in _ik_get(self._obj, "scale", [1.0, 1.0, 1.0])]
        if scale is None:
            return values
        _ik_vec_out(scale, values)
        return _om1.MStatus()

    def setSegmentScale(self, scale):
        values = list(scale)
        _ik_set(self._obj, "scale", *[float(v) for v in values[:3]])
        return _om1.MStatus()

    def getStiffness(self, stiffness=None):
        values = [float(v) for v in _ik_get(self._obj, "stiffness", [0.0, 0.0, 0.0])]
        if stiffness is None:
            return values
        _ik_vec_out(stiffness, values)
        return _om1.MStatus()

    def setStiffness(self, stiffness):
        values = list(stiffness)
        _ik_set(self._obj, "stiffness", *[float(v) for v in values[:3]])
        return _om1.MStatus()

    def getPreferredAngle(self, rotation=None):
        values = [float(v) for v in _ik_get(self._obj, "preferredAngle", [0.0, 0.0, 0.0])]
        if rotation is None:
            return values
        _ik_vec_out(rotation, values)
        return _om1.MStatus()

    def setPreferredAngle(self, rotation):
        values = list(rotation)
        _ik_set(self._obj, "preferredAngle", *[float(v) for v in values[:3]])
        return _om1.MStatus()

    getPreferedAngle = getPreferredAngle
    setPreferedAngle = setPreferredAngle

    def getDegreesOfFreedom(self, freeInX, freeInY, freeInZ):
        _put(freeInX, bool(_ik_get(self._obj, "jointTypeX", True)))
        _put(freeInY, bool(_ik_get(self._obj, "jointTypeY", True)))
        _put(freeInZ, bool(_ik_get(self._obj, "jointTypeZ", True)))
        return _om1.MStatus()

    def setDegreesOfFreedom(self, freeInX, freeInY, freeInZ):
        _ik_set(self._obj, "jointTypeX", bool(freeInX))
        _ik_set(self._obj, "jointTypeY", bool(freeInY))
        _ik_set(self._obj, "jointTypeZ", bool(freeInZ))
        return _om1.MStatus()

    # Rotate damping is not a host attribute: the reference's defaults are zero, and setting one is not available.
    def _damping(self, status):
        _anim_status(status)
        return 0.0

    def minRotateDampXRange(self, status=None):
        return self._damping(status)

    def minRotateDampYRange(self, status=None):
        return self._damping(status)

    def minRotateDampZRange(self, status=None):
        return self._damping(status)

    def maxRotateDampXRange(self, status=None):
        return self._damping(status)

    def maxRotateDampYRange(self, status=None):
        return self._damping(status)

    def maxRotateDampZRange(self, status=None):
        return self._damping(status)

    def minRotateDampXStrength(self, status=None):
        return self._damping(status)

    def minRotateDampYStrength(self, status=None):
        return self._damping(status)

    def minRotateDampZStrength(self, status=None):
        return self._damping(status)

    def maxRotateDampXStrength(self, status=None):
        return self._damping(status)

    def maxRotateDampYStrength(self, status=None):
        return self._damping(status)

    def maxRotateDampZStrength(self, status=None):
        return self._damping(status)

    @staticmethod
    def _no_damping():
        _anim_fail("(kNotImplemented): The host has no rotate damping attributes")

    def setMinRotateDampXRange(self, angle):
        self._no_damping()

    def setMinRotateDampYRange(self, angle):
        self._no_damping()

    def setMinRotateDampZRange(self, angle):
        self._no_damping()

    def setMaxRotateDampXRange(self, angle):
        self._no_damping()

    def setMaxRotateDampYRange(self, angle):
        self._no_damping()

    def setMaxRotateDampZRange(self, angle):
        self._no_damping()

    def setMinRotateDampXStrength(self, angle):
        self._no_damping()

    def setMinRotateDampYStrength(self, angle):
        self._no_damping()

    def setMinRotateDampZStrength(self, angle):
        self._no_damping()

    def setMaxRotateDampXStrength(self, angle):
        self._no_damping()

    def setMaxRotateDampYStrength(self, angle):
        self._no_damping()

    def setMaxRotateDampZStrength(self, angle):
        self._no_damping()

    def hikJointName(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MString("")

    def getHikJointName(self, name):
        _copy(name, _om1.MString(""))
        return _om1.MStatus()


class MFnIkSolver(_om1.MFnTransform):
    """An IK solver node: its iteration limit and tolerance."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kIkSolver):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnIkSolver"

    def maxIterations(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(_ik_get(self._obj, "maxIterations", 0))

    def setMaxIterations(self, maxIters):
        _ik_set(self._obj, "maxIterations", int(maxIters))
        return _om1.MStatus()

    def tolerance(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_ik_get(self._obj, "tolerance", 0.0))

    def setTolerance(self, tolerance):
        _ik_set(self._obj, "tolerance", float(tolerance))
        return _om1.MStatus()


class MIkHandleGroup:
    """The handles one solver solves together: their priority, solver, degrees of freedom and goals."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, handles=None):
        self._handles = list(handles or [])
        self._priority = 0
        self._solver_id = 0

    @staticmethod
    def className():
        return "MIkHandleGroup"

    def priority(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._priority)

    def solverID(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._solver_id)

    def solverPriority(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._priority)

    def setPriority(self, priority):
        self._priority = int(priority)
        return _om1.MStatus()

    def setSolverID(self, solver_id):
        self._solver_id = int(solver_id)
        return _om1.MStatus()

    def checkEffectorAtGoal(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        at_goal = True
        for handle in self._handles:
            try:
                node = _anim_node(handle)
                name = _ik_name(node)
                goal = _om1.MVector(*[float(v) for v in _cmds.getAttr(name + ".translate")])
                effector = _cmds.ikHandle(name, q=True, endEffector=True)
                eff_name = str(_one(effector))
                eff = _om1.MVector(*[float(v) for v in _cmds.getAttr(eff_name + ".translate")])
                if (goal - eff).length() > 1e-3:
                    at_goal = False
            except Exception:
                at_goal = False
        return at_goal

    def solve(self):
        # The host solves its chains itself; a scripted group asks for that solve and it has already run.
        return _om1.MStatus()

    def dofCount(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return 3 * len(self._handles)

    def handleCount(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return len(self._handles)

    def handle(self, ith, ReturnStatus=None):
        _anim_status(ReturnStatus)
        index = int(ith)
        if not 0 <= index < len(self._handles):
            _anim_fail("(kInvalidParameter): No handle at that index")
        return _anim_node(self._handles[index])


class MIkSystem:
    """The IK system: its solvers and the global solve and snap switches."""

    __module__ = "aztek.OpenAztekAnim"

    @staticmethod
    def className():
        return "MIkSystem"

    @staticmethod
    def _system_node():
        nodes = _cmds.ls(type="ikSystem") or []
        return str(_one(nodes)) if nodes else None

    @staticmethod
    def findSolver(name, ReturnStatus=None):
        _anim_status(ReturnStatus)
        try:
            return _om1.MSelectionList().add(str(name)).getDependNode(0)
        except Exception:
            return _om1.MObject()

    @staticmethod
    def getSolvers(names):
        found = _cmds.ls(type=("ikRPsolver", "ikSCsolver", "ikSplineSolver")) or []
        _anim_fill(names, [_om1.MString(str(n)) for n in found])
        return _om1.MStatus()

    @staticmethod
    def _switch(name, ReturnStatus):
        _anim_status(ReturnStatus)
        system = MIkSystem._system_node()
        if system is None:
            return True
        try:
            return bool(_cmds.getAttr(system + "." + name))
        except Exception:
            return True

    @staticmethod
    def _set_switch(name, value):
        system = MIkSystem._system_node()
        if system is not None:
            _cmds.setAttr(system + "." + name, bool(value))
        return _om1.MStatus()

    @staticmethod
    def isGlobalSnap(ReturnStatus=None):
        return MIkSystem._switch("globalSnap", ReturnStatus)

    @staticmethod
    def setGlobalSnap(isSnap):
        return MIkSystem._set_switch("globalSnap", isSnap)

    @staticmethod
    def isGlobalSolve(ReturnStatus=None):
        return MIkSystem._switch("globalSolve", ReturnStatus)

    @staticmethod
    def setGlobalSolve(isSnap):
        return MIkSystem._set_switch("globalSolve", isSnap)


# ---------------------------------------------------------------------------------------------------------------------
# Deformers: geometry, weights, skin and blend shapes.


def _plug_node(name):
    try:
        return _om1.MSelectionList().add(str(name)).getPlug(0).node()
    except Exception:
        return _om1.MObject()


def _deformer_name(node):
    return str(_om1.MFnDependencyNode(node).name())


def _filter_geometry(node, incoming):
    """The shapes the deformer reads (incoming) or writes (outgoing), from its connections."""
    name = _deformer_name(node)
    found = []
    for src, dst in _om1._api("node.connections", id=int(node._id)) or []:
        external, internal = (src, dst) if incoming else (dst, src)
        internal = str(internal)
        if not internal.startswith(name + ".") or ("input" if incoming else "output") not in internal.lower():
            continue
        target = _plug_node(external)
        if target.isNull():
            continue
        if not any(target == other for other in found):
            found.append(target)
    return found


def _component_indices(components):
    idx = getattr(components, "_comp", None) if components is not None else None
    return [int(i) for i in idx] if isinstance(idx, (list, tuple)) else None


def _deformer_weights(node, group):
    name = _deformer_name(node)
    try:
        value = _om1._cmds.getAttr("%s.weightList[%d].weights" % (name, int(group)))
    except Exception:
        return []
    if isinstance(value, list) and len(value) == 1 and isinstance(value[0], list):
        return [float(v) for v in value[0]]
    return [float(v) for v in value] if isinstance(value, list) else [float(value)]


def _group_of_path(node, path):
    shape = path.node() if type(path).__name__ == "MDagPath" else path
    for i, other in enumerate(_filter_geometry(node, True)):
        if other == shape:
            return i
    return -1


class MFnGeometryFilter(_om1.MFnDependencyNode):
    """A deformer: the geometry in and out, its groups, its set and its envelope."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kGeometryFilter):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnGeometryFilter"

    def getInputGeometry(self, objects):
        _anim_fill(objects, _filter_geometry(self._obj, True))
        return _om1.MStatus()

    def getOutputGeometry(self, objects):
        _anim_fill(objects, _filter_geometry(self._obj, False))
        return _om1.MStatus()

    def inputShapeAtIndex(self, index, ReturnStatus=None):
        shapes = _filter_geometry(self._obj, True)
        i = int(index)
        if not 0 <= i < len(shapes):
            _anim_status(ReturnStatus, _om1.MStatus.kFailure)
            return _om1.MObject()
        _anim_status(ReturnStatus)
        return _om1.MObject(shapes[i])

    def outputShapeAtIndex(self, index, ReturnStatus=None):
        shapes = _filter_geometry(self._obj, False)
        i = int(index)
        if not 0 <= i < len(shapes):
            _anim_status(ReturnStatus, _om1.MStatus.kFailure)
            return _om1.MObject()
        _anim_status(ReturnStatus)
        return _om1.MObject(shapes[i])

    def indexForOutputShape(self, shape, ReturnStatus=None):
        for i, other in enumerate(_filter_geometry(self._obj, False)):
            if other == shape:
                _anim_status(ReturnStatus)
                return i
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        return 0

    def getPathAtIndex(self, index, path):
        shapes = _filter_geometry(self._obj, True)
        i = int(index)
        if not 0 <= i < len(shapes):
            return _om1.MStatus(_om1.MStatus.kFailure)
        try:
            _copy(path, _om1.MDagPath._of(int(shapes[i]._id)))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def _groups(self):
        try:
            return list(_om1._cmds.getAttr(_deformer_name(self._obj) + ".input", multiIndices=True) or [])
        except Exception:
            return []

    def indexForGroupId(self, groupId, ReturnStatus=None):
        name = _deformer_name(self._obj)
        for i in self._groups():
            try:
                if int(_om1._cmds.getAttr("%s.input[%d].groupId" % (name, i))) == int(groupId):
                    _anim_status(ReturnStatus)
                    return i
            except Exception:
                continue
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        return 0

    def groupIdAtIndex(self, index, ReturnStatus=None):
        name = _deformer_name(self._obj)
        try:
            value = int(_om1._cmds.getAttr("%s.input[%d].groupId" % (name, int(index))))
            _anim_status(ReturnStatus)
            return value
        except Exception:
            _anim_status(ReturnStatus, _om1.MStatus.kFailure)
            return 0

    def numOutputConnections(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return len(_filter_geometry(self._obj, False))

    def indexForOutputConnection(self, connectionIndex, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(connectionIndex)

    def deformerSet(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        name = _deformer_name(self._obj)
        for source, dest in _om1._api("node.connections", id=self._id()) or []:
            if str(dest) == name + ".deformerSet":
                return _plug_node(source)
        return _om1.MObject()

    def envelope(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_om1._cmds.getAttr(_deformer_name(self._obj) + ".envelope"))

    def setEnvelope(self, envelope):
        _om1._cmds.setAttr(_deformer_name(self._obj) + ".envelope", float(envelope))
        return _om1.MStatus()

    def getComponentAtIndex(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MObject()


class MFnWeightGeometryFilter(MFnGeometryFilter):
    """A deformer whose weight per point can be read and written, by group or by shape."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kWeightGeometryFilter) and not obj.hasFn(_om1.MFn.kSkinClusterFilter):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnWeightGeometryFilter"

    def _weight_array(self, *args):
        # (index, components, weights) or (path, components, weights)
        if isinstance(args[0], int):
            group = args[0]
            out = args[2] if len(args) > 2 else None
        else:
            group = max(_group_of_path(self._obj, args[0]), 0)
            out = args[2] if len(args) > 2 else None
        values = _deformer_weights(self._obj, group)
        indices = _component_indices(args[1]) if len(args) > 1 else None
        if indices is not None:
            values = [values[i] for i in indices if 0 <= i < len(values)]
        if out is None:
            return values
        _anim_fill(out, values)
        return _om1.MStatus()

    def getWeights(self, *args):
        return self._weight_array(*args)

    def setWeight(self, *args):
        if len(args) < 3:
            _anim_fail()
        path = args[0]
        group = max(_group_of_path(self._obj, path), 0)
        weights = _deformer_weights(self._obj, group)
        rest = list(args[1:])
        if rest and isinstance(rest[0], int) and len(rest) > 1 and isinstance(rest[1], (int, float)):
            group = rest[0]
            weights = _deformer_weights(self._obj, group)
            rest = rest[1:]
        value = next((r for r in rest if isinstance(r, (int, float))), None)
        values = next((r for r in rest if isinstance(r, list)), None)
        if values is not None:
            indices = _component_indices(next((r for r in rest if hasattr(r, "_kind") and r._kind == "comp"), None))
            if indices is not None:
                for pos, i in enumerate(indices):
                    if 0 <= i < len(weights) and pos < len(values):
                        weights[i] = float(values[pos])
            else:
                weights = [float(v) for v in values]
        elif value is not None:
            indices = _component_indices(next((r for r in rest if hasattr(r, "_kind") and r._kind == "comp"), None))
            if indices is not None:
                for i in indices:
                    if 0 <= i < len(weights):
                        weights[i] = float(value)
            else:
                weights = [float(value) for _ in weights]
        try:
            _om1._cmds.setAttr("%s.weightList[%d].weights" % (_deformer_name(self._obj), group),
                               *weights, type="doubleArray")
        except Exception:
            _anim_fail("(kFailure): The host did not take those weights")
        return _om1.MStatus()

    def _plug_strings(self, selection):
        name = _deformer_name(self._obj)
        out = []
        for group in self._groups():
            for i in range(len(_deformer_weights(self._obj, group))):
                out.append("%s.weightList[%d].weights[%d]" % (name, group, i))
        return out

    def weightPlugStrings(self, selectionList, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MString(" ".join(self._plug_strings(selectionList)))

    def getWeightPlugStrings(self, selectionList, *args):
        if not args:
            return self.weightPlugStrings(selectionList)
        out = args[0]
        if type(out).__name__ == "MString":
            _copy(out, _om1.MString(" ".join(self._plug_strings(selectionList))))
        else:
            _anim_fill(out, [_om1.MString(s) for s in self._plug_strings(selectionList)])
        return _om1.MStatus()


class MFnSkinCluster(MFnWeightGeometryFilter):
    """A skin cluster: its influence objects, each point's weights and its affected points."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kSkinClusterFilter):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnSkinCluster"

    def _data(self):
        return _om1._api("skin.data", id=self._id())

    def _influences(self):
        return [(int(i), int(j)) for i, j in (self._data().get("influences") or [])]

    def influenceObjects(self, paths=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        out = []
        for _element, joint in self._influences():
            try:
                out.append(_om1.MDagPath._of(joint))
            except Exception:
                pass
        if paths is None:
            return out
        _anim_fill(paths, out)
        return len(out)

    def indexForInfluenceObject(self, path, ReturnStatus=None):
        target = path.node() if type(path).__name__ == "MDagPath" else path
        for element, joint in self._influences():
            if joint == int(getattr(target, "_id", 0)):
                _anim_status(ReturnStatus)
                return element
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        return 0

    def _rows(self):
        rows = []
        for flat in self._data().get("weights") or []:
            row = {}
            for i in range(0, len(flat), 2):
                row[int(flat[i])] = float(flat[i + 1])
            rows.append(row)
        return rows

    def _points(self, components):
        return _component_indices(components)

    def _fill_weights(self, rows, points, influence, out):
        picked = points if points is not None else range(len(rows))
        values = [rows[i].get(influence, 0.0) if 0 <= i < len(rows) else 0.0 for i in picked]
        if out is None:
            return values
        _anim_fill(out, values)
        return _om1.MStatus()

    def getWeights(self, path, components, *args):
        rows = self._rows()
        points = self._points(components)
        if len(args) >= 2 and isinstance(args[0], (int, float)) and hasattr(args[1], "setLength"):
            return self._fill_weights(rows, points, int(args[0]), args[1])
        if len(args) >= 2 and hasattr(args[0], "setLength") and (hasattr(args[1], "v") or hasattr(args[1], "_v")):
            influences = self._influences()
            picked = points if points is not None else range(len(rows))
            flat = []
            for i in picked:
                row = rows[i] if 0 <= i < len(rows) else {}
                for element, _joint in influences:
                    flat.append(row.get(element, 0.0))
            _anim_fill(args[0], flat)
            _put(args[1], len(influences))
            return _om1.MStatus()
        if len(args) >= 2 and isinstance(args[0], list):
            indices = [int(i) for i in args[0]]
            if indices and hasattr(indices[0], "id"):
                indices = [int(i.id()) if hasattr(i, "id") else int(i) for i in args[0]]
            picked = points if points is not None else range(len(rows))
            _anim_fill(args[1], [sum(rows[i].get(j, 0.0) for j in indices) if 0 <= i < len(rows) else 0.0 for i in picked])
            return _om1.MStatus()
        return self._fill_weights(rows, points, 0, args[0] if args else None)

    def _skin_percent(self, influence_element, value, points, normalize):
        mesh = None
        shapes = _filter_geometry(self._obj, False)
        if shapes:
            mesh = str(_om1.MFnDependencyNode(shapes[0]).name())
        if mesh is None:
            _anim_fail("(kFailure): The skin cluster deforms no shape")
        joint = next((j for element, j in self._influences() if element == influence_element), None)
        if joint is None:
            _anim_fail("(kFailure): The skin cluster has no such influence")
        target = str(_om1.MFnDependencyNode(_anim_node(joint)).name())
        if points is None:
            count = len(self._rows())
            names = ["%s.vtx[%d]" % (mesh, i) for i in range(count)]
        else:
            names = ["%s.vtx[%d]" % (mesh, i) for i in points]
        if not names:
            return _om1.MStatus()
        _cmds.skinPercent(_deformer_name(self._obj), *names, transformValue=(target, float(value)), normalize=1 if normalize else 0)
        return _om1.MStatus()

    def setWeights(self, path, components, influenceOrIndices, values, normalize=True, oldValues=None):
        points = self._points(components)
        rows = self._rows()
        if isinstance(influenceOrIndices, int):
            if oldValues is not None:
                _anim_fill(oldValues, [(rows[i].get(influenceOrIndices, 0.0) if 0 <= i < len(rows) else 0.0) for i in (points if points is not None else range(len(rows)))])
            return self._skin_percent(influenceOrIndices, values, points, normalize)
        indices = [int(i) for i in influenceOrIndices]
        values = list(values)
        for pos, element in enumerate(indices):
            if pos < len(values):
                self._skin_percent(element, values[pos], points, normalize)
        return _om1.MStatus()

    def getPointsAffectedByInfluence(self, path, result=None, weights=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        element = self.indexForInfluenceObject(path)
        rows = self._rows()
        shapes = _filter_geometry(self._obj, False)
        mesh = str(_om1.MFnDependencyNode(shapes[0]).name()) if shapes else ""
        picked, values = [], []
        for i, row in enumerate(rows):
            if row.get(element, 0.0) > 0.0:
                picked.append(i)
                values.append(row[element])
        if result is None:
            return (picked, values)
        try:
            _om1.MSelectionList.clear(result)
            for i in picked:
                result.add("%s.vtx[%d]" % (mesh, i))
        except Exception:
            pass
        if weights is not None:
            _anim_fill(weights, values)
        return _om1.MStatus()

    def getBlendWeights(self, path, components, weights, ReturnStatus=None):
        _anim_status(ReturnStatus)
        try:
            values = _om1._cmds.getAttr(_deformer_name(self._obj) + ".blendWeights")
        except Exception:
            _anim_fail("(kNotImplemented): The host does not expose a skin cluster's blend weights")
        _anim_fill(weights, [float(v) for v in values] if isinstance(values, list) else [float(values)])
        return _om1.MStatus()

    def setBlendWeights(self, path, components, weights):
        _anim_fail("(kNotImplemented): The host does not write a skin cluster's blend weights")


class MFnBlendShapeDeformer(MFnGeometryFilter):
    """A blend shape: its base objects, its targets and a weight for each."""

    __module__ = "aztek.OpenAztekAnim"

    kLocalOrigin = 0
    kWorldOrigin = 1
    kFrontOfChain = 0
    kNormal = 1
    kPost = 2
    kOther = 3
    kObject = 0
    kTangent = 1

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kBlendShape):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnBlendShapeDeformer"

    def create(self, baseObject, originSpace=None, ReturnStatus=None, *rest):
        _anim_status(ReturnStatus)
        base = baseObject
        if type(base).__name__ == "MObjectArray" or isinstance(base, list):
            objects = list(base)
        else:
            objects = [base]
        names = [str(_om1.MFnDependencyNode(o).name()) for o in objects if o is not None and not o.isNull()]
        made = _cmds.blendShape(*names) if names else _cmds.createNode("blendShape", skipSelect=True)
        handle = _one(made)
        self._obj = _om1.MSelectionList().add(str(handle)).getDependNode(0)
        return self.object()

    def addBaseObject(self, object):
        return _om1.MStatus()

    def getBaseObjects(self, objects):
        _anim_fill(objects, _filter_geometry(self._obj, True))
        return _om1.MStatus()

    def addTarget(self, baseObject, weightIndex, *args):
        rest = list(args)
        newTarget = rest[0] if rest and hasattr(rest[0], "_kind") else None
        fullWeight = next((r for r in rest if isinstance(r, (int, float))), 1.0)
        try:
            if newTarget is not None:
                _cmds.blendShape(_deformer_name(self._obj), edit=True,
                                 t=(str(_om1.MFnDependencyNode(baseObject).name()), int(weightIndex),
                                    str(_om1.MFnDependencyNode(newTarget).name()), float(fullWeight)))
            else:
                _cmds.blendShape(_deformer_name(self._obj), edit=True,
                                 t=(str(_om1.MFnDependencyNode(baseObject).name()), int(weightIndex), float(fullWeight)))
        except Exception:
            _anim_fail("(kFailure): The host did not take that blend shape target")
        return _om1.MStatus()

    def removeTarget(self, baseObject, weightIndex, target, fullWeight):
        try:
            _cmds.blendShape(_deformer_name(self._obj), edit=True, rm=True,
                             t=(str(_om1.MFnDependencyNode(baseObject).name()), int(weightIndex)))
        except Exception:
            _anim_fail("(kFailure): The host did not remove that blend shape target")
        return _om1.MStatus()

    def getTargets(self, baseObject, weightIndex, targetObjects):
        try:
            got = _cmds.blendShape(_deformer_name(self._obj), q=True, target=True) or []
        except Exception:
            got = []
        found = []
        for name in got:
            try:
                node = _om1.MSelectionList().add(str(name)).getDependNode(0)
            except Exception:
                node = _om1.MObject()
            if not node.isNull():
                found.append(node)
        _anim_fill(targetObjects, found)
        return _om1.MStatus()

    def _weight_count(self):
        try:
            return int(_one(_cmds.blendShape(_deformer_name(self._obj), q=True, weightCount=True), 0))
        except Exception:
            return 0

    def _weights(self):
        try:
            got = _cmds.blendShape(_deformer_name(self._obj), q=True, weight=True) or []
        except Exception:
            got = []
        return [float(v) for v in got]

    def numWeights(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._weight_count()

    def _weight_indices(self):
        return list(range(self._weight_count()))

    def weightIndexList(self, indexList=None):
        if indexList is None:
            return self._weight_indices()
        _anim_fill(indexList, self._weight_indices())
        return _om1.MStatus()

    def targetItemIndexList(self, weightIndex, baseObject, targetItemIndices):
        _anim_fill(targetItemIndices, [0])
        return _om1.MStatus()

    def weight(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus)
        weights = self._weights()
        i = int(index)
        return weights[i] if 0 <= i < len(weights) else 0.0

    def setWeight(self, index, weight):
        _cmds.blendShape(_deformer_name(self._obj), edit=True, weight=(int(index), float(weight)))
        return _om1.MStatus()

    def envelope(self, ReturnStatus=None):
        return MFnGeometryFilter.envelope(self, ReturnStatus)

    def setEnvelope(self, envelope):
        return MFnGeometryFilter.setEnvelope(self, envelope)

    def origin(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        try:
            return int(_om1._cmds.getAttr(_deformer_name(self._obj) + ".origin"))
        except Exception:
            return self.kLocalOrigin

    def setOrigin(self, space):
        try:
            _om1._cmds.setAttr(_deformer_name(self._obj) + ".origin", int(space))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def historyLocation(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self.kNormal


# ---------------------------------------------------------------------------------------------------------------------
# The GPU deformer and falloff values: real containers, and the host's OpenCL surface is empty by design.


class MIndexMapper:
    """Which full point each affected point is: the pairs a GPU deformer is given."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, other=None):
        if isinstance(other, MIndexMapper):
            self._full = other._full
            self._map = list(other._map)
        else:
            self._full = 0
            self._map = []

    def _set(self, full_count, mapping):
        self._full = int(full_count)
        self._map = [int(i) for i in mapping]

    def fullCount(self):
        return int(self._full)

    def affectCount(self):
        return len(self._map)

    def affectToFull(self, aid):
        i = int(aid)
        return self._map[i] if 0 <= i < len(self._map) else i


class MBufferIdentifier:
    """Which deformer's buffer, on which falloff layer."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, source=None, layerId=0):
        self._source = source
        self._layer = int(layerId)

    def __eq__(self, other):
        if not isinstance(other, MBufferIdentifier):
            return NotImplemented
        return self._source is other._source and self._layer == other._layer

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    def __hash__(self):
        return hash((id(self._source), self._layer))


class MFalloffFunction:
    """A falloff function's returned value, as the reference nests it."""

    __module__ = "aztek.OpenAztekAnim"

    class ReturnValue:
        def __init__(self, value=0.0):
            self._value = float(value)

        def value(self):
            return self._value

        def setValue(self, value):
            self._value = float(value)
            return None


class MFalloffContext:
    """The falloff weights a GPU deformer is given, per buffer and layer, and the geometry they follow."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, geometry=None):
        self._values = {}
        self._synced = set()
        self._geometry = _om1.MObject(geometry) if geometry is not None else _om1.MObject()
        self._mapper = MIndexMapper()
        self._topology_dirty = False

    def getValues(self, bufferId):
        return _om1.MFloatArray(self._values.get(bufferId, []))

    def setValue(self, array, bufferId):
        self._values[bufferId] = [float(v) for v in array]
        self._synced.discard((0, bufferId))
        return None

    def isTopologyDirty(self):
        return bool(self._topology_dirty)

    def isSync(self, syncId, bufferId):
        return (int(syncId), bufferId) in self._synced

    def sync(self, syncId, bufferId):
        self._synced.add((int(syncId), bufferId))
        return None

    def getGeometry(self, originalGeometry=False):
        return _om1.MObject(self._geometry)

    def getIndexMapper(self):
        return MIndexMapper(self._mapper)


class MGPUEventList:
    """The OpenCL events a GPU deformer must wait for; the host has no device, so the list stays Python-side."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, other=None):
        self._events = list(other._events) if isinstance(other, MGPUEventList) else []

    def add(self, event):
        self._events.append(event)
        return None

    def array(self):
        return list(self._events)

    def size(self):
        return len(self._events)


class MGPUDeformerBuffer:
    """One buffer a GPU deformer works on: its plug, name, element shape and OpenCL handles."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, *args):
        self._valid = False
        self._plug = _om1.MPlug()
        self._name = _om1.MUniqueString("")
        self._read_only = False
        self._element_size = 0
        self._element_count = 0
        self._capacity = 0
        self._buffer = _om1.MAutoCLMem()
        self._event = _om1.MAutoCLEvent()
        if len(args) >= 1 and isinstance(args[0], MGPUDeformerBuffer):
            other = args[0]
            self.__dict__.update(other.__dict__)
            self._plug = _om1.MPlug(other._plug)
            self._name = _om1.MUniqueString(other._name)
            self._buffer = _om1.MAutoCLMem(other._buffer)
            self._event = _om1.MAutoCLEvent(other._event)
            return
        if len(args) >= 8:
            plug, name, read_only, element_size, element_count, capacity, buffer, event = args[:8]
            self._plug = _om1.MPlug(plug)
            self._name = _om1.MUniqueString(name)
            self._read_only = bool(read_only)
            self._element_size = int(element_size)
            self._element_count = int(element_count)
            self._capacity = int(capacity)
            self._buffer = _om1.MAutoCLMem(buffer)
            self._event = _om1.MAutoCLEvent(event)
            self._valid = True

    def createMOpenCLBuffer(self):
        if not self._valid:
            return _om1.MOpenCLBuffer()
        return _om1.MOpenCLBuffer(None, 0, self._capacity, None, None)

    def isValid(self):
        return bool(self._valid)

    def name(self):
        return _om1.MUniqueString(self._name)

    def plug(self):
        return _om1.MPlug(self._plug)

    def isReadOnly(self):
        return bool(self._read_only)

    def elementSizeInBytes(self):
        return int(self._element_size)

    def elementCount(self):
        return int(self._element_count)

    def buffer(self):
        return _om1.MAutoCLMem(self._buffer)

    def bufferReadyEvent(self):
        return _om1.MAutoCLEvent(self._event)

    def setBufferReadyEvent(self, event):
        self._event = _om1.MAutoCLEvent(event)
        return None

    def destroy(self):
        self._valid = False
        self._buffer = _om1.MAutoCLMem()
        self._event = _om1.MAutoCLEvent()
        return None


class MGPUDeformerData:
    """The buffers a GPU deformer exchanges: by name, and by name and plug."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self, impl=None):
        self._buffers = {}
        if isinstance(impl, MGPUDeformerData):
            self._buffers = {k: MGPUDeformerBuffer(v) for k, v in impl._buffers.items()}

    def setBuffer(self, buffer):
        b = MGPUDeformerBuffer(buffer)
        self._buffers[(str(b.name()),)] = b
        self._buffers[(str(b.name()), str(b.plug().name()))] = b
        return None

    def getBuffer(self, name, plug=None):
        key = (str(name),) if plug is None else (str(name), str(_om1.MPlug(plug).name()))
        found = self._buffers.get(key)
        return MGPUDeformerBuffer(found) if found is not None else MGPUDeformerBuffer()


class MGPUDeformerRegistrationInfo:
    """What a GPU deformer registration answers about its node: the host has no GPU deformer path."""

    __module__ = "aztek.OpenAztekAnim"

    def createGPUDeformer(self):
        return None

    def validateNodeInGraph(self, block, evaluationNode, plug, messages=None):
        return True

    def validateNodeValues(self, block, evaluationNode, plug, messages=None):
        return True

    def outputMeshAttribute(self):
        return _om1.MObject()

    def inputMeshAttribute(self):
        return _om1.MObject()

    def inputMeshAttributes(self, inputAttributes):
        if inputAttributes is not None:
            _anim_fill(inputAttributes, [])
        return None

    def matchAncestorLogicalIndices(self, original, target):
        _copy(target, _om1.MPlug(original))
        return True

    def passThroughInputMeshAttribute(self):
        return _om1.MObject()


_GPU_REGISTRY = {}


class MGPUDeformerRegistry:
    """The registered GPU deformer creators, by node class and registrant."""

    __module__ = "aztek.OpenAztekAnim"

    @staticmethod
    def registerGPUDeformerCreator(nodeClassName, registrantId, registrationInfo):
        key = (str(nodeClassName), str(registrantId))
        if key in _GPU_REGISTRY:
            return _om1.MStatus(_om1.MStatus.kFailure)
        _GPU_REGISTRY[key] = {"info": registrationInfo, "attrs": []}
        return _om1.MStatus()

    @staticmethod
    def deregisterGPUDeformerCreator(nodeClassName, registrantId):
        key = (str(nodeClassName), str(registrantId))
        if key not in _GPU_REGISTRY:
            return _om1.MStatus(_om1.MStatus.kFailure)
        del _GPU_REGISTRY[key]
        return _om1.MStatus()

    @staticmethod
    def addConditionalAttribute(nodeClassName, registrantId, conditionalAttribute):
        key = (str(nodeClassName), str(registrantId))
        entry = _GPU_REGISTRY.get(key)
        if entry is None:
            return _om1.MStatus(_om1.MStatus.kFailure)
        entry["attrs"].append(conditionalAttribute)
        return _om1.MStatus()


class MRandom:
    """The reference's random source class; it declares no public member to implement."""

    __module__ = "aztek.OpenAztekAnim"


# ---------------------------------------------------------------------------------------------------------------------
# Lattices, wires, motion paths, characters and clips.


def _attr_node(name, kind="attr", spec=None):
    o = _om1.MObject()
    o._kind = kind
    if spec is not None:
        o._attr = dict(spec)
    return o


def _connected_node(node, attr, outgoing=False):
    name = _deformer_name(node)
    for src, dst in _om1._api("node.connections", id=int(node._id)) or []:
        external, internal = (dst, src) if outgoing else (src, dst)
        if str(internal).startswith(name + "." + attr):
            return _plug_node(external)
    return _om1.MObject()


class MFnLattice(_om1.MFnDagNode):
    """A lattice's divisions and the point at an s/t/u position."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kLattice):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnLattice"

    def create(self, xDiv=2, yDiv=2, zDiv=2, parentOrOwner=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        kw = {"skipSelect": True}
        if parentOrOwner is not None and not parentOrOwner.isNull():
            kw["parent"] = _ik_name(parentOrOwner)
        made = _cmds.createNode("lattice", **kw)
        self._obj = _om1.MSelectionList().add(made).getDependNode(0)
        self.setDivisions(int(xDiv), int(yDiv), int(zDiv))
        return self.object()

    def reset(self, sSize=1.0, tSize=1.0, uSize=1.0, ReturnStatus=None):
        _anim_status(ReturnStatus)
        name = _deformer_name(self._obj)
        try:
            _om1._cmds.setAttr(name + ".scale", float(sSize), float(tSize), float(uSize))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def getDivisions(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        name = _deformer_name(self._obj)
        return (int(_om1._cmds.getAttr(name + ".sDivisions")),
                int(_om1._cmds.getAttr(name + ".tDivisions")),
                int(_om1._cmds.getAttr(name + ".uDivisions")))

    def setDivisions(self, s, t, u):
        name = _deformer_name(self._obj)
        try:
            _om1._cmds.setAttr(name + ".sDivisions", int(s))
            _om1._cmds.setAttr(name + ".tDivisions", int(t))
            _om1._cmds.setAttr(name + ".uDivisions", int(u))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def point(self, s, t, u, ReturnStatus=None):
        _anim_status(ReturnStatus)
        name = _deformer_name(self._obj)
        try:
            got = _cmds.xform("%s.pt[%d][%d][%d]" % (name, int(s), int(t), int(u)), q=True, ws=True)
            return _om1.MPoint(float(got[0]), float(got[1]), float(got[2]), 1.0)
        except Exception:
            pass
        # Without a point readback, the point at the grid position inside the lattice's bounds.
        sd, td, ud = self.getDivisions()
        try:
            lo = _cmds.getAttr(name + ".boundingBoxMin")[0]
            hi = _cmds.getAttr(name + ".boundingBoxMax")[0]
        except Exception:
            lo, hi = (-1.0, -1.0, -1.0), (1.0, 1.0, 1.0)
        fx = int(s) / max(sd - 1, 1)
        fy = int(t) / max(td - 1, 1)
        fz = int(u) / max(ud - 1, 1)
        return _om1.MPoint(lo[0] + (hi[0] - lo[0]) * fx, lo[1] + (hi[1] - lo[1]) * fy,
                           lo[2] + (hi[2] - lo[2]) * fz, 1.0)


class MFnLatticeDeformer(MFnGeometryFilter):
    """A free form deformation: its lattices, geometry and divisions."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kFFD):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnLatticeDeformer"

    def create(self, xDiv=2, yDiv=2, zDiv=2, ReturnStatus=None):
        _anim_status(ReturnStatus)
        made = _cmds.deformer(type="ffd")
        name = _one(made)
        self._obj = _om1.MSelectionList().add(str(name)).getDependNode(0)
        return self.object()

    def addGeometry(self, object):
        try:
            _cmds.deformer(_deformer_name(self._obj), edit=True, g=str(_om1.MFnDependencyNode(object).name()))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def removeGeometry(self, object):
        try:
            _cmds.deformer(_deformer_name(self._obj), edit=True, rm=True, g=str(_om1.MFnDependencyNode(object).name()))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def getAffectedGeometry(self, objects):
        _anim_fill(objects, _filter_geometry(self._obj, True))
        return _om1.MStatus()

    def _lattice(self, kind):
        name = _deformer_name(self._obj)
        node_type = "baseLattice" if kind == "base" else "lattice"
        try:
            nodes = _cmds.ls(type=node_type) or []
            if nodes:
                return _om1.MSelectionList().add(str(nodes[0])).getDependNode(0)
        except Exception:
            pass
        try:
            got = _cmds.listConnections(name, source=True, type=kind) or []
            if got:
                return _om1.MSelectionList().add(str(got[0])).getDependNode(0)
        except Exception:
            pass
        found = []
        for source, dest in _om1._api("node.connections", id=self._id()) or []:
            if not str(dest).startswith(name + "."):
                continue
            node = _plug_node(source)
            if node.isNull():
                continue
            try:
                info = _om1._api("node.info", id=int(node._id))
            except Exception:
                continue
            chain = info.get("chain") or []
            if kind == "lattice" and "lattice" in chain:
                found.append(node)
            elif kind == "base" and "baseLattice" in chain:
                found.append(node)
        if found:
            return found[0]
        nodes = _cmds.ls(type=kind) or []
        if nodes:
            return _om1.MSelectionList().add(str(nodes[0])).getDependNode(0)
        return _om1.MObject()

    def getDivisions(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        lattice = self._lattice("lattice")
        if lattice.isNull():
            return (2, 2, 2)
        name = _deformer_name(lattice)
        return (int(_om1._cmds.getAttr(name + ".sDivisions")),
                int(_om1._cmds.getAttr(name + ".tDivisions")),
                int(_om1._cmds.getAttr(name + ".uDivisions")))

    def setDivisions(self, x, y, z):
        lattice = self._lattice("lattice")
        if lattice.isNull():
            return _om1.MStatus(_om1.MStatus.kFailure)
        name = _deformer_name(lattice)
        _om1._cmds.setAttr(name + ".sDivisions", int(x))
        _om1._cmds.setAttr(name + ".tDivisions", int(y))
        _om1._cmds.setAttr(name + ".uDivisions", int(z))
        return _om1.MStatus()

    def resetLattice(self, centerLattice=False):
        return _om1.MStatus()

    def deformLattice(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._lattice("lattice")

    def baseLattice(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._lattice("base")


class MFnWireDeformer(MFnGeometryFilter):
    """A wire deformer: the curves it follows, their reach and its own effect."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kWire):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnWireDeformer"

    def create(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        made = _cmds.deformer(type="wire")
        name = _one(made)
        self._obj = _om1.MSelectionList().add(str(name)).getDependNode(0)
        return self.object()

    def addGeometry(self, object):
        try:
            _cmds.deformer(_deformer_name(self._obj), edit=True, g=str(_om1.MFnDependencyNode(object).name()))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def removeGeometry(self, object):
        try:
            _cmds.deformer(_deformer_name(self._obj), edit=True, rm=True, g=str(_om1.MFnDependencyNode(object).name()))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def getAffectedGeometry(self, objects):
        _anim_fill(objects, _filter_geometry(self._obj, True))
        return _om1.MStatus()

    def _wire_count(self):
        try:
            return int(_one(_cmds.wire(_deformer_name(self._obj), q=True, wireCount=True), 0))
        except Exception:
            return 0

    def numWires(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._wire_count()

    def addWire(self, object):
        curve = str(_om1.MFnDependencyNode(object).name())
        try:
            _cmds.wire(curve, wire=_deformer_name(self._obj))
            return _om1.MStatus()
        except Exception:
            pass
        try:
            _cmds.wire(_deformer_name(self._obj), edit=True, wire=curve)
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def wire(self, wireIndex, ReturnStatus=None):
        _anim_status(ReturnStatus)
        try:
            wires = _cmds.wire(_deformer_name(self._obj), q=True) or []
        except Exception:
            wires = []
        i = int(wireIndex)
        if 0 <= i < len(wires):
            return _om1.MSelectionList().add(str(wires[i])).getDependNode(0)
        return _om1.MObject()

    def wireDropOffDistance(self, wireIndex, ReturnStatus=None):
        _anim_status(ReturnStatus)
        try:
            return float(_om1._cmds.getAttr("%s.dropoffDistance[%d]" % (_deformer_name(self._obj), int(wireIndex))))
        except Exception:
            return 1.0

    def setWireDropOffDistance(self, wireIndex, dropOff):
        try:
            _om1._cmds.setAttr("%s.dropoffDistance[%d]" % (_deformer_name(self._obj), int(wireIndex)), float(dropOff))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def wireScale(self, wireIndex, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return 1.0

    def setWireScale(self, wireIndex, scale):
        _anim_status(_om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host has no wire scale attribute")

    def holdingShape(self, wireIndex, ReturnStatus=None):
        _anim_status(ReturnStatus)
        try:
            got = _cmds.wire(_deformer_name(self._obj), q=True, holder=(int(wireIndex),))
        except Exception:
            got = None
        if got is None:
            return _om1.MObject()
        try:
            return _om1.MSelectionList().add(str(_one(got))).getDependNode(0)
        except Exception:
            return _om1.MObject()

    def setHoldingShape(self, wireIndex, holdingCurve):
        try:
            _cmds.wire(_deformer_name(self._obj), edit=True,
                       holder=(int(wireIndex), str(_om1.MFnDependencyNode(holdingCurve).name())))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def envelope(self, ReturnStatus=None):
        return MFnGeometryFilter.envelope(self, ReturnStatus)

    def setEnvelope(self, envelope):
        return MFnGeometryFilter.setEnvelope(self, envelope)

    def rotation(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_ik_get(self._obj, "rotation", 1.0))

    def setRotation(self, rotation):
        _ik_set(self._obj, "rotation", float(rotation))
        return _om1.MStatus()

    def localIntensity(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_ik_get(self._obj, "localInfluence", 0.0))

    def setLocalIntensity(self, localIntensity):
        _ik_set(self._obj, "localInfluence", float(localIntensity))
        return _om1.MStatus()

    def crossingEffect(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(_ik_get(self._obj, "crossingEffect", 0.0))

    def setCrossingEffect(self, crossingEffect):
        _ik_set(self._obj, "crossingEffect", float(crossingEffect))
        return _om1.MStatus()

    def numDropoffLocators(self, wireIndex, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return 0

    def setDropoffLocator(self, wireIndex, locatorIndex, param, percentage):
        _anim_fail("(kNotImplemented): The host has no wire dropoff locators")

    def getDropoffLocator(self, wireIndex, locatorIndex, param, percentage):
        _anim_fail("(kNotImplemented): The host has no wire dropoff locators")


class MFnMotionPath(_om1.MFnDependencyNode):
    """A motion path: the curve it follows, the objects on it, how it turns them and its markers."""

    __module__ = "aztek.OpenAztekAnim"

    kXaxis = 0
    kYaxis = 1
    kZaxis = 2

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kMotionPath):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnMotionPath"

    def create(self, pathObject, objectToAnimate, timeStart, timeEnd, modifier=None, ReturnStatus=None):
        _anim_status(ReturnStatus)
        made = _cmds.pathAnimation(str(objectToAnimate.fullPathName()), curve=str(pathObject.fullPathName()),
                                   startTimeU=float(timeStart.asUnits(_om1.MTime.uiUnit())),
                                   endTimeU=float(timeEnd.asUnits(_om1.MTime.uiUnit())))
        name = _one(made)
        self._obj = _om1.MSelectionList().add(str(name)).getDependNode(0)
        return self.object()

    def setPathObject(self, pathObject, modifier=None):
        target = str(pathObject.fullPathName())
        try:
            path = _om1.MDagPath(pathObject)
            try:
                path.extendToShape()
            except Exception:
                pass
            target = str(path.fullPathName())
        except Exception:
            pass
        try:
            _cmds.connectAttr(target + ".worldSpace[0]", _deformer_name(self._obj) + ".geometryPath", force=True)
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def pathObject(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        node = _connected_node(self._obj, "geometryPath")
        if node.isNull():
            return _om1.MDagPath()
        try:
            return _om1.MDagPath._of(int(node._id))
        except Exception:
            return _om1.MDagPath()

    def addAnimatedObject(self, objectToAnimate, modifier=None):
        try:
            _cmds.connectAttr(_deformer_name(self._obj) + ".allCoordinates",
                              str(objectToAnimate.fullPathName()) + ".translate", force=True)
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def getAnimatedObjects(self, array):
        name = _deformer_name(self._obj)
        found = []
        for source, dest in _om1._api("node.connections", id=self._id()) or []:
            if not str(source).startswith(name + "."):
                continue
            if not str(dest).endswith(".translate"):
                continue
            node = _plug_node(dest)
            if node.isNull() or any(node == other for other in found):
                continue
            found.append(node)
        paths = []
        for node in found:
            try:
                paths.append(_om1.MDagPath._of(int(node._id)))
            except Exception:
                pass
        _anim_fill(array, paths)
        return _om1.MStatus()

    def _bool(self, attr, default=False):
        try:
            return bool(_cmds.getAttr(_deformer_name(self._obj) + "." + attr))
        except Exception:
            return default

    def _set_bool(self, attr, value):
        try:
            _cmds.setAttr(_deformer_name(self._obj) + "." + attr, bool(value))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def _float(self, attr, default=0.0):
        try:
            return float(_cmds.getAttr(_deformer_name(self._obj) + "." + attr))
        except Exception:
            return default

    def _set_float(self, attr, value):
        try:
            _cmds.setAttr(_deformer_name(self._obj) + "." + attr, float(value))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def setFollow(self, on, modifier=None):
        return self._set_bool("follow", on)

    def follow(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._bool("follow")

    def setFollowAxis(self, axis):
        return self._set_int("frontAxis", int(axis))

    def followAxis(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._float("frontAxis", 0))

    def setUpAxis(self, axis):
        return self._set_int("upAxis", int(axis))

    def upAxis(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._float("upAxis", 1))

    def _set_int(self, attr, value):
        try:
            _cmds.setAttr(_deformer_name(self._obj) + "." + attr, int(value))
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def setBank(self, bank):
        return self._set_bool("bank", bank)

    def bank(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._bool("bank")

    def setBankScale(self, bankScale):
        return self._set_float("bankScale", bankScale)

    def bankScale(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._float("bankScale", 1.0)

    def setBankThreshold(self, bankThreshold):
        return self._set_float("bankLimit", bankThreshold)

    def bankThreshold(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._float("bankLimit", 90.0)

    def setUseNormal(self, use):
        return self._set_int("worldUpType", 4 if use else 3)

    def useNormal(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._float("worldUpType", 3)) == 4

    def setInverseNormal(self, invert):
        return self._set_bool("inverseUp", invert)

    def inverseNormal(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return self._bool("inverseUp")

    def _u_keys(self):
        name = _deformer_name(self._obj)
        try:
            times = _cmds.keyframe(name, attribute="uValue", q=True, timeChange=True) or []
            values = _cmds.keyframe(name, attribute="uValue", q=True, valueChange=True) or []
        except Exception:
            return [], []
        return list(times), list(values)

    def setUStart(self, start):
        times, values = self._u_keys()
        if not times:
            return _om1.MStatus(_om1.MStatus.kFailure)
        _cmds.keyframe(_deformer_name(self._obj), attribute="uValue", edit=True, time=(times[0], times[0]),
                       valueChange=float(start), absolute=True)
        return _om1.MStatus()

    def setUEnd(self, end):
        times, values = self._u_keys()
        if not times:
            return _om1.MStatus(_om1.MStatus.kFailure)
        _cmds.keyframe(_deformer_name(self._obj), attribute="uValue", edit=True, time=(times[-1], times[-1]),
                       valueChange=float(end), absolute=True)
        return _om1.MStatus()

    def uStart(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        times, values = self._u_keys()
        return float(values[0]) if values else 0.0

    def uEnd(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        times, values = self._u_keys()
        return float(values[-1]) if values else 1.0

    def setUTimeStart(self, start):
        times, values = self._u_keys()
        if not times:
            return _om1.MStatus(_om1.MStatus.kFailure)
        _cmds.keyframe(_deformer_name(self._obj), attribute="uValue", edit=True, time=(times[0], times[0]),
                       timeChange=float(start.asUnits(_om1.MTime.uiUnit())), absolute=True)
        return _om1.MStatus()

    def setUTimeEnd(self, end):
        times, values = self._u_keys()
        if not times:
            return _om1.MStatus(_om1.MStatus.kFailure)
        _cmds.keyframe(_deformer_name(self._obj), attribute="uValue", edit=True, time=(times[-1], times[-1]),
                       timeChange=float(end.asUnits(_om1.MTime.uiUnit())), absolute=True)
        return _om1.MStatus()

    def uTimeStart(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        times, values = self._u_keys()
        return _anim_time(times[0]) if times else _anim_time(0.0)

    def uTimeEnd(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        times, values = self._u_keys()
        return _anim_time(times[-1]) if times else _anim_time(0.0)

    def _markers(self, kind):
        found = []
        for name in _cmds.ls(type=kind) or []:
            try:
                marker = _om1.MSelectionList().add(str(name)).getDependNode(0)
                time = float(_cmds.getAttr(str(name) + ".time"))
            except Exception:
                continue
            found.append((time, marker))
        found.sort(key=lambda pair: pair[0])
        return [marker for _time, marker in found]

    def numPositionMarkers(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return len(self._markers("positionMarker"))

    def getPositionMarker(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus)
        found = self._markers("positionMarker")
        i = int(index)
        return _om1.MObject(found[i]) if 0 <= i < len(found) else _om1.MObject()

    def numOrientationMarkers(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return len(self._markers("orientationMarker"))

    def getOrientationMarker(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus)
        found = self._markers("orientationMarker")
        i = int(index)
        return _om1.MObject(found[i]) if 0 <= i < len(found) else _om1.MObject()


class MFnCharacter(_om1.MFnDependencyNode):
    """A character set: its members, its sub-characters and its clips' library and scheduler."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kCharacter):
            _anim_fail()

    @staticmethod
    def className():
        return "MFnCharacter"

    def attachSourceToCharacter(self, sourceClip, dgMod):
        source = _om1.MObject(sourceClip)
        if source.isNull():
            return _om1.MStatus(_om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host has no clip node to attach")

    def attachInstanceToCharacter(self, instanceClip, dgMod):
        _anim_fail("(kNotImplemented): The host has no clip node to attach")

    def addCurveToClip(self, curve, sourceClip, characterPlug, dgMod):
        _anim_fail("(kNotImplemented): The host has no source clip node")

    def createBlend(self, instancedClip1, instancedClip2, blendAnimCurve, dgMod, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host has no clip blend node")

    def blendExists(self, instancedClip1, instancedClip2, blendResult):
        return False

    def removeBlend(self, instancedClip1, instancedClip2, dgMod, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        return False

    def getCharacterThatOwnsPlug(self, plug, result):
        try:
            got = _cmds.character(q=True, characterPlug=str(plug.name()))
        except Exception:
            got = None
        name = _one(got)
        if not name:
            return False
        try:
            _copy(result, _om1.MSelectionList().add(str(name).rpartition(".")[0]).getDependNode(0))
        except Exception:
            return False
        return True

    def getMemberPlugs(self, result):
        _anim_fill(result, [])
        plugs = []
        name = _deformer_name(self._obj)
        i = 0
        while True:
            try:
                member = _cmds.character(name, q=True, memberIndex=i)
            except Exception:
                break
            if not member:
                break
            try:
                plugs.append(_om1.MSelectionList().add(str(member)).getPlug(0))
            except Exception:
                pass
            i += 1
        _anim_fill(result, plugs)
        return _om1.MStatus()

    def getSubCharacters(self, result):
        found = []
        name = _deformer_name(self._obj)
        for source, dest in _om1._api("node.connections", id=self._id()) or []:
            if str(dest).startswith(name + ".subCharacters"):
                node = _plug_node(source)
                if not node.isNull():
                    try:
                        found.append(_om1.MDagPath._of(int(node._id)))
                    except Exception:
                        pass
        try:
            for i in range(result.length()):
                pass
        except Exception:
            pass
        for path in found:
            result.add(path.fullPathName())
        return _om1.MStatus()

    def getClipScheduler(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _connected_node(self._obj, "clipScheduler")

    def getScheduledClipCount(self, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host's clip schedule data is not readable through this function set")

    def getScheduledClip(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host's clip schedule data is not readable through this function set")

    def getSourceClipCount(self, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host's clip library data is not readable through this function set")

    def getSourceClip(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host's clip library data is not readable through this function set")

    def getBlendCount(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return 0

    def getBlend(self, index, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        return _om1.MObject()

    def getBlendClips(self, index, clip1, clip2):
        return _om1.MStatus(_om1.MStatus.kFailure)


class MFnClip(_om1.MFnDependencyNode):
    """A clip: a source range or an instance of it, its scale, cycles and absolute channels."""

    __module__ = "aztek.OpenAztekAnim"

    def _check(self, obj):
        if not obj.hasFn(_om1.MFn.kClip) and getattr(obj, "_kind", None) != "node":
            _anim_fail()

    @staticmethod
    def className():
        return "MFnClip"

    def createSourceClip(self, sourceStart, sourceDuration, dgMod, ReturnStatus=None):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host has no clip node type")

    def createInstancedClip(self, sourceClip, start, dgMod, ReturnStatus=None, absolute=True, postCycle=0.0,
                            weight=1.0, scale=1.0, preCycle=0.0):
        _anim_status(ReturnStatus, _om1.MStatus.kFailure)
        _anim_fail("(kNotImplemented): The host has no clip node type")

    def _get(self, attr, default=0.0):
        try:
            return _om1._cmds.getAttr(_deformer_name(self._obj) + "." + attr)
        except Exception:
            return default

    def _set(self, attr, *values):
        try:
            _om1._cmds.setAttr(_deformer_name(self._obj) + "." + attr, *values)
        except Exception:
            return _om1.MStatus(_om1.MStatus.kFailure)
        return _om1.MStatus()

    def isInstancedClip(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return bool(self._get("sourceStart", None) is not None)

    def isPose(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return False

    def sourceClip(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _connected_node(self._obj, "sourceClip")

    def getPreCycle(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._get("preCycle", 0.0))

    def getPostCycle(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._get("postCycle", 0.0))

    def getCycle(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._get("cycle", 0.0))

    def getWeight(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._get("weight", 1.0))

    def getScale(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return float(self._get("scale", 1.0))

    def getAbsolute(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return bool(self._get("absolute", True))

    def getEnabled(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return bool(self._get("enabled", True))

    def getStartFrame(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_time(self._get("start", 0.0))

    def getSourceStart(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_time(self._get("sourceStart", 0.0))

    def getSourceDuration(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _anim_time(self._get("sourceEnd", 0.0))

    def getMemberAnimCurves(self, curves, associatedAttrs):
        _anim_fill(curves, [])
        _anim_fill(associatedAttrs, [])
        return _om1.MStatus()

    def getAbsoluteChannelSettings(self, absoluteChannels):
        _anim_fill(absoluteChannels, [])
        return _om1.MStatus()

    def getTrack(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._get("track", 0))

    def setPoseClip(self, state, mod=None):
        return _om1.MStatus(_om1.MStatus.kFailure) if self._get("pose", None) is None else self._set("pose", bool(state))

    def setPreCycle(self, cycle, mod=None):
        return self._set("preCycle", float(cycle))

    def setPostCycle(self, cycle, mod=None):
        return self._set("postCycle", float(cycle))

    def setCycle(self, cycle, mod=None):
        return self._set("cycle", float(cycle))

    def setWeight(self, wt, mod=None):
        return self._set("weight", float(wt))

    def setScale(self, scale, mod=None):
        return self._set("scale", float(scale))

    def setAbsolute(self, abs, mod=None):
        return self._set("absolute", bool(abs))

    def setEnabled(self, val, mod=None):
        return self._set("enabled", bool(val))

    def setStartFrame(self, start, mod=None):
        return self._set("start", float(start.asUnits(_om1.MTime.uiUnit())))

    def setSourceData(self, start, duration, mod=None):
        status = self._set("sourceStart", float(start.asUnits(_om1.MTime.uiUnit())))
        if status.error():
            return status
        return self._set("sourceEnd", float((start + duration).asUnits(_om1.MTime.uiUnit())))

    def setTrack(self, index, mod=None):
        return self._set("track", int(index))

    def setAbsoluteChannelSettings(self, absoluteChannels, mod=None):
        return _om1.MStatus(_om1.MStatus.kFailure)


# ---------------------------------------------------------------------------------------------------------------------
# The MPx anim bases: the classes a plug-in derives from.


def _mpx_attr(name, short, kind="double", array=False):
    o = _om1.MObject()
    o._kind = "attr"
    o._attr = {"name": name, "short": short, "type": kind, "default": 0.0, "array": bool(array), "input": True}
    o._fn = _om1.MFn.kCompoundAttribute if kind == "compound" else _om1.MFn.kNumericAttribute
    return o


class MPxDeformerNode(_om1.MPxNode):
    """The base of a deformer: its weight list, its deformation flags and weightValue."""

    __module__ = "aztek.OpenAztekAnim"

    weightList = _mpx_attr("weightList", "wl", "compound", True)
    weights = _mpx_attr("weights", "w", "double", True)

    def __init__(self):
        _om1.MPxNode.__init__(self)
        self._existing_connection = False
        self._deformation_details = 0

    @staticmethod
    def className():
        return "MPxDeformerNode"

    def type(self):
        return _om1.MPxNode.kDeformerNode

    def weightValue(self, mblock, multiIndex, wtIndex):
        try:
            return float(_om1._cmds.getAttr("%s.weightList[%d].weights[%d]" % (self.name(), int(multiIndex), int(wtIndex))))
        except Exception:
            return 1.0

    def setUseExistingConnectionWhenSetEditing(self, state):
        self._existing_connection = bool(state)
        return None

    def setDeformationDetails(self, flags):
        self._deformation_details = int(flags)
        return _om1.MStatus()

    def getDeformationDetails(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return int(self._deformation_details)


class MPxSkinCluster(MPxDeformerNode):
    """The base of a skin cluster: its weight list and bind matrices."""

    __module__ = "aztek.OpenAztekAnim"

    weightList = _mpx_attr("weightList", "wl", "compound", True)
    weights = _mpx_attr("weights", "w", "double", True)
    matrix = _mpx_attr("matrix", "ma", "matrix", True)
    bindPreMatrix = _mpx_attr("bindPreMatrix", "bpm", "matrix", True)

    @staticmethod
    def className():
        return "MPxSkinCluster"

    def type(self):
        return 23


class MPxBlendShape(MPxDeformerNode):
    """The base of a blend shape: its target hierarchy and deformData."""

    __module__ = "aztek.OpenAztekAnim"

    weight = _mpx_attr("weight", "w", "double", True)
    inputTarget = _mpx_attr("inputTarget", "it", "compound", True)
    inputTargetGroup = _mpx_attr("inputTargetGroup", "itg", "compound", True)
    inputTargetItem = _mpx_attr("inputTargetItem", "iti", "compound", True)
    inputGeomTarget = _mpx_attr("inputGeomTarget", "igt", "compound", True)
    inputPointsTarget = _mpx_attr("inputPointsTarget", "ipt", "compound", True)
    inputComponentsTarget = _mpx_attr("inputComponentsTarget", "ict", "compound", True)
    targetWeights = _mpx_attr("targetWeights", "tw", "double", True)

    @staticmethod
    def className():
        return "MPxBlendShape"

    def type(self):
        return 25

    def deformData(self, block, geomData, groupId, mat, multiIndex):
        return _om1.MStatus()


class MPxGeometryFilter(MPxDeformerNode):
    """The base of a geometry filter: its input and output geometry, its envelope and deform."""

    __module__ = "aztek.OpenAztekAnim"

    kDeformsUVs = 1 << 1
    kDeformsColors = 1 << 2

    input = _mpx_attr("input", "ip", "compound", True)
    inputGeom = _mpx_attr("inputGeom", "ig", "compound", True)
    groupId = _mpx_attr("groupId", "gi", "long")
    componentTagExpression = _mpx_attr("componentTagExpression", "cte", "string")
    outputGeom = _mpx_attr("outputGeom", "og", "compound", True)
    envelope = _mpx_attr("envelope", "en", "float")

    @staticmethod
    def className():
        return "MPxGeometryFilter"

    def type(self):
        return 24

    def deform(self, block, iterator, mat, multiIndex):
        return _om1.MStatus()

    def accessoryAttribute(self):
        return _om1.MObject()

    def accessoryNodeSetup(self, cmd):
        return _om1.MStatus()

    def setModifiedCallback(self, list, listAdded):
        return None

    def getGeometryIterator(self, iterator, block, dataHandle, multiIndex, readOnly=True, ReturnStatus=None):
        _anim_status(ReturnStatus)
        # kSubsetStateAll: the iterator a base filter gives covers the whole shape.
        return 0

    def getFixedSetupData(self, name):
        return _om1.MObject()


class MPxConstraint(_om1.MPxNode):
    """The base of a constraint: its target and output attributes and the point queries it makes."""

    __module__ = "aztek.OpenAztekAnim"

    kScene = 0
    kObject = 1
    kObjectRotation = 2
    kVector = 3
    kLast = 4

    enableRestPosition = _mpx_attr("enableRestPosition", "erp", "bool")
    lockOutput = _mpx_attr("lockOutput", "lo", "bool")

    def __init__(self):
        _om1.MPxNode.__init__(self)

    @staticmethod
    def className():
        return "MPxConstraint"

    def weightAttribute(self):
        return _om1.MObject()

    def targetAttribute(self):
        return _om1.MObject()

    def constraintRotateOrderAttribute(self):
        return _om1.MObject()

    def passiveOutputAttribute(self):
        return _om1.MObject()

    def getOutputAttributes(self, attributeArray):
        if attributeArray is not None:
            _anim_fill(attributeArray, [])
        return None

    def _geometry(self, dataGeometryObject):
        try:
            if dataGeometryObject is None or dataGeometryObject.isNull():
                return None
            if dataGeometryObject.hasFn(_om1.MFn.kMesh):
                return _om1.MFnMesh(dataGeometryObject)
        except Exception:
            return None
        return None

    def closestPoint(self, dataGeometryObject, toThisPoint, theClosestPoint):
        mesh = self._geometry(dataGeometryObject)
        if mesh is None:
            return _om1.MStatus(_om1.MStatus.kFailure)
        points = mesh.getPoints()
        best, best_i = None, 0
        for i, p in enumerate(points):
            d = p.distanceTo(toThisPoint)
            if best is None or d < best:
                best, best_i = d, i
        _copy(theClosestPoint, points[best_i] if points else toThisPoint)
        return _om1.MStatus()

    def closestNormal(self, dataGeometryObject, toThisPoint, theNormal):
        mesh = self._geometry(dataGeometryObject)
        if mesh is None:
            return _om1.MStatus(_om1.MStatus.kFailure)
        points = mesh.getPoints()
        best_i = 0
        best = None
        for i, p in enumerate(points):
            d = p.distanceTo(toThisPoint)
            if best is None or d < best:
                best, best_i = d, i
        _copy(theNormal, mesh.getVertexNormal(best_i, True))
        return _om1.MStatus()

    def closestTangent(self, dataGeometryObject, toThisPoint, theTangent):
        mesh = self._geometry(dataGeometryObject)
        if mesh is None:
            return _om1.MStatus(_om1.MStatus.kFailure)
        normal = _om1.MVector()
        self.closestNormal(dataGeometryObject, toThisPoint, normal)
        up = _om1.MVector(0.0, 1.0, 0.0)
        tangent = normal ^ up
        if tangent.length() < 1e-9:
            tangent = normal ^ _om1.MVector(1.0, 0.0, 0.0)
        _copy(theTangent, tangent.normal())
        return _om1.MStatus()

    def computeAim(self, parentInverseMatrix, targetVector, aimVector, upVector, wupVector,
                   order=0, jointOrient=None, ResultStatus=None):
        _anim_status(ResultStatus)
        q = _om1.MQuaternion(aimVector, targetVector)
        if jointOrient is not None:
            q = q * _om1.MQuaternion(jointOrient).inverse()
        return q.asEulerRotation(int(order))

    def worldUpVector(self, upType, upVector, upMatrix, constrPoint, ResultStatus=None):
        _anim_status(ResultStatus)
        mode = int(upType)
        if mode == self.kScene:
            return _om1.MVector(0.0, 1.0, 0.0)
        if mode == self.kVector:
            return _om1.MVector(upVector)
        m = _om1.MMatrix(upMatrix)
        if mode == self.kObject:
            return _om1.MVector(m.getElement(1, 0), m.getElement(1, 1), m.getElement(1, 2)).normal()
        return _om1.MVector(
            upVector.x * m.getElement(0, 0) + upVector.y * m.getElement(1, 0) + upVector.z * m.getElement(2, 0),
            upVector.x * m.getElement(0, 1) + upVector.y * m.getElement(1, 1) + upVector.z * m.getElement(2, 1),
            upVector.x * m.getElement(0, 2) + upVector.y * m.getElement(1, 2) + upVector.z * m.getElement(2, 2),
        ).normal()

    def worldConstraintPoint(self, parentInverseMatrix, translate, rotatePivot, rotatePivotTranslate,
                             ResultStatus=None):
        _anim_status(ResultStatus)
        p = _om1.MPoint(translate.x + rotatePivot.x + rotatePivotTranslate.x,
                        translate.y + rotatePivot.y + rotatePivotTranslate.y,
                        translate.z + rotatePivot.z + rotatePivotTranslate.z, 1.0)
        m = _om1.MMatrix(parentInverseMatrix)
        return _om1.MPoint(
            p.x * m.getElement(0, 0) + p.y * m.getElement(1, 0) + p.z * m.getElement(2, 0) + m.getElement(3, 0),
            p.x * m.getElement(0, 1) + p.y * m.getElement(1, 1) + p.z * m.getElement(2, 1) + m.getElement(3, 1),
            p.x * m.getElement(0, 2) + p.y * m.getElement(1, 2) + p.z * m.getElement(2, 2) + m.getElement(3, 2),
            1.0,
        )


class MPxConstraintCommand(_om1.MPxCommand):
    """The base of a constraint's command: its syntax, its create/edit/query split and its targets."""

    __module__ = "aztek.OpenAztekAnim"

    kTransform = 0
    kGeometryShape = 1
    kLast = 2

    def __init__(self):
        _om1.MPxCommand.__init__(self)
        self._args = None
        self._constraint = None

    @staticmethod
    def className():
        return "MPxConstraintCommand"

    def doIt(self, argList):
        self._args = argList
        self.parseArgs(argList)
        return self.doCreate()

    def undoIt(self):
        return _om1.MStatus()

    def redoIt(self):
        return _om1.MStatus()

    def appendSyntax(self):
        return _om1.MStatus()

    def constraintNode(self):
        return self._constraint

    def parseArgs(self, argList):
        return _om1.MStatus()

    def syntax(self, ReturnStatus=None):
        _anim_status(ReturnStatus)
        return _om1.MSyntax()

    def doEdit(self):
        return _om1.MStatus()

    def doCreate(self):
        return _om1.MStatus()

    def doQuery(self):
        return _om1.MStatus()

    def createdConstraint(self, constraint):
        self._constraint = constraint
        return None

    def supportsOffset(self):
        return False

    def hasVectorFlags(self):
        return False

    def constraintTypeId(self):
        return _om1.MTypeId(0)

    def targetType(self):
        return self.kTransform

    def _empty_attr(self):
        return _om1.MObject()

    aimVectorAttribute = _empty_attr
    upVectorAttribute = _empty_attr
    worldUpMatrixAttribute = _empty_attr
    worldUpTypeAttribute = _empty_attr
    worldUpVectorAttribute = _empty_attr
    offsetAttribute = _empty_attr
    constraintInstancedAttribute = _empty_attr
    constraintOutputAttribute = _empty_attr
    constraintRestAttribute = _empty_attr
    constraintEnableRestAttribute = _empty_attr
    constraintTargetInstancedAttribute = _empty_attr
    constraintTargetAttribute = _empty_attr
    constraintTargetWeightAttribute = _empty_attr
    objectAttribute = _empty_attr

    def getObjectAttributesArray(self, array):
        if array is not None:
            _anim_fill(array, [])
        return None

    def handleNewTargets(self, dagObject):
        return _om1.MStatus()

    def connectTarget(self, target, index):
        return _om1.MStatus()

    def connectObjectAndConstraint(self, modifier):
        return _om1.MStatus()

    def setRestPosition(self, modifier):
        return _om1.MStatus()

    def connectGeometryAttribute(self, opaqueTarget, index, constraintAttr):
        return _om1.MStatus()

    def connectTargetAttribute(self, *args):
        return _om1.MStatus()

    def connectObjectAttribute(self, objectAttr, constraintAttr, toConstraint=True, instanced=False):
        return _om1.MStatus()

    def transformObject(self):
        return _om1.MObject()


class MPxIkSolver:
    """The base of a scripted IK solver: its handle group, spaces, limits and joint angles."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self):
        self._group = None
        self._world = _om1.MMatrix()
        self._solver = _om1.MMatrix()
        self._tolerance = 1e-5
        self._iterations = 2147483647

    @staticmethod
    def className():
        return "MPxIkSolver"

    def preSolve(self):
        return _om1.MStatus()

    def doSolve(self):
        return _om1.MStatus()

    def postSolve(self, status):
        return _om1.MStatus()

    def solverTypeName(self):
        return _om1.MString("")

    def isSingleChainOnly(self):
        return False

    def isPositionOnly(self):
        return False

    def hasJointLimitSupport(self):
        return False

    def hasUniqueSolution(self):
        return False

    def groupHandlesByTopology(self):
        return False

    def setFuncValueTolerance(self, tolerance):
        self._tolerance = float(tolerance)
        return _om1.MStatus()

    def setMaxIterations(self, value):
        self._iterations = int(value)
        return _om1.MStatus()

    def handleGroup(self):
        return self._group

    def setHandleGroup(self, group):
        self._group = group
        return None

    def toWorldSpace(self):
        return self._world

    def toSolverSpace(self):
        return self._solver

    def funcValueTolerance(self):
        return self._tolerance

    def maxIterations(self):
        return self._iterations

    def snapHandle(self, handle):
        return None

    def _handles(self):
        return list(self._group._handles) if self._group is not None else []

    def getJointAngles(self, angles):
        values = []
        for handle in self._handles():
            try:
                name = _ik_name(_anim_node(handle))
                for joint in _cmds.ikHandle(name, q=True, jointList=True) or []:
                    values.extend(float(v) for v in _cmds.getAttr(str(joint) + ".rotate")[0])
            except Exception:
                pass
        _anim_fill(angles, values)
        return _om1.MStatus()

    def setJointAngles(self, angles):
        values = list(angles)
        pos = 0
        for handle in self._handles():
            try:
                name = _ik_name(_anim_node(handle))
                for joint in _cmds.ikHandle(name, q=True, jointList=True) or []:
                    if pos + 3 <= len(values):
                        _cmds.setAttr(str(joint) + ".rotate", values[pos], values[pos + 1], values[pos + 2])
                        pos += 3
            except Exception:
                pass
        return _om1.MStatus()

    def setToRestAngles(self):
        return None


class MPxIkSolverNode(MPxIkSolver, _om1.MPxNode):
    """The base of an IK solver node: a solver that is also a node, with its own switches."""

    __module__ = "aztek.OpenAztekAnim"

    def __init__(self):
        MPxIkSolver.__init__(self)
        _om1.MPxNode.__init__(self)
        self._rotate_plane = True
        self._single_chain = True
        self._position_only = False
        self._joint_limits = True
        self._unique = False

    @staticmethod
    def className():
        return "MPxIkSolverNode"

    def type(self):
        return _om1.MPxNode.kIkSolverNode

    def _get_flag(self, attr, status):
        _anim_status(status)
        return bool(getattr(self, attr))

    def _set_flag(self, attr, value):
        setattr(self, attr, bool(value))
        return _om1.MStatus()

    def rotatePlane(self, ReturnStatus=None):
        return self._get_flag("_rotate_plane", ReturnStatus)

    def setRotatePlane(self, rotatePlane):
        return self._set_flag("_rotate_plane", rotatePlane)

    def singleChainOnly(self, ReturnStatus=None):
        return self._get_flag("_single_chain", ReturnStatus)

    def setSingleChainOnly(self, singleChainOnly):
        return self._set_flag("_single_chain", singleChainOnly)

    def positionOnly(self, ReturnStatus=None):
        return self._get_flag("_position_only", ReturnStatus)

    def setPositionOnly(self, positionOnly):
        return self._set_flag("_position_only", positionOnly)

    def supportJointLimits(self, ReturnStatus=None):
        return self._get_flag("_joint_limits", ReturnStatus)

    def setSupportJointLimits(self, supportJointLimits):
        return self._set_flag("_joint_limits", supportJointLimits)

    def uniqueSolution(self, ReturnStatus=None):
        return self._get_flag("_unique", ReturnStatus)

    def setUniqueSolution(self, uniqueSolution):
        return self._set_flag("_unique", uniqueSolution)

    def isSingleChainOnly(self):
        return bool(self._single_chain)

    def isPositionOnly(self):
        return bool(self._position_only)

    def hasJointLimitSupport(self):
        return bool(self._joint_limits)

    def hasUniqueSolution(self):
        return bool(self._unique)

    def isAttributeCreatedBySolver(self, attr):
        return False


class MPxGPUDeformer:
    """The base of a GPU deformer: its evaluate forms, its buffers and the fixed setup data it asks for."""

    __module__ = "aztek.OpenAztekAnim"

    kSuccess = 0
    kFailure = 1
    kNotImplemented = 2

    def __init__(self):
        self._falloff_dirty = False

    @staticmethod
    def className():
        return "MPxGPUDeformer"

    def evaluate(self, *args):
        # The three reference forms differ in what they are handed; the base deformer does no work.
        return self.kSuccess

    def terminate(self):
        return None

    def createOutputBuffer(self, inputBuffer):
        out = MGPUDeformerBuffer(inputBuffer)
        out._read_only = False
        return out

    def getIndexMapper(self, imap):
        if imap is not None:
            imap._set(imap.fullCount(), list(range(imap.affectCount())))
        return False

    def getFixedSetupData(self, name):
        return _om1.MObject()

    def isFalloffWeightsDirty(self):
        return bool(self._falloff_dirty)

    @staticmethod
    def hasAttributeBeenModified(evaluationNode, attribute):
        return False

    @staticmethod
    def hasPlugBeenModified(plug):
        return False

    @staticmethod
    def sPositionsName():
        return _om1.MUniqueString("positions")

    @staticmethod
    def sGeometryMatrixName():
        return _om1.MUniqueString("geometryMatrix")

    @staticmethod
    def sInverseGeometryMatrixName():
        return _om1.MUniqueString("inverseGeometryMatrix")

    @staticmethod
    def isFalloffWeightsDependantOnCurrentGeometry(evaluationNode, multiIndex):
        return False
