# aztek.api.OpenAztek, messages: MSceneMessage, MDGMessage, MDagMessage, MNodeMessage, MEventMessage, MModelMessage,
# MConditionMessage and MMessage, with MFileObject, MUuid and MCallbackIdArray; and, for OpenAztekAnim and OpenAztekUI,
# MAnimMessage with the keyframe deltas its callbacks are given, and MUiMessage. Each callback is a watch the host keeps (message.pywatch); the host calls the
# `message` hook with what happened, and the function is called as the reference's Python API calls it.
import itertools as _itertools
import os as _os
import time as _time


# ---------------------------------------------------------------------------------------------------------------------
# MFileObject


def _slashed(p):
    return str(p).replace("\\", "/")


def _dir_of(p):
    i = p.rfind("/")
    return "" if i < 0 else p[: i + 1]


def _base_of(p):
    return p[p.rfind("/") + 1 :]


class MFileObject:
    """A file name as the reference holds one: as written (raw), with its variables expanded, and as found (resolved)."""

    kNone = 1
    kExact = 2
    kDirMap = 4
    kReferenceMappings = 8
    kRelative = 16
    kBaseName = 32
    kInputFile = 54
    kInputReference = 62
    kStrict = 6

    def __init__(self, src=None):
        self._path = ""
        self._name = ""
        self._resolved = ""
        self._method = self.kNone
        if isinstance(src, MFileObject):
            self._path, self._name, self._resolved, self._method = src._path, src._name, src._resolved, src._method

    def _join(self, path, name):
        if not path:
            return name
        return path + name if path.endswith("/") else path + "/" + name

    def _expanded(self, name):
        return _os.path.expandvars(name)

    def _project_path(self, path):
        """A relative path as the current workspace expands it, or an absolute path unchanged."""
        try:
            return _cmds.workspace(expandName=path)
        except Exception:
            return _os.path.abspath(path)

    def setRawName(self, name):
        self._name = _slashed(name)
        self._resolved = ""
        return self

    def setRawPath(self, path):
        p = _slashed(path)
        if p and not p.endswith("/"):
            p += "/"
        self._path = p
        self._resolved = ""
        return self

    def setRawFullName(self, fullName):
        p = _slashed(fullName)
        cut = p.rfind("/")
        if cut >= 0:
            self._path = p[: cut + 1]
            self._name = p[cut + 1 :]
        else:
            self._name = p
        self._resolved = ""
        return self

    def setRawURI(self, uri):
        u = str(uri)
        return self.setRawFullName(u[7:] if u.startswith("file://") else u)

    def overrideResolvedFullName(self, fullName, reresolveType=False):
        self._resolved = _slashed(fullName)
        return self

    def rawName(self):
        return self._name

    def rawPath(self):
        return self._path

    def rawFullName(self):
        return self._path + self._name

    def rawURI(self):
        return "file://" + self.expandedFullName()

    def expandedPath(self):
        return self._expanded(self._path.split(":")[0])

    def expandedFullName(self):
        return self._join(self.expandedPath(), self._name)

    def resolvedFullName(self):
        if self._resolved:
            return self._resolved
        full = self.expandedFullName()
        if not full:
            return ""
        path = full if _os.path.isabs(full) else self._project_path(full)
        if self._method == self.kNone:
            return path
        return path if _os.path.isfile(path) else ""

    def resolvedName(self):
        return _base_of(self.resolvedFullName())

    def resolvedPath(self):
        return _dir_of(self.resolvedFullName())

    def pathCount(self):
        if self._path:
            return len(self._path.split(":"))
        return 1 if self._name else 0

    def ithPath(self, index):
        parts = self._path.split(":") if self._path else [""]
        return self._expanded(parts[index]) if 0 <= index < len(parts) else ""

    def ithFullName(self, index):
        return self._join(self.ithPath(index), self._name)

    def exists(self, index=None):
        if index is None:
            return _os.path.isfile(self.resolvedFullName())
        return _os.path.isfile(self.ithFullName(index))

    def isSet(self):
        return bool(self._path or self._name)

    def setResolveMethod(self, method):
        self._method = int(method)
        return self

    def resolveMethod(self):
        return self._method

    def setName(self, fileName):
        return self.setRawName(fileName)

    def setFullName(self, fileName):
        return self.setRawFullName(fileName)

    def name(self):
        return self.resolvedName()

    def path(self):
        return self.expandedPath()

    def fullName(self):
        return self.expandedFullName()

    @staticmethod
    def isAbsolutePath(fileName):
        p = _slashed(fileName)
        return p.startswith("/") or (len(p) > 2 and p[1] == ":" and p[2] in "/\\") or p.startswith("\\\\")

    @staticmethod
    def getResolvedFullName(rawFullName):
        f = MFileObject()
        f.setRawFullName(rawFullName)
        return f.resolvedFullName()

    def copy(self, src):
        self._path, self._name, self._resolved, self._method = src._path, src._name, src._resolved, src._method
        return self

    def __repr__(self):
        return "aztek.api.OpenAztek.MFileObject(%r)" % (self.rawFullName(),)


# ---------------------------------------------------------------------------------------------------------------------
# MUuid


class MUuid:
    def __init__(self, src=None):
        self._b = None
        if isinstance(src, MUuid):
            self._b = src._b
        elif isinstance(src, str):
            self._from_string(src)
        elif src is not None:
            b = bytes(bytearray(src))
            if len(b) != 16:
                _fail()
            self._b = b

    def _from_string(self, s):
        h = s.replace("-", "")
        try:
            b = bytes.fromhex(h)
        except ValueError:
            b = b""
        if len(b) != 16:
            _fail(message="Not a UUID: %s" % (s,))
        self._b = b

    def asString(self):
        if self._b is None:
            return ""
        h = self._b.hex().upper()
        return "%s-%s-%s-%s-%s" % (h[:8], h[8:12], h[12:16], h[16:20], h[20:])

    def generate(self):
        import uuid

        self._b = uuid.uuid4().bytes
        return self

    def valid(self):
        return self._b is not None

    def get(self, uuid):
        """Writes the sixteen bytes, zeroes for a uuid that was never made or generated."""
        data = self._b if self._b is not None else bytes(16)
        slot = getattr(uuid, "v", None)
        if isinstance(slot, list):
            while len(slot) < 16:
                slot.append(0)
            for i, byte in enumerate(data):
                slot[i] = int(byte)
            return None
        if hasattr(uuid, "__setitem__"):
            for i, byte in enumerate(data):
                uuid[i] = int(byte)
        return None

    def copy(self, src):
        self._b = src._b
        return self

    def __eq__(self, o):
        return isinstance(o, MUuid) and self._b == o._b

    def __ne__(self, o):
        return not self == o

    __hash__ = None

    def __str__(self):
        return self.asString()

    def __repr__(self):
        return "aztek.api.OpenAztek.MUuid(%r)" % (self.asString(),)


class MCallbackIdArray(MIntArray):
    pass


# ---------------------------------------------------------------------------------------------------------------------
# Callbacks

# id -> {"kind", "fn", "client", "node", "job", "v1"}
_msg_regs = {}
_msg_current = [0]
_event_ids = _itertools.count(1 << 41)
_user_events = {}
# Set by the 1.0 module: its classes for what callbacks are given, and its pointers for check callbacks' answers.
_MSG_TO1 = [None]
_MSG_PTR = [None]
_MSG_V1 = [False]


def _msg_add(kind, fn, client, watch, node=-1):
    if not callable(fn):
        _fail(message="The callback is not callable")
    w = dict(watch)
    w.setdefault("msg", -1)
    w.setdefault("node", -1)
    id = _api("message.pywatch", **w)
    _msg_regs[id] = {"kind": kind, "fn": fn, "client": client, "node": node, "job": None, "v1": _MSG_V1[0]}
    return id


def _msg_node(obj):
    if obj is None:
        return -1
    if isinstance(obj, MDagPath):
        obj = obj.node()
    return _check_node(obj)


def _msg_object(id):
    return _node_object(id) if isinstance(id, int) and id > 0 else MObject()


def _msg_path(id):
    return MDagPath._of(id) if isinstance(id, int) and id > 0 else MDagPath()


def _msg_plug(name):
    if not name:
        return MPlug()
    try:
        return MSelectionList().add(name).getPlug(0)
    except Exception:
        return MPlug()


def _msg_time(seconds):
    t = MTime(MTime(float(seconds), MTime.kSeconds).asUnits(MTime.uiUnit()), MTime.uiUnit())
    return t


def _msg_file(p):
    f = MFileObject()
    f.setRawFullName(p.get("file") or "")
    return f


def _msg_call(r, p):
    """Calls one callback with what the host sent; a check callback's answer as the host takes it."""
    kind, fn, cd = r["kind"], r["fn"], r["client"]
    v1 = r["v1"]
    to1 = _MSG_TO1[0] if v1 and _MSG_TO1[0] else (lambda x: x)
    if kind in ("basic", "event"):
        fn(cd)
    elif kind in ("check", "checkFile", "checkReference"):
        extra = []
        f = None
        if kind == "checkReference":
            extra.append(to1(_msg_object(p.get("node"))))
        if kind != "check":
            f = _msg_file(p)
            extra.append(to1(f))
        if v1:
            # 1.0: the answer is set through a pointer given first.
            ptr = _MSG_PTR[0]()
            fn(ptr, *(extra + [cd]))
            ok = bool(ptr.v[0]) if ptr.v else True
        else:
            got = fn(*(extra + [cd]))
            ok = True if got is None else bool(got)
        out = {"retCode": ok}
        if f is not None:
            out["file"] = f.rawFullName()
        return out
    elif kind == "strings":
        fn(to1(MStringArray(p.get("strings") or [])) if v1 else list(p.get("strings") or []), cd)
    elif kind == "reference":
        fn(to1(_msg_object(p.get("node"))), to1(_msg_file(p)), cd)
    elif kind == "twoStrings":
        s = p.get("strings") or ["", ""]
        fn(s[0], s[1], cd)
    elif kind == "time":
        fn(to1(_msg_time(p.get("time", 0.0))), cd)
    elif kind == "node":
        fn(to1(_msg_object(p.get("node"))), cd)
    elif kind == "plugs":
        fn(to1(_msg_plug(p.get("src"))), to1(_msg_plug(p.get("dst"))), bool(p.get("made")), cd)
    elif kind == "parentChild":
        fn(to1(_msg_path(p.get("child"))), to1(_msg_path(p.get("parent"))), cd)
    elif kind == "msgParentChild":
        fn(p.get("msg", -1), to1(_msg_path(p.get("child"))), to1(_msg_path(p.get("parent"))), cd)
    elif kind == "matrix":
        fn(to1(_msg_object(p.get("node"))), p.get("flags", 0), cd)
    elif kind == "attr2":
        fn(p.get("msg", 0), to1(_msg_plug(p.get("plug"))), to1(_msg_plug(p.get("other"))), cd)
    elif kind == "attr1":
        fn(p.get("msg", 0), to1(_msg_plug(p.get("plug"))), cd)
    elif kind == "nodePlug":
        fn(to1(_msg_object(p.get("node"))), to1(_msg_plug(p.get("plug"))), cd)
    elif kind == "nodeString":
        fn(to1(_msg_object(p.get("node"))), p.get("old", ""), cd)
    elif kind == "nodeUuid":
        fn(to1(_msg_object(p.get("node"))), MUuid(p.get("uuid") or None) if p.get("uuid") else MUuid(), cd)
    elif kind == "nodeModifier":
        mod = MDGModifier()
        fn(to1(_msg_object(p.get("node"))), to1(mod), cd)
        mod.doIt()
    elif kind == "modifier":
        mod = MDGModifier()
        fn(to1(mod), cd)
        mod.doIt()
    elif kind == "animCurves":
        fn(to1(MObjectArray([_msg_object(n) for n in p.get("nodes") or []])), cd)
    elif kind == "keyDeltas":
        fn(to1(MObjectArray([_key_delta(d) for d in p.get("deltas") or []])), cd)
    elif kind == "panel":
        fn(p.get("panel", ""), cd)
    return None


def _hook_message(self, id, payload):
    r = _msg_regs.get(id)
    if r is None or r["fn"] is None:
        return ""
    was = _msg_current[0]
    _msg_current[0] = id
    try:
        out = _msg_call(r, _json.loads(payload or "{}"))
        return _json.dumps(out) if out is not None else ""
    except Exception as e:
        _show_traceback(e)
        _az.write("# Error: %s: %s #" % (type(e).__name__, e), 2)
        return ""
    finally:
        _msg_current[0] = was
        _sys.stdout.flush()


_Hooks.message = _hook_message


class MMessage:
    kDefaultAction = 0
    kDoNotDoAction = 1
    kDoAction = 2

    @staticmethod
    def removeCallback(id):
        r = _msg_regs.pop(int(id), None)
        if r is None:
            _fail(message="No such callback")
        if r["job"] is not None:
            for job in r["job"] if isinstance(r["job"], list) else [r["job"]]:
                try:
                    _cmds.scriptJob(kill=job, force=True)
                except Exception:
                    pass
        elif not r.get("local"):
            _api("message.unwatch", callback=int(id))
        if r["kind"] == "userEvent":
            del _user_events[r["event"]][int(id)]
        # A callback may remove itself while it runs.
        r["fn"] = None

    @staticmethod
    def removeCallbacks(ids):
        for id in list(ids):
            MMessage.removeCallback(id)

    @staticmethod
    def currentCallbackId():
        return _msg_current[0]

    @staticmethod
    def nodeCallbacks(node):
        n = _msg_node(node)
        mine = [i for i in _api("message.nodeCallbacks", id=n) if i in _msg_regs]
        local = [i for i, r in _msg_regs.items() if r.get("local") and r.get("node", -1) == n]
        for i in local:
            if i not in mine:
                mine.append(i)
        return MCallbackIdArray(mine)

    @staticmethod
    def registeringCallableScript():
        return _msg_registering_script[0]

    @staticmethod
    def setRegisteringCallableScript():
        _msg_registering_script[0] = True
        return None

    @staticmethod
    def stopRegisteringCallableScript():
        _msg_registering_script[0] = False
        return None


# Whether callbacks are being made on behalf of a callable script, as some scripts ask before registering one.
_msg_registering_script = [False]


def _scene_add(kind):
    def add(msg, function, clientData=None):
        return _msg_add(kind, function, clientData, {"kind": "scene", "msg": int(msg)})

    return staticmethod(add)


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
    kBeforeCreateReferenceCheck = 39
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

    addCallback = _scene_add("basic")
    addCheckCallback = _scene_add("check")
    addCheckFileCallback = _scene_add("checkFile")
    addStringArrayCallback = _scene_add("strings")
    addReferenceCallback = _scene_add("reference")
    addCheckReferenceCallback = _scene_add("checkReference")

    @staticmethod
    def addConnectionFailedCallback(function, clientData=None):
        return _msg_add("connFail", function, clientData, {"kind": "connectionFailed"})

    @staticmethod
    def addNamespaceRenamedCallback(function, clientData=None):
        return _msg_add("twoStrings", function, clientData, {"kind": "namespaceRenamed"})


class MDGMessage(MMessage):
    @staticmethod
    def addTimeChangeCallback(function, clientData=None):
        return _msg_add("time", function, clientData, {"kind": "time", "msg": 0})

    @staticmethod
    def addDelayedTimeChangeCallback(function, clientData=None):
        return _msg_add("time", function, clientData, {"kind": "time", "msg": 1})

    @staticmethod
    def addDelayedTimeChangeRunupCallback(function, clientData=None):
        return _msg_add("time", function, clientData, {"kind": "time", "msg": 2})

    @staticmethod
    def addForceUpdateCallback(function, clientData=None):
        return _msg_add("time", function, clientData, {"kind": "time", "msg": 3})

    @staticmethod
    def addNodeAddedCallback(function, nodeType="dependNode", clientData=None):
        return _msg_add("node", function, clientData, {"kind": "nodeAdded", "type": nodeType})

    @staticmethod
    def addNodeRemovedCallback(function, nodeType="dependNode", clientData=None):
        return _msg_add("node", function, clientData, {"kind": "nodeRemoved", "type": nodeType})

    @staticmethod
    def addConnectionCallback(function, clientData=None):
        return _msg_add("plugs", function, clientData, {"kind": "connection"})

    @staticmethod
    def addPreConnectionCallback(function, clientData=None):
        return _msg_add("plugs", function, clientData, {"kind": "preConnection"})

    @staticmethod
    def addNodeChangeUuidCheckCallback(function, clientData=None):
        return _msg_add("uuidCheck", function, clientData, {"kind": "uuidCheck"})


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
    def _add(msg, node, kind, function, clientData):
        n = _msg_node(node) if node is not None else -1
        return _msg_add(kind, function, clientData, {"kind": "dag", "msg": msg, "node": n}, n)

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
        n = _msg_node(node)
        return _msg_add("matrix", function, clientData, {"kind": "matrix", "node": n}, n)

    @staticmethod
    def addWorldMatrixModifiedCallback(node, function, clientData=None):
        n = _msg_node(node)
        return _msg_add("matrix", function, clientData, {"kind": "worldMatrix", "node": n}, n)


def _node_add(what, kind):
    def add(node, function, clientData=None):
        n = _msg_node(node)
        return _msg_add(kind, function, clientData, {"kind": what, "node": n}, n)

    return staticmethod(add)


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

    addAttributeChangedCallback = _node_add("attributeChanged", "attr2")
    addAttributeAddedOrRemovedCallback = _node_add("attributeAddedOrRemoved", "attr1")
    addNodeDirtyCallback = _node_add("dirty", "node")
    addNodeDirtyPlugCallback = _node_add("dirtyPlug", "nodePlug")
    addNameChangedCallback = _node_add("nameChanged", "nodeString")
    addUuidChangedCallback = _node_add("uuidChanged", "nodeUuid")
    addNodeAboutToDeleteCallback = _node_add("aboutToDelete", "nodeModifier")
    addNodePreRemovalCallback = _node_add("preRemoval", "node")
    addNodeDestroyedCallback = _node_add("destroyed", "basic")

    @staticmethod
    def addKeyableChangeOverride(plug, function, clientData=None):
        n = _check_node(plug.node())
        return _msg_add("keyable", function, clientData, {"kind": "keyableOverride", "node": n}, n)


class MObjectSetMessage(MMessage):
    """The set-membership callback. The host has no set-member change feed, so the callback is held against the set
    node and can be removed, and is never called."""

    @staticmethod
    def addSetMembersModifiedCallback(node, function, clientData=None):
        n = _msg_node(node)
        id = _local_callback("setMembersModified", function, clientData)
        _msg_regs[id]["node"] = n
        return id

    @staticmethod
    def className():
        return "MObjectSetMessage"


class MPaintMessage(MMessage):
    """The vertex-colour callback. The host has no paint or vertex-colour change feed, so the callback is held and
    can be removed, and is never called."""

    @staticmethod
    def addVertexColorCallback(function, clientData=None):
        return _local_callback("vertexColor", function, clientData)

    @staticmethod
    def className():
        return "MPaintMessage"


class MEventMessage(MMessage):
    @staticmethod
    def addEventCallback(eventName, function, clientData=None):
        if not callable(function):
            _fail(message="The callback is not callable")
        id = next(_event_ids)
        r = {"kind": "event", "fn": function, "client": clientData, "node": -1, "job": None, "v1": _MSG_V1[0]}

        def fire():
            if r["fn"] is None:
                return
            was = _msg_current[0]
            _msg_current[0] = id
            try:
                r["fn"](clientData)
            finally:
                _msg_current[0] = was

        r["job"] = _cmds.scriptJob(event=[eventName, fire])
        _msg_regs[id] = r
        return id

    @staticmethod
    def getEventNames():
        return list(_cmds.scriptJob(listEvents=True) or [])


class MUserEventMessage(MMessage):
    @staticmethod
    def registerUserEvent(eventName):
        if not isinstance(eventName, str) or not eventName:
            _fail(message="A user event name must be a non-empty string")
        if eventName in _user_events:
            _fail("kFailure", "The user event is already registered")
        _user_events[eventName] = {}

    @staticmethod
    def isUserEvent(eventName):
        return eventName in _user_events

    @staticmethod
    def deregisterUserEvent(eventName):
        if eventName not in _user_events:
            _fail("kFailure", "No such user event")
        MMessage.removeCallbacks(_user_events[eventName])
        del _user_events[eventName]

    @staticmethod
    def addUserEventCallback(eventName, function, clientData=None):
        if eventName not in _user_events:
            _fail("kUnknownParameter", "No such user event")
        id = _local_callback("userEvent", function, clientData)
        _msg_regs[id]["event"] = eventName
        _user_events[eventName][id] = None
        return id

    @staticmethod
    def postUserEvent(eventName, clientData=None):
        if eventName not in _user_events:
            _fail("kFailure", "No such user event")
        for id in tuple(_user_events[eventName]):
            callback = _msg_regs.get(id)
            if callback is None:
                continue
            was = _msg_current[0]
            _msg_current[0] = id
            try:
                callback["fn"](callback["client"] if clientData is None else clientData)
            finally:
                _msg_current[0] = was

    @staticmethod
    def className():
        return "MUserEventMessage"


def _msg_v1(cls, name, base=None):
    """The 1.0 class: the same calls, its callbacks given 1.0 values and check answers through a pointer."""

    def wrap(f):
        def call(*a, **k):
            _MSG_V1[0] = True
            try:
                return f(*a, **k)
            finally:
                _MSG_V1[0] = False

        return staticmethod(call)

    ns = {}
    for k in dir(cls):
        if k.startswith("add"):
            ns[k] = wrap(getattr(cls, k))
        elif base is not None and k == "className":
            ns[k] = staticmethod(getattr(cls, k))
    return type(name, (base or cls,), ns)


def _job_callback(kind, function, clientData, jobs):
    """A callback the host's scriptJobs call: `jobs` makes them from the function that calls it."""
    if not callable(function):
        _fail(message="The callback is not callable")
    id = next(_event_ids)
    r = {"kind": kind, "fn": function, "client": clientData, "node": -1, "job": None, "v1": _MSG_V1[0]}

    def fire(*args):
        if r["fn"] is None:
            return
        was = _msg_current[0]
        _msg_current[0] = id
        try:
            r["fn"](*(args + (clientData,)))
        finally:
            _msg_current[0] = was

    r["job"] = jobs(fire)
    _msg_regs[id] = r
    return id


def _local_callback(kind, function, clientData, node=-1):
    """A callback the reference may call that nothing here does: held, so it can be removed, and never called."""
    if not callable(function):
        _fail(message="The callback is not callable")
    id = next(_event_ids)
    _msg_regs[id] = {"kind": kind, "fn": function, "client": clientData, "node": node, "job": None, "v1": _MSG_V1[0], "local": True}
    return id


class MModelMessage(MMessage):
    kActiveListModified = 0

    @staticmethod
    def addCallback(message, function, clientData=None):
        if int(message) != MModelMessage.kActiveListModified:
            _fail(message="(kInvalidParameter): no such model message")
        return _job_callback("event", function, clientData, lambda fire: _cmds.scriptJob(event=["SelectionChanged", fire]))

    @staticmethod
    def addBeforeDuplicateCallback(function, clientData=None):
        return _msg_add("basic", function, clientData, {"kind": "beforeDuplicate"})

    @staticmethod
    def addAfterDuplicateCallback(function, clientData=None):
        return _msg_add("basic", function, clientData, {"kind": "afterDuplicate"})

    @staticmethod
    def className():
        return "MModelMessage"

    @staticmethod
    def _node_watch(kind, dagNode, function, clientData):
        target = _msg_node(dagNode)

        def filtered(node, cd):
            if getattr(node, "_id", None) == target:
                function(node, cd)

        return _msg_add("node", filtered, clientData, {"kind": kind}, -1)

    @staticmethod
    def addNodeAddedToModelCallback(dagNode, function, clientData=None):
        return MModelMessage._node_watch("nodeAdded", dagNode, function, clientData)

    @staticmethod
    def addNodeRemovedFromModelCallback(dagNode, function, clientData=None):
        return MModelMessage._node_watch("nodeRemoved", dagNode, function, clientData)


_poly_deleted_id = [0]


class MPolyMessage(MMessage):
    """The polygon messages: a component id or the topology changed, a UV set or a colour set came or went. The host
    keeps no polygon change feed, so the callbacks are held and can be removed but are not called."""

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
    def className():
        return "MPolyMessage"

    @staticmethod
    def _node(node):
        n = _msg_node(node)
        if not _api("node.exists", id=n):
            _fail(message="(kInvalidParameter): Object does not exist")
        return n

    @staticmethod
    def addPolyComponentIdChangedCallback(node, wantIdModifications, count, function, clientData=None):
        MPolyMessage._node(node)
        return _local_callback("polyComponentIdChanged", function, clientData)

    @staticmethod
    def addPolyTopologyChangedCallback(node, function, clientData=None):
        MPolyMessage._node(node)
        return _local_callback("polyTopologyChanged", function, clientData)

    @staticmethod
    def addUVSetChangedCallback(node, function, clientData=None):
        MPolyMessage._node(node)
        return _local_callback("polyUVSetChanged", function, clientData)

    @staticmethod
    def addColorSetChangedCallback(node, function, clientData=None):
        MPolyMessage._node(node)
        return _local_callback("polyColorSetChanged", function, clientData)

    @staticmethod
    def deletedId():
        """The id the last deleted element had; the host reports none, so this is zero."""
        return _poly_deleted_id[0]


class MCameraMessage(MMessage):
    """The camera manipulation messages. The host has no camera-manipulation feed, so the callbacks are held, can be
    removed and validate the node they are given, but are never called."""

    @staticmethod
    def className():
        return "MCameraMessage"

    @staticmethod
    def _node(node):
        n = _msg_node(node)
        if not _api("node.exists", id=n):
            _fail(message="(kInvalidParameter): Object does not exist")
        return n

    @staticmethod
    def addBeginManipulationCallback(node, function, clientData=None):
        MCameraMessage._node(node)
        return _local_callback("cameraBeginManipulation", function, clientData)

    @staticmethod
    def addEndManipulationCallback(node, function, clientData=None):
        MCameraMessage._node(node)
        return _local_callback("cameraEndManipulation", function, clientData)


class MTimerMessage(MMessage):
    """A callback that fires at idle once its period has elapsed. The host has no separate timer thread, so the
    callback is driven by its idle event: a script that waits calls the idle queue, as batch does after each command
    and a window does every pass of its event loop."""

    _sleep = [None]

    @staticmethod
    def className():
        return "MTimerMessage"

    @staticmethod
    def addTimerCallback(period, function, clientData=None):
        if not callable(function):
            _fail(message="(kInvalidParameter): The callback is not callable")
        seconds = float(period)
        if seconds < 0:
            _fail(message="(kInvalidParameter): The period cannot be negative")
        id = next(_event_ids)
        start = _time.monotonic()
        state = {"last": start}
        r = {"kind": "timer", "fn": function, "client": clientData, "node": -1, "job": None, "v1": _MSG_V1[0]}

        def fire():
            if r["fn"] is None:
                return
            now = _time.monotonic()
            since = now - state["last"]
            if since < seconds:
                return
            state["last"] = now
            was = _msg_current[0]
            _msg_current[0] = id
            try:
                r["fn"](now - start, since, clientData)
            finally:
                _msg_current[0] = was

        r["job"] = _cmds.scriptJob(event=["idle", fire])
        _msg_regs[id] = r
        return id

    @staticmethod
    def setSleepCallback(sleepFunc):
        if sleepFunc is not None and not callable(sleepFunc):
            _fail(message="(kInvalidParameter): The sleep callback is not callable")
        MTimerMessage._sleep[0] = sleepFunc
        return None

    @staticmethod
    def sleepCallback():
        return MTimerMessage._sleep[0]


class MConditionMessage(MMessage):
    @staticmethod
    def addConditionCallback(condition, function, clientData=None):
        name = str(condition)
        if name not in MConditionMessage.getConditionNames():
            _fail(message="(kInvalidParameter): no condition named %s" % name)

        def jobs(fire):
            return [
                _cmds.scriptJob(conditionTrue=[name, lambda: fire(True)]),
                _cmds.scriptJob(conditionFalse=[name, lambda: fire(False)]),
            ]

        return _job_callback("condition", function, clientData, jobs)

    @staticmethod
    def getConditionNames(names=None):
        values = list(_cmds.scriptJob(listConditions=True) or [])
        if names is None:
            return values
        names[:] = values
        return None

    @staticmethod
    def getConditionState(condition):
        return bool(_cmds.isTrue(str(condition)))

    @staticmethod
    def className():
        return "MConditionMessage"


class MLockMessage(MMessage):
    """Node, DAG and plug lock queries. The host sends no lock query, so a callback is held for the object it was given,
    can be removed, and is not called: the edit or lock the caller asks about proceeds as if it had no callback."""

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
        n = _msg_node(node)
        return _local_callback("nodeLockQuery", function, clientData, n)

    @staticmethod
    def setNodeLockDAGQueryCallback(path, function, clientData=None):
        if not isinstance(path, MDagPath) or not path.isValid():
            _fail(message="(kInvalidParameter): The DAG path is not valid")
        return _local_callback("dagLockQuery", function, clientData, _msg_node(path))

    @staticmethod
    def setPlugLockQueryCallback(plugOrNode, function, clientData=None):
        if isinstance(plugOrNode, MPlug):
            if plugOrNode.isNull():
                _fail(message="(kInvalidParameter): The plug is null")
            return _local_callback("plugLockQuery", function, clientData, _msg_node(plugOrNode.node()))
        return _local_callback("plugLockQuery", function, clientData, _msg_node(plugOrNode))

    @staticmethod
    def className():
        return "MLockMessage"



class MContainerMessage(MMessage):
    """A container's published and bound attributes. The host sends no container event, so the callbacks are held with
    a valid id, can be removed, and are not called."""

    @staticmethod
    def addPublishAttrCallback(function, clientData=None):
        return _local_callback("containerPublish", function, clientData)

    @staticmethod
    def addBoundAttrCallback(function, clientData=None):
        return _local_callback("containerBound", function, clientData)

    @staticmethod
    def className():
        return "MContainerMessage"



class MCommandMessage(MMessage):
    """Command echo, command output, output filtering and procedure callbacks. The host keeps no command-output feed,
    so the callbacks are held with a valid id, can be removed, and are not called."""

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
        return _local_callback("command", function, clientData)

    @staticmethod
    def addCommandOutputCallback(function, clientData=None):
        return _local_callback("commandOutput", function, clientData)

    @staticmethod
    def addCommandOutputFilterCallback(function, clientData=None):
        return _local_callback("commandOutputFilter", function, clientData)

    @staticmethod
    def addProcCallback(function, clientData=None):
        return _local_callback("commandProc", function, clientData)

    @staticmethod
    def className():
        return "MCommandMessage"



class MCameraSetMessage(MMessage):
    """A camera set's layers and the camera behind a layer. The host sends no camera-set event, so the callbacks are
    held with a valid id, can be removed, and are not called."""

    @staticmethod
    def addCameraLayerCallback(function, clientData=None):
        return _local_callback("cameraLayer", function, clientData)

    @staticmethod
    def addCameraChangedCallback(function, clientData=None):
        return _local_callback("cameraChanged", function, clientData)

    @staticmethod
    def className():
        return "MCameraSetMessage"



# ---------------------------------------------------------------------------------------------------------------------
# MAnimMessage and the keyframe deltas


def _key_delta(d):
    """A keyframe delta as an object the MFnKeyframeDelta function sets read."""
    o = MObject()
    o._kind = "data"
    o._fn = {
        "move": MFn.kKeyframeDeltaMove,
        "addRemove": MFn.kKeyframeDeltaAddRemove,
        "tangent": MFn.kKeyframeDeltaTangent,
        "breakdown": MFn.kKeyframeDeltaBreakdown,
    }.get(d.get("type"), MFn.kKeyframeDelta)
    o._data = dict(d)
    return o


class _MAnimMessage(MMessage):
    @staticmethod
    def addAnimCurveEditedCallback(function, clientData=None):
        return _msg_add("animCurves", function, clientData, {"kind": "animCurveEdited"})

    @staticmethod
    def addAnimKeyframeEditedCallback(function, clientData=None):
        return _msg_add("keyDeltas", function, clientData, {"kind": "animKeyframeEdited"})

    @staticmethod
    def addNodeAnimKeyframeEditedCallback(animNode, function, clientData=None):
        n = _msg_node(animNode)
        return _msg_add("keyDeltas", function, clientData, {"kind": "animKeyframeEdited", "node": n}, n)

    @staticmethod
    def addAnimKeyframeEditCheckCallback(function, clientData=None):
        return _local_callback("check", function, clientData)

    @staticmethod
    def addPreBakeResultsCallback(function, clientData=None):
        return _local_callback("plugsModifier", function, clientData)

    @staticmethod
    def addPostBakeResultsCallback(function, clientData=None):
        return _local_callback("plugsModifier", function, clientData)

    @staticmethod
    def addDisableImplicitControlCallback(function, clientData=None):
        return _local_callback("plugsModifier", function, clientData)

    @staticmethod
    def flushAnimKeyframeEditedCallbacks():
        """Keyframe callbacks are called when each command ends, so none are waiting."""
        return None


_MAnimMessage.__name__ = _MAnimMessage.__qualname__ = "MAnimMessage"


class _MUiMessage(MMessage):
    @staticmethod
    def _panel(panelName):
        name = str(panelName)
        if _cmds.getPanel(typeOf=name) != "modelPanel":
            _fail(message="(kInvalidParameter): %s is not a model panel" % name)
        return name

    @staticmethod
    def add3dViewPreRenderMsgCallback(panelName, function, clientData=None):
        p = _MUiMessage._panel(panelName)
        return _msg_add("panel", function, clientData, {"kind": "viewRender", "msg": 0, "type": p})

    @staticmethod
    def add3dViewPostRenderMsgCallback(panelName, function, clientData=None):
        p = _MUiMessage._panel(panelName)
        return _msg_add("panel", function, clientData, {"kind": "viewRender", "msg": 1, "type": p})


_MUiMessage.__name__ = _MUiMessage.__qualname__ = "MUiMessage"
