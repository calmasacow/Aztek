# Python API 1.0: Agent 4, messages, callbacks, command and argument support, and the MPx classes.
#
# Original 1.0 code. The classes here are written from the C++ reference (docs/openmaya_work/reference/), the 1.0
# tests and the host ABI, not from the 2.0 Python classes. They are exec'd into the aztek.OpenAztek module after om1,
# so a name defined here replaces the old wrapper. The MPx classes are re-exported into aztek.OpenAztekMPx once that
# module has finished loading (the importer only lists om1_mpx as its source, and this module may not edit it).
#
# 1.0 hands results back through the arguments a caller passes: a pointer (MScriptUtil), an array to fill, a value to
# set. The helpers below do that for every class here.

import itertools as _itertools
import json as _json
import math as _math
import os as _os
import re as _re
import sys as _sys
import time as _time

import _aztek as _az


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


def _not_implemented(message):
    raise RuntimeError("(kNotImplemented): " + message)


def _cmds_module():
    return _sys.modules.get("aztek.cmds")


class _StoredCmds:
    """aztek.cmds in the API's stored units, centimetres and radians, the way the C++ kit calls it."""

    def __getattr__(self, name):
        fn = getattr(_cmds_module(), name)

        def call(*a, **k):
            was = _az.stored_units(True)
            try:
                return fn(*a, **k)
            finally:
                _az.stored_units(was)

        call.__name__ = name
        return call

    def __setattr__(self, name, value):
        setattr(_cmds_module(), name, value)

    def __delattr__(self, name):
        delattr(_cmds_module(), name)


_cmds = _StoredCmds()


def _put(ptr, *values):
    """Writes into a pointer argument; anything else (None, a plain value) is left alone."""
    v = getattr(ptr, "v", None)
    if isinstance(v, list) and hasattr(ptr, "cast"):
        while len(v) < len(values):
            v.append(0)
        for i, x in enumerate(values):
            v[i] = ptr.cast(x)


def _fill_value(out, value):
    """Writes `value` into an out argument: a pointer, a string, an array, a vector, a matrix, an angle or a time."""
    if out is None:
        return None
    if type(out).__name__ == "MSelectionList":
        out.add(str(value))
        return None
    v = getattr(out, "v", None)
    if isinstance(v, list) and hasattr(out, "cast"):
        if isinstance(value, (list, tuple)):
            _put(out, *value)
        else:
            _put(out, value)
        return None
    if hasattr(out, "setLength") and hasattr(out, "set"):
        values = list(value) if isinstance(value, (list, tuple)) else [value]
        out.setLength(len(values))
        for i, item in enumerate(values):
            out.set(item, i)
        return None
    set_method = getattr(out, "set", None)
    if callable(set_method):
        try:
            set_method(value)
            return None
        except Exception:
            pass
    if hasattr(out, "setElement") and hasattr(value, "__iter__"):
        numbers = [float(x) for x in value]
        for r in range(4):
            for c in range(4):
                out.setElement(r, c, numbers[r * 4 + c])
        return None
    if all(hasattr(out, axis) for axis in ("x", "y")):
        numbers = list(value)
        out.x, out.y = float(numbers[0]), float(numbers[1])
        if hasattr(out, "z"):
            out.z = float(numbers[2]) if len(numbers) > 2 else 0.0
        if hasattr(out, "w"):
            out.w = float(numbers[3]) if len(numbers) > 3 else 1.0
        return None
    if hasattr(out, "setValue"):
        out.setValue(value)
        return None
    if hasattr(out, "value"):
        out.value = value
        return None
    return None


def _status_out(status, code):
    """Tells an MStatus or a status pointer how a call ended."""
    if status is None:
        return code
    code = int(_status_code(code))
    if hasattr(status, "statusCode"):
        status._code = code
    else:
        _put(status, code)
    return code


def _status_code(status):
    return status.statusCode() if hasattr(status, "statusCode") else int(status)


def _nil_obj():
    return MObject.kNullObj if getattr(MObject, "kNullObj", None) is not None else MObject()


def _builtin_attr(name):
    """An attribute every node of a kind has, as the base classes hold them."""
    o = MObject()
    o._kind, o._attr, o._fn = "attr", name, MFn.kAttribute
    return o


# ---------------------------------------------------------------------------------------------------------------------
# MCallbackIdArray


class MCallbackIdArray(MIntArray):
    """The callback ids a 1.0 script collects: an int array whose elements are callback ids."""


# ---------------------------------------------------------------------------------------------------------------------
# MMessage and the message classes.
#
# A callback is a watch the host keeps; the host calls the `message` hook with the id and what happened, and the
# function is called the way the reference's Python 1.0 calls it: no message number, its out answers through a pointer
# and its values as 1.0 classes. The 2.0 hook is left in place for the 2.0 callbacks; this hook answers its own ids and
# hands the rest to it.

_callback_ids = _itertools.count(1 << 41)
_cb_regs = {}


def _cb_current():
    return _cb_regs.get(_cb_state["current"])


_cb_state = {"current": 0, "registering": False}


def _cb_node_id(obj):
    """The node id a message is registered against; a null object or None is no node."""
    if obj is None:
        return -1
    node = obj.node() if hasattr(obj, "node") and type(obj).__name__ == "MDagPath" else obj
    kind = getattr(node, "_kind", None)
    id = getattr(node, "_id", 0)
    if kind not in ("node", "world") or not id:
        return -1
    return int(id)


def _cb_object(id):
    if not isinstance(id, int) or id <= 0:
        return MObject()
    try:
        return _api_object(id)
    except Exception:
        return MObject()


def _api_object(id):
    o = MObject()
    o._kind, o._id = "node", int(id)
    return o


def _cb_path(id):
    if not isinstance(id, int) or id <= 0:
        return MDagPath()
    try:
        return MDagPath._of(id)
    except Exception:
        return MDagPath()


def _cb_plug(name):
    if not name:
        return MPlug()
    try:
        return MSelectionList().add(str(name)).getPlug(0)
    except Exception:
        return MPlug()


def _cb_time(seconds):
    return MTime(float(seconds), MTime.kSeconds)


def _cb_file(path):
    f = MFileObject()
    f.setRawFullName(path or "")
    return f


def _cb_string_array(values):
    return MStringArray(list(values or []))


def _cb_add(kind, function, client, watch=None, node=-1, local=False):
    if not callable(function):
        _fail("(kInvalidParameter): The callback is not callable")
    if local:
        id = next(_callback_ids)
    else:
        w = dict(watch or {})
        w.setdefault("msg", -1)
        w.setdefault("node", -1)
        id = _api("message.pywatch", **w)
    _cb_regs[id] = {"kind": kind, "fn": function, "client": client, "node": int(node), "host": not local}
    return id


def _cb_local(kind, function, client, node=-1):
    return _cb_add(kind, function, client, node=node, local=True)


def _cb_call(record, payload):
    """Calls one 1.0 callback with what the host sent."""
    kind, fn, client = record["kind"], record["fn"], record["client"]
    if kind in ("basic", "event"):
        return fn(client)
    if kind == "check":
        ptr = _Ptr([True], bool)
        fn(ptr, client)
        return {"retCode": bool(ptr.v[0]) if ptr.v else True}
    if kind in ("checkFile", "checkReference"):
        f = _cb_file(payload.get("file") or "")
        ptr = _Ptr([True], bool)
        if kind == "checkFile":
            fn(ptr, f, client)
        else:
            fn(ptr, _cb_object(payload.get("node")), f, client)
        out = {"retCode": bool(ptr.v[0]) if ptr.v else True}
        out["file"] = f.rawFullName()
        return out
    if kind == "strings":
        return fn(_cb_string_array(payload.get("strings") or []), client)
    if kind == "reference":
        return fn(_cb_object(payload.get("node")), _cb_file(payload.get("file") or ""), client)
    if kind == "twoStrings":
        s = payload.get("strings") or ["", ""]
        return fn(s[0], s[1], client)
    if kind == "time":
        return fn(_cb_time(payload.get("time", 0.0)), client)
    if kind == "node":
        return fn(_cb_object(payload.get("node")), client)
    if kind == "plugs":
        return fn(_cb_plug(payload.get("src")), _cb_plug(payload.get("dst")), bool(payload.get("made")), client)
    if kind == "connFail":
        return fn(_cb_plug(payload.get("src")), _cb_plug(payload.get("dst")), str(payload.get("srcName") or ""), str(payload.get("dstName") or ""), client)
    if kind == "parentChild":
        return fn(_cb_path(payload.get("child")), _cb_path(payload.get("parent")), client)
    if kind == "msgParentChild":
        return fn(payload.get("msg", -1), _cb_path(payload.get("child")), _cb_path(payload.get("parent")), client)
    if kind == "matrix":
        return fn(_cb_object(payload.get("node")), payload.get("flags", 0), client)
    if kind == "attr2":
        return fn(payload.get("msg", 0), _cb_plug(payload.get("plug")), _cb_plug(payload.get("other")), client)
    if kind == "attr1":
        return fn(payload.get("msg", 0), _cb_plug(payload.get("plug")), client)
    if kind == "nodePlug":
        return fn(_cb_object(payload.get("node")), _cb_plug(payload.get("plug")), client)
    if kind == "nodeString":
        return fn(_cb_object(payload.get("node")), payload.get("old", ""), client)
    if kind == "nodeUuid":
        return fn(_cb_object(payload.get("node")), MUuid(payload.get("uuid") or None) if payload.get("uuid") else MUuid(), client)
    if kind == "nodeModifier":
        mod = MDGModifier()
        fn(_cb_object(payload.get("node")), mod, client)
        mod.doIt()
        return None
    if kind == "modifier":
        mod = MDGModifier()
        fn(mod, client)
        mod.doIt()
        return None
    if kind == "uuidCheck":
        ptr = _Ptr([0], int)
        node = _cb_object(payload.get("node"))
        fn(payload.get("doAction", 0), node, MUuid(payload.get("uuid") or None) if payload.get("uuid") else MUuid(), ptr, client)
        return {"retCode": ptr.v[0] if ptr.v else 0}
    if kind == "keyable":
        ptr = _Ptr([True], bool)
        fn(_cb_plug(payload.get("plug")), client, payload.get("msg", 0), ptr)
        return {"retCode": bool(ptr.v[0]) if ptr.v else True}
    if kind == "animCurves":
        return fn(MObjectArray([_cb_object(n) for n in payload.get("nodes") or []]), client)
    if kind == "panel":
        return fn(payload.get("panel", ""), client)
    return None


def _cb_show_error(exc):
    text = "# Error: %s: %s #" % (type(exc).__name__, exc)
    try:
        _sys.stderr.write(text + "\n")
    except Exception:
        pass
    _az.write(text, 2)


def _cb_dispatch(self, id, payload):
    record = _cb_regs.get(id)
    if record is None:
        prev = _cb_state.get("previous")
        if prev is not None:
            return prev(self, id, payload)
        return ""
    was = _cb_state["current"]
    _cb_state["current"] = id
    try:
        out = _cb_call(record, _json.loads(payload or "{}"))
        return _json.dumps(out) if out is not None else ""
    except Exception as exc:
        _cb_show_error(exc)
        return ""
    finally:
        _cb_state["current"] = was
        try:
            _sys.stdout.flush()
        except Exception:
            pass


# The keyframe delta values the animation messages hand over are MObject data, and 1.0's MObject answers a delta's
# families from its kind table. The core module keeps that table in this same module namespace; its keyframe-delta
# entries are added here while the core owns them (recorded as a seam for Agent 1).
_FN_PARENTS_TABLE = globals().get("_FN_PARENTS")
if isinstance(_FN_PARENTS_TABLE, dict):
    for _delta in ("kKeyframeDeltaAddRemove", "kKeyframeDeltaMove", "kKeyframeDeltaTangent", "kKeyframeDeltaBreakdown"):
        _FN_PARENTS_TABLE.setdefault(_delta, ("kKeyframeDelta",))
    del _delta


def _install_message_hook():
    """Take the host's single message hook, keeping the 2.0 one for the ids this module does not know.

    The host holds one hooks object, made by the 2.0 module. Its class is what the host calls, so the message method
    is replaced on the class and the 2.0 function is kept for the ids this registry does not know.
    """
    api_module = _sys.modules.get("aztek.api.OpenAztek")
    if api_module is None:
        return
    hooks = getattr(api_module, "_Hooks", None)
    if hooks is None:
        return
    previous = getattr(hooks, "message", None)
    if previous is None or getattr(previous, "__name__", "") == "_cb_dispatch":
        return
    _cb_state["previous"] = previous
    _cb_state["remove_2"] = getattr(getattr(api_module, "MMessage", None), "removeCallback", None)
    hooks.message = _cb_dispatch


class MMessage:
    kDefaultAction = 0
    kDoNotDoAction = 1
    kDoAction = 2

    @staticmethod
    def className():
        return "MMessage"

    @staticmethod
    def removeCallback(id):
        id = int(id)
        record = _cb_regs.pop(id, None)
        if record is None:
            _cb_state.get("remove_2")(id) if _cb_state.get("remove_2") else _fail("No such callback")
            return None
        if record.get("host"):
            try:
                _api("message.unwatch", callback=id)
            except Exception:
                pass
        jobs = record.get("jobs")
        for job in (jobs if isinstance(jobs, (list, tuple)) else ([jobs] if jobs is not None else [])):
            try:
                _cmds.scriptJob(kill=int(job), force=True)
            except Exception:
                pass
        record["fn"] = None
        return None

    @staticmethod
    def removeCallbacks(ids):
        for id in list(ids):
            MMessage.removeCallback(id)
        return None

    @staticmethod
    def currentCallbackId():
        return _cb_state["current"]

    @staticmethod
    def nodeCallbacks(node):
        n = _cb_node_id(node)
        mine = [i for i, r in _cb_regs.items() if r.get("node", -1) == n and n >= 0]
        try:
            hosted = [i for i in _api("message.nodeCallbacks", id=n) if i in _cb_regs]
        except Exception:
            hosted = []
        for i in hosted:
            if i not in mine:
                mine.append(i)
        return MCallbackIdArray(sorted(mine))

    @staticmethod
    def registeringCallableScript():
        return _cb_state["registering"]

    @staticmethod
    def setRegisteringCallableScript():
        _cb_state["registering"] = True
        return None

    @staticmethod
    def stopRegisteringCallableScript():
        _cb_state["registering"] = False
        return None


class MModelMessage(MMessage):
    """The model messages: the active selection list, duplicates, and a node entering or leaving the model."""

    kActiveListModified = 0

    @staticmethod
    def className():
        return "MModelMessage"

    @staticmethod
    def addCallback(message, function, clientData=None):
        if int(message) != MModelMessage.kActiveListModified:
            _fail("(kInvalidParameter): no such model message")
        if not callable(function):
            _fail("(kInvalidParameter): The callback is not callable")
        id = next(_callback_ids)
        record = {"kind": "modelMessage", "fn": function, "client": clientData, "node": -1, "host": False, "jobs": None}

        def fire():
            if record["fn"] is None:
                return
            was = _cb_state["current"]
            _cb_state["current"] = id
            try:
                function(clientData)
            except Exception as exc:
                _cb_show_error(exc)
            finally:
                _cb_state["current"] = was

        record["jobs"] = _cmds.scriptJob(event=["SelectionChanged", fire])
        _cb_regs[id] = record
        return id

    @staticmethod
    def addBeforeDuplicateCallback(function, clientData=None):
        return _cb_add("basic", function, clientData, {"kind": "beforeDuplicate"})

    @staticmethod
    def addAfterDuplicateCallback(function, clientData=None):
        return _cb_add("basic", function, clientData, {"kind": "afterDuplicate"})

    @staticmethod
    def _node_watch(kind, dagNode, function, clientData):
        target = _cb_node_id(dagNode)
        if target < 0:
            _fail("(kInvalidParameter): The node does not exist")

        def filtered(node, client):
            if getattr(node, "_id", None) == target:
                function(node, client)

        return _cb_add("node", filtered, clientData, {"kind": kind}, target)

    @staticmethod
    def addNodeAddedToModelCallback(dagNode, function, clientData=None):
        return MModelMessage._node_watch("nodeAdded", dagNode, function, clientData)

    @staticmethod
    def addNodeRemovedFromModelCallback(dagNode, function, clientData=None):
        return MModelMessage._node_watch("nodeRemoved", dagNode, function, clientData)



class MSceneMessage(MMessage):
    kSceneUpdate = 0
    kBeforeNew = 1
    kAfterNew = 2
    kBeforeImport = 3
    kAfterImport = 4
    kBeforeOpen = 5
    kAfterOpen = 6
    kBeforeFileRead = 7
    kAfterFileRead = 8
    kAfterSceneReadAndRecordEdits = 9
    kBeforeExport = 10
    kAfterExport = 11
    kBeforeSave = 12
    kAfterSave = 13
    kBeforeReference = 14
    kAfterReference = 15
    kBeforeRemoveReference = 16
    kAfterRemoveReference = 17
    kBeforeImportReference = 18
    kAfterImportReference = 19
    kBeforeExportReference = 20
    kAfterExportReference = 21
    kBeforeUnloadReference = 22
    kAfterUnloadReference = 23
    kBeforeSoftwareRender = 24
    kAfterSoftwareRender = 25
    kBeforeSoftwareFrameRender = 26
    kAfterSoftwareFrameRender = 27
    kSoftwareRenderInterrupted = 28
    kMayaInitialized = 29
    kMayaExiting = 30
    kBeforeNewCheck = 31
    kBeforeOpenCheck = 32
    kBeforeSaveCheck = 33
    kBeforeImportCheck = 34
    kBeforeExportCheck = 35
    kBeforeLoadReference = 36
    kAfterLoadReference = 37
    kBeforeLoadReferenceCheck = 38
    kBeforeReferenceCheck = 39
    kBeforeCreateReferenceCheck = kBeforeReferenceCheck
    kBeforePluginLoad = 40
    kAfterPluginLoad = 41
    kBeforePluginUnload = 42
    kAfterPluginUnload = 43
    kBeforeCreateReference = 44
    kAfterCreateReference = 45
    kExportStarted = 46
    kBeforeLoadReferenceAndRecordEdits = 47
    kAfterLoadReferenceAndRecordEdits = 48
    kBeforeCreateReferenceAndRecordEdits = 49
    kAfterCreateReferenceAndRecordEdits = 50
    kLast = 51

    @staticmethod
    def className():
        return "MSceneMessage"

    @staticmethod
    def _add(kind, msg, function, client):
        return _cb_add(kind, function, client, {"kind": "scene", "msg": int(msg)})

    @staticmethod
    def addCallback(msg, function, clientData=None):
        return MSceneMessage._add("basic", msg, function, clientData)

    @staticmethod
    def addCheckCallback(msg, function, clientData=None):
        return MSceneMessage._add("check", msg, function, clientData)

    @staticmethod
    def addCheckFileCallback(msg, function, clientData=None):
        return MSceneMessage._add("checkFile", msg, function, clientData)

    @staticmethod
    def addStringArrayCallback(msg, function, clientData=None):
        return MSceneMessage._add("strings", msg, function, clientData)

    @staticmethod
    def addReferenceCallback(msg, function, clientData=None):
        return MSceneMessage._add("reference", msg, function, clientData)

    @staticmethod
    def addCheckReferenceCallback(msg, function, clientData=None):
        return MSceneMessage._add("checkReference", msg, function, clientData)

    @staticmethod
    def addConnectionFailedCallback(function, clientData=None):
        return _cb_add("connFail", function, clientData, {"kind": "connectionFailed"})

    @staticmethod
    def addNamespaceRenamedCallback(function, clientData=None):
        return _cb_add("twoStrings", function, clientData, {"kind": "namespaceRenamed"})



class MConditionMessage(MMessage):
    @staticmethod
    def className():
        return "MConditionMessage"

    @staticmethod
    def addConditionCallback(condition, function, clientData=None):
        name = str(condition)
        if name not in MConditionMessage.getConditionNames():
            _fail("(kInvalidParameter): no condition named %s" % name)
        if not callable(function):
            _fail("(kInvalidParameter): The callback is not callable")

        def jobs(fire):
            return [
                _cmds.scriptJob(conditionTrue=[name, lambda: fire(True)]),
                _cmds.scriptJob(conditionFalse=[name, lambda: fire(False)]),
            ]

        id = next(_callback_ids)
        record = {"kind": "condition", "fn": function, "client": clientData, "node": -1, "host": False, "jobs": None}

        def fire(state):
            if record["fn"] is None:
                return
            was = _cb_state["current"]
            _cb_state["current"] = id
            try:
                function(state, clientData)
            except Exception as exc:
                _cb_show_error(exc)
            finally:
                _cb_state["current"] = was

        record["jobs"] = jobs(fire)
        # Removed with its script jobs, not the host's watch table.
        _cb_regs[id] = record
        return id

    @staticmethod
    def getConditionNames(names=None):
        values = list(_cmds.scriptJob(listConditions=True) or [])
        if names is None:
            return values
        names[:] = values
        return None

    @staticmethod
    def getConditionState(name):
        return bool(_cmds.isTrue(str(name)))



class MDGMessage(MMessage):
    @staticmethod
    def addTimeChangeCallback(function, clientData=None):
        return _cb_add("time", function, clientData, {"kind": "time", "msg": 0})

    @staticmethod
    def addDelayedTimeChangeCallback(function, clientData=None):
        return _cb_add("time", function, clientData, {"kind": "time", "msg": 1})

    @staticmethod
    def addDelayedTimeChangeRunupCallback(function, clientData=None):
        return _cb_add("time", function, clientData, {"kind": "time", "msg": 2})

    @staticmethod
    def addForceUpdateCallback(function, clientData=None):
        return _cb_add("time", function, clientData, {"kind": "time", "msg": 3})

    @staticmethod
    def addNodeAddedCallback(function, nodeType="dependNode", clientData=None):
        return _cb_add("node", function, clientData, {"kind": "nodeAdded", "type": str(nodeType)})

    @staticmethod
    def addNodeRemovedCallback(function, nodeType="dependNode", clientData=None):
        return _cb_add("node", function, clientData, {"kind": "nodeRemoved", "type": str(nodeType)})

    @staticmethod
    def addConnectionCallback(function, clientData=None):
        return _cb_add("plugs", function, clientData, {"kind": "connection"})

    @staticmethod
    def addPreConnectionCallback(function, clientData=None):
        return _cb_add("plugs", function, clientData, {"kind": "preConnection"})

    @staticmethod
    def addNodeChangeUuidCheckCallback(function, clientData=None):
        return _cb_add("uuidCheck", function, clientData, {"kind": "uuidCheck"})



class MDagMessage(MMessage):
    kInvalidMsg = -1
    kParentAdded = 0
    kParentRemoved = 1
    kChildAdded = 2
    kChildRemoved = 3
    kChildReordered = 4
    kInstanceAdded = 5
    kInstanceRemoved = 6
    kLast = 7

    @staticmethod
    def className():
        return "MDagMessage"

    kScaleX = 1 << 0
    kScaleY = 1 << 1
    kScaleZ = 1 << 2
    kShearXY = 1 << 3
    kShearXZ = 1 << 4
    kShearYZ = 1 << 5
    kRotateX = 1 << 6
    kRotateY = 1 << 7
    kRotateZ = 1 << 8
    kTranslateX = 1 << 9
    kTranslateY = 1 << 10
    kTranslateZ = 1 << 11
    kScalePivotX = 1 << 12
    kScalePivotY = 1 << 13
    kScalePivotZ = 1 << 14
    kRotatePivotX = 1 << 15
    kRotatePivotY = 1 << 16
    kRotatePivotZ = 1 << 17
    kScaleTransX = 1 << 18
    kScaleTransY = 1 << 19
    kScaleTransZ = 1 << 20
    kRotateTransX = 1 << 21
    kRotateTransY = 1 << 22
    kRotateTransZ = 1 << 23
    kRotateOrientX = 1 << 24
    kRotateOrientY = 1 << 25
    kRotateOrientZ = 1 << 26
    kRotateOrder = 1 << 27
    kAll = (1 << 28) - 1
    kScale = kScaleX | kScaleY | kScaleZ
    kShear = kShearXY | kShearXZ | kShearYZ
    kRotation = kRotateX | kRotateY | kRotateZ
    kTranslation = kTranslateX | kTranslateY | kTranslateZ
    kScalePivot = kScalePivotX | kScalePivotY | kScalePivotZ
    kRotatePivot = kRotatePivotX | kRotatePivotY | kRotatePivotZ
    kScalePivotTrans = kScaleTransX | kScaleTransY | kScaleTransZ
    kRotatePivotTrans = kRotateTransX | kRotateTransY | kRotateTransZ
    kRotateOrient = kRotateOrientX | kRotateOrientY | kRotateOrientZ

    @staticmethod
    def _add(msg, node, kind, function, client):
        n = _cb_node_id(node) if node is not None else -1
        return _cb_add(kind, function, client, {"kind": "dag", "msg": int(msg), "node": n}, n)

    @staticmethod
    def addParentAddedCallback(function, clientData=None):
        return MDagMessage._add(0, None, "parentChild", function, clientData)

    @staticmethod
    def addParentAddedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(0, node, "parentChild", function, clientData)

    @staticmethod
    def addParentRemovedCallback(function, clientData=None):
        return MDagMessage._add(1, None, "parentChild", function, clientData)

    @staticmethod
    def addParentRemovedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(1, node, "parentChild", function, clientData)

    @staticmethod
    def addChildAddedCallback(function, clientData=None):
        return MDagMessage._add(2, None, "parentChild", function, clientData)

    @staticmethod
    def addChildAddedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(2, node, "parentChild", function, clientData)

    @staticmethod
    def addChildRemovedCallback(function, clientData=None):
        return MDagMessage._add(3, None, "parentChild", function, clientData)

    @staticmethod
    def addChildRemovedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(3, node, "parentChild", function, clientData)

    @staticmethod
    def addChildReorderedCallback(function, clientData=None):
        return MDagMessage._add(4, None, "parentChild", function, clientData)

    @staticmethod
    def addChildReorderedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(4, node, "parentChild", function, clientData)

    @staticmethod
    def addInstanceAddedCallback(function, clientData=None):
        return MDagMessage._add(5, None, "parentChild", function, clientData)

    @staticmethod
    def addInstanceAddedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(5, node, "parentChild", function, clientData)

    @staticmethod
    def addInstanceRemovedCallback(function, clientData=None):
        return MDagMessage._add(6, None, "parentChild", function, clientData)

    @staticmethod
    def addInstanceRemovedDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(6, node, "parentChild", function, clientData)

    @staticmethod
    def addDagCallback(msgType, function, clientData=None):
        return MDagMessage._add(int(msgType), None, "msgParentChild", function, clientData)

    @staticmethod
    def addDagDagPathCallback(node, msgType, function, clientData=None):
        return MDagMessage._add(int(msgType), node, "msgParentChild", function, clientData)

    @staticmethod
    def addAllDagChangesCallback(function, clientData=None):
        return MDagMessage._add(-1, None, "msgParentChild", function, clientData)

    @staticmethod
    def addAllDagChangesDagPathCallback(node, function, clientData=None):
        return MDagMessage._add(-1, node, "msgParentChild", function, clientData)

    @staticmethod
    def addMatrixModifiedCallback(node, function, clientData=None):
        n = _cb_node_id(node)
        return _cb_add("matrix", function, clientData, {"kind": "matrix", "node": n}, n)

    @staticmethod
    def addWorldMatrixModifiedCallback(node, function, clientData=None):
        n = _cb_node_id(node)
        return _cb_add("matrix", function, clientData, {"kind": "worldMatrix", "node": n}, n)



class MEventMessage(MMessage):
    @staticmethod
    def className():
        return "MEventMessage"

    @staticmethod
    def addEventCallback(eventName, function, clientData=None):
        if not callable(function):
            _fail("(kInvalidParameter): The callback is not callable")
        id = next(_callback_ids)
        record = {"kind": "event", "fn": function, "client": clientData, "node": -1, "host": False, "jobs": None}

        def fire():
            if record["fn"] is None:
                return
            was = _cb_state["current"]
            _cb_state["current"] = id
            try:
                function(clientData)
            finally:
                _cb_state["current"] = was

        record["jobs"] = _cmds.scriptJob(event=[str(eventName), fire])
        _cb_regs[id] = record
        return id

    @staticmethod
    def getEventNames():
        return list(_cmds.scriptJob(listEvents=True) or [])



class MNodeMessage(MMessage):
    kConnectionMade = 0x01
    kConnectionBroken = 0x02
    kAttributeEval = 0x04
    kAttributeSet = 0x08
    kAttributeLocked = 0x10
    kAttributeUnlocked = 0x20
    kAttributeAdded = 0x40
    kAttributeRemoved = 0x80
    kAttributeRenamed = 0x100
    kAttributeKeyable = 0x200
    kAttributeUnkeyable = 0x400
    kIncomingDirection = 0x800
    kAttributeArrayAdded = 0x1000
    kAttributeArrayRemoved = 0x2000
    kOtherPlugSet = 0x4000
    kLast = 0x8000

    kKeyChangeInvalid = 0
    kMakeKeyable = 1
    kMakeUnkeyable = 2
    kKeyChangeLast = 3

    @staticmethod
    def className():
        return "MNodeMessage"

    @staticmethod
    def _add(what, kind, node, function, client):
        n = _cb_node_id(node)
        return _cb_add(kind, function, client, {"kind": what, "node": n}, n)

    @staticmethod
    def addAttributeChangedCallback(node, function, clientData=None):
        return MNodeMessage._add("attributeChanged", "attr2", node, function, clientData)

    @staticmethod
    def addAttributeAddedOrRemovedCallback(node, function, clientData=None):
        return MNodeMessage._add("attributeAddedOrRemoved", "attr1", node, function, clientData)

    @staticmethod
    def addNodeDirtyCallback(node, function, clientData=None):
        return MNodeMessage._add("dirty", "node", node, function, clientData)

    @staticmethod
    def addNodeDirtyPlugCallback(node, function, clientData=None):
        return MNodeMessage._add("dirtyPlug", "nodePlug", node, function, clientData)

    @staticmethod
    def addNameChangedCallback(node, function, clientData=None):
        return MNodeMessage._add("nameChanged", "nodeString", node, function, clientData)

    @staticmethod
    def addUuidChangedCallback(node, function, clientData=None):
        return MNodeMessage._add("uuidChanged", "nodeUuid", node, function, clientData)

    @staticmethod
    def addNodeAboutToDeleteCallback(node, function, clientData=None):
        return MNodeMessage._add("aboutToDelete", "nodeModifier", node, function, clientData)

    @staticmethod
    def addNodePreRemovalCallback(node, function, clientData=None):
        return MNodeMessage._add("preRemoval", "node", node, function, clientData)

    @staticmethod
    def addNodeDestroyedCallback(node, function, clientData=None):
        return MNodeMessage._add("destroyed", "basic", node, function, clientData)

    @staticmethod
    def addKeyableChangeOverride(plug, function, clientData=None):
        node = plug.node() if hasattr(plug, "node") else None
        n = _cb_node_id(node)
        return _cb_add("keyable", function, clientData, {"kind": "keyableOverride", "node": n}, n)



class MObjectSetMessage(MMessage):
    @staticmethod
    def addSetMembersModifiedCallback(node, function, clientData=None):
        n = _cb_node_id(node)
        return _cb_local("setMembersModified", function, clientData, n)

    @staticmethod
    def className():
        return "MObjectSetMessage"


class MPaintMessage(MMessage):
    @staticmethod
    def addVertexColorCallback(function, clientData=None):
        return _cb_local("vertexColor", function, clientData)

    @staticmethod
    def className():
        return "MPaintMessage"


class MPolyMessage(MMessage):
    kVertexIndex = 0
    kEdgeIndex = 1
    kFaceIndex = 2
    kLastErrorIndex = 3
    kUVSetAdded = 0
    kUVSetDeleted = 1
    kCurrentUVSetChanged = 2
    kColorSetAdded = 0
    kColorSetDeleted = 1
    kCurrentColorSetChanged = 2

    @staticmethod
    def _node(node):
        n = _cb_node_id(node)
        if n < 0:
            _fail("(kInvalidParameter): Object does not exist")
        return n

    @staticmethod
    def addPolyComponentIdChangedCallback(node, wantIdModifications, count, function, clientData=None):
        MPolyMessage._node(node)
        return _cb_local("polyComponentIdChanged", function, clientData)

    @staticmethod
    def addPolyTopologyChangedCallback(node, function, clientData=None):
        MPolyMessage._node(node)
        return _cb_local("polyTopologyChanged", function, clientData)

    @staticmethod
    def addUVSetChangedCallback(node, function, clientData=None):
        MPolyMessage._node(node)
        return _cb_local("polyUVSetChanged", function, clientData)

    @staticmethod
    def addColorSetChangedCallback(node, function, clientData=None):
        MPolyMessage._node(node)
        return _cb_local("polyColorSetChanged", function, clientData)

    @staticmethod
    def deletedId():
        return 0

    @staticmethod
    def className():
        return "MPolyMessage"


class MCameraMessage(MMessage):
    @staticmethod
    def _node(node):
        n = _cb_node_id(node)
        if n < 0:
            _fail("(kInvalidParameter): Object does not exist")
        return n

    @staticmethod
    def addBeginManipulationCallback(node, function, clientData=None):
        MCameraMessage._node(node)
        return _cb_local("cameraBeginManipulation", function, clientData)

    @staticmethod
    def addEndManipulationCallback(node, function, clientData=None):
        MCameraMessage._node(node)
        return _cb_local("cameraEndManipulation", function, clientData)

    @staticmethod
    def className():
        return "MCameraMessage"


class MTimerMessage(MMessage):
    _sleep = [None]

    @staticmethod
    def addTimerCallback(period, function, clientData=None):
        if not callable(function):
            _fail("(kInvalidParameter): The callback is not callable")
        seconds = float(period)
        if seconds < 0:
            _fail("(kInvalidParameter): The period cannot be negative")
        id = next(_callback_ids)
        start = _time.monotonic()
        state = {"last": start}
        record = {"kind": "timer", "fn": function, "client": clientData, "node": -1, "host": False, "jobs": None}

        def fire():
            if record["fn"] is None:
                return
            now = _time.monotonic()
            since = now - state["last"]
            if since < seconds:
                return
            state["last"] = now
            was = _cb_state["current"]
            _cb_state["current"] = id
            try:
                function(now - start, since, clientData)
            finally:
                _cb_state["current"] = was

        record["jobs"] = _cmds.scriptJob(event=["idle", fire])
        _cb_regs[id] = record
        return id

    @staticmethod
    def setSleepCallback(sleepFunc):
        if sleepFunc is not None and not callable(sleepFunc):
            _fail("(kInvalidParameter): The sleep callback is not callable")
        MTimerMessage._sleep[0] = sleepFunc
        return None

    @staticmethod
    def sleepCallback():
        return MTimerMessage._sleep[0]

    @staticmethod
    def className():
        return "MTimerMessage"


class MLockMessage(MMessage):
    kInvalidPlug = 0
    kPlugLockAttr = 1
    kPlugUnlockAttr = 2
    kPlugAttrValChange = 3
    kPlugRemoveAttr = 4
    kPlugRenameAttr = 5
    kPlugConnect = 6
    kPlugDisconnect = 7
    kLastPlug = 8

    kInvalidDAG = 0
    kGroup = 1
    kUnGroup = 2
    kReparent = 3
    kChildReorder = 4
    kCreateNodeInstance = 5
    kCreateChildInstance = 6
    kCreateParentInstance = 7
    kLastDAG = 8

    kInvalid = 0
    kRename = 1
    kDelete = 2
    kLockNode = 3
    kUnlockNode = 4
    kAddAttr = 5
    kRemoveAttr = 6
    kRenameAttr = 7
    kUnlockAttr = 8
    kLockAttr = 9
    kLast = 10

    @staticmethod
    def setNodeLockQueryCallback(node, function, clientData=None):
        n = _cb_node_id(node)
        if n < 0:
            _fail("(kInvalidParameter): The node is not valid")
        return _cb_local("nodeLockQuery", function, clientData, n)

    @staticmethod
    def setNodeLockDAGQueryCallback(path, function, clientData=None):
        if not getattr(path, "isValid", lambda: False)():
            _fail("(kInvalidParameter): The DAG path is not valid")
        return _cb_local("dagLockQuery", function, clientData, _cb_node_id(path))

    @staticmethod
    def setPlugLockQueryCallback(plugOrNode, function, clientData=None):
        if type(plugOrNode).__name__ == "MPlug":
            if plugOrNode.isNull():
                _fail("(kInvalidParameter): The plug is null")
            n = _cb_node_id(plugOrNode.node())
        else:
            n = _cb_node_id(plugOrNode)
        if n < 0:
            _fail("(kInvalidParameter): The node is not valid")
        return _cb_local("plugLockQuery", function, clientData, n)

    @staticmethod
    def className():
        return "MLockMessage"


class MContainerMessage(MMessage):
    @staticmethod
    def addPublishAttrCallback(function, clientData=None):
        return _cb_local("containerPublish", function, clientData)

    @staticmethod
    def addBoundAttrCallback(function, clientData=None):
        return _cb_local("containerBound", function, clientData)

    @staticmethod
    def className():
        return "MContainerMessage"


class MCommandMessage(MMessage):
    kHistory = 0
    kDisplay = 1
    kInfo = 2
    kWarning = 3
    kError = 4
    kResult = 5
    kStackTrace = 6
    kMELProc = 0
    kMELCommand = 1

    @staticmethod
    def addCommandCallback(function, clientData=None):
        return _cb_local("command", function, clientData)

    @staticmethod
    def addCommandOutputCallback(function, clientData=None):
        return _cb_local("commandOutput", function, clientData)

    @staticmethod
    def addCommandOutputFilterCallback(function, clientData=None):
        return _cb_local("commandOutputFilter", function, clientData)

    @staticmethod
    def addProcCallback(function, clientData=None):
        return _cb_local("commandProc", function, clientData)

    @staticmethod
    def className():
        return "MCommandMessage"


class MCameraSetMessage(MMessage):
    @staticmethod
    def addCameraLayerCallback(function, clientData=None):
        return _cb_local("cameraLayer", function, clientData)

    @staticmethod
    def addCameraChangedCallback(function, clientData=None):
        return _cb_local("cameraChanged", function, clientData)

    @staticmethod
    def className():
        return "MCameraSetMessage"


class MUserEventMessage(MMessage):
    """User events a script registers, posts and watches; the host's script jobs carry the posting."""

    _events = {}

    @staticmethod
    def registerUserEvent(event):
        name = str(event)
        if name in MUserEventMessage._events:
            _fail("(kInvalidParameter): The user event is already registered: %s" % name)
        MUserEventMessage._events[name] = []
        return MStatus()

    @staticmethod
    def isUserEvent(event):
        return str(event) in MUserEventMessage._events

    @staticmethod
    def deregisterUserEvent(event):
        name = str(event)
        if name not in MUserEventMessage._events:
            _fail("(kInvalidParameter): No such user event: %s" % name)
        MUserEventMessage._events.pop(name, None)
        return MStatus()

    @staticmethod
    def addUserEventCallback(event, function, clientData=None):
        name = str(event)
        if name not in MUserEventMessage._events:
            _fail("(kInvalidParameter): No such user event: %s" % name)
        if not callable(function):
            _fail("(kInvalidParameter): The callback is not callable")
        id = next(_callback_ids)
        record = {"kind": "basic", "fn": function, "client": clientData, "node": -1, "host": False, "jobs": None}

        def fire():
            if record["fn"] is None:
                return
            was = _cb_state["current"]
            _cb_state["current"] = id
            try:
                function(clientData)
            finally:
                _cb_state["current"] = was

        # The host has no user-event queue: posting calls these records directly, so no script job is kept.
        record["jobs"] = None
        _cb_regs[id] = record
        MUserEventMessage._events[name].append(id)
        return id

    @staticmethod
    def postUserEvent(event, clientData=None):
        name = str(event)
        if name not in MUserEventMessage._events:
            _fail("(kInvalidParameter): No such user event: %s" % name)
        # The host has no user-event queue: posting calls the event's watchers now, as the reference's next idle would.
        for id in list(MUserEventMessage._events.get(name, [])):
            record = _cb_regs.get(id)
            if record and record.get("fn"):
                was = _cb_state["current"]
                _cb_state["current"] = id
                try:
                    record["fn"](record["client"])
                finally:
                    _cb_state["current"] = was
        return MStatus()

    @staticmethod
    def className():
        return "MUserEventMessage"


# ---------------------------------------------------------------------------------------------------------------------
# MCommandResult


class MCommandResult:
    kInvalid = 0
    kInt = 1
    kInt64 = 2
    kIntArray = 3
    kInt64Array = 4
    kDouble = 5
    kDoubleArray = 6
    kString = 7
    kStringArray = 8
    kVector = 9
    kVectorArray = 10
    kMatrix = 11
    kMatrixArray = 12

    @staticmethod
    def className():
        return "MCommandResult"

    def __init__(self):
        self._v = None

    def resultType(self):
        v = self._v
        if v is None:
            return self.kInvalid
        if isinstance(v, bool) or isinstance(v, int):
            return self.kInt
        if isinstance(v, float):
            return self.kDouble
        if isinstance(v, str):
            return self.kString
        if isinstance(v, MVector):
            return self.kVector
        if isinstance(v, MMatrix):
            return self.kMatrix
        if isinstance(v, (list, tuple)):
            if all(isinstance(x, str) for x in v):
                return self.kStringArray
            if all(isinstance(x, int) and not isinstance(x, bool) for x in v):
                return self.kIntArray
            if all(isinstance(x, float) for x in v):
                return self.kDoubleArray
            if all(isinstance(x, MVector) for x in v):
                return self.kVectorArray
            if all(isinstance(x, MMatrix) for x in v):
                return self.kMatrixArray
            return self.kDoubleArray
        return self.kInvalid

    def stringResult(self):
        v = self._v
        return MString(v if isinstance(v, str) else str(v))

    def getResult(self, out):
        v = self._v
        t = self.resultType()
        name = type(out).__name__
        if name in ("MVector", "MFloatVector") and t == self.kVector:
            out.x, out.y, out.z = (float(x) for x in (v.x, v.y, v.z))
            return None
        if name in ("MVectorArray", "MFloatVectorArray") and t == self.kVectorArray:
            out.setLength(len(v))
            for i, item in enumerate(v):
                out.set(item, i)
            return None
        if name == "MMatrix" and t == self.kMatrix:
            for r in range(4):
                for c in range(4):
                    out.setElement(r, c, v[r] if isinstance(v, (list, tuple)) else v.getElement(r, c))
            return None
        if name == "MDoubleArray" and t == self.kDoubleArray:
            out.setLength(len(v))
            for i, item in enumerate(v):
                out.set(float(item), i)
            return None
        if name in ("MIntArray", "MUintArray", "MInt64Array") and t in (self.kIntArray, self.kInt64Array):
            out.setLength(len(v))
            for i, item in enumerate(v):
                out.set(int(item), i)
            return None
        if name == "MStringArray" and t == self.kStringArray:
            out.setLength(len(v))
            for i, item in enumerate(v):
                out.set(str(item), i)
            return None
        if name == "MString" and t == self.kString:
            out.set(str(v))
            return None
        slot = getattr(out, "v", None)
        if isinstance(slot, list) and hasattr(out, "cast"):
            if t in (self.kInt, self.kInt64, self.kDouble, self.kString):
                _put(out, v)
                return None
        if isinstance(out, list):
            out[:] = v if isinstance(v, list) else [v]
            return None
        _fail("(kFailure): The result cannot be written into that argument")


class MPluginCallableInfo:
    """A record of a plug-in callable. The reference documents no public member; the host has no callable registry."""

    pass


# ---------------------------------------------------------------------------------------------------------------------
# MProfiler


class MProfiler:
    """The runtime profiler's categories and events: a recording the script reads back and can save and load."""

    kColorA_L1 = 0
    kColorA_L2 = 1
    kColorA_L3 = 2
    kColorB_L1 = 3
    kColorB_L2 = 4
    kColorB_L3 = 5
    kColorC_L1 = 6
    kColorC_L2 = 7
    kColorC_L3 = 8
    kColorD_L1 = 9
    kColorD_L2 = 10
    kColorD_L3 = 11
    kColorE_L1 = 12
    kColorE_L2 = 13
    kColorE_L3 = 14
    kColorG_L1 = 15
    kColorG_L2 = 16
    kColorG_L3 = 17
    kColorCount = 18

    _state = {
        "buffer": 10,
        "categories": [],
        "recording": False,
        "events": [],
        "from_file": False,
        "start": 0.0,
    }

    @staticmethod
    def className():
        return "MProfiler"

    @staticmethod
    def getNumberOfCPUs():
        return max(1, _os.cpu_count() or 1)

    @staticmethod
    def getBufferSize():
        return MProfiler._state["buffer"]

    @staticmethod
    def setBufferSize(sizeInMegaytes):
        size = int(sizeInMegaytes)
        if size <= 0:
            return MStatus(MStatus.kInvalidParameter)
        MProfiler._state["buffer"] = size
        return MStatus()

    @staticmethod
    def addCategory(categoryName, categoryInfo=""):
        name = str(categoryName)
        for c in MProfiler._state["categories"]:
            if c["name"] == name:
                return c["id"]
        id = len(MProfiler._state["categories"])
        MProfiler._state["categories"].append({"id": id, "name": name, "info": str(categoryInfo), "recording": True})
        return id

    @staticmethod
    def removeCategory(categoryName):
        name = str(categoryName)
        categories = MProfiler._state["categories"]
        for i, c in enumerate(categories):
            if c["name"] == name:
                categories.pop(i)
                return i
        return -1

    @staticmethod
    def getAllCategories(categoryNames=None, categoryInfo=None):
        names = MStringArray([c["name"] for c in MProfiler._state["categories"]])
        info = MStringArray([c["info"] for c in MProfiler._state["categories"]])
        if categoryNames is not None:
            categoryNames.setLength(len(names))
            for i, v in enumerate(names):
                categoryNames.set(v, i)
        if categoryInfo is not None:
            categoryInfo.setLength(len(info))
            for i, v in enumerate(info):
                categoryInfo.set(v, i)
        return None

    @staticmethod
    def getCategoryIndex(categoryName):
        name = str(categoryName)
        for c in MProfiler._state["categories"]:
            if c["name"] == name:
                return c["id"]
        return -1

    @staticmethod
    def _category(index):
        for c in MProfiler._state["categories"]:
            if c["id"] == int(index):
                return c
        return None

    @staticmethod
    def getCategoryName(categoryId):
        c = MProfiler._category(categoryId)
        return c["name"] if c else ""

    @staticmethod
    def getCategoryInfo(categoryId):
        c = MProfiler._category(categoryId)
        return c["info"] if c else ""

    @staticmethod
    def categoryRecording(categoryName):
        if isinstance(categoryName, int):
            c = MProfiler._category(categoryName)
            return bool(c and c["recording"])
        c = MProfiler._category(MProfiler.getCategoryIndex(categoryName))
        return bool(c and c["recording"])

    @staticmethod
    def setCategoryRecording(categoryName, active):
        c = MProfiler._category(categoryName if isinstance(categoryName, int) else MProfiler.getCategoryIndex(categoryName))
        if c is not None:
            c["recording"] = bool(active)
        return None

    @staticmethod
    def recordingActive():
        return MProfiler._state["recording"]

    @staticmethod
    def setRecordingActive(val):
        MProfiler._state["recording"] = bool(val)
        if val and not MProfiler._state["start"]:
            MProfiler._state["start"] = _time.monotonic()
        return None

    @staticmethod
    def _event(index):
        events = MProfiler._state["events"]
        i = int(index)
        return events[i] if 0 <= i < len(events) else None

    @staticmethod
    def signalEvent(categoryId, colorIndex, eventName, description=None):
        now = _time.monotonic()
        MProfiler._state["events"].append({
            "signal": True, "category": int(categoryId), "color": int(colorIndex),
            "name": str(eventName), "description": str(description or ""), "time": now,
            "duration": 0, "thread_duration": 0, "thread": 1, "cpu": 0, "end": now,
        })
        return None

    @staticmethod
    def eventBegin(categoryId, colorIndex, eventName, description=None):
        now = _time.monotonic()
        events = MProfiler._state["events"]
        events.append({
            "signal": False, "category": int(categoryId), "color": int(colorIndex),
            "name": str(eventName), "description": str(description or ""), "time": now,
            "duration": 0, "thread_duration": 0, "thread": 1, "cpu": 0, "end": None,
        })
        return len(events) - 1

    @staticmethod
    def eventEnd(eventId):
        e = MProfiler._event(eventId)
        if e is not None and e.get("end") is None:
            now = _time.monotonic()
            e["end"] = now
            e["duration"] = int(round((now - e["time"]) * 1_000_000))
            e["thread_duration"] = e["duration"]
        return None

    @staticmethod
    def getEventCount():
        return len(MProfiler._state["events"])

    @staticmethod
    def getEventTime(eventIndex):
        e = MProfiler._event(eventIndex)
        return int(round(e["time"] * 1_000_000)) if e else 0

    @staticmethod
    def getEventDuration(eventIndex):
        e = MProfiler._event(eventIndex)
        return int(e["duration"]) if e else 0

    @staticmethod
    def getThreadDuration(eventIndex):
        e = MProfiler._event(eventIndex)
        return int(e["thread_duration"]) if e else 0

    @staticmethod
    def getEventName(eventIndex):
        e = MProfiler._event(eventIndex)
        return e["name"] if e else ""

    @staticmethod
    def getDescription(eventIndex):
        e = MProfiler._event(eventIndex)
        return e["description"] if e else ""

    @staticmethod
    def getEventCategory(eventIndex):
        e = MProfiler._event(eventIndex)
        return e["category"] if e else -1

    @staticmethod
    def getThreadId(eventIndex):
        e = MProfiler._event(eventIndex)
        return e["thread"] if e else -1

    @staticmethod
    def getCPUId(eventIndex):
        e = MProfiler._event(eventIndex)
        return e["cpu"] if e else -1

    @staticmethod
    def isSignalEvent(eventIndex):
        e = MProfiler._event(eventIndex)
        return bool(e["signal"]) if e else False

    @staticmethod
    def getColor(eventIndex):
        e = MProfiler._event(eventIndex)
        return e["color"] if e else 0

    @staticmethod
    def eventDataAvailable():
        return bool(MProfiler._state["events"])

    @staticmethod
    def resetRecording():
        MProfiler._state["events"] = []
        MProfiler._state["from_file"] = False
        MProfiler._state["start"] = _time.monotonic() if MProfiler._state["recording"] else 0.0
        return True

    @staticmethod
    def saveRecording(fileName):
        data = {
            "buffer": MProfiler._state["buffer"],
            "categories": [dict(c) for c in MProfiler._state["categories"]],
            "events": [dict(e) for e in MProfiler._state["events"]],
        }
        try:
            with open(str(fileName), "w", encoding="utf-8") as f:
                _json.dump(data, f)
            return True
        except Exception:
            return False

    @staticmethod
    def loadRecording(fileName):
        try:
            with open(str(fileName), "r", encoding="utf-8") as f:
                data = _json.load(f)
        except Exception:
            return False
        MProfiler._state["buffer"] = int(data.get("buffer", 10))
        MProfiler._state["categories"] = [dict(c) for c in data.get("categories", [])]
        MProfiler._state["events"] = [dict(e) for e in data.get("events", [])]
        MProfiler._state["from_file"] = True
        return True

    @staticmethod
    def isDataFromFile():
        return bool(MProfiler._state["from_file"])


# ---------------------------------------------------------------------------------------------------------------------
# MArgList, MSyntax, MArgParser and MArgDatabase


class MArgList:
    """A command's arguments: the token list, its typed reads and the out arguments 1.0 fills."""

    @staticmethod
    def className():
        return "MArgList"

    def __init__(self, items=None):
        self._a = list(items) if items is not None else []

    def __len__(self):
        return len(self._a)

    def length(self):
        return len(self._a)

    def _at(self, i):
        if not 0 <= i < len(self._a):
            _fail("(kInvalidParameter): Argument index out of range")
        return self._a[i]

    def addArg(self, value):
        self._a.append(value)
        return self

    def flagIndex(self, shortFlag, longFlag=None):
        names = {"-" + str(shortFlag).lstrip("-")}
        if longFlag:
            names.add("-" + str(longFlag).lstrip("-"))
        for i, v in enumerate(self._a):
            if isinstance(v, str) and v in names:
                return i
        return 4294967295

    def asBool(self, index):
        v = self._at(index)
        return str(v).lower() in ("true", "on", "yes", "1") if isinstance(v, str) else bool(v)

    def asInt(self, index):
        return int(self._at(index))

    def asDouble(self, index):
        return float(self._at(index))

    def asFloat(self, index):
        return float(self._at(index))

    def asString(self, index):
        return MString(str(self._at(index)))

    def asAngle(self, index):
        return MAngle(float(self._at(index)), MAngle.uiUnit())

    def asDistance(self, index):
        return MDistance(float(self._at(index)), MDistance.uiUnit())

    def asTime(self, index):
        return MTime(float(self._at(index)))

    def asVector(self, index, numElements=3):
        return MVector(*[float(self._at(index + k)) for k in range(int(numElements))])

    def asPoint(self, index, numElements=3):
        return MPoint(*[float(self._at(index + k)) for k in range(int(numElements))])

    def asMatrix(self, index):
        return MMatrix([float(self._at(index + k)) for k in range(16)])

    def asIntArray(self, index):
        v = self._at(index)
        return MIntArray(v if isinstance(v, (list, tuple)) else [v])

    def asDoubleArray(self, index):
        v = self._at(index)
        return MDoubleArray(v if isinstance(v, (list, tuple)) else [v])

    def asStringArray(self, index):
        v = self._at(index)
        return MStringArray(v if isinstance(v, (list, tuple)) else [v])

    def _numbers(self, index, count):
        v = self._at(index)
        if isinstance(v, (list, tuple)):
            return [float(x) for x in v][:count]
        return [float(self._at(index + k)) for k in range(count)]

    def get(self, index, ret, numElements=3):
        if total_number(ret):
            _put(ret, self._at(index))
            return None
        name = type(ret).__name__
        if name in ("MString", "str"):
            ret.set(str(self._at(index))) if hasattr(ret, "set") else None
            return None
        if name in ("MIntArray", "MUintArray", "MDoubleArray", "MFloatArray", "MStringArray", "MVectorArray",
                    "MFloatVectorArray", "MPointArray", "MColorArray", "MMatrixArray"):
            v = self._at(index)
            values = list(v) if isinstance(v, (list, tuple)) else [v]
            ret.setLength(len(values))
            for i, item in enumerate(values):
                ret.set(item, i)
            return None
        if name in ("MVector", "MFloatVector", "MPoint", "MFloatPoint"):
            numbers = self._numbers(index, max(2, int(numElements)))
            ret.x, ret.y = numbers[0], numbers[1]
            if hasattr(ret, "z"):
                ret.z = numbers[2] if len(numbers) > 2 else 0.0
            if hasattr(ret, "w"):
                ret.w = numbers[3] if len(numbers) > 3 else 1.0
            return None
        if name == "MMatrix":
            numbers = self._numbers(index, 16)
            for r in range(4):
                for c in range(4):
                    ret.setElement(r, c, numbers[r * 4 + c])
            return None
        if name in ("MAngle", "MDistance", "MTime"):
            ret.setValue(float(self._at(index)))
            return None
        if hasattr(ret, "setValue"):
            ret.setValue(self._at(index))
            return None
        return None


def total_number(ret):
    v = getattr(ret, "v", None)
    return isinstance(v, list) and hasattr(ret, "cast")


class _Toggle:
    """The query and edit switches: `syntax.enableQuery()` and `syntax.enableQuery = True` both work."""

    def __init__(self, field):
        self._field = field

    def __get__(self, owner, cls=None):
        if owner is None:
            return self
        return _ToggleCall(owner, self._field)

    def __set__(self, owner, on):
        setattr(owner, self._field, bool(on))


class _ToggleCall:
    __slots__ = ("_owner", "_field")

    def __init__(self, owner, field):
        self._owner = owner
        self._field = field

    def __call__(self, on=True):
        setattr(self._owner, self._field, bool(on))
        return None

    def __bool__(self):
        return bool(getattr(self._owner, self._field))


class MSyntax:
    kInvalidArgType = 0
    kNoArg = 1
    kBoolean = 2
    kLong = 3
    kDouble = 4
    kString = 5
    kUnsigned = 6
    kDistance = 7
    kAngle = 8
    kTime = 9
    kSelectionItem = 10
    kLastArgType = 11
    kInvalidObjectFormat = 0
    kNone = 1
    kStringObjects = 2
    kSelectionList = 3
    kLastObjectFormat = 4

    @staticmethod
    def className():
        return "MSyntax"

    def __init__(self):
        self._flags = []
        self._args = []
        self._object_format = MSyntax.kNone
        self._min = 0
        self._max = 0
        self._selection_default = False
        self._query = False
        self._edit = False

    def addFlag(self, shortName, longName, *argTypes):
        types = []
        for t in argTypes:
            types.extend(list(t) if isinstance(t, (list, tuple)) else [t])
        self._flags.append({"short": str(shortName).lstrip("-"), "long": str(longName).lstrip("-"), "types": types, "multi": False})
        return self

    def _flag(self, name):
        n = str(name).lstrip("-")
        for f in self._flags:
            if n in (f["short"], f["long"]):
                return f
        return None

    def addArg(self, argType):
        self._args.append(int(argType))
        return self

    def makeFlagMultiUse(self, name):
        f = self._flag(name)
        if f:
            f["multi"] = True
        return self

    def makeFlagQueryWithFullArgs(self, name, optional):
        return self

    def setObjectType(self, format, minimum=0, maximum=4294967295):
        self._object_format = int(format)
        self._min, self._max = int(minimum), int(maximum)
        return self

    def setMinObjects(self, n):
        self._min = int(n)
        return self

    def setMaxObjects(self, n):
        self._max = int(n)
        return self

    def minObjects(self):
        return self._min

    def maxObjects(self):
        return self._max

    def useSelectionAsDefault(self, on):
        self._selection_default = bool(on)
        return self

    enableQuery = _Toggle("_query")
    enableEdit = _Toggle("_edit")

    def canQuery(self):
        return self._query

    def canEdit(self):
        return self._edit

    def host_flags(self):
        kinds = {
            MSyntax.kBoolean: "bool", MSyntax.kLong: "int", MSyntax.kUnsigned: "int", MSyntax.kDouble: "float",
            MSyntax.kDistance: "float", MSyntax.kAngle: "float", MSyntax.kTime: "float", MSyntax.kString: "string",
            MSyntax.kSelectionItem: "string",
        }
        out = []
        for f in self._flags:
            types = f["types"]
            if not types or types == [MSyntax.kNoArg]:
                kind = "bool"
            elif len(types) == 1 and not f["multi"]:
                kind = kinds.get(types[0], "any")
            else:
                kind = "any"
            out.append({"name": f["long"], "short": f["short"], "type": kind})
        if self._query:
            out.append({"name": "query", "short": "q", "type": "bool"})
            out.append({"name": "queried", "short": "", "type": "list"})
        if self._edit:
            out.append({"name": "edit", "short": "e", "type": "bool"})
        return out


def _looks_numeric(text):
    try:
        float(text)
        return True
    except (TypeError, ValueError):
        return False


def _value_kind(arg_type):
    if arg_type in (MSyntax.kDouble, MSyntax.kDistance, MSyntax.kAngle, MSyntax.kTime):
        return float
    if arg_type in (MSyntax.kLong, MSyntax.kUnsigned):
        return int
    if arg_type == MSyntax.kBoolean:
        return lambda v: str(v).lower() in ("true", "on", "yes", "1") if isinstance(v, str) else bool(v)
    return str


class MArgParser:
    """A syntax and an argument list, parsed: the flags used, their values, and the positional arguments."""

    @staticmethod
    def className():
        return "MArgParser"

    def __init__(self, syntax=None, args=None, status=None):
        self._syntax = syntax if syntax is not None else MSyntax()
        self._uses = {}
        self._rest = []
        self._query = False
        self._edit = False
        if args is not None:
            self._parse(args)
        _status_out(status, 0)

    def _parse(self, args):
        items = list(args._a if isinstance(args, MArgList) else args)
        syntax = self._syntax
        i = 0
        while i < len(items):
            v = items[i]
            if isinstance(v, str) and v in ("-q", "-query") and syntax._query:
                self._query = True
                i += 1
                continue
            if isinstance(v, str) and v in ("-e", "-edit") and syntax._edit:
                self._edit = True
                i += 1
                continue
            flag = syntax._flag(v) if isinstance(v, str) and v.startswith("-") and len(v) > 1 and not _looks_numeric(v) else None
            if flag is None:
                self._rest.append(v)
                i += 1
                continue
            wanted = 0 if flag["types"] == [MSyntax.kNoArg] else len(flag["types"])
            values = items[i + 1:i + 1 + wanted]
            if len(values) < wanted and not self._query:
                _fail("(kInvalidParameter): Flag -%s needs %d values" % (flag["long"], wanted))
            self._uses.setdefault(flag["long"], []).append(values)
            i += 1 + wanted

    def isFlagSet(self, name, status=None):
        f = self._syntax._flag(name)
        _status_out(status, 0)
        return bool(f) and f["long"] in self._uses

    def numberOfFlagUses(self, name):
        f = self._syntax._flag(name)
        return len(self._uses.get(f["long"], [])) if f else 0

    def numberOfFlagsUsed(self):
        return sum(len(v) for v in self._uses.values())

    def isQuery(self, status=None):
        _status_out(status, 0)
        return self._query

    def isEdit(self, status=None):
        _status_out(status, 0)
        return self._edit

    def _value(self, name, index):
        f = self._syntax._flag(name)
        uses = self._uses.get(f["long"]) if f else None
        if not uses:
            _fail("(kFailure): Flag -%s was not given" % str(name).lstrip("-"))
        values = uses[0]
        if not 0 <= int(index) < len(values):
            _fail("(kFailure): Flag -%s has no value %d" % (str(name).lstrip("-"), index))
        return values[int(index)]

    def flagArgumentBool(self, name, index, status=None):
        _status_out(status, 0)
        return MArgList([self._value(name, index)]).asBool(0)

    def flagArgumentInt(self, name, index, status=None):
        _status_out(status, 0)
        return int(self._value(name, index))

    def flagArgumentDouble(self, name, index, status=None):
        _status_out(status, 0)
        return float(self._value(name, index))

    flagArgumentFloat = flagArgumentDouble

    def flagArgumentString(self, name, index, status=None):
        _status_out(status, 0)
        return MString(str(self._value(name, index)))

    def flagArgumentAngle(self, name, index, status=None):
        _status_out(status, 0)
        return MAngle(float(self._value(name, index)), MAngle.uiUnit())

    def flagArgumentDistance(self, name, index, status=None):
        _status_out(status, 0)
        return MDistance(float(self._value(name, index)), MDistance.uiUnit())

    def flagArgumentTime(self, name, index, status=None):
        _status_out(status, 0)
        return MTime(float(self._value(name, index)))

    def getFlagArgumentList(self, name, occurrence):
        f = self._syntax._flag(name)
        uses = self._uses.get(f["long"], []) if f else []
        if not 0 <= int(occurrence) < len(uses):
            _fail("(kFailure): Flag was not used that many times")
        return MArgList(uses[int(occurrence)])

    def getFlagArgumentPosition(self, name, occurrence):
        return int(occurrence)

    def getFlagArgument(self, name, index, out=None):
        value = self._value(name, index)
        if out is None:
            return value
        _fill_value(out, value)
        return None

    def commandArgumentBool(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asBool(index)

    def commandArgumentInt(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asInt(index)

    def commandArgumentDouble(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asDouble(index)

    commandArgumentFloat = commandArgumentDouble

    def commandArgumentString(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asString(index)

    def commandArgumentAngle(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asAngle(index)

    def commandArgumentDistance(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asDistance(index)

    def commandArgumentTime(self, index, status=None):
        _status_out(status, 0)
        return MArgList(self._rest).asTime(index)

    def commandArgumentMAngle(self, index, status=None):
        return self.commandArgumentAngle(index, status)

    def commandArgumentMDistance(self, index, status=None):
        return self.commandArgumentDistance(index, status)

    def commandArgumentMTime(self, index, status=None):
        return self.commandArgumentTime(index, status)

    def flagArgumentMAngle(self, name, index, status=None):
        return self.flagArgumentAngle(name, index, status)

    def flagArgumentMDistance(self, name, index, status=None):
        return self.flagArgumentDistance(name, index, status)

    def flagArgumentMTime(self, name, index, status=None):
        return self.flagArgumentTime(name, index, status)

    def getCommandArgument(self, index, out=None):
        if not 0 <= int(index) < len(self._rest):
            _fail("(kFailure): Command argument index out of range")
        value = self._rest[int(index)]
        if out is None:
            return value
        _fill_value(out, value)
        return None

    def getObjectStrings(self):
        out = [str(v) for v in self._rest]
        if not out and self._syntax._selection_default:
            out = list(_cmds.ls(selection=True) or [])
        return MStringArray(out)

    def getObjects(self, out=None):
        strings = self.getObjectStrings()
        if out is None:
            return strings
        out.setLength(len(strings))
        for i, s in enumerate(strings):
            out.set(s, i)
        return None



class MArgDatabase(MArgParser):
    """The argument parser's database view: positional arguments as selection lists."""

    @staticmethod
    def className():
        return "MArgDatabase"

    def getObjectList(self, sel=None):
        result = MSelectionList()
        for name in self.getObjectStrings():
            result.add(name)
        if sel is not None:
            sel.copy(result) if hasattr(sel, "copy") else None
            if hasattr(sel, "_items"):
                sel._items = list(result._items)
            return None
        return result

    def getCommandArgument(self, index, out=None):
        if not 0 <= int(index) < len(self._rest):
            _fail("(kFailure): Command argument index out of range")
        name = str(self._rest[int(index)])
        if out is None:
            result = MSelectionList()
            result.add(name)
            return result
        _fill_value(out, name)
        return None

    def getObjects(self, sel=None):
        result = MSelectionList()
        for name in self.getObjectStrings():
            result.add(name)
        if sel is None:
            return result
        if hasattr(sel, "copy"):
            sel.copy(result)
        return None

    def selectionItem(self, name, index):
        result = MSelectionList()
        result.add(str(self._value(name, index)))
        return result

    def flagArgumentMSelectionList(self, name, index):
        return self.selectionItem(name, index)

    def flagArgumentMString(self, name, index, status=None):
        _status_out(status, 0)
        return MString(str(self._value(name, index)))


# The host calls one message hook; this module answers its own callbacks and hands the rest to the 2.0 one.
_install_message_hook()


# =====================================================================================================================
# The MPx classes.
#
# A plug-in derives from these; the host's plug-in engine creates an instance, sets _node_id and _type_name on it and
# calls its compute (through the 2.0 engine still in aztek.api.OpenAztek). The engine's own classes are replaced with
# these at the bottom of this module so that its result state, registration state and data/translator checks are the
# 1.0 ones. Where a class is a base the reference documents as pure, the base raises kNotImplemented and a subclass
# supplies the call.


def _ok():
    return MStatus(MStatus.kSuccess)


def _bad(code=None):
    return MStatus(MStatus.kFailure if code is None else code)


def _out_value(out, value):
    """Writes a value through a 1.0 out argument: a sequence, a pointer, an MStatus or a slot with a v list."""
    if out is None:
        return
    if isinstance(out, list):
        out[:] = [value]
        return
    slot = getattr(out, "v", None)
    if isinstance(slot, list):
        if slot:
            slot[0] = value
        else:
            slot.append(value)
        return
    if hasattr(out, "_code"):
        out._code = value
        return
    try:
        out[0] = value
    except Exception:
        pass


def _plugin_module():
    return _sys.modules.get("aztek.api.OpenAztek")


def _plugin_nodes():
    module = _plugin_module()
    return getattr(module, "_node_classes", {}) if module is not None else {}


def _plugin_data_classes():
    module = _plugin_module()
    return getattr(module, "_data_classes", {}) if module is not None else {}


def _plugin_commands():
    module = _plugin_module()
    return getattr(module, "_command_classes", {}) if module is not None else {}


def _registration():
    """The node registration the initialize function is filling, in this class or in the engine's class."""
    reg = MPxNode._registering
    if reg is not None:
        return reg
    module = _plugin_module()
    other = getattr(module, "MPxNode", None) if module is not None else None
    return getattr(other, "_registering", None)


def _attr_key(attr):
    spec = getattr(attr, "_attr", None)
    if isinstance(spec, dict):
        return spec.get("name") or spec.get("short") or ""
    return str(spec or "")


class _NodeMObject(MObject):
    """The handle thisMObject returns: a 1.0 node MObject that also compares equal to the 2.0 handle on the node.

    The 1.0 class already presents itself as the 2.0 class for isinstance, so `2.0_handle == thisMObject()` works.
    This handle adds the other order: it reads a 2.0 handle's fields, so `thisMObject() == 2.0_handle` works too.
    """

    __slots__ = ()

    @property
    def __class__(self):
        return MObject.kNullObj.__class__

    def __eq__(self, other):
        if not isinstance(other, MObject) and hasattr(other, "_kind") and hasattr(other, "_data"):
            other = MObject(other)
        return MObject.__eq__(self, other)

    def __ne__(self, other):
        return not self == other

    __hash__ = MObject.__hash__


def _node_object(id):
    o = _NodeMObject()
    o._kind, o._id = "node", int(id)
    return o


class MPxNode:
    """The base of a plug-in's node: its kind, its attributes, its evaluation and cache calls."""

    kDependNode = 0
    kLocatorNode = 1
    kDeformerNode = 2
    kManipContainer = 3
    kSurfaceShape = 4
    kFieldNode = 5
    kEmitterNode = 6
    kSpringNode = 7
    kIkSolverNode = 8
    kHardwareShader = 9
    kHwShaderNode = 10
    kTransformNode = 11
    kObjectSet = 12
    kFluidEmitterNode = 13
    kImagePlaneNode = 14
    kParticleAttributeMapperNode = 15
    kCameraSetNode = 16
    kConstraintNode = 17
    kManipulatorNode = 18
    kMotionPathNode = 19
    kClientDeviceNode = 20
    kThreadedDeviceNode = 21
    kAssembly = 22
    kSkinCluster = 23
    kGeometryFilter = 24
    kBlendShape = 25
    kLast = 26

    kEvaluatedIndirectly = 0
    kEvaluatedDirectly = 1
    kLeaveDirty = 2
    kPostEvaluationTypeLast = 3

    kParallel = 0
    kSerial = 1
    kGloballySerial = 2
    kUntrusted = 3
    kDefaultScheduling = kSerial
    kSerialize = kSerial
    kGloballySerialize = kGloballySerial

    _registering = None

    def __init__(self):
        self._node_id = 0
        self._type_name = ""
        self._internal = {}
        self._mp_safe = False
        self._do_not_write = False
        self._exist_in = True
        self._exist_out = True

    @staticmethod
    def className():
        return "MPxNode"

    # The node behind the instance.

    def thisMObject(self):
        return _node_object(self._node_id) if self._node_id else MObject()

    def name(self):
        if not self._node_id:
            return ""
        info = _api("node.info", id=self._node_id)
        return info["name"] if info else ""

    def typeName(self):
        return getattr(self, "_type_name", "")

    def typeId(self):
        entry = _plugin_nodes().get(getattr(self, "_type_name", ""))
        return MTypeId(entry["id"]) if entry is not None else MTypeId(0)

    def type(self):
        return self.kDependNode

    def isAbstractClass(self):
        return False

    def isTrackingTopology(self):
        return False

    def postConstructor(self):
        return None

    def compute(self, plug, dataBlock):
        return None

    # Registration, called by the node's initialize function.

    @classmethod
    def addAttribute(cls, attr):
        reg = _registration()
        if reg is None:
            _fail("(kFailure): addAttribute belongs in the node's initialize function")
        spec = getattr(attr, "_attr", None)
        if not isinstance(spec, dict):
            _fail("(kInvalidParameter): addAttribute needs an attribute")
        reg["attrs"].append(spec)
        return None

    @classmethod
    def attributeAffects(cls, whenChanges, isAffected):
        reg = _registration()
        if reg is None:
            _fail("(kFailure): attributeAffects belongs in the node's initialize function")
        reg["affects"].append((_attr_key(whenChanges), _attr_key(isAffected)))
        return None

    @classmethod
    def inheritAttributesFrom(cls, name):
        _fail("(kNotImplemented): Plug-in node types can't inherit attributes")

    # The node's own values and the evaluator calls that the host's direct graph does not use.

    def _plug_key(self, plug):
        for name in ("partialName", "name"):
            try:
                value = getattr(plug, name)()
                if value:
                    return str(value)
            except Exception:
                pass
        return str(plug)

    def getInternalValue(self, plug, handle):
        key = self._plug_key(plug)
        if key not in self._internal:
            return False
        handle.set(self._internal[key])
        return True

    def setInternalValue(self, plug, handle):
        value = getattr(handle, "_v", None)
        if value is None:
            try:
                value = handle.asDouble()
            except Exception:
                value = handle.asString()
        self._internal[self._plug_key(plug)] = value
        return True

    def internalArrayCount(self, plug, context=None):
        value = self._internal.get(self._plug_key(plug))
        return len(value) if isinstance(value, (list, tuple)) else (1 if value is not None else 0)

    def copyInternalData(self, other):
        if isinstance(other, MPxNode):
            self._internal = dict(other._internal)
        return None

    def legalConnection(self, plug, otherPlug, asSrc, isLegal):
        _out_value(isLegal, True)
        return None

    def legalDisconnection(self, plug, otherPlug, asSrc, isLegal):
        _out_value(isLegal, True)
        return None

    def setDependentsDirty(self, plug, plugArray):
        return None

    def preEvaluation(self, context, evaluationNode):
        return None

    def postEvaluation(self, context, evaluationNode, evalType):
        return None

    def schedulingType(self):
        return self.kParallel

    def getCacheSetup(self, evaluationNode, disablingInfo, setupInfo, objectArray):
        return None

    def configCache(self, evaluationNode, cacheSchema):
        return None

    def transformInvalidationRange(self, source, input):
        return input

    def hasInvalidationRangeTransformation(self):
        return False

    def connectionMade(self, plug, otherPlug, asSrc):
        return None

    def connectionBroken(self, plug, otherPlug, asSrc):
        return None

    def dependsOn(self, plug, otherPlug, depends):
        _out_value(depends, False)
        return None

    def isPassiveOutput(self, plug):
        return False

    def shouldSave(self, plug, isSaving):
        _out_value(isSaving, True)
        return None

    def passThroughToOne(self, plug):
        return MPlug()

    def passThroughToMany(self, plug, plugArray):
        return False

    def getFilesToArchive(self, shortName=False, unresolvedName=False, markCouldBeImageSequence=False):
        return MStringArray()

    def getExternalContent(self, table):
        return None

    def addExternalContentForFileAttr(self, table, attr):
        return False

    def setExternalContentForFileAttr(self, attr, table):
        return False

    def setExternalContent(self, table):
        return None

    def setExistWithoutInConnections(self, flag):
        self._exist_in = bool(flag)
        return None

    def existWithoutInConnections(self, status=None):
        _put(status, MStatus.kSuccess)
        return bool(self._exist_in)

    def setExistWithoutOutConnections(self, flag):
        self._exist_out = bool(flag)
        return None

    def existWithoutOutConnections(self, status=None):
        _put(status, MStatus.kSuccess)
        return bool(self._exist_out)

    def _setMPSafe(self, isMPSafe):
        self._mp_safe = bool(isMPSafe)
        return None

    def setMPSafe(self, isMPSafe):
        return self._setMPSafe(isMPSafe)

    def setDoNotWrite(self, flag):
        self._do_not_write = bool(flag)
        return None

    def doNotWrite(self, status=None):
        _status_out(status, MStatus.kSuccess)
        return bool(self._do_not_write)

    def forceCache(self):
        return self._forceCache(None)

    def _forceCache(self, context):
        time = context.getTime() if context is not None and hasattr(context, "getTime") else MTime()
        return MDataBlock({}, {}, {}, time)

    def getInternalValueInContext(self, plug, handle, context):
        return self.getInternalValue(plug, handle)

    def setInternalValueInContext(self, plug, handle, context):
        return self.setInternalValue(plug, handle)


class MPxCommand:
    """The base of a plug-in command: its stored result, history and undoable state."""

    kDouble = 0
    kLong = 1
    kString = 2
    kNoArg = 3

    @staticmethod
    def className():
        return "MPxCommand"

    _result = None
    _has_result = False

    def __init__(self):
        self._syntax_obj = None
        self._command_string = ""
        self._history_on = False
        self._undoable = False

    def doIt(self, args):
        return None

    def undoIt(self):
        return None

    def redoIt(self):
        return None

    def isUndoable(self):
        return self._undoable

    def setUndoable(self, state):
        self._undoable = bool(state)
        return None

    def commandString(self):
        return MString(str(self._command_string))

    def setCommandString(self, command):
        self._command_string = str(command)
        return None

    def isHistoryOn(self):
        return bool(self._history_on)

    def setHistoryOn(self, state):
        self._history_on = bool(state)
        return None

    def hasSyntax(self):
        return self._syntax_obj is not None

    def syntax(self):
        return self._syntax_obj if self._syntax_obj is not None else MSyntax()

    @staticmethod
    def _plain(value):
        if isinstance(value, MString):
            return str(value)
        if isinstance(value, (MIntArray, MDoubleArray, MStringArray)):
            return [MPxCommand._plain(v) for v in value]
        if isinstance(value, MVector):
            return (value.x, value.y, value.z)
        if isinstance(value, (list, tuple)):
            return [MPxCommand._plain(v) for v in value]
        return value

    @classmethod
    def setResult(cls, value):
        MPxCommand._result = cls._plain(value)
        MPxCommand._has_result = True
        return None

    @classmethod
    def appendToResult(cls, value):
        if not isinstance(MPxCommand._result, list):
            MPxCommand._result = [] if MPxCommand._result is None else [MPxCommand._result]
        MPxCommand._result.append(cls._plain(value))
        MPxCommand._has_result = True
        return None

    @classmethod
    def clearResult(cls):
        MPxCommand._result = None
        MPxCommand._has_result = False
        return None

    @classmethod
    def currentResult(cls):
        return MPxCommand._result

    @classmethod
    def isCurrentResultArray(cls):
        return isinstance(MPxCommand._result, list)

    @classmethod
    def currentResultType(cls):
        r = MPxCommand._result
        if isinstance(r, bool) or isinstance(r, int):
            return cls.kLong
        if isinstance(r, float):
            return cls.kDouble
        if isinstance(r, str):
            return cls.kString
        return cls.kNoArg

    @classmethod
    def currentIntResult(cls):
        if cls.currentResultType() != cls.kLong:
            _fail("(kFailure): The current result is not an int")
        return int(cls.currentResult())

    @classmethod
    def currentDoubleResult(cls):
        if cls.currentResultType() != cls.kDouble:
            _fail("(kFailure): The current result is not a double")
        return float(cls.currentResult())

    @classmethod
    def currentStringResult(cls):
        if cls.currentResultType() != cls.kString or cls.isCurrentResultArray():
            _fail("(kFailure): The current result is not a string")
        return MString(str(cls.currentResult()))

    @classmethod
    def getCurrentResult(cls, out):
        if not cls.isCurrentResultArray():
            _fail("(kFailure): The current result is not an array")
        stored = list(cls.currentResult())
        name = type(out).__name__
        if name in ("MIntArray", "MUintArray"):
            wanted, cast = "int", int
        elif name == "MDoubleArray":
            wanted, cast = "double", float
        elif name == "MStringArray":
            wanted, cast = "string", str
        else:
            _fail("(kFailure): getCurrentResult needs an MIntArray, MDoubleArray or MStringArray")
        kinds = set()
        for value in stored:
            if isinstance(value, bool) or isinstance(value, int):
                kinds.add("int")
            elif isinstance(value, float):
                kinds.add("double")
            elif isinstance(value, str):
                kinds.add("string")
            else:
                kinds.add("other")
        if kinds and kinds != {wanted}:
            _fail("(kFailure): The current result array does not match the out array")
        try:
            out.setLength(len(stored))
            for i, value in enumerate(stored):
                out.set(cast(value), i)
        except Exception as exc:
            raise RuntimeError("(kFailure): The current result does not fit the out array") from exc
        return None

    @staticmethod
    def displayInfo(info):
        _az.write(str(info), 1)
        return None

    @staticmethod
    def displayWarning(warning, showLineNumber=False):
        _az.write("# Warning: %s #" % (warning,), 1)
        return None

    @staticmethod
    def displayError(error, showLineNumber=False):
        _az.write("# Error: %s #" % (error,), 2)
        return None


class MPxData:
    """A plug-in's own data type: what flows through its attributes and is written to files."""

    kData = 0
    kGeometryData = 1
    kLast = 2

    def __init__(self):
        pass

    def copy(self, src):
        _fail("(kNotImplemented): MPxData.copy must be implemented by the data class")

    def typeId(self):
        _fail("(kNotImplemented): MPxData.typeId must be implemented by the data class")

    def name(self):
        _fail("(kNotImplemented): MPxData.name must be implemented by the data class")

    def readASCII(self, argList, endOfTheLastParsedElement):
        return endOfTheLastParsedElement

    def writeASCII(self):
        return ""

    def readBinary(self, data, length):
        return -1

    def writeBinary(self):
        return bytearray()


class MPxEditData:
    """The data an assembly's edit is compared by: a subclass answers equality and less-than."""

    def __init__(self):
        pass

    def isEqual(self, other):
        return bool(self.performIsEqual(other))

    def isLessThan(self, other):
        return bool(self.performIsLessThan(other))

    def performIsEqual(self, other):
        _fail("(kNotImplemented): MPxEditData.performIsEqual must be implemented by the edit data")

    def performIsLessThan(self, other):
        _fail("(kNotImplemented): MPxEditData.performIsLessThan must be implemented by the edit data")

    @staticmethod
    def className():
        return "MPxEditData"


class MPxFileTranslator:
    """The base of a file translator: the file it is asked about and the reader and writer a plug-in supplies."""

    kUnknownAccessMode = 0
    kOpenAccessMode = 1
    kSaveAccessMode = 2
    kImportAccessMode = 3
    kReferenceAccessMode = 4
    kExportAccessMode = 5
    kExportActiveAccessMode = 6

    kNotMyFileType = 0
    kIsMyFileType = 1
    kCouldBeMyFileType = 2

    kNone = 0
    kOpen = 1
    kImport = 2
    kReference = 3
    kOverwriteFile = 5

    _mode = kUnknownAccessMode

    def __init__(self):
        pass

    def haveReadMethod(self):
        return False

    def haveWriteMethod(self):
        return False

    def haveReferenceMethod(self):
        return False

    def haveNamespaceSupport(self):
        return False

    def allowMultipleFileOptimization(self):
        return False

    def canBeOpened(self):
        return False

    def defaultExtension(self):
        return MString("")

    def filter(self):
        return MString("")

    def identifyFile(self, file, buffer, size):
        return MPxFileTranslator.kNotMyFileType

    def reader(self, file, optionsString, mode):
        _fail("(kNotImplemented): MPxFileTranslator.reader must be implemented by the translator")

    def writer(self, file, optionsString, mode):
        _fail("(kNotImplemented): MPxFileTranslator.writer must be implemented by the translator")

    @staticmethod
    def fileAccessMode():
        return MPxFileTranslator._mode


class MPxAnimCurveInterpolator:
    """A custom animation-curve interpolator: initialize keeps the key, evaluate is the plug-in's."""

    kEvaluateAtKey = 0x001
    kLockType = 0x002

    def __init__(self):
        self._anim_curve = None
        self._key_index = 0

    def initialize(self, animCurve, keyIndex):
        self._anim_curve = animCurve
        self._key_index = int(keyIndex)
        return None

    def evaluate(self, val):
        _fail("(kNotImplemented): A custom interpolator supplies evaluate()")

    def typeId(self):
        import aztek.OpenAztekAnim as _anim

        return _anim.MFnAnimCurve.kTangentFixed

    def typeName(self):
        return MString("")


class MPxBakeEngine:
    """The base a texture-baking engine replaces: its UV range and transparency choice."""

    def __init__(self):
        self._need_transparency = False

    def setNeedTransparency(self, flag):
        self._need_transparency = bool(flag)
        return None

    def getUVRange(self, minUV, maxUV):
        if minUV is not None:
            minUV[:] = [0.0, 0.0]
        if maxUV is not None:
            maxUV[:] = [1.0, 1.0]
        return None

    def bake(self, objectPath, cameraPath, samplePlug, bakeResult):
        _fail("(kNotImplemented): The host has no bake engine; a subclass supplies bake()")


class MPxCacheConfigRuleFilter:
    """A cache configuration rule filter: a rule matches only when a subclass says so."""

    def preRulesExecution(self):
        return None

    def postRulesExecution(self):
        return None

    def isMatch(self, evalNode):
        return False


class MPxAttributePatternFactory:
    """The base of a plug-in's attribute-pattern factory: a subclass makes the patterns."""

    def __init__(self):
        pass

    def name(self):
        _fail("(kNotImplemented): MPxAttributePatternFactory.name must be implemented by the factory")

    def createPatternsFromString(self, patternString, createdPatterns):
        _fail("(kNotImplemented): MPxAttributePatternFactory.createPatternsFromString must be implemented by the factory")

    def createPatternsFromFile(self, patternFile, createdPatterns):
        _fail("(kNotImplemented): MPxAttributePatternFactory.createPatternsFromFile must be implemented by the factory")

    @staticmethod
    def className():
        return "MPxAttributePatternFactory"


class MPxMaterialInformation:
    """What a viewport asks a material for: its kind, its channels as textures, and whether it changed."""

    kSimpleMaterial = 0
    kTexture = 1
    kOverrideDraw = 2

    def __init__(self, materialNode=None):
        if materialNode is None:
            self.fMaterialNode = MObject()
        elif isinstance(materialNode, MObject) and not materialNode.isNull():
            self.fMaterialNode = materialNode
        else:
            _fail("(kInvalidParameter): MPxMaterialInformation needs the material node")
        self.fMaterialType = MPxMaterialInformation.kSimpleMaterial

    def useMaterialAsTexture(self):
        return self.fMaterialType == MPxMaterialInformation.kTexture

    def materialInfoIsDirty(self, plug):
        _fail("(kNotImplemented): MPxMaterialInformation.materialInfoIsDirty must be implemented by the material")

    def connectAsTexture(self, plug):
        _fail("(kNotImplemented): MPxMaterialInformation.connectAsTexture must be implemented by the material")

    def textureDisconnected(self, plug):
        _fail("(kNotImplemented): MPxMaterialInformation.textureDisconnected must be implemented by the material")

    def computeMaterial(self, data):
        _fail("(kNotImplemented): MPxMaterialInformation.computeMaterial must be implemented by the material")

    @staticmethod
    def className():
        return "MPxMaterialInformation"


class MPxRepresentation:
    """One representation of an assembly: its name and type, and how it is switched in and out."""

    def __init__(self, assembly, name):
        if not isinstance(assembly, MPxAssembly):
            _fail("(kInvalidParameter): MPxRepresentation needs the MPxAssembly it represents")
        self._assembly = assembly
        self._name = MString(str(name))

    def __del__(self):
        self._assembly = None

    def activate(self):
        _fail("(kNotImplemented): MPxRepresentation.activate must be implemented by the representation")

    def inactivate(self):
        return False

    def getType(self):
        _fail("(kNotImplemented): MPxRepresentation.getType must be implemented by the representation")

    def getName(self):
        return MString(str(self._name))

    def canApplyEdits(self):
        return False

    def getExternalContent(self, table):
        return None

    def setExternalContent(self, table):
        return None

    def getAssembly(self):
        return self._assembly


class MPxMayaAsciiFilterOutput:
    """The stream a Maya ASCII filter's write hooks append to: `<<` adds text and text() reads it back."""

    def __init__(self):
        self._data = ""

    def __lshift__(self, data):
        self._data += str(data)
        return self

    def text(self):
        return MString(self._data)


class MPxGeometryData(MPxData):
    """A plug-in geometry value: a component iterator and a matrix, over the plug-in data base."""

    def __init__(self):
        MPxData.__init__(self)
        self._matrix = MMatrix()

    def iterator(self, componentList, component, useComponents, world=False):
        return None

    def updateCompleteVertexGroup(self, component):
        return False

    def deleteComponent(self, compList):
        return False

    def deleteComponentsFromGroups(self, compList, groupIdArray, groupComponentArray):
        return False

    def smartCopy(self, srcGeom):
        if isinstance(srcGeom, MPxGeometryData):
            self._matrix = MMatrix(srcGeom._matrix)
            return True
        return False

    def copy(self, src):
        MPxData.copy(self, src)

    def typeId(self):
        return MPxData.typeId(self)

    def name(self):
        return MPxData.name(self)

    def setMatrix(self, matrix):
        self._matrix = MMatrix(matrix)
        return None

    def matrix(self, out=None):
        if out is None:
            return MMatrix(self._matrix)
        for r in range(4):
            for c in range(4):
                out.setElement(r, c, self._matrix.getElement(r, c))
        return True


class MPxGeometryIterator:
    """A geometry iterator's position and component: the base walks a list of components with no points of its own."""

    def __init__(self, userGeometry=None, components=None):
        self._geometry = userGeometry
        self._components = components
        if type(components).__name__ == "MObjectArray":
            self._max = len(components)
        else:
            self._max = 1 if components is not None else 0
        self._current = 0
        self._object = None
        self._points = {}

    @staticmethod
    def className():
        return "MPxGeometryIterator"

    def isDone(self):
        return self._current >= self._max

    def next(self):
        self._current += 1
        return _ok()

    def reset(self):
        self._current = 0
        return None

    def component(self, out):
        comp = None
        if type(self._components).__name__ == "MObjectArray":
            for c in self._components:
                if not c.isNull():
                    comp = c
                    break
        elif self._components is not None:
            comp = self._components
        if comp is not None and out is not None:
            out._kind, out._id = getattr(comp, "_kind", None), getattr(comp, "_id", 0)
            out._attr, out._comp, out._fn = getattr(comp, "_attr", None), getattr(comp, "_comp", None), getattr(comp, "_fn", None)
            out._data = getattr(comp, "_data", None)
        return None

    def hasPoints(self):
        return True

    def hasNormals(self):
        return False

    def iteratorCount(self):
        return self._max

    def point(self):
        return self._points.get(self._current, MPoint())

    def setPoint(self, point):
        self._points[self._current] = MPoint(point)
        return None

    def setPointGetNext(self, point):
        index = self._current
        self._points[self._current] = MPoint(point)
        self._current += 1
        return index

    def index(self):
        return self._current

    def indexUnsimplified(self):
        return self._current

    def currentPoint(self):
        return self._current

    def setCurrentPoint(self, index):
        self._current = int(index)
        return None

    def maxPoints(self):
        return self._max

    def setMaxPoints(self, count):
        self._max = int(count)
        return None

    def setObject(self, obj):
        self._object = obj
        return None

    def geometry(self):
        return self._geometry


class MPxFileResolver:
    """A URI resolver: scheme, resolver name and the URI it resolves. Registered resolvers are the engine's."""

    kNone = 1
    kInput = 2

    def __init__(self):
        pass

    @staticmethod
    def className():
        return "MPxFileResolver"

    @staticmethod
    def numURIResolvers():
        return len(MPxFileResolver._resolvers())

    @staticmethod
    def _resolvers():
        return getattr(MPxFileResolver, "_registered", {})

    @staticmethod
    def findURIResolverByScheme(scheme):
        s = str(scheme)
        for name, r in MPxFileResolver._resolvers().items():
            try:
                if r().uriScheme() == s:
                    return name
            except Exception:
                pass
        return None

    @staticmethod
    def findURIResolverByName(name):
        return name if str(name) in MPxFileResolver._resolvers() else None

    @staticmethod
    def getURIResolversByScheme():
        return MStringArray(sorted(MPxFileResolver._resolvers().keys()))

    @staticmethod
    def getURIResolversByName():
        return MStringArray(sorted(MPxFileResolver._resolvers().keys()))

    def uriScheme(self):
        return MString("")

    def resolverName(self):
        return MString("")

    def resolveURI(self, uri, mode=None, status=None):
        _status_out(status, MStatus.kSuccess)
        return MString("")

    def resolveURIWithContext(self, uri, mode, context, status=None):
        _status_out(status, MStatus.kSuccess)
        return MString("")

    def performAfterSaveURI(self, uri, file):
        return None


class MPxCacheFormat:
    """A geometry cache file format: its stream, header, chunks, times, arrays and channel names."""

    kRead = 0
    kWrite = 1
    kReadWrite = 2

    _MAGIC = b"AZCACHE1\0"

    def __init__(self):
        self._stream = None
        self._mode = None
        self._name = ""
        self._version = ""
        self._start = 0.0
        self._end = 0.0
        self._last_size = 0

    @staticmethod
    def className():
        return "MPxCacheFormat"

    def open(self, fileName, mode):
        self.close()
        path = str(fileName)
        mode = int(mode)
        try:
            if mode == MPxCacheFormat.kRead:
                stream = open(path, "rb")
            elif mode == MPxCacheFormat.kWrite:
                stream = open(path, "wb")
            elif mode == MPxCacheFormat.kReadWrite:
                stream = open(path, "r+b") if _os.path.exists(path) else open(path, "w+b")
            else:
                return _bad(MStatus.kInvalidParameter)
        except OSError:
            return _bad()
        self._stream = stream
        self._mode = mode
        self._name = path
        return _ok()

    def close(self):
        if self._stream is not None:
            try:
                self._stream.close()
            except OSError:
                pass
        self._stream = None
        self._mode = None
        return None

    def isValid(self):
        if self._stream is None or self._stream.closed:
            return _bad()
        return _ok()

    def rewind(self):
        if self._stream is None:
            return _bad()
        try:
            self._stream.seek(0)
        except OSError:
            return _bad()
        return _ok()

    def extension(self):
        return MString("")

    def handlesDescription(self):
        return False

    # The bytes.

    def _write(self, data):
        if self._stream is None:
            return False
        try:
            self._stream.write(data)
            return True
        except OSError:
            return False

    def _read(self, size):
        if self._stream is None:
            return None
        try:
            data = self._stream.read(size)
        except OSError:
            return None
        return data if len(data) == size else None

    def _tag(self):
        return self._read(1)

    def _write_string(self, text):
        raw = str(text).encode("utf-8")
        return self._write(_struct.pack("<I", len(raw)) + raw)

    def _read_string(self):
        head = self._read(4)
        if head is None:
            return None
        size = _struct.unpack("<I", head)[0]
        raw = self._read(size)
        return None if raw is None else raw.decode("utf-8")

    def _skip(self, tag):
        if tag == b"T":
            return self._read(8) is not None
        if tag == b"i":
            return self._read(4) is not None
        if tag in (b"D", b"F", b"I", b"C"):
            head = self._read(4)
            if head is None:
                return False
            count = _struct.unpack("<I", head)[0]
            size = {b"D": 8, b"F": 4, b"I": 4, b"C": 1}[tag] * count
            return self._read(size) is not None
        if tag in (b"V", b"W"):
            head = self._read(4)
            if head is None:
                return False
            count = _struct.unpack("<I", head)[0]
            return self._read((24 if tag == b"V" else 12) * count) is not None
        return tag in (b"B", b"E")

    # Header and chunks.

    def writeHeader(self, version, startTime, endTime):
        self._version = str(version)
        self._start = float(startTime.value if hasattr(startTime, "value") else startTime)
        self._end = float(endTime.value if hasattr(endTime, "value") else endTime)
        if not self._write(MPxCacheFormat._MAGIC):
            return _bad()
        if not self._write_string(self._version):
            return _bad()
        if not self._write(_struct.pack("<dd", self._start, self._end)):
            return _bad()
        return _ok()

    def readHeader(self):
        if self._read(len(MPxCacheFormat._MAGIC)) != MPxCacheFormat._MAGIC:
            return _bad()
        version = self._read_string()
        times = self._read(16)
        if version is None or times is None:
            return _bad()
        self._version = version
        self._start, self._end = _struct.unpack("<dd", times)
        return _ok()

    def beginWriteChunk(self):
        self._write(b"B")
        return None

    def endWriteChunk(self):
        self._write(b"E")
        return None

    def beginReadChunk(self):
        return _ok() if self._tag() == b"B" else _bad(MStatus.kEndOfFile)

    def endReadChunk(self):
        return _ok() if self._tag() == b"E" else _bad(MStatus.kEndOfFile)

    def writeTime(self, time):
        value = float(time.value if hasattr(time, "value") else time)
        return _ok() if self._write(b"T" + _struct.pack("<d", value)) else _bad()

    def readTime(self, time):
        if self._tag() != b"T":
            return _bad(MStatus.kEndOfFile)
        raw = self._read(8)
        if raw is None:
            return _bad(MStatus.kEndOfFile)
        time.setValue(_struct.unpack("<d", raw)[0])
        return _ok()

    def _skip_to_time(self, tag):
        if tag == b"T":
            raw = self._read(8)
            return None if raw is None else _struct.unpack("<d", raw)[0]
        return None if self._skip(tag) else None

    def findTime(self, time, foundTime):
        target = float(time.value if hasattr(time, "value") else time)
        while True:
            at = self._stream.tell() if self._stream is not None else 0
            tag = self._tag()
            if tag is None:
                return _bad(MStatus.kEndOfFile)
            if tag == b"T":
                raw = self._read(8)
                if raw is None:
                    return _bad(MStatus.kEndOfFile)
                value = _struct.unpack("<d", raw)[0]
                if value >= target:
                    self._stream.seek(at)
                    foundTime.setValue(value)
                    return _ok()
            elif not self._skip(tag):
                return _bad(MStatus.kEndOfFile)

    def readNextTime(self, foundTime):
        while True:
            tag = self._tag()
            if tag is None:
                return _bad(MStatus.kEndOfFile)
            if tag == b"T":
                raw = self._read(8)
                if raw is None:
                    return _bad(MStatus.kEndOfFile)
                foundTime.setValue(_struct.unpack("<d", raw)[0])
                return _ok()
            if not self._skip(tag):
                return _bad(MStatus.kEndOfFile)

    def readArraySize(self):
        return self._last_size

    def _write_values(self, tag, values, fmt, each):
        values = list(values)
        self._last_size = len(values)
        if not self._write(tag + _struct.pack("<I", len(values))):
            return _bad()
        if not values:
            return _ok()
        flat = [x for value in values for x in value] if each > 1 else values
        if self._write(_struct.pack("<%d%s" % (len(flat), fmt), *flat)):
            return _ok()
        return _bad()

    def writeDoubleArray(self, array):
        return self._write_values(b"D", array, "d", 1)

    def writeFloatArray(self, array):
        return self._write_values(b"F", array, "f", 1)

    def writeIntArray(self, array):
        return self._write_values(b"I", array, "i", 1)

    def writeDoubleVectorArray(self, array):
        return self._write_values(b"V", [[v[0], v[1], v[2]] for v in array], "d", 3)

    def writeFloatVectorArray(self, array):
        return self._write_values(b"W", [[v[0], v[1], v[2]] for v in array], "f", 3)

    def writeInt32(self, value):
        return _ok() if self._write(b"i" + _struct.pack("<i", int(value))) else _bad()

    def _read_array(self, tag, fmt, each, size):
        if self._tag() != tag:
            return None
        head = self._read(4)
        if head is None:
            return None
        count = _struct.unpack("<I", head)[0]
        self._last_size = count
        if count != int(size):
            self._read(_struct.calcsize(fmt) * each * count)
            return None
        raw = self._read(_struct.calcsize(fmt) * each * count)
        if raw is None:
            return None
        values = list(_struct.unpack("<%d%s" % (count * each, fmt), raw))
        if each == 1:
            return values
        return [values[i:i + each] for i in range(0, len(values), each)]

    @staticmethod
    def _fill(array, values):
        array.setLength(len(values))
        for i, value in enumerate(values):
            array.set(value, i)
        return None

    def readDoubleArray(self, array, size):
        values = self._read_array(b"D", "d", 1, size)
        if values is None:
            return _bad()
        self._fill(array, values)
        return _ok()

    def readFloatArray(self, array, size):
        values = self._read_array(b"F", "f", 1, size)
        if values is None:
            return _bad()
        self._fill(array, values)
        return _ok()

    def readIntArray(self, array, size):
        values = self._read_array(b"I", "i", 1, size)
        if values is None:
            return _bad()
        self._fill(array, values)
        return _ok()

    def readDoubleVectorArray(self, array, arraySize):
        values = self._read_array(b"V", "d", 3, arraySize)
        if values is None:
            return _bad()
        self._fill(array, [MVector(v[0], v[1], v[2]) for v in values])
        return _ok()

    def readFloatVectorArray(self, array, arraySize):
        values = self._read_array(b"W", "f", 3, arraySize)
        if values is None:
            return _bad()
        self._fill(array, [MFloatVector(v[0], v[1], v[2]) for v in values])
        return _ok()

    def readInt32(self):
        if self._tag() != b"i":
            return 0
        raw = self._read(4)
        return 0 if raw is None else _struct.unpack("<i", raw)[0]

    def writeChannelName(self, name):
        if not self._write(b"C"):
            return _bad()
        return _ok() if self._write_string(name) else _bad()

    def _read_channel(self):
        found = self._read_string()
        return None if found is None else found

    def findChannelName(self, name):
        wanted = str(name)
        while True:
            at = self._stream.tell() if self._stream is not None else 0
            tag = self._tag()
            if tag is None:
                return _bad(MStatus.kNotFound)
            if tag == b"C":
                found = self._read_string()
                if found is None:
                    return _bad(MStatus.kNotFound)
                if found == wanted:
                    self._stream.seek(at)
                    return _ok()
            elif not self._skip(tag):
                return _bad(MStatus.kNotFound)

    def readChannelName(self, name):
        if self._tag() != b"C":
            return _bad(MStatus.kEndOfFile)
        found = self._read_string()
        if found is None:
            return _bad(MStatus.kEndOfFile)
        if hasattr(name, "set"):
            name.set(found)
        return _ok()

    def readDescription(self, description, descriptionFileLocation, baseFileName):
        return _bad(MStatus.kNotImplemented)

    def writeDescription(self, description, descriptionFileLocation, baseFileName):
        return _bad(MStatus.kNotImplemented)


class MPxPolyTrg(MPxNode):
    """A node that registers triangulation functions by name for polygon primitives."""

    _trg_functions = {}

    def __init__(self):
        MPxNode.__init__(self)

    def postConstructor(self):
        return None

    def compute(self, plug, dataBlock):
        return None

    def isAbstractClass(self):
        return False

    def registerTrgFunction(self, name, function):
        key = str(name)
        if not callable(function):
            _fail("(kInvalidParameter): registerTrgFunction needs a callable")
        if key in MPxPolyTrg._trg_functions:
            _fail("(kFailure): A triangulation function is already registered as %s" % key)
        MPxPolyTrg._trg_functions[key] = function
        return None

    def unregisterTrgFunction(self, name):
        key = str(name)
        if key not in MPxPolyTrg._trg_functions:
            _fail("(kFailure): No triangulation function is registered as %s" % key)
        del MPxPolyTrg._trg_functions[key]
        return None


class MPxPolyTweakUVCommand(MPxCommand):
    """The base a poly tweak UV command replaces: its syntax and the UVs it hands back."""

    def __init__(self):
        MPxCommand.__init__(self)

    @staticmethod
    def newSyntax():
        return MSyntax()

    def parseSyntax(self, argData):
        if not isinstance(argData, MArgDatabase):
            _fail("(kInvalidParameter): parseSyntax needs an MArgDatabase")
        return None

    def getTweakedUVs(self, mesh, uvList, uPos, vPos):
        _fail("(kNotImplemented): The host has no tweak UV command; a subclass supplies getTweakedUVs()")


class MPxMultiPolyTweakUVCommand(MPxCommand):
    """A command that tweaks the UVs of several polygons at once."""

    def __init__(self):
        MPxCommand.__init__(self)

    @staticmethod
    def newSyntax():
        return MSyntax()

    def parseSyntax(self, argData):
        return None

    def preProcessUVs(self, mesh, uvList):
        return None

    def getTweakedUVs(self, mesh, uvList, uPos, vPos):
        return None

    @staticmethod
    def className():
        return "MPxMultiPolyTweakUVCommand"


class MPxObjectSet(MPxNode):
    """The base of an object set of a plug-in's own: its kind and whether it may be deleted."""

    def __init__(self):
        MPxNode.__init__(self)

    def type(self):
        return MPxNode.kObjectSet

    def canBeDeleted(self, isSrcNode):
        return True

    @staticmethod
    def className():
        return "MPxObjectSet"


for _n in (
    "dagSetMembers", "DNSetMembers", "memberWireframeColor", "annotation", "isLayer", "verticesOnlySet",
    "edgesOnlySet", "facetsOnlySet", "editPointsOnlySet", "renderableOnlySet", "partition", "groupNodes",
    "usedByNodes",
):
    setattr(MPxObjectSet, _n, _builtin_attr(_n))
del _n


class MPxCameraSet(MPxNode):
    """A camera set node base: its layer, camera, scene data, active flag and order are the set's attributes."""

    cameraLayer = _builtin_attr("cameraLayer")
    camera = _builtin_attr("camera")
    sceneData = _builtin_attr("sceneData")
    active = _builtin_attr("active")
    order = _builtin_attr("order")

    def __init__(self):
        MPxNode.__init__(self)

    def type(self):
        return MPxNode.kCameraSetNode

    @staticmethod
    def className():
        return "MPxCameraSet"


class MPxTopologyEvaluator:
    """A topology evaluator's active flag and its evaluation hooks."""

    def __init__(self):
        self._active = False

    @staticmethod
    def className():
        return "MPxTopologyEvaluator"

    def active(self, status=None):
        _status_out(status, MStatus.kSuccess)
        return self._active

    def setActive(self, isNowActive, status=None):
        self._active = bool(isNowActive)
        _status_out(status, MStatus.kSuccess)
        return None

    def markIfSupported(self, node):
        return node is None or type(node).__name__ == "MEvaluationNode"

    def preMakeTopology(self, graph):
        return None

    def makeTopology(self, cluster):
        return False

    def postMakeTopology(self, graph):
        return None


class MPxCustomEvaluator:
    """The base for a custom evaluator: its state, and the graph and cluster hooks a subclass overrides."""

    kConsolidateNone = 0
    kConsolidateSubgraph = 1
    kConsolidateFlood = 2

    def __init__(self):
        self._active = False
        self._ready = False
        self._consolidation = MPxCustomEvaluator.kConsolidateNone

    @staticmethod
    def className():
        return "MPxCustomEvaluator"

    def active(self, status=None):
        _status_out(status, MStatus.kSuccess)
        return self._active

    def setActive(self, isNowActive, status=None):
        self._active = bool(isNowActive)
        _status_out(status, MStatus.kSuccess)
        return None

    def ready(self, status=None):
        _status_out(status, MStatus.kSuccess)
        return self._ready

    def setReady(self, isNowReady, status=None):
        self._ready = bool(isNowReady)
        _status_out(status, MStatus.kSuccess)
        return None

    def consolidation(self, status=None):
        _status_out(status, MStatus.kSuccess)
        return self._consolidation

    def setConsolidation(self, newType, status=None):
        if newType not in (self.kConsolidateNone, self.kConsolidateSubgraph, self.kConsolidateFlood):
            _fail("(kInvalidParameter): Unknown consolidation type")
        self._consolidation = newType
        _status_out(status, MStatus.kSuccess)
        return None

    def markIfSupported(self, node):
        return False

    def preEvaluate(self, graph):
        return None

    def postEvaluate(self, graph):
        return None

    def clusterInitialize(self, cluster):
        return False

    def clusterReady(self, cluster):
        return False

    def clusterTerminate(self, cluster):
        return None

    def clusterEvaluate(self, cluster):
        return None

    def wantPruneExecution(self):
        return False

    def pruneExecution(self, cluster):
        return False


class MPxImageFile:
    """An image file a plug-in reads: opened once, then loaded into an MImage one image at a time."""

    def __init__(self):
        self._path = None
        self._images = 1

    def _read(self, name):
        image = MImage()
        image.readFromFile(name)
        return image

    def open(self, pathname, info=None):
        name = str(pathname)
        if not _os.path.isfile(name):
            _fail("(kFailure): The image file does not exist: %s" % name)
        try:
            image = self._read(name)
        except Exception:
            _fail("(kFailure): The image file could not be read: %s" % name)
        if info is not None:
            size = image.getSize() if hasattr(image, "getSize") else (getattr(image, "_w", 0), getattr(image, "_h", 0))
            info.width(size[0])
            info.height(size[1])
            info.channels(getattr(image, "_channels", 4))
            info.pixelType(image.pixelType())
            info.numberOfImages(1)
        self._path = name
        self._images = 1
        return None

    def _frame(self, number):
        path = self._path
        n = int(number)
        if "####" in path:
            return path.replace("####", "%04d" % n)
        if "%d" in path:
            try:
                return path % n
            except TypeError:
                return path
        return path

    def load(self, image, imageNumber):
        if self._path is None:
            _fail("(kFailure): No image file is open")
        if not isinstance(image, MImage):
            _fail("(kInvalidParameter): load needs an MImage to fill")
        image.readFromFile(self._frame(imageNumber))
        return None

    def glLoad(self, info, imageNumber):
        if self._path is None:
            _fail("(kFailure): No image file is open")
        if not isinstance(info, MImageFileInfo):
            _fail("(kInvalidParameter): glLoad needs an MImageFileInfo")
        self._read(self._frame(imageNumber))
        return None

    def close(self):
        self._path = None
        return None


# The 1.0 MPxNode adds the evaluator and cache calls; the reference's MPxSurfaceShape has none of them, and its
# documented member list is what dir() on the class shows in the reference.
_SURFACE_HIDDEN = frozenset((
    "addExternalContentForFileAttr", "configCache", "connectionBroken", "connectionMade", "copyInternalData",
    "dependsOn", "doNotWrite", "forceCache", "getCacheSetup", "getExternalContent", "getFilesToArchive",
    "getInternalValue", "getInternalValueInContext", "hasInvalidationRangeTransformation", "internalArrayCount",
    "isPassiveOutput", "isTrackingTopology", "kDefaultScheduling", "kGloballySerial", "kGloballySerialize",
    "kParallel", "kSerial", "kSerialize", "kUntrusted", "legalConnection", "legalDisconnection",
    "passThroughToMany", "passThroughToOne", "postEvaluation", "preEvaluation", "schedulingType",
    "setDependentsDirty", "setDoNotWrite", "setExistWithoutInConnections", "setExistWithoutOutConnections",
    "setExternalContent", "setExternalContentForFileAttr", "setInternalValue", "setInternalValueInContext",
    "setMPSafe", "shouldSave", "transformInvalidationRange",
))


class _SurfaceShapeMeta(type):
    def __dir__(cls):
        return [n for n in type.__dir__(cls) if n not in _SURFACE_HIDDEN]


class MPxSurfaceShape(MPxNode, metaclass=_SurfaceShapeMeta):
    """A shape of a plug-in's own: what it draws and selects is the plug-in's; the base answers its empty form."""

    kObjectChanged = 0
    kBoundingBoxChanged = 1
    kMatchOk = 0
    kMatchNone = 1
    kMatchTooMany = 2
    kMatchInvalidName = 3
    kMatchInvalidAttribute = 4
    kMatchInvalidAttributeIndex = 5
    kMatchInvalidAttributeRange = 6
    kMatchInvalidAttributeDim = 7
    kNoPointCaching = 0
    kSavePoints = 1
    kRestorePoints = 2
    kUpdatePoints = 3
    kTransformOriginalPoints = 4
    kNormal = 0
    kUTangent = 1
    kVTangent = 2
    kUVNTriad = 3

    @staticmethod
    def className():
        return "MPxSurfaceShape"

    def __init__(self):
        MPxNode.__init__(self)
        self._renderable = False

    def type(self):
        return MPxNode.kSurfaceShape

    def isBounded(self):
        return False

    def boundingBox(self):
        return MBoundingBox()

    def isRenderable(self):
        return bool(self._renderable)

    def setRenderable(self, state):
        self._renderable = bool(state)
        return None

    def evalNodeAffectsDrawDb(self, evaluationNode):
        return False

    def transformUsing(self, matrix, componentList, cachingMode=None, pointCache=None):
        return None

    def tweakUsing(self, matrix, componentList, cachingMode, pointCache, handle):
        return None

    def weightedTransformUsing(self, xform, space, componentList, cachingMode, pointCache, freezePlane):
        return None

    def weightedTweakUsing(self, xform, space, componentList, cachingMode, pointCache, freezePlane, handle):
        return None

    def vertexOffsetDirection(self, component, direction, mode, normalize):
        if hasattr(direction, "clear"):
            direction.clear()
        return False

    def newControlPointComponent(self):
        return MObject()

    def getShapeSelectionMask(self):
        return MSelectionMask()

    def getComponentSelectionMask(self):
        return MSelectionMask()

    def renderGroupComponentType(self):
        return MFn.kInvalid

    def convertToTweakNodePlug(self, plug):
        return False

    def closestPoint(self, *args):
        if len(args) >= 3 and isinstance(args[2], MPoint):
            point = args[2]
            if len(args) >= 4 and isinstance(args[3], MVector):
                args[3].x = args[3].y = args[3].z = 0.0
            point.x = point.y = point.z = 0.0
            point.w = 1.0
        elif len(args) >= 2 and isinstance(args[1], MPoint):
            args[1].x = args[1].y = args[1].z = 0.0
            args[1].w = 1.0
        return False

    def pointAtParm(self, atThisParm, evaluatedPoint):
        if isinstance(evaluatedPoint, MPoint):
            evaluatedPoint.x = evaluatedPoint.y = evaluatedPoint.z = 0.0
            evaluatedPoint.w = 1.0
        return False

    def geometryIteratorSetup(self, *args):
        return None

    def geometryData(self):
        return MObject()

    def localShapeInAttr(self):
        return MObject()

    def localShapeOutAttr(self):
        return MObject()

    def worldShapeOutAttr(self):
        return MObject()

    def cachedShapeAttr(self):
        return MObject()

    def childChanged(self, state=0):
        return None

    def deleteComponents(self, componentList, undoInfo):
        return False

    def undeleteComponents(self, componentList, undoInfo):
        return False

    def componentToPlugs(self, component, selectionList):
        return None

    def match(self, mask, componentList):
        return False

    def matchComponent(self, item, spec, list):
        return MPxSurfaceShape.kMatchNone

    def createFullVertexGroup(self):
        return MObject()

    def createFullRenderGroup(self):
        return MObject()

    def hasActiveComponents(self):
        return False

    def activeComponents(self):
        return MObjectArray()

    def acceptsGeometryIterator(self, *args):
        return False

    def excludeAsPluginShape(self):
        return True

    def canMakeLive(self):
        return False

    def getWorldMatrix(self, block, instance):
        return MMatrix(_api("dag.matrices", id=self._node_id)["world"])


for _n in (
    "boundingBoxCenterX", "boundingBoxCenterY", "boundingBoxCenterZ", "center", "instObjGroups", "intermediateObject",
    "inverseMatrix", "isTemplated", "matrix", "nodeBoundingBox", "nodeBoundingBoxMax", "nodeBoundingBoxMaxX",
    "nodeBoundingBoxMaxY", "nodeBoundingBoxMaxZ", "nodeBoundingBoxMin", "nodeBoundingBoxMinX", "nodeBoundingBoxMinY",
    "nodeBoundingBoxMinZ", "nodeBoundingBoxSize", "nodeBoundingBoxSizeX", "nodeBoundingBoxSizeY", "nodeBoundingBoxSizeZ",
    "objectColor", "objectGroupColor", "objectGroupId", "objectGroups", "objectGrpCompList", "parentInverseMatrix",
    "parentMatrix", "visibility", "worldInverseMatrix", "worldMatrix", "mControlPoints", "mControlValueX",
    "mControlValueY", "mControlValueZ", "mHasHistoryOnCreate",
):
    setattr(MPxSurfaceShape, _n, _builtin_attr(_n.replace("nodeBoundingBox", "boundingBox")))
del _n


class MPxComponentShape(MPxSurfaceShape):
    """A shape whose geometry is a control-point list: the transform calls move the points."""

    def __init__(self, *args):
        MPxSurfaceShape.__init__(self)
        self._control_points = MVectorArray()

    def getControlPoints(self):
        return self._control_points

    def setControlPoints(self, cps):
        self._control_points[:] = [MVector(v) for v in cps]
        return None

    def _indices(self, componentList):
        if componentList is None or len(componentList) == 0:
            return list(range(len(self._control_points)))
        out = []
        for comp in componentList:
            ids = getattr(comp, "_comp", None)
            if ids is None:
                return list(range(len(self._control_points)))
            out.extend(ids)
        return out

    def transformUsing(self, mat, componentList, cachingMode=None, pointCache=None):
        m = MMatrix(mat)
        indices = self._indices(componentList)
        if pointCache is not None:
            if cachingMode == self.kRestorePoints:
                for n, i in enumerate(indices):
                    if n < len(pointCache) and 0 <= i < len(self._control_points):
                        self._control_points[i] = MVector(pointCache[n])
                return None
            if cachingMode == self.kSavePoints:
                pointCache[:] = [MPoint(self._control_points[i]) for i in indices if 0 <= i < len(self._control_points)]
        for i in indices:
            if 0 <= i < len(self._control_points):
                p = MPoint(self._control_points[i]) * m
                self._control_points[i] = MVector(p.x, p.y, p.z)
        if pointCache is not None and cachingMode == self.kUpdatePoints:
            pointCache[:] = [MPoint(self._control_points[i]) for i in indices if 0 <= i < len(self._control_points)]
        return None

    def componentToPlugs(self, component, selectionList):
        return None

    def match(self, mask, componentList):
        return False

    def createFullVertexGroup(self):
        fn = MFnSingleIndexedComponent()
        comp = fn.create(MFn.kMeshVertComponent)
        fn.addElements(list(range(len(self._control_points))))
        return comp

    def localShapeInAttr(self):
        return _builtin_attr("mControlPoints")


class MPxImagePlane(MPxNode):
    """The base of an image plane node: loading its image and resolving its frame-numbered file name."""

    def __init__(self):
        MPxNode.__init__(self)
        self._image_dirty = False
        self._refreshes = 0

    @staticmethod
    def className():
        return "MPxImagePlane"

    def type(self):
        return MPxNode.kImagePlaneNode

    @staticmethod
    def _file_for(name, frame):
        if "<f>" in name:
            return name.replace("<f>", "%d" % int(frame))
        run = _re.search(r"#+", name)
        if run is not None:
            return name[:run.start()] + ("%0*d" % (len(run.group()), int(frame))) + name[run.end():]
        if "%d" in name:
            try:
                return name % int(frame)
            except TypeError:
                return name
        return name

    def loadImageMap(self, fileName, frame, image):
        if not isinstance(image, MImage):
            _fail("(kInvalidParameter): loadImageMap needs an MImage")
        name = MPxImagePlane._file_for(str(fileName), int(frame))
        if not name or not _os.path.exists(name):
            _fail("(kFailure): The image file does not exist: %s" % (name or fileName))
        image.readFromFile(name)
        self._image_dirty = False
        return None

    def getExactImageFile(self, refFileName, actualName=None):
        name = self.exactImageFile(refFileName)
        if isinstance(actualName, list):
            actualName[:] = [name]
        return bool(name)

    def exactImageFile(self, refFileName):
        try:
            frame = int(round(float(_cmds.currentTime(query=True))))
        except Exception:
            frame = 0
        name = MPxImagePlane._file_for(str(refFileName), frame)
        return name if name and _os.path.exists(name) else ""

    def refreshImage(self):
        self._image_dirty = False
        self._refreshes += 1
        return None

    def setImageDirty(self):
        self._image_dirty = True
        return None


for _n in (
    "imageType", "imageName", "useFrameExtension", "frameExtension", "coverage", "coverageX", "coverageY",
    "coverageOrigin", "coverageOriginX", "coverageOriginY", "sourceTexture", "fit", "displayMode",
    "displayOnlyIfCurrent", "colorGain", "colorGainR", "colorGainG", "colorGainB", "colorOffset", "colorOffsetR",
    "colorOffsetG", "colorOffsetB", "alphaGain", "shadingSamplesOverride", "shadingSamples", "maxShadingSamples",
    "lockedToCamera", "depth", "squeezeCorrection", "size", "sizeX", "sizeY", "offset", "offsetX", "offsetY",
    "center", "centerX", "centerY", "centerZ", "width", "height", "visibleInReflections", "visibleInRefractions",
    "rotate", "alreadyPremult", "useDepthMap", "composite", "depthOversample", "separateDepth", "depthFile",
    "depthBias", "depthScale",
):
    setattr(MPxImagePlane, _n, _builtin_attr(_n))
del _n


class MPxAssembly(MPxNode):
    """The base of an assembly node: the representations a scene switches between and the edits kept for them."""

    def __init__(self):
        MPxNode.__init__(self)
        self._rep_namespace = ""
        self._active_rep = ""
        self._activating = False
        self._exist_in = True
        self._exist_out = True

    @staticmethod
    def className():
        return "MPxAssembly"

    def forceCache(self):
        return MDataBlock()

    def setDoNotWrite(self, flag):
        self._do_not_write = bool(flag)
        return None

    def doNotWrite(self, status=None):
        _status_out(status, MStatus.kSuccess)
        return bool(self._do_not_write)

    def setMPSafe(self, isMPSafe):
        return self._setMPSafe(isMPSafe)

    def type(self):
        return MPxNode.kAssembly

    def typeName(self):
        return MString("")

    def typeId(self):
        return MTypeId(0)

    def name(self):
        return MString("") if not getattr(self, "_node_id", 0) else MPxNode.name(self)

    def thisMObject(self):
        return MPxNode.thisMObject(self) if getattr(self, "_node_id", 0) else MObject()

    # The representations are the plug-in's own.

    def createRepresentation(self, input, type, representation, undoRedo=None):
        _fail("(kNotImplemented): MPxAssembly.createRepresentation must be implemented by the node")

    def getActive(self):
        _fail("(kNotImplemented): MPxAssembly.getActive must be implemented by the node")

    def getRepresentations(self):
        _fail("(kNotImplemented): MPxAssembly.getRepresentations must be implemented by the node")

    def getRepType(self, representation):
        _fail("(kNotImplemented): MPxAssembly.getRepType must be implemented by the node")

    def getRepLabel(self, representation):
        _fail("(kNotImplemented): MPxAssembly.getRepLabel must be implemented by the node")

    def repTypes(self):
        _fail("(kNotImplemented): MPxAssembly.repTypes must be implemented by the node")

    def deleteRepresentation(self, representation):
        _fail("(kNotImplemented): MPxAssembly.deleteRepresentation must be implemented by the node")

    def deleteAllRepresentations(self):
        _fail("(kNotImplemented): MPxAssembly.deleteAllRepresentations must be implemented by the node")

    def setRepName(self, representation, newName):
        _fail("(kNotImplemented): MPxAssembly.setRepName must be implemented by the node")

    def setRepLabel(self, representation, label):
        _fail("(kNotImplemented): MPxAssembly.setRepLabel must be implemented by the node")

    def activateRep(self, representation):
        _fail("(kNotImplemented): MPxAssembly.activateRep must be implemented by the node")

    # The activation sequence every assembly shares.

    def activate(self, representation):
        return self.performActivate(representation)

    def isActive(self, representation):
        return self._active_rep == str(representation)

    def performActivate(self, representation):
        if self._activating:
            return False
        self._activating = True
        try:
            activated = bool(self.activateRep(representation))
        finally:
            self._activating = False
        if activated:
            self._active_rep = str(representation)
            self.postActivateRep(representation)
        return activated

    def performInactivate(self):
        inactivated = bool(self.inactivateRep())
        if inactivated:
            self._active_rep = ""
        return inactivated

    def inactivateRep(self):
        return True

    def postActivateRep(self, representation):
        return None

    def activating(self):
        return self._activating

    def getRepNamespace(self):
        return MString(self._rep_namespace)

    def updateRepNamespace(self, repNamespace):
        self._rep_namespace = str(repNamespace)
        return None

    def supportsEdits(self):
        return False

    def supportsMemberChanges(self):
        return False

    def canRepApplyEdits(self, representation):
        return False

    def handlesAddEdits(self):
        return False

    def addEdits(self):
        return None

    def beforeSave(self):
        return None

    def postLoad(self):
        return None

    def memberAdded(self, member):
        return None

    def memberRemoved(self, member):
        return None

    def preApplyEdits(self):
        return None

    def preUnapplyEdits(self):
        return None

    def postApplyEdits(self):
        return None

    def postUnapplyEdits(self):
        return None

    def getInitialRep(self, assembly, hasInitialRep=None, status=None):
        if isinstance(hasInitialRep, list):
            hasInitialRep[:] = [False]
        return MString("")

    def setExistWithoutInConnections(self, flag):
        self._exist_in = bool(flag)
        return None

    def existWithoutInConnections(self, status=None):
        return self._exist_in

    def setExistWithoutOutConnections(self, flag):
        self._exist_out = bool(flag)
        return None

    def existWithoutOutConnections(self, status=None):
        return self._exist_out

    def _no_edit_store(self):
        _fail("(kFailure): The host keeps no assembly edit store")

    def addSetAttrEdit(self, targetAssembly, plugName, parameters, editData=None):
        return self._no_edit_store()

    def addConnectAttrEdit(self, targetAssembly, srcPlugName, dstPlugName, editData=None):
        return self._no_edit_store()

    def addDisconnectAttrEdit(self, targetAssembly, srcPlugName, dstPlugName, editData=None):
        return self._no_edit_store()

    def addDeleteAttrEdit(self, targetAssembly, nodeName, attributeName, editData=None):
        return self._no_edit_store()

    def addAddAttrEdit(self, targetAssembly, nodeName, longAttributeName, shortAttributeName, parameters, editData=None):
        return self._no_edit_store()

    def addParentEdit(self, targetAssembly, childNodeName, parentNodeName, parameters, editData=None):
        return self._no_edit_store()


# The 24 transform limits in MKiTransform::LimitType order: scale, shear, rotation, translation, each min then max.
_LIMIT_DEFAULTS = (
    [0.001, 1000.0, 0.001, 1000.0, 0.001, 1000.0]
    + [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0]
    + [-360.0, 360.0, -360.0, 360.0, -360.0, 360.0]
    + [-100000.0, 100000.0, -100000.0, 100000.0, -100000.0, 100000.0]
)


class _IterableEulerRotation(MEulerRotation):
    """The 1.0 Euler rotation walked as its three angles; the value class itself is another batch's."""

    def __iter__(self):
        return iter((self.x, self.y, self.z))

    def __len__(self):
        return 3


class MPxTransformationMatrix(MTransformationMatrix):
    """A transform's local matrix, built from its channels; a plug-in's own adds to asMatrix."""

    baseTransformationMatrixId = MTypeId(0x80000, 0)

    def __init__(self, *args):
        MTransformationMatrix.__init__(self, *args)

    @staticmethod
    def className():
        return "MPxTransformationMatrix"

    @staticmethod
    def creator():
        return MPxTransformationMatrix()

    def typeId(self):
        return MPxTransformationMatrix.baseTransformationMatrixId

    def copyValues(self, other):
        source = MTransformationMatrix(other)
        self.__dict__.update({k: (type(v)(v) if k.startswith("_") and not isinstance(v, (int, float, type(None))) else v)
                              for k, v in source.__dict__.items()})
        return None

    def translateTo(self, vector, space=MSpace.kTransform):
        self.setTranslation(vector, space)
        return None

    def translateBy(self, vector, space=MSpace.kTransform):
        MTransformationMatrix.translateBy(self, vector, space)
        return None

    def rotateTo(self, rot, space=MSpace.kTransform):
        self.setRotation(rot)
        return None

    def scaleTo(self, v, space=MSpace.kTransform):
        self.setScale(list(v), space)
        return None

    def shearTo(self, v, space=MSpace.kTransform):
        self.setShear(list(v), space)
        return None

    def setRotateOrientation(self, q, space=MSpace.kTransform, balance=True):
        self.setRotationOrientation(q)
        return None

    def rotateOrientation(self, space=MSpace.kTransform):
        return MQuaternion(self.rotationOrientation())

    def decomposeMatrix(self, m):
        MTransformationMatrix.__init__(self, m)
        return None

    def asTransformationMatrix(self):
        return MTransformationMatrix(self)

    def asScaleMatrixInverse(self):
        return MMatrix(self.asScaleMatrix()).inverse()

    def asRotateMatrixInverse(self):
        return MMatrix(self.asRotateMatrix()).inverse()

    def asInterpolationMatrix(self, toM, percent, rot, direction=0):
        p = float(percent)
        a = MTransformationMatrix(self)
        b = MTransformationMatrix(toM)
        ta = a.translation()
        tb = b.translation()
        sa = a.scale()
        sb = b.scale()
        out = MTransformationMatrix()
        out.setTranslation(MVector(ta[0] + (tb[0] - ta[0]) * p, ta[1] + (tb[1] - ta[1]) * p, ta[2] + (tb[2] - ta[2]) * p))
        out.setScale([sa[0] + (sb[0] - sa[0]) * p, sa[1] + (sb[1] - sa[1]) * p, sa[2] + (sb[2] - sa[2]) * p])
        if rot:
            out.setRotation(MQuaternion.slerp(a.rotation(), b.rotation(), p))
        else:
            out.setRotation(a.rotation())
        return out.asMatrix()

    def eulerRotateOrientation(self, space=MSpace.kTransform):
        e = _IterableEulerRotation(MQuaternion(self.rotationOrientation()).asEulerRotation())
        e.x = 0.0 if e.x == 0.0 else e.x
        e.y = 0.0 if e.y == 0.0 else e.y
        e.z = 0.0 if e.z == 0.0 else e.z
        return e

    def reverse(self):
        return MPxTransformationMatrix(self.asMatrixInverse())

    def transformBy(self, m):
        MTransformationMatrix.__init__(self, MMatrix(self.asMatrix()) * MMatrix(m))
        return self

    def setRotationOrder(self, order, preserve=True):
        if preserve:
            self.reorderRotation(int(order))
        else:
            self._order = int(order) - 1
            self._euler = None
        return None

    def unSquishIt(self):
        self.setShear([0.0, 0.0, 0.0])
        return None

    def unSquishMatrix(self):
        return MMatrix()

    @staticmethod
    def convertTransformationRotationOrder(order, status=None):
        _status_out(status, MStatus.kSuccess)
        return max(0, int(order) - 1)

    @staticmethod
    def convertEulerRotationOrder(order, status=None):
        _status_out(status, MStatus.kSuccess)
        return min(7, int(order) + 1)

    @staticmethod
    def convertRotationOrder(order, status=None):
        _status_out(status, MStatus.kSuccess)
        return max(0, int(order) - 1)


class MPxTransformationMatrixPreRotation(MPxTransformationMatrix):
    """A transformation matrix with a pre-rotation: the quaternion applied before the main rotation."""

    def __init__(self, *args):
        MPxTransformationMatrix.__init__(self, *args)

    def preRotation(self):
        return MQuaternion(self.rotation())


def _block_value(block, name, default):
    values = getattr(block, "_values", None)
    if values is None:
        values = block if isinstance(block, dict) else {}
    value = values.get(name)
    return default if value is None else value


class MPxTransform(MPxNode):
    """A transform of a plug-in's own: its channels live in the transformation matrix it computed with."""

    _non_affine = False
    _must_validate = set()

    def __init__(self, *args):
        MPxNode.__init__(self)
        self._xform = None
        self._limit_values = None
        self._dirty_sections = set()
        self._matrix_dirty = False

    def type(self):
        return MPxNode.kTransformNode

    def _matrix(self):
        if self._xform is None:
            self._xform = self.createTransformationMatrix()
        return self._xform

    def createTransformationMatrix(self):
        entry = _plugin_nodes().get(getattr(self, "_type_name", "")) or {}
        make = entry.get("matrix_creator") or entry.get("xform")
        return make() if make is not None else MPxTransformationMatrix()

    def computeLocalTransformation(self, xform, block):
        values = lambda n, d: _block_value(block, n, list(d))
        xform.setScalePivot(MPoint(values("scalePivot", (0, 0, 0))), MSpace.kTransform, False)
        xform.setScalePivotTranslation(MVector(values("scalePivotTranslate", (0, 0, 0))), MSpace.kTransform)
        xform.setRotatePivot(MPoint(values("rotatePivot", (0, 0, 0))), MSpace.kTransform, False)
        xform.setRotatePivotTranslation(MVector(values("rotatePivotTranslate", (0, 0, 0))), MSpace.kTransform)
        xform.setScale(values("scale", (1, 1, 1)), MSpace.kTransform)
        xform.setShear(values("shear", (0, 0, 0)), MSpace.kTransform)
        axis = values("rotateAxis", (0, 0, 0))
        xform.setRotationOrientation(MEulerRotation(axis[0], axis[1], axis[2]).asQuaternion())
        rot = values("rotate", (0, 0, 0))
        xform.setRotation(MEulerRotation(rot[0], rot[1], rot[2], int(_block_value(block, "rotateOrder", 0))))
        xform.setTranslation(MVector(values("translate", (0, 0, 0))), MSpace.kTransform)
        return None

    def _az_local_matrix(self, block):
        """The local matrix the host asks a transform for, from the matrix its channels make."""
        xform = self.createTransformationMatrix()
        self.computeLocalTransformation(xform, block)
        self._xform = xform
        return xform.asMatrix()

    def transformationMatrix(self):
        return MMatrix(self._matrix().asMatrix())

    def transformationMatrixPtr(self):
        return self._matrix()

    def resetTransformation(self, matrix=None):
        if matrix is not None:
            self._xform = self.createTransformationMatrix()
            self._xform.decomposeMatrix(MMatrix(matrix))
            return None
        self._xform = self.createTransformationMatrix()
        return None

    def updateMatrixAttrs(self, *args):
        obj = self.thisMObject()
        if obj is None or obj.isNull() or not obj.hasFn(MFn.kTransform):
            return None
        fn = MFnTransform(obj)
        xf = self._matrix()
        attr = next((a for a in args if isinstance(a, MObject) and getattr(a, "_kind", None) == "attr"), None)
        wanted = _attr_key(attr) if attr is not None else ""
        if not wanted or wanted in ("translate", "translateX", "translateY", "translateZ"):
            fn.setTranslation(MVector(xf.translation()))
        if not wanted or wanted in ("rotate", "rotateX", "rotateY", "rotateZ"):
            fn.setRotation(MEulerRotation(xf.eulerRotation()))
        if not wanted or wanted in ("scale", "scaleX", "scaleY", "scaleZ"):
            fn.setScale(MVector(*xf.scale()))
        if not wanted or wanted in ("shear", "shearXY", "shearXZ", "shearYZ"):
            fn.setShear(MVector(*xf.shear()))
        if not wanted or wanted == "rotatePivot":
            fn.setRotatePivot(xf.rotatePivot(), MSpace.kTransform, False)
        if not wanted or wanted == "scalePivot":
            fn.setScalePivot(xf.scalePivot(), MSpace.kTransform, False)
        if not wanted or wanted == "rotatePivotTranslate":
            fn.setRotatePivotTranslation(xf.rotatePivotTranslation())
        if not wanted or wanted == "scalePivotTranslate":
            fn.setScalePivotTranslation(xf.scalePivotTranslation())
        return None

    def isBounded(self):
        return False

    def boundingBox(self):
        return MBoundingBox()

    def treatAsTransform(self):
        return True

    def _space_and_status(self, args):
        space, status = MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif a is not None:
                status = a
        return space, status

    def getMatrix(self, *args):
        _, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MMatrix(self._matrix().asMatrix())

    def getMatrixInverse(self, *args):
        _, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MMatrix(self._matrix().asMatrixInverse())

    def getTranslation(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MVector(self._matrix().translation(space))

    def translateTo(self, vector, *args):
        space, _ = self._space_and_status(args)
        self._matrix().setTranslation(vector, space)
        return None

    def translateBy(self, vector, *args):
        space, _ = self._space_and_status(args)
        self._matrix().translateBy(vector, space)
        return None

    def getRotation(self, *args):
        _, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MQuaternion(self._matrix().rotation())

    def getEulerRotation(self, *args):
        _, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MEulerRotation(self._matrix().eulerRotation())

    def rotateTo(self, rotation, *args):
        self._matrix().setRotation(rotation)
        return None

    def rotateBy(self, rotation, *args):
        space, _ = self._space_and_status(args)
        self._matrix().rotateBy(rotation, space)
        return None

    def getScale(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MVector(*self._matrix().scale(space))

    def scaleTo(self, scale, *args):
        space, _ = self._space_and_status(args)
        self._matrix().setScale(list(scale), space)
        return None

    def scaleBy(self, scale, *args):
        space, _ = self._space_and_status(args)
        self._matrix().scaleBy(list(scale), space)
        return None

    def getShear(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MVector(*self._matrix().shear(space))

    def shearTo(self, shear, *args):
        space, _ = self._space_and_status(args)
        self._matrix().setShear(list(shear), space)
        return None

    def shearBy(self, shear, *args):
        space, _ = self._space_and_status(args)
        self._matrix().shearBy(list(shear), space)
        return None

    def getScalePivot(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MPoint(self._matrix().scalePivot(space))

    def getRotatePivot(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MPoint(self._matrix().rotatePivot(space))

    def getScalePivotTranslation(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MVector(self._matrix().scalePivotTranslation(space))

    def getRotatePivotTranslation(self, *args):
        space, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MVector(self._matrix().rotatePivotTranslation(space))

    @staticmethod
    def _pivot_args(args):
        space, balance = MSpace.kTransform, True
        for a in args:
            if isinstance(a, bool):
                balance = a
            elif isinstance(a, int):
                space = a
        return space, balance

    def setScalePivot(self, point, *args):
        space, balance = MPxTransform._pivot_args(args)
        self._matrix().setScalePivot(point, space, balance)
        return None

    def setRotatePivot(self, point, *args):
        space, balance = MPxTransform._pivot_args(args)
        self._matrix().setRotatePivot(point, space, balance)
        return None

    def setScalePivotTranslation(self, vector, *args):
        space, _ = self._space_and_status(args)
        self._matrix().setScalePivotTranslation(vector, space)
        return None

    def setRotatePivotTranslation(self, vector, *args):
        space, _ = self._space_and_status(args)
        self._matrix().setRotatePivotTranslation(vector, space)
        return None

    def getRotationOrder(self, *args):
        return self._matrix().rotationOrder()

    def setRotationOrder(self, order, reorder=True, *args):
        if reorder:
            self._matrix().reorderRotation(int(order))
        else:
            self._matrix()._order = int(order) - 1
            self._matrix()._euler = None
        return None

    def getRotateOrientation(self, *args):
        _, status = self._space_and_status(args)
        _status_out(status, MStatus.kSuccess)
        return MQuaternion(self._matrix().rotationOrientation())

    def setRotateOrientation(self, q, *args):
        self._matrix().setRotationOrientation(q)
        return None

    # The protected limit, lock, check-and-set and dirty calls of the reference. A limit clips a
    # proposed channel value to the enabled bounds, a lock lets a derived transform hold a channel
    # at the value it already had, and a check-and-set writes the kept value into the data block.
    # The base lock calls pass the proposed value through; a derived transform overrides them.

    def _limit_values_all(self):
        fn = self._limit_fn()
        if fn is not None:
            return fn._limit_state()
        return self._limit_state()

    @staticmethod
    def _clip3(value, state, base):
        n = len(_LIMIT_DEFAULTS)
        out = [float(value[0]), float(value[1]), float(value[2])]
        for i in range(3):
            low, high = base + 2 * i, base + 2 * i + 1
            if state[n + low] != 0.0 and out[i] < state[low]:
                out[i] = state[low]
            if state[n + high] != 0.0 and out[i] > state[high]:
                out[i] = state[high]
        return out

    def applyTranslationLimits(self, value, block, status=None):
        _status_out(status, MStatus.kSuccess)
        v = self._clip3(value, self._limit_values_all(), 18)
        return MVector(v[0], v[1], v[2])

    def applyTranslationLocks(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest)

    def applyRotationLimits(self, value, block, status=None):
        _status_out(status, MStatus.kSuccess)
        e = MEulerRotation(value)
        v = self._clip3((e.x, e.y, e.z), self._limit_values_all(), 12)
        return MEulerRotation(v[0], v[1], v[2], e.order)

    def applyRotationLocks(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MEulerRotation(toTest)

    def applyScaleLimits(self, value, block, status=None):
        _status_out(status, MStatus.kSuccess)
        v = self._clip3(value, self._limit_values_all(), 0)
        return MVector(v[0], v[1], v[2])

    def applyScaleLocks(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest)

    def applyShearLocks(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest)

    def applyRotateOrientationLocks(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MEulerRotation(toTest)

    def applyScaleLocksPivot(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest[0], toTest[1], toTest[2])

    def applyRotatePivotLocks(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest[0], toTest[1], toTest[2])

    def applyScaleLocksPivotTranslate(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest)

    def applyRotatePivotLocksTranslate(self, toTest, saved, status=None):
        _status_out(status, MStatus.kSuccess)
        return MVector(toTest)

    # The data block a check-and-set writes into; its channels hold the whole triple.

    @staticmethod
    def _set_block(block, name, values):
        data = [float(values[0]), float(values[1]), float(values[2])]
        store = getattr(block, "_values", None)
        if store is None:
            if isinstance(block, dict):
                block[name] = data
            return
        store[name] = data
        out = getattr(block, "_out", None)
        if isinstance(out, dict):
            out[name] = data

    @staticmethod
    def _plug_free(plug):
        if plug is None:
            return True
        free = getattr(plug, "isFreeToChange", None)
        if free is not None:
            try:
                return int(free()) == 0
            except Exception:
                pass
        locked = getattr(plug, "isLocked", None)
        if locked is not None:
            try:
                return not bool(locked())
            except Exception:
                pass
        return True

    def checkAndSetTranslation(self, block, plug, newT, space=MSpace.kTransform):
        saved = MVector(_block_value(block, "translate", (0.0, 0.0, 0.0)))
        value = self.applyTranslationLimits(MVector(newT), block)
        if self._plug_free(plug):
            value = self.applyTranslationLocks(value, saved)
        else:
            value = saved
        self._set_block(block, "translate", (value.x, value.y, value.z))
        return None

    def checkAndSetRotation(self, block, plug, newR, space=MSpace.kTransform):
        saved = MEulerRotation(_block_value(block, "rotate", (0.0, 0.0, 0.0)))
        value = self.applyRotationLimits(MEulerRotation(newR), block)
        if self._plug_free(plug):
            value = self.applyRotationLocks(value, saved)
        else:
            value = saved
        self._set_block(block, "rotate", (value.x, value.y, value.z))
        return None

    def checkAndSetScale(self, block, plug, newS, space=MSpace.kTransform):
        saved = MVector(_block_value(block, "scale", (1.0, 1.0, 1.0)))
        value = self.applyScaleLimits(MVector(newS), block)
        if self._plug_free(plug):
            value = self.applyScaleLocks(value, saved)
        else:
            value = saved
        self._set_block(block, "scale", (value.x, value.y, value.z))
        return None

    def checkAndSetShear(self, block, plug, newS, space=MSpace.kTransform):
        saved = MVector(_block_value(block, "shear", (0.0, 0.0, 0.0)))
        value = self.applyShearLocks(MVector(newS), saved)
        if not self._plug_free(plug):
            value = saved
        self._set_block(block, "shear", (value.x, value.y, value.z))
        return None

    def checkAndSetRotateOrientation(self, block, plug, newRO, space=MSpace.kTransform, balance=True):
        saved = MEulerRotation(_block_value(block, "rotateAxis", (0.0, 0.0, 0.0)))
        value = self.applyRotateOrientationLocks(MEulerRotation(newRO), saved)
        if not self._plug_free(plug):
            value = saved
        self._set_block(block, "rotateAxis", (value.x, value.y, value.z))
        if balance:
            held = MQuaternion(saved)
            axis = MQuaternion(value)
            rotation = MQuaternion(self._matrix().rotation())
            e = (axis.inverse() * held * rotation).asEulerRotation()
            self._set_block(block, "rotate", (e.x, e.y, e.z))
        return None

    def checkAndSetRotatePivot(self, block, plug, newRP, space=MSpace.kTransform, balance=True):
        saved = MPoint(_block_value(block, "rotatePivot", (0.0, 0.0, 0.0)))
        value = self.applyRotatePivotLocks(MPoint(newRP), saved)
        if not self._plug_free(plug):
            value = MVector(saved.x, saved.y, saved.z)
        self._set_block(block, "rotatePivot", (value.x, value.y, value.z))
        if balance:
            temp = MPxTransformationMatrix(self._matrix())
            temp.setRotatePivot(MPoint(value.x, value.y, value.z), space, True)
            t = temp.rotatePivotTranslation()
            self._set_block(block, "rotatePivotTranslate", (t.x, t.y, t.z))
        return None

    def checkAndSetScalePivot(self, block, plug, newSP, space=MSpace.kTransform, balance=True):
        saved = MPoint(_block_value(block, "scalePivot", (0.0, 0.0, 0.0)))
        value = self.applyScaleLocksPivot(MPoint(newSP), saved)
        if not self._plug_free(plug):
            value = MVector(saved.x, saved.y, saved.z)
        self._set_block(block, "scalePivot", (value.x, value.y, value.z))
        if balance:
            temp = MPxTransformationMatrix(self._matrix())
            temp.setScalePivot(MPoint(value.x, value.y, value.z), space, True)
            t = temp.scalePivotTranslation()
            self._set_block(block, "scalePivotTranslate", (t.x, t.y, t.z))
        return None

    def checkAndSetRotatePivotTranslation(self, block, plug, newPT, space=MSpace.kTransform):
        saved = MVector(_block_value(block, "rotatePivotTranslate", (0.0, 0.0, 0.0)))
        value = self.applyRotatePivotLocksTranslate(MVector(newPT), saved)
        if not self._plug_free(plug):
            value = saved
        self._set_block(block, "rotatePivotTranslate", (value.x, value.y, value.z))
        return None

    def checkAndSetScalePivotTranslation(self, block, plug, newPT, space=MSpace.kTransform):
        saved = MVector(_block_value(block, "scalePivotTranslate", (0.0, 0.0, 0.0)))
        value = self.applyScaleLocksPivotTranslate(MVector(newPT), saved)
        if not self._plug_free(plug):
            value = saved
        self._set_block(block, "scalePivotTranslate", (value.x, value.y, value.z))
        return None

    # Dirty calls: mark the part that has to be rebuilt, and the whole matrix when asked.

    @staticmethod
    def _same3(first, second, tolerance=1e-10):
        return (abs(float(first[0]) - float(second[0])) <= tolerance
                and abs(float(first[1]) - float(second[1])) <= tolerance
                and abs(float(first[2]) - float(second[2])) <= tolerance)

    def _mark_dirty(self, section):
        sections = getattr(self, "_dirty_sections", None)
        if sections is None:
            sections = self._dirty_sections = set()
        sections.add(section)
        return None

    def dirtyMatrix(self):
        self._matrix_dirty = True
        return self._mark_dirty("matrix")

    def dirtyTranslation(self, saved):
        if not self._same3(self._matrix().translation(), saved):
            self._mark_dirty("translation")
        return None

    def dirtyRotation(self, saved):
        current = MQuaternion(self._matrix().rotation())
        if not current.isEquivalent(MEulerRotation(saved).asQuaternion(), 1e-10):
            self._mark_dirty("rotation")
        return None

    def dirtyScale(self, saved):
        if not self._same3(self._matrix().scale(), saved):
            self._mark_dirty("scale")
        return None

    def dirtyShear(self, saved):
        if not self._same3(self._matrix().shear(), saved):
            self._mark_dirty("shear")
        return None

    def dirtyRotateOrientation(self, saved):
        current = MQuaternion(self._matrix().rotationOrientation())
        if not current.isEquivalent(MEulerRotation(saved).asQuaternion(), 1e-10):
            self._mark_dirty("rotateOrientation")
        return None

    def dirtyScalePivot(self, saved):
        if not self._same3(self._matrix().scalePivot(), saved):
            self._mark_dirty("scalePivot")
        return None

    def dirtyRotatePivot(self, saved):
        if not self._same3(self._matrix().rotatePivot(), saved):
            self._mark_dirty("rotatePivot")
        return None

    def dirtyScalePivotTranslation(self, saved):
        if not self._same3(self._matrix().scalePivotTranslation(), saved):
            self._mark_dirty("scalePivotTranslation")
        return None

    def dirtyRotatePivotTranslation(self, saved):
        if not self._same3(self._matrix().rotatePivotTranslation(), saved):
            self._mark_dirty("rotatePivotTranslation")
        return None

    # Limits.

    def _limit_fn(self):
        obj = self.thisMObject()
        if obj is not None and not obj.isNull() and obj.hasFn(MFn.kTransform):
            return MFnTransform(obj)
        return None

    @staticmethod
    def _limit_slot(kind):
        if not isinstance(kind, int) or isinstance(kind, bool) or not 0 <= kind < len(_LIMIT_DEFAULTS):
            _fail("(kInvalidParameter): Unknown transform limit type")
        return kind

    def _limit_state(self):
        if self._limit_values is None:
            self._limit_values = list(_LIMIT_DEFAULTS) + [0.0] * len(_LIMIT_DEFAULTS)
        return self._limit_values

    def clearLimits(self):
        fn = self._limit_fn()
        if fn is not None:
            fn.clearLimits()
        else:
            self._limit_values = list(_LIMIT_DEFAULTS) + [0.0] * len(_LIMIT_DEFAULTS)
        return None

    def isLimited(self, limit_type, status=None):
        _status_out(status, MStatus.kSuccess)
        slot = MPxTransform._limit_slot(limit_type)
        fn = self._limit_fn()
        if fn is not None:
            return fn.isLimited(limit_type)
        return self._limit_state()[len(_LIMIT_DEFAULTS) + slot] != 0.0

    def limitValue(self, limit_type, status=None):
        _status_out(status, MStatus.kSuccess)
        slot = MPxTransform._limit_slot(limit_type)
        fn = self._limit_fn()
        if fn is not None:
            return fn.limitValue(limit_type)
        return self._limit_state()[slot]

    def setLimit(self, limit_type, value):
        slot = MPxTransform._limit_slot(limit_type)
        fn = self._limit_fn()
        if fn is not None:
            fn.setLimit(limit_type, value)
        else:
            self._limit_state()[slot] = float(value)
        return None

    def enableLimit(self, limit_type, flag):
        slot = MPxTransform._limit_slot(limit_type)
        fn = self._limit_fn()
        if fn is not None:
            fn.enableLimit(limit_type, flag)
        else:
            self._limit_state()[len(_LIMIT_DEFAULTS) + slot] = 1.0 if flag else 0.0
        return None

    def validateAndSetValue(self, plug, handle, *args):
        if plug is None or handle is None:
            return 1
        try:
            plug.setMDataHandle(handle)
        except Exception:
            return 1
        return None

    def copyInternalData(self, other):
        source = getattr(other, "_xform", None)
        if source is not None:
            self._xform = MPxTransformationMatrix(source)
        self._limit_values = list(other._limit_values) if getattr(other, "_limit_values", None) is not None else None
        if isinstance(other, MPxNode):
            MPxNode.copyInternalData(self, other)
        return None

    @staticmethod
    def mustCallValidateAndSet(attribute):
        MPxTransform._must_validate.add(_attr_key(attribute))
        return None

    @staticmethod
    def setNonAffineMatricesEnabled(enabled):
        MPxTransform._non_affine = bool(enabled)
        return None

    @staticmethod
    def isNonAffineMatricesEnabled(status=None):
        _status_out(status, MStatus.kSuccess)
        return MPxTransform._non_affine

    @staticmethod
    def className():
        return "MPxTransform"


for _n in (
    "kAssembly", "kBlendShape", "kCameraSetNode", "kClientDeviceNode", "kConstraintNode", "kDeformerNode",
    "kDependNode", "kEmitterNode", "kFieldNode", "kFluidEmitterNode", "kGeometryFilter", "kHardwareShader",
    "kHwShaderNode", "kIkSolverNode", "kImagePlaneNode", "kLast", "kLocatorNode", "kManipContainer",
    "kManipulatorNode", "kMotionPathNode", "kObjectSet", "kParticleAttributeMapperNode", "kSkinCluster",
    "kSpringNode", "kSurfaceShape", "kThreadedDeviceNode", "kTransformNode", "kDefaultScheduling", "kParallel",
    "kSerial", "kGloballySerial", "kGloballySerialize", "kSerialize", "kUntrusted", "kEvaluatedDirectly",
    "kEvaluatedIndirectly", "kLeaveDirty", "kPostEvaluationTypeLast",
):
    setattr(MPxTransform, _n, getattr(MPxNode, _n))

for _n in (
    "translate", "translateX", "translateY", "translateZ", "rotate", "rotateX", "rotateY", "rotateZ", "rotateOrder",
    "scale", "scaleX", "scaleY", "scaleZ", "shear", "shearXY", "shearXZ", "shearYZ", "rotatePivot", "rotatePivotX",
    "rotatePivotY", "rotatePivotZ", "rotatePivotTranslate", "rotatePivotTranslateX", "rotatePivotTranslateY",
    "rotatePivotTranslateZ", "scalePivot", "scalePivotX", "scalePivotY", "scalePivotZ", "scalePivotTranslate",
    "scalePivotTranslateX", "scalePivotTranslateY", "scalePivotTranslateZ", "rotateAxis", "rotateAxisX",
    "rotateAxisY", "rotateAxisZ", "transMinusRotatePivot", "inheritsTransform", "displayHandle",
    "displayScalePivot", "displayRotatePivot", "displayLocalAxis", "selectHandle", "visibility", "matrix",
    "inverseMatrix", "worldMatrix", "worldInverseMatrix", "parentMatrix", "parentInverseMatrix", "xformMatrix",
    "rotationInterpolation", "dynamics", "showManipDefault", "specifiedManipLocation", "minTransLimit",
    "maxTransLimit", "minRotLimit", "maxRotLimit", "minScaleLimit", "maxScaleLimit", "boundingBox", "center",
    "instObjGroups", "intermediateObject", "isTemplated", "objectColor", "useObjectColor", "objectColorRGB",
):
    setattr(MPxTransform, _n, _builtin_attr(_n))
MPxTransform.nodeBoundingBox = _builtin_attr("boundingBox")
del _n


class MPxTransformPreRotation(MPxTransform):
    """A transform whose transformation matrix keeps a pre-rotation, as getPreRotation answers."""

    def __init__(self, *args):
        MPxTransform.__init__(self, *args)

    def createTransformationMatrix(self):
        return MPxTransformationMatrixPreRotation()

    def getPreRotation(self):
        return MQuaternion(self._matrix().preRotation())


def _mp_num(long, short, kind, default):
    return MFnNumericAttribute().create(long, short, kind, default)


def _mp_unit(long, short, kind, default=0.0):
    return MFnUnitAttribute().create(long, short, kind, default)


def _mp_enum(long, short, fields, default=0):
    fn = MFnEnumAttribute()
    made = fn.create(long, short, default)
    for i, name in enumerate(fields):
        fn.addField(name, i)
    return made


def _mp_message(long, short):
    return MFnMessageAttribute().create(long, short)


def _mp_matrix(long, short):
    return MFnMatrixAttribute().create(long, short)


def _mp_compound(long, short, children):
    fn = MFnCompoundAttribute()
    made = fn.create(long, short)
    for child in children:
        fn.addChild(child)
    return made


def _mp_data_value(data, name, short):
    values = getattr(data, "_values", None)
    if values is None:
        values = data if isinstance(data, dict) else {}
    for key in (name, short):
        if key in values:
            return values[key]
    return None


def _mp_curve(data):
    value = _mp_data_value(data, "pathGeometry", "pg")
    if value is None:
        return None
    if hasattr(value, "asMObject"):
        try:
            value = value.asMObject()
        except Exception:
            return None
    if isinstance(value, MDagPath):
        path = MDagPath(value)
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        if not path.hasFn(MFn.kNurbsCurve):
            return None
        return MFnNurbsCurve(path)
    if isinstance(value, MObject) and not value.isNull() and value.hasFn(MFn.kNurbsCurve):
        return MFnNurbsCurve(value)
    return None


def _mp_rotate(vector, axis, angle):
    """`vector` turned by `angle` radians about the unit `axis`."""
    if angle == 0.0:
        return MVector(vector)
    half = 0.5 * angle
    length = axis.length()
    if length == 0.0:
        return MVector(vector)
    ux = axis[0] / length * _math.sin(half)
    uy = axis[1] / length * _math.sin(half)
    uz = axis[2] / length * _math.sin(half)
    w = _math.cos(half)
    vx, vy, vz = vector[0], vector[1], vector[2]
    tx = 2.0 * (uy * vz - uz * vy)
    ty = 2.0 * (uz * vx - ux * vz)
    tz = 2.0 * (ux * vy - uy * vx)
    return MVector(vx + w * tx + (uy * tz - uz * ty), vy + w * ty + (uz * tx - ux * tz), vz + w * tz + (ux * ty - uy * tx))


class MPxMotionPathNode(MPxNode):
    """A motion path node's path frame, built from the block's pathGeometry."""

    kUpScene = 0
    kUpObject = 1
    kUpObjectRotation = 2
    kUpVector = 3
    kUpNormal = 4

    uValue = _mp_num("uValue", "u", MFnNumericData.kDouble, 0.0)
    frontTwist = _mp_unit("frontTwist", "ft", MFnUnitAttribute.kAngle)
    upTwist = _mp_unit("upTwist", "ut", MFnUnitAttribute.kAngle)
    sideTwist = _mp_unit("sideTwist", "st", MFnUnitAttribute.kAngle)
    flowNode = _mp_message("flowNode", "fn")
    pathGeometry = _mp_message("pathGeometry", "pg")
    positionMarkerTime = _mp_unit("positionMarkerTime", "pmt", MFnUnitAttribute.kTime)
    orientationMarkerTime = _mp_unit("orientationMarkerTime", "omt", MFnUnitAttribute.kTime)
    follow = _mp_num("follow", "fol", MFnNumericData.kBoolean, True)
    normal = _mp_num("normal", "n", MFnNumericData.k3Float, [0.0, 1.0, 0.0])
    inverseUp = _mp_num("inverseUp", "iu", MFnNumericData.kBoolean, False)
    inverseFront = _mp_num("inverseFront", "if", MFnNumericData.kBoolean, False)
    frontAxis = _mp_enum("frontAxis", "fa", ["x", "y", "z"], 1)
    upAxis = _mp_enum("upAxis", "ua", ["x", "y", "z"], 2)
    worldUpType = _mp_enum("worldUpType", "wut", ["scene", "object", "objectrotation", "vector", "normal"], 0)
    worldUpVector = _mp_num("worldUpVector", "wuv", MFnNumericData.k3Float, [0.0, 1.0, 0.0])
    worldUpMatrix = _mp_matrix("worldUpMatrix", "wum")
    bank = _mp_num("bank", "b", MFnNumericData.kBoolean, False)
    bankScale = _mp_num("bankScale", "bs", MFnNumericData.kDouble, 1.0)
    bankThreshold = _mp_num("bankThreshold", "bt", MFnNumericData.kDouble, 0.0)
    fractionMode = _mp_num("fractionMode", "fm", MFnNumericData.kBoolean, False)
    updateOrientationMarkers = _mp_num("updateOrientationMarkers", "uom", MFnNumericData.kBoolean, True)
    allCoordinates = MFnNumericAttribute().createPoint("allCoordinates", "ac")
    xCoordinate = _mp_num("xCoordinate", "xc", MFnNumericData.kDouble, 0.0)
    yCoordinate = _mp_num("yCoordinate", "yc", MFnNumericData.kDouble, 0.0)
    zCoordinate = _mp_num("zCoordinate", "zc", MFnNumericData.kDouble, 0.0)
    orientMatrix = _mp_matrix("orientMatrix", "om")
    rotateX = _mp_unit("rotateX", "rx", MFnUnitAttribute.kAngle)
    rotateY = _mp_unit("rotateY", "ry", MFnUnitAttribute.kAngle)
    rotateZ = _mp_unit("rotateZ", "rz", MFnUnitAttribute.kAngle)
    rotate = _mp_compound("rotate", "r", (rotateX, rotateY, rotateZ))
    rotateOrder = _mp_enum("rotateOrder", "ro", ["xyz", "yzx", "zxy", "xzy", "yxz", "zyx"], 0)

    def __init__(self):
        MPxNode.__init__(self)

    def type(self):
        return MPxNode.kMotionPathNode

    def _frame(self, data, f, worldUp=None):
        front = MVector(0.0, 0.0, 1.0)
        side = MVector(1.0, 0.0, 0.0)
        up = MVector(0.0, 1.0, 0.0)
        point = MPoint()
        curve = _mp_curve(data)
        if curve is not None:
            f = float(f)
            f = 0.0 if f < 0.0 else (1.0 if f > 1.0 else f)
            total = float(curve.length())
            param = float(curve.findParamFromLength(f * total))
            point = MPoint(curve.getPointAtParam(param))
            tangent = MVector(curve.tangent(param))
            if tangent.length() > 0.0:
                front = tangent.normal()
        world = MVector(worldUp) if worldUp is not None else MVector(0.0, 1.0, 0.0)
        if world.length() == 0.0:
            world = MVector(0.0, 1.0, 0.0)
        up = world - front * (world * front)
        if up.length() < 1e-8:
            fallback = MVector(0.0, 0.0, 1.0)
            up = fallback - front * (fallback * front)
        if up.length() < 1e-8:
            up = MVector(1.0, 0.0, 0.0)
        up = up.normal()
        side = (up ^ front).normal()
        return point, front, side, up

    @staticmethod
    def _copy_vector(out, value):
        if out is None:
            return
        out.x, out.y, out.z = float(value[0]), float(value[1]), float(value[2])
        if hasattr(out, "w"):
            out.w = float(value[3]) if len(value) > 3 else 1.0

    def position(self, data, f, status=None):
        point, _, _, _ = self._frame(data, f)
        return point

    def getVectors(self, data, f, front, side, up, worldUp=None):
        _, f0, s0, u0 = self._frame(data, f, worldUp)
        MPxMotionPathNode._copy_vector(front, f0)
        MPxMotionPathNode._copy_vector(side, s0)
        MPxMotionPathNode._copy_vector(up, u0)
        return None

    def banking(self, data, f, worldUp, bankScale, bankLimit, status=None):
        _, front, _, up = self._frame(data, f, worldUp)
        w = MVector(worldUp)
        w = w - front * (w * front)
        if w.length() < 1e-8:
            return MQuaternion()
        w = w.normal()
        cross = up ^ w
        angle = _math.atan2(cross * front, up * w) * float(bankScale)
        limit = abs(float(bankLimit))
        if limit > 0.0:
            angle = max(-limit, min(limit, angle))
        return MQuaternion(angle, front)

    def evaluatePath(self, data, u, uRange, wraparound, sideOffset, upOffset, follow, inverseFront, inverseUp,
                     frontAxis, upAxis, frontTwist, upTwist, sideTwist, bank, bankScale, bankLimit,
                     resultPosition, resultOrientation):
        span = float(uRange)
        f = 0.0 if span == 0.0 else float(u) / span
        if wraparound:
            f = self.wraparoundFractionalValue(f)
        point, front, side, up = self._frame(data, f)
        if not follow:
            front, side, up = MVector(0.0, 0.0, 1.0), MVector(1.0, 0.0, 0.0), MVector(0.0, 1.0, 0.0)
        if inverseFront:
            front = -front
        if inverseUp:
            up = -up
        point = point + side * float(sideOffset) + up * float(upOffset)
        if frontTwist:
            side = _mp_rotate(side, front, float(frontTwist))
            up = _mp_rotate(up, front, float(frontTwist))
        if upTwist:
            front = _mp_rotate(front, up, float(upTwist))
            side = _mp_rotate(side, up, float(upTwist))
        if sideTwist:
            front = _mp_rotate(front, side, float(sideTwist))
            up = _mp_rotate(up, side, float(sideTwist))
        if bank:
            q = self.banking(data, f, MVector(0.0, 1.0, 0.0), bankScale, bankLimit)
            axis = MVector(q.x, q.y, q.z)
            if axis.length() > 0.0:
                angle = 2.0 * _math.atan2(axis.length(), q.w)
                side = _mp_rotate(side, axis, angle)
                up = _mp_rotate(up, axis, angle)
        MPxMotionPathNode._copy_vector(resultPosition, point)
        matrix = self.matrix(front, side, up, int(frontAxis), int(upAxis))
        for r in range(4):
            for c in range(4):
                resultOrientation.setElement(r, c, matrix.getElement(r, c))
        return None

    def parametricToFractional(self, u, status=None):
        return float(u)

    def fractionalToParametric(self, f, status=None):
        return float(f)

    def wraparoundFractionalValue(self, f, status=None):
        f = float(f)
        if f < 0.0 or f > 1.0:
            return f - _math.floor(f)
        return f

    def matrix(self, front, side, up, frontAxisIdx=1, upAxisIdx=2, status=None):
        if frontAxisIdx == upAxisIdx or not 0 <= frontAxisIdx < 3 or not 0 <= upAxisIdx < 3:
            _fail("(kInvalidParameter): The front and up axes must be two different axes")
        rows = [None, None, None]
        f = MVector(front).normal()
        u = MVector(up)
        u = u - f * (u * f)
        if u.length() < 1e-8:
            fallback = MVector(1.0, 0.0, 0.0)
            u = fallback - f * (fallback * f)
        if u.length() < 1e-8:
            fallback = MVector(0.0, 0.0, 1.0)
            u = fallback - f * (fallback * f)
        u = u.normal()
        rows[int(frontAxisIdx)] = f
        rows[int(upAxisIdx)] = u
        free = 3 - int(frontAxisIdx) - int(upAxisIdx)
        cross = f ^ u if (frontAxisIdx, upAxisIdx, free) in ((1, 2, 0), (2, 0, 1), (0, 1, 2)) else u ^ f
        rows[free] = cross.normal()
        return MMatrix([
            rows[0][0], rows[0][1], rows[0][2], 0.0,
            rows[1][0], rows[1][1], rows[1][2], 0.0,
            rows[2][0], rows[2][1], rows[2][2], 0.0,
            0.0, 0.0, 0.0, 1.0,
        ])


class MPxMayaAsciiFilter(MPxFileTranslator):
    """A filter around the host's Maya ASCII reader and writer: a plug-in subclasses it to add text or skip lines."""

    def __init__(self, *args):
        self._file = MFileObject(args[0]) if args and isinstance(args[0], MFileObject) else MFileObject()

    @staticmethod
    def className():
        return "MPxMayaAsciiFilter"

    def haveReadMethod(self):
        return True

    def haveWriteMethod(self):
        return True

    def file(self):
        return self._file

    def reader(self, file, optionsString, mode):
        self._file = MFileObject(file)
        path = self._file.resolvedFullName() or self._file.rawFullName()
        if int(mode) == MPxFileTranslator.kImportAccessMode:
            _cmds.file(path, i=True, type="mayaAscii")
        elif int(mode) == MPxFileTranslator.kReferenceAccessMode:
            _cmds.file(path, r=True, type="mayaAscii")
        else:
            _cmds.file(path, o=True, type="mayaAscii")
        return None

    def writer(self, file, optionsString, mode):
        self._file = MFileObject(file)
        path = self._file.resolvedFullName() or self._file.rawFullName()
        if int(mode) == MPxFileTranslator.kSaveAccessMode:
            _cmds.file(rename=path)
            _cmds.file(save=True, type="mayaAscii")
        elif int(mode) in (MPxFileTranslator.kExportAccessMode, MPxFileTranslator.kExportActiveAccessMode):
            _cmds.file(path, es=True, type="mayaAscii")
        else:
            _cmds.file(path, ea=True, type="mayaAscii")
        return None

    def processReadOptions(self, optionsString):
        return None

    def processWriteOptions(self, optionsString):
        return None

    def writesRequirements(self):
        return True

    def writesMetadata(self):
        return True

    def writesCreateNode(self, node):
        return True

    def writesSetAttr(self, srcPlug):
        return True

    def writesConnectAttr(self, srcPlug, destPlug):
        return True

    def writesDisconnectAttr(self, srcPlug, destPlug):
        return True

    def writesParentNode(self, parent, child):
        return True

    def writesSelectNode(self, node):
        return True

    def writesFileReference(self, referenceFile):
        return True

    def writePostHeader(self, fileIO):
        return None

    def writePostRequires(self, fileIO):
        return None

    def writePreCreateNodesBlock(self, fileIO):
        return None

    def writePostCreateNodesBlock(self, fileIO):
        return None

    def writePreConnectAttrsBlock(self, fileIO):
        return None

    def writePostConnectAttrsBlock(self, fileIO):
        return None

    def writePreTrailer(self, fileIO):
        return None


# =====================================================================================================================
# Installing the MPx classes.
#
# The 1.0 module aztek.OpenAztekMPx is made of om1_mpx alone; this module may not edit it, so its classes are copied
# over it when it has loaded. The plug-in engine still in aztek.api.OpenAztek names a few MPx classes: with 1.0 the
# classes plug-ins derive from are these, so the engine's names are replaced with them too. That engine is the shared
# file change recorded for the orchestrator: its MPxNode, MPxCommand, MPxData, MPxFileTranslator and MPxSurfaceShape
# should come from the 1.0 module instead of being named in the 2.0 one.

_MPX_EXPORTS = (
    "MPxAnimCurveInterpolator", "MPxAssembly", "MPxAttributePatternFactory", "MPxBakeEngine",
    "MPxCacheConfigRuleFilter", "MPxCacheFormat", "MPxCameraSet", "MPxCommand", "MPxComponentShape",
    "MPxCustomEvaluator", "MPxData", "MPxEditData", "MPxFileResolver", "MPxFileTranslator", "MPxGeometryData",
    "MPxGeometryIterator", "MPxImageFile", "MPxImagePlane", "MPxMaterialInformation", "MPxMayaAsciiFilter",
    "MPxMayaAsciiFilterOutput", "MPxMotionPathNode", "MPxMultiPolyTweakUVCommand", "MPxNode", "MPxObjectSet",
    "MPxPolyTrg", "MPxPolyTweakUVCommand", "MPxRepresentation", "MPxSurfaceShape", "MPxTopologyEvaluator",
    "MPxTransform", "MPxTransformationMatrix", "MPxTransformationMatrixPreRotation", "MPxTransformPreRotation",
    # The registration function set a 1.0 plug-in uses is the 1.0 class too, not the 2.0-backed wrapper in om1_mpx.
    "MFnPlugin",
)

_ENGINE_EXPORTS = ("MPxNode", "MPxCommand", "MPxData", "MPxSurfaceShape", "MPxFileTranslator")


def _install_engine_classes():
    """The engine's MPx names are the 1.0 classes the plug-ins actually derive from."""
    module = _plugin_module()
    if module is None:
        return
    for name in _ENGINE_EXPORTS:
        try:
            setattr(module, name, globals()[name])
        except Exception:
            pass


def _install_mpx_classes(module):
    for name in _MPX_EXPORTS:
        setattr(module, name, globals()[name])


class _MPxSyncLoader:
    """Runs the modul's own loader, then copies the 1.0 MPx classes over it."""

    def __init__(self, inner):
        self._inner = inner

    def create_module(self, spec):
        return None

    def exec_module(self, module):
        self._inner.exec_module(module)
        _install_mpx_classes(module)


class _MPxSyncFinder:
    """Wraps the API importer's spec for aztek.OpenAztekMPx so the copy runs after its own sources."""

    def __init__(self, inner):
        self._inner = inner

    def find_spec(self, name, path=None, target=None):
        canon = _sys.modules.get("aztek.OpenAztekMPx")
        if name not in ("aztek.OpenAztekMPx", "maya.OpenMayaMPx"):
            return None
        spec = self._inner.find_spec(name, path, target)
        if spec is None:
            return None
        spec.loader = _MPxSyncLoader(spec.loader)
        return spec


import types as _types


class _MpxProxy(_types.ModuleType):
    """The OpenMayaMPx module while om1_mpx is still executing: its names, with the 1.0 classes on top."""

    def __init__(self, real):
        _types.ModuleType.__init__(self, real.__name__)
        self._real = real
        for key in ("__doc__", "__package__", "__loader__", "__spec__", "__file__"):
            if hasattr(real, key):
                setattr(self, key, getattr(real, key))

    def __getattr__(self, name):
        if name in _MPX_EXPORTS:
            return globals()[name]
        return getattr(self._real, name)

    def __dir__(self):
        names = set(dir(self._real))
        names.update(_MPX_EXPORTS)
        return sorted(names)


def _proxy_running_import():
    """om1_mpx is executing right now: hand the importer a module that already has the 1.0 classes."""
    real = _sys.modules.get("aztek.OpenAztekMPx")
    if real is None:
        return False
    proxy = _MpxProxy(real)
    for key, value in list(_sys.modules.items()):
        if value is real:
            _sys.modules[key] = proxy
            parent, _, leaf = key.rpartition(".")
            package = _sys.modules.get(parent)
            if package is not None:
                try:
                    setattr(package, leaf, proxy)
                except Exception:
                    pass
    return True


def _install_mpx():
    real = _sys.modules.get("aztek.OpenAztekMPx")
    if real is None:
        for finder in list(_sys.meta_path):
            if hasattr(finder, "SOURCES") and "aztek.OpenAztekMPx" in getattr(finder, "SOURCES", {}):
                if not any(isinstance(f, _MPxSyncFinder) for f in _sys.meta_path):
                    _sys.meta_path.insert(0, _MPxSyncFinder(finder))
                return
        return
    if hasattr(real, "MPxAnimCurveInterpolator"):
        _install_mpx_classes(real)
        return
    _proxy_running_import()


_install_engine_classes()
_install_mpx()
