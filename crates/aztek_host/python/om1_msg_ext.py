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


def _api(op, **kw):
    return _json.loads(_az.api(op, _json.dumps(kw)))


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
    def getConditionNames():
        return list(_cmds.scriptJob(listConditions=True) or [])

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

        record["jobs"] = _cmds.scriptJob(event=[name, fire])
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
