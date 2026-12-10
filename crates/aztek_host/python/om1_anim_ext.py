# aztek.OpenAztekAnim (maya.OpenMayaAnim), the Phase 3 classes written from scratch.
#
# Loaded after om1_anim, so every class here is the 1.0 class. It reads the host through maya.cmds and _api, and
# hands values back through the 1.0 classes: no 2.0 class is imported, subclassed or converted.
#
# The keyframe deltas a MAnimMessage callback is given are MObject data; their kind table is the 1.0 one, and this
# module repairs the delta kind on the way in so hasFn answers the reference's families.

import itertools as _itertools
import json as _json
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
