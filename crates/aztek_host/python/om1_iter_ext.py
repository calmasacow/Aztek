# Python API 1.0: Agent 3, iterators and data handles, written from scratch.
# Loaded after om1 so these definitions are the 1.0 classes. Do not copy 2.0 code and do not edit another batch module.
#
# The data handles are written over the values this module owns; the iterators read the scene through the host
# primitives (`_aztek.api`, `_aztek.mesh_arrays`) and hand back the 1.0 MObject, MDagPath, MPlug and component objects.

import array as _iarray
import bisect as _ibisect
import json as _ijson
import math as _imath

import _aztek as _iaz


# ---------------------------------------------------------------------------------------------------------------------
# Small helpers shared by the classes below


def _iapi(op, **kw):
    """A host query: one of python_api's read operations, as JSON in and out."""
    return _ijson.loads(_iaz.api(op, _ijson.dumps(kw)))


def _inode(id):
    """The 1.0 MObject for a node id."""
    o = MObject()
    o._kind = "node"
    o._id = int(id)
    return o


def _iworld():
    o = MObject()
    o._kind = "world"
    return o


def _icomponent(fn, ids):
    """The 1.0 MObject for a component of one type, as MFnSingleIndexedComponent makes them."""
    o = MObject()
    o._kind = "comp"
    o._fn = fn
    o._comp = [int(i) for i in ids]
    return o


def _icheck_node(obj):
    if not isinstance(obj, MObject) or obj._kind != "node" or not _iapi("node.exists", id=obj._id):
        _fail()
    return obj._id


def _inode_named(name):
    try:
        return _iapi("node.find", name=name)
    except RuntimeError as exc:
        _fail(message=str(exc))


def _ishape_below(id, type_name=None):
    """The first shape of a transform (intermediates last); the node itself when it is a shape."""
    info = _iapi("node.info", id=id)
    if not info or "transform" not in info["chain"]:
        return id
    later = None
    for c in info["children"]:
        k = _iapi("node.info", id=c)
        if "transform" in k["chain"] or not k["dag"] or (type_name and type_name not in k["chain"]):
            continue
        if not k["intermediate"]:
            return c
        later = later or c
    return later or id


def _iattr_name(a):
    """The attribute name of an attribute object, a plug or a string."""
    if isinstance(a, MPlug):
        try:
            n = a._leaf_attr()
            if n:
                return n
        except Exception:
            pass
        n = a.name()
        return n.rsplit(".", 1)[-1].split("[", 1)[0]
    if isinstance(a, MObject):
        if a._kind == "attr":
            v = a._attr
            if isinstance(v, str):
                return v
            if isinstance(v, dict):
                return v.get("name")
        return None
    if isinstance(a, str):
        return a
    return None


def _iout(dst, value):
    """1.0's out argument: no argument hands the value back; an array is filled and None returned."""
    if dst is None:
        return value
    if isinstance(dst, list):
        dst[:] = list(value) if isinstance(value, (list, tuple)) else [value]
        return None
    if isinstance(dst, _Ptr):
        _put(dst, value)
        return None
    _copy(dst, value)
    return None


def _iint_out(dst, value):
    if dst is None:
        return value
    _put(dst, int(value))
    return None


def _istatus(out, code=0):
    _st(out, int(code))
    return None


def _inums(code, raw):
    if isinstance(raw, (bytes, bytearray)):
        a = _iarray.array(code)
        a.frombytes(raw)
        return a
    return raw


def _isplit_plug(name):
    node, _, attr = name.partition(".")
    return _inode_named(node), attr


def _iplug_named(name):
    p = MPlug()
    p._node, p._attr = _isplit_plug(name)
    return p


def _iplug_of(id, attr):
    p = MPlug()
    p._node = int(id)
    p._attr = attr
    return p


# ---------------------------------------------------------------------------------------------------------------------
# Data blocks and handles


# MDGContext is the shared 1.0 class from om1.py (or the core rewrite module); the block only stores and returns it.


def _num_of(v):
    if isinstance(v, (list, tuple)):
        return 0.0
    if isinstance(v, bool):
        return 1.0 if v else 0.0
    if isinstance(v, (int, float)):
        return v
    return 0.0


def _f32(x):
    import struct as _s

    return _s.unpack("f", _s.pack("f", float(x)))[0]


class MDataHandle:
    """One attribute's value inside an MDataBlock, with the typed accessors 1.0 documents."""

    def __init__(self, block=None, attr=None, value=None, element=None):
        self._block = block
        self._attr = attr
        self._v = value
        self._element = element

    # -- the block around it

    def _spec(self):
        return self._block._spec(self._attr) if self._block is not None else None

    def _num(self):
        return _num_of(self._v)

    def _axis(self, n):
        v = self._v
        if isinstance(v, (list, tuple)):
            out = list(v)
        elif isinstance(v, bool):
            out = [1 if v else 0]
        elif isinstance(v, (int, float)):
            out = [v]
        else:
            out = []
        floats = any(isinstance(x, float) for x in out)
        return [out[i] if i < len(out) else (0.0 if floats else 0) for i in range(n)]

    def _triple(self):
        a = self._axis(3)
        return [float(x) for x in a]

    def _write(self, v):
        self._v = v
        if self._block is not None:
            self._block._write(self._attr, v, self._element)
        return None

    def isNumeric(self):
        return isinstance(self._v, (int, float, bool)) or (
            isinstance(self._v, (list, tuple)) and all(isinstance(x, (int, float)) for x in self._v)
        )

    def isGeneric(self, isNumeric=None, isNull=None):
        _put(isNumeric, False)
        _put(isNull, False)
        return False

    def numericType(self):
        spec = self._spec()
        if spec and spec.get("numeric") is not None:
            return spec["numeric"]
        v = self._v
        if isinstance(v, bool):
            return MFnNumericData.kBoolean
        if isinstance(v, int):
            return MFnNumericData.kLong
        if isinstance(v, float):
            return MFnNumericData.kDouble
        if isinstance(v, (list, tuple)):
            return {
                1: MFnNumericData.kDouble,
                2: MFnNumericData.k2Double,
                3: MFnNumericData.k3Double,
                4: MFnNumericData.k4Double,
            }.get(len(v), MFnNumericData.kInvalid)
        return MFnNumericData.kInvalid

    def type(self):
        spec = self._spec()
        kind = spec.get("type") if spec else None
        if kind == "string":
            return MFnData.kString
        if kind == "matrix":
            return MFnData.kMatrix
        if kind == "mesh":
            return MFnData.kMesh
        if kind == "data":
            return MFnData.kPlugin
        if kind in ("compound", "message"):
            return MFnData.kInvalid
        if kind in ("bool", "int", "float", "vec3", "short", "long", "angle", "distance", "time"):
            return MFnData.kNumeric
        v = self._v
        if isinstance(v, (bool, int, float)):
            return MFnData.kNumeric
        if isinstance(v, str):
            return MFnData.kString
        if isinstance(v, MObject):
            for fn_name, data_name in (
                ("kMeshData", "kMesh"),
                ("kNurbsCurveData", "kNurbsCurve"),
                ("kNurbsSurfaceData", "kNurbsSurface"),
                ("kSubdSurfaceData", "kSubdSurface"),
                ("kPluginData", "kPlugin"),
            ):
                fn = getattr(MFn, fn_name, None)
                if fn is not None and v._fn == fn:
                    return getattr(MFnData, data_name)
            return MFnData.kInvalid
        if isinstance(v, MMatrix):
            return MFnData.kMatrix
        if isinstance(v, (list, tuple)):
            return MFnData.kMatrix if len(v) == 16 else MFnData.kNumeric
        return MFnData.kInvalid

    def typeId(self):
        spec = self._spec()
        classes = globals().get("_data_classes") or {}
        if spec and spec.get("dataType") in classes:
            return MTypeId(classes[spec["dataType"]]["id"])
        return MTypeId(0)

    def acceptedTypeIds(self, out=None):
        if out is not None:
            try:
                out[:] = []
            except Exception:
                pass
            return out
        return []

    def data(self):
        v = self._v
        if isinstance(v, MObject):
            return v
        if isinstance(v, dict) and "$mesh" in v:
            return self.asMesh()
        return MObject()

    def copy(self, other):
        self._write(other._v)
        return None

    def copyWritable(self, other):
        self._write(other._v)
        return None

    def attribute(self):
        name = self._attr
        spec = self._spec()
        o = MObject()
        o._kind = "attr"
        o._attr = spec.get("name", name) if spec else name
        o._data = self._block._node_id if self._block is not None else None
        typ = spec.get("type") if spec else None
        o._fn = {
            "enum": MFn.kEnumAttribute,
            "matrix": MFn.kMatrixAttribute,
            "string": MFn.kTypedAttribute,
            "mesh": MFn.kTypedAttribute,
            "data": MFn.kTypedAttribute,
            "int": MFn.kNumericAttribute,
            "float": MFn.kNumericAttribute,
            "bool": MFn.kNumericAttribute,
            "vec3": MFn.kNumericAttribute,
        }.get(typ, MFn.kNumericAttribute)
        return o

    def setClean(self):
        return None

    def asBool(self):
        return bool(self._num())

    def asChar(self):
        return int(self._num())

    def asUChar(self):
        return int(self._num()) & 0xFF

    def asShort(self):
        return int(self._num())

    asLong = asShort
    asInt = asShort

    def asInt64(self):
        return int(self._num())

    def asAddr(self):
        return 0

    def asFloat(self):
        return _f32(self._num())

    def asDouble(self):
        return float(self._num())

    def asDistance(self):
        return MDistance(float(self._num()), MDistance.kCentimeters)

    def asAngle(self):
        return MAngle(float(self._num()), MAngle.kRadians)

    def asTime(self):
        return MTime(float(self._num()))

    def asShort2(self):
        return tuple(int(x) for x in self._axis(2))

    asLong2 = asShort2
    asInt2 = asShort2

    def asFloat2(self):
        return tuple(_f32(float(x)) for x in self._axis(2))

    def asDouble2(self):
        return tuple(float(x) for x in self._axis(2))

    def asShort3(self):
        return tuple(int(x) for x in self._axis(3))

    asLong3 = asShort3
    asInt3 = asShort3

    def asFloat3(self):
        return tuple(_f32(float(x)) for x in self._axis(3))

    def asDouble3(self):
        return tuple(float(x) for x in self._axis(3))

    def asDouble4(self):
        return tuple(float(x) for x in self._axis(4))

    def asVector(self):
        return MVector(self._triple())

    def asFloatVector(self):
        return MFloatVector(self._triple())

    def asMatrix(self):
        return MMatrix(self._v) if isinstance(self._v, (list, tuple)) and len(self._v) == 16 else MMatrix()

    def asFloatMatrix(self):
        return MFloatMatrix(self.asMatrix())

    def asString(self):
        return "" if self._v is None else str(self._v)

    def _data_object(self):
        if isinstance(self._v, MObject):
            return MObject(self._v)
        return MObject()

    def asNurbsCurve(self):
        return self._data_object()

    asNurbsCurveTransformed = asNurbsCurve

    def asNurbsSurface(self):
        return self._data_object()

    asNurbsSurfaceTransformed = asNurbsSurface

    def asMesh(self):
        return self._data_object()

    asMeshTransformed = asMesh

    def asSubdSurface(self):
        return self._data_object()

    asSubdSurfaceTransformed = asSubdSurface

    def geometryTransformMatrix(self):
        return MMatrix()

    def asPluginData(self):
        v = self._v
        px = globals().get("MPxData")
        if px is not None and isinstance(v, px):
            return v
        if isinstance(v, dict) and "$data" in v:
            return _iaz.data_get(v["$data"])
        return None

    # -- the setters

    def setBool(self, v):
        return self._write(bool(v))

    def setChar(self, v):
        return self._write(int(v))

    setShort = setChar
    setInt = setChar
    setInt64 = setChar

    def setFloat(self, v):
        return self._write(_f32(float(v)))

    def setDouble(self, v):
        return self._write(float(v))

    def setMMatrix(self, m):
        return self._write([m[r][c] for r in range(4) for c in range(4)])

    setMFloatMatrix = setMMatrix
    setMatrix = setMMatrix

    def setMVector(self, v):
        return self._write([v[0], v[1], v[2]])

    setMFloatVector = setMVector

    def setMDistance(self, d):
        return self._write(d.asCentimeters())

    def setMAngle(self, a):
        return self._write(a.asRadians())

    def setMTime(self, t):
        return self._write(t.value)

    def set2Short(self, x, y):
        return self._write([int(x), int(y)])

    set2Int = set2Short

    def set2Float(self, x, y):
        return self._write([_f32(float(x)), _f32(float(y))])

    def set2Double(self, x, y):
        return self._write([float(x), float(y)])

    def set3Short(self, x, y, z):
        return self._write([int(x), int(y), int(z)])

    set3Int = set3Short

    def set3Float(self, x, y, z):
        return self._write([_f32(float(x)), _f32(float(y)), _f32(float(z))])

    def set3Double(self, x, y, z):
        return self._write([float(x), float(y), float(z)])

    def set4Double(self, x, y, z, w):
        return self._write([float(x), float(y), float(z), float(w)])

    def setString(self, v):
        return self._write(str(v))

    def set(self, *args):
        if len(args) == 1:
            v = args[0]
            if isinstance(v, MObject):
                return self.setMObject(v)
            px = globals().get("MPxData")
            if px is not None and isinstance(v, px):
                return self.setMPxData(v)
            if isinstance(v, str):
                return self.setString(v)
            if isinstance(v, bool):
                return self.setBool(v)
            if isinstance(v, int):
                return self.setInt(v)
            if isinstance(v, float):
                return self.setDouble(v)
            if isinstance(v, MMatrix):
                return self.setMMatrix(v)
            if isinstance(v, MFloatMatrix):
                return self.setMFloatMatrix(v)
            if isinstance(v, MVector):
                return self.setMVector(v)
            if isinstance(v, MFloatVector):
                return self.setMFloatVector(v)
            if isinstance(v, MTime):
                return self.setMTime(v)
            if isinstance(v, MAngle):
                return self.setMAngle(v)
            if isinstance(v, MDistance):
                return self.setMDistance(v)
            if isinstance(v, (list, tuple)):
                args = tuple(v)
            else:
                _fail(message="The value cannot be set on this handle")
        if len(args) == 2:
            return self.set2Double(*args)
        if len(args) == 3:
            return self.set3Double(*args)
        if len(args) == 4:
            return self.set4Double(*args)
        _fail(message="set takes a value, a pair, a triple or a quadruple")

    def asMObject(self):
        return self.data()

    def setMObject(self, data):
        if isinstance(data, MObject):
            return self._write(data)
        _fail()

    def setMPxData(self, data):
        px = globals().get("MPxData")
        if px is not None and not isinstance(data, px):
            _fail()
        return self._write(data)

    def asGenericBool(self):
        return bool(self._num())

    def asGenericChar(self):
        return int(self._num()) & 0xFF

    def asGenericShort(self):
        return int(self._num())

    asGenericInt = asGenericShort
    asGenericInt64 = asGenericShort

    def asGenericFloat(self):
        return _f32(float(self._num()))

    def asGenericDouble(self):
        return float(self._num())

    def setGenericBool(self, value, force=False):
        return self._write(bool(value))

    def setGenericChar(self, value, force=False):
        return self._write(int(value) & 0xFF)

    def setGenericShort(self, value, force=False):
        return self._write(int(value))

    setGenericInt = setGenericShort
    setGenericInt64 = setGenericShort

    def setGenericFloat(self, value, force=False):
        return self._write(_f32(float(value)))

    def setGenericDouble(self, value, force=False):
        return self._write(float(value))

    def child(self, attr):
        name = _iattr_name(attr)
        if isinstance(self._v, dict) and name in self._v:
            host, value = self._v[name]
            return MDataHandle(self._block, host, value, element=self._element)
        kids = self._block._children.get(self._attr) if self._block is not None else None
        if isinstance(self._v, (list, tuple)) and kids and name in kids:
            return MDataHandle(self._block, name, self._v[kids.index(name)])
        return self._block.inputValue(attr) if self._block is not None else MDataHandle()

    def datablock(self, status=None):
        _istatus(status)
        return self._block if self._block is not None else MDataBlock()

    def assign(self, other):
        if not isinstance(other, MDataHandle):
            _fail()
        self._v = other._v
        self._attr = other._attr
        self._element = other._element
        if self._block is not None:
            self._block._write(self._attr, self._v, self._element)
        return None

    def asFalloffFunction(self):
        return 0

    @staticmethod
    def className():
        return "MDataHandle"


class MArrayDataHandle:
    """The elements of an array attribute, with the logical index and the walk over them."""

    def __init__(self, block=None, attr=None, elements=None):
        if isinstance(block, MDataHandle):
            block, attr = block._block, block._attr
        self._block = block
        self._attr = attr
        self._els = [list(e) for e in (elements or [])]
        self._k = 0

    def __len__(self):
        return len(self._els)

    def elementCount(self, status=None):
        _istatus(status)
        return len(self._els)

    def elementLogicalIndex(self, status=None):
        if not self._els or self._k >= len(self._els):
            _istatus(status, MStatus.kFailure)
            _fail(message="Array has no element at the current index")
        _istatus(status)
        return self._els[self._k][0]

    def elementIndex(self, status=None):
        return self.elementLogicalIndex(status)

    def jumpToPhysicalElement(self, i, status=None):
        if not 0 <= int(i) < len(self._els):
            _istatus(status, MStatus.kFailure)
            _fail(message="Physical index out of range")
        self._k = int(i)
        _istatus(status)
        return None

    def jumpToLogicalElement(self, i, status=None):
        for k, e in enumerate(self._els):
            if e[0] == int(i):
                self._k = k
                _istatus(status)
                return None
        _istatus(status, MStatus.kFailure)
        _fail(message="No element at that index")

    def jumpToElement(self, i, status=None):
        return self.jumpToLogicalElement(i, status)

    def jumpToArrayElement(self, i, status=None):
        return self.jumpToPhysicalElement(i, status)

    def next(self, status=None):
        if self._k + 1 >= len(self._els):
            _istatus(status, MStatus.kFailure)
            return False
        self._k += 1
        _istatus(status)
        return True

    def isDone(self):
        return self._k >= len(self._els)

    def inputValue(self, status=None):
        if not self._els or self._k >= len(self._els):
            _istatus(status, MStatus.kFailure)
            _fail(message="Array has no element at the current index")
        e = self._els[self._k]
        _istatus(status)
        return MDataHandle(self._block, self._attr, e[1], element=e[0])

    outputValue = inputValue

    def _nested(self, status=None):
        if not self._els or self._k >= len(self._els):
            _istatus(status, MStatus.kFailure)
            _fail(message="Array has no element at the current index")
        v = self._els[self._k][1]
        _istatus(status)
        if isinstance(v, list) and all(isinstance(e, (list, tuple)) and len(e) == 2 for e in v):
            return MArrayDataHandle(self._block, self._attr, v)
        return MArrayDataHandle(self._block, self._attr, [])

    def inputArrayValue(self, status=None):
        return self._nested(status)

    outputArrayValue = inputArrayValue

    def builder(self, status=None):
        _istatus(status)
        return MArrayDataBuilder(self._block, self._attr, self._els)

    def set(self, builder, status=None):
        if not isinstance(builder, MArrayDataBuilder) or builder._attr != self._attr:
            _istatus(status, MStatus.kFailure)
            _fail(message="The builder is for another array")
        written = self._block._out.get(self._attr, {}) if self._block is not None else {}
        els = []
        for e in builder._els:
            v = written.get(e[0], e[1]) if not isinstance(e[1], dict) else e[1]
            els.append([e[0], v])
        self._els = els
        self._k = min(self._k, len(els) - 1) if els else 0
        if self._block is not None:
            self._block._values[self._attr] = [[e[0], e[1]] for e in els]
            self._block._out.pop(self._attr, None)
        _istatus(status)
        return self

    def addElement(self, i, status=None):
        kids = self._block._groups.get(self._attr) if self._block is not None else None
        if kids:
            v = {c: (h, d) for c, (h, d) in kids.items()}
            self._els.append([int(i), v])
            self._els.sort(key=lambda e: e[0])
            for k, e in enumerate(self._els):
                if e[0] == int(i):
                    self._k = k
            _istatus(status)
            return MDataHandle(self._block, self._attr, v, element=int(i))
        self._els.append([int(i), None])
        self._els.sort(key=lambda e: e[0])
        for k, e in enumerate(self._els):
            if e[0] == int(i):
                self._k = k
        _istatus(status)
        return MDataHandle(self._block, self._attr, None, element=int(i))

    def setAllClean(self, status=None):
        _istatus(status)
        return None

    def setClean(self, status=None):
        return self.setAllClean(status)

    @staticmethod
    def className():
        return "MArrayDataHandle"


class MArrayDataBuilder:
    """An array attribute's elements under construction: add, remove, then hand back with MArrayDataHandle.set()."""

    def __init__(self, block=None, attr=None, elements=None, status=None):
        self._block = block if isinstance(block, MDataBlock) else None
        self._grow = 1
        count = None
        if self._block is not None:
            self._attr = _iattr_name(attr)
            if isinstance(elements, list):
                self._els = [[e[0], e[1]] for e in elements]
            else:
                count = elements if isinstance(elements, int) and not isinstance(elements, bool) else None
                have = self._block._values.get(self._attr)
                self._els = [[e[0], e[1]] for e in have] if isinstance(have, list) else []
        else:
            self._attr = _iattr_name(block)
            count = attr if isinstance(attr, int) and not isinstance(attr, bool) else None
            self._els = []
        if count is not None:
            while len(self._els) < int(count):
                at = max((e[0] for e in self._els), default=-1) + 1
                self._els.append([at, self._value(False)])
        _istatus(status)

    @staticmethod
    def className():
        return "MArrayDataBuilder"

    def __len__(self):
        return len(self._els)

    def elementCount(self, status=None):
        _istatus(status)
        return len(self._els)

    def _value(self, nested):
        if nested:
            return []
        if self._block is None:
            return 0.0
        kids = self._block._groups.get(self._attr)
        if kids:
            return {c: (h, d) for c, (h, d) in kids.items()}
        return 0.0

    def _put(self, i, value):
        i = int(i)
        for e in self._els:
            if e[0] == i:
                e[1] = value
                return None if self._block is None else MDataHandle(self._block, self._attr, value, element=i)
        self._els.append([i, value])
        self._els.sort(key=lambda e: e[0])
        return None if self._block is None else MDataHandle(self._block, self._attr, value, element=i)

    def addElement(self, i, status=None):
        _istatus(status)
        return self._put(i, self._value(False))

    def addLast(self, status=None):
        _istatus(status)
        at = self._els[-1][0] + self._grow if self._els else 0
        return self._put(at, self._value(False))

    def addElementArray(self, i, status=None):
        _istatus(status)
        h = self._put(i, self._value(True))
        return MArrayDataHandle(self._block, self._attr, h._v if h is not None else [])

    def addLastArray(self, status=None):
        _istatus(status)
        at = self._els[-1][0] + self._grow if self._els else 0
        return self.addElementArray(at)

    def removeElement(self, i, status=None):
        self._els = [e for e in self._els if e[0] != int(i)]
        _istatus(status)
        return self

    def growArray(self, amount, status=None):
        _istatus(status)
        self.setGrowSize(amount)
        return self

    def setGrowSize(self, size, status=None):
        self._grow = max(1, int(size))
        _istatus(status)
        return self


class MDataBlock:
    """A node's attribute values while a compute runs, or a block built from plain values for the API."""

    def __init__(self, values=None, units=None, children=None, time=None, attrs=None, node_id=None):
        if isinstance(values, MDataBlock):
            other = values
            self._values = other._values
            self._units = other._units
            self._children = other._children
            self._out = other._out
            self._time = other._time
            self._clean = set(other._clean)
            self._attrs = other._attrs
            self._node_id = other._node_id
            self._groups = other._groups
            self._ctx = other._ctx
            return
        self._values = values if values is not None else {}
        self._units = units if units is not None else {}
        self._children = children if children is not None else {}
        self._out = {}
        self._time = time if time is not None else MTime()
        self._clean = set()
        self._attrs = attrs or []
        self._node_id = node_id
        self._groups = {}
        self._ctx = MDGContext()

    def _spec(self, attr):
        for d in self._attrs:
            if attr in (d.get("name"), d.get("short")):
                return d
            if attr in (d.get("children") or []) or attr in (d.get("childShort") or []):
                return {"name": attr, "short": attr, "type": "float"}
        return None

    def _name(self, a):
        n = _iattr_name(a)
        if n is None:
            _fail()
        return n

    def _handle(self, a):
        n = self._name(a)
        if n in self._values:
            return MDataHandle(self, n, self._values[n])
        for parent, kids in self._children.items():
            if n in kids:
                v = self._values.get(parent)
                return MDataHandle(self, parent, v).child(n) if isinstance(v, (list, tuple)) else MDataHandle(self, n, 0.0)
        _fail(message="Attribute is not on this node")

    def inputValue(self, a, status=None):
        _istatus(status)
        return self._handle(a)

    outputValue = inputValue

    def _array(self, a):
        n = self._name(a)
        if n in self._groups:
            kids = self._groups[n]
            els = {}
            for child, (host, _) in kids.items():
                for k, v in self._values.get(host) or []:
                    els.setdefault(k, {})[child] = (host, v)
            for k in els:
                for child, (host, default) in kids.items():
                    els[k].setdefault(child, (host, default))
            return MArrayDataHandle(self, n, [[k, els[k]] for k in sorted(els)])
        v = self._values.get(n)
        if not isinstance(v, list):
            _fail(message="Attribute is not an array")
        return MArrayDataHandle(self, n, [list(e) for e in v])

    def inputArrayValue(self, a, status=None):
        _istatus(status)
        return self._array(a)

    outputArrayValue = inputArrayValue

    def setClean(self, a, status=None):
        self._clean.add(self._name(a))
        _istatus(status)
        return self

    def isClean(self, a, status=None):
        _istatus(status)
        return self._name(a) in self._clean

    def context(self, status=None):
        _istatus(status)
        return self._ctx

    def setContext(self, ctx, status=None):
        self._ctx = ctx if isinstance(ctx, MDGContext) else MDGContext(ctx)
        _istatus(status)
        return self

    def _write(self, attr, v, element):
        if element is not None:
            self._out.setdefault(attr, {})[element] = v
        else:
            self._values[attr] = v
            self._out[attr] = v

    @staticmethod
    def className():
        return "MDataBlock"


# ---------------------------------------------------------------------------------------------------------------------
# MIteratorType


class MIteratorType:
    """What an iterator admits: one MFn type or a filter list, and the kind of object it hands back."""

    kMObject = 0
    kMDagPathObject = 1
    kMPlugObject = 2

    def __init__(self, other=None, status=None):
        self._filter_type = MFn.kInvalid
        self._filter_list = []
        self._list_enabled = False
        self._object_type = MIteratorType.kMObject
        if isinstance(other, MIteratorType):
            self._filter_type = other._filter_type
            self._filter_list = list(other._filter_list)
            self._list_enabled = other._list_enabled
            self._object_type = other._object_type
        elif isinstance(other, MStatus):
            status = other
        _istatus(status)

    def setFilterType(self, filterType, status=None):
        self._filter_type = int(filterType)
        self._list_enabled = False
        _istatus(status)
        return None

    def setFilterList(self, listOfFilters, status=None):
        self._filter_list = [int(value) for value in listOfFilters]
        self._list_enabled = True
        _istatus(status)
        return None

    def setObjectType(self, objectType, status=None):
        self._object_type = int(objectType)
        _istatus(status)
        return None

    def getFilterType(self, status=None):
        _istatus(status)
        return self._filter_type

    def getFilterList(self, listOfFilters, status=None):
        listOfFilters[:] = list(self._filter_list)
        _istatus(status)
        return MStatus()

    def getObjectType(self, status=None):
        _istatus(status)
        return self._object_type

    def filterListEnabled(self):
        return self._list_enabled

    @staticmethod
    def className():
        return "MIteratorType"


# ---------------------------------------------------------------------------------------------------------------------
# DAG and dependency-graph iterators


def _ifilter_type(filter):
    if isinstance(filter, MIteratorType):
        return filter._filter_type, list(filter._filter_list), filter._list_enabled
    return filter, [], False


def _imatches(obj, filter):
    if filter == MFn.kInvalid:
        return True
    try:
        return obj.hasFn(filter)
    except Exception:
        return False


class MItDag:
    """Walks the DAG depth first or breadth first, from the world or from one root."""

    kInvalidType = 0
    kDepthFirst = 1
    kBreadthFirst = 2

    def __init__(self, traversalType=kDepthFirst, filterType=MFn.kInvalid):
        if isinstance(traversalType, MIteratorType):
            filterType, _, _ = _ifilter_type(traversalType)
            traversalType = MItDag.kDepthFirst
        self._root = None
        self._under_world = False
        self.reset(None, traversalType, filterType)

    def reset(self, root=None, traversalType=None, filterType=None):
        if traversalType is not None:
            self._trav = traversalType
        if filterType is not None:
            self._filter = filterType
        if root is not None:
            self._root = root._leaf() if isinstance(root, MDagPath) else _icheck_node(root)
        if self._root:
            self._stack = [(self._root, 0)]
        else:
            self._stack = [(r, 0) for r in _iapi("node.roots") if _iapi("node.info", id=r)["dag"]]
            if self._trav == MItDag.kDepthFirst:
                self._stack.reverse()
        self._cur = None
        self._advance()
        return self

    def _advance(self):
        while self._stack:
            if self._trav == MItDag.kDepthFirst:
                id, depth = self._stack.pop()
            else:
                id, depth = self._stack.pop(0)
            info = _iapi("node.info", id=id)
            if not info:
                continue
            kids = [(k, depth + 1) for k in info["children"]]
            if self._trav == MItDag.kDepthFirst:
                self._stack.extend(reversed(kids))
            else:
                self._stack.extend(kids)
            if self._filter == MFn.kInvalid or _inode(id).hasFn(self._filter):
                self._cur = (id, depth)
                return
        self._cur = None

    def isDone(self, status=None):
        _istatus(status)
        return self._cur is None

    def next(self, status=None):
        _istatus(status)
        self._advance()
        return self

    def prune(self, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            return self
        kids = set(_iapi("node.info", id=self._cur[0])["children"])
        self._stack = [e for e in self._stack if e[0] not in kids]
        _istatus(status)
        return self

    def currentItem(self, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _inode(self._cur[0])

    item = currentItem

    def getPath(self, path=None, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        p = MDagPath(MDagPath._of(self._cur[0]))
        if path is None:
            return p
        _copy(path, p)
        return None

    def getAllPaths(self, arr, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _iout(arr, [MDagPath(MDagPath._of(self._cur[0]))])
        _istatus(status)
        return None

    def fullPathName(self, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _iapi("node.info", id=self._cur[0])["full"]

    def partialPathName(self, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _iapi("node.info", id=self._cur[0])["path"]

    def depth(self, status=None):
        _istatus(status)
        return self._cur[1] if self._cur else 0

    def root(self, status=None):
        _istatus(status)
        return _inode(self._root) if self._root else _iworld()

    def instanceCount(self, total=False, status=None):
        _istatus(status)
        return 1

    def isInstanced(self, indirect=True, status=None):
        _istatus(status)
        return False

    def traversalType(self, status=None):
        _istatus(status)
        return self._trav

    def getType(self, status=None):
        _istatus(status)
        return self._trav

    def traverseUnderWorld(self, flag, status=None):
        self._under_world = bool(flag)
        _istatus(status)
        return None

    def willTraverseUnderWorld(self, status=None):
        _istatus(status)
        return self._under_world

    @staticmethod
    def className():
        return "MItDag"


class MItDependencyNodes:
    """Every node in the scene, or those of one MFn type."""

    def __init__(self, filterType=MFn.kInvalid):
        if isinstance(filterType, MIteratorType):
            filterType, _, _ = _ifilter_type(filterType)
        self._filter = filterType
        self.reset()

    def reset(self, filterType=None, status=None):
        if filterType is not None:
            self._filter = filterType
        self._ids = _iapi("node.all")
        self._i = -1
        self.next()
        _istatus(status)
        return self

    def next(self, status=None):
        self._i += 1
        while self._i < len(self._ids) and self._filter != MFn.kInvalid and not _inode(self._ids[self._i]).hasFn(self._filter):
            self._i += 1
        _istatus(status)
        return self

    def isDone(self, status=None):
        _istatus(status)
        return self._i >= len(self._ids)

    def thisNode(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _inode(self._ids[self._i])

    item = thisNode

    @staticmethod
    def className():
        return "MItDependencyNodes"


class MItDependencyGraph:
    """Walks nodes or plugs through the dependency graph, upstream or downstream."""

    kDownstream = 0
    kUpstream = 1
    kDepthFirst = 0
    kBreadthFirst = 1
    kNodeLevel = 0
    kPlugLevel = 1
    kDependsOn = 0
    kConnectedTo = 1
    kEvaluationGraph = 2

    def __init__(self, root, filter=MFn.kInvalid, direction=kDownstream, traversal=kDepthFirst, level=None, relationship=kDependsOn):
        if isinstance(filter, MIteratorType):
            filter, _, _ = _ifilter_type(filter)
        if isinstance(root, MPlug):
            self._root_id = root._info()["node"]
            self._root_plug = MPlug(root)
        else:
            self._root_id = _icheck_node(root)
            self._root_plug = None
        if level is None:
            level = MItDependencyGraph.kPlugLevel if self._root_plug is not None else MItDependencyGraph.kNodeLevel
        self._filter = self._initial_filter = filter
        self._dir, self._trav, self._level = direction, traversal, level
        self._relationship = relationship
        self._prune_filter = False
        self._world_space = False
        self.reset()

    def reset(self, status=None):
        self._stack = [(self._root_id, self._root_plug, (self._root_id,), (self._root_plug,))]
        self._seen = set()
        self._visited = []
        self._cur = None
        self._prev = None
        self._advance()
        _istatus(status)
        return self

    def resetTo(self, root, filter=MFn.kInvalid, direction=kDownstream, traversal=kDepthFirst, level=None, relationship=kDependsOn, status=None):
        self.__init__(root, filter, direction, traversal, level, relationship)
        _istatus(status)
        return self

    def _item_key(self, id, plug):
        if self._level == MItDependencyGraph.kPlugLevel and plug is not None:
            return ("plug", plug.name())
        return ("node", id)

    def _node_neighbours(self, id):
        out = []
        for s, d in _iapi("node.connections", id=id):
            sid, _ = _isplit_plug(s)
            did, _ = _isplit_plug(d)
            if self._dir == MItDependencyGraph.kDownstream and sid == id and did != id:
                out.append((did, _iplug_named(d)))
            elif self._dir == MItDependencyGraph.kUpstream and did == id and sid != id:
                out.append((sid, _iplug_named(s)))
        return out

    def _plug_neighbours(self, plug):
        out = []
        name = plug.name()
        id = plug._info()["node"]
        for s, d in _iapi("node.connections", id=id):
            if self._dir == MItDependencyGraph.kDownstream and s == name and d != name:
                out.append((_isplit_plug(d)[0], _iplug_named(d)))
            elif self._dir == MItDependencyGraph.kUpstream and d == name and s != name:
                out.append((_isplit_plug(s)[0], _iplug_named(s)))
        return out

    def _neighbours(self, id, plug, node_path, plug_path):
        if self._level == MItDependencyGraph.kPlugLevel and plug is not None:
            pairs = self._plug_neighbours(plug)
        else:
            pairs = self._node_neighbours(id)
        return [(nid, p, node_path + (nid,), plug_path + (p,)) for nid, p in pairs]

    def _advance(self):
        while self._stack:
            entry = self._stack.pop() if self._trav == MItDependencyGraph.kDepthFirst else self._stack.pop(0)
            id, plug, node_path, plug_path = entry
            key = self._item_key(id, plug)
            if key in self._seen:
                continue
            self._seen.add(key)
            matches = self._filter == MFn.kInvalid or _inode(id).hasFn(self._filter)
            if not (self._prune_filter and not matches):
                nxt = self._neighbours(id, plug, node_path, plug_path)
                self._stack.extend(reversed(nxt) if self._trav == MItDependencyGraph.kDepthFirst else nxt)
            if matches:
                if self._cur is not None:
                    self._prev = self._cur
                self._cur = entry
                self._visited.append((id, plug))
                return
        if self._cur is not None:
            self._prev = self._cur
        self._cur = None

    def isDone(self, status=None):
        _istatus(status)
        return self._cur is None

    def next(self, status=None):
        _istatus(status)
        self._advance()
        return self

    def prune(self, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            return self
        id, plug, _, _ = self._cur
        if self._level == MItDependencyGraph.kPlugLevel and plug is not None:
            away = {p.name() for _, p in self._plug_neighbours(plug)}
            self._stack = [e for e in self._stack if e[1] is None or e[1].name() not in away]
        else:
            away = {n for n, _ in self._node_neighbours(id)}
            self._stack = [e for e in self._stack if e[0] not in away]
        _istatus(status)
        return self

    def currentNode(self, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _inode(self._cur[0])

    currentItem = currentNode

    def thisNode(self, status=None):
        return self.currentNode(status)

    def currentPlug(self, status=None):
        if self._cur is None or self._cur[1] is None:
            return MPlug()
        return MPlug(self._cur[1])

    thisPlug = currentPlug

    def previousPlug(self):
        if self._prev is None or self._prev[1] is None:
            return MPlug()
        return MPlug(self._prev[1])

    def thisNodeHasUnknownType(self, status=None):
        _istatus(status)
        return False

    def nodeDepth(self, status=None):
        _istatus(status)
        return len(self._cur[2]) - 1 if self._cur is not None else 0

    def rootNode(self, status=None):
        _istatus(status)
        return _inode(self._root_id)

    def rootPlug(self, status=None):
        _istatus(status)
        return MPlug(self._root_plug) if self._root_plug else MPlug()

    def getNodesVisited(self, arr=None, status=None):
        got = MObjectArray([_inode(i) for i, _ in self._visited])
        _istatus(status)
        return _iout(arr, got)

    def getPlugsVisited(self, arr=None, status=None):
        got = MPlugArray([p for _, p in self._visited if p is not None])
        _istatus(status)
        return _iout(arr, got)

    def getNodePath(self, path=None, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        got = MObjectArray([_inode(i) for i in self._cur[2]])
        _istatus(status)
        return _iout(path, got)

    def getPlugPath(self, path=None, status=None):
        if self._cur is None:
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        got = MPlugArray([p for p in self._cur[3] if p is not None])
        _istatus(status)
        return _iout(path, got)

    def currentFilter(self, status=None):
        _istatus(status)
        return self._filter

    def setCurrentFilter(self, filter=MFn.kInvalid, status=None):
        self._filter = filter
        _istatus(status)
        return None

    def resetFilter(self, status=None):
        self._filter = self._initial_filter
        _istatus(status)
        return None

    def isPruningOnFilter(self, status=None):
        _istatus(status)
        return self._prune_filter

    def enablePruningOnFilter(self, status=None):
        self._prune_filter = True
        _istatus(status)
        return None

    def disablePruningOnFilter(self, status=None):
        self._prune_filter = False
        _istatus(status)
        return None

    def isDirectionDownStream(self, status=None):
        _istatus(status)
        return self._dir == MItDependencyGraph.kDownstream

    def currentDirection(self, status=None):
        _istatus(status)
        return self._dir

    def toggleDirection(self, status=None):
        self._dir = MItDependencyGraph.kUpstream if self._dir == MItDependencyGraph.kDownstream else MItDependencyGraph.kDownstream
        self.reset()
        _istatus(status)
        return None

    def isTraversalDepthFirst(self, status=None):
        _istatus(status)
        return self._trav == MItDependencyGraph.kDepthFirst

    def currentTraversal(self, status=None):
        _istatus(status)
        return self._trav

    def toggleTraversal(self, status=None):
        self._trav = MItDependencyGraph.kBreadthFirst if self._trav == MItDependencyGraph.kDepthFirst else MItDependencyGraph.kDepthFirst
        self.reset()
        _istatus(status)
        return None

    def atNodeLevel(self, status=None):
        _istatus(status)
        return self._level == MItDependencyGraph.kNodeLevel

    def currentLevel(self, status=None):
        _istatus(status)
        return self._level

    def toggleLevel(self, status=None):
        self._level = MItDependencyGraph.kPlugLevel if self._level == MItDependencyGraph.kNodeLevel else MItDependencyGraph.kNodeLevel
        self.reset()
        _istatus(status)
        return None

    def currentRelationship(self, status=None):
        _istatus(status)
        return self._relationship

    def setCurrentRelationship(self, relationship, status=None):
        if relationship not in (MItDependencyGraph.kDependsOn, MItDependencyGraph.kConnectedTo, MItDependencyGraph.kEvaluationGraph):
            _istatus(status, MStatus.kFailure)
            _fail(message="Unknown relationship")
        self._relationship = relationship
        self.reset()
        _istatus(status)
        return None

    def setTraversalOverWorldSpaceDependents(self, on, status=None):
        self._world_space = bool(on)
        _istatus(status)
        return None

    def isTraversingOverWorldSpaceDependents(self, status=None):
        _istatus(status)
        return self._world_space

    @staticmethod
    def className():
        return "MItDependencyGraph"


class MItSelectionList:
    """Walks a selection list, optionally keeping only items of one type."""

    kUnknownItem = -1
    kDagSelectionItem = 0
    kAnimSelectionItem = 1
    kDNselectionItem = 2
    kPlugSelectionItem = 3

    def __init__(self, sel=None, filter=MFn.kInvalid):
        self._sel = sel if sel is not None else MSelectionList()
        self._filter = filter
        self.reset()

    def _plug_at(self, i):
        try:
            p = self._sel.getPlug(i)
        except Exception:
            return None
        return p if p is not None and not p.isNull() else None

    def _comp_at(self, i):
        try:
            c = self._sel.getComponent(i)
        except Exception:
            return None
        if isinstance(c, tuple):
            c = c[1] if len(c) > 1 else None
        return c if c is not None and not c.isNull() else None

    def _node_at(self, i):
        try:
            o = self._sel.getDependNode(i)
        except Exception:
            return None
        return o

    def _keeps(self, i):
        if self._filter == MFn.kInvalid:
            return True
        comp = self._comp_at(i)
        if comp is not None and comp.hasFn(self._filter):
            return True
        node = self._node_at(i)
        if node is not None and node.hasFn(self._filter):
            return True
        if self._plug_at(i) is None and comp is None and node is not None and node._kind == "node":
            below = _ishape_below(node._id)
            return below != node._id and _inode(below).hasFn(self._filter)
        return False

    def _skip(self):
        while self._i < self._sel.length() and not self._keeps(self._i):
            self._i += 1

    def reset(self, status=None):
        self._i = 0
        self._skip()
        _istatus(status)
        return self

    def setFilter(self, filter, status=None):
        self._filter = filter
        self._i = 0
        self._skip()
        _istatus(status)
        return self

    def isDone(self, status=None):
        _istatus(status)
        return self._i >= self._sel.length()

    def next(self, status=None):
        self._i += 1
        self._skip()
        _istatus(status)
        return self

    def itemType(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        if self._plug_at(self._i) is not None:
            return MItSelectionList.kPlugSelectionItem
        node = self._node_at(self._i)
        info = _iapi("node.info", id=node._id) if node is not None and node._kind == "node" else None
        return MItSelectionList.kDagSelectionItem if info and info["dag"] else MItSelectionList.kDNselectionItem

    def getDagPath(self, path=None, comp=None, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        p = self._sel.getDagPath(self._i)
        _istatus(status)
        if path is None and comp is None:
            return p
        if path is not None:
            _copy(path, p)
        if comp is not None:
            c = self._comp_at(self._i)
            if c is not None:
                _copy(comp, c)
        return None

    def getDependNode(self, obj=None, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        node = self._node_at(self._i)
        _istatus(status)
        return _iout(obj, node if node is not None else MObject())

    def getPlug(self, plug=None, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        p = self._plug_at(self._i)
        _istatus(status)
        return _iout(plug, p if p is not None else MPlug())

    def getComponent(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        c = self._comp_at(self._i)
        return c if c is not None else MObject()

    def hasComponents(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return self._comp_at(self._i) is not None

    def getStrings(self, arr=None, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        try:
            got = self._sel.getSelectionStrings(self._i)
        except Exception:
            got = []
        if isinstance(got, str):
            got = [got]
        _istatus(status)
        return _iout(arr, got)

    @staticmethod
    def className():
        return "MItSelectionList"


# ---------------------------------------------------------------------------------------------------------------------
# Edits and instancers


class MItEdits:
    """Walks the edit records an object owns, newest first or oldest first as asked."""

    SUCCESSFUL_EDITS = 0
    ALL_EDITS = 1
    kForward = 0
    kReverse = 1

    def __init__(self, editsOwner, targetNode=None, editStatus=ALL_EDITS, direction=kForward):
        if not isinstance(editsOwner, MObject):
            _fail(message="MItEdits needs an object that owns edits")
        if targetNode is None:
            targetNode = MObject.kNullObj
        if not isinstance(targetNode, (MObject, str)):
            _fail(message="MItEdits target must be an object or a node name")
        self._owner = editsOwner
        self._target = targetNode
        self._status = int(editStatus)
        self._direction = int(direction)

    def __iter__(self):
        return self

    def __next__(self):
        if self.isDone():
            raise StopIteration
        self.next()
        return self

    def reset(self, status=None):
        _istatus(status)
        return self

    def next(self, status=None):
        _istatus(status)
        return self

    def isDone(self, status=None):
        _istatus(status)
        return True

    def isReverse(self, status=None):
        _istatus(status)
        return self._direction == MItEdits.kReverse

    def currentEditString(self, status=None):
        _istatus(status)
        return ""

    def currentEditType(self, status=None):
        _istatus(status)
        return 0

    def removeCurrentEdit(self, status=None):
        _istatus(status, MStatus.kFailure)
        return False

    def edit(self):
        return None

    def addRemoveAttrEdit(self):
        return None

    def setAttrEdit(self):
        return None

    def parentingEdit(self):
        return None

    def fcurveEdit(self):
        return None

    def connectDisconnectEdit(self):
        return None

    @staticmethod
    def className():
        return "MItEdits"


class MItInstancer:
    """Walks particle instancer data; the host keeps none, so the walk is empty."""

    def __init__(self):
        self._done = True
        self._matrix = MMatrix()

    def reset(self, status=None):
        self._done = True
        _istatus(status)
        return None

    def next(self, status=None):
        self._done = True
        _istatus(status)
        return None

    def nextParticle(self, status=None):
        self._done = True
        _istatus(status)
        return None

    def nextInstancer(self, status=None):
        self._done = True
        _istatus(status)
        return None

    def isDone(self, status=None):
        _istatus(status)
        return self._done

    def instancer(self, status=None):
        _istatus(status)
        return MObject()

    def instancerPath(self, status=None):
        _istatus(status)
        return MDagPath()

    def path(self, status=None):
        _istatus(status)
        return MDagPath()

    def matrix(self, status=None):
        _istatus(status)
        return MMatrix(self._matrix)

    def instancerId(self, status=None):
        _istatus(status)
        return 0

    def particleId(self, status=None):
        _istatus(status)
        return 0

    def pathId(self, status=None):
        _istatus(status)
        return 0

    @staticmethod
    def className():
        return "MItInstancer"


# ---------------------------------------------------------------------------------------------------------------------
# Mesh data shared by the geometry and mesh iterators


def _iflush_points():
    """Point edits another 1.0 class holds back (MFnMesh.setPoint) go in before the arrays are read."""
    try:
        import _aztek_main as _main

        if _main._before_call:
            _main._before_call[0]()
    except Exception:
        pass


class _IMesh:
    """A mesh's arrays, decoded once, with the adjacency the iterators ask for."""

    def __init__(self, shape):
        self.shape = int(shape)
        self.reload()

    def reload(self):
        _iflush_points()
        d = _iaz.mesh_arrays(self.shape)
        self.points = _inums("d", d["points"])
        self.counts = _inums("q", d["counts"])
        self.connects = _inums("q", d["connects"])
        self.corner_edges = _inums("q", d["corner_edges"])
        self.edges = _inums("q", d["edges"])
        self.corner_normals = _inums("d", d["corner_normals"])
        self.point_normals = _inums("d", d["point_normals"])
        self.has_uvs = d["has_uvs"]
        self.corner_maps = _inums("q", d["corner_maps"])
        self.map_uvs = _inums("d", d["map_uvs"])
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
        self._ve = None
        self._ef = None
        self._nid = None
        self._tangents = {}
        self._tid = {}
        self._colors = {}

    def compact(self, fn, ids):
        at = {
            MFn.kMeshVertComponent: self.point_at,
            MFn.kMeshEdgeComponent: self.edge_at,
            MFn.kMeshPolygonComponent: self.face_at,
        }.get(fn)
        return [at[i] for i in ids if i in at] if at else list(ids)

    def world(self):
        if self._world is None:
            self._world = MMatrix(_iapi("dag.matrices", id=self.shape)["world"])
        return self._world

    def point(self, i, space=MSpace.kObject):
        if not 0 <= i < self.num_vertices:
            _fail(message="Vertex index out of range")
        p = MPoint(self.points[i * 3], self.points[i * 3 + 1], self.points[i * 3 + 2])
        return p * self.world() if space == MSpace.kWorld else p

    def to_object(self, p, space):
        return MPoint(p) * self.world().inverse() if space == MSpace.kWorld else MPoint(p)

    def dir_out(self, x, y, z, space):
        v = MVector(x, y, z)
        if space == MSpace.kWorld:
            v = v.transformAsNormal(self.world()).normal()
        return v

    def face(self, f):
        if not 0 <= f < self.num_faces:
            _fail(message="Polygon index out of range")
        return self.offsets[f], self.offsets[f + 1]

    def face_vertices(self, f):
        a, b = self.face(f)
        return list(self.connects[a:b])

    def face_edges(self, f):
        a, b = self.face(f)
        return list(self.corner_edges[a:b])

    def edge_ends(self, e):
        if not 0 <= e < self.num_edges:
            _fail(message="Edge index out of range")
        return self.edges[e * 2], self.edges[e * 2 + 1]

    def vertex_faces(self):
        if self._vf is None:
            vf = [[] for _ in range(self.num_vertices)]
            for f in range(self.num_faces):
                for v in self.face_vertices(f):
                    vf[v].append(f)
            self._vf = vf
        return self._vf

    def vertex_edges(self):
        if self._ve is None:
            ve = [[] for _ in range(self.num_vertices)]
            for e in range(self.num_edges):
                ve[self.edges[e * 2]].append(e)
                ve[self.edges[e * 2 + 1]].append(e)
            self._ve = ve
        return self._ve

    def edge_faces(self):
        if self._ef is None:
            ef = [[] for _ in range(self.num_edges)]
            for f in range(self.num_faces):
                for e in self.face_edges(f):
                    ef[e].append(f)
            self._ef = ef
        return self._ef

    def corner(self, f, v):
        a, b = self.face(f)
        for c in range(a, b):
            if self.connects[c] == v:
                return c
        _fail(message="Vertex is not on that polygon")

    def corner_face(self, c):
        return _ibisect.bisect_right(self.offsets, c) - 1

    def corner_normal(self, c, space=MSpace.kObject):
        n = self.corner_normals
        return self.dir_out(n[c * 3], n[c * 3 + 1], n[c * 3 + 2], space)

    def vertex_normal(self, v, space=MSpace.kObject):
        if not 0 <= v < self.num_vertices:
            _fail(message="Vertex index out of range")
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
        return self.dir_out(*MVector(nx, ny, nz).normal(), space)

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
        base = vs[0]
        for i in range(1, len(vs) - 1):
            a = MVector(vs[i].x - base.x, vs[i].y - base.y, vs[i].z - base.z)
            b = MVector(vs[i + 1].x - base.x, vs[i + 1].y - base.y, vs[i + 1].z - base.z)
            total = total + (a ^ b)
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

    def current_uv_set(self):
        try:
            import maya.cmds as cmds

            names = cmds.polyUVSet(_iapi("node.info", id=self.shape)["path"], q=True, currentUVSet=True)
            return (names or ["map1"])[0]
        except Exception:
            return "map1"

    def tangents(self, uv_set=None):
        name = uv_set or self.current_uv_set()
        if name not in self._tangents:
            try:
                self._tangents[name] = _iapi("mesh.tangents", id=self.shape, set=name)["tangents"]
            except RuntimeError:
                self._tangents[name] = []
        return self._tangents[name]

    def tangent_at(self, c, uv_set=None):
        t = self.tangents(uv_set)
        if not t or c * 4 + 3 >= len(t):
            return None
        return t[c * 4], t[c * 4 + 1], t[c * 4 + 2], t[c * 4 + 3]

    def tangent_ids(self, uv_set=None):
        name = uv_set or self.current_uv_set()
        if name not in self._tid:
            t = self.tangents(name)
            ids = [-1] * self.num_corners
            seen = {}
            if t:
                for c in range(self.num_corners):
                    key = (self.connects[c], round(t[c * 4], 5), round(t[c * 4 + 1], 5), round(t[c * 4 + 2], 5), round(t[c * 4 + 3], 5))
                    i = seen.get(key)
                    if i is None:
                        i = seen[key] = len(seen)
                    ids[c] = i
            self._tid[name] = ids
        return self._tid[name]

    def colors(self, color_set=None):
        key = color_set or ""
        if key not in self._colors:
            self._colors[key] = _iapi("mesh.colors", id=self.shape, set=color_set or "")
        return self._colors[key]

    def color_at(self, c, color_set=None):
        d = self.colors(color_set)
        v = d["values"]
        if not v:
            return None
        return v[c * 4], v[c * 4 + 1], v[c * 4 + 2], v[c * 4 + 3]

    def edge_state(self):
        return _iapi("mesh.edge_state", id=self.shape)


def _iwrite_points(shape, flat):
    name = _iapi("node.info", id=shape)["path"]
    pts = [list(flat[i : i + 3]) for i in range(0, len(flat), 3)]
    r = _ijson.loads(_iaz.call("setMeshPoints", _ijson.dumps([name]), _ijson.dumps({"points": pts})))
    if isinstance(r, dict) and "__error__" in r:
        raise RuntimeError(r["__error__"])


def _iwrite_uvs(shape, us, vs):
    name = _iapi("node.info", id=shape)["path"]
    r = _ijson.loads(_iaz.call("setMeshUVs", _ijson.dumps([name]), _ijson.dumps({"u": [float(x) for x in us], "v": [float(x) for x in vs]})))
    if isinstance(r, dict) and "__error__" in r:
        raise RuntimeError(r["__error__"])


# ---------------------------------------------------------------------------------------------------------------------
# MItGeometry


class MItGeometry:
    """A mesh's vertices or a curve's CVs as plain points."""

    def __init__(self, obj, component=None):
        if isinstance(component, bool):
            component = None
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            self._shape = path._leaf()
        elif isinstance(obj, MObject):
            self._shape = _ishape_below(_icheck_node(obj))
        else:
            _fail()
        o = _inode(self._shape)
        self._mesh = o.hasFn(MFn.kMesh)
        self._curve = o.hasFn(MFn.kNurbsCurve)
        if not self._mesh and not self._curve:
            _fail()
        self._ids = None
        if component is not None and isinstance(component, MObject) and not component.isNull():
            self._ids = list(component._comp)
            self._fn = component._fn
        else:
            self._fn = MFn.kMeshVertComponent if self._mesh else MFn.kCurveCVComponent
        self._k = 0
        self._data = None

    def _m(self):
        if self._data is None:
            self._data = _IMesh(self._shape)
        return self._data

    def _total(self):
        if self._mesh:
            return self._m().num_vertices
        return len(_iapi("curve.data", id=self._shape)["cvs"]) // 3

    def count(self, status=None):
        _istatus(status)
        return self._total() if self._ids is None else len(self._ids)

    exactCount = count

    def index(self, status=None):
        _istatus(status)
        return self._k if self._ids is None else self._ids[self._k]

    def positionIndex(self, status=None):
        return self.index(status)

    def isDone(self, status=None):
        _istatus(status)
        return self._k >= self.count()

    def next(self, status=None):
        self._k += 1
        _istatus(status)
        return self

    def reset(self, status=None):
        self._k = 0
        _istatus(status)
        return self

    def currentItem(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _icomponent(self._fn, [self.index()])

    component = currentItem

    def position(self, space=MSpace.kObject, status=None):
        _istatus(status)
        if self._mesh:
            return self._m().point(self.index(), space)
        return MFnNurbsCurve(_inode(self._shape)).cvPosition(self.index(), space)

    def setPosition(self, point, space=MSpace.kObject, status=None):
        if self._mesh:
            m = self._m()
            pts = list(m.points)
            p = m.to_object(point, space)
            pts[self.index() * 3 : self.index() * 3 + 3] = [p.x, p.y, p.z]
            _iwrite_points(self._shape, pts)
            self._data = None
        else:
            MFnNurbsCurve(_inode(self._shape)).setCV(self.index(), MPoint(point), space)
        _istatus(status)
        return self

    def normal(self, space=MSpace.kObject, status=None):
        _istatus(status)
        if not self._mesh:
            return MVector()
        return self._m().vertex_normal(self.index(), space)

    def weight(self, status=None):
        _istatus(status)
        return MDataHandle(None, "weight", 1.0)

    def allPositions(self, arr=None, space=MSpace.kObject):
        if isinstance(arr, int) and not isinstance(arr, bool):
            arr, space = None, arr
        if self._mesh:
            got = MPointArray([self._m().point(v, space) for v in range(self._total())])
        else:
            got = MFnNurbsCurve(_inode(self._shape)).cvPositions(space)
        return _iout(arr, got)

    def setAllPositions(self, points, space=MSpace.kObject, status=None):
        if self._mesh:
            m = self._m()
            flat = []
            for p in points:
                q = m.to_object(p, space)
                flat.extend([q.x, q.y, q.z])
            _iwrite_points(self._shape, flat)
            self._data = None
        else:
            MFnNurbsCurve(_inode(self._shape)).setCVPositions(points, space)
        _istatus(status)
        return self

    @staticmethod
    def className():
        return "MItGeometry"


# ---------------------------------------------------------------------------------------------------------------------
# MItCurveCV


class MItCurveCV:
    """A NURBS curve's control vertices, walked in order."""

    def __init__(self, obj, component=None, status=None):
        self._setup(obj, component)
        _istatus(status)

    def _setup(self, obj, component):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            if not path.hasFn(MFn.kNurbsCurve):
                _fail()
            self._path = path
            self._shape = path._leaf()
        elif isinstance(obj, MObject):
            if obj.isNull():
                _fail()
            self._shape = _icheck_node(obj)
            self._path = None
            if not _inode(self._shape).hasFn(MFn.kNurbsCurve):
                _fail()
        else:
            _fail()
        self._fn = MFnNurbsCurve(self._path if self._path is not None else _inode(self._shape))
        self._total = self._fn.numCVs()
        self._ids = None
        if component is not None and isinstance(component, MObject) and not component.isNull():
            if component._kind != "comp" or component._fn != MFn.kCurveCVComponent:
                _fail(message="The component is not a curve CV component")
            self._ids = list(component._comp)
        self._k = 0

    def _index(self):
        if self.isDone():
            _fail(message="Iterator is done")
        return self._k if self._ids is None else self._ids[self._k]

    def _count(self):
        return self._total if self._ids is None else len(self._ids)

    def isDone(self, status=None):
        _istatus(status)
        return self._k >= self._count()

    def next(self, status=None):
        self._k += 1
        _istatus(status)
        return None

    def reset(self, obj=None, status=None):
        if obj is not None:
            self._setup(obj, None)
        self._k = 0
        _istatus(status)
        return None

    def index(self, status=None):
        _istatus(status)
        return -1 if self.isDone() else self._index()

    def position(self, space=MSpace.kObject, status=None):
        _istatus(status)
        if self.isDone():
            return MPoint()
        return self._fn.cvPosition(self._index(), space)

    def setPosition(self, point, space=MSpace.kObject, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        self._fn.setCV(self._index(), MPoint(point), space)
        _istatus(status)
        return None

    def translateBy(self, vector, space=MSpace.kObject, status=None):
        p = self.position(space) + MVector(vector)
        return self.setPosition(p, space, status)

    def updateCurve(self, status=None):
        _istatus(status)
        return None

    def hasHistoryOnCreate(self, status=None):
        _istatus(status)
        return bool(self._fn.hasHistoryOnCreate())

    def cv(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _icomponent(MFn.kCurveCVComponent, [self._index()])

    currentItem = cv

    @staticmethod
    def className():
        return "MItCurveCV"


# ---------------------------------------------------------------------------------------------------------------------
# MItSurfaceCV


class MItSurfaceCV:
    """A NURBS surface's control vertices, walked a row at a time.

    A row runs along U when useURows is on, so each row is one V index with every U index across it, and along V
    otherwise. The CV index is u * numberOfCVsInV + v, as the surface's own CV list is ordered.
    """

    def __init__(self, surface, component=None, useURows=True, status=None):
        if isinstance(component, bool):
            useURows, component = component, None
        self._setup(surface, component, useURows)
        _istatus(status)

    def _setup(self, surface, component, useURows):
        self._use_ur = bool(useURows)
        self._pairs = None
        if isinstance(surface, MDagPath):
            path = MDagPath(surface)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            if not path.hasFn(MFn.kNurbsSurface):
                _fail()
            self._path = path
            self._shape = path._leaf()
            self._obj = path.node()
        elif isinstance(surface, MObject):
            if surface.isNull():
                _fail()
            self._shape = _icheck_node(surface)
            self._path = None
            self._obj = MObject(surface)
            if not _inode(self._shape).hasFn(MFn.kNurbsSurface):
                _fail()
        elif isinstance(surface, MFnNurbsSurface):
            self._obj = surface.object()
            self._shape = _icheck_node(self._obj)
            self._path = None
        else:
            _fail()
        self._fn = MFnNurbsSurface(self._path if self._path is not None else self._obj)
        d = _iapi("surface.data", id=self._shape)
        self._num_u = d["numU"]
        self._num_v = d["numV"]
        self._ids = None
        if component is not None and isinstance(component, MObject) and not component.isNull():
            if component._fn != MFn.kSurfaceCVComponent:
                _fail(message="The component is not a surface CV component")
            self._ids = list(component._comp)
        self._rebuild_rows()

    def _rebuild_rows(self):
        self._rows = []
        if self._use_ur:
            for v in range(self._num_v):
                row = [u * self._num_v + v for u in range(self._num_u) if self._ids is None or u * self._num_v + v in self._ids]
                if row:
                    self._rows.append(row)
        else:
            for u in range(self._num_u):
                row = [u * self._num_v + v for v in range(self._num_v) if self._ids is None or u * self._num_v + v in self._ids]
                if row:
                    self._rows.append(row)
        self._row = 0
        self._col = 0

    def isDone(self, status=None):
        _istatus(status)
        return self._row >= len(self._rows)

    def isRowDone(self, status=None):
        _istatus(status)
        return self.isDone() or self._col >= len(self._rows[self._row])

    def next(self, status=None):
        self._col += 1
        _istatus(status)
        return None

    def nextRow(self, status=None):
        self._row += 1
        self._col = 0
        _istatus(status)
        return None

    def reset(self, status=None):
        self._row = 0
        self._col = 0
        _istatus(status)
        return None

    def _index(self):
        if self.isDone():
            _fail(message="Iterator is done")
        return self._rows[self._row][self._col]

    def index(self, status=None):
        _istatus(status)
        return -1 if self.isDone() else self._index()

    def getIndex(self, u_out=None, v_out=None):
        i = self.index()
        if i < 0:
            u = v = -1
        else:
            u, v = divmod(i, self._num_v)
        if u_out is None and v_out is None:
            return (u, v)
        _put(u_out, u)
        _put(v_out, v)
        return None

    def _uv(self, i):
        return divmod(i, self._num_v)

    def position(self, space=MSpace.kObject, status=None):
        _istatus(status)
        if self.isDone():
            return MPoint()
        u, v = self._uv(self._index())
        return self._fn.cvPosition(u, v, space)

    def setPosition(self, point, space=MSpace.kObject, status=None):
        _istatus(status, MStatus.kFailure)
        _fail(message="Setting a surface CV is not in Aztek yet")

    def translateBy(self, vector, space=MSpace.kObject, status=None):
        _istatus(status, MStatus.kFailure)
        _fail(message="Moving a surface CV is not in Aztek yet")

    def updateSurface(self, status=None):
        _istatus(status)
        return None

    def hasHistoryOnCreate(self, status=None):
        _istatus(status)
        try:
            import maya.cmds as cmds

            own = self._fn.name()
            history = cmds.listHistory(own) or []
            for name in history:
                if name != own and not str(name).startswith(own):
                    return True
            return False
        except Exception:
            return False

    def cv(self, status=None):
        if self.isDone():
            _istatus(status, MStatus.kFailure)
            _fail(message="Iterator is done")
        _istatus(status)
        return _icomponent(MFn.kSurfaceCVComponent, [self._index()])

    currentItem = cv

    @staticmethod
    def className():
        return "MItSurfaceCV"


# ---------------------------------------------------------------------------------------------------------------------
# Mesh component iterators


def _is_ptr(a):
    return isinstance(a, _Ptr)


def _is_int(a):
    return isinstance(a, int) and not isinstance(a, bool)


def _space_of(args, default=MSpace.kObject):
    for a in args:
        if _is_int(a) and a in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform):
            return a
    return default


class _MeshIter:
    """Walks a mesh's components: all of them, or those of a component object."""

    _fn = MFn.kMeshVertComponent

    def __init__(self, obj, component=None):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            self._shape = path._leaf()
        elif isinstance(obj, MObject):
            if obj.isNull():
                _fail()
            self._shape = _ishape_below(_icheck_node(obj))
        else:
            _fail()
        if not _inode(self._shape).hasFn(MFn.kMesh):
            _fail()
        self._data = None
        self._set_component(component)
        self._k = 0
        self._n = None

    def _m(self):
        if self._data is None:
            self._data = _IMesh(self._shape)
        return self._data

    def _set_component(self, component):
        self._n = None
        if component is None or (isinstance(component, MObject) and component.isNull()):
            self._ids = None
            return
        if component._kind != "comp" or component._fn != self._fn:
            _fail(message="The component is not of this iterator's type")
        self._ids = self._m().compact(self._fn, component._comp)

    def _total(self):
        raise NotImplementedError

    def _index(self):
        if self.isDone():
            _fail(message="Iterator is done")
        return self._k if self._ids is None else self._ids[self._k]

    def index(self, status=None):
        _istatus(status)
        return self._index()

    def isDone(self, status=None):
        _istatus(status)
        n = self._n
        if n is None:
            n = self._n = self._total() if self._ids is None else len(self._ids)
        return self._k >= n

    def next(self, status=None):
        self._k += 1
        _istatus(status)
        return self

    def reset(self, *args, **kwargs):
        status = kwargs.pop("status", None)
        if args:
            self.__init__(args[0], args[1] if len(args) > 1 else None)
        elif self._data is not None:
            # The scene may have gained colours, UVs or normals since the last walk; re-read them.
            self._data._colors.clear()
            self._data._tangents.clear()
            self._data._tid.clear()
            self._data._nid = None
        self._k = 0
        self._n = None
        _istatus(status)
        return self

    def count(self, status=None):
        _istatus(status)
        return self._total() if self._ids is None else len(self._ids)

    def setIndex(self, index, prev=None, status=None):
        index = int(index)
        if not 0 <= index < self.count():
            _istatus(status, MStatus.kFailure)
            _fail(message="Index out of range")
        before = self._index() if not self.isDone() else -1
        self._ids = None
        self._n = None
        self._k = index
        _istatus(status)
        if prev is None:
            return before
        _put(prev, before)
        return None

    def currentItem(self, status=None):
        _istatus(status)
        return _icomponent(self._fn, [self._index()])

    def geomChanged(self, status=None):
        self._data = None
        self._n = None
        _istatus(status)
        return self

    def updateSurface(self, status=None):
        self._data = None
        _istatus(status)
        return self

    @classmethod
    def className(cls):
        return cls.__name__


class MItMeshVertex(_MeshIter):
    """Walks a mesh's vertices, reading and writing their points, colours and UVs."""

    _fn = MFn.kMeshVertComponent

    def _total(self):
        return self._m().num_vertices

    def position(self, space=MSpace.kObject, status=None):
        _istatus(status)
        return self._m().point(self._index(), space)

    def setPosition(self, point, space=MSpace.kObject, status=None):
        m = self._m()
        p = m.to_object(point, space)
        pts = list(m.points)
        i = self._index()
        pts[i * 3 : i * 3 + 3] = [p.x, p.y, p.z]
        _iwrite_points(self._shape, pts)
        self._data = None
        _istatus(status)
        return self

    def translateBy(self, vector, space=MSpace.kObject, status=None):
        return self.setPosition(self.position(space) + MVector(vector), space, status)

    def vertex(self, status=None):
        return self.currentItem(status)

    def getNormal(self, *args):
        m = self._m()
        i = self._index()
        out = next((a for a in args if isinstance(a, MVector)), None)
        ints = [a for a in args if _is_int(a)]
        space = _space_of(args)
        if len(ints) >= 1 and ints[0] not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform):
            v = m.corner_normal(m.corner(ints[0], i), space)
        else:
            v = m.vertex_normal(i, space)
        return _iout(out, v)

    def getNormals(self, arr=None, space=MSpace.kObject, status=None):
        if _is_int(arr):
            arr, space = None, arr
        m = self._m()
        i = self._index()
        got = MVectorArray([m.corner_normal(m.corner(f, i), space) for f in m.vertex_faces()[i]])
        _istatus(status)
        return _iout(arr, got)

    def getNormalIndices(self, arr=None, status=None):
        ids = self._m().normal_ids()[0]
        got = MIntArray([ids[c] for c in self._corners()])
        _istatus(status)
        return _iout(arr, got)

    def _corners(self):
        m = self._m()
        i = self._index()
        return [m.corner(f, i) for f in m.vertex_faces()[i]]

    def numConnectedEdges(self, ptr=None, status=None):
        n = len(self._m().vertex_edges()[self._index()])
        _istatus(status)
        return _iint_out(ptr, n)

    def numConnectedFaces(self, ptr=None, status=None):
        n = len(self._m().vertex_faces()[self._index()])
        _istatus(status)
        return _iint_out(ptr, n)

    def getConnectedVertices(self, arr=None, status=None):
        m = self._m()
        i = self._index()
        out = MIntArray()
        for e in m.vertex_edges()[i]:
            a, b = m.edge_ends(e)
            out.append(b if a == i else a)
        _istatus(status)
        return _iout(arr, out)

    def getConnectedEdges(self, arr=None, status=None):
        got = MIntArray(self._m().vertex_edges()[self._index()])
        _istatus(status)
        return _iout(arr, got)

    def getConnectedFaces(self, arr=None, status=None):
        got = MIntArray(self._m().vertex_faces()[self._index()])
        _istatus(status)
        return _iout(arr, got)

    connectedVertices = getConnectedVertices
    connectedEdges = getConnectedEdges
    connectedFaces = getConnectedFaces

    def connectedToEdge(self, edge, status=None):
        _istatus(status)
        return edge in self._m().vertex_edges()[self._index()]

    def connectedToFace(self, face, status=None):
        _istatus(status)
        return face in self._m().vertex_faces()[self._index()]

    def onBoundary(self, status=None):
        m = self._m()
        ef = m.edge_faces()
        _istatus(status)
        return any(len(ef[e]) == 1 for e in m.vertex_edges()[self._index()])

    def getColor(self, *args):
        out = next((a for a in args if isinstance(a, MColor)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        ints = [a for a in args if _is_int(a)]
        c = None
        if ints:
            f = ints[0]
            c = self._m().color_at(self._m().corner(f, self._index()), set_name)
        else:
            corners = self._corners()
            c = self._m().color_at(corners[0], set_name) if corners else None
        color = MColor(*c) if c is not None else MColor()
        return _iout(out, color)

    def hasColor(self, faceId=None, status=None):
        m = self._m()
        _istatus(status)
        if not m.colors()["values"]:
            return False
        if faceId is None:
            return any(m.color_at(c) is not None for c in self._corners())
        return m.color_at(m.corner(faceId, self._index())) is not None

    def getColors(self, *args):
        out = next((a for a in args if isinstance(a, MColorArray)), None)
        colorSetName = next((a for a in args if isinstance(a, str)), None)
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return _iout(out, MColorArray())
        got = MColorArray()
        for c in self._corners():
            v = m.color_at(c, colorSetName)
            got.append(MColor(*v) if v is not None else MColor())
        return _iout(out, got)

    def getColorIndices(self, *args):
        out = next((a for a in args if isinstance(a, MIntArray)), None)
        colorSetName = next((a for a in args if isinstance(a, str)), None)
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return _iout(out, MIntArray())
        seen = {}
        got = MIntArray()
        for c in self._corners():
            v = m.color_at(c, colorSetName)
            key = tuple(round(float(x), 5) for x in v) if v is not None else None
            if key not in seen:
                seen[key] = len(seen)
            got.append(seen[key])
        return _iout(out, got)

    def getOppositeVertex(self, *args):
        edge = args[-1] if args else None
        ptr = next((a for a in args if _is_ptr(a)), None)
        m = self._m()
        i = self._index()
        if edge not in m.vertex_edges()[i]:
            _fail(message="Edge is not connected to this vertex")
        a, b = m.edge_ends(edge)
        other = b if a == i else a
        if ptr is not None:
            _put(ptr, other)
            return None
        return other

    def hasUVs(self, uvSet="", status=None):
        _istatus(status)
        return self._m().has_uvs

    def numUVs(self, ptr=None, uvSet=None, status=None):
        m = self._m()
        n = len({m.corner_maps[c] for c in self._corners()}) if m.has_uvs else 0
        _istatus(status)
        return _iint_out(ptr, n)

    def _uv_args(self, args):
        out = None
        face = None
        two = []
        for a in args:
            if _is_ptr(a):
                two.append(a)
            elif _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform):
                face = a
        out = two[0] if two else None
        return out, face

    def getUV(self, *args):
        m = self._m()
        if not m.has_uvs:
            _fail(message="Mesh has no UVs")
        out, face = self._uv_args(args)
        c = m.corner(face, self._index()) if face is not None else self._corners()[0]
        uv = m.uv_of_corner(c)
        if out is not None:
            _put(out, uv[0], uv[1])
            return None
        return uv

    def setUV(self, *args):
        face = next((a for a in args if _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform)), None)
        point = next((a for a in args if _is_ptr(a) or isinstance(a, (list, tuple)) or isinstance(a, MPoint)), None)
        if point is None:
            _fail()
        u, v = _iuv_pair(point)
        m = self._m()
        corners = [m.corner(face, self._index())] if face is not None else self._corners()
        self._put_uvs({c: (u, v) for c in corners})
        return self

    def setUVs(self, uArray, vArray, faceIds, uvSet=None, status=None):
        if not len(uArray) == len(vArray) == len(faceIds):
            _fail(message="The arrays differ in length")
        m = self._m()
        i = self._index()
        self._put_uvs({m.corner(f, i): (uArray[k], vArray[k]) for k, f in enumerate(faceIds)})
        _istatus(status)
        return self

    def getUVIndices(self, arr=None, uvSet=None, status=None):
        m = self._m()
        got = MIntArray([m.corner_maps[c] for c in self._corners()]) if m.has_uvs else MIntArray()
        _istatus(status)
        return _iout(arr, got)

    def getUVs(self, uArray, vArray, faceIds=None, uvSet=None, status=None):
        m = self._m()
        i = self._index()
        for f in m.vertex_faces()[i]:
            u, v = m.uv_of_corner(m.corner(f, i))
            uArray.append(u)
            vArray.append(v)
            if faceIds is not None:
                faceIds.append(f)
        _istatus(status)
        return None

    def _put_uvs(self, updates):
        m = self._m()
        us, vs = [], []
        for c in range(m.num_corners):
            if c in updates:
                u, v = updates[c]
            elif m.has_uvs:
                u, v = m.uv_of_corner(c)
            else:
                u = v = 0.0
            us.append(float(u))
            vs.append(float(v))
        _iwrite_uvs(self._shape, us, vs)
        self._data = None


def _iuv_pair(point):
    if _is_ptr(point):
        return point.v[0], point.v[1]
    if isinstance(point, (list, tuple)):
        return point[0], point[1]
    if hasattr(point, "v"):
        return point.v[0], point.v[1]
    return point[0], point[1]


class MItMeshEdge(_MeshIter):
    """Walks a mesh's edges, their points, smoothing and neighbours."""

    _fn = MFn.kMeshEdgeComponent

    def _total(self):
        return self._m().num_edges

    def index(self, which=None, status=None):
        if which is not None:
            return self.vertexId(which, status)
        return _MeshIter.index(self, status)

    def vertexId(self, which, status=None):
        if which not in (0, 1):
            _fail()
        _istatus(status)
        return self._m().edge_ends(self._index())[which]

    def point(self, which, space=MSpace.kObject, status=None):
        _istatus(status)
        return self._m().point(self.vertexId(which), space)

    def setPoint(self, point, which, space=MSpace.kObject, status=None):
        m = self._m()
        p = m.to_object(point, space)
        v = self.vertexId(which)
        pts = list(m.points)
        pts[v * 3 : v * 3 + 3] = [p.x, p.y, p.z]
        _iwrite_points(self._shape, pts)
        self._data = None
        _istatus(status)
        return self

    def center(self, space=MSpace.kObject, status=None):
        a, b = self.point(0, space), self.point(1, space)
        _istatus(status)
        return MPoint((a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2)

    def length(self, space=MSpace.kObject, status=None):
        _istatus(status)
        return self.point(0, space).distanceTo(self.point(1, space))

    def getLength(self, ptr=None, space=MSpace.kObject, status=None):
        n = self.length(space)
        _istatus(status)
        if ptr is None:
            return n
        _put(ptr, n)
        return None

    def _edge_neighbours(self):
        m = self._m()
        i = self._index()
        a, b = m.edge_ends(i)
        ve = m.vertex_edges()
        out = []
        for e in ve[a] + ve[b]:
            if e != i and e not in out:
                out.append(e)
        return out

    def numConnectedEdges(self, ptr=None, status=None):
        n = len(self._edge_neighbours())
        _istatus(status)
        return _iint_out(ptr, n)

    def getConnectedEdges(self, arr=None, status=None):
        got = MIntArray(self._edge_neighbours())
        _istatus(status)
        return _iout(arr, got)

    connectedEdges = getConnectedEdges

    def numConnectedFaces(self, ptr=None, status=None):
        n = len(self._m().edge_faces()[self._index()])
        _istatus(status)
        return _iint_out(ptr, n)

    def getConnectedFaces(self, arr=None, status=None):
        got = MIntArray(self._m().edge_faces()[self._index()])
        _istatus(status)
        return _iout(arr, got)

    connectedFaces = getConnectedFaces

    def connectedToEdge(self, edge, status=None):
        _istatus(status)
        return edge in self._edge_neighbours()

    def connectedToFace(self, face, status=None):
        _istatus(status)
        return face in self._m().edge_faces()[self._index()]

    def onBoundary(self, status=None):
        _istatus(status)
        return len(self._m().edge_faces()[self._index()]) == 1

    def edge(self, status=None):
        return self.currentItem(status)

    def isSmooth(self, status=None):
        _istatus(status)
        return self._index() not in set(self._m().edge_state().get("hard", []))

    def _soft_edge(self, ids, smooth):
        path = _iapi("node.info", id=self._shape)["path"]
        names = ["%s.e[%d]" % (path, i) for i in ids]
        _iaz.call("polySoftEdge", _ijson.dumps(names), _ijson.dumps({"angle": 180.0 if smooth else 0.0}))

    def setSmoothing(self, smooth=True, status=None):
        self._soft_edge([self._index()], bool(smooth))
        self._data = None
        _istatus(status)
        return self

    def cleanupSmoothing(self, status=None):
        hard = set(self._m().edge_state().get("hard", []))
        m = self._m()
        ef = m.edge_faces()
        ids = []
        for e in sorted(hard):
            faces = ef[e]
            if len(faces) < 2:
                ids.append(e)
                continue
            n0 = m.face_normal(faces[0])
            n1 = m.face_normal(faces[1])
            if n0 * n1 > 1.0 - 1e-5:
                ids.append(e)
        if ids:
            self._soft_edge(ids, True)
            self._data = None
        _istatus(status)
        return self

    def geomChanged(self, status=None):
        self._data = None
        self._n = None
        _istatus(status)
        return self


class MItMeshPolygon(_MeshIter):
    """Walks a mesh's faces, their points, normals, UVs and colours."""

    _fn = MFn.kMeshPolygonComponent

    def _total(self):
        return self._m().num_faces

    def polygonVertexCount(self, status=None):
        _istatus(status)
        return self._m().counts[self._index()]

    def getVertices(self, arr=None, status=None):
        got = MIntArray(self._m().face_vertices(self._index()))
        _istatus(status)
        return _iout(arr, got)

    def vertexIndex(self, which, status=None):
        vs = self._m().face_vertices(self._index())
        if not 0 <= which < len(vs):
            _fail(message="Index out of range")
        _istatus(status)
        return vs[which]

    def vertexIndexPtr(self, ptr, which, status=None):
        _put(ptr, self.vertexIndex(which))
        _istatus(status)
        return None

    def getEdges(self, arr=None, status=None):
        got = MIntArray(self._m().face_edges(self._index()))
        _istatus(status)
        return _iout(arr, got)

    def edgeCount(self, status=None):
        _istatus(status)
        return len(self._m().face_edges(self._index()))

    def point(self, which, space=MSpace.kObject, status=None):
        _istatus(status)
        return self._m().point(self.vertexIndex(which), space)

    def setPoint(self, point, which, space=MSpace.kObject, status=None):
        m = self._m()
        p = m.to_object(point, space)
        v = self.vertexIndex(which)
        pts = list(m.points)
        pts[v * 3 : v * 3 + 3] = [p.x, p.y, p.z]
        _iwrite_points(self._shape, pts)
        self._data = None
        _istatus(status)
        return self

    def getPoints(self, arr=None, space=MSpace.kObject, status=None):
        if _is_int(arr):
            arr, space = None, arr
        m = self._m()
        got = MPointArray([m.point(v, space) for v in m.face_vertices(self._index())])
        _istatus(status)
        return _iout(arr, got)

    def setPoints(self, points, space=MSpace.kObject, status=None):
        m = self._m()
        vs = m.face_vertices(self._index())
        pts = list(m.points)
        for v, p in zip(vs, points):
            q = m.to_object(p, space)
            pts[v * 3 : v * 3 + 3] = [q.x, q.y, q.z]
        _iwrite_points(self._shape, pts)
        self._data = None
        _istatus(status)
        return self

    def center(self, space=MSpace.kObject, status=None):
        _istatus(status)
        return self._m().face_center(self._index(), space)

    def polygon(self, status=None):
        return self.currentItem(status)

    def getNormal(self, *args):
        m = self._m()
        f = self._index()
        out = next((a for a in args if isinstance(a, MVector)), None)
        ints = [a for a in args if _is_int(a)]
        space = _space_of(args)
        if len(ints) >= 1 and ints[0] not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform):
            v = m.corner_normal(m.offsets[f] + ints[0], space)
        else:
            v = m.face_normal(f, space)
        return _iout(out, v)

    def getNormals(self, arr=None, space=MSpace.kObject, status=None):
        if _is_int(arr):
            arr, space = None, arr
        m = self._m()
        a, b = m.face(self._index())
        got = MVectorArray([m.corner_normal(c, space) for c in range(a, b)])
        _istatus(status)
        return _iout(arr, got)

    def normalIndex(self, which, status=None):
        m = self._m()
        _istatus(status)
        return m.normal_ids()[0][m.offsets[self._index()] + which]

    def getArea(self, ptr=None, space=MSpace.kObject, status=None):
        n = self._m().face_area(self._index(), space)
        _istatus(status)
        if ptr is None:
            return n
        _put(ptr, n)
        return None

    def numTriangles(self, ptr=None, status=None):
        n = self.polygonVertexCount() - 2
        _istatus(status)
        return _iint_out(ptr, n)

    def getTriangle(self, *args):
        m = self._m()
        f = self._index()
        vs = m.face_vertices(f)
        which = next((a for a in args if _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform)), 0)
        space = _space_of(args)
        if not 0 <= which < max(0, len(vs) - 2):
            _fail(message="Triangle index out of range")
        ids = [vs[0], vs[which + 1], vs[which + 2]]
        pts = MPointArray([m.point(v, space) for v in ids])
        out_pts = next((a for a in args if isinstance(a, MPointArray)), None)
        out_ids = next((a for a in args if isinstance(a, MIntArray)), None)
        if out_pts is not None or out_ids is not None:
            if out_pts is not None:
                out_pts[:] = list(pts)
            if out_ids is not None:
                out_ids[:] = list(ids)
            return None
        return (pts, MIntArray(ids))

    def getTriangles(self, pts=None, ids=None, space=MSpace.kObject, status=None):
        if _is_int(pts):
            pts, ids, space = None, None, pts
        m = self._m()
        vs = m.face_vertices(self._index())
        all_pts, all_ids = MPointArray(), MIntArray()
        for t in range(1, len(vs) - 1):
            for v in (vs[0], vs[t], vs[t + 1]):
                all_pts.append(m.point(v, space))
                all_ids.append(v)
        _istatus(status)
        if pts is None and ids is None:
            return (all_pts, all_ids)
        if pts is not None:
            pts[:] = list(all_pts)
        if ids is not None:
            ids[:] = list(all_ids)
        return None

    def _face_neighbours(self):
        m = self._m()
        f = self._index()
        ef = m.edge_faces()
        out = []
        for e in m.face_edges(f):
            for g in ef[e]:
                if g != f and g not in out:
                    out.append(g)
        return out

    def numConnectedFaces(self, ptr=None, status=None):
        n = len(self._face_neighbours())
        _istatus(status)
        return _iint_out(ptr, n)

    def getConnectedFaces(self, arr=None, status=None):
        got = MIntArray(self._face_neighbours())
        _istatus(status)
        return _iout(arr, got)

    connectedFaces = getConnectedFaces

    def _edge_neighbours(self):
        m = self._m()
        mine = set(m.face_edges(self._index()))
        ve = m.vertex_edges()
        out = []
        for v in m.face_vertices(self._index()):
            for e in ve[v]:
                if e not in mine and e not in out:
                    out.append(e)
        return out

    def numConnectedEdges(self, ptr=None, status=None):
        n = len(self._edge_neighbours())
        _istatus(status)
        return _iint_out(ptr, n)

    def getConnectedEdges(self, arr=None, status=None):
        got = MIntArray(self._edge_neighbours())
        _istatus(status)
        return _iout(arr, got)

    connectedEdges = getConnectedEdges

    def getConnectedVertices(self, arr=None, status=None):
        m = self._m()
        mine = set(m.face_vertices(self._index()))
        out = []
        for e in self._edge_neighbours():
            a, b = m.edge_ends(e)
            for v in (a, b):
                if v not in mine and v not in out:
                    out.append(v)
        _istatus(status)
        return _iout(arr, MIntArray(out))

    connectedVertices = getConnectedVertices

    def isConnectedToEdge(self, index, status=None):
        _istatus(status)
        return index in self._edge_neighbours()

    def isConnectedToFace(self, index, status=None):
        _istatus(status)
        return index in self._face_neighbours()

    def isConnectedToVertex(self, index, status=None):
        m = self._m()
        mine = set(m.face_vertices(self._index()))
        for e in self._edge_neighbours():
            a, b = m.edge_ends(e)
            mine.update((a, b))
        _istatus(status)
        return index in mine

    def hasUVs(self, *args):
        return self._m().has_uvs

    def _uv_args(self, args):
        ptrs = [a for a in args if _is_ptr(a)]
        ints = [a for a in args if _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform)]
        maybe_vertex = args[0] if args and _is_int(args[0]) else None
        return ptrs, ints, maybe_vertex

    def numUVs(self, ptr=None, uvSet=None, status=None):
        n = self.polygonVertexCount() if self._m().has_uvs else 0
        _istatus(status)
        return _iint_out(ptr, n)

    def getUV(self, *args):
        m = self._m()
        if not m.has_uvs:
            _fail(message="Mesh has no UVs")
        ptr = next((a for a in args if _is_ptr(a)), None)
        which = next((a for a in args if _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform)), 0)
        uv = m.uv_of_corner(m.offsets[self._index()] + which)
        if ptr is not None:
            _put(ptr, uv[0], uv[1])
            return None
        return uv

    def getUVIndex(self, *args):
        m = self._m()
        ptr = next((a for a in args if _is_ptr(a)), None)
        which = next((a for a in args if _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform)), 0)
        idx = m.corner_maps[m.offsets[self._index()] + which]
        if ptr is not None:
            _put(ptr, idx)
            return None
        return idx

    def getUVs(self, *args):
        m = self._m()
        a, b = m.face(self._index())
        pairs = [m.uv_of_corner(c) for c in range(a, b)] if m.has_uvs else []
        us = [p[0] for p in pairs]
        vs = [p[1] for p in pairs]
        lists = [x for x in args if isinstance(x, list)]
        if len(lists) >= 2:
            lists[0][:] = us
            lists[1][:] = vs
            return None
        return (MFloatArray(us), MFloatArray(vs))

    def getUVSetNames(self, arr=None, status=None):
        try:
            import maya.cmds as cmds

            names = cmds.polyUVSet(_iapi("node.info", id=self._shape)["path"], q=True, allUVSets=True) or []
        except Exception:
            names = []
        got = MStringArray(names)
        _istatus(status)
        return _iout(arr, got)

    def getUVArea(self, *args):
        m = self._m()
        if not m.has_uvs:
            return 0.0 if not any(_is_ptr(a) for a in args) else _iout(next(a for a in args if _is_ptr(a)), 0.0)
        pairs = [m.uv_of_corner(c) for c in self._corners()]
        signed = 0.0
        for i in range(len(pairs)):
            x1, y1 = pairs[i]
            x2, y2 = pairs[(i + 1) % len(pairs)]
            signed += x1 * y2 - x2 * y1
        area = abs(signed * 0.5)
        ptr = next((a for a in args if _is_ptr(a)), None)
        if ptr is not None:
            _put(ptr, area)
            return None
        return area

    def zeroUVArea(self, *args):
        uvset = next((a for a in args if isinstance(a, str)), None)
        return self.getUVArea() < 1e-12

    def isUVReversed(self, *args):
        m = self._m()
        if not m.has_uvs:
            return False
        pairs = [m.uv_of_corner(c) for c in self._corners()]
        signed = 0.0
        for i in range(len(pairs)):
            x1, y1 = pairs[i]
            x2, y2 = pairs[(i + 1) % len(pairs)]
            signed += x1 * y2 - x2 * y1
        return signed < 0.0

    def _corners(self):
        a, b = self._m().face(self._index())
        return list(range(a, b))

    def hasColor(self, localVertexIndex=None, status=None):
        m = self._m()
        _istatus(status)
        if not m.colors()["values"]:
            return False
        corners = self._corners()
        if localVertexIndex is None:
            return any(m.color_at(c) is not None for c in corners)
        if not 0 <= localVertexIndex < len(corners):
            _fail(message="Index out of range")
        return m.color_at(corners[localVertexIndex]) is not None

    def _color_out(self, out, color):
        return _iout(out, color)

    def getColor(self, *args):
        out = next((a for a in args if isinstance(a, MColor)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        ints = [a for a in args if _is_int(a)]
        m = self._m()
        corners = self._corners()
        if ints:
            if not 0 <= ints[0] < len(corners):
                _fail(message="Index out of range")
            c = m.color_at(corners[ints[0]], set_name)
        else:
            c = m.color_at(corners[0], set_name) if corners else None
        color = MColor(*c) if c is not None else MColor()
        return _iout(out, color)

    def getColors(self, *args):
        out = next((a for a in args if isinstance(a, MColorArray)), None)
        colorSetName = next((a for a in args if isinstance(a, str)), None)
        m = self._m()
        if not m.colors(colorSetName)["values"]:
            return _iout(out, MColorArray())
        got = MColorArray()
        for c in self._corners():
            v = m.color_at(c, colorSetName)
            got.append(MColor(*v) if v is not None else MColor())
        return _iout(out, got)

    def numColors(self, *args):
        ptr = next((a for a in args if _is_ptr(a)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        n = self.polygonVertexCount() if self._m().colors(set_name)["values"] else 0
        return _iint_out(ptr, n)

    def _color_index(self, corner, color_set=None):
        mine = self._m().color_at(corner, color_set)
        key = tuple(round(float(x), 5) for x in mine) if mine is not None else None
        seen = {}
        for c in self._corners():
            v = self._m().color_at(c, color_set)
            k = tuple(round(float(x), 5) for x in v) if v is not None else None
            if k not in seen:
                seen[k] = len(seen)
            if k == key:
                return seen[k]
        return 0

    def getColorIndex(self, *args):
        ptr = next((a for a in args if _is_ptr(a)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        which = next((a for a in args if _is_int(a) and a not in (MSpace.kObject, MSpace.kWorld, MSpace.kTransform)), 0)
        if not 0 <= which < self.polygonVertexCount():
            _fail(message="Index out of range")
        idx = self._color_index(self._corners()[which], set_name)
        return _iint_out(ptr, idx)

    def getColorIndices(self, *args):
        ptr = next((a for a in args if isinstance(a, MIntArray)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        if not self._m().colors(set_name)["values"]:
            got = MIntArray()
        else:
            got = MIntArray([self._color_index(c, set_name) for c in self._corners()])
        return _iout(ptr, got)

    def hasValidTriangulation(self, status=None):
        _istatus(status)
        return self.polygonVertexCount() >= 3

    def isHoled(self, status=None):
        _istatus(status)
        return False

    def isLamina(self, status=None):
        m = self._m()
        ef = m.edge_faces()
        _istatus(status)
        return any(len(ef[e]) > 2 for e in m.face_edges(self._index()))

    def isStarlike(self, status=None):
        m = self._m()
        f = self._index()
        n = m.face_normal(f)
        vs = [m.point(v) for v in m.face_vertices(f)]
        if len(vs) < 3:
            return False
        center = m.face_center(f)
        cv = MVector(center.x, center.y, center.z)
        _istatus(status)
        for i in range(len(vs)):
            p, q = vs[i], vs[(i + 1) % len(vs)]
            a = MVector(p.x, p.y, p.z)
            b = MVector(q.x, q.y, q.z)
            if ((b - a) ^ (cv - a)) * n <= 0:
                return False
        return True

    def isPlanar(self, status=None):
        m = self._m()
        f = self._index()
        n = m.face_normal(f)
        vs = [m.point(v) for v in m.face_vertices(f)]
        base = vs[0]
        _istatus(status)
        return all(abs(MVector(p.x - base.x, p.y - base.y, p.z - base.z) * n) < 1e-6 for p in vs)

    def isConvex(self, status=None):
        _istatus(status)
        try:
            return MFnMesh(_inode(self._shape)).isPolygonConvex(self._index())
        except Exception:
            return False

    def onBoundary(self, status=None):
        m = self._m()
        ef = m.edge_faces()
        _istatus(status)
        return any(len(ef[e]) == 1 for e in m.face_edges(self._index()))

    def zeroArea(self, status=None):
        _istatus(status)
        return self.getArea() < 1e-12

    def tangentIndex(self, vertex, uvSet=None, status=None):
        m = self._m()
        if not 0 <= vertex < self.polygonVertexCount():
            _fail(message="Index out of range")
        ids = m.tangent_ids(uvSet)
        i = ids[m.offsets[self._index()] + vertex] if ids else -1
        _istatus(status)
        return 0 if i < 0 else i

    def setUV(self, vertexId, uvPoint, uvSet=None, status=None):
        m = self._m()
        if not 0 <= vertexId < self.polygonVertexCount():
            _fail(message="Index out of range")
        u, v = _iuv_pair(uvPoint)
        self._put_uvs({m.offsets[self._index()] + vertexId: (u, v)})
        _istatus(status)
        return self

    def setUVs(self, uArray, vArray, uvSet=None, status=None):
        if not len(uArray) == len(vArray) == self.polygonVertexCount():
            _fail(message="The arrays differ in length")
        self._put_uvs({c: (uArray[k], vArray[k]) for k, c in enumerate(self._corners())})
        _istatus(status)
        return self

    def _put_uvs(self, updates):
        m = self._m()
        us, vs = [], []
        for c in range(m.num_corners):
            if c in updates:
                u, v = updates[c]
            elif m.has_uvs:
                u, v = m.uv_of_corner(c)
            else:
                u = v = 0.0
            us.append(float(u))
            vs.append(float(v))
        _iwrite_uvs(self._shape, us, vs)
        self._data = None

    def _uv_triangles(self):
        m = self._m()
        corners = self._corners()
        pts = [m.point(m.connects[c]) for c in corners]
        uvs = [m.uv_of_corner(c) if m.has_uvs else (0.0, 0.0) for c in corners]
        out = []
        for k in range(1, len(corners) - 1):
            out.append(((pts[0], pts[k], pts[k + 1]), (uvs[0], uvs[k], uvs[k + 1])))
        return out

    @staticmethod
    def _barycentric(p, a, b, c):
        v0 = MVector(b.x - a.x, b.y - a.y, b.z - a.z)
        v1 = MVector(c.x - a.x, c.y - a.y, c.z - a.z)
        v2 = MVector(p.x - a.x, p.y - a.y, p.z - a.z)
        d00, d01, d11 = v0 * v0, v0 * v1, v1 * v1
        d20, d21 = v2 * v0, v2 * v1
        den = d00 * d11 - d01 * d01
        if abs(den) < 1e-20:
            return (0.0, 0.0, 0.0)
        w1 = (d11 * d20 - d01 * d21) / den
        w2 = (d00 * d21 - d01 * d20) / den
        return (1.0 - w1 - w2, w1, w2)

    def _uv_at_point(self, point, space):
        m = self._m()
        p = MPoint(point)
        if space == MSpace.kWorld:
            p = m.to_object(p, space)
        best = None
        for pts, uvs in self._uv_triangles():
            u, v, w = self._barycentric(p, *pts)
            if u >= -1e-5 and v >= -1e-5 and w >= -1e-5:
                return (u * uvs[0][0] + v * uvs[1][0] + w * uvs[2][0], u * uvs[0][1] + v * uvs[1][1] + w * uvs[2][1])
            d = abs(min(u, v, w))
            if best is None or d < best[0]:
                best = (d, (u, v, w), uvs)
        u, v, w = best[1]
        return (u * best[2][0][0] + v * best[2][1][0] + w * best[2][2][0], u * best[2][0][1] + v * best[2][1][1] + w * best[2][2][1])

    def getUVAtPoint(self, point, *args):
        space = _space_of(args)
        out = next((a for a in args if _is_ptr(a)), None)
        uv = self._uv_at_point(point, space)
        if out is not None:
            _put(out, uv[0], uv[1])
            return None
        return uv

    def getPointAtUV(self, p, uvPoint, space=MSpace.kObject, uvSet=None, tolerance=0.0, status=None):
        m = self._m()
        u0, v0 = _iuv_pair(uvPoint)
        target = MPoint(float(u0), float(v0), 0.0)
        best = None
        for pts, uvs in self._uv_triangles():
            a = MPoint(uvs[0][0], uvs[0][1], 0.0)
            b = MPoint(uvs[1][0], uvs[1][1], 0.0)
            c = MPoint(uvs[2][0], uvs[2][1], 0.0)
            u, v, w = self._barycentric(target, a, b, c)
            q = MPoint(u * pts[0].x + v * pts[1].x + w * pts[2].x, u * pts[0].y + v * pts[1].y + w * pts[2].y, u * pts[0].z + v * pts[1].z + w * pts[2].z)
            d = abs(min(u, v, w))
            if best is None or d < best[0]:
                best = (d, q)
        q = best[1]
        if space == MSpace.kWorld:
            q = q * m.world()
        _istatus(status)
        return _iout(p, q)

    def getAxisAtUV(self, normal, uTangent, vTangent, uvPoint, space=MSpace.kObject, uvSet=None, tolerance=0.0, status=None):
        m = self._m()
        n = m.face_normal(self._index(), space)
        u0, v0 = _iuv_pair(uvPoint)
        target = MPoint(float(u0), float(v0), 0.0)
        best = None
        for pts, uvs in self._uv_triangles():
            a = MPoint(uvs[0][0], uvs[0][1], 0.0)
            b = MPoint(uvs[1][0], uvs[1][1], 0.0)
            c = MPoint(uvs[2][0], uvs[2][1], 0.0)
            u, v, w = self._barycentric(target, a, b, c)
            d = abs(min(u, v, w))
            if best is None or d < best[0]:
                best = (d, pts, uvs)
        _, pts, uvs = best
        du = MVector(uvs[1][0] - uvs[0][0], uvs[1][1] - uvs[0][1], 0.0)
        dv = MVector(uvs[2][0] - uvs[0][0], uvs[2][1] - uvs[0][1], 0.0)
        det = du.x * dv.y - du.y * dv.x
        if abs(det) < 1e-20:
            ut, vt = MVector(1, 0, 0), MVector(0, 1, 0)
        else:
            e1 = MVector(pts[1] - pts[0])
            e2 = MVector(pts[2] - pts[0])
            ut = (e1 * (dv.y / det) + e2 * (-du.y / det))
            vt = (e1 * (-dv.x / det) + e2 * (du.x / det))
            if space == MSpace.kWorld:
                ut = ut.transformAsNormal(m.world())
                vt = vt.transformAsNormal(m.world())
            ut, vt = ut.normal(), vt.normal()
        for out, value in ((normal, n), (uTangent, ut), (vTangent, vt)):
            if _is_ptr(out):
                _put(out, value.x, value.y, value.z)
            elif out is not None:
                out.set(value.x, value.y, value.z)
        _istatus(status)
        return None

    def updateSurface(self, status=None):
        self._data = None
        _istatus(status)
        return self


class MItMeshFaceVertex(_MeshIter):
    """Walks a mesh's face vertices (corner per face), reading points, normals, UVs and colours."""

    _fn = MFn.kMeshVtxFaceComponent

    def _set_component(self, component):
        self._ids = None
        self._n = None
        if component is None or (isinstance(component, MObject) and component.isNull()):
            return
        m = self._m()
        if component._kind == "comp" and component._fn == self._fn:
            self._ids = [m.corner(f, v) for v, f in component._comp]
        elif component._kind == "comp" and component._fn == MFn.kMeshPolygonComponent:
            self._ids = [c for f in m.compact(component._fn, component._comp) for c in range(*m.face(f))]
        else:
            _fail(message="The component is not of this iterator's type")

    def _total(self):
        return self._m().num_corners

    def vertexId(self, status=None):
        _istatus(status)
        return self._m().connects[self._index()]

    vertId = vertexId

    def faceId(self, status=None):
        _istatus(status)
        return self._m().corner_face(self._index())

    def faceVertexId(self, status=None):
        m = self._m()
        c = self._index()
        _istatus(status)
        return c - m.offsets[m.corner_face(c)]

    faceVertId = faceVertexId

    def faceVertex(self, status=None):
        return self.currentItem(status)

    def position(self, space=MSpace.kObject, status=None):
        _istatus(status)
        return self._m().point(self.vertexId(), space)

    def getNormal(self, *args):
        out = next((a for a in args if isinstance(a, MVector)), None)
        space = _space_of(args)
        v = self._m().corner_normal(self._index(), space)
        return _iout(out, v)

    def normalId(self, status=None):
        _istatus(status)
        return self._m().normal_ids()[0][self._index()]

    def tangentId(self, status=None):
        _istatus(status)
        ids = self._m().tangent_ids()
        return ids[self._index()] if ids else -1

    def getTangent(self, space=MSpace.kObject, uvSet=None, status=None):
        m = self._m()
        t = m.tangent_at(self._index(), uvSet)
        _istatus(status)
        if t is None:
            return MVector()
        v = m.dir_out(t[0], t[1], t[2], space)
        return v if v.length() > 0.0 else MVector()

    def getBinormal(self, space=MSpace.kObject, uvSet=None, status=None):
        m = self._m()
        t = m.tangent_at(self._index(), uvSet)
        _istatus(status)
        if t is None:
            return MVector()
        c = self._index()
        n = m.corner_normals
        b = MVector(n[c * 3], n[c * 3 + 1], n[c * 3 + 2]) ^ MVector(t[0], t[1], t[2])
        if t[3] < 0.0:
            b = -b
        return m.dir_out(b.x, b.y, b.z, space)

    def hasUVs(self, *args):
        return self._m().has_uvs

    def getUV(self, *args):
        m = self._m()
        if not m.has_uvs:
            _fail(message="Mesh has no UVs")
        out = next((a for a in args if _is_ptr(a)), None)
        uv = m.uv_of_corner(self._index())
        if out is not None:
            _put(out, uv[0], uv[1])
            return None
        return uv

    def getUVIndex(self, *args):
        ptr = next((a for a in args if _is_ptr(a)), None)
        idx = self._m().corner_maps[self._index()]
        if ptr is not None:
            _put(ptr, idx)
            return None
        return idx

    def hasColor(self, status=None):
        _istatus(status)
        return bool(self._m().colors()["sets"])

    def getColor(self, *args):
        out = next((a for a in args if isinstance(a, MColor)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        c = self._m().color_at(self._index(), set_name)
        color = MColor(*c) if c is not None else MColor()
        return _iout(out, color)

    def getColorIndex(self, *args):
        ptr = next((a for a in args if _is_ptr(a)), None)
        set_name = next((a for a in args if isinstance(a, str)), None)
        d = self._m().colors(set_name)
        idx = self._index() if d["values"] else -1
        if ptr is not None:
            _put(ptr, idx)
            return None
        return idx

    def updateSurface(self, status=None):
        self._data = None
        _istatus(status)
        return None

    def geomChanged(self, status=None):
        self._data = None
        self._n = None
        _istatus(status)
        return None

    def setIndex(self, faceId, vertFaceId, prevFaceId=None, prevVertId=None, status=None):
        m = self._m()
        face = int(faceId)
        vert = int(vertFaceId)
        a, b = m.face(face)
        c = a + vert
        if not a <= c < b:
            _fail(message="Face vertex index out of range")
        before_face = self._m().corner_face(self._index()) if not self.isDone() else -1
        before_vert = self.faceVertexId() if not self.isDone() else -1
        self._ids = [c]
        self._k = 0
        self._n = None
        _istatus(status)
        if prevFaceId is None and prevVertId is None:
            return (before_face, before_vert)
        if prevFaceId is not None:
            _put(prevFaceId, before_face)
        if prevVertId is not None:
            _put(prevVertId, before_vert)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Subdivision-surface iterators


def _isubd_function(subdObject):
    if isinstance(subdObject, MFnSubd):
        return subdObject
    return MFnSubd(subdObject)


class _ISubdBase:
    """The walk over one subdivision surface's vertices or edges at a level."""

    def __init__(self, subdObject, ret=None):
        self._fn = None
        self._valid = False
        self._level = 0
        self._at = 0
        self._count = 0
        try:
            self._fn = _isubd_function(subdObject)
            self._fn._level(0)
            self._valid = True
            self._measure()
        except Exception:
            self._valid = False
        _istatus(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)

    @classmethod
    def className(cls):
        return cls.__name__

    def _measure(self):
        try:
            self._fn._level(self._level)
            self._count = self._items_at(self._level)
        except Exception:
            self._valid = False
            self._count = 0
        if self._at > self._count:
            self._at = self._count

    def _items_at(self, level):
        raise NotImplementedError

    def _global_index(self, st):
        raise NotImplementedError

    def _check(self, ret=None):
        if not self._valid:
            _istatus(ret, MStatus.kInvalidParameter)
            return False
        return True

    def reset(self, ret=None):
        self._at = 0
        _istatus(ret)
        return MStatus(MStatus.kSuccess)

    def next(self, ret=None):
        if not self._valid:
            _istatus(ret, MStatus.kInvalidParameter)
            return MStatus(MStatus.kInvalidParameter)
        self._at += 1
        _istatus(ret)
        return MStatus(MStatus.kSuccess)

    def isDone(self, ret=None):
        _istatus(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return (not self._valid) or self._at >= self._count

    def isValid(self, ret=None):
        _istatus(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return self._valid

    def level(self, ret=None):
        _istatus(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return self._level

    def setLevel(self, level, ret=None):
        if not self._valid:
            _istatus(ret, MStatus.kInvalidParameter)
            return None
        new = int(level)
        try:
            self._fn._level(new)
        except Exception:
            _istatus(ret, MStatus.kInvalidParameter)
            return None
        self._level = new
        self._at = 0
        self._measure()
        _istatus(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return None

    def index(self, ret=None):
        if not self._check(ret):
            return 0
        st = self._fn._state()
        return self._global_index(st)


class MItSubdVertex(_ISubdBase):
    """Walk the vertices of a subdivision surface, by their global ids."""

    def _items_at(self, level):
        return self._fn.vertexCount(level)

    def _global_index(self, st):
        return _subd_vertex_id(st, self._level, self._at)


class MItSubdEdge(_ISubdBase):
    """Walk the edges of a subdivision surface, and read or set their sharpness."""

    def _items_at(self, level):
        return self._fn.edgeCount(level)

    def _global_index(self, st):
        _subd_ensure(st, self._level)
        return self._fn._global_edge(st, self._level, self._at)

    def isSharp(self, ret=None):
        if not self._check(ret):
            return False
        _istatus(ret)
        return self.index() in self._fn._state()["creased_e"]

    def setSharpness(self, sharp, ret=None):
        if not self._check(ret):
            return None
        st = self._fn._state()
        gid = self.index()
        if sharp:
            st["creased_e"].add(gid)
        else:
            st["creased_e"].discard(gid)
        _istatus(ret)
        return None

    def isBoundary(self, ret=None):
        if not self._check(ret):
            return False
        _istatus(ret)
        return self._fn.edgeIsBoundary(self.index())


class MItSubdFace:
    """Walks the faces of a subdivision surface at one level, in that level's face order."""

    def __init__(self, subdObject, ret=None):
        self._fn = _isubd_function(subdObject)
        self._level = 0
        self._index = 0
        _istatus(ret)

    @staticmethod
    def className():
        return "MItSubdFace"

    def _state(self):
        return self._fn._level(self._level)

    def reset(self, ret=None):
        self._index = 0
        _istatus(ret)
        return self

    def next(self, ret=None):
        self._index += 1
        _istatus(ret)
        return self

    def isDone(self, ret=None):
        st = self._state()
        _istatus(ret)
        return self._index >= len(st["levels"][self._level]["faces"])

    def isValid(self, ret=None):
        if not 0 <= self._level <= _SUBD_MAX_LEVEL:
            _istatus(ret, MStatus.kInvalidParameter)
            return False
        try:
            self._state()
        except RuntimeError:
            _istatus(ret, MStatus.kInvalidParameter)
            return False
        _istatus(ret)
        return True

    def level(self, ret=None):
        _istatus(ret)
        return self._level

    def setLevel(self, level, ret=None):
        self._level = int(level)
        self._index = 0
        self._state()
        _istatus(ret)
        return self

    def index(self, ret=None):
        if self.isDone():
            _fail(message="The iterator is past the last face")
        st = self._state()
        _istatus(ret)
        return st["poly_offsets"][self._level] + self._index
