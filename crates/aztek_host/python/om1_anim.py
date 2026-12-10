# aztek.OpenAztekAnim (maya.OpenMayaAnim): API 1.0 over aztek.api.OpenAztekAnim.

import aztek.api.OpenAztekAnim as _oma2
import aztek.OpenAztek as _om1

_v1, _to1, _put, _Ptr, _out, _arr_fill, _copy = _om1._v1, _om1._to1, _om1._put, _om1._Ptr, _om1._out, _om1._arr_fill, _om1._copy
_MDoubleArray = _om1.MDoubleArray


def _sk_influences(self, arr=None):
    got = _oma2.MFnSkinCluster.influenceObjects(self)
    if arr is None:
        return _to1(got)
    _arr_fill(arr, got)
    return len(got)


def _sk_get_weights(self, path, comp, *args):
    # 1.0: (path, comp, weights, uint* influenceCount), (path, comp, influenceIndex, weights) or
    # (path, comp, MIntArray influenceIndices, weights).
    if not args:
        return _to1(_oma2.MFnSkinCluster.getWeights(self, path, comp))
    if isinstance(args[0], list) and len(args) >= 2 and isinstance(args[1], _Ptr):
        w, n = _oma2.MFnSkinCluster.getWeights(self, path, comp)
        _arr_fill(args[0], w)
        _put(args[1], n)
        return None
    if len(args) >= 2 and isinstance(args[1], list):
        which = int(args[0]) if isinstance(args[0], int) else [int(i) for i in args[0]]
        _arr_fill(args[1], _oma2.MFnSkinCluster.getWeights(self, path, comp, which))
        return None
    return _to1(_oma2.MFnSkinCluster.getWeights(self, path, comp, *args))


def _sk_set_weights(self, path, comp, influences, values, normalize=True, old=None):
    if isinstance(values, (int, float)):
        values = [float(values)]
    got = _oma2.MFnSkinCluster.setWeights(self, path, comp, influences, _om1.MDoubleArray(values), normalize, old is not None)
    if old is not None and got is not None:
        _arr_fill(old, got)


def _sk_affected(self, path, sel=None, weights=None):
    s, w = _oma2.MFnSkinCluster.getPointsAffectedByInfluence(self, path)
    if sel is None:
        return _to1((s, w))
    _om1.MSelectionList.clear(sel)
    _om1._om2.MSelectionList.merge(sel, s)
    _arr_fill(weights, w)


def _sk_geometry(name):
    f = getattr(_oma2.MFnSkinCluster, name)

    def call(self, arr=None):
        return _out(arr, f(self))

    return call


def _sk_blend(self, path, comp, arr=None):
    return _out(arr, _oma2.MFnSkinCluster.getBlendWeights(self, path, comp))


def _sk_check(self, obj):
    # The 1.0 kind table is the reference's, so the check uses the 1.0 constant rather than the 2.0 one.
    if not obj.hasFn(_om1.MFn.kSkinClusterFilter):
        _om1._fail()


MFnSkinCluster = _v1(
    _oma2.MFnSkinCluster,
    {
        "_check": _sk_check,
        "influenceObjects": _sk_influences,
        "getWeights": _sk_get_weights,
        "setWeights": _sk_set_weights,
        "getPointsAffectedByInfluence": _sk_affected,
        "getOutputGeometry": _sk_geometry("getOutputGeometry"),
        "getInputGeometry": _sk_geometry("getInputGeometry"),
        "getBlendWeights": _sk_blend,
    },
)
MFnSkinCluster.__module__ = "aztek.OpenAztekAnim"
MAnimControl = _v1(_oma2.MAnimControl)
MAnimControl.__module__ = "aztek.OpenAztekAnim"


def _ac_find(self, t, ptr=None):
    i = _oma2.MFnAnimCurve.find(self, t)
    if ptr is None:
        return i
    if i is None:
        return False
    _put(ptr, i)
    return True


_curve_type = _oma2.MFnAnimCurve.animCurveType.fget
MFnAnimCurve = _v1(
    _oma2.MFnAnimCurve,
    {
        "find": _ac_find,
        "isTimeInput": lambda self: _curve_type(self) <= 3,
        "isUnitlessInput": lambda self: _curve_type(self) > 3,
    },
)
MFnAnimCurve.__module__ = "aztek.OpenAztekAnim"



# ---------------------------------------------------------------------------------------------------------------------
# IK: joints, handles, effectors and the handle groups solvers are given.


def _ik_check(fn):
    def check(self, obj):
        if not obj.hasFn(fn):
            _om1._om2._fail()

    return check


def _ij_get_orientation(self, out=None):
    q = _oma2.MFnIkJoint.orientation(self)
    if out is None:
        return _to1(q)
    _copy(out, q.asEulerRotation() if isinstance(out, _om1._om2.MEulerRotation) else q)


MFnIkJoint = type(
    "MFnIkJoint",
    (_om1.MFnTransform,),
    {
        "__module__": "aztek.OpenAztekAnim",
        "_check": _ik_check(_om1.MFn.kJoint),
        "getOrientation": _ij_get_orientation,
        "setOrientation": lambda self, rot: _oma2.MFnIkJoint.setOrientation(self, rot),
        "getScaleOrientation": lambda self, out=None: _out(out, _oma2.MFnIkJoint.scaleOrientation(self)),
        "getSegmentScale": lambda self, ptr=None: _put(ptr, *_oma2.MFnIkJoint.segmentScale(self)),
        "getPreferedAngle": lambda self, out=None: _out(out, _oma2.MFnIkJoint.preferredAngle(self)),
        "setPreferedAngle": lambda self, rot: _oma2.MFnIkJoint.setPreferredAngle(self, rot),
    },
)


def _ik_path(flag):
    def get(self, out=None):
        r = _om1._om2._cmds.ikHandle(self.fullPathName(), query=True, **{flag: True})
        name = r[0] if isinstance(r, list) else r
        got = _om1._om2.MSelectionList().add(name).getDagPath(0)
        if out is None:
            return _to1(got)
        _copy(out, got)

    return get


def _ik_number(attr):
    def get(self):
        return float(_om1._om2._cmds.getAttr(self.fullPathName() + "." + attr))

    return get


def _ik_solver(self):
    r = _om1._om2._cmds.ikHandle(self.fullPathName(), query=True, solver=True)
    name = r[0] if isinstance(r, list) else r
    return _to1(_om1._om2.MSelectionList().add(name).getDependNode(0))


MFnIkHandle = type(
    "MFnIkHandle",
    (_om1.MFnTransform,),
    {
        "__module__": "aztek.OpenAztekAnim",
        "_check": _ik_check(_om1.MFn.kIkHandle),
        "getStartJoint": _ik_path("startJoint"),
        "getEffector": _ik_path("endEffector"),
        "solver": _ik_solver,
        "priority": _ik_number("priority"),
        "weight": _ik_number("weight"),
        "poWeight": _ik_number("poWeight"),
    },
)

MFnIkEffector = type("MFnIkEffector", (_om1.MFnTransform,), {"__module__": "aztek.OpenAztekAnim", "_check": _ik_check(_om1.MFn.kIkEffector)})


class MIkHandleGroup(object):
    """The handles a solver solves together: here, the one handle being solved."""

    def __init__(self, handles=None):
        self._handles = list(handles or [])
        self._priority = 0
        self._solver = 0

    def priority(self):
        return self._priority

    def setPriority(self, p):
        self._priority = int(p)

    def solverID(self):
        return self._solver

    def setSolverID(self, i):
        self._solver = int(i)

    def solverPriority(self):
        return self._priority

    def handleCount(self):
        return len(self._handles)

    def handle(self, index):
        return _to1(_om1._om2._node_object(self._handles[index]))

    def dofCount(self):
        return 0

    def isUnderControl(self):
        return True

    def checkEffectorAtGoal(self):
        return False

    def solve(self):
        return 0


# ---------------------------------------------------------------------------------------------------------------------
# Messages, the keyframe deltas their callbacks are given, MAnimUtil and MAnimCurveChange.

MAnimMessage = _om1._MAnimMessage1
MAnimMessage.__module__ = "aztek.OpenAztekAnim"


def _delta_check(fn):
    def check(self, obj):
        if not obj.hasFn(fn):
            _om1._om2._fail()

    return check


def _delta(self):
    return self._obj._data if self._obj._kind == "data" else {}


def _delta_time(frame):
    u = _om1.MTime.uiUnit()
    return _om1.MTime(float(frame), u)


def _tangent_type(name):
    return _oma2.MFnAnimCurve._TANGENTS.get(name, _oma2.MFnAnimCurve.kTangentGlobal)


class MFnKeyframeDelta(_om1.MFnBase):
    __module__ = "aztek.OpenAztekAnim"
    _check = _delta_check(_om1.MFn.kKeyframeDelta)

    def paramCurve(self):
        return _to1(_om1._om2._node_object(int(_delta(self).get("curve", 0))))

    def keyIndex(self):
        return int(_delta(self).get("index", 0))


class MFnKeyframeDeltaMove(MFnKeyframeDelta):
    __module__ = "aztek.OpenAztekAnim"
    _check = _delta_check(_om1.MFn.kKeyframeDeltaMove)

    def previousIndex(self):
        return int(_delta(self).get("previousIndex", 0))

    def currentTime(self):
        return _delta_time(_delta(self).get("time", 0.0))

    def previousTime(self):
        return _delta_time(_delta(self).get("previousTime", 0.0))

    def currentValue(self):
        return float(_delta(self).get("value", 0.0))

    def previousValue(self):
        return float(_delta(self).get("previousValue", 0.0))


class MFnKeyframeDeltaAddRemove(MFnKeyframeDelta):
    __module__ = "aztek.OpenAztekAnim"
    _check = _delta_check(_om1.MFn.kKeyframeDeltaAddRemove)
    kAdded = 0
    kRemoved = 1
    kReplaced = 2

    def deltaType(self):
        return self.kAdded if _delta(self).get("added") else self.kRemoved

    def time(self):
        return _delta_time(_delta(self).get("time", 0.0))

    def value(self):
        return float(_delta(self).get("value", 0.0))

    def replacedValue(self):
        return float(_delta(self).get("value", 0.0))


class MFnKeyframeDeltaTangent(MFnKeyframeDelta):
    __module__ = "aztek.OpenAztekAnim"
    _check = _delta_check(_om1.MFn.kKeyframeDeltaTangent)

    def inTangentType(self):
        return _tangent_type(_delta(self).get("inTangent"))

    def outTangentType(self):
        return _tangent_type(_delta(self).get("outTangent"))

    def previousInTangentType(self):
        return _tangent_type(_delta(self).get("previousInTangent"))

    def previousOutTangentType(self):
        return _tangent_type(_delta(self).get("previousOutTangent"))


class MFnKeyframeDeltaBreakdown(MFnKeyframeDelta):
    __module__ = "aztek.OpenAztekAnim"
    _check = _delta_check(_om1.MFn.kKeyframeDeltaBreakdown)

    def isBreakdown(self):
        return bool(_delta(self).get("isBreakdown"))

    def wasBreakdown(self):
        return bool(_delta(self).get("wasBreakdown"))


def _au_plugs(obj, *args):
    # 1.0: (obj, MPlugArray, checkParent) or (obj, checkParent).
    arr = next((a for a in args if isinstance(a, list)), None)
    check = next((a for a in args if isinstance(a, bool)), False)
    got = _oma2.MAnimUtil.findAnimatedPlugs(obj, check)
    if arr is None:
        return _to1(got)
    _arr_fill(arr, got)
    return len(got) > 0


def _au_animation(plug, arr=None):
    got = _oma2.MAnimUtil.findAnimation(plug)
    if arr is None:
        return _to1(got)
    _arr_fill(arr, got)
    return len(got) > 0


def _au_sdk(plug, curves=None, drivers=None):
    c, d = _oma2.MAnimUtil.findSetDrivenKeyAnimation(plug)
    if curves is None:
        return _to1((c, d))
    _arr_fill(curves, c)
    if drivers is not None:
        _arr_fill(drivers, d)
    return len(c) > 0


MAnimUtil = _v1(
    _oma2.MAnimUtil,
    {
        "findAnimatedPlugs": staticmethod(_au_plugs),
        "findAnimation": staticmethod(_au_animation),
        "findSetDrivenKeyAnimation": staticmethod(_au_sdk),
    },
)
MAnimUtil.__module__ = "aztek.OpenAztekAnim"
MAnimCurveChange = _v1(_oma2.MAnimCurveChange)
MAnimCurveChange.__module__ = "aztek.OpenAztekAnim"

__all__ = [
    "MFnSkinCluster", "MAnimControl", "MFnAnimCurve", "MFnIkJoint", "MFnIkHandle", "MFnIkEffector", "MIkHandleGroup",
    "MAnimMessage", "MAnimUtil", "MAnimCurveChange", "MFnKeyframeDelta", "MFnKeyframeDeltaMove",
    "MFnKeyframeDeltaAddRemove", "MFnKeyframeDeltaTangent", "MFnKeyframeDeltaBreakdown",
]
