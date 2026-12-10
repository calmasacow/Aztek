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
    "move": _om1.MFn.kKeyframeDeltaMove,
    "addRemove": _om1.MFn.kKeyframeDeltaAddRemove,
    "tangent": _om1.MFn.kKeyframeDeltaTangent,
    "breakdown": _om1.MFn.kKeyframeDeltaBreakdown,
}


def _anim_delta_object(record):
    """One delta from the host as an MObject the 1.0 delta function sets read."""
    o = _om1.MObject()
    o._kind = "data"
    o._fn = _ANIM_DELTA_FN.get(record.get("type"), _om1.MFn.kKeyframeDelta)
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
