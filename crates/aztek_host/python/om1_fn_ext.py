# Python API 1.0: Agent 2, function sets and geometry, written from scratch.
# Loaded after om1 so these definitions are the 1.0 classes. Do not copy 2.0 code and do not edit another batch module.
#
# Every class here owns its layout and behaviour. The host is reached through _aztek.api and maya.cmds; values come back
# through the 1.0 value classes the module already defines (MVector, MPoint, MMatrix, MColor, MAngle, MDistance, MTime).

import json as _fn_json
import math as _fn_math
import os as _fn_os
import sys as _fn_sys

import _aztek as _fn_az

try:
    import maya.cmds as _fn_cmds
except Exception:  # the API module is also imported from a bare host in a few host tests
    _fn_cmds = _fn_sys.modules.get("maya.cmds")



# The 1.0 matrices index by row and iterate as their sixteen numbers, the way the reference's do.
if "_MatrixBase" in globals() and not hasattr(_MatrixBase, "__iter__"):
    _MatrixBase.__iter__ = lambda self: iter(self._m)
    _fn_matrix_setitem = _MatrixBase.__setitem__

    def _fn_matrix_setitem_scalar(self, index, value):
        if isinstance(value, (int, float)):
            self._m[int(index)] = float(value)
            return
        _fn_matrix_setitem(self, index, value)

    _MatrixBase.__setitem__ = _fn_matrix_setitem_scalar

# ---------------------------------------------------------------------------------------------------------------------
# Small shared helpers


def _fn_as_object(src):
    """The 1.0 object holding what `src` names; a 2.0 object is copied by its fields, not by class."""
    if isinstance(src, MObject):
        return MObject(src)
    o = MObject()
    for slot in ("_kind", "_id", "_attr", "_comp", "_data", "_fn", "_source", "_state"):
        if hasattr(src, slot):
            try:
                setattr(o, slot, getattr(src, slot))
            except Exception:
                pass
    return o


def _fn_fail(message="(kInvalidParameter): Object is incompatible with this method", status=None):
    if status is not None and message.startswith("(kInvalidParameter): Object is incompatible"):
        message = "(%s): Object is incompatible with this method" % (status,)
    raise RuntimeError(message)


def _fn_not_implemented(what):
    _fn_fail("(kNotImplemented): %s" % (what,))


def _fn_api(op, **kw):
    try:
        return _fn_json.loads(_fn_az.api(op, _fn_json.dumps(kw)))
    except RuntimeError as exc:
        if "inside compute" not in str(exc):
            raise
        # A compute may ask only about its own node; the host records that answer beside its compute context.
        for module in list(_fn_sys.modules.values()):
            local = getattr(module, "_compute_local", None)
            ctx = getattr(local, "ctx", None) if local is not None else None
            answer = getattr(module, "_compute_answer", None)
            if ctx is not None and answer is not None:
                return answer(ctx, op, kw)
        raise


def _fn_status(status, code=0):
    """Write a status code through the out argument the caller gave, if any."""
    if status is None:
        return None
    if isinstance(status, MStatus):
        status._code = int(code)
        return None
    try:
        _put(status, int(code))
    except Exception:
        try:
            status._code = int(code)
        except Exception:
            pass
    return None


def _fn_ok(status):
    return _fn_status(status, 0)


def _fn_out(dst, *values):
    """Fill a script pointer, array or list; return the value when no out argument was given."""
    if dst is None:
        return values[0] if len(values) == 1 else values
    try:
        _put(dst, *values)
    except Exception:
        pass
    return None


def _fn_node_id(obj):
    if isinstance(obj, MDagPath):
        obj = obj.node()
    if not hasattr(obj, "_kind") or obj._kind != "node":
        _fn_fail()
    return obj._id


def _fn_node(obj_id):
    o = MObject()
    o._kind, o._id = "node", obj_id
    return o


def _fn_path(obj_id):
    """A DAG path for a node id, through the public selection list."""
    try:
        return MDagPath._of(obj_id)
    except Exception:
        name = _fn_api("node.info", id=obj_id)["path"]
        sel = MSelectionList()
        sel.add(name)
        p = MDagPath()
        sel.getDagPath(0, p)
        return p


def _fn_name(obj_id):
    return _fn_api("node.info", id=obj_id)["path"]


def _fn_info(obj_id):
    return _fn_api("node.info", id=obj_id)


def _fn_node_path(obj):
    return _fn_name(_fn_node_id(obj))


def _fn_has_attr(node, name):
    try:
        _fn_api("plug.info", name=node + "." + name)
        return True
    except RuntimeError:
        return False


def _fn_attr_name(value):
    """The leaf name of a plug, an attribute object or a plain name."""
    if value is None:
        return None
    if isinstance(value, str):
        return value
    if isinstance(value, MPlug):
        return None
    if hasattr(value, "_attr"):
        spec = getattr(value, "_attr", None)
        if isinstance(spec, dict):
            return spec.get("name")
        if isinstance(spec, str):
            return spec
    return None


def _fn_attr_fn(kind):
    return {
        "float": MFn.kAttribute,
        "int": MFn.kAttribute,
        "bool": MFn.kAttribute,
        "enum": MFn.kEnumAttribute,
        "vec3": MFn.kAttribute3Double,
        "matrix": MFn.kMatrixAttribute,
        "string": MFn.kTypedAttribute,
        "mesh": MFn.kTypedAttribute,
        "data": MFn.kTypedAttribute,
        "compound": MFn.kCompoundAttribute,
    }.get(kind, MFn.kAttribute)


def _fn_attr_spec_info(node_id, name):
    try:
        info = _fn_api("plug.info", name="%s.%s" % (_fn_name(node_id), name))
    except RuntimeError:
        info = {}
    spec = {
        "name": name,
        "short": info.get("short", ""),
        "type": info.get("type", "float"),
        "array": info.get("array", False),
        "keyable": info.get("keyable", False),
        "storable": info.get("storable", True),
        "hidden": info.get("hidden", False),
        "channelBox": info.get("channelBox", False),
        "color": info.get("color", False),
        "nice": info.get("nice", "") or "",
        "dynamic": info.get("user", False),
        "extension": info.get("extension", False),
        "input": info.get("input", True),
        "output": info.get("output", False),
        "default": info.get("default"),
        "children": list(info.get("children") or []),
        "childShort": list(info.get("childShort") or []),
        "enum": list(info.get("enum") or []),
    }
    if info.get("min") is not None:
        spec["min"] = info["min"]
    if info.get("max") is not None:
        spec["max"] = info["max"]
    if info.get("softMin") is not None:
        spec["softMin"] = info["softMin"]
    if info.get("softMax") is not None:
        spec["softMax"] = info["softMax"]
    if spec["type"] == "vec3":
        spec["numeric"] = MFnNumericData.k3Double
    if spec["type"] == "enum":
        spec["numeric"] = MFnNumericData.kLong
    return spec


def _fn_attr_object(node_id, name, kind=None):
    spec = _fn_attr_spec_info(node_id, name)
    if kind is not None:
        spec["type"] = kind
    o = MObject()
    o._kind = "attr"
    o._attr = spec
    o._data = node_id
    o._fn = _fn_attr_fn(spec["type"])
    return o


def _fn_new_attr(fn, long_name, short_name, kind, default=None, **more):
    spec = {"name": long_name, "short": short_name, "type": kind, "default": default}
    spec.update(more)
    o = MObject()
    o._kind = "attr"
    o._attr = spec
    o._fn = fn
    return o


def _fn_component(fn, ids=()):
    o = MObject()
    o._kind = "comp"
    o._fn = fn
    o._comp = list(ids)
    o._state = {}
    return o


def _fn_vec(name):
    v = _fn_cmds.getAttr(name)
    if isinstance(v, list) and len(v) == 1 and isinstance(v[0], (list, tuple)):
        return list(v[0])
    return list(v) if isinstance(v, (list, tuple)) else [v]


def _fn_set_vec(name, values):
    if hasattr(values, "v") and not hasattr(values, "__getitem__"):
        values = values.v
    elif hasattr(values, "v") and isinstance(getattr(values, "v"), list):
        values = values.v
    _fn_cmds.setAttr(name, float(values[0]), float(values[1]), float(values[2]))


def _fn_color_attr(value):
    if isinstance(value, (list, tuple)) and len(value) == 1 and isinstance(value[0], (list, tuple)):
        value = value[0]
    a = list(value) if isinstance(value, (list, tuple)) else [value, value, value]
    while len(a) < 3:
        a.append(0.0)
    return MColor(a[0], a[1], a[2], a[3] if len(a) > 3 else 1.0)


def _fn_shape_below(node_id, type_name=None):
    info = _fn_api("node.info", id=node_id)
    if "shape" in info["chain"]:
        return node_id
    later = None
    for c in info["children"]:
        k = _fn_api("node.info", id=c)
        if not k["dag"] or "transform" in k["chain"] or (type_name and type_name not in k["chain"]):
            continue
        if not k["intermediate"]:
            return c
        later = later or c
    return later or node_id


def _fn_dag_make(type_name, name=None, parent=None):
    kw = {"skipSelect": True}
    if name:
        kw["name"] = name
    if parent:
        kw["parent"] = _fn_name(parent)
    made = _fn_cmds.createNode(type_name, **kw)
    nid = _fn_api("node.find", name=made)
    info = _fn_api("node.info", id=nid)
    if "shape" in info["chain"] and not parent:
        return info["parent"]
    return nid


def _fn_light_shape(name):
    nid = _fn_api("node.find", name=name)
    info = _fn_api("node.info", id=nid)
    return nid if "shape" in info["chain"] else _fn_shape_below(nid)


def _fn_light_parent(shape_id, parent, want_transform):
    if parent is None or (isinstance(parent, MObject) and parent.isNull()):
        return
    pname = _fn_name(_fn_node_id(parent))
    if want_transform:
        tr = _fn_info(shape_id).get("parent")
        if tr:
            _fn_cmds.parent(_fn_name(tr), pname)
    else:
        _fn_cmds.parent(_fn_name(shape_id), pname, shape=True, relative=True)


def _fn_add_dynamic(node, spec, parent=None):
    t = spec.get("type", "float")
    if t == "compound":
        _fn_cmds.addAttr(node, longName=spec["name"], shortName=spec.get("short") or spec["name"], attributeType="compound", multi=bool(spec.get("array")))
        for kid in spec.get("children") or []:
            _fn_add_dynamic(node, kid, spec["name"])
        return
    flags = {
        "float": {"attributeType": "double"}, "int": {"attributeType": "long"}, "bool": {"attributeType": "bool"},
        "enum": {"attributeType": "enum"}, "vec3": {"attributeType": "double3"}, "matrix": {"attributeType": "matrix"},
        "string": {"dataType": "string"}, "mesh": {"dataType": "mesh"},
        "data": {"dataType": spec.get("dataType") or "string"},
    }
    if t not in flags:
        _fn_not_implemented("Attributes of type %s" % (t,))
    kw = dict(flags[t])
    kw["longName"] = spec["name"]
    if spec.get("short"):
        kw["shortName"] = spec["short"]
    if parent:
        kw["parent"] = parent
    for key, flag in (("keyable", "keyable"), ("hidden", "hidden"), ("array", "multi")):
        if spec.get(key):
            kw[flag] = True
    if spec.get("nice"):
        kw["niceName"] = spec["nice"]
    if spec.get("categories"):
        kw["category"] = list(spec["categories"])
    if spec.get("default") is not None and t in ("float", "int", "bool", "enum"):
        kw["defaultValue"] = spec["default"]
    for key, flag in (("min", "minValue"), ("max", "maxValue"), ("softMin", "softMinValue"), ("softMax", "softMaxValue")):
        if spec.get(key) is not None:
            kw[flag] = spec[key]
    if t == "enum":
        kw["enumName"] = ":".join(spec.get("enum") or ["none"])
    if t == "vec3" and spec.get("color"):
        kw["usedAsColor"] = True
    _fn_cmds.addAttr(node, **kw)
    if t == "vec3":
        kids = spec.get("children") or []
        for i, axis in enumerate("XYZ"):
            long = kids[i]["name"] if kids and isinstance(kids[i], dict) else spec["name"] + axis
            short = kids[i]["short"] if kids and isinstance(kids[i], dict) and kids[i].get("short") else (spec.get("short") or spec["name"]) + axis.lower()
            if not _fn_has_attr(node, long):
                _fn_cmds.addAttr(node, longName=long, shortName=short, attributeType="double", parent=spec["name"])


# ---------------------------------------------------------------------------------------------------------------------
# MFn, MFnBase and MFnDependencyNode


def _fn_make_type_names():
    """The MFn::Type numbers and their reference spellings, read from the MFn constants."""
    names = {}
    for name in dir(MFn):
        if not name.startswith("k") or not name[1:2].isupper() or name == "kLast":
            continue
        try:
            value = int(getattr(MFn, name))
        except (TypeError, ValueError):
            continue
        names.setdefault(value, name[1].lower() + name[2:])
    return names


_fn_type_names = _fn_make_type_names()


class MFnBase:
    """The base every function set shares: the object it works on and its kind."""

    def __init__(self, obj=None):
        self._obj = MObject()
        self._path = None
        if obj is not None:
            self.setObject(obj)

    def _check(self, obj):
        pass

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            self._path = MDagPath(obj)
            obj = obj.node()
        if not hasattr(obj, "_kind"):
            _fn_fail()
        self._check(obj)
        self._obj = _fn_as_object(obj)
        return None

    def object(self, status=None):
        if self._obj.isNull():
            _fn_status(status, MStatus.kFailure)
        else:
            _fn_ok(status)
        return MObject(self._obj)

    def hasObj(self, obj):
        if isinstance(obj, MObject):
            return not obj.isNull()
        return self._obj.hasFn(int(obj))

    def type(self):
        return self._obj.apiType() if not self._obj.isNull() else MFn.kInvalid

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def isValid(type):
        return int(type) != MFn.kInvalid

    @staticmethod
    def typeString(type):
        return _fn_type_names.get(int(type), "unknown")


class MFnDependencyNode(MFnBase):
    """A dependency node: its attributes, flags, aliases, identity and the timer bookkeeping."""

    kLocalDynamicAttr = 1
    kNormalAttr = 2
    kExtensionAttr = 3
    kInvalidAttr = 4

    kTimerOff = 0
    kTimerOn = 1
    kTimerUninitialized = 2
    kTimerInvalidState = 3
    kTimerMetric_callback = 0
    kTimerMetric_compute = 1
    kTimerMetric_dirty = 2
    kTimerMetric_draw = 3
    kTimerMetric_fetch = 4
    kTimerMetric_callbackViaAPI = 5
    kTimerMetric_callbackNotViaAPI = 6
    kTimerMetric_computeDuringCallback = 7
    kTimerMetric_computeNotDuringCallback = 8
    kTimerMetrics = 9
    kTimerType_self = 0
    kTimerType_inclusive = 1
    kTimerType_count = 2
    kTimerTypes = 3

    def _check(self, obj):
        if obj._kind != "node":
            _fn_fail()

    def _nm(self):
        return _fn_name(self._id())

    def _id(self):
        return _fn_node_id(self._obj)

    def create(self, type_name, name=None):
        if isinstance(type_name, MTypeId):
            type_name = _fn_node_type_of_id(type_name)
        kw = {"skipSelect": True}
        if name:
            kw["name"] = name
        made = _fn_cmds.createNode(type_name, **kw)
        self._obj = _fn_node(_fn_api("node.find", name=made))
        return self.object()

    def name(self):
        return _fn_info(self._id())["name"]

    def absoluteName(self):
        return ":" + self.name()

    def uniqueName(self, status=None):
        _fn_ok(status)
        return self.name()

    def hasUniqueName(self, status=None):
        _fn_ok(status)
        return True

    def parentNamespace(self, status=None):
        _fn_ok(status)
        name = self.name()
        return name.rsplit(":", 1)[0] if ":" in name else ""

    def setName(self, name, createNamespace=False):
        return _fn_cmds.rename(self._nm(), name)

    def typeName(self, status=None):
        _fn_ok(status)
        return str(_fn_info(self._id())["type"])

    def typeId(self, status=None):
        _fn_ok(status)
        return _fn_type_id_of(_fn_info(self._id())["type"])

    def isDefaultNode(self, status=None):
        _fn_ok(status)
        return False

    def isFromReferencedFile(self, status=None):
        _fn_ok(status)
        return False

    def isShared(self, status=None):
        _fn_ok(status)
        return False

    def isNamespace(self, status=None):
        return False

    def isLocked(self, status=None):
        _fn_ok(status)
        return bool(_fn_info(self._id())["locked"])

    def setLocked(self, locked):
        _fn_cmds.lockNode(self._nm(), lock=bool(locked))
        return None

    def isTrackingEdits(self, status=None):
        _fn_ok(status)
        return False

    def pluginName(self, status=None):
        _fn_ok(status)
        return str(_fn_info(self._id())["owner"])

    def userNode(self):
        return _fn_plugin_instance(self._id())

    def _attrs(self):
        return _fn_api("node.attrs", id=self._id())

    def attributeCount(self, status=None):
        _fn_ok(status)
        return len(self._attrs())

    def attribute(self, which):
        attrs = self._attrs()
        if isinstance(which, int) and not isinstance(which, bool):
            if not 0 <= which < len(attrs):
                raise IndexError("MFnDependencyNode attribute index out of range")
            d = attrs[which]
            return _fn_attr_object(self._id(), d["long"], d["type"])
        text = _fn_attr_name(which)
        if text is None:
            _fn_fail()
        for d in attrs:
            if text in (d["long"], d["short"]):
                return _fn_attr_object(self._id(), d["long"], d["type"])
            if text in d.get("children", ()) or text in d.get("childShort", ()):
                i = d["children"].index(text) if text in d.get("children", ()) else d["childShort"].index(text)
                return _fn_attr_object(self._id(), d["children"][i], "float")
        for d in attrs:
            for key in ("long", "short"):
                head, dot, _ = d[key].partition(".")
                if dot and head == text:
                    return _fn_attr_object(self._id(), d["long"].partition(".")[0], "compound")
        _fn_fail("Cannot find attribute named '%s'" % (text,))

    def reorderedAttribute(self, index, status=None):
        _fn_ok(status)
        return self.attribute(index)

    def attributeClass(self, attr, status=None):
        _fn_ok(status)
        name = _fn_attr_name(attr)
        if not name or not isinstance(attr, MObject) or attr._kind != "attr":
            return self.kInvalidAttr
        if attr._attr.get("extension"):
            return self.kExtensionAttr
        if attr._attr.get("dynamic"):
            return self.kLocalDynamicAttr
        return self.kNormalAttr

    def isNewAttribute(self, attr, status=None):
        _fn_ok(status)
        if not isinstance(attr, MObject) or attr._kind != "attr":
            return False
        return bool(attr._attr.get("dynamic") or attr._attr.get("extension"))

    def findPlug(self, attr, wantNetworked=False):
        name = _fn_attr_name(attr)
        if name is None:
            _fn_fail()
        full = self._nm() + "." + name
        sel = MSelectionList()
        try:
            sel.add(full)
        except RuntimeError:
            _fn_api("plug.info", name=full)
            raise
        plug = MPlug()
        sel.getPlug(0, plug)
        return plug

    def findAlias(self, alias):
        return self.attribute(alias)

    def hasAttribute(self, name):
        try:
            _fn_api("plug.info", name=self._nm() + "." + str(name))
            return True
        except RuntimeError:
            return False

    def addAttribute(self, attr):
        spec = getattr(attr, "_attr", None)
        if not isinstance(spec, dict):
            _fn_fail()
        _fn_add_dynamic(self._nm(), spec)
        return self

    def removeAttribute(self, attr):
        name = _fn_attr_name(attr)
        if name is None:
            _fn_fail()
        spec = getattr(attr, "_attr", None)
        names = [k["name"] for k in spec.get("children", []) if isinstance(k, dict)] if isinstance(spec, dict) else []
        for x in names + [name]:
            _fn_cmds.deleteAttr(self._nm() + "." + x)
        return self

    def getConnections(self, array=None):
        out = MPlugArray()
        seen = set()
        name = self._nm()
        for s, d in _fn_api("node.connections", id=self._id()):
            for side in (s, d):
                if side.split(".", 1)[0] == name and side not in seen:
                    seen.add(side)
                    sel = MSelectionList()
                    sel.add(side)
                    plug = MPlug()
                    sel.getPlug(0, plug)
                    out.append(plug)
        if array is None:
            return out
        array[:] = list(out)
        return None

    def getAffectedAttributes(self, attr):
        return MObjectArray()

    def getAffectedByAttributes(self, attr, array, status=None):
        _fn_ok(status)
        if array is not None:
            array[:] = []
        return None

    # Aliases, flags and identity are session state, as the kernel keeps no association store for them.

    def _state(self):
        key = self._id()
        st = _FN_DN_STATE.get(key)
        if st is None:
            st = _FN_DN_STATE[key] = {"alias": {}, "by_attr": {}, "flags": set(), "do_not_write": False,
                                      "affects": False, "icon": "", "uuid": None, "timer": self.kTimerUninitialized}
        return st

    def setAlias(self, alias, name, plug, add=True, status=None):
        _fn_ok(status)
        attr = _fn_attr_name(plug) or str(name)
        st = self._state()
        if add:
            st["alias"][str(alias)] = attr
            st["by_attr"][attr] = str(alias)
        else:
            st["alias"].pop(str(alias), None)
            if st["by_attr"].get(attr) == str(alias):
                st["by_attr"].pop(attr, None)
        return True

    def getAliasList(self, array, status=None):
        _fn_ok(status)
        if array is not None:
            array[:] = sorted(self._state()["alias"])
        return None

    def getAliasAttr(self, force, status=None):
        _fn_ok(status)
        st = self._state()
        if not st["alias"]:
            return MObject()
        first = sorted(st["alias"])[0]
        try:
            return self.attribute(st["alias"][first])
        except RuntimeError:
            return MObject()

    def plugsAlias(self, plug, status=None):
        _fn_ok(status)
        name = _fn_attr_name(plug)
        return self._state()["by_attr"].get(name, "") if name else ""

    def getPlugsAlias(self, plug, aliasName, status=None):
        _fn_ok(status)
        text = self.plugsAlias(plug)
        if aliasName is not None:
            if isinstance(aliasName, list):
                aliasName[:] = [text]
            else:
                _fn_out(aliasName, text)
        return bool(text)

    def setFlag(self, flag, state):
        st = self._state()
        if state:
            st["flags"].add(int(flag))
        else:
            st["flags"].discard(int(flag))
        return None

    def isFlagSet(self, flag, status=None):
        _fn_ok(status)
        return int(flag) in self._state()["flags"]

    def canBeWritten(self, status=None):
        _fn_ok(status)
        return not self._state()["do_not_write"]

    def setDoNotWrite(self, flag):
        self._state()["do_not_write"] = bool(flag)
        return None

    def affectsAnimation(self, status=None):
        _fn_ok(status)
        return self._state()["affects"]

    def setAffectsAnimation(self):
        self._state()["affects"] = True
        return None

    def icon(self, status=None):
        _fn_ok(status)
        return self._state()["icon"]

    def setIcon(self, filename):
        self._state()["icon"] = str(filename)
        return None

    def uuid(self, status=None):
        _fn_ok(status)
        st = self._state()
        if st["uuid"] is None:
            value = MUuid()
            value.generate()
            st["uuid"] = value.asString()
        return MUuid(st["uuid"])

    def setUuid(self, value, status=None):
        _fn_ok(status)
        if not isinstance(value, MUuid):
            _fn_fail(status="kInvalidParameter", message="An MUuid is needed")
        self._state()["uuid"] = value.asString()
        return None

    # External content, metadata and timers have no kernel store; the documented empty answers are kept here.

    def getExternalContent(self, table, status=None):
        _fn_ok(status)
        if isinstance(table, list):
            table[:] = []
        return None

    def addExternalContentForFileAttr(self, table, attr, status=None):
        _fn_ok(status)
        if isinstance(table, list):
            table[:] = []
        return None

    def setExternalContent(self, table):
        return None

    def setExternalContentForFileAttr(self, attr, table):
        return None

    def metadata(self, status=None):
        _fn_ok(status)
        return None

    def setMetadata(self, data):
        return None

    def deleteMetadata(self):
        return None

    def validateMetadata(self, errors, status=None):
        _fn_ok(status)
        if isinstance(errors, list):
            errors[:] = [""]
        return None

    def dgTimerOn(self):
        self._state()["timer"] = self.kTimerOn
        return None

    def dgTimerOff(self):
        self._state()["timer"] = self.kTimerOff
        return None

    def dgTimerReset(self):
        self._state()["timer"] = self.kTimerOff
        return None

    def dgTimerQueryState(self, status=None):
        _fn_ok(status)
        return self._state()["timer"]

    def dgTimer(self, metric, timerType, status=None):
        _fn_ok(status)
        return 0.0

    def dgCallbacks(self, timerType, names, values, status=None):
        _fn_ok(status)
        if names is not None:
            names[:] = []
        if values is not None:
            values[:] = []
        return None

    def dgCallbackIds(self, timerType, callbackName, ids, values, status=None):
        _fn_ok(status)
        if ids is not None:
            ids[:] = []
        if values is not None:
            values[:] = []
        return None

    _PLUGIN_FLAGS = {}

    @staticmethod
    def allocateFlag(pluginName, status=None):
        _fn_ok(status)
        used = MFnDependencyNode._PLUGIN_FLAGS.setdefault(str(pluginName), set())
        flag = 1
        while flag in used:
            flag += 1
        used.add(flag)
        return flag

    @staticmethod
    def deallocateFlag(pluginName, flag, status=None):
        used = MFnDependencyNode._PLUGIN_FLAGS.get(str(pluginName), set())
        if int(flag) not in used:
            _fn_fail(status="kNotFound", message="Cannot find item of required type")
        used.discard(int(flag))
        _fn_ok(status)
        return None

    @staticmethod
    def deallocateAllFlags(pluginName, status=None):
        MFnDependencyNode._PLUGIN_FLAGS.pop(str(pluginName), None)
        _fn_ok(status)
        return None

    @staticmethod
    def enableDGTiming(enable):
        return None

    _CLASSIFICATION = {
        "transform": "drawdb/geometry/transform", "mesh": "drawdb/geometry/mesh",
        "nurbsSurface": "drawdb/geometry/nurbsSurface", "nurbsCurve": "drawdb/geometry/nurbsCurve",
        "camera": "drawdb/camera", "joint": "drawdb/geometry/joint", "locator": "drawdb/geometry/locator",
        "lambert": "drawdb/shader/surface/lambert", "phong": "drawdb/shader/surface/phong",
        "blinn": "drawdb/shader/surface/blinn", "standardSurface": "drawdb/shader/surface/standardSurface",
        "shadingEngine": "drawdb/shader/surface/shadingEngine", "file": "drawdb/shader/texture2d/file",
        "multiplyDivide": "utility/general/multiplyDivide",
    }

    @staticmethod
    def classification(nodeTypeName, status=None):
        return MFnDependencyNode._CLASSIFICATION.get(str(nodeTypeName), "")


_FN_DN_STATE = {}


def _fn_type_id_of(type_name):
    for tid, name in _FN_TYPE_IDS.items():
        if name == str(type_name):
            return MTypeId(tid)
    return MTypeId(0x7FFFFFFF)


_FN_TYPE_IDS = {
    0x87000: "transform", 0x87001: "mesh", 0x87002: "nurbsCurve", 0x87003: "nurbsSurface",
    0x87004: "camera", 0x87005: "joint", 0x87006: "locator", 0x87007: "lambert", 0x87008: "phong",
    0x87009: "blinn", 0x8700A: "standardSurface", 0x8700B: "blinn",
}


def _fn_node_type_of_id(type_id):
    tid = type_id.id() if isinstance(type_id, MTypeId) else int(type_id)
    return _FN_TYPE_IDS.get(tid, "transform")


def _fn_plugin_instance(node_id):
    try:
        return _fn_az.data_get(_fn_api("node.info", id=node_id).get("plugin"))
    except Exception:
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Attributes


def _fn_attr_flag(key, default):
    def get(self):
        return self._spec().get(key, default)

    def put(self, value):
        self._spec()[key] = value

    return get, put


class MFnAttribute(MFnBase):
    """An attribute's flags, categories, accepted types and the addAttr command it makes."""

    kNothingChanged = 0
    kDelete = 0
    kReset = 1
    kNothing = 2

    def _check(self, obj):
        if obj._kind != "attr":
            _fn_fail()

    def _spec(self):
        spec = self._obj._attr
        if spec is None:
            _fn_fail()
        if isinstance(spec, str):
            node = self._obj._data
            spec = _fn_attr_spec_info(node, spec) if isinstance(node, int) else {"name": spec, "short": "", "type": "float"}
            self._obj._attr = spec
        return spec

    def name(self):
        return self._spec()["name"]

    def shortName(self):
        return self._spec().get("short", "")

    def isReadable(self):
        return bool(self._spec().get("readable", True))

    def setReadable(self, value):
        self._spec()["readable"] = bool(value)
        return self

    def isWritable(self):
        spec = self._spec()
        return bool(spec.get("writable", spec.get("input", True)))

    def setWritable(self, value):
        self._spec()["writable"] = bool(value)
        self._spec()["input"] = bool(value)
        return self

    def isConnectable(self):
        return bool(self._spec().get("connectable", True))

    def setConnectable(self, value):
        self._spec()["connectable"] = bool(value)
        return self

    def isStorable(self):
        spec = self._spec()
        return bool(spec.get("storable", spec.get("input", True)))

    def setStorable(self, value):
        self._spec()["storable"] = bool(value)
        return self

    def isCached(self):
        return bool(self._spec().get("cached", True))

    def setCached(self, value):
        self._spec()["cached"] = bool(value)
        return self

    def isArray(self):
        return bool(self._spec().get("array", False))

    def setArray(self, value):
        self._spec()["array"] = bool(value)
        return self

    def isIndexMatters(self):
        return bool(self._spec().get("indexMatters", True))

    def setIndexMatters(self, value):
        self._spec()["indexMatters"] = bool(value)
        return self

    def isKeyable(self):
        return bool(self._spec().get("keyable", False))

    def setKeyable(self, value):
        self._spec()["keyable"] = bool(value)
        return self

    def isChannelBoxFlagSet(self):
        return bool(self._spec().get("channelBox", False))

    def isChannelBox(self):
        return self.isChannelBoxFlagSet()

    def setChannelBox(self, value):
        self._spec()["channelBox"] = bool(value)
        return self

    def isHidden(self):
        return bool(self._spec().get("hidden", False))

    def setHidden(self, value):
        self._spec()["hidden"] = bool(value)
        return self

    def isUsedAsColor(self):
        return bool(self._spec().get("color", False))

    def setUsedAsColor(self, value):
        self._spec()["color"] = bool(value)
        return self

    def isIndeterminant(self):
        return bool(self._spec().get("indeterminant", False))

    def setIndeterminant(self, value):
        self._spec()["indeterminant"] = bool(value)
        return self

    def isRenderSource(self):
        return bool(self._spec().get("renderSource", False))

    def setRenderSource(self, value):
        self._spec()["renderSource"] = bool(value)
        return self

    def isDynamic(self):
        return bool(self._spec().get("dynamic", False))

    def setDynamic(self, value):
        self._spec()["dynamic"] = bool(value)
        return self

    def isExtension(self):
        return bool(self._spec().get("extension", False))

    def isWorldSpace(self):
        return bool(self._spec().get("worldSpace", False))

    def setWorldSpace(self, value):
        self._spec()["worldSpace"] = bool(value)
        return self

    def isAffectsWorldSpace(self):
        return bool(self._spec().get("worldSpace", False))

    def setAffectsWorldSpace(self, value):
        self._spec()["worldSpace"] = bool(value)
        return self

    def isUsedAsFilename(self):
        return bool(self._spec().get("filename", False))

    def setUsedAsFilename(self, value):
        self._spec()["filename"] = bool(value)
        return self

    def affectsAppearance(self):
        return bool(self._spec().get("appearance", False))

    def isAffectsAppearance(self):
        return self.affectsAppearance()

    def setAffectsAppearance(self, value):
        self._spec()["appearance"] = bool(value)
        return self

    def isProxyAttribute(self):
        return bool(self._spec().get("proxy", False))

    def setProxyAttribute(self, value):
        self._spec()["proxy"] = bool(value)
        return self

    def disconnectBehavior(self):
        return int(self._spec().get("disconnectBehavior", self.kNothing))

    def setDisconnectBehavior(self, value):
        self._spec()["disconnectBehavior"] = int(value)
        return self

    def isDisconnectBehavior(self):
        return self._spec().get("disconnectBehavior") is not None

    def isUsesArrayDataBuilder(self):
        return bool(self._spec().get("arrayBuilder", False))

    def setUsesArrayDataBuilder(self, value):
        self._spec()["arrayBuilder"] = bool(value)
        return self

    def isUsesArrayDataBuilder_(self):
        return self.isUsesArrayDataBuilder()

    def internal(self):
        return bool(self._spec().get("internal", False))

    def setInternal(self, value):
        self._spec()["internal"] = bool(value)
        return self

    def niceName(self):
        return self._spec().get("nice", "")

    def setNiceName(self, value):
        self._spec()["nice"] = str(value)
        return self

    def setNiceNameOverride(self, value):
        self._spec()["nice"] = str(value)
        return self

    def isNiceName(self):
        return bool(self._spec().get("nice"))

    def isName(self):
        return bool(self._spec().get("name"))

    def isShortName(self):
        return bool(self._spec().get("short"))

    def isFreeToChange(self):
        return True

    def isRenderSource_(self):
        return self.isRenderSource()

    def isIndeterminant_(self):
        return self.isIndeterminant()

    def accepts(self, item):
        spec = self._spec()
        kind = spec.get("type", "float")
        if isinstance(item, MTypeId):
            if item.id() == 0:
                return False
            if kind == "data" and spec.get("dataType"):
                return False
            return spec.get("typeId") == item.id()
        try:
            code = int(item)
        except (TypeError, ValueError):
            return False
        if code == MFnData.kInvalid:
            return False
        if kind in ("float", "int", "bool", "enum", "vec3"):
            return code == MFnData.kNumeric
        if kind == "matrix":
            return code == MFnData.kMatrix
        if kind == "string":
            return code == MFnData.kString
        if kind == "mesh":
            return code == MFnData.kMesh
        if kind == "data":
            return code == spec.get("data", MFnData.kPlugin)
        return False

    def acceptsAttribute(self, attribute):
        mine, other = self._spec(), attribute._spec()
        a, b = mine.get("type", "float"), other.get("type", "float")
        numbers = ("float", "int", "bool", "enum")
        if a in numbers or a == "vec3":
            if b not in numbers and b != "vec3":
                return False
            return (a == "vec3") == (b == "vec3")
        if a != b:
            return False
        if a == "data":
            return mine.get("data", MFnData.kPlugin) == other.get("data", MFnData.kPlugin)
        return True

    def parent(self):
        name = self._spec().get("parent")
        if not name:
            return MObject()
        node = self._obj._data
        if isinstance(node, int) and not isinstance(node, bool):
            try:
                for d in _fn_api("node.attrs", id=node):
                    if d["long"] == name:
                        return _fn_attr_object(node, name, d["type"])
            except RuntimeError:
                pass
        o = MObject()
        o._kind, o._attr, o._fn = "attr", {"name": name, "short": "", "type": "compound"}, MFn.kCompoundAttribute
        return o

    _CMD_TYPES = {"float": "double", "int": "long", "bool": "bool", "enum": "enum", "vec3": "double3", "matrix": "matrix"}

    def getAddAttrCmd(self, useLongName=False):
        s = self._spec()
        kind = s.get("type", "float")
        short, long_name = s.get("short", ""), s["name"]
        f = (lambda a, b: "-" + a) if useLongName else (lambda a, b: "-" + b)
        parts = ["\taddAttr"]
        if s.get("cached", True):
            parts += [f("cachedInternally", "ci"), "true"]
        if s.get("keyable"):
            parts += [f("keyable", "k"), "true"]
        if s.get("hidden"):
            parts += [f("hidden", "h"), "true"]
        if s.get("array"):
            parts += [f("multi", "m"), "true"]
        if short:
            parts += [f("shortName", "sn"), '"%s"' % short]
        parts += [f("longName", "ln"), '"%s"' % long_name]
        for category in s.get("categories") or []:
            parts += [f("category", "ct"), '"%s"' % category]
        if s.get("nice"):
            parts += [f("niceName", "nn"), '"%s"' % s["nice"]]
        if kind in self._CMD_TYPES:
            parts += [f("attributeType", "at"), '"%s"' % self._CMD_TYPES[kind]]
        elif kind in ("string", "mesh", "data"):
            parts += [f("dataType", "dt"), '"%s"' % (s.get("dataType") or kind)]
        if s.get("usedAsColor"):
            parts += [f("usedAsColor", "uac"), "true"]
        if s.get("usedAsFilename"):
            parts += [f("usedAsFilename", "uaf"), "true"]
        default = s.get("default")
        if default is not None and kind in ("float", "int", "bool", "enum"):
            parts += [f("defaultValue", "dv"), str(default)]
        for key, names in (("min", ("minValue", "min")), ("max", ("maxValue", "max")),
                           ("softMin", ("softMinValue", "smn")), ("softMax", ("softMaxValue", "smx"))):
            if s.get(key) is not None:
                parts += [f(*names), str(s[key])]
        if kind == "enum" and s.get("enum"):
            parts += [f("enumName", "en"), '"%s"' % ":".join(s["enum"])]
        return " ".join(parts) + ";"

    def hasCategory(self, category):
        return category in (self._spec().get("categories") or [])

    def addToCategory(self, category):
        categories = self._spec().setdefault("categories", [])
        if category not in categories:
            categories.append(category)
        return self

    def removeFromCategory(self, category):
        categories = self._spec().get("categories") or []
        if category not in categories:
            _fn_fail("(kInvalidParameter): Cannot find item of required type")
        categories.remove(category)
        return self

    def getCategories(self, categories):
        categories[:] = list(self._spec().get("categories") or [])
        return self


class MFnNumericAttribute(MFnAttribute):
    """A numeric attribute: one of the numeric kinds, its default, and its min/max/soft limits."""

    def create(self, longName, shortName, dataType, defaultValue=0):
        if isinstance(dataType, MObject) and isinstance(defaultValue, MObject):
            kids = [dict(getattr(dataType, "_attr", {})), dict(getattr(defaultValue, "_attr", {}))]
            for kid in kids:
                kid["parent"] = longName
            self._obj = _fn_new_attr(MFn.kNumericAttribute, longName, shortName, "compound", None, children=kids)
            return self.object()
        t = _FN_NUMERIC_TYPE.get(int(dataType))
        if t is None:
            _fn_not_implemented("Numeric attributes of that type aren't available")
        d = defaultValue
        if t == "vec3":
            d = list(d) if isinstance(d, (list, tuple)) else [float(d)] * 3
        elif t == "bool":
            d = bool(d)
        elif t == "int":
            d = int(d)
        else:
            d = float(d)
        self._obj = _fn_new_attr(MFn.kNumericAttribute, longName, shortName, t, d, numeric=int(dataType))
        return self.object()

    def createPoint(self, longName, shortName):
        self._obj = _fn_new_attr(MFn.kNumericAttribute, longName, shortName, "vec3", [0.0, 0.0, 0.0], numeric=MFnNumericData.k3Float)
        return self.object()

    def createColor(self, longName, shortName):
        self._obj = _fn_new_attr(MFn.kNumericAttribute, longName, shortName, "vec3", [0.0, 0.0, 0.0], numeric=MFnNumericData.k3Float, color=True)
        return self.object()

    def createAddr(self, longName, shortName):
        self._obj = _fn_new_attr(MFn.kNumericAttribute, longName, shortName, "int", 0, numeric=MFnNumericData.kAddr)
        return self.object()

    def unitType(self):
        return self._spec().get("numeric", MFnNumericData.kDouble)

    def numericType(self):
        return self.unitType()

    def child(self, index):
        kids = self._spec().get("children") or []
        i = int(index)
        if not 0 <= i < len(kids):
            raise IndexError("MFnNumericAttribute child index out of range")
        kid = kids[i]
        if isinstance(kid, dict):
            spec = dict(kid)
        else:
            spec = {"name": kid, "short": (self._spec().get("childShort") or [""] * len(kids))[i], "type": "float"}
        o = MObject()
        o._kind = "attr"
        o._attr = spec
        o._fn = _fn_attr_fn(spec.get("type", "float"))
        o._data = self._obj._data
        return o

    def hasMin(self):
        return "min" in self._spec()

    def hasMax(self):
        return "max" in self._spec()

    def hasSoftMin(self):
        return "softMin" in self._spec()

    def hasSoftMax(self):
        return "softMax" in self._spec()

    def getMin(self, out=None):
        spec = self._spec()
        value = spec.get("min", spec.get("default", 0.0))
        if out is None:
            return value
        _fn_out(out, value)
        return MStatus(MStatus.kSuccess)

    def getMax(self, out=None):
        spec = self._spec()
        value = spec.get("max", spec.get("default", 0.0))
        if out is None:
            return value
        _fn_out(out, value)
        return MStatus(MStatus.kSuccess)

    def getSoftMin(self, out=None):
        spec = self._spec()
        value = spec.get("softMin", spec.get("default", 0.0))
        if out is None:
            return value
        _fn_out(out, value)
        return MStatus(MStatus.kSuccess)

    def getSoftMax(self, out=None):
        spec = self._spec()
        value = spec.get("softMax", spec.get("default", 0.0))
        if out is None:
            return value
        _fn_out(out, value)
        return MStatus(MStatus.kSuccess)

    def setMin(self, *value):
        self._spec()["min"] = float(value[0])
        return self

    def setMax(self, *value):
        self._spec()["max"] = float(value[0])
        return self

    def setSoftMin(self, *value):
        self._spec()["softMin"] = float(value[0])
        return self

    def setSoftMax(self, *value):
        self._spec()["softMax"] = float(value[0])
        return self

    def getDefault(self, *out):
        d = self._spec().get("default")
        if not out:
            return d
        values = d if isinstance(d, (list, tuple)) else [d]
        for dst, value in zip(out, values):
            _fn_out(dst, value)
        return MStatus(MStatus.kSuccess)

    def setDefault(self, value):
        self._spec()["default"] = list(value) if isinstance(value, (list, tuple)) else value
        return self

    def isDefault(self):
        return self._spec().get("default") is not None


_FN_NUMERIC_TYPE = {
    1: "bool", 2: "int", 3: "int", 4: "int", 7: "int", 10: "int", 11: "float", 14: "float",
    5: "vec3", 6: "vec3", 8: "vec3", 9: "vec3", 12: "vec3", 13: "vec3", 15: "vec3", 16: "vec3",
    17: "vec3", 18: "int",
}


class MFnUnitAttribute(MFnNumericAttribute):
    """A unit attribute: an angle, a distance or a time, with its unit and limits."""

    kInvalid = 0
    kAngle = 1
    kDistance = 2
    kTime = 3
    kLast = 4

    def create(self, longName, shortName, unitType, defaultValue=0.0):
        d = defaultValue
        if isinstance(d, MAngle):
            d = d.asRadians()
        elif isinstance(d, MDistance):
            d = d.asCentimeters()
        elif isinstance(d, MTime):
            d = d.asUnits(MTime.uiUnit())
        unit = {self.kAngle: "angle", self.kDistance: "distance", self.kTime: "time"}.get(int(unitType))
        if unit is None:
            _fn_fail("(kInvalidParameter): Unknown unit type")
        self._obj = _fn_new_attr(MFn.kUnitAttribute, longName, shortName, "float", float(d), unit=unit, numeric=MFnNumericData.kDouble)
        return self.object()

    def unitType(self):
        return {"angle": self.kAngle, "distance": self.kDistance, "time": self.kTime}[self._spec()["unit"]]

    def numericType(self):
        return self.unitType()

    def getDefault(self, out=None, status=None):
        unit = self._spec().get("unit")
        value = float(self._spec().get("default", 0.0))
        if out is None:
            return value
        if isinstance(out, MAngle):
            if unit != "angle":
                _fn_fail("(kInvalidParameter): The attribute is not an angle")
            out._value, out._unit = value, MAngle.kRadians
        elif isinstance(out, MDistance):
            if unit != "distance":
                _fn_fail("(kInvalidParameter): The attribute is not a distance")
            out._value, out._unit = value, MDistance.kCentimeters
        elif isinstance(out, MTime):
            if unit != "time":
                _fn_fail("(kInvalidParameter): The attribute is not a time")
            out._value, out._unit = value, MTime.uiUnit()
        else:
            _fn_out(out, value)
        _fn_ok(status)
        return MStatus(MStatus.kSuccess)


class MFnEnumAttribute(MFnAttribute):
    """An enum attribute: its fields, their values and its default field."""

    def create(self, longName, shortName, defaultValue=0):
        self._obj = _fn_new_attr(MFn.kEnumAttribute, longName, shortName, "enum", int(defaultValue), enum=[], numeric=MFnNumericData.kLong)
        return self.object()

    def addField(self, name, value):
        names = self._spec()["enum"]
        while len(names) <= int(value):
            names.append("")
        names[int(value)] = str(name)
        return self

    def fieldName(self, value):
        return self._spec()["enum"][int(value)]

    def fieldValue(self, name):
        return self._spec()["enum"].index(str(name))

    def fieldIndex(self, fieldString):
        names = self._spec()["enum"]
        for i, n in enumerate(names):
            if n == str(fieldString):
                return i
        _fn_fail("(kInvalidParameter): No enum field named %s" % (fieldString,))

    def setDefault(self, index):
        if isinstance(index, str):
            return self.setDefaultByName(index)
        value = int(index)
        if not 0 <= value <= self.getMax():
            _fn_fail("(kInvalidParameter): Enum default is out of range")
        self._spec()["default"] = value
        return self

    def getDefault(self):
        return self._spec().get("default", 0)

    def defaultValue(self):
        names = self._spec()["enum"]
        i = self.getDefault()
        return names[i] if 0 <= i < len(names) else ""

    def getMin(self):
        return 0

    def getMax(self):
        return len(self._spec()["enum"]) - 1

    def setDefaultByName(self, name):
        self._spec()["default"] = self.fieldValue(name)
        return self

    def isDefault(self):
        return True


class MFnCompoundAttribute(MFnAttribute):
    """A compound attribute: the children it groups, in order."""

    def create(self, longName, shortName):
        self._obj = _fn_new_attr(MFn.kCompoundAttribute, longName, shortName, "compound", None, children=[])
        return self.object()

    def addChild(self, child):
        spec = getattr(child, "_attr", None)
        if not isinstance(spec, dict):
            _fn_fail()
        spec["parent"] = self._spec()["name"]
        kids = self._spec().setdefault("children", [])
        kid = dict(spec)
        kids.append(kid)
        return self

    def removeChild(self, child):
        spec = getattr(child, "_attr", None)
        kids = self._spec().get("children") or []
        for i, kid in enumerate(kids):
            if kid is spec or (isinstance(kid, dict) and spec is not None and kid.get("name") == spec.get("name")):
                del kids[i]
                return self
        _fn_fail("(kInvalidParameter): The attribute is not a child")

    def numChildren(self):
        return len(self._spec().get("children") or [])

    def child(self, index):
        kids = self._spec().get("children") or []
        i = int(index)
        if not 0 <= i < len(kids):
            raise IndexError("MFnCompoundAttribute child index out of range")
        spec = kids[i]
        o = MObject()
        o._kind = "attr"
        o._attr = spec
        o._fn = _fn_attr_fn(spec.get("type", "float"))
        o._data = self._obj._data
        return o

    def getAddAttrCmds(self, useLongName=False):
        out = MStringArray([MFnAttribute.getAddAttrCmd(self, useLongName)])
        for i in range(self.numChildren()):
            out.append(MFnAttribute.getAddAttrCmd(MFnAttribute(self.child(i)), useLongName))
        return out


class MFnMatrixAttribute(MFnAttribute):
    """A matrix attribute and its default matrix."""

    kFloat = 1
    kDouble = 2

    def create(self, longName, shortName, type=2):
        self._obj = _fn_new_attr(MFn.kMatrixAttribute, longName, shortName, "matrix", None)
        return self.object()

    def default(self):
        d = self._spec().get("default")
        return MMatrix(d) if d else MMatrix()

    def isDefault(self):
        return self._spec().get("default") is not None

    def getDefault(self, out=None):
        value = self.default()
        if out is None:
            return value
        _copy(out, value)
        return MStatus(MStatus.kSuccess)

    def setDefault(self, matrix):
        self._spec()["default"] = list(matrix)
        return None


class MFnMessageAttribute(MFnAttribute):
    """A message attribute: a connection-only attribute."""

    def create(self, longName, shortName):
        self._obj = _fn_new_attr(MFn.kMessageAttribute, longName, shortName, "bool", False, hidden=True, storable=False)
        return self.object()


class MFnGenericAttribute(MFnAttribute):
    """A generic attribute: the data, numeric, unit and plug-in types it accepts."""

    def create(self, longName, shortName):
        self._obj = _fn_new_attr(MFn.kGenericAttribute, longName, shortName, "float", 0.0)
        return self.object()

    def _accepted(self):
        return self._spec().setdefault("accepted", {"data": [], "numeric": [], "units": [], "ids": []})

    @staticmethod
    def _number(value, low, high, what):
        try:
            number = int(value)
        except (TypeError, ValueError):
            _fn_fail("(kInvalidParameter): Unknown %s" % (what,))
        if not low <= number <= high:
            _fn_fail("(kInvalidParameter): Unknown %s" % (what,))
        return number

    def _accept(self, bucket, value, what):
        seen = self._accepted()[bucket]
        if value in seen:
            _fn_fail(status="kFailure", message="%s is already accepted" % (what,))
        seen.append(value)

    def _drop(self, bucket, value, what):
        seen = self._accepted()[bucket]
        if value not in seen:
            _fn_fail(status="kFailure", message="%s is not accepted" % (what,))
        seen.remove(value)

    def addDataAccept(self, newType):
        value = self._number(newType, 0, MFnData.kLast, "data type")
        self._accept("data", value, "data type %d" % value)
        return None

    def addNumericDataAccept(self, newType):
        value = self._number(newType, 1, MFnNumericData.kLast, "numeric type")
        self._accept("numeric", value, "numeric type %d" % value)
        return None

    def addAccept(self, newType):
        value = newType.id() if isinstance(newType, MTypeId) else int(newType)
        if value <= 0:
            _fn_fail("(kInvalidParameter): A type id must be positive")
        self._accept("ids", value, "type id 0x%x" % value)
        return None

    def removeDataAccept(self, oldType):
        value = self._number(oldType, 0, MFnData.kLast, "data type")
        self._drop("data", value, "data type %d" % value)
        return None

    def removeNumericDataAccept(self, oldType):
        value = self._number(oldType, 1, MFnNumericData.kLast, "numeric type")
        self._drop("numeric", value, "numeric type %d" % value)
        return None

    def removeAccept(self, oldType):
        value = oldType.id() if isinstance(oldType, MTypeId) else int(oldType)
        self._drop("ids", value, "type id 0x%x" % value)
        return None

    def addNumericType(self, value):
        self.addNumericDataAccept(value)
        return self

    def addUnitType(self, value):
        number = self._number(value, 0, MTime.kLast, "unit type")
        self._accept("units", number, "unit type %d" % number)
        return self

    def addDataType(self, value):
        self.addDataAccept(value)
        return self

    def addTypeId(self, value):
        self.addAccept(value)
        return self


class MFnTypedAttribute(MFnAttribute):
    """A typed attribute: its data kind and the default data object it carries."""

    def create(self, longName, shortName, dataType, defaultValue=None):
        if isinstance(dataType, MTypeId):
            self._obj = _fn_new_attr(MFn.kTypedAttribute, longName, shortName, "data", None, data=MFnData.kPlugin, typeId=dataType.id())
            return self.object()
        t = {MFnData.kString: "string", MFnData.kMatrix: "matrix", MFnData.kMesh: "mesh"}.get(int(dataType))
        if t is None:
            _fn_not_implemented("Typed attributes of that data type aren't available")
        held = None
        if isinstance(defaultValue, MObject) and defaultValue._kind == "data":
            held = defaultValue
        spec = {"data": int(dataType)}
        if held is not None:
            spec["defaultObject"] = held
        self._obj = _fn_new_attr(MFn.kTypedAttribute, longName, shortName, t, None, **spec)
        return self.object()

    def attrType(self):
        return self._spec().get("data", MFnData.kInvalid)

    def getDefault(self, defaultCustomData, status=None):
        _fn_ok(status)
        held = self._spec().get("defaultObject")
        if held is not None and defaultCustomData is not None:
            for slot in ("_kind", "_id", "_attr", "_comp", "_data", "_fn", "_state"):
                setattr(defaultCustomData, slot, getattr(held, slot, None))
        return None

    def setDefault(self, defaultCustomData, status=None):
        _fn_ok(status)
        if not isinstance(defaultCustomData, MObject) or defaultCustomData.isNull() or defaultCustomData._kind != "data":
            _fn_fail(status="kFailure", message="Unexpected Internal Failure")
        self._spec()["defaultObject"] = defaultCustomData
        return None

    def isDefault(self):
        return self._spec().get("defaultObject") is not None


class MFnLightDataAttribute(MFnBase):
    """The compound light-data attribute: its eight fixed children and the default light they carry."""

    _check = MFnAttribute._check
    _spec = MFnAttribute._spec

    _FIELDS = ("direction", "intensity", "ambient", "diffuse", "specular", "shadowFraction",
               "preShadowIntensity", "blindData")

    def create(self, longName, shortName, direction, intensity, ambient, diffuse, specular,
               shadowFraction, preShadowIntensity, blindData):
        self._obj = _fn_new_attr(MFn.kLightDataAttribute, longName, shortName, "compound", None,
                                 children=[getattr(a, "_attr", {"name": n, "short": "", "type": "float"})
                                           for n, a in zip(self._FIELDS, (direction, intensity, ambient, diffuse,
                                                                          specular, shadowFraction, preShadowIntensity,
                                                                          blindData))],
                                 lightDefault=[0.0, 0.0, -1.0, 1.0, 1.0, 1.0, False, True, True, 1.0, 1.0, 0])
        return self.object()

    def child(self, index):
        kids = self._spec().get("children") or []
        i = int(index)
        if not 0 <= i < len(kids):
            _fn_fail("(kInvalidParameter): No child with that index")
        spec = kids[i]
        o = MObject()
        o._kind = "attr"
        o._attr = spec
        o._fn = _fn_attr_fn(spec.get("type", "float"))
        return o

    def getDefault(self, dx, dy, dz, ix, iy, iz, ambient, diffuse, specular, sx, sy, blind):
        values = self._spec().get("lightDefault", [0.0, 0.0, -1.0, 1.0, 1.0, 1.0, 1.0, 1.0, False, True, True, 0])
        for dst, value in zip((dx, dy, dz, ix, iy, iz, ambient, diffuse, specular, sx, sy, blind), values):
            _fn_out(dst, value)
        return MStatus(MStatus.kSuccess)

    def setDefault(self, dx, dy, dz, ix, iy, iz, ambient, diffuse, specular, sx, sy, blind):
        self._spec()["lightDefault"] = [float(dx), float(dy), float(dz), float(ix), float(iy), float(iz),
                                        bool(ambient), bool(diffuse), bool(specular), float(sx), float(sy), int(blind)]
        return self


# The attribute members the light-data function set carries, matching the reference's smaller attribute surface.
for _n in ("name", "shortName", "isReadable", "setReadable", "isWritable", "setWritable", "isConnectable",
           "setConnectable", "isStorable", "setStorable", "isCached", "setCached", "isArray", "setArray",
           "isKeyable", "setKeyable", "isChannelBoxFlagSet", "setChannelBox", "isHidden", "setHidden",
           "isUsedAsColor", "setUsedAsColor", "isDynamic", "isWorldSpace", "setWorldSpace", "isUsedAsFilename",
           "setUsedAsFilename", "setNiceNameOverride", "isFreeToChange", "accepts", "acceptsAttribute", "parent",
           "getAddAttrCmd", "hasCategory", "addToCategory", "removeFromCategory", "getCategories", "isExtension",
           "affectsAppearance", "disconnectBehavior", "setDisconnectBehavior", "isChannelBox", "isIndeterminant"):
    setattr(MFnLightDataAttribute, _n, getattr(MFnAttribute, _n))
del _n


# ---------------------------------------------------------------------------------------------------------------------
# Data values


class MFnData(MFnBase):
    """The data object function set: the data kind of the value it holds."""

    kInvalid = 0
    kNumeric = 1
    kPlugin = 2
    kPluginGeometry = 3
    kString = 4
    kMatrix = 5
    kStringArray = 6
    kDoubleArray = 7
    kFloatArray = 8
    kIntArray = 9
    kPointArray = 10
    kVectorArray = 11
    kMatrixArray = 12
    kComponentList = 13
    kMesh = 14
    kLattice = 15
    kNurbsCurve = 16
    kNurbsSurface = 17
    kSphere = 18
    kDynArrayAttrs = 19
    kDynSweptGeometry = 20
    kSubdSurface = 21
    kNObject = 22
    kNId = 23
    kAny = 24
    kFalloffFunction = 25
    kLast = 26

    def _check(self, obj):
        if obj._kind != "data":
            _fn_fail()

    def type(self):
        o = self._obj
        if o._kind != "data":
            return self.kInvalid
        return _FN_DATA_KIND.get(o._fn, self.kInvalid)


_FN_DATA_KIND = {
    MFn.kNumericData: 1, MFn.kPluginData: 2, MFn.kPluginGeometryData: 3, MFn.kStringData: 4,
    MFn.kMatrixData: 5, MFn.kStringArrayData: 6, MFn.kDoubleArrayData: 7, MFn.kFloatArrayData: 8,
    MFn.kIntArrayData: 9, MFn.kPointArrayData: 10, MFn.kVectorArrayData: 11, MFn.kMatrixArrayData: 12,
    MFn.kComponentListData: 13, MFn.kMeshData: 14, MFn.kLatticeData: 15, MFn.kNurbsCurveData: 16,
    MFn.kNurbsSurfaceData: 17, MFn.kSphereData: 18, MFn.kDynArrayAttrsData: 19,
    MFn.kDynSweptGeometryData: 20, MFn.kSubdivData: 21, MFn.kNObjectData: 22, MFn.kNIdData: 23,
}


class MFnNumericData(MFnData):
    """A numeric data value: its numeric kind and the numbers it stores."""

    kInvalid = 0
    kBoolean = 1
    kByte = 2
    kChar = 3
    kShort = 4
    k2Short = 5
    k3Short = 6
    kLong = 7
    kInt = 7
    k2Long = 8
    k2Int = 8
    k3Long = 9
    k3Int = 9
    kInt64 = 10
    kFloat = 11
    k2Float = 12
    k3Float = 13
    kDouble = 14
    k2Double = 15
    k3Double = 16
    k4Double = 17
    kAddr = 18
    kLast = 19

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kNumericData:
            _fn_fail()

    def create(self, dataType, status=None):
        o = MObject()
        o._kind, o._fn, o._data, o._comp = "data", MFn.kNumericData, [], int(dataType)
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def numericType(self, status=None):
        _fn_ok(status)
        kind = getattr(self._obj, "_comp", None)
        return int(kind) if kind is not None else self.kDouble

    def type(self):
        return MFn.kNumericData

    def getData(self, status=None):
        _fn_ok(status)
        d = self._obj._data
        return list(d) if isinstance(d, (list, tuple)) else [d]

    def setData(self, value):
        self._obj._data = list(value) if isinstance(value, (list, tuple)) else [value]
        return self

    def _get(self, count, dsts):
        values = self.getData()
        for i, dst in enumerate(dsts):
            _fn_out(dst, values[i] if i < len(values) else 0)
        return MStatus(MStatus.kSuccess)

    def _set(self, values):
        self._obj._data = list(values)
        return self

    def getData2Short(self, a, b, status=None): return self._get(2, (a, b))
    def getData2Int(self, a, b, status=None): return self._get(2, (a, b))
    def getData2Float(self, a, b, status=None): return self._get(2, (a, b))
    def getData2Double(self, a, b, status=None): return self._get(2, (a, b))
    def getData3Short(self, a, b, c, status=None): return self._get(3, (a, b, c))
    def getData3Int(self, a, b, c, status=None): return self._get(3, (a, b, c))
    def getData3Float(self, a, b, c, status=None): return self._get(3, (a, b, c))
    def getData3Double(self, a, b, c, status=None): return self._get(3, (a, b, c))
    def getData4Double(self, a, b, c, d, status=None): return self._get(4, (a, b, c, d))

    def setData2Short(self, a, b): return self._set((int(a), int(b)))
    def setData2Int(self, a, b): return self._set((int(a), int(b)))
    def setData2Float(self, a, b): return self._set((float(a), float(b)))
    def setData2Double(self, a, b): return self._set((float(a), float(b)))
    def setData3Short(self, a, b, c): return self._set((int(a), int(b), int(c)))
    def setData3Int(self, a, b, c): return self._set((int(a), int(b), int(c)))
    def setData3Float(self, a, b, c): return self._set((float(a), float(b), float(c)))
    def setData3Double(self, a, b, c): return self._set((float(a), float(b), float(c)))
    def setData4Double(self, a, b, c, d): return self._set((float(a), float(b), float(c), float(d)))


class _FnArrayData(MFnData):
    """A data value holding an array: created empty or from an array, read and written in place."""

    _fn_kind = MFn.kDoubleArrayData
    _array_type = MDoubleArray

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != self._fn_kind:
            _fn_fail("(kInvalidParameter): The object is not this kind of array data")

    def _items(self):
        if self._obj.isNull():
            return []
        if self._obj._data is None:
            self._obj._data = []
        return self._obj._data

    def _item(self, value):
        return value

    def create(self, array=None, status=None):
        o = MObject()
        o._kind, o._fn = "data", self._fn_kind
        o._data = [self._item(v) for v in (array if array is not None else [])]
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def array(self, status=None):
        _fn_ok(status)
        return self._array_type([self._item(v) for v in self._items()])

    def copyTo(self, out, status=None):
        _fn_ok(status)
        out[:] = [self._item(v) for v in self._items()]
        return None

    def length(self, status=None):
        _fn_ok(status)
        return len(self._items())

    def type(self):
        return MFn.kInvalid if self._obj.isNull() else self._fn_kind

    def __len__(self):
        return len(self._items())

    def __getitem__(self, index):
        return self._items()[index]

    def __setitem__(self, index, value):
        self._items()[index] = self._item(value)


class MFnDoubleArrayData(_FnArrayData):
    """A double array data value."""

    _fn_kind = MFn.kDoubleArrayData
    _array_type = MDoubleArray

    def _item(self, value):
        return float(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fn_fail("(kInvalidParameter): set takes an array, or one element and its index")
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            raise IndexError("array index out of range")
        items[index] = self._item(value)
        return None


class MFnFloatArrayData(_FnArrayData):
    """A float array data value."""

    _fn_kind = MFn.kFloatArrayData
    _array_type = MFloatArray

    def _item(self, value):
        return float(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fn_fail("(kInvalidParameter): set takes the whole array, or one element and its index")
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            _fn_fail(status="kFailure", message="(kFailure): The index is outside the array")
        items[index] = self._item(value)
        return None


class MFnStringArrayData(_FnArrayData):
    """A string array data value."""

    _fn_kind = MFn.kStringArrayData
    _array_type = MStringArray

    def _item(self, value):
        return str(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fn_fail("(kInvalidParameter): set takes the whole array, or one string and its index")
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            _fn_fail(status="kFailure", message="(kFailure): The index is outside the array")
        items[index] = self._item(value)
        return None


class _FnStatusArrayData(_FnArrayData):
    """Array data whose writers and readers answer with an MStatus, as the C++ int arrays do."""

    def _item(self, value):
        return int(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return MStatus(MStatus.kSuccess)
        if len(args) != 2:
            return MStatus(MStatus.kFailure)
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            return MStatus(MStatus.kFailure)
        items[index] = self._item(value)
        return MStatus(MStatus.kSuccess)

    def copyTo(self, out, status=None):
        out[:] = [self._item(v) for v in self._items()]
        return MStatus(MStatus.kSuccess)

    def length(self, status=None):
        _fn_ok(status)
        return len(self._items())


class MFnIntArrayData(_FnStatusArrayData):
    """An int array data value."""

    _fn_kind = MFn.kIntArrayData
    _array_type = MIntArray


class MFnUintArrayData(_FnStatusArrayData):
    """An unsigned int array data value; the values are 32-bit."""

    _fn_kind = MFn.kUintArrayData
    _array_type = MUintArray

    def _item(self, value):
        return int(value) & 0xFFFFFFFF


class MFnUInt64ArrayData(_FnStatusArrayData):
    """A 64-bit unsigned array data value."""

    _fn_kind = MFn.kUInt64ArrayData
    _array_type = MUint64Array

    def _item(self, value):
        return int(value) & 0xFFFFFFFFFFFFFFFF


class MFnPointArrayData(_FnArrayData):
    """A point array data value."""

    _fn_kind = MFn.kPointArrayData
    _array_type = MPointArray

    def _item(self, value):
        return MPoint(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fn_fail("(kInvalidParameter): set takes an array, or one point and its index")
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            raise IndexError("array index out of range")
        items[index] = self._item(value)
        return None


class MFnVectorArrayData(_FnArrayData):
    """A vector array data value."""

    _fn_kind = MFn.kVectorArrayData
    _array_type = MVectorArray

    def type(self):
        return self._fn_kind

    def _item(self, value):
        return MVector(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fn_fail("(kInvalidParameter): set takes an array, or one vector and its index")
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            _fn_fail(status="kFailure", message="(kFailure): The index is outside the array")
        items[index] = self._item(value)
        return None


class MFnFloatVectorArrayData(_FnStatusArrayData):
    """A float-vector array data value."""

    _fn_kind = MFn.kFloatVectorArrayData
    _array_type = MFloatVectorArray

    def _item(self, value):
        return MFloatVector(value)


class MFnMatrixArrayData(_FnArrayData):
    """A matrix array data value."""

    _fn_kind = MFn.kMatrixArrayData
    _array_type = MMatrixArray

    def type(self):
        return self._fn_kind

    def _item(self, value):
        return MMatrix(value)

    def set(self, *args):
        items = self._items()
        if len(args) == 1:
            items[:] = [self._item(v) for v in args[0]]
            return None
        if len(args) != 2:
            _fn_fail("(kInvalidParameter): set takes an array, or one matrix and its index")
        value, index = args
        if isinstance(index, bool) or not isinstance(index, int) or not 0 <= index < len(items):
            _fn_fail(status="kFailure", message="(kFailure): The index is outside the array")
        items[index] = self._item(value)
        return None


class MFnStringData(MFnData):
    """A string data value."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kStringData:
            _fn_fail()

    def create(self, string=None, status=None):
        o = MObject()
        o._kind, o._fn = "data", MFn.kStringData
        o._data = "" if string is None else str(string)
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def string(self, status=None):
        _fn_ok(status)
        return str(self._obj._data or "")

    def set(self, string):
        self._obj._data = str(string)
        return self

    def type(self):
        return MFn.kStringData


class MFnMatrixData(MFnData):
    """A matrix data value, which remembers whether it came from a transformation."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kMatrixData:
            _fn_fail()

    def create(self, matrix=None, status=None):
        o = MObject()
        o._kind, o._fn = "data", MFn.kMatrixData
        o._state = {"transformation": hasattr(matrix, "asMatrix") and not isinstance(matrix, MMatrix)}
        if o._state["transformation"]:
            o._data = MMatrix(matrix.asMatrix())
        elif matrix is None:
            o._data = MMatrix()
        else:
            o._data = MMatrix(matrix)
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def isTransformation(self):
        return bool(self._obj._state.get("transformation", False))

    def matrix(self):
        return MMatrix(self._obj._data)

    def transformation(self):
        return MTransformationMatrix(MMatrix(self._obj._data))

    def set(self, matrix):
        if hasattr(matrix, "asMatrix") and not isinstance(matrix, MMatrix):
            self._obj._data = MMatrix(matrix.asMatrix())
            self._obj._state["transformation"] = True
        else:
            self._obj._data = MMatrix(matrix)
            self._obj._state["transformation"] = False
        return self

    def type(self):
        return MFn.kMatrixData


class MFnSphereData(MFnData):
    """A sphere data value: its radius."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kSphereData:
            _fn_fail("(kInvalidParameter): the object is not sphere data")

    def create(self, radius=1.0, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kSphereData, [float(radius)]
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def radius(self, status=None):
        self._check(self._obj)
        _fn_ok(status)
        return float(self._obj._data[0])

    def setRadius(self, radius):
        self._check(self._obj)
        self._obj._data[0] = float(radius)
        return None

    def type(self):
        return MFnData.kSphere


class MFnLatticeData(MFnData):
    """Lattice geometry as a value; the host keeps no lattice geometry, so the value carries none."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kLatticeData:
            _fn_fail("(kInvalidParameter): Object is not lattice data")

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kLatticeData, None
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def lattice(self, status=None):
        _fn_ok(status)
        self._check(self._obj)
        return MObject()

    def type(self):
        return MFn.kLatticeData


class MFnSubdData(MFnData):
    """An empty subdivision-surface data value."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kSubdivData:
            _fn_fail()

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kSubdivData, None
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def type(self):
        return MFn.kSubdivData


class MFnNurbsCurveData(MFnData):
    """An empty NURBS-curve data value."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kNurbsCurveData:
            _fn_fail()

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kNurbsCurveData, None
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def type(self):
        return MFn.kNurbsCurveData


class MFnNurbsSurfaceData(MFnData):
    """An empty NURBS-surface data value."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kNurbsSurfaceData:
            _fn_fail()

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kNurbsSurfaceData, None
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def type(self):
        return MFn.kNurbsSurfaceData


class MFnMeshData(MFnData):
    """An empty mesh data value."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kMeshData:
            _fn_fail()

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kMeshData, None
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def type(self):
        return MFn.kMeshData


class MFnPluginData(MFnData):
    """A plug-in data value: the registered type id its data has."""

    def _check(self, obj):
        if obj._kind not in ("data", "plugin"):
            _fn_fail()
        if obj._kind == "data" and obj._fn != MFn.kPluginData:
            _fn_fail()

    def create(self, data=None, status=None):
        tid = data.id() if isinstance(data, MTypeId) else (int(data) if data is not None else None)
        made = None
        if tid is not None:
            for module in list(_fn_sys.modules.values()):
                registry = getattr(module, "_data_classes", None)
                if not isinstance(registry, dict):
                    continue
                for entry in registry.values():
                    if isinstance(entry, dict) and getattr(entry.get("id"), "id", lambda: None)() == tid:
                        try:
                            made = entry["creator"]()
                        except Exception:
                            made = None
                        break
                if made is not None:
                    break
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kPluginData, made
        o._state = {"typeId": tid}
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def type(self):
        return MFn.kPluginData

    def typeId(self, status=None):
        _fn_ok(status)
        tid = self._obj._state.get("typeId") if self._obj._state else None
        return MTypeId(tid) if tid is not None else MTypeId(0)

    def data(self):
        return self._obj._data

    def constData(self):
        return self._obj._data


class MFnFalloffData(MFnData):
    """A falloff value: create keeps the function, call runs it."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kPluginData:
            _fn_fail()

    def create(self, function, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kPluginData, {"falloff": function}
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def call(self, accessor):
        d = self._obj._data
        if not isinstance(d, dict) or "falloff" not in d:
            _fn_fail("(kFailure): The falloff data has no function")
        return d["falloff"](accessor)

    def type(self):
        return MFn.kPluginData


# ---------------------------------------------------------------------------------------------------------------------
# Components


class _FnWeight:
    """The influence and seam pair a component keeps per element."""

    __slots__ = ("_i", "_s")

    def __init__(self, influence=0.0, seam=0.0):
        if isinstance(influence, _FnWeight):
            self._i, self._s = influence._i, influence._s
        else:
            self._i, self._s = float(influence), float(seam)

    def influence(self):
        return self._i

    def seam(self):
        return self._s

    def setInfluence(self, value):
        self._i = float(value)
        return None

    def setSeam(self, value):
        self._s = float(value)
        return None

    @classmethod
    def className(cls):
        return "MWeight"

    def __repr__(self):
        return "MWeight(%s, %s)" % (self._i, self._s)


def _fn_weight_pair(value):
    if hasattr(value, "influence") and hasattr(value, "seam"):
        return float(value.influence()), float(value.seam())
    if isinstance(value, (int, float)):
        return float(value), 0.0
    pair = list(value)
    return (float(pair[0]), float(pair[1]) if len(pair) > 1 else 0.0)


class MFnComponent(MFnBase):
    """A component: its elements, completeness and the weight it keeps per element."""

    def _check(self, obj):
        if obj._kind != "comp":
            _fn_fail()

    def elementCount(self):
        return len(self._obj._comp)

    def componentType(self):
        return self._obj._fn

    def _weights(self, create=False):
        st = self._obj._state
        got = st.get("weights")
        if got is None and create:
            got = [None] * len(self._obj._comp)
            st["weights"] = got
        if got is not None:
            while len(got) < len(self._obj._comp):
                got.append(None)
        return got

    def hasWeights(self):
        got = self._weights()
        return bool(got) and any(w is not None for w in got)

    def isComplete(self):
        return bool(self._obj._state.get("complete", False))

    def setComplete(self, complete=True):
        self._obj._state["complete"] = bool(complete)
        return None

    def weight(self, index):
        got = self._weights()
        i = int(index)
        if not 0 <= i < len(self._obj._comp):
            _fn_fail(status="kFailure", message="(kFailure): Object does not exist")
        if got is None or got[i] is None:
            _fn_fail(status="kFailure", message="(kFailure): Object does not exist")
        pair = got[i]
        weight_type = globals().get("MWeight", _FnWeight)
        return weight_type(pair[0], pair[1])

    def setWeight(self, index, weight):
        i = int(index)
        if not 0 <= i < len(self._obj._comp):
            _fn_fail(status="kInvalidParameter", message="(kInvalidParameter): Index not in valid range")
        got = self._weights(create=True)
        got[i] = _fn_weight_pair(weight)
        return None

    def setWeights(self, weight):
        pair = _fn_weight_pair(weight)
        got = self._weights(create=True)
        for i in range(len(got)):
            got[i] = pair
        return None

    def isEmpty(self):
        return not self._obj._comp

    def isEqual(self, other):
        if isinstance(other, MObject):
            return sorted(self._obj._comp) == sorted(other._comp)
        return isinstance(other, MFnComponent) and sorted(self._obj._comp) == sorted(other._obj._comp)

    def isElementCount(self, count=None):
        if count is None:
            return True
        return len(self._obj._comp) == int(count)

    def isComponentType(self, kind):
        return self._obj._fn == kind

    def isHasWeights(self):
        return self.hasWeights()


class MFnSingleIndexedComponent(MFnComponent):
    """A component with one index per element, such as mesh vertices, edges or faces."""

    def create(self, componentType):
        self._obj = _fn_component(componentType, [])
        return self._obj

    def addElement(self, index):
        self._obj._comp.append(int(index))
        return self

    def addElements(self, elements):
        self._obj._comp.extend(int(i) for i in elements)
        return self

    def element(self, index):
        return self._obj._comp[int(index)]

    def elementMax(self):
        ids = self._obj._comp
        return max(int(i) for i in ids) + 1 if ids else 0

    def getElements(self, out=None):
        if out is not None:
            out[:] = list(self._obj._comp)
            return None
        return MIntArray(self._obj._comp)

    def setCompleteData(self, count):
        self._obj._comp = list(range(int(count)))
        self._obj._state["complete"] = True
        return self

    def getCompleteData(self):
        return len(self._obj._comp)


class MFnUint64SingleIndexedComponent(MFnComponent):
    """A single-indexed component whose elements are 64-bit unsigned ids."""

    def create(self, componentType):
        self._obj = _fn_component(componentType, [])
        return self._obj

    def addElement(self, index):
        self._obj._comp.append(int(index) & 0xFFFFFFFFFFFFFFFF)
        return MStatus(MStatus.kSuccess)

    def addElements(self, elements):
        self._obj._comp.extend(int(i) & 0xFFFFFFFFFFFFFFFF for i in elements)
        return MStatus(MStatus.kSuccess)

    def element(self, index, status=None):
        i = int(index)
        if not 0 <= i < len(self._obj._comp):
            _fn_status(status, MStatus.kFailure)
            return 0
        _fn_ok(status)
        return self._obj._comp[i]

    def getElements(self, out, status=None):
        _fn_ok(status)
        out[:] = list(self._obj._comp)
        return MStatus(MStatus.kSuccess)

    def setCompleteData(self, count):
        self._obj._comp = list(range(int(count)))
        self._obj._state["complete"] = True
        return MStatus(MStatus.kSuccess)

    def getCompleteData(self, out=None, status=None):
        _fn_ok(status)
        if out is not None:
            _fn_out(out, len(self._obj._comp))
            return MStatus(MStatus.kSuccess)
        return len(self._obj._comp)


class MFnDoubleIndexedComponent(MFnComponent):
    """A component with a pair of indices per element, such as surface CVs."""

    def create(self, componentType):
        self._obj = _fn_component(componentType, [])
        return self._obj

    def addElement(self, u, v):
        self._obj._comp.append((int(u), int(v)))
        return self

    def addElements(self, us, vs):
        self._obj._comp.extend((int(a), int(b)) for a, b in zip(us, vs))
        return self

    def getElement(self, index, u=None, v=None):
        pair = self._obj._comp[int(index)]
        if u is not None:
            _fn_out(u, pair[0])
            _fn_out(v, pair[1])
            return None
        return pair

    def getElements(self, us=None, vs=None):
        if us is not None:
            us[:] = [a for a, _ in self._obj._comp]
            if vs is not None:
                vs[:] = [b for _, b in self._obj._comp]
            return None
        return (MIntArray([a for a, _ in self._obj._comp]), MIntArray([b for _, b in self._obj._comp]))

    def setCompleteData(self, maxU, maxV):
        u, v = int(maxU), int(maxV)
        self._obj._comp = [(a, b) for a in range(u) for b in range(v)]
        self._obj._state["complete"] = (u, v)
        self._obj._state["complete_flag"] = True
        return self

    def getCompleteData(self, u=None, v=None):
        if u is None:
            return self._obj._state.get("complete", (0, 0))
        pair = self._obj._state.get("complete", (0, 0))
        _fn_out(u, pair[0])
        _fn_out(v, pair[1])
        return None

    def isComplete(self):
        return bool(self._obj._state.get("complete_flag", False))


class MFnTripleIndexedComponent(MFnComponent):
    """A component with three indices per element, such as a vertex-face pair on a surface."""

    def create(self, componentType):
        self._obj = _fn_component(componentType, [])
        return self._obj

    def addElement(self, s, t, u):
        self._obj._comp.append((int(s), int(t), int(u)))
        return self

    def addElements(self, ss, ts, us):
        self._obj._comp.extend((int(a), int(b), int(c)) for a, b, c in zip(ss, ts, us))
        return self

    def getElement(self, index, s=None, t=None, u=None):
        triple = self._obj._comp[int(index)]
        if s is not None:
            _fn_out(s, triple[0])
            _fn_out(t, triple[1])
            _fn_out(u, triple[2])
            return None
        return triple

    def getElements(self, ss=None, ts=None, us=None):
        if ss is not None:
            ss[:] = [a for a, _, _ in self._obj._comp]
            if ts is not None:
                ts[:] = [b for _, b, _ in self._obj._comp]
            if us is not None:
                us[:] = [c for _, _, c in self._obj._comp]
            return None
        return (MIntArray([a for a, _, _ in self._obj._comp]),
                MIntArray([b for _, b, _ in self._obj._comp]),
                MIntArray([c for _, _, c in self._obj._comp]))

    def setCompleteData(self, maxS, maxT, maxU):
        s, t, u = int(maxS), int(maxT), int(maxU)
        self._obj._comp = [(a, b, c) for a in range(s) for b in range(t) for c in range(u)]
        self._obj._state["complete"] = (s, t, u)
        self._obj._state["complete_flag"] = True
        return self

    def getCompleteData(self, s=None, t=None, u=None):
        if s is None:
            return self._obj._state.get("complete", (0, 0, 0))
        triple = self._obj._state.get("complete", (0, 0, 0))
        _fn_out(s, triple[0])
        _fn_out(t, triple[1])
        _fn_out(u, triple[2])
        return None

    def isComplete(self):
        return bool(self._obj._state.get("complete_flag", False))


class MFnComponentListData(MFnData):
    """A data value holding components."""

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kComponentListData:
            _fn_fail()

    def _items(self):
        if self._obj.isNull():
            _fn_fail("(kInvalidParameter): no data object")
        if self._obj._data is None:
            self._obj._data = []
        return self._obj._data

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kComponentListData, []
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def length(self, status=None):
        _fn_ok(status)
        return len(self._items())

    def has(self, obj, status=None):
        _fn_ok(status)
        return any(item == obj for item in self._items())

    def __len__(self):
        return len(self._items())

    def __getitem__(self, index):
        i = int(index)
        if not 0 <= i < len(self._items()):
            raise IndexError("MFnComponentListData index out of range")
        return MObject(self._items()[i])

    def add(self, obj):
        if not isinstance(obj, MObject) or obj._kind != "comp":
            _fn_fail("(kInvalidParameter): The object is not a component")
        self._items().append(MObject(obj))
        return None

    def remove(self, which):
        items = self._items()
        if isinstance(which, int) and not isinstance(which, bool):
            if not 0 <= which < len(items):
                _fn_fail("(kInvalidParameter): Index out of range")
            del items[which]
            return None
        for i, item in enumerate(items):
            if item == which:
                del items[i]
                return None
        _fn_fail("(kInvalidParameter): The component is not in the list")

    def clear(self):
        self._items().clear()
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Geometry data


_FN_GEOMETRY_STATE = {}
_FN_COMPONENT_LETTERS = {MFn.kMeshVertComponent: "vtx", MFn.kMeshEdgeComponent: "e", MFn.kMeshPolygonComponent: "f"}


def _fn_component_kind(comp):
    if not isinstance(comp, MObject) or comp._kind != "comp":
        _fn_fail()
    return comp._fn, list(comp._comp)


def _fn_compress_ids(ids):
    out = []
    for value in sorted(ids):
        if out and value == out[-1][1] + 1:
            out[-1] = (out[-1][0], value)
        else:
            out.append((value, value))
    return out


def _fn_component_selector(fn, ids):
    letter = _FN_COMPONENT_LETTERS.get(fn)
    if letter is None:
        _fn_not_implemented("component type cannot be a tag or group")
    plain = [x for x in ids if isinstance(x, int)]
    pieces = []
    for a, b in _fn_compress_ids(plain):
        pieces.append(str(a) if a == b else "%d:%d" % (a, b))
    return letter, ",".join(pieces)


class MFnGeometryData(MFnBase):
    """Geometry as a value: its matrix, object groups and component tags."""

    kAuto = 0
    kNull = 1
    kVerts = 2
    kEdges = 3
    kFaces = 4
    kUnsupported = 5
    kInvalidGroup = 0
    kEmptyGroup = 1
    kCompleteGroup = 2
    kPartialGroup = 3

    def _check(self, obj):
        if not isinstance(obj, MObject):
            _fn_fail()
        if obj._kind == "data" and obj._fn in (MFn.kMeshData, MFn.kGeometryData):
            return
        if getattr(obj, "_source", None):
            return
        _fn_fail()

    def type(self):
        return MFn.kGeometryData

    def _node(self):
        src = getattr(self._obj, "_source", None) or ""
        return src.partition(".")[0]

    def _key(self):
        node = self._node()
        if node:
            return ("node", node)
        return ("data", id(getattr(self._obj, "_data", None)) or id(self._obj))

    def _state(self):
        return _FN_GEOMETRY_STATE.setdefault(self._key(), {"matrix": None, "groups": [], "comps": {}, "tags": {}})

    def setMatrix(self, matrix):
        flat = list(matrix._m) if hasattr(matrix, "_m") else [float(v) for v in matrix]
        self._state()["matrix"] = flat
        return self

    def getMatrix(self, matrix):
        now = self._state()["matrix"]
        if now is not None:
            matrix._m = list(now)
        return self

    def matrixIsIdentity(self):
        now = self._state()["matrix"]
        return now is None or now == list(MMatrix()._m)

    def matrixIsNotIdentity(self):
        return not self.matrixIsIdentity()

    def hasObjectGroup(self, group_id):
        return int(group_id) in self._state()["groups"]

    def addObjectGroup(self, group_id):
        st = self._state()
        if int(group_id) not in st["groups"]:
            st["groups"].append(int(group_id))
        return self

    def removeObjectGroup(self, group_id):
        st = self._state()
        if int(group_id) in st["groups"]:
            st["groups"].remove(int(group_id))
            st["comps"].pop(int(group_id), None)
        return self

    def changeObjectGroupId(self, old_id, new_id):
        st = self._state()
        old, new = int(old_id), int(new_id)
        if old in st["groups"]:
            st["groups"][st["groups"].index(old)] = new
            if old in st["comps"]:
                st["comps"][new] = st["comps"].pop(old)
        return self

    def objectGroupCount(self):
        return len(self._state()["groups"])

    def objectGroup(self, index):
        groups = self._state()["groups"]
        i = int(index)
        return groups[i] if 0 <= i < len(groups) else 0

    def _group_at(self, index):
        groups = self._state()["groups"]
        i = int(index)
        if not 0 <= i < len(groups):
            _fn_fail("(kInvalidParameter): No element at given index")
        return groups[i]

    def objectGroupType(self, index):
        got = self._state()["comps"].get(self._group_at(index))
        if got is None:
            _fn_fail("(kInvalidParameter): No element at given index")
        return got[0]

    def objectGroupComponent(self, index):
        got = self._state()["comps"].get(self._group_at(index))
        if got is None:
            _fn_fail("(kInvalidParameter): No element at given index")
        return _fn_component(got[0], got[1])

    def _group_total(self, fn):
        node = self._node()
        if node:
            try:
                if fn == MFn.kMeshEdgeComponent:
                    return int(_fn_cmds.polyEvaluate(node, edge=True))
                if fn == MFn.kMeshPolygonComponent:
                    return int(_fn_cmds.polyEvaluate(node, face=True))
                return int(_fn_cmds.polyEvaluate(node, vertex=True))
            except RuntimeError:
                pass
        return 0

    def _group_state(self, group_id):
        st = self._state()
        gid = int(group_id)
        if gid not in st["groups"]:
            return self.kInvalidGroup
        got = st["comps"].get(gid)
        if not got or not got[1]:
            return self.kEmptyGroup
        ids = {x for x in got[1] if not isinstance(x, tuple)}
        if ids and len(ids) >= self._group_total(got[0]):
            return self.kCompleteGroup
        return self.kPartialGroup

    def objectGroupSubsetState(self, group_id):
        return self._group_state(group_id)

    def _store_group_comp(self, group_id, comp, mode):
        st = self._state()
        gid = int(group_id)
        if gid not in st["groups"]:
            st["groups"].append(gid)
        have = st["comps"].get(gid)
        fn, ids = _fn_component_kind(comp)
        if mode == "replace" or have is None or have[0] != fn:
            now = list(ids)
        else:
            current = set(have[1])
            if mode == "add":
                now = list(have[1]) + [x for x in ids if x not in current]
            else:
                drop = set(ids)
                now = [x for x in have[1] if x not in drop]
        st["comps"][gid] = (fn, now)

    def setObjectGroupComponent(self, group_id, comp):
        self._store_group_comp(group_id, comp, "replace")
        return self

    def addObjectGroupComponent(self, group_id, comp):
        self._store_group_comp(group_id, comp, "add")
        return self

    def removeObjectGroupComponent(self, group_id, comp):
        self._store_group_comp(group_id, comp, "remove")
        return self

    def copyObjectGroups(self, other):
        st, src = self._state(), MFnGeometryData(other)._state()
        st["groups"] = list(src["groups"])
        st["comps"] = {k: (v[0], list(v[1])) for k, v in src["comps"].items()}
        return self

    def componentTags(self, keys=None):
        node = self._node()
        if node:
            try:
                names = list(_fn_cmds.geometryAttrInfo(node + ".outMesh", cnm=True) or [])
            except RuntimeError:
                names = []
        else:
            names = list(self._state()["tags"].keys())
        if keys is None:
            return names
        keys[:] = names
        return None

    def hasComponentTag(self, key):
        return key in (self.componentTags() or [])

    def addComponentTag(self, key):
        if self.hasComponentTag(key):
            return self
        node = self._node()
        if node:
            _fn_cmds.componentTag(node, cr=True, ntn=key)
            _fn_cmds.componentTag(node, m="clear", tn=key)
        else:
            self._state()["tags"][key] = (MFn.kMeshVertComponent, [])
        return self

    def removeComponentTag(self, key):
        if not self.hasComponentTag(key):
            _fn_fail(status="kFailure", message="(kFailure): Unexpected Internal Failure")
        node = self._node()
        if node:
            _fn_cmds.componentTag(node, d=True, tn=key)
        else:
            self._state()["tags"].pop(key, None)
        return self

    def renameComponentTag(self, key, new_key):
        if not self.hasComponentTag(key):
            _fn_fail(status="kFailure", message="(kFailure): Unexpected Internal Failure")
        node = self._node()
        if node:
            _fn_cmds.componentTag(node, rn=True, tn=key, ntn=new_key)
        else:
            tags = self._state()["tags"]
            tags[new_key] = tags.pop(key)
        return self

    def _tag_selection(self, expression):
        node = self._node()
        if not node:
            got = self._state()["tags"].get(expression)
            return got if got is not None else (MFn.kMeshVertComponent, [])
        try:
            parts = _fn_cmds.geometryAttrInfo(node + ".outMesh", cex=expression, cmp=True) or []
            letter = _fn_cmds.geometryAttrInfo(node + ".outMesh", cex=expression, ccy=True) or "unknown"
        except RuntimeError:
            _fn_fail()
        fn = {"v": MFn.kMeshVertComponent, "e": MFn.kMeshEdgeComponent, "f": MFn.kMeshPolygonComponent}.get(letter, MFn.kMeshVertComponent)
        total = self._group_total(fn)
        ids = []
        for part in parts:
            inner = part.rpartition("[")[2].rstrip("]")
            if inner == "*":
                ids.extend(range(total))
            elif ":" in inner:
                a, b = inner.split(":")
                ids.extend(range(int(a), int(b) + 1))
            elif inner:
                ids.append(int(inner))
        return fn, sorted(set(ids))

    def componentTagContents(self, key):
        if not self.hasComponentTag(key):
            _fn_fail()
        fn, ids = self._tag_selection(key)
        if not ids:
            return MObject()
        return _fn_component(fn, ids)

    def setComponentTagContents(self, key, comp):
        if not self.hasComponentTag(key):
            _fn_fail(status="kFailure", message="(kFailure): Unexpected Internal Failure")
        fn, ids = _fn_component_kind(comp)
        node = self._node()
        if node:
            letter, letters = _fn_component_selector(fn, ids)
            if ids:
                _fn_cmds.componentTag(node + "." + letter + "[" + letters + "]", m="replace", tn=key)
            else:
                _fn_cmds.componentTag(node, m="clear", tn=key)
        else:
            self._state()["tags"][key] = (fn, list(ids))
        return self

    def componentTagType(self, key):
        fn, _ = self._tag_selection(key)
        return fn

    def componentTagCategory(self, key):
        node = self._node()
        if node:
            try:
                letter = _fn_cmds.geometryAttrInfo(node + ".outMesh", cex=key, ccy=True) or "unknown"
                subset = _fn_cmds.geometryAttrInfo(node + ".outMesh", cex=key, sbs=True)
            except RuntimeError:
                return self.kUnsupported
            if subset == 0:
                return self.kNull
            return {"v": self.kVerts, "e": self.kEdges, "f": self.kFaces}.get(letter, self.kNull)
        got = self._state()["tags"].get(key)
        if got is None:
            return self.kUnsupported
        if not got[1]:
            return self.kNull
        return {MFn.kMeshVertComponent: self.kVerts, MFn.kMeshEdgeComponent: self.kEdges,
                MFn.kMeshPolygonComponent: self.kFaces}.get(got[0], self.kUnsupported)

    def componentTagExpressionSubsetState(self, expression, componentType=0):
        node = self._node()
        if node:
            try:
                state = _fn_cmds.geometryAttrInfo(node + ".outMesh", cex=expression, sbs=True)
            except RuntimeError:
                return self.kInvalidGroup
            return {0: self.kEmptyGroup, 2: self.kCompleteGroup}.get(state, self.kPartialGroup)
        got = self._state()["tags"].get(expression)
        if got is None:
            return self.kInvalidGroup
        if not got[1]:
            return self.kEmptyGroup
        if len(got[1]) >= self._group_total(got[0]):
            return self.kCompleteGroup
        return self.kPartialGroup

    def resolveComponentTagExpression(self, expression, componentType=0):
        expr = (expression or "*").strip()
        if not self._node() and expr not in self._state()["tags"]:
            _fn_fail("(kInvalidParameter): no geometry to resolve components on")
        fn, ids = self._tag_selection(expr)
        comp = MFnSingleIndexedComponent()
        out = comp.create(fn)
        if ids and len(ids) >= self._group_total(fn):
            comp.setCompleteData(len(ids))
        else:
            comp.addElements(ids)
        return out


# Lattice data is geometry data too: the matrix, object groups and component tags come from that function set.
for _cls in (MFnLatticeData, MFnNurbsSurfaceData, MFnMeshData):
    for _n in dir(MFnGeometryData):
        if not _n.startswith("__") and _n != "type" and not hasattr(_cls, _n):
            setattr(_cls, _n, getattr(MFnGeometryData, _n))
del _cls, _n


class MFnArrayAttrsData(MFnData):
    """The named vector, double, int and string arrays of a dynamics array-attrs value."""

    kVectorArray = 1
    kDoubleArray = 2
    kIntArray = 3
    kStringArray = 4

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kDynArrayAttrsData:
            _fn_fail()

    def create(self, status=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kDynArrayAttrsData, {}
        self._obj = o
        _fn_ok(status)
        return MObject(o)

    def type(self):
        return MFn.kDynArrayAttrsData

    def _items(self):
        return self._obj._data

    def clear(self):
        self._items().clear()
        return MStatus(MStatus.kSuccess)

    def count(self):
        return len(self._items())

    def list(self, out=None):
        names = sorted(self._items())
        if out is not None:
            out[:] = names
            return None
        return MStringArray(names)

    def _array(self, attr_name, cls):
        items = self._items()
        name = str(attr_name)
        if name not in items or not isinstance(items[name], cls):
            items[name] = cls()
        return items[name]

    def checkArrayExist(self, attrName, arrayType=None):
        arr = self._items().get(str(attrName))
        if arr is None:
            return False
        kind = 0
        if isinstance(arr, MVectorArray):
            kind = self.kVectorArray
        elif isinstance(arr, MStringArray):
            kind = self.kStringArray
        elif isinstance(arr, MIntArray):
            kind = self.kIntArray
        elif isinstance(arr, (MDoubleArray, MFloatArray)):
            kind = self.kDoubleArray
        if arrayType is not None:
            _fn_out(arrayType, kind)
        return True

    def vectorArray(self, attrName, status=None):
        _fn_ok(status)
        return self._array(attrName, MVectorArray)

    def doubleArray(self, attrName, status=None):
        _fn_ok(status)
        return self._array(attrName, MDoubleArray)

    def intArray(self, attrName, status=None):
        _fn_ok(status)
        return self._array(attrName, MIntArray)

    def stringArray(self, attrName, status=None):
        _fn_ok(status)
        return self._array(attrName, MStringArray)

    def getVectorData(self, attrName, status=None):
        return self.vectorArray(attrName, status)

    def getDoubleData(self, attrName, status=None):
        return self.doubleArray(attrName, status)

    def getIntData(self, attrName, status=None):
        return self.intArray(attrName, status)

    def getStringData(self, attrName, status=None):
        return self.stringArray(attrName, status)


# ---------------------------------------------------------------------------------------------------------------------
# Container, assembly, reference, expression, set and partition


class MFnContainerNode(MFnDependencyNode):
    """A container node: the members it groups and the one container that is current."""

    kParentAnchor = 0
    kChildAnchor = 1
    kGeneric = 2

    _current = None

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        info = _fn_info(obj._id)
        if info.get("type") not in ("container", "dagContainer"):
            _fn_fail()

    def _texts(self, attr):
        name = self.name()
        try:
            indexes = _fn_cmds.getAttr(name + "." + attr, multiIndices=True) or []
        except Exception:
            return []
        out = []
        for i in sorted(indexes):
            try:
                out.append(str(_fn_cmds.getAttr("%s.%s[%d]" % (name, attr, i))))
            except Exception:
                pass
        return out

    def _ids(self):
        out = []
        for text in self._texts("member"):
            short = text.split("|")[-1]
            if not short:
                continue
            try:
                out.append(_fn_api("node.find", name=short))
            except RuntimeError:
                pass
        return out

    def _published(self):
        out = []
        for text in self._texts("publishedNode"):
            short = text.split("|")[-1]
            nid = 0
            if short:
                try:
                    nid = _fn_api("node.find", name=short)
                except RuntimeError:
                    nid = 0
            out.append((text, nid))
        return out

    def getMembers(self, members=None):
        got = [_fn_node(i) for i in self._ids()]
        if members is None:
            return MObjectArray(got)
        members[:] = got
        return None

    def getSubcontainers(self, members=None):
        got = [_fn_node(i) for i in self._ids() if _fn_info(i).get("type") in ("container", "dagContainer")]
        if members is None:
            return MObjectArray(got)
        members[:] = got
        return None

    def getParentContainer(self, parent=None):
        if parent is None:
            return MObject()
        parent._kind = None
        return None

    def getRootTransform(self, root=None):
        if root is None:
            return MObject()
        root._kind = None
        return None

    def getPublishedNames(self, names=None, unboundOnly=False):
        got = []
        for text, nid in self._published():
            if nid and not unboundOnly:
                got.append(_fn_info(nid)["name"])
            elif not nid and unboundOnly:
                got.append(text.split("|")[-1])
        if names is None:
            return MStringArray(got)
        names[:] = got
        return None

    def getPublishedNodes(self, kind, names=None, nodes=None):
        pairs = []
        if kind == self.kGeneric:
            for text, nid in self._published():
                if nid:
                    pairs.append((_fn_info(nid)["name"], _fn_node(nid)))
                else:
                    pairs.append((text.split("|")[-1], MObject()))
        if names is None and nodes is None:
            return (MStringArray([p[0] for p in pairs]), MObjectArray([p[1] for p in pairs]))
        if names is not None:
            names[:] = [p[0] for p in pairs]
        if nodes is not None:
            nodes[:] = [p[1] for p in pairs]
        return None

    def getPublishedPlugs(self, plugs=None, names=None):
        if plugs is None and names is None:
            return (MPlugArray(), MStringArray())
        if plugs is not None:
            plugs[:] = []
        if names is not None:
            names[:] = []
        return None

    def clear(self):
        name = self.name()
        for attr in ("member", "publishedNode"):
            try:
                indexes = _fn_cmds.getAttr(name + "." + attr, multiIndices=True) or []
            except Exception:
                continue
            for i in sorted(indexes, reverse=True):
                try:
                    _fn_cmds.removeMultiInstance("%s.%s[%d]" % (name, attr, i), b=True)
                except RuntimeError:
                    pass
        return None

    def makeCurrent(self, isCurrent=True):
        if isCurrent:
            MFnContainerNode._current = self.object()
        elif MFnContainerNode._current == self.object():
            MFnContainerNode._current = None
        return None

    def isCurrent(self):
        return MFnContainerNode._current is not None and MFnContainerNode._current == self.object()

    @staticmethod
    def getCurrentAsMObject():
        return MObject() if MFnContainerNode._current is None else MObject(MFnContainerNode._current)


class MFnAssembly(MFnDependencyNode):
    """An assembly node. The scene has no assembly type, so every representation call reports failure."""

    _TYPES = ("assembly", "assemblyDefinition", "assemblyReference")

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if _fn_info(obj._id)["type"] not in self._TYPES:
            _fn_fail()

    def type(self):
        return MFn.kAssembly

    @staticmethod
    def getTopLevelAssemblies():
        return MObjectArray()

    def _representation(self):
        if not isinstance(self._obj, MObject) or self._obj._kind != "node":
            _fn_fail(status="kFailure", message="Object does not exist")
        _fn_fail(status="kFailure", message="The scene has no assemblies")

    def createRepresentation(self, input, type, representation=None, undoRedo=None): return self._representation()
    def postLoad(self): return self._representation()
    def activate(self, representation): return self._representation()
    def getActive(self): return self._representation()
    def activateNonRecursive(self, representation): return self._representation()
    def canActivate(self): return self._representation()
    def isActive(self, representation): return self._representation()
    def getInitialRep(self): return self._representation()
    def getRepresentations(self): return self._representation()
    def getRepType(self, representation): return self._representation()
    def getRepLabel(self, representation): return self._representation()
    def repTypes(self): return self._representation()
    def deleteRepresentation(self, representation): return self._representation()
    def deleteAllRepresentations(self): return self._representation()
    def getRepNamespace(self): return self._representation()
    def setRepName(self, representation, newName): return self._representation()
    def setRepLabel(self, representation, label): return self._representation()
    def importFile(self, fileName, type=None, preserveReferences=False, nameSpace=None, ignoreVersion=False): return self._representation()
    def getAbsoluteRepNamespace(self): return self._representation()
    def isTopLevel(self): return self._representation()
    def supportsEdits(self): return self._representation()
    def supportsMemberChanges(self): return self._representation()
    def canRepApplyEdits(self, representation): return self._representation()
    def handlesAddEdits(self): return self._representation()
    def getParentAssembly(self): return self._representation()
    def getSubAssemblies(self): return self._representation()


_FN_REFERENCE_IGNORE_EDITS = [False]


class MFnReference(MFnDependencyNode):
    """A reference node: its file, namespace, parent and the nodes it brought in."""

    def _query(self, **flags):
        return _fn_cmds.referenceQuery(self.name(), **flags)

    def isValidReference(self, status=None):
        _fn_ok(status)
        try:
            self._query(referenceNode=True)
            return True
        except RuntimeError:
            return False

    def fileName(self, resolved_name=True, include_path=True, include_copy_number=True, status=None):
        _fn_ok(status)
        kw = {"filename": True}
        if not resolved_name:
            kw["unresolvedName"] = True
        if not include_path:
            kw["shortName"] = True
        if not include_copy_number:
            kw["withoutCopyNumber"] = True
        try:
            return str(self._query(**kw))
        except RuntimeError:
            _fn_fail(status="kFailure", message="The object is not a valid reference")

    def associatedNamespace(self, short_name=False, status=None):
        _fn_ok(status)
        try:
            return str(self._query(namespace=True, shortName=bool(short_name)))
        except RuntimeError:
            _fn_fail(status="kFailure", message="The object is not a valid reference")

    def parentFileName(self, resolved_name=True, include_path=True, include_copy_number=True, status=None):
        _fn_ok(status)
        kw = {"filename": True, "parent": True}
        if not resolved_name:
            kw["unresolvedName"] = True
        if not include_path:
            kw["shortName"] = True
        if not include_copy_number:
            kw["withoutCopyNumber"] = True
        try:
            value = self._query(**kw)
        except RuntimeError:
            return ""
        return "" if value is None else str(value)

    def parentReference(self, status=None):
        _fn_ok(status)
        try:
            name = self._query(referenceNode=True, parent=True)
        except RuntimeError:
            return MObject()
        if not name:
            return MObject()
        try:
            return _fn_node(_fn_api("node.find", name=str(name)))
        except RuntimeError:
            return MObject()

    def parentAssembly(self, status=None):
        _fn_ok(status)
        return MObject()

    def containsNode(self, node, status=None):
        _fn_ok(status)
        if not isinstance(node, MObject):
            return False
        info = _fn_info(node._id)
        if not info:
            return False
        names = list(self._query(nodes=True))
        wanted = {info["name"], info["path"], info["full"]}
        return any(n in wanted or n.rsplit("|", 1)[-1] in wanted for n in names)

    def containsNodeExactly(self, node, status=None):
        _fn_ok(status)
        if not isinstance(node, MObject):
            return False
        info = _fn_info(node._id)
        if not info:
            return False
        names = list(self._query(nodes=True))
        return info["name"] in names or info["full"] in names

    def nodes(self, nodes, status=None):
        _fn_ok(status)
        made = []
        for name in self._query(nodes=True):
            try:
                made.append(_fn_node(_fn_api("node.find", name=str(name))))
            except RuntimeError:
                pass
        nodes[:] = made
        return None

    def isLoaded(self, status=None):
        _fn_ok(status)
        try:
            return bool(self._query(isLoaded=True))
        except RuntimeError:
            return False

    def isLocked(self, status=None):
        _fn_ok(status)
        try:
            return bool(_fn_cmds.getAttr(self.name() + ".locked"))
        except Exception:
            return False

    def isExportEditsFile(self, status=None):
        _fn_ok(status)
        try:
            return bool(self._query(isExportEdits=True))
        except RuntimeError:
            return False

    @staticmethod
    def ignoreReferenceEdits():
        return _FN_REFERENCE_IGNORE_EDITS[0]

    @staticmethod
    def setIgnoreReferenceEdits(ignore_edits):
        _FN_REFERENCE_IGNORE_EDITS[0] = bool(ignore_edits)
        return None


class MFnExpression(MFnDependencyNode):
    """The expression node: its source, its default object and its unit conversion mode."""

    kAll = 0
    kNone = 1
    kAngularOnly = 2

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if obj._kind == "node" and obj.apiType() != MFn.kExpression:
            _fn_fail("(kInvalidParameter): Object is incompatible with this method")

    def _object_name(self, obj):
        if obj is None or not isinstance(obj, MObject) or obj.isNull():
            return ""
        return _fn_info(_fn_node_id(obj))["path"]

    def create(self, expression, object=None, status=None):
        kw = {"s": str(expression)}
        name = self._object_name(object)
        if name:
            kw["o"] = name
        made = _fn_cmds.expression(**kw)
        self._obj = _fn_node(_fn_api("node.find", name=made))
        self._obj._state["default"] = _fn_node_id(object) if isinstance(object, MObject) and not object.isNull() else None
        _fn_ok(status)
        return MObject(self._obj)

    def expression(self, status=None):
        _fn_ok(status)
        return _fn_cmds.expression(self._nm(), q=True)

    def setExpression(self, expression, status=None):
        _fn_ok(status)
        _fn_cmds.expression(self._nm(), e=True, s=str(expression))
        return None

    def getExpression(self, out, status=None):
        _fn_ok(status)
        got = _fn_cmds.expression(self._nm(), q=True)
        if isinstance(out, list):
            out[:] = [got]
        elif hasattr(out, "_text"):
            out._text = str(got)
        else:
            _fn_out(out, got)
        return None

    def getDefaultObject(self, out, status=None):
        _fn_ok(status)
        target = getattr(self._obj, "_state", {}).get("default")
        if target is not None:
            try:
                out._kind, out._id = "node", target
            except Exception:
                pass
        return None

    def setDefaultObject(self, obj, status=None):
        _fn_ok(status)
        self._obj._state["default"] = _fn_node_id(obj) if isinstance(obj, MObject) and not obj.isNull() else None
        return None

    def isAnimated(self, status=None):
        _fn_ok(status)
        return bool(self._obj._state.get("animated", False))

    def setAnimated(self, value, status=None):
        _fn_ok(status)
        self._obj._state["animated"] = bool(value)
        return None

    def evaluate(self, values, status=None):
        _fn_ok(status)
        import re as _re
        text = self.expression()
        found = [float(v) for v in _re.findall(r"=\s*(-?[0-9]+(?:\.[0-9]+)?)\s*;", text)]
        if values is not None:
            values[:] = found
        return None

    def unitConversion(self, status=None):
        _fn_ok(status)
        return int(self._obj._state.get("unitConversion", MFnExpression.kAll))

    def setUnitConversion(self, mode, status=None):
        _fn_ok(status)
        self._obj._state["unitConversion"] = int(mode)
        return None


class MFnSet(MFnDependencyNode):
    """A set: its members, restriction and annotation."""

    kNone = 0
    kVerticesOnly = 1
    kEdgesOnly = 2
    kFacetsOnly = 3
    kEditPointsOnly = 4
    kRenderableOnly = 5

    def create(self, members, restriction=kNone):
        names = members.getSelectionStrings() if isinstance(members, MSelectionList) else []
        made = _fn_cmds.createSet(names, empty=True) if not names else _fn_cmds.createSet(names)
        made = made[0] if isinstance(made, list) else made
        self._obj = _fn_node(_fn_api("node.find", name=made))
        flag = {self.kVerticesOnly: "verticesOnlySet", self.kEdgesOnly: "edgesOnlySet",
                self.kFacetsOnly: "facetsOnlySet", self.kEditPointsOnly: "editPointsOnlySet"}.get(restriction)
        if flag:
            _fn_cmds.setAttr(self._nm() + "." + flag, True)
        return self.object()

    def getMembers(self, flatten=False):
        out = MSelectionList()
        for n in _fn_cmds.setMembers(self._nm()) or []:
            out.add(n)
        return out

    def addMember(self, *args):
        s = MSelectionList()
        s.add(args[0] if len(args) == 1 else (args[0], args[1]))
        _fn_cmds.addToSet(self._nm(), s.getSelectionStrings())
        return self

    def addMembers(self, sel):
        _fn_cmds.addToSet(self._nm(), sel.getSelectionStrings())
        return self

    def removeMember(self, *args):
        s = MSelectionList()
        s.add(args[0] if len(args) == 1 else (args[0], args[1]))
        _fn_cmds.removeFromSet(self._nm(), s.getSelectionStrings())
        return self

    def removeMembers(self, sel):
        _fn_cmds.removeFromSet(self._nm(), sel.getSelectionStrings())
        return self

    def clear(self):
        names = _fn_cmds.setMembers(self._nm()) or []
        if names:
            _fn_cmds.removeFromSet(self._nm(), names)
        return self

    def isMember(self, *args):
        s = MSelectionList()
        s.add(args[0] if len(args) == 1 else (args[0], args[1]))
        return self.getMembers().hasItem(args[0] if len(args) == 1 else (args[0], args[1]))

    def _member_names(self):
        return list(_fn_cmds.setMembers(self._nm()) or [])

    def _other_sets(self, other):
        if isinstance(other, MObjectArray):
            objs = list(other)
        elif isinstance(other, (list, tuple)):
            objs = list(other)
        else:
            objs = [other]
        out = []
        for o in objs:
            if isinstance(o, MSelectionList):
                out.append(set(o.getSelectionStrings()))
            else:
                out.append(set(_fn_cmds.setMembers(_fn_info(_fn_node_id(o))["path"]) or []))
        return out

    def getUnion(self, withSet, result):
        names = self._member_names()
        for group in self._other_sets(withSet):
            for n in group:
                if n not in names:
                    names.append(n)
        for n in names:
            result.add(n)
        return None

    def getIntersection(self, withSet, result):
        common = set(self._member_names())
        for group in self._other_sets(withSet):
            common &= group
        for n in self._member_names():
            if n in common:
                result.add(n)
        return None

    def hasRestrictions(self):
        return self.restriction() != self.kNone

    def intersectsWith(self, otherSet):
        groups = self._other_sets(otherSet)
        return any(any(n in group for n in self._member_names()) for group in groups)

    def restriction(self):
        for flag, kind in (("verticesOnlySet", self.kVerticesOnly), ("edgesOnlySet", self.kEdgesOnly),
                           ("facetsOnlySet", self.kFacetsOnly), ("editPointsOnlySet", self.kEditPointsOnly)):
            try:
                if _fn_cmds.getAttr(self._nm() + "." + flag):
                    return kind
            except RuntimeError:
                pass
        return self.kNone

    def annotation(self):
        try:
            return _fn_cmds.getAttr(self._nm() + ".annotation") or ""
        except RuntimeError:
            return ""

    def setAnnotation(self, annotation):
        _fn_cmds.setAttr(self._nm() + ".annotation", str(annotation), type="string")
        return None


class MFnPartition(MFnDependencyNode):
    """A partition: the sets it groups as one render partition."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if _fn_info(obj._id)["type"] != "partition":
            _fn_fail("(kInvalidParameter): The object is not a partition")

    def create(self, isRenderPartition=False):
        made = _fn_cmds.partition(render=bool(isRenderPartition))
        self._obj = _fn_node(_fn_api("node.find", name=made))
        return self.object()

    def isRenderPartition(self):
        try:
            return bool(_fn_cmds.partition(self.name(), q=True, re=True))
        except RuntimeError:
            return False

    def addMember(self, setObject):
        member = _fn_info(_fn_node_id(setObject))["name"]
        _fn_cmds.partition(member, addSet=self.name())
        return None

    def removeMember(self, setObject):
        member = _fn_info(_fn_node_id(setObject))["name"]
        _fn_cmds.partition(member, removeSet=self.name())
        return None


class MFnToolContext(MFnBase):
    """A tool context node: its name and the title it shows in the interface."""

    def _check(self, obj):
        if obj._kind != "node":
            _fn_fail()

    def _id(self):
        return _fn_node_id(self._obj)

    def name(self, status=None):
        _fn_ok(status)
        return str(_fn_info(self._id())["name"])

    def title(self, status=None):
        info = _fn_info(self._id())
        names = {"selectContext": "Select Tool", "moveContext": "Move Tool", "rotateContext": "Rotate Tool", "scaleContext": "Scale Tool"}
        return str(names.get(info["type"], info["type"]))

    def type(self):
        return self._obj.apiType() if not self._obj.isNull() else MFn.kInvalid


# ---------------------------------------------------------------------------------------------------------------------
# DAG nodes and transforms


def _fn_world_object():
    o = MObject()
    o._kind = "world"
    return o


def _fn_strip_scale(matrix):
    flat = list(matrix._m) if hasattr(matrix, "_m") else [float(x) for x in matrix]

    def norm(i):
        v = MVector(flat[i], flat[i + 1], flat[i + 2]).normal()
        return [v.x, v.y, v.z, 0.0]

    return MMatrix(norm(0) + norm(4) + norm(8) + [0.0, 0.0, 0.0, 1.0])




def _fn_normal_out(vector, world):
    """A normal transformed into world space: the inverse transpose of the world matrix."""
    return (vector * world.inverse().transpose()).normal()


def _fn_vec3_values(value):
    if hasattr(value, "x"):
        return [float(value.x), float(value.y), float(value.z)]
    if hasattr(value, "v") and isinstance(getattr(value, "v"), list):
        return [float(x) for x in value.v[:3]]
    return [float(value[0]), float(value[1]), float(value[2])]


def _fn_transform_fields(matrix):
    """The parts of a transformation matrix, from a 1.0 or a 2.0 value alike."""
    if hasattr(matrix, "_t") and hasattr(matrix, "_q") and hasattr(matrix, "_s"):
        out = {"t": _fn_vec3_values(matrix._t), "s": [float(x) for x in matrix._s],
               "q": matrix._q, "sh": [float(x) for x in getattr(matrix, "_sh", [0.0, 0.0, 0.0])]}
        for key, attr in (("rp", "_rp"), ("sp", "_sp"), ("rpt", "_rpt"), ("spt", "_spt")):
            if hasattr(matrix, attr):
                out[key] = _fn_vec3_values(getattr(matrix, attr))
        if hasattr(matrix, "_ro"):
            out["ro"] = matrix._ro
        return out
    m = matrix.asMatrix() if hasattr(matrix, "asMatrix") else matrix
    flat = list(m._m) if hasattr(m, "_m") else [float(x) for x in m]
    t = flat[12:15]
    rows = [flat[0:3], flat[4:7], flat[8:11]]
    sizes = []
    for row in rows:
        n = _fn_math.sqrt(row[0] * row[0] + row[1] * row[1] + row[2] * row[2])
        sizes.append(n if n else 1.0)
    rot = MMatrix([rows[0][0] / sizes[0], rows[0][1] / sizes[0], rows[0][2] / sizes[0], 0.0,
                   rows[1][0] / sizes[1], rows[1][1] / sizes[1], rows[1][2] / sizes[1], 0.0,
                   rows[2][0] / sizes[2], rows[2][1] / sizes[2], rows[2][2] / sizes[2], 0.0,
                   0.0, 0.0, 0.0, 1.0])
    return {"t": t, "s": sizes, "q": _fn_decompose(rot, 0).asQuaternion(),
            "sh": [0.0, 0.0, 0.0], "rp": [0.0, 0.0, 0.0], "sp": [0.0, 0.0, 0.0],
            "rpt": [0.0, 0.0, 0.0], "spt": [0.0, 0.0, 0.0]}


def _fn_tm_from_fields(fields):
    tm = MTransformationMatrix()
    tm._t = MVector(*fields["t"])
    tm._s = list(fields["s"])
    tm._sh = list(fields.get("sh", [0.0, 0.0, 0.0]))
    tm._rp = MVector(*fields.get("rp", [0.0, 0.0, 0.0]))
    tm._sp = MVector(*fields.get("sp", [0.0, 0.0, 0.0]))
    tm._rpt = MVector(*fields.get("rpt", [0.0, 0.0, 0.0]))
    tm._spt = MVector(*fields.get("spt", [0.0, 0.0, 0.0]))
    if fields.get("q") is not None:
        tm._q = MQuaternion(fields["q"])
    if fields.get("ro") is not None:
        tm._ro = MQuaternion(fields["ro"])
    return tm


def _fn_decompose(matrix, order=0):
    """The rotation of a pure rotation matrix in the given order, from a 1.0 matrix."""
    m = list(matrix._m) if hasattr(matrix, "_m") else [float(x) for x in matrix]
    names = ("XYZ", "YZX", "ZXY", "XZY", "YXZ", "ZYX")[int(order) % 6]
    idx = {"X": 0, "Y": 1, "Z": 2}
    i, j, k = idx[names[0]], idx[names[1]], idx[names[2]]
    even = (j - i) % 3 == 1
    sign = 1.0 if even else -1.0

    def e(r, c):
        return m[r * 4 + c]

    cy = _fn_math.sqrt(e(i, i) * e(i, i) + e(i, j) * e(i, j))
    if cy > 1e-9:
        ai = _fn_math.atan2(sign * e(j, k), e(k, k))
        aj = _fn_math.atan2(-sign * e(i, k), cy)
        ak = _fn_math.atan2(sign * e(i, j), e(i, i))
    else:
        ai = _fn_math.atan2(-sign * e(k, j), e(j, j))
        aj = _fn_math.atan2(-sign * e(i, k), cy)
        ak = 0.0
    out = [0.0, 0.0, 0.0]
    out[i], out[j], out[k] = ai, aj, ak
    return MEulerRotation(out[0], out[1], out[2], int(order))


class MFnDagNode(MFnDependencyNode):
    """A DAG node: its parent and children, path, instancing, colour and drawing overrides."""

    kNextPos = 0xFF
    kUseDefaultColor = 0
    kUseIndexColor = 1
    kUseRGBColor = 2

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            self._path = MDagPath(obj)
            self._obj = obj.node()
            self._check(self._obj)
            return None
        return MFnDependencyNode.setObject(self, obj)

    def _check(self, obj):
        if obj._kind == "world":
            return
        if obj._kind != "node" or not _fn_info(obj._id) or not _fn_info(obj._id)["dag"]:
            _fn_fail()

    def _is_world(self):
        return isinstance(self._obj, MObject) and self._obj._kind == "world"

    def _world_info(self):
        return {"name": "world", "type": "world", "path": "", "full": "", "parent": None,
                "children": _fn_api("node.roots"), "dag": True, "intermediate": False}

    def name(self):
        return "world" if self._is_world() else MFnDependencyNode.name(self)

    def typeName(self, status=None):
        _fn_ok(status)
        return "world" if self._is_world() else MFnDependencyNode.typeName(self)

    def create(self, type_name, name=None, parent=None):
        if isinstance(type_name, MTypeId):
            type_name = _fn_node_type_of_id(type_name)
        p = None if parent is None or parent.isNull() or parent._kind == "world" else _fn_node_id(parent)
        self._obj = _fn_node(_fn_dag_make(type_name, name, p))
        self._path = None
        return self.object()

    def _info(self):
        return self._world_info() if self._is_world() else _fn_info(self._id())

    def getPath(self, out=None):
        path = MDagPath(self._path) if self._path is not None else _fn_path(self._id())
        if out is None:
            return path
        _copy(out, path)
        return None

    def dagPath(self, out=None):
        return self.getPath(out)

    def getAllPaths(self, out=None):
        got = MDagPathArray([self.getPath()])
        if out is None:
            return got
        out[:] = list(got)
        return None

    def fullPathName(self):
        return self._info()["full"]

    def partialPathName(self):
        return self._info()["path"]

    def parentCount(self):
        return 0 if self._is_world() else 1

    def parent(self, index=0):
        if index != 0 or self._is_world():
            raise IndexError("MFnDagNode parent index out of range")
        p = self._info()["parent"]
        return _fn_node(p) if p else _fn_world_object()

    def childCount(self):
        return len(self._info()["children"])

    def child(self, index):
        kids = self._info()["children"]
        i = int(index)
        if not 0 <= i < len(kids):
            raise IndexError("MFnDagNode child index out of range")
        return _fn_node(kids[i])

    def hasChild(self, obj):
        return _fn_node_id(obj) in self._info()["children"]

    def hasParent(self, obj):
        return _fn_node_id(obj) == self._info()["parent"]

    def isChildOf(self, obj):
        return self.hasParent(obj)

    def isParentOf(self, obj):
        return self.hasChild(obj)

    def addChild(self, obj, index=kNextPos, keepExistingParents=False):
        _fn_cmds.parent(_fn_info(_fn_node_id(obj))["path"], self._nm())
        return self

    def removeChild(self, obj):
        _fn_cmds.parent(_fn_info(_fn_node_id(obj))["path"], world=True)
        return self

    def removeChildAt(self, index):
        kids = self._info()["children"]
        i = int(index)
        if not 0 <= i < len(kids):
            raise IndexError("MFnDagNode child index out of range")
        _fn_cmds.parent(_fn_info(kids[i])["path"], world=True)
        return self

    def duplicate(self, instance=False, instanceLeaf=False):
        made = _fn_cmds.duplicate(self._nm(), instance=bool(instance))[0]
        return _fn_node(_fn_api("node.find", name=made))

    def instanceCount(self, indirect=False):
        return 1

    def _shapes(self):
        info = self._info()
        if "shape" in info["chain"]:
            return [self._id()]
        out = []
        for kid in info["children"]:
            child = _fn_info(kid)
            if child and "shape" in child["chain"]:
                out.append(kid)
        return out

    def isInstanced(self, indirect=True):
        for shape in self._shapes():
            path = _fn_info(shape)["path"]
            try:
                around = _fn_cmds.listConnections(path + ".outMesh", source=False, destination=True, shapes=True) or []
            except RuntimeError:
                around = []
            if any(name != path for name in around):
                return True
        return False

    def isInstanceable(self):
        try:
            got = _fn_cmds.instanceable(self._nm(), q=True) or [True]
            return bool(got[0])
        except RuntimeError:
            return True

    def setInstanceable(self, how):
        _fn_cmds.instanceable(self._nm(), allow=bool(how))
        return self

    def isInstancedAttribute(self, attr):
        name = _fn_attr_name(attr)
        if name is None:
            _fn_fail()
        if not _fn_has_attr(self._nm(), name):
            _fn_fail("Cannot find attribute named '%s'" % (name,))
        return False

    def model(self):
        _fn_fail(status="kFailure", message="(kFailure): Unexpected Internal Failure")

    def inModel(self):
        return True

    def inUnderWorld(self):
        return False

    def dagRoot(self):
        return _fn_node(self.getPath()._nodes[0])

    def transformationMatrix(self):
        return MMatrix(_fn_api("dag.matrices", id=self._id())["local"])

    def boundingBox(self):
        b = _fn_api("dag.bounds", id=self._id())
        return MBoundingBox(MPoint(b[0], b[1], b[2]), MPoint(b[3], b[4], b[5])) if b else MBoundingBox()

    def isBoundingBox(self):
        return bool(_fn_api("dag.bounds", id=self._id()))

    def isIntermediateObject(self):
        return bool(self._info()["intermediate"])

    def setIntermediateObject(self, on):
        _fn_cmds.setAttr(self._nm() + ".intermediateObject", bool(on))
        return None

    def setIsIntermediateObject(self, on):
        self.setIntermediateObject(on)
        return None

    # Object colour

    def _attr(self, name):
        return self._nm() + "." + name

    def _get(self, name, default=0):
        try:
            return _fn_cmds.getAttr(self._attr(name))
        except RuntimeError:
            return default

    def _set(self, name, value):
        _fn_cmds.setAttr(self._attr(name), value)

    def objectColorIndex(self):
        return int(self._get("objectColor"))

    def objectColor(self):
        return int(self.objectColorIndex())

    def setObjectColor(self, colour):
        if isinstance(colour, MColor):
            c = MColor(colour)
            _fn_cmds.setAttr(self._attr("objectColorRGB"), c.r, c.g, c.b, type="double3")
        else:
            self._set("objectColor", int(colour))
        return None

    def objectColorRGB(self):
        try:
            return _fn_color_attr(_fn_cmds.getAttr(self._attr("objectColorRGB")))
        except RuntimeError:
            pass
        parent = self._info().get("parent")
        if parent:
            try:
                return _fn_color_attr(_fn_cmds.getAttr(_fn_info(parent)["path"] + ".objectColorRGB"))
            except RuntimeError:
                pass
        return MColor()

    def objectColorType(self):
        return int(self._get("useObjectColor"))

    def setObjectColorType(self, kind):
        self._set("useObjectColor", int(kind))
        return None

    def usingObjectColor(self):
        return self.objectColorType() != self.kUseDefaultColor

    def setUseObjectColor(self, use):
        return self.setObjectColorType(self.kUseIndexColor if use else self.kUseDefaultColor)

    def _colors(self):
        return _fn_api("dag.colors", id=self._id())

    def hiliteColor(self):
        return MColor(*self._colors()["hilite"])

    def usingHiliteColor(self):
        return bool(self._colors()["usingHilite"])

    def dormantColor(self):
        return MColor(*self._colors()["dormant"])

    def activeColor(self):
        return MColor(*self._colors()["active"])

    def _override(self):
        return _fn_api("dag.override", id=self._id())

    def drawOverrideEnabled(self):
        return bool(self._override()["enabled"])

    def drawOverrideIsReference(self):
        o = self._override()
        return bool(o["enabled"] and o["displayType"] == 2)

    def drawOverrideIsTemplate(self):
        o = self._override()
        return bool(o["enabled"] and o["displayType"] == 1)

    def drawOverrideColor(self, colour=None):
        o = self._override()
        if not o["hasColor"]:
            return False
        if colour is not None:
            _copy(colour, MColor(*o["color"]))
        return True

    def getConnectedSetsAndMembers(self, instanceNumber, sets, comps, renderableSetsOnly=False):
        got = _fn_api("dag.sets", id=self._id(), instance=int(instanceNumber), renderable=bool(renderableSetsOnly))
        kinds = {"vertex": MFn.kMeshVertComponent, "edge": MFn.kMeshEdgeComponent,
                 "face": MFn.kMeshPolygonComponent, "vtxFace": MFn.kMeshVtxFaceComponent}
        out_sets, out_comps = [], []
        for item in got:
            out_sets.append(_fn_node(item["set"]))
            if item["kind"] is None:
                out_comps.append(MObject())
            elif item["kind"] in kinds:
                out_comps.append(_fn_component(kinds[item["kind"]], item["ids"]))
            else:
                out_comps.append(MObject())
        sets[:] = out_sets
        comps[:] = out_comps
        return None

    def setObjectColorRGB(self, colour):
        self.setObjectColor(colour)
        return None


class MFnTransform(MFnDagNode):
    """A transform: translation, rotation, scale, pivots, the matrix and the limit bookkeeping."""

    kScaleMinLimit = 0
    kScaleMinX = 0
    kScaleMaxX = 1
    kScaleMinY = 2
    kScaleMaxY = 3
    kScaleMinZ = 4
    kScaleMaxZ = 5
    kShearMinXY = 6
    kShearMaxXY = 7
    kShearMinXZ = 8
    kShearMaxXZ = 9
    kShearMinYZ = 10
    kShearMaxYZ = 11
    kRotateMinX = 12
    kRotateMaxX = 13
    kRotateMinY = 14
    kRotateMaxY = 15
    kRotateMinZ = 16
    kRotateMaxZ = 17
    kTranslateMinX = 18
    kTranslateMaxX = 19
    kTranslateMinY = 20
    kTranslateMaxY = 21
    kTranslateMinZ = 22
    kTranslateMaxZ = 23

    _limit_attr = "aztekTransformLimits"
    _rest_attr = "aztekRestTransform"
    _limit_defaults = ([0.001, 1000.0, 0.001, 1000.0, 0.001, 1000.0]
                       + [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0]
                       + [-360.0, 360.0, -360.0, 360.0, -360.0, 360.0]
                       + [-100000.0, 100000.0, -100000.0, 100000.0, -100000.0, 100000.0])

    def _check(self, obj):
        if not obj.hasFn(MFn.kTransform):
            _fn_fail()

    def create(self, parent=None):
        p = None if parent is None or parent.isNull() or parent._kind == "world" else _fn_node_id(parent)
        self._obj = _fn_node(_fn_dag_make("transform", None, p))
        self._path = None
        return self.object()

    def _attr_(self, name):
        return self._nm() + "." + name

    def _has(self, name):
        return _fn_has_attr(self._nm(), name)

    def _hidden_array(self, name):
        if not self._has(name):
            _fn_cmds.addAttr(self._nm(), longName=name, dataType="doubleArray", hidden=True)
        v = _fn_cmds.getAttr(self._attr_(name))
        return [float(x) for x in v] if isinstance(v, (list, tuple)) else []

    def _parent_matrix(self):
        return MMatrix(_fn_api("dag.matrices", id=self._id())["parent"])

    def _world_matrix(self):
        return MMatrix(_fn_api("dag.matrices", id=self._id())["world"])

    def _orient(self):
        if not self._has("jointOrient"):
            return MQuaternion()
        v = _fn_vec(self._attr_("jointOrient"))
        return MEulerRotation(_fn_math.radians(v[0]), _fn_math.radians(v[1]), _fn_math.radians(v[2])).asQuaternion()

    def translation(self, space=MSpace.kTransform):
        t = _fn_vec(self._attr_("translate"))
        if space == MSpace.kWorld:
            return MVector(MPoint(t) * self._parent_matrix())
        return MVector(t)

    def getTranslation(self, space=MSpace.kTransform):
        return self.translation(space)

    def setTranslation(self, vector, space=MSpace.kTransform):
        v = vector
        if space == MSpace.kWorld:
            v = MPoint(vector[0], vector[1], vector[2]) * self._parent_matrix().inverse()
        _fn_set_vec(self._attr_("translate"), v)
        return self

    def translateBy(self, vector, space=MSpace.kTransform):
        if space == MSpace.kWorld:
            t = self.translation(MSpace.kWorld) + MVector(vector[0], vector[1], vector[2])
            return self.setTranslation(t, MSpace.kWorld)
        v = MVector(vector[0], vector[1], vector[2])
        if space in (MSpace.kObject, MSpace.kPreTransform):
            v = v * MMatrix(self.rotation(asQuaternion=True).asMatrix())
        return self.setTranslation(MVector(_fn_vec(self._attr_("translate"))) + v)

    def rotationOrder(self):
        return MTransformationMatrix.kXYZ + int(_fn_cmds.getAttr(self._attr_("rotateOrder")))

    def setRotationOrder(self, order, reorder=True):
        e = self._euler()
        new = order - 1
        if reorder:
            e = e.reorder(new)
        _fn_cmds.setAttr(self._attr_("rotateOrder"), new)
        self._set_euler(e)
        return self

    def _euler(self):
        v = _fn_vec(self._attr_("rotate"))
        return MEulerRotation(_fn_math.radians(v[0]), _fn_math.radians(v[1]), _fn_math.radians(v[2]),
                              int(_fn_cmds.getAttr(self._attr_("rotateOrder"))))

    def _set_euler(self, e):
        _fn_set_vec(self._attr_("rotate"), (_fn_math.degrees(e.x), _fn_math.degrees(e.y), _fn_math.degrees(e.z)))

    def rotation(self, space=MSpace.kTransform, asQuaternion=False):
        if space == MSpace.kWorld:
            m = _fn_strip_scale(self._world_matrix())
            order = int(_fn_cmds.getAttr(self._attr_("rotateOrder")))
            e = _fn_decompose(m, order)
            return e.asQuaternion() if asQuaternion else e
        e = self._euler()
        return e.asQuaternion() if asQuaternion else e

    def getRotation(self, out=None, space=MSpace.kTransform, *rest):
        value = self.rotation(space)
        if out is None:
            return value
        if isinstance(out, MQuaternion):
            _copy(out, self.rotation(space, True))
        elif isinstance(out, MEulerRotation):
            _copy(out, value)
        else:
            _fn_out(out, value.x, value.y, value.z)
            if rest and hasattr(rest[0], "v"):
                _fn_out(rest[0], value.order)
        return None

    def getRotationQuaternion(self, x=None, y=None, z=None, w=None, space=MSpace.kTransform):
        q = self.rotation(space, True)
        if x is None:
            return q
        _fn_out(x, q.x)
        _fn_out(y, q.y)
        _fn_out(z, q.z)
        _fn_out(w, q.w)
        return None

    def setRotation(self, rot, space=MSpace.kTransform):
        order = int(_fn_cmds.getAttr(self._attr_("rotateOrder")))
        q = rot.asQuaternion() if hasattr(rot, "asQuaternion") else rot
        if not hasattr(q, "asMatrix"):
            _fn_fail()
        if space == MSpace.kWorld:
            local = MMatrix(q.asMatrix()) * _fn_strip_scale(self._parent_matrix()).inverse()
            q = _fn_decompose(local, order).asQuaternion()
            q = q * self._orient().inverse()
        if isinstance(rot, MEulerRotation) and rot.order == order and space != MSpace.kWorld:
            self._set_euler(rot)
        else:
            self._set_euler(_fn_decompose(q.asMatrix(), order))
        return self

    def rotateBy(self, rot, space=MSpace.kTransform):
        q = rot.asQuaternion() if hasattr(rot, "asQuaternion") else rot
        cur = self._euler().asQuaternion()
        out = q * cur if space in (MSpace.kObject, MSpace.kPreTransform) else cur * q
        return self.setRotation(out)

    def rotateByQuaternion(self, x, y, z, w, space=MSpace.kTransform):
        self.rotateBy(MQuaternion(x, y, z, w), space)
        return None

    def setRotationQuaternion(self, q, space=MSpace.kTransform):
        return self.setRotation(q, space)

    def rotateOrientation(self, space=MSpace.kTransform):
        if not self._has("rotateAxis"):
            return MQuaternion()
        v = _fn_vec(self._attr_("rotateAxis"))
        return MEulerRotation(_fn_math.radians(v[0]), _fn_math.radians(v[1]), _fn_math.radians(v[2])).asQuaternion()

    def setRotateOrientation(self, q, space=MSpace.kTransform, balance=True):
        e = _fn_decompose(q.asMatrix(), 0)
        _fn_set_vec(self._attr_("rotateAxis"), (_fn_math.degrees(e.x), _fn_math.degrees(e.y), _fn_math.degrees(e.z)))
        return self

    def scale(self):
        return _fn_vec(self._attr_("scale"))

    def getScale(self, out=None):
        values = self.scale()
        if out is None:
            return values
        _fn_out(out, *values)
        return None

    def setScale(self, values):
        _fn_set_vec(self._attr_("scale"), values)
        return self

    def scaleBy(self, values):
        s = self.scale()
        return self.setScale([s[0] * values[0], s[1] * values[1], s[2] * values[2]])

    def shear(self, space=MSpace.kTransform):
        return list(_fn_vec(self._attr_("shear")))

    def getShear(self, out=None, space=MSpace.kTransform):
        values = self.shear(space)
        if out is None:
            return values
        _fn_out(out, *values)
        return None

    def setShear(self, values, space=MSpace.kTransform):
        _fn_set_vec(self._attr_("shear"), list(values))
        return self

    def shearBy(self, values, space=MSpace.kTransform):
        s = self.shear()
        return self.setShear([s[0] * values[0], s[1] * values[1], s[2] * values[2]])

    def _pivot(self, attr, space):
        p = MPoint(_fn_vec(self._attr_(attr)))
        return p * self._world_matrix() if space == MSpace.kWorld else p

    def _set_pivot(self, attr, point, space):
        p = MPoint(point) * self._world_matrix().inverse() if space == MSpace.kWorld else MPoint(point)
        _fn_set_vec(self._attr_(attr), (p.x, p.y, p.z))
        return self

    def rotatePivot(self, space=MSpace.kTransform):
        return self._pivot("rotatePivot", space)

    def setRotatePivot(self, point, space=MSpace.kTransform, balance=True):
        return self._set_pivot("rotatePivot", point, space)

    def scalePivot(self, space=MSpace.kTransform):
        return self._pivot("scalePivot", space)

    def setScalePivot(self, point, space=MSpace.kTransform, balance=True):
        return self._set_pivot("scalePivot", point, space)

    def rotatePivotTranslation(self, space=MSpace.kTransform):
        return MVector(_fn_vec(self._attr_("rotatePivotTranslate")))

    def setRotatePivotTranslation(self, v, space=MSpace.kTransform):
        _fn_set_vec(self._attr_("rotatePivotTranslate"), v)
        return self

    def scalePivotTranslation(self, space=MSpace.kTransform):
        return MVector(_fn_vec(self._attr_("scalePivotTranslate")))

    def setScalePivotTranslation(self, v, space=MSpace.kTransform):
        _fn_set_vec(self._attr_("scalePivotTranslate"), v)
        return self

    def transformation(self):
        tm = MTransformationMatrix()
        tm._order = int(_fn_cmds.getAttr(self._attr_("rotateOrder")))
        tm._t = MVector(_fn_vec(self._attr_("translate")))
        e = self._euler()
        orient = self._orient()
        tm.setRotation(e.asQuaternion() * orient if orient != MQuaternion() else e)
        tm._s = self.scale()
        tm._rp = MVector(_fn_vec(self._attr_("rotatePivot")))
        tm._sp = MVector(_fn_vec(self._attr_("scalePivot")))
        tm._rpt = self.rotatePivotTranslation()
        tm._spt = self.scalePivotTranslation()
        tm._ro = self.rotateOrientation()
        return tm

    def setTransformation(self, tm):
        fields = _fn_transform_fields(tm)
        _fn_set_vec(self._attr_("translate"), fields["t"])
        self.setScale(fields["s"])
        _fn_set_vec(self._attr_("shear"), fields.get("sh", [0.0, 0.0, 0.0]))
        order = int(_fn_cmds.getAttr(self._attr_("rotateOrder")))
        q = fields["q"] * self._orient().inverse()
        self._set_euler(_fn_decompose(q.asMatrix(), order))
        _fn_set_vec(self._attr_("rotatePivot"), fields.get("rp", [0.0, 0.0, 0.0]))
        _fn_set_vec(self._attr_("scalePivot"), fields.get("sp", [0.0, 0.0, 0.0]))
        _fn_set_vec(self._attr_("rotatePivotTranslate"), fields.get("rpt", [0.0, 0.0, 0.0]))
        _fn_set_vec(self._attr_("scalePivotTranslate"), fields.get("spt", [0.0, 0.0, 0.0]))
        return self

    def set(self, transform):
        return self.setTransformation(transform)

    def _rest_fields(self):
        st = getattr(self._obj, "_state", None)
        if isinstance(st, dict) and "rest" in st:
            return st["rest"]
        if not self._has(self._rest_attr):
            return None
        v = self._hidden_array(self._rest_attr)
        if len(v) != 16:
            return None
        return _fn_transform_fields(v)

    def restPosition(self):
        fields = self._rest_fields()
        if fields is None:
            return self.transformation()
        return _fn_tm_from_fields(fields)

    def setRestPosition(self, matrix):
        if not hasattr(matrix, "asMatrix") and not hasattr(matrix, "_t"):
            _fn_fail()
        fields = _fn_transform_fields(matrix)
        self._obj._state["rest"] = fields
        try:
            if not self._has(self._rest_attr):
                _fn_cmds.addAttr(self._nm(), longName=self._rest_attr, dataType="doubleArray", hidden=True)
            m = matrix.asMatrix() if hasattr(matrix, "asMatrix") else _fn_tm_from_fields(fields).asMatrix()
            values = list(m._m) if hasattr(m, "_m") else [float(x) for x in m]
            _fn_cmds.setAttr(self._attr_(self._rest_attr), values, type="doubleArray")
        except Exception:
            pass
        return self

    def resetFromRestPosition(self):
        fields = self._rest_fields()
        if fields is None:
            return self
        _fn_set_vec(self._attr_("translate"), fields["t"])
        _fn_set_vec(self._attr_("scale"), fields["s"])
        _fn_set_vec(self._attr_("shear"), fields.get("sh", [0.0, 0.0, 0.0]))
        order = int(_fn_cmds.getAttr(self._attr_("rotateOrder")))
        self._set_euler(_fn_decompose(fields["q"].asMatrix(), order))
        _fn_set_vec(self._attr_("rotatePivot"), fields.get("rp", [0.0, 0.0, 0.0]))
        _fn_set_vec(self._attr_("scalePivot"), fields.get("sp", [0.0, 0.0, 0.0]))
        _fn_set_vec(self._attr_("rotatePivotTranslate"), fields.get("rpt", [0.0, 0.0, 0.0]))
        _fn_set_vec(self._attr_("scalePivotTranslate"), fields.get("spt", [0.0, 0.0, 0.0]))
        return self

    def clearRestPosition(self):
        st = getattr(self._obj, "_state", None)
        if isinstance(st, dict):
            st.pop("rest", None)
        if self._has(self._rest_attr):
            _fn_cmds.deleteAttr(self._attr_(self._rest_attr))
        return self

    def _limit_state(self):
        v = self._hidden_array(self._limit_attr) if self._has(self._limit_attr) else []
        if len(v) != 2 * len(self._limit_defaults):
            return list(self._limit_defaults) + [0.0] * len(self._limit_defaults)
        return v

    def _store_limit_state(self, v):
        if not self._has(self._limit_attr):
            _fn_cmds.addAttr(self._nm(), longName=self._limit_attr, dataType="doubleArray", hidden=True)
        _fn_cmds.setAttr(self._attr_(self._limit_attr), list(v), type="doubleArray")
        return self

    def _limit_slot(self, kind):
        n = len(self._limit_defaults)
        if not isinstance(kind, int) or isinstance(kind, bool) or not 0 <= kind < n:
            _fn_fail("(kInvalidParameter): Unknown limit type")
        return kind

    def isLimited(self, kind):
        v = self._limit_state()
        return v[len(self._limit_defaults) + self._limit_slot(kind)] != 0.0

    def limitValue(self, kind):
        return self._limit_state()[self._limit_slot(kind)]

    def setLimit(self, kind, value):
        slot = self._limit_slot(kind)
        v = self._limit_state()
        v[slot] = float(value)
        return self._store_limit_state(v)

    def enableLimit(self, kind, flag):
        slot = self._limit_slot(kind)
        v = self._limit_state()
        v[len(self._limit_defaults) + slot] = 1.0 if flag else 0.0
        return self._store_limit_state(v)


# ---------------------------------------------------------------------------------------------------------------------
# Cameras


def _fn_cam_shape(node_id):
    info = _fn_info(node_id)
    if info["type"] == "camera":
        return node_id
    for child in info["children"]:
        if _fn_info(child)["type"] == "camera":
            return child
    _fn_fail("Object is not a camera")


def _fn_cam_host(node_id):
    info = _fn_info(node_id)
    return info["parent"] if info["type"] == "camera" else node_id


def _fn_cam_axis(matrix, row):
    x, y, z = matrix[row * 4], matrix[row * 4 + 1], matrix[row * 4 + 2]
    n = _fn_math.sqrt(x * x + y * y + z * z)
    return MVector(0.0, 0.0, 0.0) if n == 0.0 else MVector(x / n, y / n, z / n)


class MFnCamera(MFnDagNode):
    """A camera, read and written through the shape's own channels."""

    kFillFilmFit = 0
    kHorizontalFilmFit = 1
    kVerticalFilmFit = 2
    kOverscanFilmFit = 3
    kInvalid = 4
    kRotateTranslate = 0
    kTranslateRotate = 1

    _lock_attr = "aztekVerticalCameraLock"
    _pivot_attr = "aztekCameraTumblePivot"
    _near_focus_attr = "aztekCameraNearFocus"
    _far_focus_attr = "aztekCameraFarFocus"
    _local_pivot_attr = "aztekCameraPivotLocal"

    def _check(self, obj):
        if obj._kind != "node" or not _fn_api("node.exists", id=obj._id):
            _fn_fail()
        _fn_cam_shape(obj._id)

    def create(self, parent=None):
        p = None if parent is None or parent.isNull() or parent._kind == "world" else _fn_node_id(parent)
        self._obj = _fn_node(_fn_dag_make("camera", None, p))
        self._path = None
        return self.object()

    def _shape_name(self):
        return _fn_info(_fn_cam_shape(self._id()))["name"]

    def _chan(self, name):
        return self._shape_name() + "." + name

    def _read(self, name, fallback=0.0):
        try:
            return _fn_cmds.getAttr(self._chan(name))
        except RuntimeError:
            return fallback

    def _write(self, name, value):
        _fn_cmds.setAttr(self._chan(name), value)
        return None

    def _spare(self, name, fallback):
        if not _fn_has_attr(self._shape_name(), name):
            return fallback
        v = _fn_cmds.getAttr(self._chan(name))
        return v[0] if isinstance(v, (list, tuple)) and len(v) == 1 else v

    def _keep(self, name, value, kind="double"):
        if not _fn_has_attr(self._shape_name(), name):
            if kind == "doubleArray":
                _fn_cmds.addAttr(self._shape_name(), longName=name, dataType="doubleArray", hidden=True)
            elif kind == "bool":
                _fn_cmds.addAttr(self._shape_name(), longName=name, attributeType="bool", hidden=True)
            else:
                _fn_cmds.addAttr(self._shape_name(), longName=name, attributeType="double", hidden=True)
        _fn_cmds.setAttr(self._chan(name), value)
        return None

    def _place(self, space):
        return _fn_api("dag.matrices", id=_fn_cam_host(self._id()))["world" if space == MSpace.kWorld else "local"]

    def eyePoint(self, space=MSpace.kObject, status=None):
        _fn_ok(status)
        m = self._place(space)
        return MPoint(m[12], m[13], m[14])

    def viewDirection(self, space=MSpace.kObject, status=None):
        _fn_ok(status)
        z = _fn_cam_axis(self._place(space), 2)
        return MVector(-z.x, -z.y, -z.z)

    def upDirection(self, space=MSpace.kObject, status=None):
        _fn_ok(status)
        return _fn_cam_axis(self._place(space), 1)

    def rightDirection(self, space=MSpace.kObject, status=None):
        _fn_ok(status)
        return _fn_cam_axis(self._place(space), 0)

    def centerOfInterestPoint(self, space=MSpace.kObject, status=None):
        _fn_ok(status)
        e = self.eyePoint(space)
        v = self.viewDirection(space)
        d = float(self._read("centerOfInterest", 0.0))
        return MPoint(e.x + v.x * d, e.y + v.y * d, e.z + v.z * d)

    def _mover(self):
        return MFnTransform(_fn_node(_fn_cam_host(self._id())))

    def setEyePoint(self, eyeLocation, space=MSpace.kObject):
        p = MVector(eyeLocation[0], eyeLocation[1], eyeLocation[2])
        self._mover().setTranslation(p, MSpace.kWorld if space == MSpace.kWorld else MSpace.kTransform)
        return None

    def setCenterOfInterestPoint(self, centerOfInterest, space=MSpace.kObject):
        e = self.eyePoint(space)
        d = _fn_math.sqrt((centerOfInterest[0] - e.x) ** 2 + (centerOfInterest[1] - e.y) ** 2 + (centerOfInterest[2] - e.z) ** 2)
        self._write("centerOfInterest", d)
        return None

    def _orient(self, view, up):
        v = MVector(view[0], view[1], view[2]).normal()
        u = MVector(up[0], up[1], up[2])
        x = v ^ u
        if x.length() < 1e-9:
            x = v ^ MVector(0.0, 0.0, 1.0)
            if x.length() < 1e-9:
                x = v ^ MVector(1.0, 0.0, 0.0)
        x.normalize()
        z = MVector(-v.x, -v.y, -v.z)
        y = z ^ x
        return MMatrix([x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, 0.0, 0.0, 0.0, 1.0])

    def set(self, wsEyeLocation, wsViewDirection, wsUpDirection, horizFieldOfView, aspectRatio):
        self._mover().setTranslation(MVector(wsEyeLocation[0], wsEyeLocation[1], wsEyeLocation[2]), MSpace.kWorld)
        order = int(_fn_cmds.getAttr(self._mover()._attr_("rotateOrder")))
        e = _fn_decompose(self._orient(wsViewDirection, wsUpDirection), order)
        self._mover().setRotation(e, MSpace.kWorld)
        self.setHorizontalFieldOfView(horizFieldOfView)
        self.setAspectRatio(aspectRatio)
        return None

    def hasSamePerspective(self, otherCamera, status=None):
        _fn_ok(status)
        other = otherCamera if isinstance(otherCamera, MFnCamera) else MFnCamera(otherCamera)
        for name in ("focalLength", "horizontalFilmAperture", "verticalFilmAperture", "horizontalFilmOffset",
                     "verticalFilmOffset", "lensSqueezeRatio", "orthographicWidth"):
            if abs(float(self._read(name, 0.0)) - float(other._read(name, 0.0))) > 1e-6:
                return False
        return bool(self.isOrtho()) == bool(other.isOrtho())

    def copyViewFrom(self, otherCamera):
        other = otherCamera if isinstance(otherCamera, MFnCamera) else MFnCamera(otherCamera)
        for name in ("focalLength", "horizontalFilmAperture", "verticalFilmAperture", "horizontalFilmOffset",
                     "verticalFilmOffset", "lensSqueezeRatio", "centerOfInterest", "nearClipPlane", "farClipPlane",
                     "orthographicWidth", "orthographic", "panZoomEnabled", "renderPanZoom", "horizontalPan",
                     "verticalPan", "zoom"):
            self._write(name, other._read(name, 0.0))
        m = other._place(MSpace.kWorld)
        return self.set(MPoint(m[12], m[13], m[14]), other.viewDirection(MSpace.kWorld), other.upDirection(MSpace.kWorld),
                        other.horizontalFieldOfView(), other.aspectRatio())

    def horizontalFilmAperture(self, status=None):
        _fn_ok(status)
        return float(self._read("horizontalFilmAperture"))

    def setHorizontalFilmAperture(self, value):
        return self._write("horizontalFilmAperture", float(value))

    def verticalFilmAperture(self, status=None):
        _fn_ok(status)
        return float(self._read("verticalFilmAperture"))

    def setVerticalFilmAperture(self, value):
        return self._write("verticalFilmAperture", float(value))

    def getFilmApertureLimits(self, mn=None, mx=None):
        _fn_out(mn, 0.0001)
        _fn_out(mx, 1000000.0)

    def aspectRatio(self, status=None):
        _fn_ok(status)
        v = float(self._read("verticalFilmAperture"))
        return float(self._read("horizontalFilmAperture")) / v if v else 0.0

    def setAspectRatio(self, aspectRatio):
        r = float(aspectRatio)
        v = float(self._read("verticalFilmAperture"))
        h = float(self._read("horizontalFilmAperture"))
        if self.isVerticalLock():
            self._write("horizontalFilmAperture", v * r)
        else:
            self._write("verticalFilmAperture", h / r if r else v)
        return None

    def getAspectRatioLimits(self, mn=None, mx=None):
        _fn_out(mn, 0.0001)
        _fn_out(mx, 1000000.0)

    def isVerticalLock(self, status=None):
        _fn_ok(status)
        return bool(self._spare(self._lock_attr, False))

    def setVerticalLock(self, lockFlag):
        return self._keep(self._lock_attr, 1.0 if lockFlag else 0.0, "bool")

    def horizontalFilmOffset(self, status=None):
        _fn_ok(status)
        return float(self._read("horizontalFilmOffset"))

    def setHorizontalFilmOffset(self, value):
        return self._write("horizontalFilmOffset", float(value))

    def verticalFilmOffset(self, status=None):
        _fn_ok(status)
        return float(self._read("verticalFilmOffset"))

    def setVerticalFilmOffset(self, value):
        return self._write("verticalFilmOffset", float(value))

    def filmFit(self, status=None):
        _fn_ok(status)
        return int(round(float(self._read("filmFit"))))

    def setFilmFit(self, value):
        return self._write("filmFit", int(value))

    def filmFitOffset(self, status=None):
        _fn_ok(status)
        return float(self._read("filmFitOffset"))

    def setFilmFitOffset(self, value):
        return self._write("filmFitOffset", float(value))

    def overscan(self, status=None):
        _fn_ok(status)
        return float(self._read("overscan"))

    def setOverscan(self, value):
        return self._write("overscan", float(value))

    def horizontalRollPivot(self, status=None):
        _fn_ok(status)
        return float(self._read("horizontalRollPivot"))

    def setHorizontalRollPivot(self, value):
        return self._write("horizontalRollPivot", float(value))

    def verticalRollPivot(self, status=None):
        _fn_ok(status)
        return float(self._read("verticalRollPivot"))

    def setVerticalRollPivot(self, value):
        return self._write("verticalRollPivot", float(value))

    def filmRollValue(self, status=None):
        _fn_ok(status)
        return float(self._read("filmRollValue"))

    def setFilmRollValue(self, value):
        return self._write("filmRollValue", float(value))

    def filmRollOrder(self, status=None):
        _fn_ok(status)
        return int(round(float(self._read("filmRollOrder"))))

    def setFilmRollOrder(self, value):
        return self._write("filmRollOrder", int(value))

    def preScale(self, status=None):
        _fn_ok(status)
        return float(self._read("preScale"))

    def setPreScale(self, value):
        return self._write("preScale", float(value))

    def postScale(self, status=None):
        _fn_ok(status)
        return float(self._read("postScale"))

    def setPostScale(self, value):
        return self._write("postScale", float(value))

    def filmTranslateH(self, status=None):
        _fn_ok(status)
        return float(self._read("filmTranslateH"))

    def setFilmTranslateH(self, value):
        return self._write("filmTranslateH", float(value))

    def filmTranslateV(self, status=None):
        _fn_ok(status)
        return float(self._read("filmTranslateV"))

    def setFilmTranslateV(self, value):
        return self._write("filmTranslateV", float(value))

    def shakeEnabled(self, status=None):
        _fn_ok(status)
        return bool(self._read("shakeEnabled"))

    def setShakeEnabled(self, enabled):
        return self._write("shakeEnabled", bool(enabled))

    def horizontalShake(self, status=None):
        _fn_ok(status)
        return float(self._read("horizontalShake"))

    def setHorizontalShake(self, value):
        return self._write("horizontalShake", float(value))

    def verticalShake(self, status=None):
        _fn_ok(status)
        return float(self._read("verticalShake"))

    def setVerticalShake(self, value):
        return self._write("verticalShake", float(value))

    def shakeOverscanEnabled(self, status=None):
        _fn_ok(status)
        return bool(self._read("shakeOverscanEnabled"))

    def setShakeOverscanEnabled(self, enabled):
        return self._write("shakeOverscanEnabled", bool(enabled))

    def shakeOverscan(self, status=None):
        _fn_ok(status)
        return float(self._read("shakeOverscan"))

    def setShakeOverscan(self, value):
        return self._write("shakeOverscan", float(value))

    def panZoomEnabled(self, status=None):
        _fn_ok(status)
        return bool(self._read("panZoomEnabled"))

    def setPanZoomEnabled(self, enabled):
        return self._write("panZoomEnabled", bool(enabled))

    def renderPanZoom(self, status=None):
        _fn_ok(status)
        return bool(self._read("renderPanZoom"))

    def setRenderPanZoom(self, render):
        return self._write("renderPanZoom", bool(render))

    def horizontalPan(self, status=None):
        _fn_ok(status)
        return float(self._read("horizontalPan"))

    def setHorizontalPan(self, value):
        return self._write("horizontalPan", float(value))

    def verticalPan(self, status=None):
        _fn_ok(status)
        return float(self._read("verticalPan"))

    def setVerticalPan(self, value):
        return self._write("verticalPan", float(value))

    def zoom(self, status=None):
        _fn_ok(status)
        return float(self._read("zoom"))

    def setZoom(self, value):
        return self._write("zoom", float(value))

    def stereoHITEnabled(self, status=None):
        _fn_ok(status)
        return bool(self._read("stereoHorizontalImageTranslateEnabled"))

    def setStereoHITEnabled(self, enabled):
        return self._write("stereoHorizontalImageTranslateEnabled", bool(enabled))

    def stereoHIT(self, status=None):
        _fn_ok(status)
        return float(self._read("stereoHorizontalImageTranslate"))

    def setStereoHIT(self, value):
        return self._write("stereoHorizontalImageTranslate", float(value))

    def horizontalFieldOfView(self, status=None):
        _fn_ok(status)
        fl = float(self._read("focalLength"))
        return 2.0 * _fn_math.atan(0.5 * float(self._read("horizontalFilmAperture")) * 25.4 / fl) if fl else 0.0

    def setHorizontalFieldOfView(self, fov):
        h = float(self._read("horizontalFilmAperture"))
        return self._write("focalLength", 0.5 * h * 25.4 / _fn_math.tan(float(fov) * 0.5))

    def verticalFieldOfView(self, status=None):
        _fn_ok(status)
        fl = float(self._read("focalLength"))
        return 2.0 * _fn_math.atan(0.5 * float(self._read("verticalFilmAperture")) * 25.4 / fl) if fl else 0.0

    def setVerticalFieldOfView(self, fov):
        v = float(self._read("verticalFilmAperture"))
        return self._write("focalLength", 0.5 * v * 25.4 / _fn_math.tan(float(fov) * 0.5))

    def focalLength(self, status=None):
        _fn_ok(status)
        return float(self._read("focalLength"))

    def setFocalLength(self, value):
        return self._write("focalLength", float(value))

    def getFocalLengthLimits(self, mn=None, mx=None):
        _fn_out(mn, 2.5)
        _fn_out(mx, 100000.0)

    def lensSqueezeRatio(self, status=None):
        _fn_ok(status)
        return float(self._read("lensSqueezeRatio"))

    def setLensSqueezeRatio(self, value):
        return self._write("lensSqueezeRatio", float(value))

    def _window(self, windowAspect, overscan=False, squeeze=False, panZoom=False):
        ax = float(self._read("horizontalFilmAperture"))
        ay = float(self._read("verticalFilmAperture"))
        ox = float(self._read("horizontalFilmOffset"))
        oy = float(self._read("verticalFilmOffset"))
        if squeeze:
            s = float(self._read("lensSqueezeRatio")) or 1.0
            ax /= s
            ox /= s
        if overscan:
            o = float(self._read("overscan"))
            ax *= o
            ay *= o
            ox *= o
            oy *= o
        if panZoom:
            z = float(self._read("zoom")) or 1.0
            ax /= z
            ay /= z
            ox += float(self._read("horizontalPan"))
            oy += float(self._read("verticalPan"))
        wa = float(windowAspect) or (ax / ay if ay else 1.0)
        fit = self.filmFit()
        if fit == self.kHorizontalFilmFit:
            ay = ax / wa
        elif fit == self.kVerticalFilmFit:
            ax = ay * wa
        elif fit == self.kFillFilmFit:
            if wa > (ax / ay if ay else wa):
                ay = ax / wa
            else:
                ax = ay * wa
        else:
            if wa > (ax / ay if ay else wa):
                ax = ay * wa
            else:
                ay = ax / wa
        return ax, ay, ox, oy

    def getFilmFrustum(self, distance, a=None, b=None, c=None, d=None, applyPanZoom=False):
        depth = float(distance)
        array_form = a is not None and (hasattr(a, "setLength") or isinstance(a, (list, tuple)))
        pan = bool(b) if array_form and isinstance(b, (bool, int)) else bool(applyPanZoom)
        ax, ay, ox, oy = self._window(self.aspectRatio(), False, True, pan)
        scale = 1.0 if self.isOrtho() else (depth * 25.4 / float(self._read("focalLength")) if self._read("focalLength") else 0.0)
        hw, hh = (ax / 2.0) * scale, (ay / 2.0) * scale
        ox, oy = ox * scale, oy * scale
        if self.isOrtho():
            hw = float(self._read("orthographicWidth")) / 2.0
            hh = hw * (ay / ax if ax else 1.0)
            ox, oy = 0.0, 0.0
        corners = [MPoint(-hw + ox, -hh + oy, -depth), MPoint(hw + ox, -hh + oy, -depth),
                   MPoint(hw + ox, hh + oy, -depth), MPoint(-hw + ox, hh + oy, -depth)]
        if array_form:
            if isinstance(a, list):
                a[:] = corners
            else:
                a.setLength(4)
                for i, p in enumerate(corners):
                    _copy(a[i], p)
            return None
        _fn_out(a, hw * 2.0)
        _fn_out(b, hh * 2.0)
        _fn_out(c, ox)
        _fn_out(d, oy)

    def getPortFieldOfView(self, width, height, horizontalFOV=None, verticalFOV=None):
        h = self.horizontalFieldOfView()
        v = self.verticalFieldOfView()
        wa = (float(width) / float(height)) if height else 1.0
        fit = self.filmFit()
        if fit == self.kHorizontalFilmFit:
            v = 2.0 * _fn_math.atan(_fn_math.tan(h * 0.5) / wa)
        elif fit == self.kVerticalFilmFit:
            h = 2.0 * _fn_math.atan(_fn_math.tan(v * 0.5) * wa)
        elif fit == self.kFillFilmFit:
            if wa > (h / v if v else wa):
                v = 2.0 * _fn_math.atan(_fn_math.tan(h * 0.5) / wa)
            else:
                h = 2.0 * _fn_math.atan(_fn_math.tan(v * 0.5) * wa)
        _fn_out(horizontalFOV, h)
        _fn_out(verticalFOV, v)

    def getViewParameters(self, windowAspect, apertureX=None, apertureY=None, offsetX=None, offsetY=None,
                          applyOverscan=False, applySqueeze=False, applyPanZoom=False):
        ax, ay, ox, oy = self._window(windowAspect, applyOverscan, applySqueeze, applyPanZoom)
        _fn_out(apertureX, ax)
        _fn_out(apertureY, ay)
        _fn_out(offsetX, ox)
        _fn_out(offsetY, oy)

    def getViewingFrustum(self, windowAspect, left=None, right=None, bottom=None, top=None,
                          applyOverscan=False, applySqueeze=False, applyPanZoom=False):
        ax, ay, ox, oy = self._window(windowAspect, applyOverscan, applySqueeze, applyPanZoom)
        _fn_out(left, -ax / 2.0 + ox)
        _fn_out(right, ax / 2.0 + ox)
        _fn_out(bottom, -ay / 2.0 + oy)
        _fn_out(top, ay / 2.0 + oy)

    def getRenderingFrustum(self, windowAspect, left=None, right=None, bottom=None, top=None):
        ax, ay, ox, oy = self._window(windowAspect, False, False, False)
        _fn_out(left, -ax / 2.0 + ox)
        _fn_out(right, ax / 2.0 + ox)
        _fn_out(bottom, -ay / 2.0 + oy)
        _fn_out(top, ay / 2.0 + oy)

    def _clip(self):
        n = float(self._read("nearClipPlane")) or 1e-4
        f = float(self._read("farClipPlane")) or n * 1e4
        return n, f if f > n else n * 1e4

    def projectionMatrix(self, status=None, context=None):
        _fn_ok(status)
        n, f = self._clip()
        if self.isOrtho():
            w = float(self._read("orthographicWidth")) or 1.0
            aw = self.aspectRatio() or 1.0
            r, t = w / 2.0, (w / 2.0) / aw
            return MFloatMatrix([1.0 / r, 0.0, 0.0, 0.0, 0.0, 1.0 / t, 0.0, 0.0,
                                 0.0, 0.0, -2.0 / (f - n), 0.0, 0.0, 0.0, -(f + n) / (f - n), 1.0])
        t = n * _fn_math.tan(self.verticalFieldOfView() * 0.5)
        r = t * (self.aspectRatio() or 1.0)
        return MFloatMatrix([n / r, 0.0, 0.0, 0.0, 0.0, n / t, 0.0, 0.0,
                             0.0, 0.0, -(f + n) / (f - n), -1.0, 0.0, 0.0, -2.0 * f * n / (f - n), 0.0])

    def postProjectionMatrix(self, status=None, context=None):
        _fn_ok(status)
        pre = float(self._read("preScale"))
        post = float(self._read("postScale"))
        roll = _fn_math.radians(float(self._read("filmRollValue")))
        tx, ty = float(self._read("filmTranslateH")), float(self._read("filmTranslateV"))
        px, py = float(self._read("horizontalRollPivot")), float(self._read("verticalRollPivot"))
        c, s = _fn_math.cos(roll) * pre * post, _fn_math.sin(roll) * pre * post
        ox = tx + px - (px * c - py * s)
        oy = ty + py - (px * s + py * c)
        return MFloatMatrix([c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, ox, oy, 0.0, 1.0])

    def isDisplayGateMask(self, status=None):
        _fn_ok(status)
        return bool(self._read("displayGateMask"))

    def setDisplayGateMask(self, value):
        return self._write("displayGateMask", bool(value))

    def isDisplayFilmGate(self, status=None):
        _fn_ok(status)
        return bool(self._read("displayFilmGate"))

    def setDisplayFilmGate(self, value):
        return self._write("displayFilmGate", bool(value))

    def isClippingPlanes(self, status=None):
        _fn_ok(status)
        return bool(self._read("clippingPlanes"))

    def setClippingPlanes(self, value):
        return self._write("clippingPlanes", bool(value))

    def nearClippingPlane(self, status=None):
        _fn_ok(status)
        return float(self._read("nearClipPlane"))

    def setNearClippingPlane(self, value):
        return self._write("nearClipPlane", float(value))

    def farClippingPlane(self, status=None):
        _fn_ok(status)
        return float(self._read("farClipPlane"))

    def setFarClippingPlane(self, value):
        return self._write("farClipPlane", float(value))

    def setNearFarClippingPlanes(self, near, far):
        self._write("nearClipPlane", float(near))
        return self._write("farClipPlane", float(far))

    def unnormalizedNearClippingPlane(self, status=None):
        _fn_ok(status)
        return float(self._read("nearClipPlane")) * float(self._read("cameraScale"))

    def unnormalizedFarClippingPlane(self, status=None):
        _fn_ok(status)
        return float(self._read("farClipPlane")) * float(self._read("cameraScale"))

    def isDepthOfField(self, status=None):
        _fn_ok(status)
        return bool(self._read("depthOfField"))

    def setDepthOfField(self, value):
        return self._write("depthOfField", bool(value))

    def fStop(self, status=None):
        _fn_ok(status)
        return float(self._read("fStop"))

    def setFStop(self, value):
        return self._write("fStop", float(value))

    def focusDistance(self, status=None):
        _fn_ok(status)
        return float(self._read("focusDistance"))

    def setFocusDistance(self, value):
        return self._write("focusDistance", float(value))

    def nearFocusDistance(self, status=None):
        _fn_ok(status)
        return float(self._spare(self._near_focus_attr, self.focusDistance()))

    def setNearFocusDistance(self, value):
        return self._keep(self._near_focus_attr, float(value))

    def farFocusDistance(self, status=None):
        _fn_ok(status)
        return float(self._spare(self._far_focus_attr, self.focusDistance()))

    def setFarFocusDistance(self, value):
        return self._keep(self._far_focus_attr, float(value))

    def computeDepthOfField(self, nearLimit=None):
        f = float(self._read("focalLength")) / 1000.0
        n = float(self._read("fStop")) or 1.0
        c = 0.001 * 0.0254
        h = f * f / (n * c) + f if f else 0.0
        s = float(self._read("focusDistance")) / 100.0
        if h and s < h:
            near = s * (h - f) / (h + s - 2.0 * f)
            far = s * (h - f) / (h - s) if s < h else s * 1e4
        else:
            near, far = s, s * 1e4
        if nearLimit is not None:
            near = max(1e-9, float(nearLimit) / 100.0)
            far = h * near / (h - near) if h > near else near * 1e4
        self._keep(self._near_focus_attr, near * 100.0)
        return self._keep(self._far_focus_attr, far * 100.0)

    def isMotionBlur(self, status=None):
        _fn_ok(status)
        return bool(self._read("motionBlur"))

    def setMotionBlur(self, value):
        return self._write("motionBlur", bool(value))

    def shutterAngle(self, status=None):
        _fn_ok(status)
        return float(self._read("shutterAngle"))

    def setShutterAngle(self, value):
        return self._write("shutterAngle", float(value))

    def centerOfInterest(self, status=None):
        _fn_ok(status)
        return float(self._read("centerOfInterest"))

    def setCenterOfInterest(self, value):
        return self._write("centerOfInterest", float(value))

    def isOrtho(self, status=None):
        _fn_ok(status)
        return bool(self._read("orthographic"))

    def setIsOrtho(self, orthoState, useDist=None):
        on = bool(orthoState)
        if on and useDist is not None:
            h = self.horizontalFieldOfView()
            self._write("orthographicWidth", 2.0 * float(useDist) * _fn_math.tan(h * 0.5))
        return self._write("orthographic", on)

    def orthoWidth(self, status=None):
        _fn_ok(status)
        return float(self._read("orthographicWidth"))

    def setOrthoWidth(self, value):
        return self._write("orthographicWidth", float(value))

    def cameraScale(self, status=None):
        _fn_ok(status)
        return float(self._read("cameraScale"))

    def setCameraScale(self, value):
        return self._write("cameraScale", float(value))

    def tumblePivot(self, status=None):
        _fn_ok(status)
        p = self._spare(self._pivot_attr, [0.0, 0.0, 0.0])
        p = p if isinstance(p, (list, tuple)) else [p, 0.0, 0.0]
        return MPoint(p[0], p[1] if len(p) > 1 else 0.0, p[2] if len(p) > 2 else 0.0)

    def setTumblePivot(self, point):
        return self._keep(self._pivot_attr, [float(point[0]), float(point[1]), float(point[2])], "doubleArray")

    def isUsePivotAsLocalSpace(self, status=None):
        _fn_ok(status)
        return bool(self._spare(self._local_pivot_attr, False))

    def setUsePivotAsLocalSpace(self, how):
        return self._keep(self._local_pivot_attr, 1.0 if how else 0.0, "bool")

    def usePivotAsLocalSpace(self, status=None):
        return self.isUsePivotAsLocalSpace(status)

    def setStereo(self, stereo):
        return None

    def isStereo(self, status=None):
        return False

    def setParallelView(self, parallelView):
        return None

    def isParallelView(self, status=None):
        return False

    def setEyeOffset(self, eyeOffset):
        return None

    def eyeOffset(self, status=None):
        return 0.0


# ---------------------------------------------------------------------------------------------------------------------
# Camera sets


_FN_CAMERA_SETS = {}
_FN_CAMERA_SET_COUNT = [0]


def _fn_camset_layers(fn):
    key = fn._id()
    layers = _FN_CAMERA_SETS.get(key)
    if layers is None:
        layers = _FN_CAMERA_SETS[key] = []
    return layers


def _fn_camset_camera_id(value):
    if isinstance(value, MDagPath):
        return value.fullPathName()
    if isinstance(value, MObject):
        info = _fn_info(value._id)
        return info["path"] if info else ""
    return str(value)


def _fn_camset_add(fn, index, camera, scene_data=None):
    layer = {"camera": _fn_camset_camera_id(camera), "set": MObject(scene_data) if scene_data is not None else MObject(),
             "active": True, "order": -1, "clear_depth": True}
    layers = _fn_camset_layers(fn)
    if index is None or index >= len(layers):
        layers.append(layer)
    else:
        layers.insert(max(0, int(index)), layer)
    return None


def _fn_camset_check(fn, index):
    layers = _fn_camset_layers(fn)
    if not 0 <= index < len(layers):
        _fn_fail("(kInvalidParameter): The layer index is out of range")
    return layers[index]


class MFnCameraSet(MFnDependencyNode):
    """A camera set: its ordered camera layers and each layer's active and depth state."""

    def type(self):
        return MFn.kCameraSet

    def create(self, *args, **kw):
        name = None
        cameras = None
        sets = None
        for value in args:
            if isinstance(value, str):
                name = value
            elif isinstance(value, (list, tuple)) and value and isinstance(value[0], MObject) and value[0]._kind == "attr":
                sets = value
            elif isinstance(value, (list, tuple)):
                cameras = value
            elif isinstance(value, (MDagPathArray, MObjectArray)):
                cameras = value
        if not name:
            _FN_CAMERA_SET_COUNT[0] += 1
            name = "cameraSet%d" % (_FN_CAMERA_SET_COUNT[0],)
        made = _fn_cmds.createNode("transform", n=str(name), skipSelect=True)
        nid = _fn_api("node.find", name=made)
        _FN_CAMERA_SETS[nid] = []
        self._obj = _fn_node(nid)
        if cameras:
            for i, path in enumerate(cameras):
                _fn_camset_add(self, None, path, sets[i] if sets is not None and i < len(sets) else None)
        return self.object()

    def appendLayer(self, camera, sceneData=None):
        return _fn_camset_add(self, None, camera, sceneData)

    def insertLayer(self, index, camera, sceneData=None):
        return _fn_camset_add(self, int(index), camera, sceneData)

    def deleteLayer(self, index):
        layers = _fn_camset_layers(self)
        if not 0 <= index < len(layers):
            _fn_fail("(kInvalidParameter): The layer index is out of range")
        layers.pop(index)
        return None

    def clear(self):
        _FN_CAMERA_SETS[self._id()] = []
        return None

    def getNumLayers(self, status=None):
        _fn_ok(status)
        return len(_fn_camset_layers(self))

    def setLayerCamera(self, index, camera):
        _fn_camset_check(self, index)["camera"] = _fn_camset_camera_id(camera)
        return None

    def getLayerCamera(self, index, camera, status=None):
        _fn_ok(status)
        path = _fn_camset_check(self, index)["camera"]
        _copy(camera, _fn_path(_fn_api("node.find", name=path)))
        return None

    def setLayerSceneData(self, index, sceneData):
        _fn_camset_check(self, index)["set"] = MObject(sceneData)
        return None

    def getLayerSceneData(self, index, sceneData, status=None):
        _fn_ok(status)
        _copy(sceneData, _fn_camset_check(self, index)["set"])
        return None

    def setLayerActive(self, index, active):
        _fn_camset_check(self, index)["active"] = bool(active)
        return None

    def isLayerActive(self, index, status=None):
        _fn_ok(status)
        return bool(_fn_camset_check(self, index)["active"])

    def setLayerOrder(self, index, order):
        _fn_camset_check(self, index)["order"] = int(order)
        return None

    def getLayerOrder(self, index, order, status=None):
        _fn_ok(status)
        _fn_out(order, int(_fn_camset_check(self, index)["order"]))
        return None

    def getSortedIndices(self, indices, status=None):
        _fn_ok(status)
        layers = _fn_camset_layers(self)
        order = sorted(range(len(layers)), key=lambda i: layers[i]["order"], reverse=True)
        indices[:] = order
        return None

    def setLayerClearDepthValue(self, index, depth):
        _fn_camset_check(self, index)["clear_depth"] = bool(depth)
        return None

    def getLayerClearDepthValue(self, index, depth, status=None):
        _fn_ok(status)
        _fn_out(depth, bool(_fn_camset_check(self, index)["clear_depth"]))
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Mesh data


def _fn_numbers(code, raw):
    import array as _array
    if isinstance(raw, (bytes, bytearray)):
        a = _array.array(code)
        a.frombytes(raw)
        return a
    return raw


class _FnMeshData:
    """A mesh's arrays at one scene version, with the adjacency worked out on demand."""

    def __init__(self, d):
        self.shape = d["shape"]
        self.points = _fn_numbers("d", d["points"])
        self.counts = _fn_numbers("q", d["counts"])
        self.connects = _fn_numbers("q", d["connects"])
        self.corner_edges = _fn_numbers("q", d["corner_edges"])
        self.edges = _fn_numbers("q", d["edges"])
        self.corner_normals = _fn_numbers("d", d["corner_normals"])
        self.point_normals = _fn_numbers("d", d["point_normals"])
        self.has_uvs = d["has_uvs"]
        self.corner_maps = _fn_numbers("q", d["corner_maps"])
        self.map_uvs = _fn_numbers("d", d["map_uvs"])
        self.num_vertices = len(self.points) // 3
        self.num_edges = len(self.edges) // 2
        self.num_faces = len(self.counts)
        self.num_corners = len(self.connects)
        self.num_uvs = len(self.map_uvs) // 2 if self.has_uvs else 0
        self.offsets = [0] * (self.num_faces + 1)
        for i, c in enumerate(self.counts):
            self.offsets[i + 1] = self.offsets[i] + c
        self.point_at = {v: i for i, v in enumerate(d["point_ids"])} if d["point_ids"] else None
        self.edge_at = {v: i for i, v in enumerate(d["edge_ids"])} if d["edge_ids"] else None
        self.face_at = {v: i for i, v in enumerate(d["face_ids"])} if d["face_ids"] else None
        self._world = None
        self._vf = None
        self._ef = None
        self._nid = None
        self._tangents = {}
        self._tid = {}
        self._colors = {}

    def world(self):
        if self._world is None:
            self._world = MMatrix(_fn_api("dag.matrices", id=self.shape)["world"])
        return self._world

    def point(self, i, space=MSpace.kObject):
        if not 0 <= i < self.num_vertices:
            _fn_fail("Vertex index out of range")
        p = MPoint(self.points[i * 3], self.points[i * 3 + 1], self.points[i * 3 + 2])
        return p * self.world() if space == MSpace.kWorld else p

    def to_object(self, p, space):
        return MPoint(p) * self.world().inverse() if space == MSpace.kWorld else MPoint(p)

    def dir_out(self, x, y, z, space):
        v = MVector(x, y, z)
        if space == MSpace.kWorld:
            v = _fn_normal_out(v, self.world())
        return v

    def face(self, f):
        if not 0 <= f < self.num_faces:
            _fn_fail("Polygon index out of range")
        return self.offsets[f], self.offsets[f + 1]

    def face_vertices(self, f):
        a, b = self.face(f)
        return list(self.connects[a:b])

    def face_edges(self, f):
        a, b = self.face(f)
        return list(self.corner_edges[a:b])

    def edge_ends(self, e):
        if not 0 <= e < self.num_edges:
            _fn_fail("Edge index out of range")
        return self.edges[e * 2], self.edges[e * 2 + 1]

    def vertex_faces(self):
        if self._vf is None:
            vf = [[] for _ in range(self.num_vertices)]
            for f in range(self.num_faces):
                for v in self.face_vertices(f):
                    if 0 <= v < len(vf):
                        vf[v].append(f)
            self._vf = vf
        return self._vf

    def edge_faces(self):
        if self._ef is None:
            ef = [[] for _ in range(self.num_edges)]
            for f in range(self.num_faces):
                for e in self.face_edges(f):
                    if 0 <= e < len(ef):
                        ef[e].append(f)
            self._ef = ef
        return self._ef

    def corner(self, f, v):
        a, b = self.face(f)
        for c in range(a, b):
            if self.connects[c] == v:
                return c
        _fn_fail("Vertex is not on that polygon")

    def corner_normal(self, c, space=MSpace.kObject):
        n = self.corner_normals
        if c * 3 + 2 >= len(n):
            return MVector()
        return self.dir_out(n[c * 3], n[c * 3 + 1], n[c * 3 + 2], space)

    def vertex_normal(self, v, space=MSpace.kObject):
        if not 0 <= v < self.num_vertices:
            _fn_fail("Vertex index out of range")
        n = self.point_normals
        return self.dir_out(n[v * 3], n[v * 3 + 1], n[v * 3 + 2], space)

    def face_normal(self, f, space=MSpace.kObject):
        nx = ny = nz = 0.0
        vs = self.face_vertices(f)
        p = self.points
        for i, a in enumerate(vs):
            b = vs[(i + 1) % len(vs)]
            ax, ay, az, bx, by, bz = p[a * 3], p[a * 3 + 1], p[a * 3 + 2], p[b * 3], p[b * 3 + 1], p[b * 3 + 2]
            nx += ay * bz - az * by
            ny += az * bx - ax * bz
            nz += ax * by - ay * bx
        v = MVector(nx, ny, nz)
        return self.dir_out(*v.normal(), space) if v.length() > 1e-20 else MVector()

    def face_center(self, f, space=MSpace.kObject):
        vs = self.face_vertices(f)
        x = y = z = 0.0
        for v in vs:
            x += self.points[v * 3]
            y += self.points[v * 3 + 1]
            z += self.points[v * 3 + 2]
        c = MPoint(x / len(vs), y / len(vs), z / len(vs))
        return c * self.world() if space == MSpace.kWorld else c

    def face_area(self, f, space=MSpace.kObject):
        vs = [self.point(v, space) for v in self.face_vertices(f)]
        total = MVector()
        for i in range(1, len(vs) - 1):
            total = total + ((vs[i] - vs[0]) ^ (vs[i + 1] - vs[0]))
        return total.length() * 0.5

    def normal_ids(self):
        if self._nid is None:
            ids = [0] * self.num_corners
            normals = []
            seen = {}
            n = self.corner_normals
            for c in range(self.num_corners):
                key = (self.connects[c], round(n[c * 3], 5), round(n[c * 3 + 1], 5), round(n[c * 3 + 2], 5))
                i = seen.get(key)
                if i is None:
                    i = seen[key] = len(normals)
                    normals.append((n[c * 3], n[c * 3 + 1], n[c * 3 + 2]))
                ids[c] = i
            self._nid = (ids, normals)
        return self._nid

    def uv_of_corner(self, c):
        m = self.corner_maps[c]
        return self.map_uvs[m * 2], self.map_uvs[m * 2 + 1]

    def uv_set(self):
        return (_fn_cmds.polyUVSet(self.shape, q=True, currentUVSet=True) or ["map1"])[0]

    def tangents(self, uv_set=None):
        name = uv_set or self.uv_set()
        if name not in self._tangents:
            try:
                self._tangents[name] = _fn_api("mesh.tangents", id=self.shape, set=name)["tangents"]
            except RuntimeError:
                self._tangents[name] = []
        return self._tangents[name]

    def tangent_at(self, c, uv_set=None):
        t = self.tangents(uv_set)
        if not t or c * 4 + 3 >= len(t):
            return None
        return t[c * 4], t[c * 4 + 1], t[c * 4 + 2], t[c * 4 + 3]

    def tangent_ids(self, uv_set=None):
        name = uv_set or self.uv_set()
        if name not in self._tid:
            t = self.tangents(name)
            ids = [-1] * self.num_corners
            seen = {}
            if t:
                for c in range(self.num_corners):
                    key = (self.connects[c], round(t[c * 4], 5), round(t[c * 4 + 1], 5),
                           round(t[c * 4 + 2], 5), round(t[c * 4 + 3], 5))
                    i = seen.get(key)
                    if i is None:
                        i = seen[key] = len(seen)
                    ids[c] = i
            self._tid[name] = ids
        return self._tid[name]

    def colors(self, color_set=None):
        key = color_set or ""
        if key not in self._colors:
            self._colors[key] = _fn_api("mesh.colors", id=self.shape, set=color_set or "")
        return self._colors[key]


_FN_MESH_CACHE = {}


def _fn_mesh_data(shape):
    v = _fn_az.scene_version()
    e = _FN_MESH_CACHE.get(shape)
    if e is not None and e[0] == v:
        return e[1]
    m = _FnMeshData(_fn_az.mesh_arrays(shape))
    _FN_MESH_CACHE[shape] = (v, m)
    if len(_FN_MESH_CACHE) > 16:
        for k in list(_FN_MESH_CACHE):
            if k != shape:
                del _FN_MESH_CACHE[k]
    return m


_FN_MESH_STATE = {}
_FN_BLIND_TYPES = {}


def _fn_mesh_facts(fn):
    key = ("node", fn._id())
    st = _FN_MESH_STATE.get(key)
    if st is None:
        st = {"color": {}, "uv": {}, "blind_text": {}, "blind_binary": {}, "smooth": {},
              "locked": set(), "locked_face": set(), "twice": True, "holes": {}, "accel": "",
              "display_colors": None, "pin": {}}
        _FN_MESH_STATE[key] = st
    return st


def _fn_is_array_arg(value):
    return value is not None and not isinstance(value, str) and hasattr(value, "append")


def _fn_p3(p):
    return (float(p[0]), float(p[1]), float(p[2]))


def _fn_p4(c):
    if isinstance(c, (tuple, list)):
        return (float(c[0]), float(c[1]), float(c[2]), float(c[3]) if len(c) > 3 else 1.0)
    return (float(c.r), float(c.g), float(c.b), float(c.a))


def _fn_fill_list(dst, values):
    if dst is None:
        return
    values = list(values)
    if isinstance(dst, list):
        list.clear(dst)
        list.extend(dst, values)
        return
    if hasattr(dst, "clear") and hasattr(dst, "append"):
        dst.clear()
        for v in values:
            dst.append(v)
        return
    if hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(v, i)


def _fn_fill_indices(dst, values):
    if dst is None:
        return
    if isinstance(dst, list):
        list.clear(dst)
        list.extend(dst, [int(v) for v in values])
        return
    if hasattr(dst, "clear") and hasattr(dst, "append"):
        dst.clear()
        for v in values:
            dst.append(int(v))
        return
    if hasattr(dst, "v") and isinstance(getattr(dst, "v"), list):
        _fn_out(dst, *[int(v) for v in values])
        return
    if hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(int(v), i)


def _fn_fill_points(dst, values):
    if dst is None:
        return
    if isinstance(dst, list):
        list.clear(dst)
        list.extend(dst, [MPoint(v) if not isinstance(v, MPoint) else v for v in values])
        return
    if hasattr(dst, "clear") and hasattr(dst, "append"):
        dst.clear()
        for v in values:
            dst.append(MPoint(v) if not isinstance(v, MPoint) else v)
        return
    if hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(MPoint(v), i)


def _fn_fill_vectors(dst, values):
    if dst is None:
        return
    if isinstance(dst, list):
        list.clear(dst)
        list.extend(dst, [MVector(v) if not isinstance(v, MVector) else v for v in values])
        return
    if hasattr(dst, "clear") and hasattr(dst, "append"):
        dst.clear()
        for v in values:
            dst.append(MVector(v) if not isinstance(v, MVector) else v)
        return
    if hasattr(dst, "setLength"):
        dst.setLength(len(values))
        for i, v in enumerate(values):
            dst.set(MVector(v), i)


def _fn_copy_arg(dst, value):
    if dst is None or value is None:
        return
    if isinstance(dst, list):
        dst[:] = [value]
        return
    copied = False
    for name in ("x", "y", "z", "w", "r", "g", "b", "a", "u", "v"):
        if hasattr(dst, name) and hasattr(value, name):
            try:
                setattr(dst, name, getattr(value, name))
                copied = True
            except (AttributeError, TypeError):
                pass
    if not copied and hasattr(dst, "set"):
        try:
            dst.set(value, 0)
        except (TypeError, AttributeError):
            pass


def _fn_corner_face(m, corner):
    for f in range(m.num_faces):
        a, b = m.face(f)
        if a <= corner < b:
            return f, corner - a
    return -1, -1


def _fn_corner_colors(fn, color_set=""):
    raw = fn._m().colors(color_set or "")["values"]
    return [tuple(raw[i:i + 4]) for i in range(0, len(raw), 4)]


def _fn_color_set_name(fn, color_set=""):
    name = color_set or fn.getCurrentColorSetName()
    return name if name and name in fn.getColorSetNames() else ""


def _fn_make_color_set(fn, color_set=""):
    name = color_set or "colorSet1"
    if name not in fn.getColorSetNames():
        _fn_cmds.polyColorSet(fn._nm(), create=True, colorSet=name)
    if name not in fn.getColorSetNames():
        names = fn.getColorSetNames()
        if names:
            name = names[-1]
    _fn_cmds.polyColorSet(fn._nm(), currentColorSet=True, colorSet=name)
    return name


def _fn_write_corner_colors(fn, assignments, color_set=""):
    if not assignments:
        return
    name = _fn_color_set_name(fn, color_set)
    if not name:
        name = _fn_make_color_set(fn, color_set)
    elif name != fn.getCurrentColorSetName():
        _fn_cmds.polyColorSet(fn._nm(), currentColorSet=True, colorSet=name)
    m = fn._m()
    nm = fn._nm()
    for corner, value in assignments:
        f, _ = _fn_corner_face(m, int(corner))
        if f < 0:
            continue
        v = m.connects[corner]
        _fn_cmds.polyColorPerVertex("%s.vtxFace[%d][%d]" % (nm, f, v), rgb=value[:3], a=value[3])
    _FN_MESH_CACHE.pop(m.shape, None)


def _fn_corner_uv_ids(fn, uv_set=""):
    other = fn._other_set(uv_set)
    if other is not None:
        return list(other[0]), list(other[1])
    m = fn._m()
    return list(m.corner_maps), list(m.map_uvs)


def _fn_assign_corner_uv(fn, assignments, uv_set=""):
    if not assignments:
        return
    ids, uvs = _fn_corner_uv_ids(fn, uv_set)
    for corner, uv_id in assignments:
        if 0 <= corner < len(ids):
            ids[corner] = int(uv_id)
    us = [uvs[i * 2] for i in ids]
    vs = [uvs[i * 2 + 1] for i in ids]
    _fn_cmds.setMeshUVs(fn._nm(), u=us, v=vs)
    _FN_MESH_CACHE.pop(fn._id(), None)


def _fn_component_paths(fn, prefix, ids):
    return ["%s.%s[%d]" % (fn._nm(), prefix, int(i)) for i in ids]


def _fn_modifier_queue(modifier, do, undo=None):
    if modifier is not None and hasattr(modifier, "_queue"):
        modifier._queue(do, undo or (lambda: None))
    else:
        do()


def _fn_blind_prefix(comp_type):
    return "vtx" if comp_type == MFn.kMeshVertComponent else ("e" if comp_type == MFn.kMeshEdgeComponent else "f")


def _fn_blind_assoc(comp_type):
    return "vertex" if comp_type == MFn.kMeshVertComponent else ("edge" if comp_type == MFn.kMeshEdgeComponent else "face")


def _fn_blind_value(fn, comp_id, comp_type, data_id, attr):
    typ = _FN_BLIND_TYPES.get(int(data_id)) or {}
    if attr not in typ.get("long", []) + typ.get("short", []):
        return None
    long_name = attr if attr in typ.get("long", []) else typ["long"][typ["short"].index(attr)]
    st = _fn_mesh_facts(fn)
    key = (int(comp_id), int(comp_type), int(data_id), long_name)
    if key in st["blind_text"]:
        return st["blind_text"][key]
    if key in st["blind_binary"]:
        return st["blind_binary"][key]
    path = _fn_component_paths(fn, _fn_blind_prefix(comp_type), [comp_id])[0]
    try:
        got = _fn_cmds.polyQueryBlindData(path, typeId=int(data_id), longDataName=long_name, associationType=_fn_blind_assoc(comp_type))
    except RuntimeError:
        return None
    if isinstance(got, list):
        for v in got:
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                idx = typ.get("long", []).index(long_name) if long_name in typ.get("long", []) else 0
                fmt = (typ.get("formats") or ["double"] * (idx + 1))[idx]
                if fmt in ("boolean", "bool"):
                    return bool(v)
                if fmt in ("int", "long"):
                    return int(v)
                return float(v)
    return None


def _fn_blind_component_count(fn, comp_type):
    m = fn._m()
    return m.num_vertices if comp_type == MFn.kMeshVertComponent else (m.num_edges if comp_type == MFn.kMeshEdgeComponent else m.num_faces)


def _fn_blind_scan(fn, comp_type, data_id, attr):
    typ = _FN_BLIND_TYPES.get(int(data_id)) or {}
    long_name = attr if attr in typ.get("long", []) else (typ["long"][typ["short"].index(attr)] if attr in typ.get("short", []) else attr)
    out = {}
    if not long_name:
        return out
    st = _fn_mesh_facts(fn)
    for comp in range(_fn_blind_component_count(fn, comp_type)):
        key = (comp, int(comp_type), int(data_id), long_name)
        if key in st["blind_text"]:
            out[comp] = st["blind_text"][key]
        elif key in st["blind_binary"]:
            out[comp] = st["blind_binary"][key]
    if out:
        return out
    prefix = _fn_blind_prefix(comp_type)
    for comp in range(_fn_blind_component_count(fn, comp_type)):
        path = _fn_component_paths(fn, prefix, [comp])[0]
        try:
            got = _fn_cmds.polyQueryBlindData(path, typeId=int(data_id), longDataName=long_name, associationType=_fn_blind_assoc(comp_type))
        except RuntimeError:
            continue
        if isinstance(got, list):
            for v in got:
                if isinstance(v, (int, float)) and not isinstance(v, bool):
                    out[comp] = v
                    break
    return out


def _fn_blind_clear(fn, comp_id, comp_type, data_id, attr=None):
    typ = _FN_BLIND_TYPES.get(int(data_id)) or {}
    names = [attr] if attr else list(typ.get("long", []))
    st = _fn_mesh_facts(fn)
    for name in names:
        long_name = name if name in typ.get("long", []) else (typ["long"][typ["short"].index(name)] if name in typ.get("short", []) else name)
        key = (int(comp_id), int(comp_type), int(data_id), long_name)
        st["blind_text"].pop(key, None)
        st["blind_binary"].pop(key, None)
        path = _fn_component_paths(fn, _fn_blind_prefix(comp_type), [comp_id])[0]
        try:
            _fn_cmds.polyBlindData(path, typeId=int(data_id), longDataName=long_name, associationType=_fn_blind_assoc(comp_type), reset=True)
        except RuntimeError:
            pass
    _FN_MESH_CACHE.pop(fn._id(), None)


def _fn_blind_set(fn, comp_id, comp_type, data_id, attr, value):
    typ = _FN_BLIND_TYPES.get(int(data_id))
    if typ is None:
        _fn_fail("(kInvalidParameter): The blind data type %d is not known" % (int(data_id),))
    long_name = attr if attr in typ.get("long", []) else (typ["long"][typ["short"].index(attr)] if attr in typ.get("short", []) else attr)
    if long_name not in typ.get("long", []):
        _fn_fail("(kInvalidParameter): The blind data type has no attribute %s" % (attr,))
    idx = typ["long"].index(long_name)
    fmt = typ["formats"][idx] if idx < len(typ.get("formats", [])) else "double"
    st = _fn_mesh_facts(fn)
    key = (int(comp_id), int(comp_type), int(data_id), long_name)
    if fmt in ("string", "binary"):
        (st["blind_text"] if fmt == "string" else st["blind_binary"])[key] = value
        return
    path = _fn_component_paths(fn, _fn_blind_prefix(comp_type), [comp_id])[0]
    kw = {"typeId": int(data_id), "longDataName": long_name, "associationType": _fn_blind_assoc(comp_type)}
    if fmt in ("int", "long"):
        kw["intData"] = int(value)
    elif fmt in ("boolean", "bool"):
        kw["booleanData"] = bool(value)
    else:
        kw["doubleData"] = float(value)
    _fn_cmds.polyBlindData(path, **kw)
    _FN_MESH_CACHE.pop(fn._id(), None)


class MFnMesh(MFnDagNode):
    """A polygon mesh: its points, topology, normals, colours, UV sets, blind data and the editing calls."""

    kIntersectTolerance = 1e-6
    kPointTolerance = 1e-10
    kAlphaColor = 1
    kRGBColor = 3
    kRGBAColor = 4
    kAlpha = 1
    kRGB = 3
    kRGBA = 4
    kOnEdge = 0
    kInternalPoint = 1
    kInvalid = 2
    kUnion = 1
    kDifference = 2
    kIntersection = 3

    def __init__(self, obj=None):
        self._uv_pending = None
        MFnDagNode.__init__(self, obj)

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fn_fail()
            if not path.hasFn(MFn.kMesh):
                _fn_fail()
            self._path = path
            self._obj = path.node()
            return None
        if isinstance(obj, MObject) and obj._kind == "data" and obj._fn == MFn.kMeshData:
            self._obj = MObject(obj)
            self._path = None
            return None
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kMesh):
            _fn_fail()
        self._obj = MObject(obj)
        self._path = None
        return None

    def _m(self):
        return _fn_mesh_data(self._id())

    def _flush_for_edit(self):
        _FN_MESH_CACHE.pop(self._id(), None)

    @staticmethod
    def autoUniformGridParams():
        return MMeshIsectAccelParams()

    @staticmethod
    def uniformGridParams(xDivs=0, yDivs=0, zDivs=0):
        return MMeshIsectAccelParams()

    @staticmethod
    def globalIntersectionTolerance():
        return 1e-6

    def create(self, vertices, polygonCounts, polygonConnects, uValues=None, vValues=None, parent=None):
        pts = [[p[0], p[1], p[2]] for p in vertices]
        faces = []
        at = 0
        for c in polygonCounts:
            faces.append([int(i) for i in polygonConnects[at:at + c]])
            at += c
        if at != len(polygonConnects):
            _fn_fail("polygonCounts and polygonConnects don't agree")
        kw = {"points": pts, "faces": faces}
        if uValues is not None and vValues is not None and len(uValues) == at and len(vValues) == at:
            kw["uvs"] = [[uValues[i], vValues[i]] for i in range(at)]
        made = _fn_cmds.createMesh(**kw)
        made = made[0] if isinstance(made, list) else made
        nid = _fn_api("node.find", name=made)
        info = _fn_info(nid)
        transform = info["parent"] if "shape" in info["chain"] else nid
        shape = _fn_shape_below(transform, "mesh")
        if uValues is not None and vValues is not None and "uvs" not in kw:
            self._uv_pending = (list(uValues), list(vValues))
        self._obj = _fn_node(shape)
        self._path = None
        if parent is not None and not parent.isNull() and parent._kind == "node":
            _fn_cmds.parent(_fn_info(transform)["path"], _fn_info(parent._id)["path"])
            return _fn_node(shape)
        return _fn_node(transform)

    # Counts and points

    def numVertices(self, status=None):
        _fn_ok(status)
        return self._m().num_vertices

    def numEdges(self, status=None):
        _fn_ok(status)
        return self._m().num_edges

    def numPolygons(self, status=None):
        _fn_ok(status)
        return self._m().num_faces

    def numFaceVertices(self, status=None):
        _fn_ok(status)
        return self._m().num_corners

    def numNormals(self, status=None):
        _fn_ok(status)
        return len(self._m().normal_ids()[1])

    def numUVs(self, uvSet="", status=None):
        _fn_ok(status)
        other = self._other_set(uvSet)
        if other is not None:
            return len(other[1]) // 2
        return self._m().num_uvs

    def numUVSets(self):
        return len(self.getUVSetNames())

    def numColorSets(self, status=None):
        _fn_ok(status)
        return len(self.getColorSetNames())

    def numColors(self, colorSet="", status=None):
        _fn_ok(status)
        return len(self._m().colors(colorSet or "")["values"]) // 4

    def getPoints(self, out=None, space=MSpace.kObject):
        if isinstance(out, int) and not isinstance(out, bool):
            out, space = None, out
        got = MPointArray([self._m().point(v, space) for v in range(self._m().num_vertices)])
        if out is None:
            return got
        _fn_fill_points(out, got)
        return None

    def getFloatPoints(self, out=None, space=MSpace.kObject):
        if isinstance(out, int) and not isinstance(out, bool):
            out, space = None, out
        got = MFloatPointArray([MFloatPoint(p) for p in self._m_points(space)])
        if out is None:
            return got
        _fn_fill_points(out, got)
        return None

    def _m_points(self, space):
        return MPointArray([self._m().point(v, space) for v in range(self._m().num_vertices)])

    def setPoints(self, points, space=MSpace.kObject):
        m = self._m()
        if len(points) != m.num_vertices:
            _fn_fail("Mesh has %d vertices, got %d points" % (m.num_vertices, len(points)))
        flat = [0.0] * (3 * len(points))
        k = 0
        if space == MSpace.kWorld:
            a = m.world().inverse()._m
            for p in points:
                x, y, z = p[0], p[1], p[2]
                w = p[3] if len(p) > 3 else 1.0
                qw = x * a[3] + y * a[7] + z * a[11] + w * a[15]
                flat[k] = (x * a[0] + y * a[4] + z * a[8] + w * a[12]) / qw
                flat[k + 1] = (x * a[1] + y * a[5] + z * a[9] + w * a[13]) / qw
                flat[k + 2] = (x * a[2] + y * a[6] + z * a[10] + w * a[14]) / qw
                k += 3
        else:
            for p in points:
                flat[k], flat[k + 1], flat[k + 2] = float(p[0]), float(p[1]), float(p[2])
                k += 3
        self._write_points(flat)
        return self

    def _write_points(self, flat):
        pts = [[flat[i], flat[i + 1], flat[i + 2]] for i in range(0, len(flat), 3)]
        _fn_cmds.setMeshPoints(self._nm(), points=pts)
        _FN_MESH_CACHE.pop(self._id(), None)

    def getPoint(self, index, space=MSpace.kObject, out=None):
        p = self._m().point(int(index), space)
        if out is None:
            return p
        _copy(out, p)
        return None

    def setPoint(self, index, point, space=MSpace.kObject):
        m = self._m()
        i = int(index)
        if not 0 <= i < m.num_vertices:
            _fn_fail("Vertex index out of range")
        q = m.to_object(point, space)
        flat = list(m.points)
        flat[i * 3:i * 3 + 3] = [q.x, q.y, q.z]
        self._write_points(flat)
        return self

    def updateSurface(self):
        return self

    def syncObject(self):
        return self

    # Topology

    def getVertices(self, counts=None, connects=None):
        m = self._m()
        if counts is None:
            return (MIntArray(m.counts), MIntArray(m.connects))
        _fn_fill_indices(counts, m.counts)
        _fn_fill_indices(connects, m.connects)
        return None

    def getPolygonVertices(self, polygonId, out=None):
        got = MIntArray(self._m().face_vertices(int(polygonId)))
        if out is None:
            return got
        _fn_fill_indices(out, got)
        return None

    def getEdgeVertices(self, edgeId, out=None):
        got = self._m().edge_ends(int(edgeId))
        if out is None:
            return got
        if hasattr(out, "v"):
            _fn_out(out, *got)
        else:
            _fn_fill_indices(out, got)
        return None

    def polygonVertexCount(self, polygonId, status=None):
        _fn_ok(status)
        m = self._m()
        m.face(int(polygonId))
        return m.counts[int(polygonId)]

    def getTriangles(self, counts=None, vertices=None):
        m = self._m()
        c, v = MIntArray(), MIntArray()
        for f in range(m.num_faces):
            vs = m.face_vertices(f)
            list.append(c, len(vs) - 2)
            for t in range(1, len(vs) - 1):
                list.extend(v, (vs[0], vs[t], vs[t + 1]))
        if counts is None:
            return (c, v)
        _fn_fill_indices(counts, c)
        _fn_fill_indices(vertices, v)
        return None

    def getTriangleOffsets(self, counts=None, offsets=None):
        m = self._m()
        c, o = [], []
        at = 0
        for f in range(m.num_faces):
            n = max(0, len(m.face_vertices(f)) - 2)
            c.append(n)
            o.append(at)
            at += n
        if counts is None:
            return (MIntArray(c), MIntArray(o))
        _fn_fill_indices(counts, c)
        _fn_fill_indices(offsets, o)
        return None

    def getPolygonTriangleVertices(self, polygonId, triangleId, out=None):
        vs = self._m().face_vertices(int(polygonId))
        t = int(triangleId)
        if not 0 <= t < len(vs) - 2:
            _fn_fail("Triangle index out of range")
        got = (vs[0], vs[t + 1], vs[t + 2])
        if out is None:
            return got
        _fn_fill_indices(out, got)
        return None

    def isPolygonConvex(self, polygonId, status=None):
        _fn_ok(status)
        m = self._m()
        n = m.face_normal(int(polygonId))
        vs = [m.point(v) for v in m.face_vertices(int(polygonId))]
        for i in range(len(vs)):
            a, b, c = vs[i], vs[(i + 1) % len(vs)], vs[(i + 2) % len(vs)]
            eb = MVector(b.x - a.x, b.y - a.y, b.z - a.z)
            ec = MVector(c.x - b.x, c.y - b.y, c.z - b.z)
            if (eb ^ ec) * n < -1e-9:
                return False
        return True

    def onBoundary(self, polygonId, status=None):
        _fn_ok(status)
        m = self._m()
        ef = m.edge_faces()
        return any(len(ef[e]) == 1 for e in m.face_edges(int(polygonId)))

    # Normals

    def getNormals(self, out=None, space=MSpace.kObject):
        if isinstance(out, int) and not isinstance(out, bool):
            out, space = None, out
        m = self._m()
        got = MFloatVectorArray([MFloatVector(m.dir_out(*n, space)) for n in m.normal_ids()[1]])
        if out is None:
            return got
        _fn_fill_vectors(out, got)
        return None

    def setNormals(self, normals, space=MSpace.kObject):
        m = self._m()
        st = _fn_mesh_facts(self)
        for c, n in enumerate(normals):
            f, _ = _fn_corner_face(m, c)
            if f >= 0:
                v = m.connects[c]
                st["locked_face"].add((f, v))
                _fn_cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), f, v), xyz=list(_fn_p3(n)), freezeNormal=True)
        _FN_MESH_CACHE.pop(self._id(), None)
        return self

    def getNormalIds(self, counts=None, ids=None):
        m = self._m()
        a = MIntArray(m.counts)
        b = MIntArray(m.normal_ids()[0])
        if counts is None:
            return (a, b)
        _fn_fill_indices(counts, a)
        _fn_fill_indices(ids, b)
        return None

    def getFaceNormalIds(self, faceId, out=None):
        m = self._m()
        a, b = m.face(int(faceId))
        got = MIntArray(m.normal_ids()[0][a:b])
        if out is None:
            return got
        _fn_fill_indices(out, got)
        return None

    def getVertexNormal(self, vertexId, angleWeighted=False, space=MSpace.kObject, out=None):
        got = MVector(self._m().vertex_normal(int(vertexId), space))
        if out is None:
            return got
        _copy(out, got)
        return None

    def getVertexNormals(self, angleWeighted=False, space=MSpace.kObject, out=None):
        if _fn_is_array_arg(angleWeighted):
            out, angleWeighted = angleWeighted, False
        elif isinstance(angleWeighted, int) and not isinstance(angleWeighted, bool) and angleWeighted not in (0, 1):
            space, angleWeighted = angleWeighted, False
        m = self._m()
        got = MFloatVectorArray([m.vertex_normal(v, space) for v in range(m.num_vertices)])
        if out is None:
            return got
        _fn_fill_vectors(out, got)
        return None

    def getFaceVertexNormal(self, faceId, vertexId, space=MSpace.kObject, out=None):
        m = self._m()
        got = MVector(m.corner_normal(m.corner(int(faceId), int(vertexId)), space))
        if out is None:
            return got
        _copy(out, got)
        return None

    def getFaceVertexNormals(self, faceId, space=MSpace.kObject, out=None):
        if _fn_is_array_arg(space):
            out, space = space, MSpace.kObject
        m = self._m()
        a, b = m.face(int(faceId))
        got = MFloatVectorArray([m.corner_normal(c, space) for c in range(a, b)])
        if out is None:
            return got
        _fn_fill_vectors(out, got)
        return None

    def getPolygonNormal(self, polygonId, out=None, space=MSpace.kObject):
        if isinstance(out, int) and not isinstance(out, bool):
            out, space = None, out
        got = self._m().face_normal(int(polygonId), space)
        if out is None:
            return got
        _copy(out, got)
        return None

    def setVertexNormal(self, normal, vertexIndex, space=MSpace.kObject, modifier=None):
        def do():
            _fn_mesh_facts(self)["locked"].add(int(vertexIndex))
            _fn_cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(vertexIndex)), xyz=list(_fn_p3(normal)), freezeNormal=True)
            _FN_MESH_CACHE.pop(self._id(), None)
        _fn_modifier_queue(modifier, do)
        return self

    def setVertexNormals(self, normalArray, vertexList, space=MSpace.kObject, modifier=None):
        def do():
            for i, v in zip(vertexList, normalArray):
                _fn_mesh_facts(self)["locked"].add(int(i))
                _fn_cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(i)), xyz=list(_fn_p3(v)), freezeNormal=True)
            _FN_MESH_CACHE.pop(self._id(), None)
        _fn_modifier_queue(modifier, do)
        return self

    def setFaceVertexNormal(self, normal, faceIndex, vertexIndex, space=MSpace.kObject, modifier=None):
        def do():
            _fn_mesh_facts(self)["locked_face"].add((int(faceIndex), int(vertexIndex)))
            _fn_cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(faceIndex), int(vertexIndex)), xyz=list(_fn_p3(normal)), freezeNormal=True)
            _FN_MESH_CACHE.pop(self._id(), None)
        _fn_modifier_queue(modifier, do)
        return self

    def setFaceVertexNormals(self, normalArray, faceList, vertexList, space=MSpace.kObject):
        st = _fn_mesh_facts(self)
        for n, f, v in zip(normalArray, faceList, vertexList):
            st["locked_face"].add((int(f), int(v)))
            _fn_cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(f), int(v)), xyz=list(_fn_p3(n)), freezeNormal=True)
        _FN_MESH_CACHE.pop(self._id(), None)
        return self

    def lockVertexNormals(self, vertexList):
        st = _fn_mesh_facts(self)
        for v in vertexList:
            st["locked"].add(int(v))
            _fn_cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(v)), freezeNormal=True)
        return self

    def unlockVertexNormals(self, vertexList):
        st = _fn_mesh_facts(self)
        for v in vertexList:
            st["locked"].discard(int(v))
            _fn_cmds.polyNormalPerVertex("%s.vtx[%d]" % (self._nm(), int(v)), unFreezeNormal=True)
        return self

    def lockFaceVertexNormals(self, faceList, vertexList):
        st = _fn_mesh_facts(self)
        for f, v in zip(faceList, vertexList):
            st["locked_face"].add((int(f), int(v)))
            _fn_cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(f), int(v)), freezeNormal=True)
        return self

    def unlockFaceVertexNormals(self, faceList, vertexList):
        st = _fn_mesh_facts(self)
        for f, v in zip(faceList, vertexList):
            st["locked_face"].discard((int(f), int(v)))
            _fn_cmds.polyNormalPerVertex("%s.vtxFace[%d][%d]" % (self._nm(), int(f), int(v)), unFreezeNormal=True)
        return self

    def isNormalLocked(self, normalId, status=None):
        _fn_ok(status)
        st = _fn_mesh_facts(self)
        m = self._m()
        f, _ = _fn_corner_face(m, int(normalId))
        v = m.connects[int(normalId)] if f >= 0 else -1
        return (f, v) in st["locked_face"] or v in st["locked"]

    # Tangents and binormals

    def getTangentId(self, faceIndex, vertexIndex, status=None):
        _fn_ok(status)
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        return m.tangent_ids()[c]

    def getTangents(self, normals=None, space=MSpace.kObject, uvSet=None, out=None):
        if _fn_is_array_arg(normals):
            out, normals = normals, None
        m = self._m()
        t = m.tangents(uvSet)
        got = []
        for c in range(m.num_corners):
            if c * 4 + 3 > len(t):
                break
            v = MVector(t[c * 4], t[c * 4 + 1], t[c * 4 + 2])
            if space == MSpace.kWorld:
                v = _fn_normal_out(v, m.world())
            got.append(MFloatVector(v))
        if out is not None or normals is not None:
            _fn_fill_vectors(out if out is not None else normals, got)
            return None
        return MFloatVectorArray(got)

    def getFaceVertexTangent(self, faceIndex, vertexIndex, tangent=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        t = m.tangent_at(c, uvSet)
        if t is None:
            return None
        v = m.dir_out(t[0], t[1], t[2], space)
        if tangent is not None:
            _fn_copy_arg(tangent, v)
            return None
        return v

    def getFaceVertexTangents(self, faceIndex, tangents=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        a, b = m.face(int(faceIndex))
        got = []
        for c in range(a, b):
            t = m.tangent_at(c, uvSet)
            v = MVector(0, 0, 0) if t is None else m.dir_out(t[0], t[1], t[2], space)
            got.append(MFloatVector(v))
        if tangents is not None:
            _fn_fill_vectors(tangents, got)
            return None
        return MFloatVectorArray(got)

    def getBinormals(self, normals=None, space=MSpace.kObject, uvSet=None, out=None):
        if _fn_is_array_arg(normals):
            out, normals = normals, None
        m = self._m()
        got = []
        t = m.tangents(uvSet)
        for c in range(m.num_corners):
            if c * 4 + 3 > len(t):
                break
            tangent = MVector(t[c * 4], t[c * 4 + 1], t[c * 4 + 2])
            b = (m.corner_normal(c) ^ tangent) * t[c * 4 + 3]
            if space == MSpace.kWorld:
                b = _fn_normal_out(b, m.world())
            got.append(MFloatVector(b))
        if out is not None or normals is not None:
            _fn_fill_vectors(out if out is not None else normals, got)
            return None
        return MFloatVectorArray(got)

    def getFaceVertexBinormal(self, faceIndex, vertexIndex, normal=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        t = m.tangent_at(c, uvSet)
        if t is None:
            return None
        b = (m.corner_normal(c) ^ MVector(t[0], t[1], t[2])) * t[3]
        if space == MSpace.kWorld:
            b = _fn_normal_out(b, m.world())
        if normal is not None:
            _fn_copy_arg(normal, b)
            return None
        return b

    def getFaceVertexBinormals(self, faceIndex, normals=None, space=MSpace.kObject, uvSet=None):
        m = self._m()
        a, b = m.face(int(faceIndex))
        got = []
        for c in range(a, b):
            t = m.tangent_at(c, uvSet)
            v = MVector(0, 0, 0) if t is None else (m.corner_normal(c) ^ MVector(t[0], t[1], t[2])) * t[3]
            if space == MSpace.kWorld:
                v = _fn_normal_out(v, m.world())
            got.append(MFloatVector(v))
        if normals is not None:
            _fn_fill_vectors(normals, got)
            return None
        return MFloatVectorArray(got)

    def isRightHandedTangent(self, tangentId, uvSetName=None, status=None):
        _fn_ok(status)
        t = self._m().tangents(uvSetName)
        i = int(tangentId)
        return t[i * 4 + 3] >= 0.0 if 0 <= i < len(t) // 4 else False

    # Edges, creases and invisible faces

    def isEdgeSmooth(self, edgeId, status=None):
        _fn_ok(status)
        try:
            state = _fn_api("mesh.edge_state", id=self._id())
        except RuntimeError:
            state = {}
        return int(edgeId) not in state.get("hard", [])

    def setEdgeSmoothing(self, edgeId, smooth=True):
        angle = 180.0 if smooth else 0.0
        _fn_cmds.polySoftEdge("%s.e[%d]" % (self._nm(), int(edgeId)), angle=angle)
        return self

    def setEdgeSmoothings(self, edgeIds, smooths):
        ids = list(edgeIds)
        if isinstance(smooths, int) or isinstance(smooths, bool):
            _fn_cmds.polySoftEdge(_fn_component_paths(self, "e", ids), angle=180.0 if smooths else 0.0)
            return self
        smooth = [i for i, s in zip(ids, smooths) if s]
        hard = [i for i, s in zip(ids, smooths) if not s]
        if smooth:
            _fn_cmds.polySoftEdge(_fn_component_paths(self, "e", smooth), angle=180.0)
        if hard:
            _fn_cmds.polySoftEdge(_fn_component_paths(self, "e", hard), angle=0.0)
        return self

    def cleanupEdgeSmoothing(self):
        try:
            state = _fn_api("mesh.edge_state", id=self._id())
        except RuntimeError:
            state = {}
        hard = set(state.get("hard", []))
        ids = []
        for e in sorted(hard):
            faces = self._m().edge_faces()[e]
            if len(faces) >= 2:
                d = max(-1.0, min(1.0, self._m().face_normal(faces[0]) * self._m().face_normal(faces[1])))
                if abs(_fn_math.acos(d)) < 1e-6:
                    ids.append(e)
        if ids:
            _fn_cmds.polySoftEdge(_fn_component_paths(self, "e", ids), angle=180.0)
        return self

    def getCreaseEdges(self, edgeIds=None, creaseData=None):
        try:
            state = _fn_api("mesh.edge_state", id=self._id())
        except RuntimeError:
            state = {}
        pairs = state.get("crease", [])
        a = MIntArray([int(p[0]) for p in pairs])
        b = MDoubleArray([float(p[1]) for p in pairs])
        if edgeIds is None:
            return (a, b)
        _fn_fill_indices(edgeIds, a)
        _fn_fill_list(creaseData, b)
        return None

    def setCreaseEdges(self, edgeIds, creaseData):
        _fn_cmds.polyCrease(_fn_component_paths(self, "e", edgeIds), value=list(creaseData), operation=0)
        return self

    def getCreaseVertices(self, vertexIds=None, creaseData=None):
        verts = _fn_mesh_facts(self).setdefault("crease_vertices", {})
        a = MIntArray(sorted(verts))
        b = MDoubleArray([verts[v] for v in sorted(verts)])
        if vertexIds is None:
            return (a, b)
        _fn_fill_indices(vertexIds, a)
        _fn_fill_list(creaseData, b)
        return None

    def setCreaseVertices(self, vertexIds, creaseData):
        verts = _fn_mesh_facts(self).setdefault("crease_vertices", {})
        for v, d in zip(vertexIds, creaseData):
            if d:
                verts[int(v)] = float(d)
            else:
                verts.pop(int(v), None)
        try:
            _fn_cmds.polyCrease(_fn_component_paths(self, "vtx", vertexIds), vertexValue=list(creaseData), operation=0)
        except RuntimeError:
            pass
        return self

    def getInvisibleFaces(self, out=None):
        m = self._m()
        got = []
        for f in range(m.num_faces):
            try:
                hidden = _fn_cmds.polyHole("%s.f[%d]" % (self._nm(), f), q=True, assignHole=True)
            except RuntimeError:
                hidden = False
            if hidden:
                got.append(f)
        if out is None:
            return MIntArray(got)
        _fn_fill_indices(out, got)
        return None

    def setInvisibleFaces(self, faceIds, makeVisible=False):
        ids = [int(f) for f in faceIds]
        if ids:
            _fn_cmds.polyHole(_fn_component_paths(self, "f", ids), assignHole=not makeVisible)
        return self

    # Intersections

    @staticmethod
    def globalIntersectionAcceleratorsInfo():
        return ""

    @staticmethod
    def clearGlobalIntersectionAcceleratorInfo():
        return None

    def cachedIntersectionAcceleratorInfo(self, status=None):
        _fn_ok(status)
        return _fn_mesh_facts(self)["accel"]

    def freeCachedIntersectionAccelerator(self):
        _fn_mesh_facts(self)["accel"] = ""
        return self

    def sortIntersectionFaceTriIds(self, faceIds, triIds, status=None):
        _fn_ok(status)
        pairs = sorted(zip(list(faceIds), list(triIds)))
        _fn_fill_indices(faceIds, [p[0] for p in pairs])
        _fn_fill_indices(triIds, [p[1] for p in pairs])
        return self

    def _ray(self, source, direction, space):
        m = self._m()
        o, d = MPoint(source), MVector(direction[0], direction[1], direction[2])
        if space == MSpace.kWorld:
            inv = m.world().inverse()
            o = o * inv
            d = d * inv
        return m, o, d

    def _hits(self, source, direction, space, maxParam, both, faceIds):
        m, o, d = self._ray(source, direction, space)
        hits = _fn_api("mesh.hits", id=m.shape, origin=[o.x, o.y, o.z], dir=[d.x, d.y, d.z], max=float(maxParam), both=bool(both))
        if faceIds is not None:
            keep = set(int(x) for x in faceIds)
            hits = [h for h in hits if int(h[1]) in keep]
        return m, o, d, hits

    def _hit_point(self, m, o, d, h, space):
        p = MPoint(o.x + d.x * h[0], o.y + d.y * h[0], o.z + d.z * h[0])
        return MFloatPoint(p * m.world() if space == MSpace.kWorld else p)

    def closestIntersection(self, *args, **kwargs):
        # 1.0 order: source, direction, faceIds, triIds, idsSorted, space, maxParam, both, accel,
        # hitPoint, hitParam, hitFace, hitTriangle, bary1, bary2, tolerance.
        if len(args) >= 9 and isinstance(args[5], int) and not isinstance(args[5], bool):
            hitPoint, hitParam, hitFace, hitTriangle, bary1, bary2 = args[9:15]
            tolerance = args[15] if len(args) > 15 else kwargs.get("tolerance", 1e-6)
            m, o, d, hits = self._hits(args[0], args[1], args[5], args[6], args[7], args[2])
            if not hits:
                return False
            h = hits[0]
            _copy(hitPoint, self._hit_point(m, o, d, h, args[5]))
            _fn_out(hitParam, h[0])
            _fn_out(hitFace, int(h[1]))
            _fn_out(hitTriangle, int(h[2]))
            _fn_out(bary1, h[3])
            _fn_out(bary2, h[4])
            return True
        raySource, rayDirection, space, maxParam, testBothDirections = args[:5]
        faceIds = args[5] if len(args) > 5 else kwargs.get("faceIds")
        triIds = args[6] if len(args) > 6 else kwargs.get("triIds")
        idsSorted = args[7] if len(args) > 7 else kwargs.get("idsSorted", False)
        accelParams = args[8] if len(args) > 8 else kwargs.get("accelParams")
        tolerance = args[9] if len(args) > 9 else kwargs.get("tolerance", 1e-6)
        m, o, d, hits = self._hits(raySource, rayDirection, space, maxParam, testBothDirections, faceIds)
        if not hits:
            return (MFloatPoint(), 0.0, -1, -1, 0.0, 0.0)
        h = hits[0]
        return (self._hit_point(m, o, d, h, space), h[0], int(h[1]), int(h[2]), h[3], h[4])

    anyIntersection = closestIntersection

    def allIntersections(self, raySource, rayDirection, space, maxParam, testBothDirections,
                         faceIds=None, triIds=None, idsSorted=False, accelParams=None, sortHits=False,
                         tolerance=1e-6, **kw):
        m, o, d, hits = self._hits(raySource, rayDirection, space, maxParam, testBothDirections, faceIds)
        return (MFloatPointArray([self._hit_point(m, o, d, h, space) for h in hits]),
                MFloatArray([h[0] for h in hits]), MIntArray([int(h[1]) for h in hits]),
                MIntArray([int(h[2]) for h in hits]), MFloatArray([h[3] for h in hits]),
                MFloatArray([h[4] for h in hits]))

    def intersect(self, raySource, rayDirection, points, tolerance=1e-10, space=MSpace.kObject, polygonIds=None):
        hp, params, faces, tris, b1, b2 = self.allIntersections(raySource, rayDirection, space, 1e30, False, None, None, False, None, True, tolerance)
        _fn_fill_points(points, list(hp))
        if polygonIds is not None:
            _fn_fill_indices(polygonIds, list(faces))
        return len(hp) > 0

    def _closest(self, point, space):
        m = self._m()
        q = m.to_object(point, space)
        r = _fn_api("mesh.closest", id=m.shape, point=[q.x, q.y, q.z])
        if r is None:
            _fn_fail(status="kFailure", message="(kFailure): Mesh has no faces")
        return m, MPoint(r[0], r[1], r[2]), r[3]

    def getClosestPoint(self, point, out=None, space=MSpace.kObject, polygon_out=None):
        if isinstance(out, int) and not isinstance(out, bool):
            out, polygon_out, space = None, None, out
        m, p, f = self._closest(point, space)
        got = p * m.world() if space == MSpace.kWorld else p
        if polygon_out is not None:
            _fn_out(polygon_out, f)
        if out is None:
            return (got, f)
        _copy(out, got)
        return (None, f)

    def getClosestNormal(self, point, space=MSpace.kObject, accelParams=None, out=None):
        m, _, f = self._closest(point, space)
        got = m.face_normal(f, space)
        if out is None:
            return (got, f)
        _copy(out, got)
        return (None, f)

    def getClosestPointAndNormal(self, point, space=MSpace.kObject, accelParams=None, cp=None, cn=None):
        m, p, f = self._closest(point, space)
        got = p * m.world() if space == MSpace.kWorld else p
        n = m.face_normal(f, space)
        if cp is None and cn is None:
            return (got, n, f)
        _copy(cp, got)
        _copy(cn, n)
        return (None, None, f)

    # Building and changing the mesh

    def createInPlace(self, numVertices, numPolygons, vertexArray, polygonCounts, polygonConnects):
        m = self._m()
        if len(vertexArray) != numVertices or len(polygonCounts) != numPolygons:
            return False
        if list(polygonCounts) != list(m.counts) or list(polygonConnects) != list(m.connects):
            return False
        self.setPoints(MPointArray(vertexArray))
        return True

    def copyInPlace(self, source):
        if not isinstance(source, MFnMesh):
            source = MFnMesh(source)
        mine, other = self._m(), source._m()
        if mine.num_vertices != other.num_vertices or list(mine.counts) != list(other.counts) or list(mine.connects) != list(other.connects):
            return False
        self.setPoints(MPointArray([other.point(i) for i in range(other.num_vertices)]))
        return True

    def copy(self, source, parentOrOwner=None):
        if isinstance(source, MFnMesh):
            name = source._nm()
        elif isinstance(source, MObject):
            name = _fn_info(_fn_node_id(source))["path"]
        else:
            name = str(source)
        made = _fn_cmds.duplicate(name, rr=True)
        made = made[0] if isinstance(made, list) else made
        nid = _fn_api("node.find", name=made)
        info = _fn_info(nid)
        shape = nid if "shape" in info["chain"] else _fn_shape_below(nid, "mesh")
        return _fn_node(shape)

    def addPolygon(self, vertexArray, mergeVertices=True, pointTolerance=None, parentOrOwner=None, loopCounts=None, faceIndex=None):
        if isinstance(mergeVertices, int) and not isinstance(mergeVertices, bool):
            faceIndex, mergeVertices = mergeVertices, True
        if pointTolerance is None:
            pointTolerance = self.kPointTolerance
        before = self.numPolygons()
        pts = [list(_fn_p3(p)) for p in vertexArray]
        if not pts:
            _fn_fail(status="kFailure", message="(kFailure): A polygon needs points")
        self._flush_for_edit()
        _fn_cmds.polyAppend(self._nm(), p=pts)
        f = before
        if mergeVertices:
            m = self._m()
            a, b = m.face(f)
            ids = sorted(set(m.connects[a:b]))
            if ids:
                try:
                    _fn_cmds.polyMergeVertex(_fn_component_paths(self, "vtx", ids), distance=float(pointTolerance))
                except RuntimeError:
                    pass
        if faceIndex is not None:
            _fn_out(faceIndex, f)
        return self.object()

    def addHoles(self, faceIndex, vertexArray, loopCounts, mergeVertices=True, pointTolerance=None):
        m = self._m()
        m.face(int(faceIndex))
        loops = [int(c) for c in loopCounts]
        if sum(loops) != len(vertexArray):
            return False
        holes = _fn_mesh_facts(self)["holes"].setdefault(int(faceIndex), [])
        at = 0
        for count in loops:
            holes.append([_fn_p3(p) for p in vertexArray[at:at + count]])
            at += count
        return True

    def getHoles(self, holeInfoArray=None, holeVertexArray=None):
        holes = _fn_mesh_facts(self)["holes"]
        info, verts = [], []
        for f in sorted(holes):
            info.extend([f, len(holes[f])])
            for loop in holes[f]:
                info.append(len(loop))
                verts.extend(loop)
        if holeInfoArray is not None:
            _fn_fill_indices(holeInfoArray, info)
            if holeVertexArray is not None:
                _fn_fill_points(holeVertexArray, verts)
            return len(holes)
        return (MIntArray(info), MPointArray(verts))

    def deleteFace(self, index, modifier=None):
        _fn_modifier_queue(modifier, lambda: _fn_cmds.polyDelFacet("%s.f[%d]" % (self._nm(), int(index))))
        return self

    def deleteEdge(self, index, modifier=None):
        _fn_modifier_queue(modifier, lambda: _fn_cmds.polyDelEdge("%s.e[%d]" % (self._nm(), int(index)), cleanVertices=True))
        return self

    def deleteVertex(self, index, modifier=None):
        _fn_modifier_queue(modifier, lambda: _fn_cmds.polyDelVertex("%s.vtx[%d]" % (self._nm(), int(index))))
        return self

    def collapseFaces(self, faceList):
        if faceList:
            _fn_cmds.polyCollapseFacet(_fn_component_paths(self, "f", faceList))
        return self

    def collapseEdges(self, edgeList):
        if edgeList:
            _fn_cmds.polyCollapseEdge(_fn_component_paths(self, "e", edgeList))
        return self

    def subdivideFaces(self, faceList, divisionCount=1):
        if faceList:
            _fn_cmds.polySubdivideFacet(_fn_component_paths(self, "f", faceList), divisions=int(divisionCount))
        return self

    def subdivideEdges(self, edgeList, divisionCount=1):
        if edgeList:
            _fn_cmds.polySubdivideEdge(_fn_component_paths(self, "e", edgeList), divisions=int(divisionCount))
        return self

    def extrudeFaces(self, faceList, extrusionCount=1, translation=None, extrudeTogether=False, thickness=0.0, offset=0.0):
        kw = {"divisions": int(extrusionCount), "keepFacesTogether": bool(extrudeTogether), "thickness": float(thickness), "offset": float(offset)}
        if translation is not None:
            kw["translate"] = list(_fn_p3(translation))
        _fn_cmds.polyExtrudeFacet(_fn_component_paths(self, "f", faceList), **kw)
        return self

    def extrudeEdges(self, edgeList, extrusionCount=1, translation=None, extrudeTogether=False, thickness=0.0, offset=0.0):
        kw = {"divisions": int(extrusionCount), "keepFacesTogether": bool(extrudeTogether), "thickness": float(thickness), "offset": float(offset)}
        if translation is not None:
            kw["translate"] = list(_fn_p3(translation))
        _fn_cmds.polyExtrudeEdge(_fn_component_paths(self, "e", edgeList), **kw)
        return self

    def duplicateFaces(self, faceList, translation=None):
        kw = {"dup": True}
        if translation is not None:
            kw["translate"] = list(_fn_p3(translation))
        _fn_cmds.polyChipOff(_fn_component_paths(self, "f", faceList), **kw)
        return self

    def extractFaces(self, faceList, translation=None):
        faces = sorted({int(f) for f in faceList}, reverse=True)
        kw = {"dup": True}
        if translation is not None:
            kw["translate"] = list(_fn_p3(translation))
        _fn_cmds.polyChipOff(_fn_component_paths(self, "f", faces), **kw)
        for f in faces:
            _fn_cmds.polyDelFacet("%s.f[%d]" % (self._nm(), f))
        return self

    def split(self, placements, edgeList, edgeFactors, internalPoints):
        for i, (e, factor) in enumerate(zip(edgeList, edgeFactors)):
            if not 0.0 <= float(factor) <= 1.0:
                _fn_fill_indices(placements, [self.kInvalid])
                placements[i] = self.kInvalid
                continue
            try:
                _fn_cmds.polySplit("%s.e[%d]" % (self._nm(), int(e)), ep=[int(e), float(factor)])
                placements[i] = self.kOnEdge
            except RuntimeError:
                placements[i] = self.kInvalid
        return self

    def _boolean(self, op, meshes, legacy):
        names = [m._nm() if isinstance(m, MFnMesh) else _fn_info(_fn_node_id(m))["path"] for m in meshes]
        if not names:
            return False
        try:
            made = _fn_cmds.polyCBoolOp(*names, operation=int(op), useCarveBooleans=bool(legacy))
        except RuntimeError:
            return False
        made = made[0] if isinstance(made, list) else made
        nid = _fn_api("node.find", name=made)
        info = _fn_info(nid)
        shape = nid if "shape" in info["chain"] else _fn_shape_below(nid, "mesh")
        result = MFnMesh(_fn_node(shape))
        if result.numVertices() == self.numVertices() and list(result._m().counts) == list(self._m().counts):
            self.copyInPlace(result)
        return self

    def booleanOp(self, op, mesh1, mesh2):
        return self._boolean(op, [mesh1, mesh2], False)

    def booleanOps(self, op, meshes, useLegacy=False):
        return self._boolean(op, meshes, bool(useLegacy))

    def generateSmoothMesh(self, parentOrOwner=None, options=None):
        opts = options if isinstance(options, MMeshSmoothOptions) else MMeshSmoothOptions()
        made = _fn_cmds.polySmooth(self._nm(), divisions=int(opts.divisions), method=int(opts.method),
                                   keepBorder=bool(opts.keepBorder), keepHardEdge=bool(opts.keepHardEdges),
                                   propagateEdgeHardness=bool(opts.propagateEdgeHardness),
                                   keepMapBorders=int(opts.keepMapBorders), smoothUVs=bool(opts.smoothUVs),
                                   subdivisionLevels=int(opts.subdivisionLevels))
        made = made[0] if isinstance(made, list) else made
        nid = _fn_api("node.find", name=made)
        info = _fn_info(nid)
        shape = nid if "shape" in info["chain"] else _fn_shape_below(nid, "mesh")
        return _fn_node(shape)

    def getSmoothMeshDisplayOptions(self, options=None):
        st = _fn_mesh_facts(self)["smooth"]
        out = options if isinstance(options, MMeshSmoothOptions) else MMeshSmoothOptions()
        out._v.update(st)
        return None if options is not None else out

    def setSmoothMeshDisplayOptions(self, options):
        st = _fn_mesh_facts(self)["smooth"]
        st.update(options._v if isinstance(options, MMeshSmoothOptions) else dict(options))
        return self

    def setCheckSamePointTwice(self, check=True):
        _fn_mesh_facts(self)["twice"] = bool(check)

    def getCheckSamePointTwice(self):
        return _fn_mesh_facts(self)["twice"]

    # Raw arrays and component names

    def getRawPoints(self):
        return MFloatArray(self._m().points)

    def getRawDoublePoints(self):
        return MDoubleArray(self._m().points)

    def getRawNormals(self):
        return MFloatArray(self._m().corner_normals)

    @staticmethod
    def polyTriangulate(points, holes=None, outerPointsCount=None, normals=None, triangles=None):
        pts = [_fn_p3(p) for p in points]
        outer = len(pts) if outerPointsCount is None else int(outerPointsCount)
        made = _fn_cmds.polyCreateFacet(p=pts[:outer])
        name = made[0] if isinstance(made, list) else made
        try:
            _fn_cmds.polyTriangulate(name)
            nid = _fn_api("node.find", name=name)
            info = _fn_info(nid)
            shape = nid if "shape" in info["chain"] else _fn_shape_below(nid, "mesh")
            counts, verts = MFnMesh(_fn_node(shape)).getTriangles()
            ids = list(verts)
        finally:
            try:
                _fn_cmds.delete(name)
            except RuntimeError:
                pass
        if triangles is not None:
            _fn_fill_indices(triangles, ids)
            return len(ids)
        return (MIntArray([(outer - 2) if outer >= 3 else 0]), MIntArray(ids))

    @staticmethod
    def componentTypeName(compType):
        return {MFn.kMeshVertComponent: "vertex", MFn.kMeshEdgeComponent: "edge",
                MFn.kMeshPolygonComponent: "face", MFn.kMeshVtxFaceComponent: "vtxFace",
                MFn.kMeshMapComponent: "uv"}.get(compType, "")

    @staticmethod
    def componentTypeFromName(assocName):
        return {"vertex": MFn.kMeshVertComponent, "vtx": MFn.kMeshVertComponent,
                "edge": MFn.kMeshEdgeComponent, "face": MFn.kMeshPolygonComponent,
                "facet": MFn.kMeshPolygonComponent, "vtxFace": MFn.kMeshVtxFaceComponent,
                "uv": MFn.kMeshMapComponent}.get(str(assocName), MFn.kInvalid)

    # Colour sets

    def getColorSetNames(self, arr=None):
        names = list(self._m().colors()["sets"])
        if arr is not None:
            arr[:] = names
            return None
        return names

    def getCurrentColorSetName(self, instance=-1):
        return self._m().colors()["current"] or ""

    def currentColorSetName(self, instance=-1):
        return self.getCurrentColorSetName(instance)

    def setCurrentColorSetName(self, name, modifier=None, currentSelection=None):
        def do():
            _fn_cmds.polyColorSet(self._nm(), currentColorSet=True, colorSet=name)
        _fn_modifier_queue(modifier, do)
        return self

    def createColorSet(self, name=None, modifier=None, instances=None):
        set_name = name or "colorSet1"
        def do():
            _fn_make_color_set(self, set_name)
        _fn_modifier_queue(modifier, do)
        return set_name

    def createColorSetWithName(self, colorSetName, modifier=None, instances=None, representation=None, clamped=None):
        def do():
            _fn_make_color_set(self, colorSetName)
            _fn_mesh_facts(self)["color"].setdefault(colorSetName, {"clamped": True, "rep": int(representation or self.kRGBA)})["clamped"] = True if clamped is None else bool(clamped)
        _fn_modifier_queue(modifier, do)
        return colorSetName

    def deleteColorSet(self, colorSetName, modifier=None, currentSelection=None):
        def do():
            _fn_cmds.polyColorSet(self._nm(), delete=True, colorSet=colorSetName)
            _fn_mesh_facts(self)["color"].pop(colorSetName, None)
        _fn_modifier_queue(modifier, do)
        return self

    def getColorSetFamilyNames(self, familyNames=None):
        if familyNames is not None:
            familyNames[:] = []
            return None
        return []

    def getColorSetsInFamily(self, familyName, setNames=None):
        if setNames is not None:
            setNames[:] = []
            return None
        return []

    def isColorSetPerInstance(self, name, status=None):
        _fn_ok(status)
        return False

    def getAssociatedColorSetInstances(self, setName, instances=None):
        if instances is not None:
            _fn_fill_indices(instances, [0])
            return None
        return MIntArray([0])

    def isColorClamped(self, colorSet, status=None):
        _fn_ok(status)
        return _fn_mesh_facts(self)["color"].get(colorSet, {}).get("clamped", True)

    def setIsColorClamped(self, colorSet, clamped):
        _fn_mesh_facts(self)["color"].setdefault(colorSet, {"clamped": True, "rep": self.kRGBA})["clamped"] = bool(clamped)
        return self

    def getColorRepresentation(self, colorSet, status=None):
        _fn_ok(status)
        return _fn_mesh_facts(self)["color"].get(colorSet, {}).get("rep", self.kRGBA)

    def hasColorChannels(self, colorSet, status=None):
        _fn_ok(status)
        return self.numColors(colorSet) > 0

    def hasAlphaChannels(self, colorSet, status=None):
        _fn_ok(status)
        return self.getColorRepresentation(colorSet) in (self.kAlpha, self.kRGBA)

    def _color_at(self, index, colorSet=""):
        values = _fn_corner_colors(self, colorSet)
        i = int(index)
        if not 0 <= i < len(values):
            _fn_fail("(kInvalidParameter): Colour index out of range")
        return values[i]

    def getColor(self, colorId, out=None, colorSet=None, representation=None):
        value = self._color_at(colorId, colorSet or "")
        if out is None:
            return MColor(*value)
        _copy(out, MColor(*value))
        return None

    def getColorIndex(self, faceIndex=0, vertexIndex=0, out=None, colorSet=None):
        _ = (faceIndex, vertexIndex)
        return 0

    def getFaceVertexColorIndex(self, faceIndex=0, vertexIndex=0, out=None, colorSet=None):
        return self.getColorIndex(faceIndex, vertexIndex, out, colorSet)

    def getColors(self, out=None, colorSet=None):
        got = MColorArray([MColor(*c) for c in _fn_corner_colors(self, colorSet or "")])
        if out is None:
            return got
        _fn_fill_list(out, got)
        return None

    def getVertexColors(self, out=None, colorSet=None):
        m = self._m()
        values = _fn_corner_colors(self, colorSet or "")
        got = MColorArray()
        for v in range(m.num_vertices):
            c = 0
            found = False
            for f in m.vertex_faces()[v]:
                a, b = m.face(f)
                for k in range(a, b):
                    if m.connects[k] == v:
                        c, found = k, True
                        break
                if found:
                    break
            list.append(got, MColor(*values[c]) if 0 <= c < len(values) else MColor(1, 1, 1, 1))
        if out is None:
            return got
        _fn_fill_list(out, got)
        return None

    def getFaceVertexColors(self, faceId=None, colorSet=None, out=None):
        m = self._m()
        values = _fn_corner_colors(self, colorSet or "")
        if faceId is None:
            corners = list(range(len(values)))
        else:
            a, b = m.face(int(faceId))
            corners = list(range(a, b))
        got = MColorArray([MColor(*values[c]) if 0 <= c < len(values) else MColor(1, 1, 1, 1) for c in corners])
        if out is None:
            return got
        _fn_fill_list(out, got)
        return None

    def setColor(self, colorId, color, colorSet=None, representation=None):
        _fn_write_corner_colors(self, [(int(colorId), _fn_p4(color))], colorSet or "")
        return self

    def setColors(self, colors, colorSet=None, representation=None):
        _fn_write_corner_colors(self, list(enumerate(_fn_p4(c) for c in colors)), colorSet or "")
        return self

    def setSomeColors(self, colorIds, colors, colorSet=None, representation=None):
        _fn_write_corner_colors(self, [(int(i), _fn_p4(c)) for i, c in zip(colorIds, colors)], colorSet or "")
        return self

    def _set_component_colors(self, faces, value, color_set=""):
        m = self._m()
        out = []
        for f in faces:
            a, b = m.face(int(f))
            out.extend((c, value) for c in range(a, b))
        _fn_write_corner_colors(self, out, color_set)

    def setFaceColor(self, color, index, representation=None):
        self._set_component_colors([index], _fn_p4(color))
        return self

    def setFaceColors(self, colors, faceList, representation=None):
        for f, c in zip(faceList, colors):
            self._set_component_colors([f], _fn_p4(c))
        return self

    def setVertexColor(self, color, index, modifier=None, representation=None):
        m = self._m()
        corners = []
        for f in m.vertex_faces()[int(index)]:
            a, b = m.face(f)
            corners.extend(c for c in range(a, b) if m.connects[c] == int(index))
        _fn_write_corner_colors(self, [(c, _fn_p4(color)) for c in corners])
        return self

    def setVertexColors(self, colors, vertexList, modifier=None, representation=None):
        for v, c in zip(vertexList, colors):
            self.setVertexColor(c, v, modifier=modifier)
        return self

    def setFaceVertexColor(self, color, faceIndex, vertexIndex, modifier=None, representation=None):
        m = self._m()
        c = m.corner(int(faceIndex), int(vertexIndex))
        _fn_write_corner_colors(self, [(c, _fn_p4(color))])
        return self

    def setFaceVertexColors(self, colors, faceList, vertexList, modifier=None, representation=None):
        for c, f, v in zip(colors, faceList, vertexList):
            self.setFaceVertexColor(c, f, v, modifier=modifier)
        return self

    def assignColor(self, polygonId, vertexIndex, colorId, colorSet=None):
        values = _fn_corner_colors(self, colorSet or "")
        i = int(colorId)
        if not 0 <= i < len(values):
            return False
        c = self._m().corner(int(polygonId), int(vertexIndex))
        _fn_write_corner_colors(self, [(c, values[i])], colorSet or "")
        return True

    def assignColors(self, colorIds, colorSet=None):
        values = _fn_corner_colors(self, colorSet or "")
        pairs = [(i, tuple(values[int(cid)])) for i, cid in enumerate(colorIds) if 0 <= int(cid) < len(values)]
        _fn_write_corner_colors(self, pairs, colorSet or "")
        return self

    def clearColors(self, colorSet=None):
        n = len(_fn_corner_colors(self, colorSet or ""))
        _fn_write_corner_colors(self, [(i, (1.0, 1.0, 1.0, 1.0)) for i in range(n)], colorSet or "")
        return self

    def removeFaceColors(self, faceList):
        m = self._m()
        pairs = []
        for f in faceList:
            a, b = m.face(int(f))
            pairs.extend((c, (1.0, 1.0, 1.0, 1.0)) for c in range(a, b))
        _fn_write_corner_colors(self, pairs)
        return self

    def removeVertexColors(self, vertexList):
        m = self._m()
        pairs = []
        for v in vertexList:
            for f in m.vertex_faces()[int(v)]:
                a, b = m.face(f)
                pairs.extend((c, (1.0, 1.0, 1.0, 1.0)) for c in range(a, b) if m.connects[c] == int(v))
        _fn_write_corner_colors(self, pairs)
        return self

    def removeFaceVertexColors(self, faceList, vertexList):
        m = self._m()
        pairs = []
        for f, v in zip(faceList, vertexList):
            pairs.append((m.corner(int(f), int(v)), (1.0, 1.0, 1.0, 1.0)))
        _fn_write_corner_colors(self, pairs)
        return self

    def displayColors(self):
        if _fn_mesh_facts(self)["display_colors"] is not None:
            return _fn_mesh_facts(self)["display_colors"]
        try:
            return bool(_fn_cmds.getAttr(self._nm() + ".displayColors"))
        except RuntimeError:
            return False

    def setDisplayColors(self, enable):
        _fn_mesh_facts(self)["display_colors"] = bool(enable)
        try:
            _fn_cmds.setAttr(self._nm() + ".displayColors", bool(enable))
        except RuntimeError:
            pass
        return self

    def getConnectedShaders(self, instanceNumber=0, shaders=None, indices=None):
        found = _fn_cmds.listConnections(self._nm(), type="shadingEngine") or []
        objs = MObjectArray([_fn_node(_fn_api("node.find", name=s)) for s in dict.fromkeys(found)])
        idx = MIntArray([0] * len(objs))
        if shaders is not None:
            shaders[:] = list(objs)
            if indices is not None:
                _fn_fill_indices(indices, idx)
            return None
        return (objs, idx)

    # UV sets and values

    def getCurrentUVSetName(self, instance=-1):
        return (_fn_cmds.polyUVSet(self._nm(), q=True, currentUVSet=True) or ["map1"])[0]

    currentUVSetName = getCurrentUVSetName

    def setCurrentUVSetName(self, name, modifier=None, currentSelection=None):
        if name not in self.getUVSetNames():
            _fn_fail("(kInvalidParameter): No UV set named %s" % (name,))
        _fn_cmds.polyUVSet(self._nm(), currentUVSet=True, uvSet=name)
        return self

    def getUVSetNames(self, out=None):
        names = list(_fn_cmds.polyUVSet(self._nm(), q=True, allUVSets=True) or ["map1"])
        if out is not None:
            out[:] = names
            return None
        return names

    def createUVSet(self, name, modifier=None, instance=None):
        got = _fn_cmds.polyUVSet(self._nm(), create=True, uvSet=name)
        return got[0] if got else name

    createUVSetWithName = createUVSet
    createUVSetDataMesh = createUVSet

    def deleteUVSet(self, name, modifier=None, currentSelection=None):
        _fn_cmds.polyUVSet(self._nm(), delete=True, uvSet=name)
        return self

    def renameUVSet(self, origName, newName, modifier=None):
        _fn_cmds.polyUVSet(self._nm(), rename=True, uvSet=origName, newUVSet=newName)
        return self

    def copyUVSet(self, fromName, toName, modifier=None):
        got = _fn_cmds.polyUVSet(self._nm(), copy=True, uvSet=fromName, newUVSet=toName)
        return got[0] if got else toName

    def copyUVSetWithName(self, fromName, toName, modifier=None):
        return self.copyUVSet(fromName, toName, modifier)

    def _other_set(self, uvSet):
        if not uvSet or uvSet == self.getCurrentUVSetName():
            return None
        try:
            return _fn_az.mesh_uv_set(self._id(), uvSet)
        except RuntimeError as e:
            _fn_fail(str(e))

    def getUVSetFamilyNames(self, familyNames=None):
        if familyNames is not None:
            familyNames[:] = []
            return None
        return []

    def getUVSetsInFamily(self, familyName, setNames=None):
        if setNames is not None:
            setNames[:] = []
            return None
        return []

    def isUVSetPerInstance(self, name, status=None):
        _fn_ok(status)
        return False

    def getAssociatedUVSetInstances(self, uvSetName, instances=None):
        if instances is not None:
            _fn_fill_indices(instances, [0])
            return None
        return MIntArray([0])

    def getAssociatedUVSetTextures(self, uvSetName, textures=None):
        out = MObjectArray()
        if textures is not None:
            textures[:] = []
            return None
        return out

    def getFaceUVSetNames(self, polygonId, setNames=None):
        self._m().face(int(polygonId))
        got = [self.getCurrentUVSetName()]
        if setNames is not None:
            setNames[:] = got
            return None
        return got

    def getUVs(self, uvSet="", uArray=None, vArray=None):
        if _fn_is_array_arg(uvSet):
            uvSet, uArray, vArray = (uArray if isinstance(uArray, str) else ""), uvSet, uArray
        other = self._other_set(uvSet)
        if other is not None:
            uvs = other[1]
        else:
            m = self._m()
            if not m.has_uvs:
                uvs = []
            else:
                uvs = m.map_uvs
        us, vs = MFloatArray(uvs[0::2]), MFloatArray(uvs[1::2])
        if uArray is None:
            return (us, vs)
        _fn_fill_list(uArray, us)
        _fn_fill_list(vArray, vs)
        return None

    def setUVs(self, uValues, vValues, uvSet=""):
        if len(uValues) != len(vValues):
            _fn_fail("(kInvalidParameter): u and v arrays differ in length")
        m = self._m()
        if m.num_uvs and len(uValues) == m.num_uvs:
            us = [float(uValues[i]) for i in m.corner_maps]
            vs = [float(vValues[i]) for i in m.corner_maps]
            _fn_cmds.setMeshUVs(self._nm(), u=us, v=vs)
        else:
            self._uv_pending = (list(uValues), list(vValues))
        return self

    def assignUVs(self, uvCounts, uvIds, uvSet=""):
        if self._uv_pending is None:
            _fn_fail("(kInvalidParameter): Call setUVs first")
        us, vs = self._uv_pending
        _fn_cmds.setMeshUVs(self._nm(), u=[float(us[i]) for i in uvIds], v=[float(vs[i]) for i in uvIds])
        self._uv_pending = None
        return self

    def getAssignedUVs(self, uvSet="", uvCounts=None, uvIds=None):
        other = self._other_set(uvSet)
        if other is not None:
            counts, ids = MIntArray(self._m().counts), MIntArray(other[0])
        else:
            m = self._m()
            counts, ids = MIntArray(m.counts), MIntArray(m.corner_maps)
        if uvCounts is None:
            return (counts, ids)
        _fn_fill_indices(uvCounts, counts)
        _fn_fill_indices(uvIds, ids)
        return None

    def getUV(self, uvId, uvSet=None):
        other = self._other_set(uvSet or "")
        uvs = other[1] if other is not None else self._m().map_uvs
        i = int(uvId)
        if not 0 <= i * 2 + 1 < len(uvs):
            _fn_fail(status="kFailure", message="(kFailure): UV index out of range")
        return (uvs[i * 2], uvs[i * 2 + 1])

    def setUV(self, uvId, u, v, uvSet=None):
        ids, uvs = _fn_corner_uv_ids(self, uvSet or "")
        i = int(uvId)
        while len(uvs) <= i * 2 + 1:
            uvs.extend((0.0, 0.0))
        uvs[i * 2], uvs[i * 2 + 1] = float(u), float(v)
        if len(ids) == len(uvs) // 2:
            _fn_cmds.setMeshUVs(self._nm(), u=uvs[0::2], v=uvs[1::2])
        else:
            self._uv_pending = (uvs[0::2], uvs[1::2])
        _FN_MESH_CACHE.pop(self._id(), None)
        return self

    def setSomeUVs(self, uvIds, uArray, vArray, uvSet=None):
        ids, uvs = _fn_corner_uv_ids(self, uvSet or "")
        for i, u, v in zip(uvIds, uArray, vArray):
            k = int(i)
            while len(uvs) <= k * 2 + 1:
                uvs.extend((0.0, 0.0))
            uvs[k * 2], uvs[k * 2 + 1] = float(u), float(v)
        if len(ids) == len(uvs) // 2:
            _fn_cmds.setMeshUVs(self._nm(), u=uvs[0::2], v=uvs[1::2])
        else:
            self._uv_pending = (uvs[0::2], uvs[1::2])
        _FN_MESH_CACHE.pop(self._id(), None)
        return self

    def assignUV(self, polygonId, vertexIndex, uvId, uvSet=None):
        c = self._m().corner(int(polygonId), int(vertexIndex))
        _fn_assign_corner_uv(self, [(c, int(uvId))], uvSet or "")
        return self

    def clearUVs(self, uvSet=None):
        name = uvSet or self.getCurrentUVSetName()
        n = len(_fn_corner_uv_ids(self, name)[1]) // 2
        _fn_cmds.setMeshUVs(self._nm(), u=[0.0] * n, v=[0.0] * n)
        _FN_MESH_CACHE.pop(self._id(), None)
        return self

    def getPolygonUV(self, polygonId, vertexIndex, uvSet=""):
        m = self._m()
        a, b = m.face(int(polygonId))
        i = int(vertexIndex)
        if not 0 <= i < b - a or not m.has_uvs:
            _fn_fail("(kInvalidParameter): Polygon has no such UV")
        return m.uv_of_corner(a + i)

    def getPolygonUVid(self, polygonId, vertexIndex, uvSet=""):
        m = self._m()
        a, b = m.face(int(polygonId))
        i = int(vertexIndex)
        if not 0 <= i < b - a or not m.has_uvs:
            _fn_fail("(kInvalidParameter): Polygon has no such UV")
        return m.corner_maps[a + i]

    def getPointAtUV(self, faceId, u, v, space=MSpace.kObject, uvSet="", tolerance=0.0):
        m = self._m()
        if not m.has_uvs:
            _fn_fail(status="kFailure", message="(kFailure): Mesh has no UVs")
        a, b = m.face(int(faceId))
        n = b - a
        for t in range(1, n - 1):
            c0, c1, c2 = a, a + t, a + t + 1
            u0, v0 = m.uv_of_corner(c0)
            u1, v1 = m.uv_of_corner(c1)
            u2, v2 = m.uv_of_corner(c2)
            d = (u1 - u0) * (v2 - v0) - (u2 - u0) * (v1 - v0)
            if d == 0.0:
                continue
            s1 = ((u - u0) * (v2 - v0) - (u2 - u0) * (v - v0)) / d
            s2 = ((u1 - u0) * (v - v0) - (u - u0) * (v1 - v0)) / d
            eps = max(tolerance, 1e-6)
            if s1 >= -eps and s2 >= -eps and s1 + s2 <= 1.0 + eps:
                p0, p1, p2 = m.point(m.connects[c0]), m.point(m.connects[c1]), m.point(m.connects[c2])
                out = p0 + (p1 - p0) * s1 + (p2 - p0) * s2
                return out * m.world() if space == MSpace.kWorld else out
        _fn_fail(status="kFailure", message="(kFailure): The face does not contain that UV")

    def getPointsAtUV(self, polygonIds, points, uvPoint, space=MSpace.kObject, uvSet=None, tolerance=0.0):
        u, v = float(uvPoint[0]), float(uvPoint[1])
        ids, pts = [], []
        for f in range(self._m().num_faces):
            try:
                p = self.getPointAtUV(f, u, v, space, uvSet or "", tolerance)
            except RuntimeError:
                continue
            ids.append(f)
            pts.append(p)
        _fn_fill_indices(polygonIds, ids)
        _fn_fill_points(points, pts)
        return None

    def _uv_at_face_point(self, f, point):
        m = self._m()
        a, b = m.face(int(f))
        for t in range(1, b - a - 1):
            c0, c1, c2 = a, a + t, a + t + 1
            p0, p1, p2 = m.point(m.connects[c0]), m.point(m.connects[c1]), m.point(m.connects[c2])
            e1 = MVector(p1.x - p0.x, p1.y - p0.y, p1.z - p0.z)
            e2 = MVector(p2.x - p0.x, p2.y - p0.y, p2.z - p0.z)
            d00, d01, d11 = e1 * e1, e1 * e2, e2 * e2
            den = d00 * d11 - d01 * d01
            if abs(den) < 1e-20:
                continue
            w = MVector(point.x - p0.x, point.y - p0.y, point.z - p0.z)
            d20, d21 = w * e1, w * e2
            s1 = (d11 * d20 - d01 * d21) / den
            s2 = (d00 * d21 - d01 * d20) / den
            if s1 >= -1e-6 and s2 >= -1e-6 and s1 + s2 <= 1.0 + 1e-6:
                u0, v0 = m.uv_of_corner(c0)
                u1, v1 = m.uv_of_corner(c1)
                u2, v2 = m.uv_of_corner(c2)
                return (u0 + (u1 - u0) * s1 + (u2 - u0) * s2, v0 + (v1 - v0) * s1 + (v2 - v0) * s2)
        return None

    def getUVAtPoint(self, pt, uvPoint=None, space=MSpace.kObject, uvSet=None, closestPolygon=None):
        m, p, f = self._closest(pt, space)
        uv = self._uv_at_face_point(f, m.to_object(p, MSpace.kObject) if space == MSpace.kWorld else p)
        if uv is None:
            uv = (0.0, 0.0)
        if closestPolygon is not None:
            _fn_out(closestPolygon, f)
        if uvPoint is not None:
            _fn_copy_arg(uvPoint, uv)
            return None
        return (uv[0], uv[1], f)

    def getAxisAtPoint(self, pt, normal=None, uTangent=None, vTangent=None, space=MSpace.kObject,
                       uvSet=None, closestPolygon=None):
        m, p, f = self._closest(pt, space)
        n = m.face_normal(f, space)
        vs = m.face_vertices(f)
        p0 = m.point(vs[0], space)
        p1 = m.point(vs[1], space)
        e = MVector(p1.x - p0.x, p1.y - p0.y, p1.z - p0.z)
        u = e - n * (e * n)
        u = u.normal() if u.length() > 1e-12 else MVector(1, 0, 0)
        v = (n ^ u).normal()
        if closestPolygon is not None:
            _fn_out(closestPolygon, f)
        if normal is not None:
            _copy(normal, n)
            _copy(uTangent, u)
            _copy(vTangent, v)
            return None
        return (n, u, v, f)

    def getClosestUVs(self, toThisUVPoint, uvIds=None, uvSet=None):
        u, v = float(toThisUVPoint[0]), float(toThisUVPoint[1])
        ids, uvs = _fn_corner_uv_ids(self, uvSet or "")
        order = []
        for i in range(len(uvs) // 2):
            d = (uvs[i * 2] - u) ** 2 + (uvs[i * 2 + 1] - v) ** 2
            order.append((d, i))
        order.sort()
        best = order[0][0] if order else 0.0
        got = [i for d, i in order if d <= best + 1e-12]
        if uvIds is not None:
            _fn_fill_indices(uvIds, got)
            return None
        return MIntArray(got)

    def intersectFaceAtUV(self, toThisUVPoint, uvSet=None):
        u, v = float(toThisUVPoint[0]), float(toThisUVPoint[1])
        m = self._m()
        for f in range(m.num_faces):
            a, b = m.face(f)
            if b - a < 3:
                continue
            for t in range(1, b - a - 1):
                u0, v0 = m.uv_of_corner(a)
                u1, v1 = m.uv_of_corner(a + t)
                u2, v2 = m.uv_of_corner(a + t + 1)
                d = (u1 - u0) * (v2 - v0) - (u2 - u0) * (v1 - v0)
                if d == 0.0:
                    continue
                s1 = ((u - u0) * (v2 - v0) - (u2 - u0) * (v - v0)) / d
                s2 = ((u1 - u0) * (v - v0) - (u - u0) * (v1 - v0)) / d
                if s1 >= -1e-7 and s2 >= -1e-7 and s1 + s2 <= 1.0 + 1e-7:
                    return f
        return -1

    def getUvShellsIds(self, uvShellIds=None, uvSet=None):
        ids, uvs = _fn_corner_uv_ids(self, uvSet or "")
        m = self._m()
        parent = list(range(max(1, len(uvs) // 2)))

        def find(x):
            while parent[x] != x:
                parent[x] = parent[parent[x]]
                x = parent[x]
            return x

        def union(a, b):
            ra, rb = find(a), find(b)
            if ra != rb:
                parent[rb] = ra

        for f in range(m.num_faces):
            a, b = m.face(f)
            run = [ids[c] for c in range(a, b)]
            for i in range(1, len(run)):
                if 0 <= run[i - 1] < len(parent) and 0 <= run[i] < len(parent):
                    union(run[i - 1], run[i])
        roots = {}
        out = []
        for i in range(len(parent)):
            r = find(i)
            if r not in roots:
                roots[r] = len(roots)
            out.append(roots[r])
        count = len(roots)
        if uvShellIds is not None:
            _fn_fill_indices(uvShellIds, out)
            return count
        return (MIntArray(out), count)

    def isPolygonUVReversed(self, polygonId, uvSet=None):
        m = self._m()
        a, b = m.face(int(polygonId))
        area = 0.0
        for c in range(a, b):
            u0, v0 = m.uv_of_corner(c)
            u1, v1 = m.uv_of_corner(a + (c - a + 1) % (b - a))
            area += u0 * v1 - u1 * v0
        return area < 0.0

    def getPinUVs(self, pinIds=None, pinData=None, uvSet=None):
        ids = _fn_mesh_facts(self)["pin"].get(uvSet or self.getCurrentUVSetName(), {})
        order = sorted(ids)
        values = [ids[i] for i in order]
        if pinIds is not None:
            _fn_fill_indices(pinIds, order)
            if pinData is not None:
                _fn_fill_list(pinData, values)
            return None
        return (MIntArray(order), MDoubleArray(values))

    def setPinUVs(self, pinIds, pinData, uvSet=None):
        name = uvSet or self.getCurrentUVSetName()
        store = _fn_mesh_facts(self)["pin"].setdefault(name, {})
        for i, value in zip(pinIds, pinData):
            store[int(i)] = float(value)
            try:
                _fn_cmds.polyPinUV("%s.map[%d]" % (self._nm(), int(i)), value=float(value), operation=1)
            except RuntimeError:
                pass
        return self

    # Blind data

    def createBlindDataType(self, blindDataId, longNames, shortNames, formatNames):
        longs, shorts, forms = list(longNames), list(shortNames), list(formatNames)
        if not (len(longs) == len(shorts) == len(forms)):
            _fn_fail("(kInvalidParameter): Blind data names and formats must be the same length")
        host = {"int": "int", "long": "int", "float": "float", "double": "double",
                "boolean": "boolean", "bool": "boolean", "string": "string", "binary": "binary"}
        kinds = [host.get(str(f), "double") for f in forms]
        _FN_BLIND_TYPES[int(blindDataId)] = {"long": longs, "short": shorts, "formats": [str(f) for f in forms]}
        try:
            _fn_cmds.blindDataType(typeId=int(blindDataId), dataType=kinds, longDataName=longs, shortDataName=shorts)
        except RuntimeError:
            pass
        return self

    def isBlindDataTypeUsed(self, blindDataId):
        for typ in (MFn.kMeshVertComponent, MFn.kMeshEdgeComponent, MFn.kMeshPolygonComponent):
            for attr in (_FN_BLIND_TYPES.get(int(blindDataId)) or {}).get("long", []):
                if _fn_blind_scan(self, typ, blindDataId, attr):
                    return True
        return False

    def getBlindDataTypes(self, compType, blindDataIds=None):
        ids = []
        for data_id, typ in _FN_BLIND_TYPES.items():
            for attr in typ.get("long", []):
                if _fn_blind_scan(self, compType, data_id, attr):
                    ids.append(data_id)
                    break
        ids.sort()
        if blindDataIds is not None:
            _fn_fill_indices(blindDataIds, ids)
            return None
        return MIntArray(ids)

    def getBlindDataAttrNames(self, blindDataId, longNames=None, shortNames=None, formatNames=None):
        typ = _FN_BLIND_TYPES.get(int(blindDataId))
        if typ is None:
            typ = {"long": [], "short": [], "formats": []}
            try:
                typ["long"] = list(_fn_cmds.blindDataType(q=True, typeId=int(blindDataId), longNames=True) or [])
                typ["short"] = list(_fn_cmds.blindDataType(q=True, typeId=int(blindDataId), shortNames=True) or [])
                typ["formats"] = list(_fn_cmds.blindDataType(q=True, typeId=int(blindDataId), typeNames=True) or [])
            except RuntimeError:
                pass
            _FN_BLIND_TYPES[int(blindDataId)] = typ
        if longNames is not None:
            longNames[:] = typ["long"]
            if shortNames is not None:
                shortNames[:] = typ["short"]
            if formatNames is not None:
                formatNames[:] = typ["formats"]
            return None
        return (MStringArray(typ["long"]), MStringArray(typ["short"]), MStringArray(typ["formats"]))

    def getFaceVertexBlindDataIndex(self, faceIndex, vertexIndex, blindDataIndex=None):
        c = self._m().corner(int(faceIndex), int(vertexIndex))
        if blindDataIndex is not None:
            _fn_out(blindDataIndex, c)
            return None
        return c

    def getBlindDataFaceVertexIndices(self, blindDataIndex, faceIndex=None, vertexIndex=None):
        m = self._m()
        f, _ = _fn_corner_face(m, int(blindDataIndex))
        if f < 0:
            return False
        if faceIndex is not None:
            _fn_out(faceIndex, f)
            _fn_out(vertexIndex, m.connects[int(blindDataIndex)])
            return None
        return (f, m.connects[int(blindDataIndex)])

    def _is_component_type(self, value):
        return value in (MFn.kMeshVertComponent, MFn.kMeshEdgeComponent, MFn.kMeshPolygonComponent, MFn.kMeshVtxFaceComponent)

    def hasBlindData(self, *args):
        if len(args) == 1:
            return bool(self.getBlindDataTypes(args[0]))
        if len(args) == 2:
            if self._is_component_type(args[1]) and not self._is_component_type(args[0]):
                comp, typ = args
                return bool(self.getBlindDataTypes(typ))
            typ, data_id = args
            return data_id in list(self.getBlindDataTypes(typ))
        if len(args) >= 3:
            comp, typ, data_id = args[:3]
            for attr in (_FN_BLIND_TYPES.get(int(data_id)) or {}).get("long", []):
                if _fn_blind_value(self, comp, typ, data_id, attr) is not None:
                    return True
            return False
        return False

    def hasBlindDataComponentId(self, compID, compType, blindDataId=None):
        if blindDataId is None:
            return bool(self.getBlindDataTypes(compType))
        return self.hasBlindData(compID, compType, blindDataId)

    def _blind_get_any(self, compID, compType, blindDataId, attr, cast):
        value = _fn_blind_value(self, compID, compType, blindDataId, attr)
        if value is None:
            return None
        if cast is bool:
            return bool(value)
        if cast is int:
            return int(value)
        if cast is str:
            return value if isinstance(value, str) else str(value)
        return float(value)

    def _blind_from_args(self, args, cast):
        if len(args) >= 4 and isinstance(args[3], str):
            comp, typ, data_id, attr = args[:4]
            value = self._blind_get_any(comp, typ, data_id, attr, cast)
            out = args[4] if len(args) > 4 else None
            if out is not None:
                _fn_out(out, value if value is not None else (0 if cast is not bool and cast is not str else ("" if cast is str else False)))
                return None
            return value
        if len(args) >= 3 and isinstance(args[2], str):
            typ, data_id, attr = args[:3]
            comps, data = args[3], args[4]
            scan = _fn_blind_scan(self, typ, data_id, attr)
            found = [c for c in comps if c in scan]
            _fn_fill_indices(comps, found)
            values = [scan[c] for c in found]
            if cast is bool:
                _fn_fill_indices(data, [1 if v else 0 for v in values])
            elif cast is int:
                _fn_fill_indices(data, [int(v) for v in values])
            elif cast is str:
                _fn_fill_list(data, [str(v) for v in values])
            else:
                _fn_fill_list(data, [float(v) for v in values])
            return None
        _fn_fail()

    def _blind_set_args(self, args, cast):
        if len(args) >= 5 and isinstance(args[3], str):
            comp, typ, data_id, attr, value = args[:5]
            if cast is bool:
                value = bool(value)
            elif cast is int:
                value = int(value)
            elif cast is str:
                value = str(value)
            else:
                value = float(value)
            _fn_blind_set(self, comp, typ, data_id, attr, value)
            return self
        if len(args) >= 4 and isinstance(args[2], str):
            comps, typ, data_id, attr, data = args[:5]
            values = list(data) if isinstance(data, (list, tuple)) else [data] * len(comps)
            for comp, value in zip(comps, values):
                if cast is bool:
                    value = bool(value)
                elif cast is int:
                    value = int(value)
                elif cast is str:
                    value = str(value)
                else:
                    value = float(value)
                _fn_blind_set(self, comp, typ, data_id, attr, value)
            return self
        _fn_fail()

    def getIntBlindData(self, *args): return self._blind_from_args(args, int)
    def getFloatBlindData(self, *args): return self._blind_from_args(args, float)
    def getDoubleBlindData(self, *args): return self._blind_from_args(args, float)
    def getBoolBlindData(self, *args): return self._blind_from_args(args, bool)
    def getStringBlindData(self, *args): return self._blind_from_args(args, str)
    def getBinaryBlindData(self, *args): return self._blind_from_args(args, str)

    def setIntBlindData(self, *args): return self._blind_set_args(args, int)
    def setFloatBlindData(self, *args): return self._blind_set_args(args, float)
    def setDoubleBlindData(self, *args): return self._blind_set_args(args, float)
    def setBoolBlindData(self, *args): return self._blind_set_args(args, bool)
    def setStringBlindData(self, *args): return self._blind_set_args(args, str)
    def setBinaryBlindData(self, *args): return self._blind_set_args(args, str)

    def stringBlindDataComponentId(self, compID, compType, blindDataId, attrName):
        value = _fn_blind_value(self, compID, compType, blindDataId, attrName)
        return "" if value is None else str(value)

    def binaryBlindDataComponentId(self, compID, compType, blindDataId, attrName):
        value = _fn_blind_value(self, compID, compType, blindDataId, attrName)
        return b"" if value is None else value

    def clearBlindData(self, *args):
        if len(args) >= 4 and isinstance(args[3], str):
            comp, typ, data_id, attr = args[:4]
            _fn_blind_clear(self, comp, typ, data_id, attr)
        elif len(args) >= 3 and isinstance(args[2], str):
            typ, data_id, attr = args[:3]
            for comp in range(_fn_blind_component_count(self, typ)):
                _fn_blind_clear(self, comp, typ, data_id, attr)
        elif len(args) >= 3 and not isinstance(args[1], str):
            comp, typ, data_id = args[:3]
            _fn_blind_clear(self, comp, typ, data_id)
        elif len(args) >= 2 and not isinstance(args[1], str):
            typ, data_id = args[:2]
            for comp in range(_fn_blind_component_count(self, typ)):
                _fn_blind_clear(self, comp, typ, data_id)
        elif args:
            typ = args[0]
            for data_id in list(_FN_BLIND_TYPES):
                for comp in range(_fn_blind_component_count(self, typ)):
                    _fn_blind_clear(self, comp, typ, data_id)
        return self

    # Metadata

    def metadata(self, status=None):
        _fn_ok(status)
        return None

    def setMetadata(self, associations):
        return False

    def validateMetadata(self, errors=None, status=None):
        _fn_ok(status)
        return True


# ---------------------------------------------------------------------------------------------------------------------
# NURBS curves


class MFnNurbsCurve(MFnDagNode):
    """A NURBS curve: its CVs, knots, form, and the point, length and rebuild calls."""

    kInvalid = 0
    kOpen = 1
    kClosed = 2
    kPeriodic = 3
    kLast = 4
    kPointTolerance = 1e-3
    kFindParamTolerance = 1e-6

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fn_fail()
            if not path.hasFn(MFn.kNurbsCurve):
                _fn_fail()
            self._path = path
            self._obj = path.node()
            return None
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kNurbsCurve):
            _fn_fail()
        self._obj = MObject(obj)
        self._path = None
        return None

    def _d(self):
        return _fn_api("curve.data", id=self._id())

    def _world(self):
        return MMatrix(_fn_api("dag.matrices", id=self._id())["world"])

    def create(self, cvs, knots, degree, form, is2D=False, rational=False, parent=None):
        pts = [[p[0], p[1], p[2]] for p in cvs]
        kw = {"point": pts, "degree": int(degree)}
        if form == MFnNurbsCurve.kPeriodic:
            kw["periodic"] = True
        if knots:
            kw["knot"] = list(knots)
        made = _fn_cmds.curve(**kw)
        made = made[0] if isinstance(made, list) else made
        transform = _fn_api("node.find", name=made)
        self._obj = _fn_node(_fn_shape_below(transform, "nurbsCurve"))
        self._path = None
        if parent is not None and not parent.isNull() and parent._kind == "node":
            _fn_cmds.parent(_fn_info(transform)["path"], _fn_info(parent._id)["path"])
            return MObject(self._obj)
        return _fn_node(transform)

    def createWithEditPoints(self, editPoints, degree, form, create2D, createRational, uniform, parent=None, status=None):
        pts = [[p[0], p[1], p[2]] for p in editPoints]
        made = _fn_cmds.curve(p=pts, degree=int(degree))
        made = made[0] if isinstance(made, list) else made
        transform = _fn_api("node.find", name=made)
        self._obj = _fn_node(_fn_shape_below(transform, "nurbsCurve"))
        self._path = None
        _fn_ok(status)
        if parent is not None and not parent.isNull() and parent._kind == "node":
            _fn_cmds.parent(_fn_info(transform)["path"], _fn_info(parent._id)["path"])
            return MObject(self._obj)
        return _fn_node(transform)

    def copy(self, source, parent=None, status=None):
        name = source._nm() if isinstance(source, MFnNurbsCurve) else (
            _fn_info(source._id)["path"] if isinstance(source, MObject) else str(source))
        made = _fn_cmds.duplicate(name, rr=True)
        made = made[0] if isinstance(made, list) else made
        nid = _fn_api("node.find", name=made)
        shape = nid if "shape" in _fn_info(nid)["chain"] else _fn_shape_below(nid, "nurbsCurve")
        self._obj = _fn_node(shape)
        self._path = None
        _fn_ok(status)
        return self.object()

    def numCVs(self, status=None):
        _fn_ok(status)
        return len(self._d()["cvs"]) // 3

    def numSpans(self, status=None):
        _fn_ok(status)
        return self._d()["spans"]

    def degree(self, status=None):
        _fn_ok(status)
        return self._d()["degree"]

    def form(self, status=None):
        _fn_ok(status)
        return self._d()["form"] + 1

    def numKnots(self, status=None):
        _fn_ok(status)
        return len(self._d()["knots"])

    def knotDomain(self, start=None, end=None, status=None):
        lo, hi = self._d()["domain"]
        if start is None:
            return (lo, hi)
        _fn_out(start, lo)
        _fn_out(end, hi)
        return None

    def getKnotDomain(self, start=None, end=None, status=None):
        return self.knotDomain(start, end, status)

    def knots(self, out=None):
        got = MDoubleArray(self._d()["knots"])
        if out is None:
            return got
        out[:] = list(got)
        return None

    def getKnots(self, out=None):
        return self.knots(out)

    def knot(self, index):
        return self._d()["knots"][int(index)]

    def cvPosition(self, index, space=MSpace.kObject):
        c = self._d()["cvs"]
        i = int(index)
        if not 0 <= i < len(c) // 3:
            raise IndexError("MFnNurbsCurve CV index out of range")
        p = MPoint(c[i * 3], c[i * 3 + 1], c[i * 3 + 2])
        return p * self._world() if space == MSpace.kWorld else p

    def cvPositions(self, space=MSpace.kObject, out=None):
        c = self._d()["cvs"]
        w = self._world() if space == MSpace.kWorld else None
        got = MPointArray()
        for i in range(len(c) // 3):
            p = MPoint(c[i * 3], c[i * 3 + 1], c[i * 3 + 2])
            list.append(got, p * w if w is not None else p)
        if out is None:
            return got
        _fn_fill_points(out, got)
        return None

    def getCVs(self, out=None, space=MSpace.kObject):
        return self.cvPositions(space, out)

    def setCVPositions(self, points, space=MSpace.kObject):
        inv = self._world().inverse() if space == MSpace.kWorld else None
        pts = []
        for p in points:
            q = MPoint(p) * inv if inv is not None else MPoint(p)
            pts.append([q.x, q.y, q.z])
        _fn_cmds.setCurvePoints(self._nm(), points=pts)
        return self

    def setCVPosition(self, index, point, space=MSpace.kObject):
        pts = self.cvPositions(space)
        pts[int(index)] = point
        return self.setCVPositions(pts, space)

    def setCVs(self, points, space=MSpace.kObject):
        return self.setCVPositions(points, space)

    def setCV(self, index, point, space=MSpace.kObject):
        return self.setCVPosition(index, point, space)

    def updateCurve(self):
        return self

    def length(self, tolerance=1e-3):
        return self._d()["length"]

    def findParamFromLength(self, partLength, tolerance=1e-3):
        return _fn_api("curve.eval", id=self._id(), what="paramAtLength", length=float(partLength))

    def findLengthFromParam(self, param, tolerance=1e-3):
        lo, hi = self._d()["domain"]
        steps = 200
        last = self.getPointAtParam(lo)
        total = 0.0
        for i in range(1, steps + 1):
            p = self.getPointAtParam(lo + (param - lo) * i / steps)
            total += p.distanceTo(last)
            last = p
        return total

    def getPointAtParam(self, param, out=None, space=MSpace.kObject):
        if isinstance(out, int) and not isinstance(out, bool):
            out, space = None, out
        p = MPoint(_fn_api("curve.eval", id=self._id(), what="point", param=float(param)))
        p = p * self._world() if space == MSpace.kWorld else p
        if out is None:
            return p
        _copy(out, p)
        return None

    def tangent(self, param, space=MSpace.kObject):
        v = MVector(_fn_api("curve.eval", id=self._id(), what="tangent", param=float(param)))
        return v * self._world() if space == MSpace.kWorld else v

    def normal(self, param, space=MSpace.kObject):
        t = self.tangent(param, space)
        n = t ^ MVector(0.0, 1.0, 0.0)
        if n.length() < 1e-9:
            n = t ^ MVector(1.0, 0.0, 0.0)
        return n.normal()

    def closestPoint(self, point, paramGuess=False, tolerance=1e-3, space=MSpace.kObject):
        q = MPoint(point) * self._world().inverse() if space == MSpace.kWorld else MPoint(point)
        r = _fn_api("curve.eval", id=self._id(), what="closest", point=[q.x, q.y, q.z])
        p = MPoint(r["point"])
        p = p * self._world() if space == MSpace.kWorld else p
        if paramGuess is not None and not isinstance(paramGuess, bool):
            _fn_out(paramGuess, r["param"])
            return p
        return (p, r["param"])

    def getParamAtPoint(self, point, param=None, tolerance=1e-3, space=MSpace.kObject):
        # The 1.0 call gives the parameter through a script pointer as the second argument.
        if isinstance(param, (int, float)) and not isinstance(param, bool):
            param, tolerance = None, float(param)
        p, t = MFnNurbsCurve.closestPoint(self, point, False, tolerance, space)
        if p.distanceTo(MPoint(point)) > max(tolerance, 1e-3):
            _fn_fail(status="kFailure", message="(kFailure): Point is not on the curve")
        if param is not None and hasattr(param, "v") and isinstance(getattr(param, "v"), list):
            _fn_out(param, t)
            return None
        return t

    def isPointOnCurve(self, point, tolerance=1e-3, space=MSpace.kObject):
        p, _ = MFnNurbsCurve.closestPoint(self, point, False, tolerance, space)
        return p.distanceTo(MPoint(point)) <= tolerance

    def isParamOnCurve(self, param):
        lo, hi = self._d()["domain"]
        return lo <= param <= hi

    def getDerivativesAtParm(self, param, position, dU, space=MSpace.kObject, dUU=None):
        p = self.getPointAtParam(param, space)
        d = self.tangent(param, space)
        _copy(position, p)
        _copy(dU, d)
        if dUU is not None:
            _copy(dUU, MVector())
        return None

    def distanceToPoint(self, point, space=MSpace.kObject):
        p, _ = self.closestPoint(point, False, 1e-3, space)
        return p.distanceTo(MPoint(point))

    def area(self, space=MSpace.kObject):
        if self.form() == self.kOpen:
            return 0.0
        d = self._d()
        count = 256
        lo, hi = d["domain"]
        pts = [self.getPointAtParam(lo + (hi - lo) * i / count, space) for i in range(count)]
        n = MVector(0.0, 0.0, 0.0)
        for i, p in enumerate(pts):
            q = pts[(i + 1) % count]
            n = n + MVector(p.y * q.z - p.z * q.y, p.z * q.x - p.x * q.z, p.x * q.y - p.y * q.x)
        return n.length() * 0.5

    def isPlanar(self, normal=None, tolerance=1e-3):
        d = self._d()
        c = d["cvs"]
        n = 0
        pts = [MPoint(c[i], c[i + 1], c[i + 2]) for i in range(0, len(c), 3)]
        base = pts[0]
        best = MVector()
        for i in range(1, len(pts) - 1):
            a = MVector(pts[i].x - base.x, pts[i].y - base.y, pts[i].z - base.z)
            b = MVector(pts[i + 1].x - base.x, pts[i + 1].y - base.y, pts[i + 1].z - base.z)
            v = a ^ b
            if v.length() > best.length():
                best = v
        if best.length() < 1e-12:
            if normal is not None:
                _copy(normal, MVector(0, 1, 0))
            return True
        best = best.normal()
        for p in pts:
            d = MVector(p.x - base.x, p.y - base.y, p.z - base.z)
            if abs(d * best) > tolerance:
                if normal is not None:
                    _copy(normal, MVector())
                return False
        if normal is not None:
            _copy(normal, best)
        return True

    def hasHistoryOnCreate(self, status=None):
        _fn_ok(status)
        try:
            history = _fn_cmds.listHistory(self._nm()) or []
        except RuntimeError:
            return False
        own = self._nm()
        return any(name != own and not str(name).startswith(own) for name in history)

    def makeMultipleEndKnots(self):
        return None

    def reverse(self, status=None):
        _fn_ok(status)
        _fn_cmds.reverseCurve(self._nm(), ch=False)
        return None

    def rebuild(self, spans, degree=3, keepRange=1, endKnots=0, keepEndPoints=True, keepTangents=True,
                keepControlPoints=False, tolerance=0.01, status=None):
        made = _fn_cmds.rebuildCurve(self._nm(), ch=False, spans=int(spans), degree=int(degree),
                                     keepRange=int(keepRange), endKnots=int(endKnots),
                                     keepEndPoints=bool(keepEndPoints), keepTangents=bool(keepTangents),
                                     keepControlPoints=bool(keepControlPoints), tolerance=float(tolerance),
                                     rebuildType=0)
        _fn_ok(status)
        name = made[0] if isinstance(made, list) else made
        nid = _fn_api("node.find", name=name)
        shape = nid if "shape" in _fn_info(nid)["chain"] else _fn_shape_below(nid, "nurbsCurve")
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()

    def getCV(self, index, point=None, space=MSpace.kObject):
        got = self.cvPosition(index, space)
        if point is None:
            return got
        _copy(point, got)
        return None

    def cv(self, *args):
        _fn_not_implemented("Changing a curve's CVs is not in Aztek yet")

    def cvs(self, *args):
        _fn_not_implemented("Changing a curve's CVs is not in Aztek yet")

    def setKnot(self, *args):
        _fn_not_implemented("Changing a curve's knots is not in Aztek yet")

    def setKnots(self, *args):
        _fn_not_implemented("Changing a curve's knots is not in Aztek yet")

    def removeKnot(self, *args):
        _fn_not_implemented("Removing a curve's knot is not in Aztek yet")


# ---------------------------------------------------------------------------------------------------------------------
# NURBS surfaces


_FN_SURFACE_UV = {}


def _fn_surface_uv(fn):
    d = _FN_SURFACE_UV.get(fn._id())
    if d is None:
        d = _FN_SURFACE_UV[fn._id()] = {"uv": [], "assigned": []}
    return d


class MFnNurbsSurface(MFnDagNode):
    """A NURBS surface: its CVs, knots, UV table, trim queries and copies."""

    kInvalid = 0
    kOpen = 1
    kClosed = 2
    kPeriodic = 3
    kLast = 4
    kInvalidBoundary = 0
    kOuter = 1
    kInner = 2
    kSegment = 3
    kClosedSegment = 4
    kPointTolerance = 1e-3

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fn_fail()
            if not path.hasFn(MFn.kNurbsSurface):
                _fn_fail()
            self._path = path
            self._obj = path.node()
            return None
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kNurbsSurface):
            _fn_fail()
        self._obj = MObject(obj)
        self._path = None
        return None

    def _d(self):
        return _fn_api("surface.data", id=self._id())

    def _eval(self, what, u=0.0, v=0.0, **more):
        return _fn_api("surface.eval", id=self._id(), what=what, u=float(u), v=float(v), **more)

    def _world(self, space):
        return MMatrix(_fn_api("dag.matrices", id=self._id())["world"]) if space == MSpace.kWorld else None

    def numCVsInU(self, status=None):
        _fn_ok(status)
        return self._d()["numU"]

    def numCVsInV(self, status=None):
        _fn_ok(status)
        return self._d()["numV"]

    def numSpansInU(self, status=None):
        _fn_ok(status)
        return self._d()["spansU"]

    def numSpansInV(self, status=None):
        _fn_ok(status)
        return self._d()["spansV"]

    def degreeInU(self, status=None):
        _fn_ok(status)
        return self._d()["degreeU"]

    def degreeInV(self, status=None):
        _fn_ok(status)
        return self._d()["degreeV"]

    def degreeU(self, status=None):
        return self.degreeInU(status)

    def degreeV(self, status=None):
        return self.degreeInV(status)

    def formInU(self, status=None):
        _fn_ok(status)
        return self._d()["formU"] + 1

    def formInV(self, status=None):
        _fn_ok(status)
        return self._d()["formV"] + 1

    def numKnotsInU(self, status=None):
        _fn_ok(status)
        return len(self._d()["knotsU"])

    def numKnotsInV(self, status=None):
        _fn_ok(status)
        return len(self._d()["knotsV"])

    def knotDomainInU(self, start=None, end=None, status=None):
        d = self._d()["domain"]
        if start is None:
            return (d[0], d[1])
        _fn_out(start, d[0])
        _fn_out(end, d[1])
        return None

    def knotDomainInV(self, start=None, end=None, status=None):
        d = self._d()["domain"]
        if start is None:
            return (d[2], d[3])
        _fn_out(start, d[2])
        _fn_out(end, d[3])
        return None

    def isTrimmedSurface(self, status=None):
        _fn_ok(status)
        return bool(self._d()["trimmed"])

    def numPatchesInU(self, status=None):
        _fn_ok(status)
        return self._d()["spansU"]

    def numPatchesInV(self, status=None):
        _fn_ok(status)
        return self._d()["spansV"]

    def numPatches(self, status=None):
        _fn_ok(status)
        d = self._d()
        return d["spansU"] * d["spansV"]

    def knotsInU(self, out=None):
        got = MDoubleArray(self._d()["knotsU"])
        if out is None:
            return got
        _fn_fill_list(out, got)
        return None

    def knotsInV(self, out=None):
        got = MDoubleArray(self._d()["knotsV"])
        if out is None:
            return got
        _fn_fill_list(out, got)
        return None

    def getKnotsInU(self, out, status=None):
        _fn_ok(status)
        return self.knotsInU(out)

    def getKnotsInV(self, out, status=None):
        _fn_ok(status)
        return self.knotsInV(out)

    def knotInU(self, index):
        return self._d()["knotsU"][int(index)]

    def knotInV(self, index):
        return self._d()["knotsV"][int(index)]

    def getKnotDomain(self, su, eu, sv, ev, status=None):
        _fn_ok(status)
        d = self._d()["domain"]
        _fn_out(su, d[0])
        _fn_out(eu, d[1])
        _fn_out(sv, d[2])
        _fn_out(ev, d[3])
        return None

    def cvPositions(self, space=MSpace.kObject):
        c = self._d()["cvs"]
        w = self._world(space)
        out = MPointArray()
        for i in range(0, len(c) - 2, 3):
            p = MPoint(c[i], c[i + 1], c[i + 2])
            out.append(p * w if w is not None else p)
        return out

    def cvPosition(self, uIndex, vIndex, space=MSpace.kObject):
        d = self._d()
        if not (0 <= uIndex < d["numU"] and 0 <= vIndex < d["numV"]):
            _fn_fail("(kInvalidParameter): CV index out of range")
        k = (int(uIndex) * d["numV"] + int(vIndex)) * 3
        c = d["cvs"]
        p = MPoint(c[k], c[k + 1], c[k + 2])
        w = self._world(space)
        return p * w if w is not None else p

    def getCV(self, uIndex, vIndex, out, space=MSpace.kObject, status=None):
        _fn_ok(status)
        _copy(out, self.cvPosition(uIndex, vIndex, space))
        return None

    def getCVs(self, out, space=MSpace.kObject, status=None):
        if type(out).__name__ not in ("MPointArray", "MFloatPointArray"):
            _fn_fail("(kInvalidParameter): getCVs needs a point array")
        _fn_ok(status)
        _fn_fill_points(out, self.cvPositions(space))
        return None

    def getPointAtParam(self, uParam, vParam, space=MSpace.kObject):
        p = MPoint(self._eval("point", uParam, vParam))
        w = self._world(space)
        return p * w if w is not None else p

    def normal(self, uParam, vParam, space=MSpace.kObject):
        n = MVector(self._eval("normal", uParam, vParam))
        w = self._world(space)
        return (n * w.inverse().transpose()).normal() if w is not None else n

    def getDerivativesAtParam(self, uParam, vParam, space=MSpace.kObject, secondOrder=False):
        d = self._eval("derivatives", uParam, vParam)
        p, du, dv = MPoint(d["point"]), MVector(d["du"]), MVector(d["dv"])
        w = self._world(space)
        if w is not None:
            p, du, dv = p * w, du * w, dv * w
        if secondOrder:
            return (p, du, dv, MVector(), MVector(), MVector())
        return (p, du, dv)

    def getDerivativesAtParm(self, uParam, vParam, pos, dU, dV, space=MSpace.kObject, dUU=None, dVV=None, dUV=None):
        p, du, dv, uu, vv, uv = self.getDerivativesAtParam(uParam, vParam, space, True)
        _copy(pos, p)
        _copy(dU, du)
        _copy(dV, dv)
        if dUU is not None:
            _copy(dUU, uu)
        if dVV is not None:
            _copy(dVV, vv)
        if dUV is not None:
            _copy(dUV, uv)
        return None

    def tangents(self, uParam, vParam, space=MSpace.kObject):
        _, du, dv = self.getDerivativesAtParam(uParam, vParam, space)
        return (du.normal(), dv.normal())

    def getTangents(self, uParam, vParam, uOut, vOut, space=MSpace.kObject, status=None):
        _fn_ok(status)
        du, dv = self.tangents(uParam, vParam, space)
        _copy(uOut, du)
        _copy(vOut, dv)
        return None

    def closestPoint(self, testPoint, uStart=None, vStart=None, ignoreTrimBoundaries=False,
                     tolerance=kPointTolerance, space=MSpace.kObject):
        w = self._world(space)
        local = MPoint(testPoint) * w.inverse() if w is not None else MPoint(testPoint)
        r = self._eval("closest", point=[local.x, local.y, local.z])
        p = MPoint(r["point"])
        return (p * w if w is not None else p, r["u"], r["v"])

    def getParamAtPoint(self, point, ignoreTrimBoundaries=False, tolerance=kPointTolerance, space=MSpace.kObject):
        p, u, v = self.closestPoint(point, None, None, ignoreTrimBoundaries, tolerance, space)
        if p.distanceTo(MPoint(point)) > max(tolerance, 1e-6):
            _fn_fail(status="kFailure", message="(kFailure): The point is not on the surface")
        return (u, v)

    def isPointOnSurface(self, point, tolerance=kPointTolerance, space=MSpace.kObject):
        p, _, _ = self.closestPoint(point, None, None, False, tolerance, space)
        return p.distanceTo(MPoint(point)) <= tolerance

    def distanceToPoint(self, point, space=MSpace.kObject):
        p, _, _ = self.closestPoint(point, None, None, False, self.kPointTolerance, space)
        return p.distanceTo(MPoint(point))

    def isParamOnSurface(self, uParam, vParam):
        d = self._d()["domain"]
        return d[0] <= uParam <= d[1] and d[2] <= vParam <= d[3]

    def area(self, space=MSpace.kObject, tolerance=kPointTolerance):
        return float(self._eval("area"))

    def hasHistoryOnCreate(self, status=None):
        _fn_ok(status)
        try:
            return bool(_fn_cmds.listHistory(self._nm()))
        except RuntimeError:
            return False

    # Knot and shape queries

    def isBezier(self, status=None):
        _fn_ok(status)
        d = self._d()
        return d["numU"] == d["degreeU"] + 1 and d["numV"] == d["degreeV"] + 1

    def isUniform(self, status=None):
        _fn_ok(status)
        d = self._d()
        for knots in (d["knotsU"], d["knotsV"]):
            inner = knots[1:-1]
            if len(inner) > 1:
                steps = [b - a for a, b in zip(inner, inner[1:])]
                if any(abs(s - steps[0]) > 1e-9 for s in steps):
                    return False
        return True

    def isKnotU(self, param, status=None):
        _fn_ok(status)
        return any(abs(k - param) <= 1e-9 for k in self._d()["knotsU"])

    def isKnotV(self, param, status=None):
        _fn_ok(status)
        return any(abs(k - param) <= 1e-9 for k in self._d()["knotsV"])

    def numNonZeroSpansInU(self, status=None):
        _fn_ok(status)
        k = self._d()["knotsU"]
        return sum(1 for a, b in zip(k, k[1:]) if b - a > 1e-12)

    def numNonZeroSpansInV(self, status=None):
        _fn_ok(status)
        k = self._d()["knotsV"]
        return sum(1 for a, b in zip(k, k[1:]) if b - a > 1e-12)

    def isFoldedOnBispan(self, status=None):
        _fn_ok(status)
        return False

    def isPointInTrimmedRegion(self, u, v, status=None):
        _fn_ok(status)
        return False

    def numRegions(self, status=None):
        _fn_ok(status)
        return 1

    def numBoundaries(self, region, status=None):
        _fn_ok(status)
        return 0

    def numEdges(self, region, boundary, status=None):
        _fn_ok(status)
        return 0

    def boundaryType(self, region, boundary, status=None):
        _fn_ok(status)
        return self.kInvalidBoundary

    def isFlipNorm(self, region, status=None):
        _fn_ok(status)
        return False

    def edge(self, *args):
        return MObjectArray()

    def getTrimBoundaries(self, result, region, paramEdge=True, status=None):
        _fn_ok(status)
        _fn_fill_list(result, [])
        return None

    # CV and UV component objects

    def cv(self, indexU, indexV, status=None):
        _fn_ok(status)
        d = self._d()
        if not (0 <= indexU < d["numU"] and 0 <= indexV < d["numV"]):
            _fn_fail("(kInvalidParameter): The CV index is out of range")
        return _fn_component(MFn.kSurfaceCVComponent, {"u": int(indexU), "v": int(indexV), "cv": True})

    def cvsInU(self, start, end, row, status=None):
        _fn_ok(status)
        d = self._d()
        if not (0 <= start <= end < d["numU"] and 0 <= row < d["numV"]):
            _fn_fail("(kInvalidParameter): The CV range is out of range")
        return _fn_component(MFn.kSurfaceCVComponent, {"u0": int(start), "u1": int(end), "v": int(row), "row": "v"})

    def cvsInV(self, start, end, row, status=None):
        _fn_ok(status)
        d = self._d()
        if not (0 <= start <= end < d["numV"] and 0 <= row < d["numU"]):
            _fn_fail("(kInvalidParameter): The CV range is out of range")
        return _fn_component(MFn.kSurfaceCVComponent, {"v0": int(start), "v1": int(end), "u": int(row), "row": "u"})

    def getDataObject(self, status=None):
        _fn_ok(status)
        return self.object()

    def _uv(self):
        return _fn_surface_uv(self)

    def numUVs(self, status=None):
        _fn_ok(status)
        return len(self._uv()["uv"])

    def setUVs(self, uArray, vArray, status=None):
        _fn_ok(status)
        us, vs = list(uArray), list(vArray)
        if len(us) != len(vs):
            _fn_fail("(kInvalidParameter): The U and V arrays differ in length")
        self._uv()["uv"] = [(float(u), float(v)) for u, v in zip(us, vs)]
        return None

    def getUVs(self, uArray, vArray, status=None):
        _fn_ok(status)
        uv = self._uv()["uv"]
        _fn_fill_list(uArray, [p[0] for p in uv])
        _fn_fill_list(vArray, [p[1] for p in uv])
        return None

    def setUV(self, uvId, u, v, status=None):
        _fn_ok(status)
        uv = self._uv()["uv"]
        i = int(uvId)
        if i < 0:
            _fn_fail("(kInvalidParameter): The UV index is out of range")
        while len(uv) <= i:
            uv.append((0.0, 0.0))
        uv[i] = (float(u), float(v))
        return None

    def getUV(self, uvId, uOut, vOut, status=None):
        _fn_ok(status)
        uv = self._uv()["uv"]
        i = int(uvId)
        if not 0 <= i < len(uv):
            _fn_fail("(kInvalidParameter): The UV index is out of range")
        _fn_out(uOut, uv[i][0])
        _fn_out(vOut, uv[i][1])
        return None

    def clearUVs(self):
        d = self._uv()
        d["uv"], d["assigned"] = [], []
        return None

    def assignUV(self, patchId, corner, uvId):
        d = self._d()
        patches = d["spansU"] * d["spansV"]
        if not (0 <= patchId < patches and 0 <= corner < 4):
            _fn_fail("(kInvalidParameter): The patch or corner index is out of range")
        uvs = self._uv()
        while len(uvs["assigned"]) <= patchId * 4 + corner:
            uvs["assigned"].append(0)
        uvs["assigned"][patchId * 4 + corner] = int(uvId)
        return None

    def assignUVs(self, counts, ids):
        per = [int(x) for x in counts]
        flat = [int(x) for x in ids]
        if sum(per) > len(flat):
            _fn_fail("(kInvalidParameter): The UV id array is shorter than the counts")
        self._uv()["assigned"] = flat[:sum(per)]
        return None

    def getAssignedUVs(self, counts, ids, status=None):
        _fn_ok(status)
        d = self._d()
        n = d["spansU"] * d["spansV"]
        uv = self._uv()
        assigned = list(uv["assigned"]) or list(range(n * 4))
        _fn_fill_indices(counts, [4] * n)
        _fn_fill_indices(ids, assigned[:n * 4])
        return None

    def _patch_uv_ids(self, patchId):
        d = self._d()
        n = d["spansU"] * d["spansV"]
        if not 0 <= patchId < n:
            _fn_fail("(kInvalidParameter): The patch index is out of range")
        uv = self._uv()
        ids = uv["assigned"][patchId * 4:patchId * 4 + 4] if uv["assigned"] else []
        if len(ids) < 4:
            ids = list(range(patchId * 4, patchId * 4 + 4))
        return ids

    def getPatchUV(self, patchId, corner, uOut, vOut, status=None):
        _fn_ok(status)
        if not 0 <= corner < 4:
            _fn_fail("(kInvalidParameter): The corner index is out of range")
        uv = self._uv()["uv"]
        uvId = self._patch_uv_ids(patchId)[corner]
        if not 0 <= uvId < len(uv):
            _fn_fail(status="kFailure", message="(kFailure): The patch has no UV values")
        _fn_out(uOut, uv[uvId][0])
        _fn_out(vOut, uv[uvId][1])
        return None

    def getPatchUVid(self, patchId, corner, out, status=None):
        _fn_ok(status)
        if not 0 <= corner < 4:
            _fn_fail("(kInvalidParameter): The corner index is out of range")
        _fn_out(out, self._patch_uv_ids(patchId)[corner])
        return None

    def getPatchUVs(self, patchId, uArray, vArray, status=None):
        _fn_ok(status)
        uv = self._uv()["uv"]
        ids = self._patch_uv_ids(patchId)
        _fn_fill_list(uArray, [uv[i][0] if i < len(uv) else 0.0 for i in ids])
        _fn_fill_list(vArray, [uv[i][1] if i < len(uv) else 0.0 for i in ids])
        return None

    def getPatchUV_(self, *args):
        return self.getPatchUV(*args)

    def copy(self, source, parentOrOwner=None, status=None):
        _fn_ok(status)
        name = source._nm() if isinstance(source, MFnNurbsSurface) else _fn_info(_fn_node_id(source))["path"]
        made = _fn_cmds.duplicate(name)
        if not made:
            _fn_fail(status="kFailure", message="(kFailure): The surface could not be copied")
        target = made[0]
        if parentOrOwner is not None and not parentOrOwner.isNull():
            _fn_cmds.parent(target, _fn_info(_fn_node_id(parentOrOwner))["path"])
        nid = _fn_api("node.find", name=target)
        self._obj = _fn_node(_fn_shape_below(nid, "nurbsSurface"))
        self._path = None
        return self.object()

    def getConnectedShaders(self, instanceNumber, shaders=None, indices=None, status=None):
        _fn_ok(status)
        found = _fn_cmds.listConnections(self._nm(), type="shadingEngine") or []
        objs = MObjectArray([_fn_node(_fn_api("node.find", name=s)) for s in dict.fromkeys(found)])
        idx = MIntArray([0] * len(objs))
        if shaders is None:
            return (objs, idx)
        shaders[:] = list(objs)
        if indices is not None:
            _fn_fill_indices(indices, idx)
        return None

    def intersect(self, rayStart, along, uOut, vOut, dataOut, tolerance=1e-3, space=MSpace.kObject,
                  calculateDistance=False, distance=None, calculateExactHit=False, wasExactHit=None, status=None):
        _fn_ok(status)
        _fn_out(uOut, 0.0)
        _fn_out(vOut, 0.0)
        _copy(dataOut, MPoint())
        if calculateDistance and distance is not None:
            _fn_out(distance, 0.0)
        if calculateExactHit and wasExactHit is not None:
            _fn_out(wasExactHit, 0)
        return False

    def tesselate(self, parms=None, parentOrOwner=None, status=None):
        _fn_ok(status)
        made = _fn_cmds.nurbsToPoly(self._nm())
        if not made:
            _fn_fail(status="kFailure", message="(kFailure): The surface could not be tessellated")
        if parentOrOwner is not None and not parentOrOwner.isNull():
            _fn_cmds.parent(made[0], _fn_info(_fn_node_id(parentOrOwner))["path"])
        shapes = _fn_cmds.listRelatives(made[0], shapes=True) or []
        target = shapes[0] if shapes else made[-1]
        return _fn_node(_fn_shape_below(_fn_api("node.find", name=target), "mesh"))

    def projectCurve(self, curve, direction=None, constructionHistory=False):
        name = curve._nm() if isinstance(curve, MFnNurbsCurve) else _fn_info(_fn_node_id(curve))["path"]
        kw = {"ch": bool(constructionHistory)}
        if direction is None:
            kw["un"] = True
        else:
            kw["d"] = (direction.x, direction.y, direction.z)
        _fn_cmds.projectCurve(name, self._nm(), **kw)
        return None

    def updateSurface(self):
        return None

    def setCV(self, *args):
        _fn_not_implemented("Changing a surface's CVs is not in Aztek yet")

    def setCVs(self, *args):
        _fn_not_implemented("Changing a surface's CVs is not in Aztek yet")

    def setKnotInU(self, *args):
        _fn_not_implemented("Changing a surface's knots is not in Aztek yet")

    def setKnotInV(self, *args):
        _fn_not_implemented("Changing a surface's knots is not in Aztek yet")

    def setKnotsInU(self, *args):
        _fn_not_implemented("Changing a surface's knots is not in Aztek yet")

    def setKnotsInV(self, *args):
        _fn_not_implemented("Changing a surface's knots is not in Aztek yet")

    def removeKnotInU(self, *args):
        _fn_not_implemented("Removing a surface's knots is not in Aztek yet")

    def removeKnotInV(self, *args):
        _fn_not_implemented("Removing a surface's knots is not in Aztek yet")

    def removeOneKnotInU(self, *args):
        _fn_not_implemented("Removing a surface's knots is not in Aztek yet")

    def removeOneKnotInV(self, *args):
        _fn_not_implemented("Removing a surface's knots is not in Aztek yet")

    def trim(self, *args):
        _fn_not_implemented("Trimming a surface is not in Aztek yet")

    def trimWithBoundaries(self, *args):
        _fn_not_implemented("Trimming a surface from boundary objects is not in Aztek yet")


# ---------------------------------------------------------------------------------------------------------------------
# Subdivision surfaces and their packed component names


def _fn_subd_matrix(node_id):
    m = MMatrix(_fn_api("dag.matrices", id=node_id)["world"])
    return list(m._m)


def _fn_subd_parent(node_id):
    p = _fn_info(node_id).get("parent")
    return p or None


_SUBD_MAX_LEVEL = 10


class MFnSubd(MFnDagNode):
    """A subdivision surface over a polygon cage; levels, edits, creases and tessellation."""

    def type(self):
        return MFn.kSubdiv

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fn_fail()
            if not path.hasFn(MFn.kMesh):
                _fn_fail()
            self._path = path
            self._obj = path.node()
            return None
        if isinstance(obj, MObject) and obj.hasFn(MFn.kMesh):
            self._obj = MObject(obj)
            self._path = None
            return None
        _fn_fail()

    def _sid(self):
        if self._obj is not None and self._obj._kind == "node":
            return self._obj._id
        _fn_fail("The subdivision surface has no object")

    def _mesh(self):
        return MFnMesh(_fn_node(self._sid()))

    def _read_base(self):
        m = self._mesh()
        pts = m.getPoints()
        counts, conn = m.getVertices()
        verts = [[float(p.x), float(p.y), float(p.z)] for p in pts]
        faces, at = [], 0
        for c in counts:
            c = int(c)
            faces.append([int(i) for i in conn[at:at + c]])
            at += c
        return verts, faces

    def _state(self):
        sid = self._sid()
        st = _subd_state(sid)
        verts, faces = self._read_base()
        sig = (len(verts), len(faces), tuple(len(f) for f in faces))
        if st["sig"] != sig:
            base = {"verts": verts, "faces": faces,
                    "parent_v": [("v", i) for i in range(len(verts))],
                    "face_parent": [("f", i) for i in range(len(faces))],
                    "corner_face": [f for f, face in enumerate(faces) for _ in face],
                    "edges": None}
            st.update({"sig": sig, "base": base, "levels": [base], "max_level": 0})
        else:
            st["levels"][0]["verts"] = verts
            st["levels"][0]["faces"] = faces
            st["levels"][0]["edges"] = None
            st["levels"][0]["edge_key"] = None
        _subd_layout(st)
        return st

    def _level(self, level):
        st = self._state()
        if not _subd_ensure(st, int(level)):
            _fn_fail("Subdivision level %d is outside 0..%d" % (level, _SUBD_MAX_LEVEL))
        return st

    def _to_space(self, p, space):
        if space == MSpace.kWorld:
            a = _fn_subd_matrix(self._sid())
            return MPoint(p[0] * a[0] + p[1] * a[4] + p[2] * a[8] + a[12],
                          p[0] * a[1] + p[1] * a[5] + p[2] * a[9] + a[13],
                          p[0] * a[2] + p[1] * a[6] + p[2] * a[10] + a[14], 1.0)
        return MPoint(p[0], p[1], p[2], 1.0)

    def _vector_space(self, v, space):
        if space == MSpace.kWorld:
            a = _fn_subd_matrix(self._sid())
            return MVector(v[0] * a[0] + v[1] * a[4] + v[2] * a[8],
                           v[0] * a[1] + v[1] * a[5] + v[2] * a[9],
                           v[0] * a[2] + v[1] * a[6] + v[2] * a[10])
        return MVector(v[0], v[1], v[2])

    def _from_space(self, point, space):
        if isinstance(point, _Ptr):
            p = list(point.v[:3])
        elif isinstance(point, (list, tuple)):
            p = [float(point[0]), float(point[1]), float(point[2])]
        else:
            p = [float(point.x), float(point.y), float(point.z)]
        if space == MSpace.kWorld:
            m = MMatrix(_fn_subd_matrix(self._sid())).inverse()
            return [p[0] * m._m[0] + p[1] * m._m[4] + p[2] * m._m[8] + m._m[12],
                    p[0] * m._m[1] + p[1] * m._m[5] + p[2] * m._m[9] + m._m[13],
                    p[0] * m._m[2] + p[1] * m._m[6] + p[2] * m._m[10] + m._m[14]]
        return p

    def _position(self, gid, edit=True):
        st = self._state()
        level, index = _subd_find_level(st, int(gid))
        if level is None:
            _fn_fail("%d is not a vertex id" % gid)
        p = st["levels"][level]["verts"][index]
        if edit and gid in st["edits"]:
            p = _subd_add(p, st["edits"][gid])
        return p

    def createBaseMesh(self, reverseNormal, numVertices, numPolygons, vertexArray, polygonCounts, polygonConnects,
                       parentOrOwner=None, ret=None):
        pts = [[float(p[0]), float(p[1]), float(p[2])] for p in vertexArray]
        counts = [int(c) for c in polygonCounts]
        conn = [int(i) for i in polygonConnects]
        faces, at = [], 0
        for c in counts:
            face = conn[at:at + c]
            if reverseNormal:
                face.reverse()
            faces.append(face)
            at += c
        if at != len(conn):
            _fn_fail("polygonCounts and polygonConnects don't agree")
        mesh = MFnMesh()
        made = mesh.create([(p[0], p[1], p[2]) for p in pts], counts,
                           [i for f in faces for i in f] if reverseNormal else conn)
        path = _fn_path(made._id)
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        shape = path.node()
        if parentOrOwner is not None and isinstance(parentOrOwner, MObject) and not parentOrOwner.isNull() and parentOrOwner._kind == "node":
            _fn_cmds.parent(path.fullPathName(), _fn_path(parentOrOwner._id).fullPathName(), relative=True)
        self._obj, self._path = shape, None
        self._state()
        return MObject(shape)

    def copy(self, source, parentOrOwner=None, ret=None):
        src = source._obj if isinstance(source, MFnSubd) else source
        if not isinstance(src, MObject):
            _fn_fail()
        m = MFnMesh(MObject(src))
        pts = m.getPoints()
        counts, conn = m.getVertices()
        made = MFnMesh().create([(p.x, p.y, p.z) for p in pts], list(counts), list(conn))
        path = _fn_path(made._id)
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        if parentOrOwner is not None and isinstance(parentOrOwner, MObject) and not parentOrOwner.isNull():
            _fn_cmds.parent(path.fullPathName(), _fn_path(parentOrOwner._id).fullPathName(), relative=True)
        return MObject(path.node())

    def collapse(self, level, makeNewNodeInvisible, ret=None):
        made = self.tesselate(True, int(level), 1, None, ret)
        if makeNewNodeInvisible:
            _fn_cmds.setAttr(_fn_path(made._id).fullPathName() + ".visibility", False)
        return made

    def _rebuild(self, verts, faces):
        sid = self._sid()
        old_path = _fn_path(sid).fullPathName()
        parent = _fn_subd_parent(sid)
        counts = [len(f) for f in faces]
        conn = [i for f in faces for i in f]
        made = MFnMesh().create([(p[0], p[1], p[2]) for p in verts], counts, conn)
        path = _fn_path(made._id)
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        new_shape = path.node()
        leaf = old_path.rsplit("|", 1)[-1]
        if parent:
            _fn_cmds.parent(path.fullPathName(), _fn_path(parent).fullPathName(), shape=True, relative=True)
        try:
            _fn_cmds.delete(old_path)
        except Exception:
            pass
        try:
            _fn_cmds.rename(_fn_path(new_shape._id).fullPathName(), leaf)
        except Exception:
            pass
        self._obj, self._path = new_shape, None
        _SUBD.pop(sid, None)
        return MObject(new_shape)

    def vertexBaseMeshAdd(self, x, y, z, ret=None):
        verts, faces = self._read_base()
        verts.append([float(x), float(y), float(z)])
        self._rebuild(verts, faces)
        return len(verts) - 1

    def vertexBaseMeshAddWithIndex(self, x, y, z, index):
        verts, faces = self._read_base()
        i = int(index)
        if i < 0:
            _fn_fail()
        while len(verts) <= i:
            verts.append([0.0, 0.0, 0.0])
        verts[i] = [float(x), float(y), float(z)]
        self._rebuild(verts, faces)
        return MStatus.kSuccess

    def polygonBaseMeshAdd(self, vertexCount, vertexIds, ret=None):
        verts, faces = self._read_base()
        ids = [int(i) for i in vertexIds]
        if len(ids) != int(vertexCount) or any(i < 0 or i >= len(verts) for i in ids):
            _fn_fail()
        faces.append(ids)
        self._rebuild(verts, faces)
        return len(faces) - 1

    def polygonBaseMeshAddWithUVs(self, vertexCount, vertexIds, uValues, vValues, ret=None):
        pid = self.polygonBaseMeshAdd(vertexCount, vertexIds)
        st = self._state()
        st["uv"][pid] = ([float(v) for v in uValues], [float(v) for v in vValues])
        st["use_uv"].add(pid)
        return pid

    def editsPending(self, ret=None):
        return len(self._state()["edits"])

    def editsUpdateAll(self, ret=None):
        st = self._state()
        for gid, off in list(st["edits"].items()):
            level, index = _subd_find_level(st, gid)
            if level == 0:
                st["levels"][0]["verts"][index] = _subd_add(st["levels"][0]["verts"][index], off)
        st["edits"].clear()
        self._mesh().setPoints([MPoint(p[0], p[1], p[2]) for p in st["levels"][0]["verts"]])

    def levelMaxCurrent(self, ret=None):
        return self._state()["max_level"]

    def levelMaxAllowed(self, ret=None):
        return _SUBD_MAX_LEVEL

    def levelFullySubdivideTo(self, level, ret=None):
        self._level(int(level))

    def vertexCount(self, level=0, ret=None):
        st = self._level(int(level))
        return len(st["levels"][int(level)]["verts"])

    def vertexIdFromBaseVertexIndex(self, baseVertexIndex, ret=None):
        st = self._state()
        i = int(baseVertexIndex)
        if i < 0 or i >= len(st["levels"][0]["verts"]):
            _fn_fail()
        return i

    def vertexBaseIndexFromVertexId(self, vertexId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertexId))
        return index if level == 0 else -1

    def vertexEditsGetAllNonBase(self, vertexIds, edits, space=MSpace.kObject):
        st = self._state()
        ids = [gid for gid in sorted(st["edits"]) if (_subd_find_level(st, gid)[0] or 0) > 0]
        _arr_fill(vertexIds, ids)
        _arr_fill(edits, [self._vector_space(st["edits"][gid], space) for gid in ids])
        return MStatus.kSuccess

    def vertexEditsSetAllNonBase(self, vertexIds, edits, space=MSpace.kObject):
        st = self._state()
        for gid, e in zip(vertexIds, edits):
            st["edits"][int(gid)] = self._from_space(e, space)
        return MStatus.kSuccess

    def vertexEditsClearAllNonBase(self):
        st = self._state()
        for gid in [g for g in st["edits"] if (_subd_find_level(st, g)[0] or 0) > 0]:
            del st["edits"][gid]
        return MStatus.kSuccess

    def vertexPositionGet(self, vertId, position, space=MSpace.kObject):
        _copy(position, self._to_space(self._position(vertId, True), space))
        return MStatus.kSuccess

    def vertexEditGet(self, vertId, edit, space=MSpace.kObject):
        st = self._state()
        off = st["edits"].get(int(vertId), [0.0, 0.0, 0.0])
        _copy(edit, self._vector_space(off, space))
        return MStatus.kSuccess

    def vertexPositionGetNoEdit(self, vertId, position, space=MSpace.kObject):
        _copy(position, self._to_space(self._position(vertId, False), space))
        return MStatus.kSuccess

    def vertexPositionSet(self, vertId, position, updateEdits, space=MSpace.kObject):
        st = self._state()
        gid = int(vertId)
        level, index = _subd_find_level(st, gid)
        if level is None:
            _fn_fail()
        p = self._from_space(position, space)
        base = st["levels"][level]["verts"][index]
        if updateEdits:
            off = [p[0] - base[0], p[1] - base[1], p[2] - base[2]]
            if abs(off[0]) + abs(off[1]) + abs(off[2]) < 1e-15:
                st["edits"].pop(gid, None)
            else:
                st["edits"][gid] = off
            if level == 0:
                self._mesh().setPoint(index, MPoint(p[0], p[1], p[2]), MSpace.kObject)
                st["edits"].pop(gid, None)
                st["levels"][0]["verts"][index] = p
        else:
            if level != 0:
                _fn_fail("Only base vertices have a base position")
            st["edits"].pop(gid, None)
            st["levels"][0]["verts"][index] = p
            self._mesh().setPoint(index, MPoint(p[0], p[1], p[2]), MSpace.kObject)
        return MStatus.kSuccess

    def vertexEditSet(self, vertId, edit, updateEdits, space=MSpace.kObject):
        st = self._state()
        gid = int(vertId)
        level, index = _subd_find_level(st, gid)
        if level is None or level == 0:
            _fn_fail("A base vertex has no separate edit")
        st["edits"][gid] = self._from_space(edit, space)
        return MStatus.kSuccess

    def vertexBaseMeshGet(self, positions, space=MSpace.kObject):
        verts, _ = self._read_base()
        _arr_fill(positions, [self._to_space(p, space) for p in verts])
        return MStatus.kSuccess

    def vertexBaseMeshSet(self, positions, space=MSpace.kObject):
        st = self._state()
        verts = [self._from_space(p, space) for p in positions]
        if len(verts) != len(st["levels"][0]["verts"]):
            _fn_fail("The base mesh has %d vertices" % len(st["levels"][0]["verts"]))
        self._mesh().setPoints([MPoint(p[0], p[1], p[2]) for p in verts])
        st["levels"][0]["verts"] = verts
        return MStatus.kSuccess

    def vertexBaseMeshGetWithId(self, positions, vertexIds, space=MSpace.kObject):
        self.vertexBaseMeshGet(positions, space)
        st = self._state()
        _arr_fill(vertexIds, list(range(len(st["levels"][0]["verts"]))))
        return MStatus.kSuccess

    def vertexBaseMeshSetWithId(self, positions, vertexIds, space=MSpace.kObject):
        ids = [int(i) for i in vertexIds]
        pts = [self._from_space(p, space) for p in positions]
        if len(ids) != len(pts):
            _fn_fail()
        self.vertexBaseMeshSet(pts, MSpace.kObject)
        return MStatus.kSuccess

    def _incident(self, level, index, want):
        faces = [f for f, face in enumerate(level["faces"]) if index in face]
        if want == "faces":
            return faces
        edges = _subd_edges(level)
        return [e for e, (a, b) in enumerate(edges) if a == index or b == index]

    def vertexValence(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fn_fail()
        return len(self._incident(st["levels"][level], index, "edges"))

    def vertexNormal(self, vertId, normal):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fn_fail()
        lv = st["levels"][level]
        n = [0.0, 0.0, 0.0]
        for f in self._incident(lv, index, "faces"):
            n = _subd_add(n, _subd_face_normal(lv["verts"], lv["faces"][f]))
        d = (n[0] ** 2 + n[1] ** 2 + n[2] ** 2) ** 0.5
        _copy(normal, MVector(n[0] / d, n[1] / d, n[2] / d) if d > 1e-12 else MVector(0, 0, 0))
        return MStatus.kSuccess

    def vertexAdjacentVertices(self, vertId, vertList):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fn_fail()
        lv = st["levels"][level]
        edges = _subd_edges(lv)
        out = []
        for e in self._incident(lv, index, "edges"):
            a, b = edges[e]
            other = b if a == index else a
            if other not in out:
                out.append(other)
        _arr_fill(vertList, [_subd_vertex_id(st, level, i) for i in out])
        return MStatus.kSuccess

    def vertexIncidentEdges(self, vertId, edgeList):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fn_fail()
        lv = st["levels"][level]
        _arr_fill(edgeList, [self._global_edge(st, level, e) for e in self._incident(lv, index, "edges")])
        return MStatus.kSuccess

    def _global_edge(self, st, level, index):
        _subd_ensure(st, level)
        return st["edge_offsets"][level] + index

    def _edge_at(self, st, gid):
        for level in range(len(st["edge_offsets"]) - 1):
            if st["edge_offsets"][level] <= gid < st["edge_offsets"][level + 1]:
                return level, gid - st["edge_offsets"][level]
        return None, None

    def _poly_at(self, st, gid):
        for level in range(len(st["poly_offsets"]) - 1):
            if st["poly_offsets"][level] <= gid < st["poly_offsets"][level + 1]:
                return level, gid - st["poly_offsets"][level]
        return None, None

    def vertexIncidentPolygons(self, vertId, polyList):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fn_fail()
        out = [_subd_global_poly(st, level, f) for f in self._incident(st["levels"][level], index, "faces")]
        _arr_fill(polyList, out)
        return MStatus.kSuccess

    def vertexIsBoundary(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            return False
        lv = st["levels"][level]
        around = lv["edge_faces"]
        return any(len(around[e]) == 1 for e in self._incident(lv, index, "edges"))

    def vertexIsValid(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        return level is not None and 0 <= index < len(st["levels"][level]["verts"])

    def vertexIsCreased(self, vertId, ret=None):
        return int(vertId) in self._state()["creased_v"]

    def vertexCreaseRelevant(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            return False
        return self.vertexIsBoundary(vertId) or bool(self._edge_creases_vertex(st, level, index))

    def _edge_creases_vertex(self, st, level, index):
        lv = st["levels"][level]
        edges = _subd_edges(lv)
        for g in st["creased_e"]:
            l2, e = self._edge_at(st, g)
            if l2 == level and index in edges[e]:
                return [True]
        return []

    def vertexSetCrease(self, vertId, creased):
        st = self._state()
        if creased:
            st["creased_v"].add(int(vertId))
        else:
            st["creased_v"].discard(int(vertId))
        return MStatus.kSuccess

    def vertexChildren(self, vertId, children):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None or level + 1 > _SUBD_MAX_LEVEL:
            _arr_fill(children, [])
            return MStatus.kSuccess
        _subd_ensure(st, level + 1)
        nxt = st["levels"][level + 1]
        lv = st["levels"][level]
        out = [i for i, (kind, p) in enumerate(nxt["parent_v"]) if kind == "v" and p == index]
        for e in self._incident(lv, index, "edges"):
            out += [i for i, (kind, p) in enumerate(nxt["parent_v"]) if kind == "e" and p == e]
        for f in self._incident(lv, index, "faces"):
            out += [i for i, (kind, p) in enumerate(nxt["parent_v"]) if kind == "f" and p == f]
        _arr_fill(children, [_subd_vertex_id(st, level + 1, i) for i in out])
        return MStatus.kSuccess

    def creasesGetAll(self, vertexIds, edgeIds):
        st = self._state()
        _arr_fill(vertexIds, sorted(st["creased_v"]))
        _arr_fill(edgeIds, sorted(st["creased_e"]))
        return MStatus.kSuccess

    def creasesSetAll(self, vertexIds, edgeIds):
        st = self._state()
        st["creased_v"] = {int(v) for v in vertexIds}
        st["creased_e"] = {int(e) for e in edgeIds}
        return MStatus.kSuccess

    def creasesClearAll(self):
        st = self._state()
        st["creased_v"].clear()
        st["creased_e"].clear()
        return MStatus.kSuccess

    def updateAllEditsAndCreases(self):
        self.editsUpdateAll()
        return MStatus.kSuccess

    def edgeCount(self, level=0, ret=None):
        st = self._level(int(level))
        return len(_subd_edges(st["levels"][int(level)]))

    def edgeBetween(self, vertex1, vertex2, ret=None):
        st = self._state()
        l1, i1 = _subd_find_level(st, int(vertex1))
        l2, i2 = _subd_find_level(st, int(vertex2))
        if l1 is None or l1 != l2:
            _fn_fail()
        edges = _subd_edges(st["levels"][l1])
        key = (i1, i2) if i1 < i2 else (i2, i1)
        for e, pair in enumerate(edges):
            if pair == key:
                return self._global_edge(st, l1, e)
        _fn_fail("The vertices share no edge")

    def edgeVertices(self, edge, v1, v2):
        st = self._state()
        level, index = self._edge_at(st, int(edge))
        if level is None:
            _fn_fail()
        a, b = _subd_edges(st["levels"][level])[index]
        _fn_out(v1, _subd_vertex_id(st, level, a))
        _fn_out(v2, _subd_vertex_id(st, level, b))
        return MStatus.kSuccess

    def edgeAdjacentPolygon(self, edge, polys):
        st = self._state()
        level, index = self._edge_at(st, int(edge))
        if level is None:
            _fn_fail()
        _arr_fill(polys, [_subd_global_poly(st, level, f) for f in st["levels"][level]["edge_faces"][index]])
        return MStatus.kSuccess

    def edgeIsBoundary(self, edge, ret=None):
        st = self._state()
        level, index = self._edge_at(st, int(edge))
        if level is None:
            return False
        return len(st["levels"][level]["edge_faces"][index]) == 1

    def edgeIsValid(self, edgeId, ret=None):
        st = self._state()
        level, _ = self._edge_at(st, int(edgeId))
        return level is not None

    def edgeIsCreased(self, edgeId, ret=None):
        return int(edgeId) in self._state()["creased_e"]

    def edgeCreaseRelevant(self, edgeId, ret=None):
        return self.edgeIsBoundary(edgeId)

    def edgeSetCrease(self, edgeId, creased):
        st = self._state()
        if creased:
            st["creased_e"].add(int(edgeId))
        else:
            st["creased_e"].discard(int(edgeId))
        return MStatus.kSuccess

    def edgeChildren(self, edgeId, children):
        st = self._state()
        level, index = self._edge_at(st, int(edgeId))
        if level is None or level + 1 > _SUBD_MAX_LEVEL:
            _arr_fill(children, [])
            return MStatus.kSuccess
        _subd_ensure(st, level + 1)
        nxt = st["levels"][level + 1]
        edges = _subd_edges(nxt)
        point = len(st["levels"][level]["verts"]) + index
        out = [e for e, pair in enumerate(edges) if point in pair]
        _arr_fill(children, [self._global_edge(st, level + 1, e) for e in out])
        return MStatus.kSuccess

    def polygonCount(self, level=0, ret=None):
        st = self._level(int(level))
        return len(st["levels"][int(level)]["faces"])

    def polygonCountMaxWithGivenBaseMesh(self, level=1, ret=None):
        st = self._state()
        return len(st["levels"][0]["faces"]) * (4 ** int(level))

    def polygonVertexCount(self, polyId, ret=None):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fn_fail()
        return len(st["levels"][level]["faces"][index])

    def polygonVertices(self, polyId, vertIds):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fn_fail()
        _arr_fill(vertIds, [_subd_vertex_id(st, level, v) for v in st["levels"][level]["faces"][index]])
        return MStatus.kSuccess

    def polygonEdgeCount(self, polyId, ret=None):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fn_fail()
        return len(st["levels"][level]["faces"][index])

    def polygonEdges(self, polyId, edgeIds):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fn_fail()
        lv = st["levels"][level]
        key = lv["edge_key"]
        face = lv["faces"][index]
        out = []
        for k in range(len(face)):
            a, b = face[k], face[(k + 1) % len(face)]
            out.append(self._global_edge(st, level, key[(a, b) if a < b else (b, a)]))
        _arr_fill(edgeIds, out)
        return MStatus.kSuccess

    def polygonIsValid(self, polyId, ret=None):
        st = self._state()
        level, _ = self._poly_at(st, int(polyId))
        return level is not None

    def polygonHasChildren(self, polyId, ret=None):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        return level is not None and level < _SUBD_MAX_LEVEL

    def polygonChildren(self, polyId, children):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None or level + 1 > _SUBD_MAX_LEVEL:
            _arr_fill(children, [])
            return MStatus.kSuccess
        _subd_ensure(st, level + 1)
        out = [f for f, (kind, p) in enumerate(st["levels"][level + 1]["face_parent"]) if kind == "f" and p == index]
        _arr_fill(children, [_subd_global_poly(st, level + 1, f) for f in out])
        return MStatus.kSuccess

    def polygonSubdivide(self, polyId):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None or level + 1 > _SUBD_MAX_LEVEL:
            _fn_fail()
        _subd_ensure(st, level + 1)
        st["max_level"] = max(st["max_level"], level + 1)
        return MStatus.kSuccess

    def polygonSetUseUVs(self, polyId, useThem):
        st = self._state()
        if useThem:
            st["use_uv"].add(int(polyId))
        else:
            st["use_uv"].discard(int(polyId))
        return MStatus.kSuccess

    def polygonHasVertexUVs(self, polyId, ret=None):
        return int(polyId) in self._state()["use_uv"]

    def polygonGetVertexUVs(self, polyId, uValues, vValues):
        st = self._state()
        u, v = st["uv"].get(int(polyId), ([], []))
        _arr_fill(uValues, u)
        _arr_fill(vValues, v)
        return MStatus.kSuccess

    def polygonSetVertexUVs(self, polyId, uValues, vValues):
        st = self._state()
        if len(uValues) != len(vValues):
            _fn_fail()
        st["uv"][int(polyId)] = ([float(u) for u in uValues], [float(v) for v in vValues])
        st["use_uv"].add(int(polyId))
        return MStatus.kSuccess

    def polygonGetCenterUV(self, polyId, u, v):
        st = self._state()
        us, vs = st["uv"].get(int(polyId), ([], []))
        if not us:
            _fn_out(u, 0.0)
            _fn_out(v, 0.0)
        else:
            _fn_out(u, sum(us) / len(us))
            _fn_out(v, sum(vs) / len(vs))
        return MStatus.kSuccess

    def _poly_frame(self, polyId):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fn_fail()
        lv = st["levels"][level]
        face = lv["faces"][index]
        return lv, [lv["verts"][v] for v in face], face

    def _surface_point(self, verts, u, v, normalized):
        n = len(verts)
        if n == 0:
            return [0.0, 0.0, 0.0]
        uu = min(max(u, 0.0), 1.0)
        vv = min(max(v, 0.0), 1.0)
        if n == 4:
            top = _subd_add(verts[0], _subd_add(verts[1], verts[0], -1.0), uu)
            bot = _subd_add(verts[3], _subd_add(verts[2], verts[3], -1.0), uu)
            return _subd_add(top, _subd_add(bot, top, -1.0), vv)
        t = (uu + vv) * 0.5 * (n - 2)
        i = min(int(t), n - 3)
        f = t - i
        a, b, c = verts[0], verts[i + 1], verts[i + 2]
        return _subd_add(_subd_add(a, _subd_add(b, a, -1.0), f), _subd_add(c, a, -1.0), vv)

    def evaluatePosition(self, polyId, u, v, uvNormalized, pos):
        lv, verts, face = self._poly_frame(polyId)
        _copy(pos, MPoint(*self._surface_point(verts, u, v, uvNormalized), 1.0))
        return MStatus.kSuccess

    def evaluateNormal(self, polyId, u, v, uvNormalized, nrml):
        lv, verts, face = self._poly_frame(polyId)
        _copy(nrml, MVector(*_subd_face_normal(verts, list(range(len(verts))))))
        return MStatus.kSuccess

    def evaluatePositionAndNormal(self, polyId, u, v, uvNormalized, pos, nrml):
        self.evaluatePosition(polyId, u, v, uvNormalized, pos)
        self.evaluateNormal(polyId, u, v, uvNormalized, nrml)
        return MStatus.kSuccess

    def getCubicSpline(self, polyId, vertices, ret=None):
        lv, verts, face = self._poly_frame(polyId)
        if len(verts) != 4:
            return False
        out = []
        for row in range(4):
            for col in range(4):
                out.append(MPoint(*self._surface_point(verts, col / 3.0, row / 3.0, True), 1.0))
        if isinstance(vertices, list):
            vertices[:] = out
        else:
            list.clear(vertices)
            list.extend(vertices, out)
        return True

    def getConnectedShaders(self, instanceNumber, shaders, faces, indices):
        found = _fn_cmds.listConnections(_fn_path(self._sid()).fullPathName(), type="shadingEngine") or []
        objs = []
        for s in found:
            sel = MSelectionList()
            sel.add(s)
            objs.append(sel.getDependNode(0))
        _arr_fill(shaders, objs)
        _arr_fill(faces, [0] * len(found))
        _arr_fill(indices, list(range(len(found))))
        return MStatus.kSuccess

    def _new_mesh(self, level, parentOrOwner=None):
        st = self._state()
        if not _subd_ensure(st, int(level)):
            _fn_fail()
        lv = st["levels"][int(level)]
        counts = [len(f) for f in lv["faces"]]
        conn = [i for f in lv["faces"] for i in f]
        made = MFnMesh().create([(p[0], p[1], p[2]) for p in lv["verts"]], counts, conn)
        path = _fn_path(made._id)
        if path.hasFn(MFn.kTransform):
            if parentOrOwner is not None and isinstance(parentOrOwner, MObject) and not parentOrOwner.isNull():
                _fn_cmds.parent(path.fullPathName(), _fn_path(parentOrOwner._id).fullPathName(), relative=True)
            path.extendToShape()
        return MObject(path.node())

    def tesselate(self, uniform, depth, sample, parentOrOwner=None, ret=None):
        return self._new_mesh(int(depth), parentOrOwner)

    def tessellateViaNurbs(self, parentOrOwner=None, ret=None):
        return self._new_mesh(0, parentOrOwner)

    def convertToNurbs(self, newNurbsSurfaces):
        _arr_fill(newNurbsSurfaces, [])
        return MStatus.kFailure

    def updateSubdSurface(self):
        return MStatus.kSuccess


def _fn_subd_parts(value):
    """The five fields of a subdivision-surface component name."""
    v = int(value) & 0xFFFFFFFFFFFFFFFF
    high, low = v >> 32, v & 0xFFFFFFFF
    base = (high >> 8) & 0xFFFFFF
    first = high & 0xFF
    level = (low >> 26) & 0xF
    if level == 0:
        return base, first, level, 0, low
    return base, first, level, (low >> 2) & 0xFFFFFF, low & 3


def _fn_subd_name(base, first, level, path, corner):
    high = ((int(base) & 0xFFFFFF) << 8) | (int(first) & 0xFF)
    low = (int(corner) & 0xFF) | (((int(level) & 0xF) << 24) | (int(path) & 0xFFFFFF)) << 2
    return ((high << 32) | (low & 0xFFFFFFFF)) & 0xFFFFFFFFFFFFFFFF


def _fn_subd_put(dst, value):
    value = int(value) & 0xFFFFFFFFFFFFFFFF
    if dst is None:
        return value
    if isinstance(dst, list):
        if dst:
            dst[0] = value
        else:
            dst.append(value)
        return None
    try:
        _put(dst, value)
    except Exception:
        pass
    return None


class MFnSubdNames:
    """Names of subdivision-surface vertices, edges and faces: one packed 64-bit value."""

    @staticmethod
    def className():
        return "MFnSubdNames"

    @staticmethod
    def base(id):
        return _fn_subd_parts(id)[0]

    @staticmethod
    def first(id):
        return _fn_subd_parts(id)[1]

    @staticmethod
    def level(id):
        return _fn_subd_parts(id)[2]

    @staticmethod
    def path(id):
        return _fn_subd_parts(id)[3]

    @staticmethod
    def corner(id):
        return _fn_subd_parts(id)[4]

    @staticmethod
    def fromMUint64(id, base=None, first=None, level=None, path=None, corner=None):
        b, f, l, p, c = _fn_subd_parts(id)
        if base is None and first is None and level is None and path is None and corner is None:
            return b, f, l, p, c
        _fn_subd_put(base, b)
        _fn_subd_put(first, f)
        _fn_subd_put(level, l)
        _fn_subd_put(path, p)
        _fn_subd_put(corner, c)
        return None

    @staticmethod
    def toMUint64(id=None, base=0, first=0, level=0, path=0, corner=0):
        return _fn_subd_put(id, _fn_subd_name(base, first, level, path, corner))

    @staticmethod
    def baseFaceId(id):
        return _fn_subd_name(_fn_subd_parts(id)[0], 0, 0, 0, 0)

    @staticmethod
    def baseFaceIndex(id):
        return _fn_subd_parts(id)[0]

    @staticmethod
    def baseFaceIndexFromId(id):
        return _fn_subd_parts(id)[0]

    @staticmethod
    def levelOneFaceId(id):
        return int(id) & 0xFFFFFFFF00000000

    @staticmethod
    def levelOneFaceAsLong(id):
        v = int(id) & 0xFFFFFFFF00000000
        return v - 0x10000000000000000 if v & 0x8000000000000000 else v

    @staticmethod
    def levelOneFaceIndexFromId(id):
        return (int(id) >> 32) & 0xFFFFFFFF

    @staticmethod
    def levelOneFaceIdFromLong(one):
        return ((int(one) & 0xFFFFFFFF) << 32) & 0xFFFFFFFFFFFFFFFF

    @staticmethod
    def levelOneFaceIdFromIndex(index):
        return ((int(index) & 0xFFFFFFFF) << 32) & 0xFFFFFFFFFFFFFFFF

    @staticmethod
    def baseFaceIdFromLong(base):
        return _fn_subd_name(int(base) & 0xFFFFFF, 0, 0, 0, 0)

    @staticmethod
    def baseFaceIdFromIndex(index):
        return _fn_subd_name(int(index) & 0xFFFFFF, 0, 0, 0, 0)

    @staticmethod
    def parentFaceId(id):
        base, first, level, path, corner = _fn_subd_parts(id)
        if level <= 0:
            return int(id) & 0xFFFFFFFFFFFFFFFF
        if level == 1:
            return _fn_subd_name(base, 0, 0, 0, 0)
        keep = (0xFFFFFFFF >> ((18 - level) * 2)) if (18 - level) * 2 < 32 else 0
        return _fn_subd_name(base, first, level - 1, path & keep, 0)

    @staticmethod
    def nonBaseFaceVertices(id, vertex1=None, vertex2=None, vertex3=None, vertex4=None):
        base, first, level, path, corner = _fn_subd_parts(id)
        if level < 1:
            _fn_fail("Only a face above level zero has vertices")
        outs = [_fn_subd_name(base, i, level, path, corner) for i in range(4)]
        _fn_subd_put(vertex1, outs[0])
        _fn_subd_put(vertex2, outs[1])
        _fn_subd_put(vertex3, outs[2])
        _fn_subd_put(vertex4, outs[3])
        return None

    @staticmethod
    def nonBaseFaceEdges(id, edge1=None, edge2=None, edge3=None, edge4=None):
        base, first, level, path, corner = _fn_subd_parts(id)
        if level < 1:
            _fn_fail("Only a face above level zero has edges")
        outs = [_fn_subd_name(base, i, level, path, corner) for i in range(4)]
        _fn_subd_put(edge1, outs[0])
        _fn_subd_put(edge2, outs[1])
        _fn_subd_put(edge3, outs[2])
        _fn_subd_put(edge4, outs[3])
        return None

    @staticmethod
    def fromSelectionIndices(id=None, firstIndex=0, secondIndex=0):
        return _fn_subd_put(id, ((int(firstIndex) & 0xFFFFFFFF) << 32) | (int(secondIndex) & 0xFFFFFFFF))

    @staticmethod
    def toSelectionIndices(id, firstIndex=None, secondIndex=None):
        v = int(id) & 0xFFFFFFFFFFFFFFFF
        _fn_subd_put(firstIndex, (v >> 32) & 0xFFFFFFFF)
        _fn_subd_put(secondIndex, v & 0xFFFFFFFF)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Lights


_FN_LIGHT_VALUES = {}


def _fn_light_attr(fn, name, default=0.0):
    try:
        value = _fn_cmds.getAttr(fn._nm() + "." + name)
    except Exception:
        return default
    if isinstance(value, (list, tuple)):
        if value and isinstance(value[0], (list, tuple)):
            value = value[0]
        if name in ("color", "shadowColor", "opticalFXvisibility", "lightIntensity") and len(value) >= 3:
            return (float(value[0]), float(value[1]), float(value[2]))
        if len(value) == 1:
            return value[0]
    return value


def _fn_light_color(fn, name):
    value = _FN_LIGHT_VALUES.get((fn._id(), name)) or _fn_light_attr(fn, name, (0.0, 0.0, 0.0))
    if isinstance(value, (int, float)):
        return MColor(float(value), float(value), float(value), 1.0)
    return MColor(value[0], value[1], value[2], 1.0)


def _fn_light_set(fn, name, value):
    if isinstance(value, (list, tuple)):
        _fn_cmds.setAttr(fn._nm() + "." + name, float(value[0]), float(value[1]), float(value[2]))
    else:
        _fn_cmds.setAttr(fn._nm() + "." + name, value)
    return None


def _fn_light_set_color(fn, name, value):
    return _fn_light_set(fn, name, (value.r, value.g, value.b))


def _fn_light_direction(fn, instance=0, space=MSpace.kWorld, status=None):
    _fn_ok(status)
    if space == MSpace.kObject:
        return MFloatVector(0.0, 0.0, -1.0)
    m = _fn_api("dag.matrices", id=fn._id())["world"]
    if "directional" in str(fn.typeName()):
        d = (-m[8], -m[9], -m[10])
    else:
        d = (-m[12], -m[13], -m[14])
    length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) ** 0.5
    if length == 0.0:
        return MFloatVector(0.0, 0.0, 0.0)
    return MFloatVector(d[0] / length, d[1] / length, d[2] / length)


class MFnLight(MFnDagNode):
    """A light shape's colour, intensity, shadows and output values."""

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fn_fail()
            self._path = path
            self._obj = path.node()
            self._check(self._obj)
            return None
        return MFnDagNode.setObject(self, obj)

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if not obj.hasFn(MFn.kLight):
            _fn_fail()

    def color(self, status=None):
        _fn_ok(status)
        return _fn_light_color(self, "color")

    def setColor(self, col):
        return _fn_light_set_color(self, "color", col)

    def intensity(self, status=None):
        _fn_ok(status)
        return float(_fn_light_attr(self, "intensity", 1.0))

    def setIntensity(self, intens):
        return _fn_light_set(self, "intensity", float(intens))

    def useRayTraceShadows(self, status=None):
        _fn_ok(status)
        return bool(_fn_light_attr(self, "useRayTraceShadows", True))

    def setUseRayTraceShadows(self, value):
        return _fn_light_set(self, "useRayTraceShadows", bool(value))

    def shadowColor(self, status=None):
        _fn_ok(status)
        return _fn_light_color(self, "shadowColor")

    def setShadowColor(self, col):
        return _fn_light_set_color(self, "shadowColor", col)

    def centerOfIllumination(self, status=None):
        _fn_ok(status)
        return float(_fn_light_attr(self, "centerOfIllumination", 5.0))

    def setCenterOfIllumination(self, dist):
        return _fn_light_set(self, "centerOfIllumination", float(dist))

    def numShadowSamples(self, status=None):
        _fn_ok(status)
        return int(_fn_light_attr(self, "shadowRays", 1))

    def setNumShadowSamples(self, count):
        return _fn_light_set(self, "shadowRays", int(count))

    def rayDepthLimit(self, status=None):
        _fn_ok(status)
        return int(_fn_light_attr(self, "rayDepthLimit", 3))

    def setRayDepthLimit(self, limit):
        return _fn_light_set(self, "rayDepthLimit", int(limit))

    def opticalFXvisibility(self, status=None):
        _fn_ok(status)
        return _fn_light_color(self, "opticalFXvisibility")

    def setOpticalFXvisibility(self, visibility):
        _FN_LIGHT_VALUES[(self._id(), "opticalFXvisibility")] = (visibility.r, visibility.g, visibility.b)
        return None

    def lightIntensity(self, status=None):
        _fn_ok(status)
        if str(self.typeName()) == "ambientLight":
            return MColor(0.0, 0.0, 0.0, 1.0)
        c = self.color()
        return MColor(c.r * self.intensity(), c.g * self.intensity(), c.b * self.intensity(), 1.0)

    def lightDirection(self, instance=0, space=MSpace.kWorld, status=None):
        return _fn_light_direction(self, instance, space, status)

    def lightAmbient(self, status=None):
        _fn_ok(status)
        return str(self.typeName()) == "ambientLight"

    def lightDiffuse(self, status=None):
        _fn_ok(status)
        return str(self.typeName()) != "ambientLight"

    def lightSpecular(self, status=None):
        _fn_ok(status)
        return str(self.typeName()) != "ambientLight"


class MFnNonExtendedLight(MFnDagNode):
    """A point, directional, spot or area light's shadow settings on the light node."""

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            obj = path.node()
        if not isinstance(obj, MObject) or obj._kind != "node":
            _fn_fail()
        kind = str(MFnDependencyNode(obj).typeName())
        if "light" not in kind.lower() or "ambient" in kind.lower():
            _fn_fail()
        self._obj, self._path = MObject(obj), None
        return self

    def type(self):
        return MFn.kLight

    def _read(self, name, default=0):
        try:
            return _fn_cmds.getAttr(self._nm() + "." + name)
        except RuntimeError:
            return default

    def _write(self, name, value, kind="double"):
        try:
            _fn_cmds.setAttr(self._nm() + "." + name, value)
        except RuntimeError:
            _fn_cmds.addAttr(self._nm(), longName=name, attributeType=kind, keyable=True)
            _fn_cmds.setAttr(self._nm() + "." + name, value)
        return MStatus.kSuccess

    def shadowRadius(self, status=None):
        return self._read("shadowRadius", 0.0)

    def setShadowRadius(self, value):
        return self._write("shadowRadius", float(value), "double")

    def castSoftShadows(self, status=None):
        return bool(self._read("castSoftShadows", False))

    def setCastSoftShadows(self, value):
        return self._write("castSoftShadows", bool(value), "bool")

    def useDepthMapShadows(self, status=None):
        return bool(self._read("useDepthMapShadows", False))

    def setUseDepthMapShadows(self, value):
        return self._write("useDepthMapShadows", bool(value), "bool")

    def depthMapFilterSize(self, status=None):
        return int(self._read("dmapFilterSize", 1))

    def setDepthMapFilterSize(self, value):
        return self._write("dmapFilterSize", int(value), "long")

    def depthMapResolution(self, status=None):
        return int(self._read("dmapResolution", 512))

    def setDepthMapResolution(self, value):
        return self._write("dmapResolution", int(value), "long")

    def depthMapBias(self, status=None):
        return float(self._read("dmapBias", 0.001))

    def setDepthMapBias(self, value):
        return self._write("dmapBias", float(value), "double")

    def useDepthMapAutoFocus(self, status=None):
        return bool(self._read("useDmapAutoFocus", True))

    def setUseDepthMapAutoFocus(self, value):
        return self._write("useDmapAutoFocus", bool(value), "bool")

    def depthMapWidthFocus(self, status=None):
        return float(self._read("dmapWidthFocus", 100.0))

    def setDepthMapWidthFocus(self, value):
        return self._write("dmapWidthFocus", float(value), "double")

    def depthMapFocus(self, status=None):
        return float(self._read("dmapFocus", 90.0))

    def setDepthMapFocus(self, value):
        return self._write("dmapFocus", float(value), "double")


class MFnDirectionalLight(MFnNonExtendedLight):
    """A directional light's shadow angle and its position switch."""

    kDirectionalLight = 0

    def type(self):
        return MFn.kDirectionalLight

    def create(self, *args):
        parent, want_transform = None, False
        if args and not isinstance(args[0], bool):
            parent = args[0]
            if len(args) > 2:
                want_transform = bool(args[2])
        shape = _fn_light_shape(_fn_cmds.directionalLight())
        _fn_light_parent(shape, parent, want_transform)
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()

    def shadowAngle(self, status=None):
        return float(self._read("lightAngle", 0.0))

    def setShadowAngle(self, value):
        self._write("lightAngle", float(value), "double")
        return MStatus.kSuccess

    def useLightPosition(self, status=None):
        return bool(self._read("useLightPosition", False))

    def setUseLightPosition(self, value):
        self._write("useLightPosition", bool(value), "bool")
        return MStatus.kSuccess


class MFnAreaLight(MFnNonExtendedLight):
    """An area light: the shadow settings of a non-extended light."""

    def type(self):
        return MFn.kAreaLight

    def create(self, *args, **kw):
        parent, want_transform = None, False
        if args and not isinstance(args[0], bool):
            parent = args[0]
            if len(args) > 2:
                want_transform = bool(args[2])
        shape = _fn_light_shape(_fn_cmds.CreateAreaLight())
        _fn_light_parent(shape, parent, want_transform)
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()


class MFnPointLight(MFnNonExtendedLight):
    """A point light."""

    def type(self):
        return MFn.kPointLight

    def create(self, *args):
        parent, want_transform = None, False
        if args and not isinstance(args[0], bool):
            parent = args[0]
            if len(args) > 2:
                want_transform = bool(args[2])
        shape = _fn_light_shape(_fn_cmds.pointLight())
        _fn_light_parent(shape, parent, want_transform)
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()


class MFnAmbientLight(MFnLight):
    """An ambient light: its shade and soft shadows."""

    def setObject(self, obj):
        MFnLight.setObject(self, obj)
        if str(MFnDependencyNode(self._obj).typeName()) != "ambientLight":
            _fn_fail("(kInvalidParameter): The object is not an ambient light")
        return None

    def type(self):
        return MFn.kAmbientLight

    def create(self, *args, **kw):
        parent, want_transform = None, False
        if args and not isinstance(args[0], bool):
            parent = args[0]
            if len(args) > 2:
                want_transform = bool(args[2])
        shape = _fn_light_shape(_fn_cmds.ambientLight())
        _fn_light_parent(shape, parent, want_transform)
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()

    def ambientShade(self, status=None):
        _fn_ok(status)
        return float(_fn_light_attr(self, "ambientShade", 0.45))

    def setAmbientShade(self, value):
        return _fn_light_set(self, "ambientShade", float(value))

    def castSoftShadows(self, status=None):
        _fn_ok(status)
        return bool(_fn_light_attr(self, "castSoftShadows", False))

    def setCastSoftShadows(self, value):
        return _fn_light_set(self, "castSoftShadows", bool(value))

    def shadowRadius(self, status=None):
        _fn_ok(status)
        return float(_fn_light_attr(self, "shadowRadius", 0.0))

    def setShadowRadius(self, value):
        return _fn_light_set(self, "shadowRadius", float(value))


class MFnNonAmbientLight(MFnLight):
    """A light that is not an ambient light: its distance decay rate."""

    def setObject(self, obj):
        MFnLight.setObject(self, obj)
        if str(MFnDependencyNode(self._obj).typeName()) == "ambientLight":
            _fn_fail("(kInvalidParameter): The object is an ambient light, not a non-ambient light")
        return self

    def type(self):
        return MFn.kNonAmbientLight

    def decayRate(self, status=None):
        _fn_ok(status)
        return int(_fn_light_attr(self, "decayRate", 0))

    def setDecayRate(self, value):
        return _fn_light_set(self, "decayRate", int(value))


class MFnSpotLight(MFnDagNode):
    """A spot light: its cone and penumbra, drop-off, barn doors and decay regions."""

    kLeft = 0
    kRight = 1
    kTop = 2
    kBottom = 3
    kFirst = 0
    kSecond = 1
    kThird = 2

    _doorAttrs = ("leftBarnDoor", "rightBarnDoor", "topBarnDoor", "bottomBarnDoor")

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if not obj.hasFn(MFn.kSpotLight):
            _fn_fail("(kInvalidParameter): The object is not a spot light")

    def type(self):
        return MFn.kSpotLight

    def create(self, *args):
        parent, want_transform = None, False
        if args and not isinstance(args[0], bool):
            parent = args[0]
            if len(args) > 2:
                want_transform = bool(args[2])
        shape = _fn_light_shape(_fn_cmds.spotLight())
        _fn_light_parent(shape, parent, want_transform)
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()

    def coneAngle(self, status=None):
        return _fn_math.radians(float(_fn_light_attr(self, "coneAngle")))

    def setConeAngle(self, angle):
        return _fn_light_set(self, "coneAngle", _fn_math.degrees(float(angle)))

    def penumbraAngle(self, status=None):
        return float(_fn_light_attr(self, "penumbraAngle"))

    def setPenumbraAngle(self, angle):
        return _fn_light_set(self, "penumbraAngle", float(angle))

    def dropOff(self, status=None):
        return float(_fn_light_attr(self, "dropoff"))

    def setDropOff(self, value):
        return _fn_light_set(self, "dropoff", float(value))

    def barnDoors(self, status=None):
        return bool(_fn_light_attr(self, "barnDoors"))

    def setBarnDoors(self, on):
        return _fn_light_set(self, "barnDoors", bool(on))

    def _door(self, which):
        if not isinstance(which, int) or not 0 <= which < len(self._doorAttrs):
            _fn_fail("(kInvalidParameter): Unknown barn door")
        return self._doorAttrs[which]

    def barnDoorAngle(self, which, status=None):
        return float(_fn_light_attr(self, self._door(which)))

    def setBarnDoorAngle(self, which, angle):
        return _fn_light_set(self, self._door(which), float(angle))

    def useDecayRegions(self, status=None):
        return bool(_fn_light_attr(self, "useDecayRegions"))

    def setUseDecayRegions(self, on):
        return _fn_light_set(self, "useDecayRegions", bool(on))

    @staticmethod
    def _region(which):
        if not isinstance(which, int) or not 0 <= which <= 2:
            _fn_fail("(kInvalidParameter): Unknown decay region")
        return which + 1

    def startDistance(self, region, status=None):
        return float(_fn_light_attr(self, "startDistance%d" % self._region(region)))

    def setStartDistance(self, region, distance):
        return _fn_light_set(self, "startDistance%d" % self._region(region), float(distance))

    def endDistance(self, region, status=None):
        return float(_fn_light_attr(self, "endDistance%d" % self._region(region)))

    def setEndDistance(self, region, distance):
        return _fn_light_set(self, "endDistance%d" % self._region(region), float(distance))


class MFnVolumeLight(MFnDagNode):
    """A volume light: its shape, direction, arc, cone radius and two ramps."""

    kXaxis = 0
    kYaxis = 1
    kZaxis = 2
    kBoxVolume = 0
    kSphereVolume = 1
    kCylinderVolume = 2
    kConeVolume = 3
    kOutward = 0
    kInward = 1
    kDownAxis = 2

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if not obj.hasFn(MFn.kVolumeLight):
            _fn_fail("(kInvalidParameter): The object is not a volume light")

    def type(self):
        return MFn.kVolumeLight

    def create(self, *args):
        parent, want_transform = None, False
        if args and not isinstance(args[0], bool):
            parent = args[0]
            if len(args) > 2:
                want_transform = bool(args[2])
        tr = _fn_api("node.find", name=_fn_cmds.shadingNode("volumeLight", asLight=True))
        shape = _fn_shape_below(tr)
        _fn_light_parent(shape, parent, want_transform)
        self._obj = _fn_node(shape)
        self._path = None
        return self.object()

    def lightShape(self, status=None):
        return int(_fn_light_attr(self, "lightShape"))

    def setLightShape(self, shape):
        return _fn_light_set(self, "lightShape", int(shape))

    def volumeLightDirection(self, status=None):
        return int(_fn_light_attr(self, "volumeLightDir"))

    def setVolumeLightDirection(self, direction):
        return _fn_light_set(self, "volumeLightDir", int(direction))

    def setFaceAxis(self, axis):
        if axis not in (self.kXaxis, self.kYaxis, self.kZaxis):
            _fn_fail("(kInvalidParameter): Unknown face axis")
        if not _fn_has_attr(self._nm(), "faceAxis"):
            _fn_cmds.addAttr(self._nm(), longName="faceAxis", shortName="fax", attributeType="enum", enumName="X:Y:Z", defaultValue=0)
        _fn_light_set(self, "faceAxis", int(axis))

    def arc(self, status=None):
        return float(_fn_light_attr(self, "arc"))

    def setArc(self, value):
        return _fn_light_set(self, "arc", float(value))

    def coneEndRadius(self, status=None):
        return float(_fn_light_attr(self, "coneEndRadius"))

    def setConeEndRadius(self, radius):
        return _fn_light_set(self, "coneEndRadius", float(radius))

    def emitAmbient(self, status=None):
        return bool(_fn_light_attr(self, "emitAmbient"))

    def setEmitAmbient(self, on):
        return _fn_light_set(self, "emitAmbient", bool(on))

    def _ramp(self, name, short, colour):
        node = self._nm()
        if not _fn_cmds.attributeQuery(name, node=node, exists=True):
            if colour:
                kids = [("Position", "float", 0.0), ("Color", "double3", None), ("Interp", "enum", 1)]
            else:
                kids = [("Position", "float", 0.0), ("FloatValue", "float", 0.0), ("Interp", "enum", 1)]
            _fn_cmds.addAttr(node, longName=name, shortName=short, attributeType="compound", multi=True)
            for suffix, kind, default in kids:
                kw = {"longName": name + "_" + suffix, "shortName": short + suffix[:1].lower(), "parent": name, "attributeType": kind}
                if kind == "enum":
                    kw["enumName"] = "None:Linear:Smooth:Spline"
                else:
                    kw["defaultValue"] = default
                    if kind == "double3":
                        kw["usedAsColor"] = True
                _fn_cmds.addAttr(node, **kw)
            _fn_cmds.setAttr("%s.%s[0].%s_Position" % (node, name, name), 0.0)
            if colour:
                _fn_cmds.setAttr("%s.%s[0].%s_Color" % (node, name, name), 1.0, 1.0, 1.0, type="double3")
            else:
                _fn_cmds.setAttr("%s.%s[0].%s_FloatValue" % (node, name, name), 1.0)
            _fn_cmds.setAttr("%s.%s[0].%s_Interp" % (node, name, name), 1)
        try:
            table = globals().get("_RAMP_ATTRS")
            if table is not None:
                key = (str(MFnDependencyNode(self._obj).name()), name)
                entry = table.setdefault(key, {"color": bool(colour), "entries": {}})
                entry["color"] = bool(colour)
                entry.setdefault("entries", {}).setdefault(
                    0, (0.0, [1.0, 1.0, 1.0] if colour else [1.0], 1)
                )
        except Exception:
            pass
        return MRampAttribute(self._obj, name)

    def colorRamp(self, status=None):
        return self._ramp("colorRamp", "crg", True)

    def penumbraRamp(self, status=None):
        return self._ramp("penumbraRamp", "pen", False)

    def shadowAngle(self, status=None):
        if not _fn_has_attr(self._nm(), "shadowAngle"):
            _fn_cmds.addAttr(self._nm(), longName="shadowAngle", shortName="sha", attributeType="double", defaultValue=0.0)
        return float(_fn_light_attr(self, "shadowAngle"))

    def setShadowAngle(self, angle):
        if not _fn_has_attr(self._nm(), "shadowAngle"):
            _fn_cmds.addAttr(self._nm(), longName="shadowAngle", shortName="sha", attributeType="double", defaultValue=0.0)
        return _fn_light_set(self, "shadowAngle", float(angle))


# ---------------------------------------------------------------------------------------------------------------------
# Shaders


def _fn_shader_number(fn, attr):
    return _fn_cmds.getAttr(fn._nm() + "." + attr)


def _fn_shader_set_number(fn, attr, value):
    _fn_cmds.setAttr(fn._nm() + "." + attr, value)
    return None


def _fn_shader_flag(fn, attr):
    return bool(_fn_cmds.getAttr(fn._nm() + "." + attr))


def _fn_shader_colour(fn, attr, index=None):
    name = fn._nm() + "." + attr
    if index is not None:
        name = "%s[%d]" % (name, int(index))
    got = _fn_cmds.getAttr(name)
    if isinstance(got, (list, tuple)) and got and isinstance(got[0], (list, tuple)):
        got = got[0]
    return MColor(got if isinstance(got, (list, tuple)) else [got, got, got])


def _fn_shader_set_colour(fn, attr, colour, index=None):
    name = fn._nm() + "." + attr
    if index is not None:
        name = "%s[%d]" % (name, int(index))
    c = MColor(colour)
    _fn_cmds.setAttr(name, c.r, c.g, c.b, type="double3")
    return None


class MFnLambertShader(MFnDependencyNode):
    """The lambert material: colour, transparency, ambient and incandescent colours, refraction and glow."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kLambert):
            _fn_fail("(kInvalidParameter): The object is not a lambert shader")

    def type(self):
        return MFn.kLambert

    def create(self, UIvisible=True, status=None):
        self._obj = _fn_node(_fn_api("node.find", name=_fn_cmds.shadingNode("lambert", asShader=True)))
        _fn_ok(status)
        return self.object()

    def refractedRayDepthLimit(self, status=None):
        return int(_fn_shader_number(self, "refractionLimit"))

    def setRefractedRayDepthLimit(self, limit):
        return _fn_shader_set_number(self, "refractionLimit", int(limit))

    def refractiveIndex(self, status=None):
        return float(_fn_shader_number(self, "refractiveIndex"))

    def setRefractiveIndex(self, index):
        return _fn_shader_set_number(self, "refractiveIndex", float(index))

    def rtRefractedColor(self, status=None):
        return _fn_shader_flag(self, "refractions")

    def setRtRefractedColor(self, on):
        return _fn_shader_set_number(self, "refractions", bool(on))

    def diffuseCoeff(self, status=None):
        return float(_fn_shader_number(self, "diffuse"))

    def setDiffuseCoeff(self, coefficient):
        return _fn_shader_set_number(self, "diffuse", float(coefficient))

    def color(self, status=None):
        return _fn_shader_colour(self, "color")

    def setColor(self, colour):
        return _fn_shader_set_colour(self, "color", colour)

    def transparency(self, status=None):
        return _fn_shader_colour(self, "transparency")

    def setTransparency(self, colour):
        return _fn_shader_set_colour(self, "transparency", colour)

    def ambientColor(self, status=None):
        return _fn_shader_colour(self, "ambientColor")

    def setAmbientColor(self, colour):
        return _fn_shader_set_colour(self, "ambientColor", colour)

    def incandescence(self, status=None):
        return _fn_shader_colour(self, "incandescence")

    def setIncandescence(self, colour):
        return _fn_shader_set_colour(self, "incandescence", colour)

    def translucenceCoeff(self, status=None):
        return float(_fn_shader_number(self, "translucence"))

    def setTranslucenceCoeff(self, coefficient):
        return _fn_shader_set_number(self, "translucence", float(coefficient))

    def glowIntensity(self, status=None):
        return float(_fn_shader_number(self, "glowIntensity"))

    def setGlowIntensity(self, intensity):
        return _fn_shader_set_number(self, "glowIntensity", float(intensity))

    def hideSource(self, status=None):
        return _fn_shader_flag(self, "hideSource")

    def setHideSource(self, on):
        return _fn_shader_set_number(self, "hideSource", bool(on))


class MFnReflectShader(MFnLambertShader):
    """A lambert with a highlight and reflections."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kReflect):
            _fn_fail("(kInvalidParameter): The object is not a reflective shader")

    def type(self):
        return MFn.kReflect

    def reflectedRayDepthLimit(self, status=None):
        return int(_fn_shader_number(self, "reflectionLimit"))

    def setReflectedRayDepthLimit(self, limit):
        return _fn_shader_set_number(self, "reflectionLimit", int(limit))

    def specularColor(self, status=None):
        return _fn_shader_colour(self, "specularColor")

    def setSpecularColor(self, colour):
        return _fn_shader_set_colour(self, "specularColor", colour)

    def reflectivity(self, status=None):
        return float(_fn_shader_number(self, "reflectivity"))

    def setReflectivity(self, value):
        return _fn_shader_set_number(self, "reflectivity", float(value))

    def reflectedColor(self, status=None):
        return _fn_shader_colour(self, "reflectedColor")

    def setReflectedColor(self, colour):
        return _fn_shader_set_colour(self, "reflectedColor", colour)


class MFnBlinnShader(MFnLambertShader):
    """The blinn material: the lambert channels plus its eccentricity and specular roll-off."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kBlinn):
            _fn_fail("(kInvalidParameter): The object is not a blinn shader")

    def type(self):
        return MFn.kBlinn

    def create(self, UIvisible=True, status=None):
        self._obj = _fn_node(_fn_api("node.find", name=_fn_cmds.shadingNode("blinn", asShader=True)))
        _fn_ok(status)
        return self.object()

    def eccentricity(self, status=None):
        return float(_fn_shader_number(self, "eccentricity"))

    def setEccentricity(self, value):
        return _fn_shader_set_number(self, "eccentricity", float(value))

    def specularRollOff(self, status=None):
        return float(_fn_shader_number(self, "specularRollOff"))

    def setSpecularRollOff(self, value):
        return _fn_shader_set_number(self, "specularRollOff", float(value))


class MFnPhongShader(MFnReflectShader):
    """The phong material: the reflect channels plus its cosine power."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kPhong):
            _fn_fail("(kInvalidParameter): The object is not a phong shader")

    def type(self):
        return MFn.kPhong

    def create(self, UIvisible=True, status=None):
        self._obj = _fn_node(_fn_api("node.find", name=_fn_cmds.shadingNode("phong", asShader=True)))
        _fn_ok(status)
        return self.object()

    def cosPower(self, status=None):
        return float(_fn_shader_number(self, "cosinePower"))

    def setCosPower(self, value):
        return _fn_shader_set_number(self, "cosinePower", float(value))


class MFnPhongEShader(MFnDependencyNode):
    """The phong E material: roughness, highlight size and highlight colour."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        chain = _fn_info(obj._id).get("chain", []) if obj._kind == "node" else []
        if "phongE" not in chain:
            _fn_fail("(kInvalidParameter): The object is not a phong E shader")

    def type(self):
        return MFn.kPhongExplorer

    def create(self, UIvisible=True, status=None):
        self._obj = _fn_node(_fn_api("node.find", name=_fn_cmds.shadingNode("phongE", asShader=True)))
        _fn_ok(status)
        return self.object()

    def roughness(self, status=None):
        return float(_fn_shader_number(self, "roughness"))

    def setRoughness(self, value):
        return _fn_shader_set_number(self, "roughness", float(value))

    def highlightSize(self, status=None):
        return float(_fn_shader_number(self, "highlightSize"))

    def setHighlightSize(self, value):
        return _fn_shader_set_number(self, "highlightSize", float(value))

    def whiteness(self, status=None):
        return _fn_shader_colour(self, "whiteness")

    def setWhiteness(self, colour):
        return _fn_shader_set_colour(self, "whiteness", colour)


def _fn_layered_plug(fn, which, index):
    return "%s.inputs[%d].%s" % (fn._nm(), int(index), which)


def _fn_layered_colour(fn, which, index):
    got = _fn_cmds.getAttr(_fn_layered_plug(fn, which, index))
    if isinstance(got, (list, tuple)) and got and isinstance(got[0], (list, tuple)):
        got = got[0]
    return MColor(got)


def _fn_layered_set_colour(fn, which, colour, index):
    c = MColor(colour)
    _fn_cmds.setAttr(_fn_layered_plug(fn, which, index), c.r, c.g, c.b, type="double3")
    return None


def _fn_layered_hardware(fn, long_name):
    if not _fn_has_attr(fn._nm(), long_name):
        _fn_cmds.addAttr(fn._nm(), longName=long_name, shortName="hc" if long_name == "hardwareColor" else "hs",
                         attributeType="double3", defaultValue=[0.0, 0.0, 0.0])
    got = _fn_cmds.getAttr(fn._nm() + "." + long_name)
    if isinstance(got, (list, tuple)) and got and isinstance(got[0], (list, tuple)):
        got = got[0]
    return MColor(got)


class MFnLayeredShader(MFnDependencyNode):
    """A layered material: a stack of colour, transparency and glow layers."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kLayeredShader):
            _fn_fail("(kInvalidParameter): The object is not a layered shader")

    def type(self):
        return MFn.kLayeredShader

    def create(self, UIvisible=True, status=None):
        self._obj = _fn_node(_fn_api("node.find", name=_fn_cmds.shadingNode("layeredShader", asShader=True)))
        _fn_layered_hardware(self, "hardwareColor")
        _fn_layered_hardware(self, "hardwareShader")
        _fn_ok(status)
        return self.object()

    def compositingFlag(self, status=None):
        return int(_fn_shader_number(self, "compositingFlag"))

    def setCompositingFlag(self, flag):
        return _fn_shader_set_number(self, "compositingFlag", int(flag))

    def color(self, lIndex=0, status=None):
        return _fn_layered_colour(self, "color", lIndex)

    def setColor(self, colour, lIndex=0):
        return _fn_layered_set_colour(self, "color", colour, lIndex)

    def transparency(self, lIndex=0, status=None):
        return _fn_layered_colour(self, "transparency", lIndex)

    def setTransparency(self, colour, lIndex=0):
        return _fn_layered_set_colour(self, "transparency", colour, lIndex)

    def glowColor(self, lIndex=0, status=None):
        return _fn_layered_colour(self, "glowColor", lIndex)

    def setGlowColor(self, colour, lIndex=0):
        return _fn_layered_set_colour(self, "glowColor", colour, lIndex)

    def hardwareColor(self, status=None):
        return _fn_layered_hardware(self, "hardwareColor")

    def setHardwareColor(self, colour):
        c = MColor(colour)
        _fn_cmds.setAttr(self._nm() + ".hardwareColor", c.r, c.g, c.b, type="double3")
        return None

    def hardwareShader(self, status=None):
        return _fn_layered_hardware(self, "hardwareShader")

    def setHardwareShader(self, colour):
        c = MColor(colour)
        _fn_cmds.setAttr(self._nm() + ".hardwareShader", c.r, c.g, c.b, type="double3")
        return None


class MFnAnisotropyShader(MFnDependencyNode):
    """The anisotropic material: its tangent colours, correlation, roughness and refractivity."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        chain = _fn_info(obj._id).get("chain", []) if obj._kind == "node" else []
        if "anisotropic" not in chain:
            _fn_fail("(kInvalidParameter): The object is not an anisotropy shader")

    def type(self):
        return MFn.kAnisotropy

    def _ensure(self):
        for attr, short, colour in (("tangentUCamera", "tuc", True), ("tangentVCamera", "tvc", True)):
            if not _fn_has_attr(self._nm(), attr):
                _fn_cmds.addAttr(self._nm(), longName=attr, shortName=short, attributeType="double3", usedAsColor=True)
                _fn_cmds.setAttr("%s.%s" % (self._nm(), attr), 0.0, 0.0, 0.0, type="double3")
        for attr, short in (("correlationX", "cx"), ("correlationY", "cy")):
            if not _fn_has_attr(self._nm(), attr):
                _fn_cmds.addAttr(self._nm(), longName=attr, shortName=short, attributeType="double", defaultValue=0.0)
        if not _fn_has_attr(self._nm(), "anisotropicReflectivity"):
            _fn_cmds.addAttr(self._nm(), longName="anisotropicReflectivity", shortName="ar", attributeType="bool", defaultValue=False)
        if not _fn_has_attr(self._nm(), "angle"):
            _fn_cmds.addAttr(self._nm(), longName="angle", shortName="a", attributeType="double", defaultValue=0.0)

    def create(self, UIvisible=True, status=None):
        self._obj = _fn_node(_fn_api("node.find", name=_fn_cmds.shadingNode("anisotropic", asShader=True)))
        self._ensure()
        _fn_ok(status)
        return self.object()

    def _read(self, name, default=0.0):
        self._ensure()
        try:
            return _fn_cmds.getAttr(self._nm() + "." + name)
        except RuntimeError:
            return default

    def tangentUCamera(self, status=None):
        self._ensure()
        return _fn_shader_colour(self, "tangentUCamera")

    def setTangentUCamera(self, colour):
        return _fn_shader_set_colour(self, "tangentUCamera", colour)

    def tangentVCamera(self, status=None):
        self._ensure()
        return _fn_shader_colour(self, "tangentVCamera")

    def setTangentVCamera(self, colour):
        return _fn_shader_set_colour(self, "tangentVCamera", colour)

    def correlationX(self, status=None):
        return float(self._read("correlationX"))

    def setCorrelationX(self, value):
        return _fn_shader_set_number(self, "correlationX", float(value))

    def correlationY(self, status=None):
        return float(self._read("correlationY"))

    def setCorrelationY(self, value):
        return _fn_shader_set_number(self, "correlationY", float(value))

    def roughness(self, status=None):
        return float(self._read("roughness"))

    def setRoughness(self, value):
        return _fn_shader_set_number(self, "roughness", float(value))

    def rotateAngle(self, status=None):
        return float(self._read("angle"))

    def setRotateAngle(self, value):
        return _fn_shader_set_number(self, "angle", float(value))

    def refractiveIndex(self, status=None):
        return float(self._read("refractiveIndex"))

    def setRefractiveIndex(self, value):
        return _fn_shader_set_number(self, "refractiveIndex", float(value))

    def anisotropicReflectivity(self, status=None):
        return bool(self._read("anisotropicReflectivity", False))

    def setAnisotropicReflectivity(self, value):
        return _fn_shader_set_number(self, "anisotropicReflectivity", bool(value))


# The standard surface parameters, as the attributes they read and write.

_FN_STANDARD_SCALARS = (
    "base", "diffuseRoughness", "metalness", "specular", "specularRoughness", "specularIOR",
    "specularAnisotropy", "specularRotation", "transmission", "transmissionDepth",
    "transmissionScatterAnisotropy", "transmissionDispersion", "transmissionExtraRoughness",
    "subsurface", "subsurfaceScale", "subsurfaceAnisotropy", "sheen", "sheenRoughness", "coat",
    "coatRoughness", "coatIOR", "coatAnisotropy", "coatRotation", "coatAffectColor",
    "coatAffectRoughness", "emission", "thinFilmThickness", "thinFilmIOR",
)

_FN_STANDARD_COLORS = (
    "baseColor", "specularColor", "transmissionColor", "transmissionScatter", "subsurfaceColor",
    "subsurfaceRadius", "sheenColor", "coatColor", "emissionColor", "opacity",
)


class MFnStandardSurfaceShader(MFnDependencyNode):
    """The standard surface material: its parameters are attributes of the node it holds."""

    def _check(self, obj):
        MFnDependencyNode._check(self, obj)
        if _fn_info(obj._id)["type"] != "standardSurface":
            _fn_fail("(kInvalidParameter): The object is not a standard surface shader")

    def create(self, UIvisible=True, status=None):
        made = _fn_cmds.createNode("standardSurface", skipSelect=not UIvisible)
        self._obj = _fn_node(_fn_api("node.find", name=made))
        self._path = None
        _fn_ok(status)
        return self.object()

    def _float(self, name):
        return float(_fn_cmds.getAttr(self._nm() + "." + name))

    def _set_float(self, name, value):
        _fn_cmds.setAttr(self._nm() + "." + name, float(value))
        return self

    def _colour(self, name):
        return _fn_color_attr(_fn_cmds.getAttr(self._nm() + "." + name))

    def _set_colour(self, name, value):
        c = MColor(value)
        _fn_cmds.setAttr(self._nm() + "." + name, c.r, c.g, c.b, type="double3")
        return self

    def thinWalled(self):
        return bool(_fn_cmds.getAttr(self._nm() + ".thinWalled"))

    def setThinWalled(self, value):
        _fn_cmds.setAttr(self._nm() + ".thinWalled", bool(value))
        return self


def _fn_standard_accessors():
    for name in _FN_STANDARD_SCALARS:
        def get(self, name=name):
            return self._float(name)

        def put(self, value, name=name):
            return self._set_float(name, value)

        setattr(MFnStandardSurfaceShader, name, get)
        setattr(MFnStandardSurfaceShader, "set" + name[0].upper() + name[1:], put)
    for name in _FN_STANDARD_COLORS:
        def getc(self, name=name):
            return self._colour(name)

        def putc(self, value, name=name):
            return self._set_colour(name, value)

        setattr(MFnStandardSurfaceShader, name, getc)
        setattr(MFnStandardSurfaceShader, "set" + name[0].upper() + name[1:], putc)


_fn_standard_accessors()


# ---------------------------------------------------------------------------------------------------------------------
# Plug-ins


_FN_REGISTERED_NODES = {}

# The host's numbers for the node kinds a plug-in may register (the kit's ABI): a dependency node, a deformer, a
# locator, a transform, a constraint, a shape, an IK solver.
_FN_HOST_KINDS = {
    0: 0,    # kDependNode
    2: 1,    # kDeformerNode
    24: 1,   # kGeometryFilter, a deformer too
    1: 2,    # kLocatorNode
    11: 3,   # kTransformNode
    17: 4,   # kConstraintNode
    4: 5,    # kSurfaceShape
    8: 6,    # kIkSolverNode
}


def _fn_plugin_module():
    """The host's plug-in engine, which keeps the types and creators the host calls back into."""
    return _fn_sys.modules.get("aztek.api.OpenAztek")


def _fn_engine_table(name):
    """One of the engine's live registries: the same table the 1.0 MPx classes and MFnPluginData read."""
    module = _fn_plugin_module()
    table = getattr(module, name, None) if module is not None else None
    return table if isinstance(table, dict) else {}


def _fn_forget_cached_command(name):
    commands = _fn_sys.modules.get("aztek.cmds")
    if commands is not None:
        commands.__dict__.pop(str(name), None)


def _fn_flatten_attrs(attrs):
    """The attributes the host holds: three float children make a vec3; a compound's other children stay flat."""
    out = []
    for s in attrs:
        if s["type"] == "compound":
            kids = s["children"]
            if len(kids) == 3 and all(k["type"] == "float" for k in kids) and not s.get("array"):
                d = dict(s)
                d["type"] = "vec3"
                d["default"] = [k.get("default") or 0.0 for k in kids]
                out.append(d)
            elif s.get("array"):
                for k in kids:
                    if k["type"] == "compound":
                        sub = k["children"]
                        if len(sub) == 3 and all(c["type"] == "float" for c in sub):
                            d = dict(k)
                            d["type"] = "vec3"
                            d["default"] = [c.get("default") or 0.0 for c in sub]
                            d["children"] = [
                                {"name": s["name"] + "." + c["name"], "short": s["short"] + "." + c["short"]} for c in sub
                            ]
                        else:
                            _fn_not_implemented("Compounds inside an array of compounds aren't available: %s" % (k["name"],))
                    else:
                        d = dict(k)
                    d["name"] = s["name"] + "." + k["name"]
                    d["short"] = (s["short"] or s["name"]) + "." + (k["short"] or k["name"])
                    d["array"] = True
                    d["$group"], d["$child"] = s["name"], k["name"]
                    d.pop("parent", None)
                    out.append(d)
            else:
                out.extend(_fn_flatten_attrs(kids))
        elif not s.get("parent") or s not in out:
            out.append(s)
    # A compound's children are added on their own too, as the reference's initializers do; they count once.
    names, unique, inside = set(), [], set()
    for s in attrs:
        if s["type"] == "compound" and len(s["children"]) == 3 and not s.get("array"):
            inside.update(k["name"] for k in s["children"])
        if s["type"] == "compound" and s.get("array"):
            for k in s["children"]:
                inside.add(k["name"])
                if k["type"] == "compound":
                    inside.update(c["name"] for c in k["children"])
    for s in out:
        if s["name"] in names or (s["name"] in inside and (s["type"] != "vec3" or "$group" not in s and s.get("parent"))):
            continue
        names.add(s["name"])
        unique.append(s)
    return unique


class MFnPlugin(MFnBase):
    """The registration surface a plug-in uses: its identity and the types it registers."""

    kImageFilePriorityDefault = 10
    kImageFilePriorityHighest = 0
    kImageFilePriorityHigh = 10
    kImageFilePriorityLow = 20
    kImageFilePriorityLowest = 30
    kDefaultDataLocation = "data"

    _registering_callable = False
    _matrix_ids = {}

    def __init__(self, obj=None, vendor="Unknown", version="Unknown", apiVersion="Any"):
        # The engine hands the plug-in object in either API's MObject: copy its fields, not its class.
        self._obj = _fn_as_object(obj)
        if self._obj._kind != "plugin":
            _fn_fail()
        self._p = self._obj._data
        if vendor != "Unknown":
            self._p["vendor"] = vendor
        if version != "Unknown":
            self._p["version"] = version
        if apiVersion != "Any":
            self._p["api"] = apiVersion

    def _check(self, obj):
        if obj._kind != "plugin":
            _fn_fail()

    def type(self):
        # The reference overrides MFnBase::type for this function set: a plug-in is MFn::kPlugin.
        return MFn.kPlugin

    def vendor(self):
        return self._p.get("vendor", "Unknown")

    def version(self):
        return self._p.get("version", "Unknown")

    def apiVersion(self):
        return self._p.get("api", "Any")

    def name(self):
        return self._p.get("name", "")

    def setName(self, name, allowRename=True):
        self._p["name"] = str(name)
        return self

    def loadPath(self):
        return _fn_os.path.dirname(self._p.get("path", ""))

    def registerUI(self, *args):
        return self

    def setVersion(self, newVersion):
        text = str(newVersion)
        self._p["version"] = text
        # The session's plug-in record is the one pluginInfo answers from; update that record by name.
        name = self._p.get("name", "")
        for module in list(_fn_sys.modules.values()):
            registry = getattr(module, "_plugins", None)
            if not isinstance(registry, dict):
                continue
            for record in registry.values():
                if isinstance(record, dict) and record.get("name") == name:
                    record["version"] = text
        return self

    def registerUIStrings(self, registerMStringResources, pluginStringsProc):
        self._p["uiStrings"] = (registerMStringResources, str(pluginStringsProc))
        return self

    def _entries(self, kind):
        return self._p.setdefault("registrations", {}).setdefault(kind, {})

    def _add(self, kind, name, value=None):
        entries = self._entries(kind)
        if name in entries:
            _fn_fail(status="kFailure", message="(kFailure): %s is already registered" % (name,))
        entries[name] = value
        return self

    def _drop(self, kind, name):
        entries = self._entries(kind)
        if name not in entries:
            _fn_fail(status="kFailure", message="(kFailure): %s is not registered" % (name,))
        del entries[name]
        return self

    def registerCommand(self, name, creator, syntaxCreator=None):
        name = str(name)
        if _fn_az.exists(name):
            _fn_fail(status="kFailure", message="(kFailure): A command named %s already exists" % (name,))
        syntax = syntaxCreator() if syntaxCreator is not None else None
        owner = self._p.get("name", "")
        _fn_az.register_command(name, owner, _fn_json.dumps(syntax.host_flags() if syntax is not None else []))
        _fn_engine_table("_command_classes")[name] = {"creator": creator, "syntax": syntax, "owner": owner}
        if syntax is None:
            try:
                import _aztek_main as main

                main._plain_arg_commands.add(name)
            except Exception:
                pass
        self._p.setdefault("commands", []).append(name)
        _fn_forget_cached_command(name)
        return self

    def deregisterCommand(self, name):
        name = str(name)
        table = _fn_engine_table("_command_classes")
        if name not in table and name not in self._p.get("commands", []):
            _fn_fail(status="kFailure", message="(kFailure): No plug-in command named %s" % (name,))
        try:
            _fn_az.deregister_command(name)
        except Exception:
            pass
        table.pop(name, None)
        try:
            import _aztek_main as main

            main._plain_arg_commands.discard(name)
        except Exception:
            pass
        if name in self._p.get("commands", []):
            self._p["commands"].remove(name)
        _fn_forget_cached_command(name)
        return self

    def _register_node(self, name, typeId, creator, initialize, kind, extra=None):
        """A node of the host's kind: run its initialize for the attributes, then keep its creator for the engine."""
        name = str(name)
        reg = {"attrs": [], "affects": []}
        node_base = globals().get("MPxNode")
        was = getattr(node_base, "_registering", None)
        if node_base is not None:
            node_base._registering = reg
        try:
            if initialize is not None:
                initialize()
        finally:
            if node_base is not None:
                node_base._registering = was
        attrs = _fn_flatten_attrs(reg["attrs"])
        # What gets computed: what something affects, and whatever can't be written from outside.
        affected = {b for _, b in reg["affects"]}
        outputs, children, units, groups = [], {}, {}, {}
        for s in attrs:
            if s["name"] in affected and "input" not in s:
                s["input"] = False
            if not s.get("input", True):
                outputs.append(s["name"])
            if s.get("unit"):
                units[s["name"]] = s["unit"]
            if s["type"] == "vec3":
                kids = s.get("children") or [
                    {"name": s["name"] + a, "short": s["short"] + a.lower()} for a in "XYZ"
                ]
                children[s["name"]] = [k["name"] for k in kids]
        for s in attrs:
            if "$group" in s:
                groups.setdefault(s["$group"], {})[s["$child"]] = (s["name"], s.get("default"))
        host_attrs = [{k: v for k, v in a.items() if not k.startswith("$")} for a in attrs]
        tid = MTypeId(typeId)
        owner = self._p.get("name", "")
        _fn_az.register_node(name, owner, _fn_json.dumps(host_attrs), kind, tid.id() & 0xFFFFFFFF)
        entry = {
            "creator": creator, "id": tid, "owner": owner, "outputs": outputs, "units": units,
            "children": children, "attrs": attrs, "kind": kind, "groups": groups,
        }
        entry.update(extra or {})
        _fn_engine_table("_node_classes")[name] = entry
        _FN_REGISTERED_NODES[tid.id()] = name
        self._p.setdefault("nodes", []).append(name)
        return self

    def registerNode(self, name, typeId, creator, initialize=None, nodeType=0, classification=None):
        kind = _FN_HOST_KINDS.get(int(nodeType))
        if kind is None:
            _fn_fail(status="kNotImplemented", message="(kNotImplemented): Plug-in nodes of that kind aren't available: %s" % (name,))
        return self._register_node(name, typeId, creator, initialize, kind)

    def registerShape(self, name, typeId, creator, initialize, uiCreator=None, classification=None):
        return self._register_node(name, typeId, creator, initialize, 5)

    def registerTransform(self, name, typeId, creator, initialize, xformCreator, xformId, classification=None):
        tid = MTypeId(typeId)
        MFnPlugin._matrix_ids[tid.id()] = MTypeId(xformId)
        return self._register_node(
            name, typeId, creator, initialize, 3, {"xform": xformCreator, "xformId": MTypeId(xformId)}
        )

    def deregisterNode(self, typeId):
        tid = MTypeId(typeId)
        table = _fn_engine_table("_node_classes")
        name = _FN_REGISTERED_NODES.get(tid.id())
        if name is None:
            for candidate, entry in table.items():
                if getattr(entry.get("id"), "id", lambda: None)() == tid.id():
                    name = candidate
                    break
        if name is None:
            _fn_fail(status="kFailure", message="(kFailure): No plug-in node has that id")
        try:
            _fn_az.deregister_node(name)
        except Exception:
            pass
        table.pop(name, None)
        _FN_REGISTERED_NODES.pop(tid.id(), None)
        if name in self._p.get("nodes", []):
            self._p["nodes"].remove(name)
        return self

    def registerData(self, name, typeId, creator, dataType=0):
        name = str(name)
        tid = MTypeId(typeId)
        table = _fn_engine_table("_data_classes")
        if name in table or any(getattr(e.get("id"), "id", lambda: None)() == tid.id() for e in table.values()):
            _fn_fail(status="kFailure", message="(kFailure): A data type named %s or with that id already exists" % (name,))
        _fn_az.register_data(name)
        table[name] = {"creator": creator, "id": tid, "owner": self._p.get("name", "")}
        _FN_REGISTERED_NODES[tid.id()] = name
        self._p.setdefault("data", []).append(name)
        return self

    def deregisterData(self, typeId):
        tid = MTypeId(typeId)
        table = _fn_engine_table("_data_classes")
        name = _FN_REGISTERED_NODES.get(tid.id())
        if name is None:
            for candidate, entry in table.items():
                if getattr(entry.get("id"), "id", lambda: None)() == tid.id():
                    name = candidate
                    break
        if name is None:
            _fn_fail(status="kFailure", message="(kFailure): No plug-in data type has that id")
        try:
            _fn_az.deregister_data(name)
        except Exception:
            pass
        table.pop(name, None)
        _FN_REGISTERED_NODES.pop(tid.id(), None)
        if name in self._p.get("data", []):
            self._p["data"].remove(name)
        return self

    def registerFileTranslator(self, name, pixmapName, creator, optionsScriptName=None,
                               defaultOptionsString=None, requiresFullMel=False, dataStorage=None):
        name = str(name)
        made = creator()
        base = globals().get("MPxFileTranslator")
        if base is not None and not isinstance(made, base):
            _fn_fail(status="kInvalidParameter", message="(kInvalidParameter): The creator didn't make an MPxFileTranslator")
        table = _fn_engine_table("_translator_classes")
        if name in table:
            _fn_fail(status="kFailure", message="(kFailure): A file translator named %s already exists" % (name,))
        _fn_az.register_translator(
            name, self._p.get("name", ""), str(made.defaultExtension()), bool(made.haveReadMethod()),
            bool(made.haveWriteMethod()), defaultOptionsString or "", optionsScriptName or "",
        )
        table[name] = {"creator": creator, "owner": self._p.get("name", ""), "options": optionsScriptName}
        self._p.setdefault("translators", []).append(name)
        return self

    def deregisterFileTranslator(self, name):
        name = str(name)
        table = _fn_engine_table("_translator_classes")
        if name not in table and name not in self._p.get("translators", []):
            _fn_fail(status="kFailure", message="(kFailure): No file translator named %s" % (name,))
        try:
            _fn_az.deregister_translator(name)
        except Exception:
            pass
        table.pop(name, None)
        if name in self._p.get("translators", []):
            self._p["translators"].remove(name)
        return self

    # The paired registrations the reference documents beyond commands, nodes and translators.

    def registerDevice(self, name, creator): return self._add("devices", str(name), {"creator": creator})
    def deregisterDevice(self, name): return self._drop("devices", str(name))
    def registerURIFileResolver(self, name, uriScheme, creator): return self._add("uriResolvers", str(name), {"scheme": str(uriScheme), "creator": creator})
    def deregisterURIFileResolver(self, name): return self._drop("uriResolvers", str(name))
    def registerIkSolver(self, name, creator): return self._add("ikSolvers", str(name), {"creator": creator})
    def deregisterIkSolver(self, name): return self._drop("ikSolvers", str(name))
    def registerCacheFormat(self, name, creator): return self._add("cacheFormats", str(name), {"creator": creator})
    def deregisterCacheFormat(self, name): return self._drop("cacheFormats", str(name))
    def registerDragAndDropBehavior(self, name, creator): return self._add("dragAndDrop", str(name), {"creator": creator})
    def deregisterDragAndDropBehavior(self, name): return self._drop("dragAndDrop", str(name))
    def registerImageFile(self, name, creator, extensions, priority=kImageFilePriorityDefault):
        return self._add("imageFiles", str(name), {"creator": creator, "extensions": list(extensions), "priority": int(priority)})
    def deregisterImageFile(self, name): return self._drop("imageFiles", str(name))
    def registerRenderPassImpl(self, passImplId, passDef, creator, overload=False):
        return self._add("renderPassImpls", str(passImplId), {"definition": passDef, "creator": creator, "overload": bool(overload)})
    def deregisterRenderPassImpl(self, passImplId): return self._drop("renderPassImpls", str(passImplId))
    def registerAttributePatternFactory(self, name, creator): return self._add("attributePatterns", str(name), {"creator": creator})
    def deregisterAttributePatternFactory(self, name): return self._drop("attributePatterns", str(name))
    def registerAnimCurveInterpolator(self, name, typeId, creator, flags=0):
        return self._add("animCurveInterpolators", str(name), {"typeId": int(typeId), "creator": creator, "flags": int(flags)})
    def deregisterAnimCurveInterpolator(self, name): return self._drop("animCurveInterpolators", str(name))
    def registerDisplayFilter(self, name, label, classification):
        return self._add("displayFilters", str(name), {"label": str(label), "classification": str(classification)})
    def deregisterDisplayFilter(self, name): return self._drop("displayFilters", str(name))
    def registerEvaluator(self, name, priority, creator): return self._add("evaluators", str(name), {"priority": int(priority), "creator": creator})
    def deregisterEvaluator(self, name): return self._drop("evaluators", str(name))
    def registerTopologyEvaluator(self, name, priority, creator): return self._add("topologyEvaluators", str(name), {"priority": int(priority), "creator": creator})
    def deregisterTopologyEvaluator(self, name): return self._drop("topologyEvaluators", str(name))
    def registerRenderer(self, name, creator): return self._add("renderers", str(name), {"creator": creator})
    def deregisterRenderer(self, name): return self._drop("renderers", str(name))
    def registerMaterialInfo(self, kind, factory): return self._add("materialInfo", str(kind), {"factory": factory})
    def unregisterMaterialInfo(self, name): return self._drop("materialInfo", str(name))
    def registerBakeEngine(self, name, factory): return self._add("bakeEngines", str(name), {"factory": factory})
    def unregisterBakeEngine(self, name): return self._drop("bakeEngines", str(name))

    def registerControlCommand(self, name, creator):
        return self.registerCommand(name, creator)

    def deregisterControlCommand(self, name):
        return self.deregisterCommand(name)

    def registerModelEditorCommand(self, name, creator, paneCreator):
        return self.registerCommand(name, creator)

    def deregisterModelEditorCommand(self, name):
        return self.deregisterCommand(name)

    def registerConstraintCommand(self, name, creator):
        return self.registerCommand(name, creator)

    def deregisterConstraintCommand(self, name):
        return self.deregisterCommand(name)

    def registerContextCommand(self, name, creator, toolCmdName=None, toolCmdCreator=None, toolCmdSyntax=None):
        self.registerCommand(name, creator)
        if toolCmdName is not None and toolCmdCreator is not None:
            self.registerCommand(toolCmdName, toolCmdCreator)
        return self

    def deregisterContextCommand(self, name, toolCmdName=None):
        self.deregisterCommand(name)
        if toolCmdName is not None:
            self.deregisterCommand(toolCmdName)
        return self

    def setCallableInfo(self, info):
        self._callable_info = info
        return self

    def getCallableInfo(self):
        return getattr(self, "_callable_info", None)

    @staticmethod
    def setRegisteringCallableScript():
        MFnPlugin._registering_callable = True

    @staticmethod
    def registeringCallableScript():
        return MFnPlugin._registering_callable

    @staticmethod
    def findPlugin(pluginName):
        name = str(pluginName)
        try:
            path = _fn_cmds.pluginInfo(name, q=True, path=True)
        except Exception:
            return MObject()
        if not path:
            return MObject()
        def query(flag, default=""):
            try:
                return _fn_cmds.pluginInfo(name, q=True, **{flag: True}) or default
            except Exception:
                return default
        p = {"name": name, "path": str(path), "vendor": str(query("vendor", "Unknown")),
             "version": str(query("version", "Unknown")), "api": str(query("apiVersion", "Any")),
             "commands": [], "nodes": []}
        o = MObject()
        o._kind, o._fn, o._data = "plugin", MFn.kInvalid, p
        p["object"] = o
        return o

    @staticmethod
    def isNodeRegistered(typeName):
        name = str(typeName)
        if name in _FN_REGISTERED_NODES.values():
            return True
        try:
            _fn_cmds.nodeType(name, isTypeName=True)
            return True
        except Exception:
            return False

    def matrixTypeIdFromXformId(self, xformTypeId, status=None):
        # The host keeps no matrix type beside a transform type: the documented empty answer is a zero id.
        _fn_ok(status)
        return MTypeId(0)

    @staticmethod
    def _menu_named(name):
        try:
            _fn_cmds.menu(str(name), q=True, label=True)
            return True
        except Exception:
            return False

    def addMenuItem(self, menuItemName, *args, **kwargs):
        label = kwargs.pop("menuItemLabel", None)
        parent = kwargs.pop("parentName", None)
        command = kwargs.pop("commandName", None)
        params = kwargs.pop("commandParams", "")
        need_box = kwargs.pop("needOptionBox", False)
        args = list(args)
        if parent is not None and command is not None:
            pass
        elif args and self._menu_named(args[0]):
            parent = args[0]
            command = args[1] if len(args) > 1 else ""
            params = args[2] if len(args) > 2 else ""
            need_box = bool(args[3]) if len(args) > 3 else need_box
            label = label or str(menuItemName)
        elif len(args) >= 2:
            label = str(args[0]) if label is None else str(label)
            parent, command = args[1], args[2] if len(args) > 2 else ""
            params = args[3] if len(args) > 3 else ""
            need_box = bool(args[4]) if len(args) > 4 else need_box
        else:
            _fn_fail("(kInvalidParameter): addMenuItem needs a menu and a command")
        expression = str(command)
        if params:
            expression += " " + str(params)
        kw = {"label": str(label or menuItemName), "parent": parent, "command": expression}
        names = []
        made = _fn_cmds.menuItem(str(menuItemName), **kw)
        names.append(made[0] if isinstance(made, list) else made)
        return MStringArray(names)

    def removeMenuItem(self, names):
        for name in names:
            try:
                _fn_cmds.deleteUI(str(name))
            except Exception:
                pass
        return self


# ---------------------------------------------------------------------------------------------------------------------
# The remaining documented spellings, on the classes they belong to

# The reference lists the attribute flags both as isX() and as the bare property name; the two spellings answer alike.
for _name, _getter in (
    ("affectsWorldSpace", "isAffectsWorldSpace"), ("array", "isArray"), ("cached", "isCached"),
    ("channelBox", "isChannelBoxFlagSet"), ("connectable", "isConnectable"), ("dynamic", "isDynamic"),
    ("hidden", "isHidden"), ("indeterminant", "isIndeterminant"), ("indexMatters", "isIndexMatters"),
    ("keyable", "isKeyable"), ("readable", "isReadable"), ("renderSource", "isRenderSource"),
    ("storable", "isStorable"), ("usedAsColor", "isUsedAsColor"), ("usedAsFilename", "isUsedAsFilename"),
    ("usesArrayDataBuilder", "isUsesArrayDataBuilder"), ("worldSpace", "isWorldSpace"), ("writable", "isWritable"),
):
    setattr(MFnAttribute, _name, getattr(MFnAttribute, _getter))
del _name, _getter


def _fn_numeric_default(self):
    return self._spec().get("default")


MFnNumericAttribute.default = _fn_numeric_default


def _fn_dn_namespace(self, status=None):
    _fn_ok(status)
    return self.parentNamespace(status)


def _fn_is_plugin_name(self, status=None):
    _fn_ok(status)
    return bool(self.pluginName(status))


def _fn_is_type_id(self, value=0, status=None):
    _fn_ok(status)
    tid = self.typeId(status)
    target = value.id() if isinstance(value, MTypeId) else int(value)
    return tid.id() == target


def _fn_is_type_name(self, name, status=None):
    _fn_ok(status)
    return self.typeName(status) == str(name)


for _cls in (MFnDependencyNode, MFnDagNode, MFnTransform, MFnMesh, MFnNurbsCurve, MFnNurbsSurface, MFnSet):
    _cls.namespace = _fn_dn_namespace
    _cls.isPluginName = _fn_is_plugin_name
    _cls.isTypeId = _fn_is_type_id
    _cls.isTypeName = _fn_is_type_name
del _cls


def _fn_dag_in_model(self, status=None):
    _fn_ok(status)
    return self.inModel()


def _fn_dag_in_under(self, status=None):
    _fn_ok(status)
    return self.inUnderWorld()


def _fn_dag_is_object_color(self, status=None):
    _fn_ok(status)
    return self.usingObjectColor()


for _cls in (MFnDagNode, MFnTransform, MFnMesh, MFnNurbsCurve, MFnNurbsSurface):
    _cls.isInModel = _fn_dag_in_model
    _cls.isInUnderWorld = _fn_dag_in_under
    _cls.isObjectColor = _fn_dag_is_object_color
del _cls


def _fn_count_predicate(getter_name):
    def test(self, count=None, status=None):
        _fn_ok(status)
        value = getattr(self, getter_name)()
        return True if count is None else int(value) == int(count)
    return test


for _cls, _pairs in (
    (MFnMesh, (("isNumVertices", "numVertices"), ("isNumEdges", "numEdges"), ("isNumPolygons", "numPolygons"),
               ("isNumFaceVertices", "numFaceVertices"), ("isNumNormals", "numNormals"),
               ("isNumColorSets", "numColorSets"))),
    (MFnNurbsCurve, (("isNumCVs", "numCVs"), ("isNumSpans", "numSpans"), ("isNumKnots", "numKnots"),
                     ("isDegree", "degree"), ("isForm", "form"))),
    (MFnNurbsSurface, (("isNumCVsInU", "numCVsInU"), ("isNumCVsInV", "numCVsInV"),
                       ("isNumKnotsInU", "numKnotsInU"), ("isNumKnotsInV", "numKnotsInV"),
                       ("isNumSpansInU", "numSpansInU"), ("isNumSpansInV", "numSpansInV"),
                       ("isNumPatches", "numPatches"), ("isNumPatchesInU", "numPatchesInU"),
                       ("isNumPatchesInV", "numPatchesInV"), ("isDegreeInU", "degreeInU"),
                       ("isDegreeInV", "degreeInV"), ("isFormInU", "formInU"), ("isFormInV", "formInV"))),
):
    for _name, _getter in _pairs:
        setattr(_cls, _name, _fn_count_predicate(_getter))
del _cls, _pairs, _name, _getter


def _fn_curve_is_knot_domain(self, start=None, end=None, status=None):
    _fn_ok(status)
    lo, hi = self.knotDomain()
    if start is None:
        return True
    return lo <= float(start) <= hi and lo <= float(end) <= hi


def _fn_surface_is_knot_domain_u(self, start, end, status=None):
    _fn_ok(status)
    lo, hi = self.knotDomainInU()
    return lo <= float(start) <= hi and lo <= float(end) <= hi


def _fn_surface_is_knot_domain_v(self, start, end, status=None):
    _fn_ok(status)
    lo, hi = self.knotDomainInV()
    return lo <= float(start) <= hi and lo <= float(end) <= hi


MFnNurbsCurve.isKnotDomain = _fn_curve_is_knot_domain
MFnNurbsSurface.isKnotDomainInU = _fn_surface_is_knot_domain_u
MFnNurbsSurface.isKnotDomainInV = _fn_surface_is_knot_domain_v


def _fn_set_is_annotation(self, status=None):
    _fn_ok(status)
    return False


MFnSet.isAnnotation = _fn_set_is_annotation


def _fn_surface_create(self, *args, **kwargs):
    _fn_not_implemented("Creating a NURBS surface from scratch is not in Aztek yet")


MFnNurbsSurface.create = _fn_surface_create


# A 1.0 DAG path hands its matrices back as 1.0 matrices: the pilot caller indexes and calls them by row.
if "MDagPath" in globals():
    _fn_dp_matrix = getattr(MDagPath, "inclusiveMatrix", None)
    if _fn_dp_matrix is not None:
        def _fn_dp_inclusive(self, *args, **kwargs):
            m = _fn_dp_matrix(self, *args, **kwargs)
            if isinstance(m, MMatrix):
                return m
            return MMatrix(list(m._m) if hasattr(m, "_m") else list(m))
        MDagPath.inclusiveMatrix = _fn_dp_inclusive


# A 1.0 vector and a vector from another 1.0 function set still dot and cross: the operands need only x, y and z.
if "MVector" in globals():
    _fn_mv_mul = MVector.__mul__
    _fn_mv_rmul = MVector.__rmul__

    def _fn_mv_product(self, other):
        if hasattr(other, "x") and hasattr(other, "y") and hasattr(other, "z"):
            return self.x * other.x + self.y * other.y + self.z * other.z
        return NotImplemented

    def _fn_mv_mul_duck(self, other):
        r = _fn_mv_mul(self, other)
        return _fn_mv_product(self, other) if r is NotImplemented else r

    def _fn_mv_rmul_duck(self, other):
        r = _fn_mv_rmul(self, other)
        return _fn_mv_product(self, other) if r is NotImplemented else r

    MVector.__mul__ = _fn_mv_mul_duck
    MVector.__rmul__ = _fn_mv_rmul_duck
