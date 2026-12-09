# aztek.OpenAztek (maya.OpenMaya): the reference's Python API 1.0, built on the 2.0 classes of maya.api.OpenMaya.
#
# 1.0 hands results back through the arguments (an MDagPath to fill, an MScriptUtil pointer for a number) where 2.0
# returns them. Each class here is its 2.0 class with the 1.0 calls on top; what a 2.0 call returns comes back as the
# 1.0 class, so `arr.length()` and the other 1.0 spellings work on everything a script gets.

import math as _math
import os as _os
import struct as _struct
import sys as _sys
import threading as _threading
import time as _time

import aztek.api.OpenAztek as _om2

_V1 = {}


def _to1(x):
    """A 2.0 value as its 1.0 class (in place); arrays have their items turned too."""
    c = _V1.get(type(x))
    if c is not None:
        try:
            x.__class__ = c
        except TypeError:
            return x
        if isinstance(x, list) and x and type(x[0]) in _V1:
            for v in x:
                _to1(v)
        return x
    if type(x) is tuple:
        return tuple(_to1(v) for v in x)
    if type(x) is list:
        return [_to1(v) for v in x]
    return x


_PLAIN = {int, float, bool, str, type(None)}


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


def _wrapped(f):
    def call(*a, **k):
        r = f(*a, **k)
        return r if type(r) in _PLAIN or type(r).__module__ == "aztek.OpenAztek" else _to1(r)

    call.__name__ = getattr(f, "__name__", "call")
    call.__doc__ = getattr(f, "__doc__", None)
    return call


_SKIP = {
    "__init__", "__new__", "__class__", "__getattribute__", "__setattr__", "__delattr__", "__init_subclass__",
    "__subclasshook__", "__slots__", "__dict__", "__weakref__", "__module__", "__doc__", "__repr__", "__str__",
    "__hash__", "__eq__", "__ne__", "__len__", "__bool__", "__contains__", "__reduce__", "__reduce_ex__",
    "__getstate__", "__setstate__", "__sizeof__", "__format__", "__dir__", "__lt__", "__le__", "__gt__", "__ge__",
    "__qualname__", "__firstlineno__", "__static_attributes__", "__abstractmethods__",
}


def _get_named(self, name):
    """1.0's getX() where 2.0 calls it x(): getTranslation, getRotatePivot and the rest."""
    if name.startswith("get") and len(name) > 3:
        f = getattr(type(self), name[3].lower() + name[4:], None)
        if callable(f):
            return _wrapped(f.__get__(self))
    raise AttributeError("'%s' object has no attribute '%s'" % (type(self).__name__, name))


def _v1(base, body=None, name=None):
    """The 1.0 class over a 2.0 one: the 1.0 calls in `body`, every other call handing back 1.0 values."""
    body = dict(body or {})
    ns = {"__slots__": (), "__module__": "aztek.OpenAztek"}
    done = set(body)
    for klass in base.__mro__:
        if klass in (object, list):
            continue
        for k, v in vars(klass).items():
            if k in done or k in _SKIP or (k.startswith("_") and not k.startswith("__")):
                continue
            done.add(k)
            if isinstance(v, staticmethod):
                ns[k] = staticmethod(_wrapped(v.__func__))
            elif isinstance(v, classmethod):
                ns[k] = classmethod(_wrapped(v.__func__))
            elif isinstance(v, property):
                # 1.0 has calls where 2.0 has properties: fn.name(), fn.setKeyable(True), fn.isKeyable().
                ns[k] = _wrapped(v.fget)
                cap = k[0].upper() + k[1:]
                if v.fset is not None:
                    setter = "set" + cap
                    if setter not in done and not hasattr(base, setter):
                        ns[setter] = (lambda fset: lambda self, value: fset(self, value))(v.fset)
                        done.add(setter)
                if not k.startswith("is"):
                    asker = "is" + cap
                    if asker not in done and not hasattr(base, asker):
                        ns[asker] = ns[k]
                        done.add(asker)
            elif callable(v) and not isinstance(v, type):
                ns[k] = _wrapped(v)
    for k in ("__iter__",):
        if k not in body and hasattr(base, k) and issubclass(base, list):
            ns[k] = lambda self: (_to1(v) for v in list.__iter__(self))
    ns.update(body)
    if "__getattr__" not in ns and not hasattr(base, "__getattr__"):
        ns["__getattr__"] = _get_named
    c = type(name or base.__name__, (base,), ns)
    _V1[base] = c
    return c


def _copy(dst, src):
    """Puts what `src` holds into the out argument `dst`, as 1.0 fills the argument it is given."""
    if isinstance(dst, list):
        dst[:] = list(src)
        return
    for klass in type(src).__mro__:
        for slot in getattr(klass, "__slots__", ()):
            if hasattr(src, slot):
                object.__setattr__(dst, slot, getattr(src, slot))
    d = getattr(src, "__dict__", None)
    if d is not None and hasattr(dst, "__dict__"):
        dst.__dict__.update(d)


# ---------------------------------------------------------------------------------------------------------------------
# Status, strings and pointers


class MStatus:
    kSuccess = 0
    kFailure = 1
    kInsufficientMemory = 2
    kInvalidParameter = 3
    kLicenseFailure = 4
    kUnknownParameter = 5
    kNotImplemented = 6
    kNotFound = 7
    kEndOfFile = 8

    def __init__(self, code=0):
        self._code = code.statusCode() if isinstance(code, MStatus) else int(code)

    def statusCode(self):
        return self._code

    def error(self):
        return self._code != 0

    def __bool__(self):
        return self._code == 0

    def __eq__(self, o):
        return self._code == (o.statusCode() if isinstance(o, MStatus) else o)

    def __hash__(self):
        return hash(self._code)

    def clear(self):
        self._code = 0

    def perror(self, msg=""):
        _om2.MGlobal.displayError(msg)

    def pAPIerror(self, file="", line=0):
        if self._code != MStatus.kSuccess:
            _om2.MGlobal.displayError("%s(%d): API error" % (file, int(line)))

    def set(self, status, statusCode, internalStatusCode=0):
        self._code = MStatus.kSuccess if status else int(statusCode)

    def setSuccess(self):
        self._code = MStatus.kSuccess

    def errorString(self):
        return "" if self._code == 0 else "(kFailure)"


kUnknownParameter = MStatus.kUnknownParameter


class MTimer:
    """An elapsed-time meter: beginTimer starts it, endTimer stops it, and elapsedTime answers the span in seconds."""

    def __init__(self, other=None):
        self._start = None
        self._elapsed = 0.0
        if isinstance(other, MTimer):
            self._start = other._start
            self._elapsed = other._elapsed

    def beginTimer(self):
        self._start = _time.perf_counter()
        self._elapsed = 0.0
        return None

    def endTimer(self):
        if self._start is not None:
            self._elapsed = _time.perf_counter() - self._start
            self._start = None
        return None

    def elapsedTime(self):
        if self._start is not None:
            return _time.perf_counter() - self._start
        return self._elapsed

    def clear(self):
        self._start = None
        self._elapsed = 0.0
        return None

    def __eq__(self, other):
        return isinstance(other, MTimer) and self._elapsed == other._elapsed

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._elapsed)


def _atomic_slot(variable):
    """The integer cell a pointer argument names, so the atomic calls work on the caller's own value."""
    if isinstance(variable, _Ptr):
        if not variable.v:
            variable.v.append(0)
        return variable.v, 0
    if isinstance(variable, MScriptUtil):
        return variable._v, 0
    if isinstance(variable, list):
        if not variable:
            variable.append(0)
        return variable, 0
    _fail(message="Expected an integer pointer")


class MAtomic:
    """The integer operations a plug-in may use from several threads. Python holds the GIL around each call, so each
    read and write below is already one indivisible step."""

    @staticmethod
    def _read(variable):
        v, i = _atomic_slot(variable)
        return int(v[i])

    @staticmethod
    def _write(variable, value):
        v, i = _atomic_slot(variable)
        v[i] = int(value)
        return int(value)

    @staticmethod
    def preIncrement(variable):
        return MAtomic._write(variable, MAtomic._read(variable) + 1)

    @staticmethod
    def postIncrement(variable):
        old = MAtomic._read(variable)
        MAtomic._write(variable, old + 1)
        return old

    @staticmethod
    def increment(variable, incrementValue):
        return MAtomic._write(variable, MAtomic._read(variable) + int(incrementValue))

    @staticmethod
    def preDecrement(variable):
        return MAtomic._write(variable, MAtomic._read(variable) - 1)

    @staticmethod
    def postDecrement(variable):
        old = MAtomic._read(variable)
        MAtomic._write(variable, old - 1)
        return old

    @staticmethod
    def decrement(variable, decrementValue):
        return MAtomic._write(variable, MAtomic._read(variable) - int(decrementValue))

    @staticmethod
    def set(variable, newValue):
        return MAtomic._write(variable, int(newValue))

    @staticmethod
    def compareAndSwap(variable, compareValue, swapValue):
        """Writes the new value only when the current one is the compared value, and answers the value read."""
        old = MAtomic._read(variable)
        if old == int(compareValue):
            MAtomic._write(variable, int(swapValue))
        return old


def _fill_string(out, value):
    """Writes a string through an MString out argument, or appends it to a list handed in."""
    if isinstance(out, MString):
        out.set(str(value))
    elif isinstance(out, list):
        out[:] = [MString(value)]
    elif out is not None:
        try:
            out.set(str(value))
        except Exception:
            pass


def _fill_string_array(out, values):
    if isinstance(out, list):
        out[:] = [MString(v) for v in values]
    elif out is not None:
        try:
            out.set([MString(v) for v in values])
        except Exception:
            pass


class MExternalContentInfoTable:
    """The external files a scene's nodes point at, each with the path as written, the resolved path, the node that
    holds it and the roles it plays."""

    def __init__(self, data=None):
        self._entries = []
        if isinstance(data, MExternalContentInfoTable):
            self._entries = [dict(e) for e in data._entries]

    def _find(self, key):
        k = str(key)
        for i, e in enumerate(self._entries):
            if e["key"] == k:
                return i
        return -1

    def _add(self, key, unresolved, resolved, context, roles):
        entry = {
            "key": str(key),
            "unresolved": str(unresolved),
            "resolved": str(resolved),
            "context": "" if context is None else str(context),
            "roles": [str(r) for r in (roles or [])],
        }
        i = self._find(key)
        if i < 0:
            self._entries.append(entry)
        else:
            self._entries[i] = entry
        return None

    def addResolvedEntry(self, *args):
        if len(args) == 5:
            return self._add(args[0], args[1], args[2], args[3], args[4])
        if len(args) == 4:
            return self._add(args[0], args[1], args[2], "", args[3])
        _fail(message="(kInvalidParameter): addResolvedEntry takes a key, the two paths and the roles")

    def addUnresolvedEntry(self, *args):
        if len(args) == 4:
            return self._add(args[0], args[1], "", args[2], args[3])
        if len(args) == 3:
            return self._add(args[0], args[1], "", "", args[2])
        if len(args) == 2:
            return self._add(args[0], args[1], "", "", [])
        _fail(message="(kInvalidParameter): addUnresolvedEntry takes a key, the unresolved path, the node and the roles")

    def getInfo(self, key, *args):
        i = self._find(key)
        if i < 0:
            _fail(message="(kInvalidParameter): No external content entry for %s" % (key,))
        e = self._entries[i]
        if len(args) == 4:
            _fill_string(args[0], e["unresolved"])
            _fill_string(args[1], e["resolved"])
            _fill_string(args[2], e["context"])
            _fill_string_array(args[3], e["roles"])
        elif len(args) == 3:
            _fill_string(args[0], e["unresolved"])
            _fill_string(args[1], e["resolved"])
            _fill_string_array(args[2], e["roles"])
        else:
            _fail(message="(kInvalidParameter): getInfo takes the out strings and roles")
        return None

    def getEntry(self, index, *args):
        i = int(index)
        if i < 0 or i >= len(self._entries):
            _fail(message="(kInvalidParameter): No external content entry at index %d" % i)
        e = self._entries[i]
        if len(args) == 5:
            _fill_string(args[0], e["key"])
            _fill_string(args[1], e["unresolved"])
            _fill_string(args[2], e["resolved"])
            _fill_string(args[3], e["context"])
            _fill_string_array(args[4], e["roles"])
        elif len(args) == 4:
            _fill_string(args[0], e["key"])
            _fill_string(args[1], e["unresolved"])
            _fill_string(args[2], e["resolved"])
            _fill_string_array(args[3], e["roles"])
        else:
            _fail(message="(kInvalidParameter): getEntry takes an index and the out strings")
        return None

    def length(self):
        return len(self._entries)


class MSpinLock:
    """A lock a plug-in may hold across threads: lock blocks until it is free, tryLock answers whether it got it."""

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        self._lock = _threading.Lock()

    def lock(self):
        self._lock.acquire()
        return None

    def unlock(self):
        self._lock.release()
        return None

    def tryLock(self):
        return self._lock.acquire(False)


class MTesselationParams:
    """How a surface is turned into polygons: the format, the output and the fitting settings."""

    kTriangleCountFormat = 0
    kStandardFitFormat = 1
    kGeneralFormat = 2

    kTriangles = 0
    kQuads = 1

    kSurface3DDistance = 0
    kSurface3DEquiSpaced = 1
    kSurfaceEquiSpaced = 2
    kSpanEquiSpaced = 3

    kUseFractionalTolerance = 0
    kUseChordHeightRatio = 1
    kUseMinEdgeLength = 2
    kUseMaxEdgeLength = 3
    kUseMaxNumberPolys = 4
    kUseMaxSubdivisionLevel = 5
    kUseMinScreenSize = 6
    kUseMaxUVRectangleSize = 7
    kUseTriangleEdgeSwapping = 8
    kUseRelativeTolerance = 9
    kUseEdgeSmooth = 10
    kLastFlag = 11

    def __init__(self, format=kStandardFitFormat, output=kTriangles):
        self._format = int(format)
        self._output = int(output)
        self._triangle_count = 0
        self._std_chord_height = 0.0
        self._std_fractional = 0.0
        self._std_min_edge = 0.0
        self._fit_tolerance = 0.0
        self._chord_height = 0.0
        self._min_edge = 0.0
        self._max_edge = 0.0
        self._max_polys = 0
        self._max_level = 0.0
        self._min_screen = (0.0, 0.0)
        self._screen_transform = MMatrix()
        self._max_uv = (0.0, 0.0)
        self._relative_tolerance = 0.0
        self._edge_smooth = 0.0
        self._delta_3d = 0.0
        self._u_isoparm = 0
        self._v_isoparm = 0
        self._u_number = 0
        self._v_number = 0
        self._bbox_diagonal = 0.0
        self._u_fraction = 0.0
        self._v_fraction = 0.0
        self._flags = {}

    def assign(self, other):
        if not isinstance(other, MTesselationParams):
            raise TypeError("assign needs MTesselationParams")
        self.__dict__.update(other.__dict__)
        self._flags = dict(other._flags)
        self._min_screen = tuple(other._min_screen)
        self._max_uv = tuple(other._max_uv)
        self._screen_transform = MMatrix(other._screen_transform)
        return None

    def setFormatType(self, kind):
        self._format = int(kind)

    def setOutputType(self, kind):
        self._output = int(kind)

    def setTriangleCount(self, count):
        self._triangle_count = int(count)

    def setStdChordHeightRatio(self, value):
        self._std_chord_height = float(value)

    def setStdFractionalTolerance(self, value):
        self._std_fractional = float(value)

    def setStdMinEdgeLength(self, value):
        self._std_min_edge = float(value)

    def setSubdivisionFlag(self, kind, use):
        self._flags[int(kind)] = bool(use)

    def setFitTolerance(self, value):
        self._fit_tolerance = float(value)

    def setChordHeightRatio(self, value):
        self._chord_height = float(value)

    def setMinEdgeLength(self, value):
        self._min_edge = float(value)

    def setMaxEdgeLength(self, value):
        self._max_edge = float(value)

    def setMaxNumberPolys(self, value):
        self._max_polys = int(value)

    def setMaxSubdivisionLevel(self, value):
        self._max_level = float(value)

    def setMinScreenSize(self, a, b):
        self._min_screen = (float(a), float(b))

    def setWorldspaceToScreenTransform(self, matrix):
        self._screen_transform = MMatrix(matrix)

    def setMaxUVRectangleSize(self, a, b):
        self._max_uv = (float(a), float(b))

    def setRelativeFitTolerance(self, value):
        self._relative_tolerance = float(value)

    def setEdgeSmoothFactor(self, value):
        self._edge_smooth = float(value)

    def set3DDelta(self, value):
        self._delta_3d = float(value)

    def setUIsoparmType(self, kind):
        self._u_isoparm = int(kind)

    def setVIsoparmType(self, kind):
        self._v_isoparm = int(kind)

    def setUNumber(self, count):
        self._u_number = int(count)

    def setVNumber(self, count):
        self._v_number = int(count)

    def setBoundingBoxDiagonal(self, value):
        self._bbox_diagonal = float(value)

    def setUDistanceFraction(self, value):
        self._u_fraction = float(value)

    def setVDistanceFraction(self, value):
        self._v_fraction = float(value)

    def __copy__(self):
        other = MTesselationParams(self._format, self._output)
        other.assign(self)
        return other

    @staticmethod
    def className():
        return "MTesselationParams"


class MAttributeIndex:
    """An attribute's index: one value, or the lower and upper ends of a range."""

    kInteger = 0
    kFloat = 1

    def __init__(self, value=None):
        self._type = MAttributeIndex.kInteger
        self._value = None
        self._lower = None
        self._upper = None
        if isinstance(value, MAttributeIndex):
            self.assign(value)
        elif isinstance(value, bool):
            self.setValue(int(value))
        elif isinstance(value, int):
            self.setValue(value)
        elif isinstance(value, float):
            self.setValue(value)

    def assign(self, other):
        self._type = other._type
        self._value = other._value
        self._lower = other._lower
        self._upper = other._upper
        return None

    def type(self):
        return self._type

    def hasRange(self):
        return self._lower is not None or self._upper is not None

    def hasValidRange(self):
        if self._lower is None or self._upper is None:
            return True
        return self._lower <= self._upper

    def hasLowerBound(self):
        return self._lower is not None

    def hasUpperBound(self):
        return self._upper is not None

    def isBounded(self):
        return self._value is not None or (self._lower is not None and self._upper is not None)

    def _typed(self, out, value):
        kind = float if isinstance(value, float) or self._type == MAttributeIndex.kFloat else int
        cast = getattr(out, "cast", None)
        if cast is not None:
            if kind is float and cast is not float:
                _om2._fail(status="kFailure", message="The index is a float and the pointer is not")
            if kind is int and cast is not int:
                _om2._fail(status="kFailure", message="The index is an integer and the pointer is not")
        _put(out, kind(value))

    def _read(self, out, value, what):
        if value is None:
            _om2._fail(status="kFailure", message="The index has no %s" % (what,))
        self._typed(out, value)

    def getLower(self, out):
        self._read(out, self._lower, "lower bound")
        return None

    def getUpper(self, out):
        self._read(out, self._upper, "upper bound")
        return None

    def getValue(self, out):
        self._read(out, self._value, "value")
        return None

    def setType(self, kind):
        self._type = int(kind)
        self._value = None
        self._lower = None
        self._upper = None
        return None

    def setValue(self, value):
        self._type = MAttributeIndex.kFloat if isinstance(value, float) else MAttributeIndex.kInteger
        self._value = float(value) if self._type == MAttributeIndex.kFloat else int(value)
        self._lower = None
        self._upper = None
        return None

    def setLower(self, value):
        self._type = MAttributeIndex.kFloat if isinstance(value, float) else MAttributeIndex.kInteger
        self._value = None
        self._lower = float(value) if self._type == MAttributeIndex.kFloat else int(value)
        return None

    def setUpper(self, value):
        self._type = MAttributeIndex.kFloat if isinstance(value, float) else MAttributeIndex.kInteger
        self._value = None
        self._upper = float(value) if self._type == MAttributeIndex.kFloat else int(value)
        return None

    @staticmethod
    def className():
        return "MAttributeIndex"


class MAttributeSpec:
    """A named attribute and its per-dimension indices."""

    def __init__(self, name=""):
        self._name = ""
        self._dimensions = []
        if isinstance(name, MAttributeSpec):
            self.assign(name)
        elif isinstance(name, str):
            self._name = name

    def assign(self, other):
        self._name = other._name
        self._dimensions = [MAttributeIndex(i) for i in other._dimensions]
        return None

    def name(self):
        return self._name

    def setName(self, name):
        self._name = str(name)
        return None

    def dimensions(self):
        return len(self._dimensions)

    def setDimensions(self, count):
        n = int(count)
        now = len(self._dimensions)
        if n < now:
            del self._dimensions[n:]
        else:
            self._dimensions.extend(MAttributeIndex() for _ in range(n - now))
        return None

    def __getitem__(self, index):
        i = int(index)
        return self._dimensions[i] if 0 <= i < len(self._dimensions) else MAttributeIndex()

    def __eq__(self, other):
        if not isinstance(other, MAttributeSpec):
            return NotImplemented
        if self._name != other._name or len(self._dimensions) != len(other._dimensions):
            return False
        return all(
            (a._type, a._value, a._lower, a._upper) == (b._type, b._value, b._lower, b._upper)
            for a, b in zip(self._dimensions, other._dimensions)
        )

    def __ne__(self, other):
        r = self.__eq__(other)
        return r if r is NotImplemented else not r

    __hash__ = None

    @staticmethod
    def className():
        return "MAttributeSpec"


class MAttributeSpecArray(list):
    """An array of attribute specs: the reference's order for insert is (element, index)."""

    def __init__(self, *args):
        list.__init__(self)
        self._increment = 8
        if not args:
            return
        if len(args) == 2 and isinstance(args[0], int):
            list.extend(self, [MAttributeSpec(args[1]) for _ in range(args[0])])
        elif isinstance(args[0], MAttributeSpecArray):
            list.extend(self, [MAttributeSpec(x) for x in args[0]])
        else:
            list.extend(self, [self._spec(x) for x in args[0]])

    @staticmethod
    def _spec(value):
        if not isinstance(value, MAttributeSpec):
            raise TypeError("MAttributeSpecArray holds MAttributeSpec values")
        return value

    def __getitem__(self, index):
        if isinstance(index, slice):
            out = MAttributeSpecArray()
            list.extend(out, list.__getitem__(self, index))
            return out
        return list.__getitem__(self, index)

    def __setitem__(self, index, value):
        if isinstance(index, slice):
            list.__setitem__(self, index, [self._spec(x) for x in value])
        else:
            list.__setitem__(self, index, self._spec(value))

    def length(self):
        return len(self)

    def assign(self, other):
        self[:] = [MAttributeSpec(x) for x in other]
        return self

    def set(self, element, index):
        list.__setitem__(self, int(index), self._spec(element))
        return None

    def setLength(self, length):
        n = int(length)
        now = len(self)
        if n < now:
            del self[n:]
        else:
            list.extend(self, [MAttributeSpec() for _ in range(n - now)])
        return None

    def remove(self, index):
        del self[int(index)]
        return None

    def insert(self, element, index):
        list.insert(self, int(index), self._spec(element))
        return None

    def append(self, element):
        list.append(self, self._spec(element))
        return None

    def copy(self, source):
        self[:] = [MAttributeSpec(x) for x in source]
        return None

    def clear(self):
        list.clear(self)
        return None

    def sizeIncrement(self):
        return self._increment

    def setSizeIncrement(self, value):
        self._increment = int(value)
        return None

    def begin(self):
        return _om2._PositionIterator(self, 0)

    def cbegin(self):
        return self.begin()

    def end(self):
        return _om2._PositionIterator(self, len(self))

    def cend(self):
        return self.end()

    @staticmethod
    def className():
        return "MAttributeSpecArray"

def _put_time(dst, value):
    """Fills an MTime given as an out argument."""
    if isinstance(dst, _om2.MTime):
        dst.value = float(value)
    elif isinstance(dst, list):
        dst[:] = [float(value)]
    elif dst is not None:
        _put(dst, float(value))


class MCacheFormatDescription:
    """What a geometry cache holds: its file layout, its timing and one entry per channel."""

    kNoFile = 0
    kOneFile = 1
    kOneFilePerFrame = 2

    kUnknownData = 0
    kDouble = 1
    kDoubleArray = 2
    kDoubleVectorArray = 3
    kInt32Array = 4
    kFloatArray = 5
    kFloatVectorArray = 6

    kRegular = 0
    kIrregular = 1

    def __init__(self):
        self._distribution = MCacheFormatDescription.kNoFile
        self._time_per_frame = MTime(1.0)
        self._info = []
        self._channels = []

    def setDistribution(self, distribution):
        self._distribution = int(distribution)
        return None

    def setTimePerFrame(self, time):
        self._time_per_frame = MTime(time)
        return None

    def addDescriptionInfo(self, info):
        self._info.append(str(info))
        return None

    def addChannel(self, name, interpretation, data_type, sampling_type, sampling_rate, start, end, status=None):
        self._channels.append(
            {
                "name": str(name),
                "interpretation": str(interpretation),
                "data": int(data_type),
                "sampling": int(sampling_type),
                "rate": MTime(sampling_rate),
                "start": MTime(start),
                "end": MTime(end),
            }
        )
        _put(status, 0)
        return len(self._channels) - 1

    def getDistribution(self):
        return self._distribution

    def getTimePerFrame(self):
        return MTime(self._time_per_frame)

    def getStartAndEndTimes(self, start, end):
        if not self._channels:
            _put_time(start, 0.0)
            _put_time(end, 0.0)
            return None
        first = min(ch["start"].value for ch in self._channels)
        last = max(ch["end"].value for ch in self._channels)
        _put_time(start, first)
        _put_time(end, last)
        return None

    def getDescriptionInfo(self, info=None):
        if info is None:
            return MStringArray(self._info)
        info[:] = list(self._info)
        return None

    def getNumChannels(self):
        return len(self._channels)

    def _channel(self, index):
        i = int(index)
        if not 0 <= i < len(self._channels):
            _om2._fail(status="kFailure", message="There is no channel at that index")
        return self._channels[i]

    def getChannelName(self, index):
        return MString(self._channel(index)["name"])

    def getChannelInterpretation(self, index):
        return MString(self._channel(index)["interpretation"])

    def getChannelDataType(self, index):
        return self._channel(index)["data"]

    def getChannelSamplingType(self, index):
        return self._channel(index)["sampling"]

    def getChannelSamplingRate(self, index):
        return MTime(self._channel(index)["rate"])

    def getChannelStartTime(self, index):
        return MTime(self._channel(index)["start"])

    def getChannelEndTime(self, index):
        return MTime(self._channel(index)["end"])

    @staticmethod
    def className():
        return "MCacheFormatDescription"


class MString(str):
    """A string that also has the reference's 1.0 calls, including the setters that change it in place."""

    def __new__(cls, value="", length=None):
        s = str(value)
        if length is not None:
            s = s[: int(length)]
        self = str.__new__(cls, s)
        self._text = s
        return self

    def _t(self):
        return self.__dict__.get("_text", str.__str__(self))

    def __str__(self):
        return self._t()

    def __repr__(self):
        return repr(self._t())

    def __format__(self, spec):
        return format(self._t(), spec)

    def __eq__(self, other):
        return self._t() == (other._t() if isinstance(other, MString) else other)

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._t())

    def __len__(self):
        return len(self._t())

    def __getitem__(self, index):
        return self._t()[index]

    def __iter__(self):
        return iter(self._t())

    def __contains__(self, item):
        return item in self._t()

    def __add__(self, other):
        return MString(self._t() + str(other))

    def __radd__(self, other):
        return MString(str(other) + self._t())

    def __mul__(self, n):
        return MString(self._t() * n)

    __rmul__ = __mul__

    def encode(self, *args, **kwargs):
        return self._t().encode(*args, **kwargs)

    def asChar(self, *args):
        s = self._t()
        if args:
            _put(args[0], len(s))
        return s

    asUTF8 = asChar

    def asWChar(self, *args):
        s = self._t()
        if args:
            _put(args[0], len(s))
        return s

    def length(self):
        return len(self._t())

    def numChars(self):
        return len(self._t())

    def isEmpty(self):
        return len(self._t()) == 0

    def _set(self, value):
        self._text = str(value)

    def set(self, *args):
        if not args:
            return None
        value = args[0]
        if isinstance(value, float) and len(args) > 1:
            self._set("%.*f" % (int(args[1]), value))
        elif isinstance(value, float):
            self._set(repr(value))
        elif len(args) > 1 and isinstance(args[1], int):
            self._set(str(value)[: int(args[1])])
        else:
            self._set(str(value))
        return None

    def setUTF8(self, value):
        self._set(value)
        return None

    def setWChar(self, *args):
        value = args[0] if args else ""
        if len(args) > 1 and isinstance(args[1], int):
            value = str(value)[: int(args[1])]
        self._set(value)
        return None

    def clear(self):
        self._set("")
        return None

    def index(self, char, *args):
        text = str(char._t() if isinstance(char, MString) else char)
        return self._t().find(text, *args)

    indexW = index

    def rindex(self, char, *args):
        text = str(char._t() if isinstance(char, MString) else char)
        return self._t().rfind(text, *args)

    rindexW = rindex

    def substring(self, start, end):
        return MString(self._t()[int(start) : int(end)])

    substringW = substring

    def toUpperCase(self):
        self._set(self._t().upper())
        return self

    def toLowerCase(self):
        self._set(self._t().lower())
        return self

    def _number(self):
        text = self._t().strip()
        if not text:
            return None
        try:
            if text.lower().lstrip("+-").startswith("0x"):
                return int(text, 16)
            return int(text)
        except ValueError:
            try:
                return float(text)
            except ValueError:
                return None

    def isShort(self):
        v = self._number()
        return isinstance(v, int) and -32768 <= v <= 32767

    def asShort(self):
        v = self._number()
        return int(v) if isinstance(v, (int, float)) else 0

    def isInt(self):
        v = self._number()
        return isinstance(v, int) and -2147483648 <= v <= 2147483647

    def asInt(self):
        v = self._number()
        return int(v) if isinstance(v, (int, float)) else 0

    def isUnsigned(self):
        v = self._number()
        return isinstance(v, int) and 0 <= v <= 4294967295

    def asUnsigned(self):
        v = self._number()
        return int(v) if isinstance(v, (int, float)) and v >= 0 else 0

    def isFloat(self):
        return self._number() is not None

    def asFloat(self):
        v = self._number()
        return float(v) if v is not None else 0.0

    def isDouble(self):
        return self._number() is not None

    def asDouble(self):
        v = self._number()
        return float(v) if v is not None else 0.0

    def expandEnvironmentVariablesAndTilde(self, status=None):
        _put(status, 0)
        return MString(_os.path.expanduser(_os.path.expandvars(self._t())))

    def expandFilePath(self, status=None):
        _put(status, 0)
        return MString(_os.path.abspath(_os.path.expanduser(_os.path.expandvars(self._t()))))

    def substitute(self, src, target):
        self._set(self._t().replace(str(src), str(target)))
        return None

    def substituteFirst(self, src, target):
        self._set(self._t().replace(str(src), str(target), 1))
        return None


class MUniqueString:
    """A string shared by every equal instance.

    Equal text gives equal values and intern() hands back the same object, so a consumer can keep one per name. The
    hash is a stable 64-bit FNV-1a of the text rather than Python's per-process string hash, and ordering compares the
    text.
    """

    __module__ = "aztek.OpenAztek"
    _interned = {}

    def __init__(self, other=None):
        if isinstance(other, MUniqueString):
            self._s = other._s
        elif other is None:
            self._s = ""
        else:
            self._s = str(other)

    @staticmethod
    def className():
        return "MUniqueString"

    @staticmethod
    def intern(s):
        text = str(s)
        got = MUniqueString._interned.get(text)
        if got is None:
            got = MUniqueString(text)
            MUniqueString._interned[text] = got
        return got

    def string(self):
        return MString(self._s)

    def hash(self):
        h = 0xCBF29CE484222325
        for b in self._s.encode("utf-8"):
            h ^= b
            h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
        return h

    @staticmethod
    def _text(other):
        if isinstance(other, MUniqueString):
            return other._s
        return str(other)

    def __eq__(self, other):
        if not isinstance(other, (MUniqueString, MString, str)):
            return NotImplemented
        return self._s == self._text(other)

    def __ne__(self, other):
        r = self.__eq__(other)
        return r if r is NotImplemented else not r

    def __gt__(self, other):
        return self._s > self._text(other)

    def __ge__(self, other):
        return self._s >= self._text(other)

    def __lt__(self, other):
        return self._s < self._text(other)

    def __le__(self, other):
        return self._s <= self._text(other)

    def __hash__(self):
        return self.hash()

    def __str__(self):
        return self._s

    def __repr__(self):
        return "MUniqueString(%r)" % (self._s,)


class MMutexLock:
    """A lock two threads share. The host's Python calls run under one interpreter, so it is a Python lock; it is the
    same lock the module exposes, not the scene's own."
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        self._lock = _threading.Lock()

    def lock(self):
        self._lock.acquire()
        return None

    def unlock(self):
        self._lock.release()
        return None

    def tryLock(self):
        return bool(self._lock.acquire(False))

    @staticmethod
    def className():
        return "MMutexLock"


class _Ptr:
    """What an MScriptUtil hands out as int*, double* and the rest: a view on its values."""

    __slots__ = ("v", "cast")

    def __init__(self, v, cast):
        self.v = v
        self.cast = cast


def _put(ptr, *values):
    """Writes into a pointer argument; anything else (None, a plain number) is left alone."""
    if isinstance(ptr, _Ptr):
        while len(ptr.v) < len(values):
            ptr.v.append(0)
        for i, x in enumerate(values):
            ptr.v[i] = ptr.cast(x)


def _get(ptr, i=0):
    if isinstance(ptr, _Ptr):
        return ptr.v[i] if i < len(ptr.v) else 0
    return ptr


def _st(status, code=MStatus.kSuccess):
    """Tells the MStatus a caller passed how a call ended; a pointer or a plain value is left alone."""
    if isinstance(status, MStatus):
        status._code = int(code)
    elif isinstance(status, _Ptr):
        _put(status, int(code))
    return int(code)


def _bool(v):
    return bool(v)


class MScriptUtil:
    """Numbers passed by pointer, as 1.0 asks for them."""

    def __init__(self, *args):
        self._v = [0] * 16
        if len(args) == 1 and isinstance(args[0], (list, tuple)):
            self.createFromList(args[0], len(args[0]))
        elif args:
            self._v = list(args) + [0] * 16

    def createFromInt(self, *values):
        self._v = [int(x) for x in values] + [0] * 16

    def createFromDouble(self, *values):
        self._v = [float(x) for x in values] + [0.0] * 16

    def createFromList(self, values, count):
        self._v = list(values)[: int(count)] + [0] * 16

    def _ptr(self, cast):
        return _Ptr(self._v, cast)

    def asIntPtr(self):
        return self._ptr(int)

    def asUintPtr(self):
        return self._ptr(int)

    def asShortPtr(self):
        return self._ptr(int)

    def asUshortPtr(self):
        return self._ptr(int)

    def asCharPtr(self):
        return self._ptr(int)

    def asUcharPtr(self):
        return self._ptr(int)

    def asBoolPtr(self):
        return self._ptr(_bool)

    def asFloatPtr(self):
        return self._ptr(float)

    def asDoublePtr(self):
        return self._ptr(float)

    asInt2Ptr = asInt3Ptr = asInt4Ptr = asIntPtr
    asUint2Ptr = asUint3Ptr = asUint4Ptr = asUintPtr
    asShort2Ptr = asShort3Ptr = asShort4Ptr = asShortPtr
    asFloat2Ptr = asFloat3Ptr = asFloat4Ptr = asFloatPtr
    asDouble2Ptr = asDouble3Ptr = asDouble4Ptr = asDoublePtr

    def asInt(self):
        return int(self._v[0])

    def asUint(self):
        return int(self._v[0])

    def asShort(self):
        return int(self._v[0])

    def asBool(self):
        return bool(self._v[0])

    def asFloat(self):
        return float(self._v[0])

    def asDouble(self):
        return float(self._v[0])

    @staticmethod
    def getInt(ptr):
        return int(_get(ptr))

    getUint = getShort = getUshort = getChar = getUchar = getInt

    @staticmethod
    def getFloat(ptr):
        return float(_get(ptr))

    getDouble = getFloat

    @staticmethod
    def getBool(ptr):
        return bool(_get(ptr))

    @staticmethod
    def setInt(ptr, v):
        _put(ptr, v)

    setUint = setShort = setUshort = setChar = setUchar = setBool = setFloat = setDouble = setInt

    @staticmethod
    def getIntArrayItem(ptr, i):
        return int(_get(ptr, i))

    getUintArrayItem = getShortArrayItem = getUshortArrayItem = getCharArrayItem = getUcharArrayItem = getIntArrayItem

    @staticmethod
    def getFloatArrayItem(ptr, i):
        return float(_get(ptr, i))

    getDoubleArrayItem = getFloatArrayItem

    @staticmethod
    def getBoolArrayItem(ptr, i):
        return bool(_get(ptr, i))

    @staticmethod
    def setIntArray(ptr, i, v):
        if isinstance(ptr, _Ptr):
            while len(ptr.v) <= i:
                ptr.v.append(0)
            ptr.v[i] = ptr.cast(v)

    setUintArray = setShortArray = setUshortArray = setCharArray = setUcharArray = setBoolArray = setIntArray
    setFloatArray = setDoubleArray = setIntArray

    @staticmethod
    def _rc(ptr, r, c, n):
        return _get(ptr, r * n + c)

    @staticmethod
    def getInt2ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 2 + c))

    @staticmethod
    def getInt3ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 3 + c))

    @staticmethod
    def getInt4ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 4 + c))

    @staticmethod
    def getShort2ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 2 + c))

    @staticmethod
    def getShort3ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 3 + c))

    @staticmethod
    def getShort4ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 4 + c))

    @staticmethod
    def getUint2ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 2 + c))

    @staticmethod
    def getUint3ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 3 + c))

    @staticmethod
    def getUint4ArrayItem(ptr, r, c):
        return int(_get(ptr, r * 4 + c))

    @staticmethod
    def getFloat2ArrayItem(ptr, r, c):
        return float(_get(ptr, r * 2 + c))

    @staticmethod
    def getFloat3ArrayItem(ptr, r, c):
        return float(_get(ptr, r * 3 + c))

    @staticmethod
    def getFloat4ArrayItem(ptr, r, c):
        return float(_get(ptr, r * 4 + c))

    getDouble2ArrayItem = getFloat2ArrayItem
    getDouble3ArrayItem = getFloat3ArrayItem
    getDouble4ArrayItem = getFloat4ArrayItem

    @staticmethod
    def _set_rc(ptr, r, c, n, v):
        MScriptUtil.setIntArray(ptr, r * n + c, v)

    @staticmethod
    def setInt2ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 2 + c, v)

    @staticmethod
    def setInt3ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 3 + c, v)

    @staticmethod
    def setInt4ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 4 + c, v)

    @staticmethod
    def setShort2ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 2 + c, v)

    @staticmethod
    def setShort3ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 3 + c, v)

    @staticmethod
    def setShort4ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 4 + c, v)

    @staticmethod
    def setUint2ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 2 + c, v)

    @staticmethod
    def setUint3ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 3 + c, v)

    @staticmethod
    def setUint4ArrayItem(ptr, r, c, v):
        MScriptUtil.setIntArray(ptr, r * 4 + c, v)

    setFloat2ArrayItem = setDouble2ArrayItem = setInt2ArrayItem
    setFloat3ArrayItem = setDouble3ArrayItem = setInt3ArrayItem
    setFloat4ArrayItem = setDouble4ArrayItem = setInt4ArrayItem

    @staticmethod
    def createMatrixFromList(values, matrix):
        _copy(matrix, _om2.MMatrix([float(x) for x in values][:16]))

    @staticmethod
    def createFloatMatrixFromList(values, matrix):
        _copy(matrix, _om2.MFloatMatrix([float(x) for x in values][:16]))

    @staticmethod
    def createIntArrayFromList(values, array):
        array[:] = [int(x) for x in values]

    @staticmethod
    def createFloatArrayFromList(values, array):
        array[:] = [float(x) for x in values]

    @staticmethod
    def createDoubleArrayFromList(values, array):
        array[:] = [float(x) for x in values]


class MAutoCLEvent:
    """An OpenCL event handle with the reference's ownership calls.

    Aztek has no OpenCL device, so the handle is a plain Python integer that this object owns; nothing is retained or
    released. The reference's pointer accessors answer MScriptUtil pointers holding the handle, not a live reference to
    the stored value.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, value=None, dummy=None):
        self._event = 0
        if isinstance(value, MAutoCLEvent):
            self._event = value._event
        elif value is not None:
            self.attach(value)

    @staticmethod
    def className():
        return "MAutoCLEvent"

    @staticmethod
    def _handle(value):
        if isinstance(value, MAutoCLEvent):
            return value._event
        if value is None:
            return 0
        return int(value)

    def attach(self, value):
        self._event = self._handle(value)
        return None

    def detach(self):
        old = self._event
        self._event = 0
        return old

    def reset(self):
        self._event = 0
        return None

    def get(self):
        return self._event

    def isNull(self):
        return self._event == 0

    def getReadOnlyRef(self):
        return MScriptUtil(self._event).asIntPtr()

    def getReferenceForAssignment(self):
        return MScriptUtil(self._event).asIntPtr()

    def __eq__(self, other):
        if isinstance(other, MAutoCLEvent):
            return self._event == other._event
        if other is None or isinstance(other, int):
            return self._event == self._handle(other)
        return NotImplemented

    def __ne__(self, other):
        r = self.__eq__(other)
        return r if r is NotImplemented else not r

    def __lt__(self, other):
        return self._event < self._handle(other)

    def __bool__(self):
        return not self.isNull()

    def __hash__(self):
        return hash(self._event)

    def swap(self, other):
        self._event, other._event = other._event, self._event
class MAutoCLMem:
    """A counted OpenCL memory handle. The host has no OpenCL device, so the handle a script brings is kept and the
    documented empty and null answers are read from it; attach, detach and reset never allocate or free device memory."""

    def __init__(self, value=None, noRef=None):
        self._mem = value._mem if isinstance(value, MAutoCLMem) else value

    def attach(self, value):
        self._mem = value._mem if isinstance(value, MAutoCLMem) else value
        return None

    def detach(self):
        held = self._mem
        self._mem = None
        return held

    def reset(self):
        self._mem = None
        return None

    def get(self):
        return self._mem

    def isNull(self):
        return self._mem is None

    def getReadOnlyRef(self):
        return self._mem

    def getReferenceForAssignment(self):
        return self._mem

    def __bool__(self):
        return self._mem is not None

    def _order(self):
        return (0, 0) if self._mem is None else (1, id(self._mem))

    def __eq__(self, other):
        return self._mem == (other._mem if isinstance(other, MAutoCLMem) else other)

    def __lt__(self, other):
        return self._order() < (other._order() if isinstance(other, MAutoCLMem) else (0, 0))

    def swap(self, other):
        self._mem, other._mem = other._mem, self._mem
        return None


class MStreamUtils:
    """The stream helpers: text by default, native packed numbers when the binary flag is set."""

    @staticmethod
    def stdErrorStream():
        return _sys.stderr

    @staticmethod
    def stdOutStream():
        return _sys.stdout

    @staticmethod
    def _write(out, data):
        try:
            out.write(data)
            return MStatus()
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def _char_bytes(value):
        if isinstance(value, int):
            return bytes([value & 0xFF])
        if isinstance(value, (bytes, bytearray)):
            return bytes(value)[:1]
        return str(value)[:1].encode("latin-1", "replace")

    @staticmethod
    def _char_text(value):
        if isinstance(value, int):
            return chr(value & 0xFF)
        if isinstance(value, (bytes, bytearray)):
            return bytes(value)[:1].decode("latin-1")
        return str(value)[:1]

    @staticmethod
    def writeChar(out, value, binary=False):
        return MStreamUtils._write(out, MStreamUtils._char_bytes(value) if binary else MStreamUtils._char_text(value))

    @staticmethod
    def writeCharBuffer(out, value, binary=False):
        data = value if isinstance(value, (bytes, bytearray)) else str(value)
        if binary and not isinstance(data, (bytes, bytearray)):
            data = data.encode()
        if not binary and isinstance(data, (bytes, bytearray)):
            data = bytes(data).decode("latin-1", "replace")
        return MStreamUtils._write(out, data)

    @staticmethod
    def writeInt(out, value, binary=False):
        if binary:
            return MStreamUtils._write(out, _struct.pack("@i", int(value)))
        return MStreamUtils._write(out, str(int(value)))

    @staticmethod
    def writeFloat(out, value, binary=False):
        if binary:
            return MStreamUtils._write(out, _struct.pack("@f", float(value)))
        return MStreamUtils._write(out, format(float(value), "g"))

    @staticmethod
    def writeDouble(out, value, binary=False):
        if binary:
            return MStreamUtils._write(out, _struct.pack("@d", float(value)))
        return MStreamUtils._write(out, format(float(value), "g"))

    @staticmethod
    def _read(inp, count):
        try:
            return inp.read(count)
        except Exception:
            return None

    @staticmethod
    def _out(out, value):
        if out is None:
            return
        try:
            if isinstance(out, _Ptr):
                if isinstance(value, str) and len(value) == 1:
                    _put(out, ord(value))
                elif isinstance(value, (bytes, bytearray)):
                    _put(out, *list(bytes(value)))
                elif isinstance(value, (list, tuple)):
                    _put(out, *value)
                else:
                    _put(out, value)
            elif isinstance(out, bytearray):
                out[:] = value if isinstance(value, (bytes, bytearray)) else str(value).encode("latin-1", "replace")
            elif isinstance(out, list):
                if isinstance(value, (list, tuple, bytes, bytearray)):
                    out[:] = list(value)
                else:
                    out[:] = [value]
        except Exception:
            pass

    @staticmethod
    def _read_token(inp):
        chars = []
        while True:
            ch = inp.read(1)
            if not ch:
                break
            if isinstance(ch, (bytes, bytearray)):
                ch = bytes(ch).decode("latin-1")
            if not chars and ch.isspace():
                continue
            if ch.isspace():
                break
            chars.append(ch)
        return "".join(chars)

    @staticmethod
    def _read_number(inp, width, binary, pack, cast):
        if binary:
            raw = MStreamUtils._read(inp, width)
            if raw is None or len(raw) < width:
                return None
            return cast(_struct.unpack(pack, raw)[0])
        token = MStreamUtils._read_token(inp)
        if not token:
            return None
        try:
            return cast(token)
        except Exception:
            return None

    @staticmethod
    def readChar(inp, value=None, binary=False):
        raw = MStreamUtils._read(inp, 1)
        if not raw:
            return MStatus(MStatus.kFailure) if value is not None else None
        if binary or isinstance(raw, (bytes, bytearray)):
            got = raw[0] if isinstance(raw, (bytes, bytearray)) else int(raw)
        else:
            got = raw
        if value is None:
            return got
        MStreamUtils._out(value, got)
        return MStatus()

    @staticmethod
    def readCharBuffer(inp, value=None, length=0, binary=False):
        raw = MStreamUtils._read(inp, int(length))
        if raw is None:
            raw = b"" if binary else ""
        if value is None:
            return raw
        MStreamUtils._out(value, raw)
        return MStatus()

    @staticmethod
    def readInt(inp, value=None, binary=False):
        got = MStreamUtils._read_number(inp, 4, binary, "@i", int)
        if value is None:
            return got
        if got is None:
            return MStatus(MStatus.kFailure)
        MStreamUtils._out(value, got)
        return MStatus()

    @staticmethod
    def readFloat(inp, value=None, binary=False):
        got = MStreamUtils._read_number(inp, 4, binary, "@f", float)
        if value is None:
            return got
        if got is None:
            return MStatus(MStatus.kFailure)
        MStreamUtils._out(value, got)
        return MStatus()

    @staticmethod
    def readDouble(inp, value=None, binary=False):
        got = MStreamUtils._read_number(inp, 8, binary, "@d", float)
        if value is None:
            return got
        if got is None:
            return MStatus(MStatus.kFailure)
        MStreamUtils._out(value, got)
        return MStatus()


class MOpenCLInfo:
    """The OpenCL entry points. The host creates no OpenCL context, so the context, queue, device and kernel calls
    answer their empty forms; the message and error helpers work on their arguments."""

    @staticmethod
    def getOpenCLContext():
        return None

    @staticmethod
    def getMayaDefaultOpenCLCommandQueue():
        return None

    @staticmethod
    def createOpenCLCommandQueue():
        return None

    @staticmethod
    def getOpenCLDeviceId():
        return None

    @staticmethod
    def getOpenCLKernel(sourceFilePath, kernelName):
        return None

    @staticmethod
    def getOpenCLKernelFromString(programSource, programName, kernelName):
        return None

    @staticmethod
    def releaseOpenCLKernel(kernel):
        return False

    @staticmethod
    def checkCLErrorStatus(err):
        if int(err) != 0:
            raise RuntimeError("(kFailure): OpenCL error %d" % int(err))
        return None

    @staticmethod
    def appendMessage(messages, format, *args):
        text = str(format)
        if args:
            try:
                text = text % args
            except Exception:
                text = " ".join([text] + [str(value) for value in args])
        if messages is not None:
            messages.append(text)
        return None

    @staticmethod
    def supportsDoublePrecision():
        return False


class MOpenCLBuffer:
    """A device buffer. The host has no OpenCL context, so construction records the flags and size it was given,
    uploads and resizes answer CL_DEVICE_NOT_FOUND, and the buffer and event calls answer their null forms."""

    def __init__(self, gpuContext=None, flags=0, size=0, hostPtr=None, err=None):
        if isinstance(gpuContext, MOpenCLBuffer):
            other = gpuContext
            self._context = other._context
            self._flags = other._flags
            self._size = other._size
            self._host = other._host
            return
        self._context = gpuContext
        self._flags = int(flags or 0)
        self._size = int(size or 0)
        self._host = hostPtr
        if err is not None:
            _put(err, -1)

    def reset(self):
        self._context = None
        self._flags = 0
        self._size = 0
        self._host = None
        return None

    def uploadDataToGPU(self, gpuQueue=None, blockingWrite=0, offset=0, size=0, hostPtr=None, numEvents=0, events=None):
        return -1

    def ensureBufferSize(self, size):
        return -1

    def buffer(self):
        return MAutoCLMem()

    def bufferReadyEvent(self):
        return None


def _fill_rotation(out, rot):
    """An MEulerRotation or MQuaternion out argument, or a double[3]/[4] pointer, takes `rot` in its own kind."""
    if isinstance(out, _om2.MQuaternion):
        _copy(out, rot if isinstance(rot, _om2.MQuaternion) else rot.asQuaternion())
    elif isinstance(out, _om2.MEulerRotation):
        _copy(out, rot if isinstance(rot, _om2.MEulerRotation) else rot.asEulerRotation())
    elif isinstance(out, _Ptr):
        e = rot if isinstance(rot, _om2.MEulerRotation) else rot.asEulerRotation()
        _put(out, e.x, e.y, e.z)


# ---------------------------------------------------------------------------------------------------------------------
# Values


MSpace = _om2.MSpace
MFn = _om2.MFn


def _array_status(f):
    """A 1.0 array call that reports through MStatus: it changes the array and returns nothing."""

    def call(self, *a, **k):
        f(self, *a, **k)

    return call


def _array_begin(self):
    return iter(self)


def _array_end(self):
    return iter(())


def _array_body():
    def length(self):
        return len(self)

    def set(self, v, i):
        self[i] = v

    def get(self, ptr):
        _put(ptr, *self)

    return {"length": length, "set": set, "get": get, "clear": lambda self: list.clear(self)}


class _ArrayCursor:
    """The walk an array's begin/end pair hands out: a Python iterator over the array's own values."""

    __slots__ = ("_walk",)

    def __init__(self, array, done=False):
        self._walk = iter(()) if done else iter(array)

    def __iter__(self):
        return self

    def __next__(self):
        return next(self._walk)


def _array_iter_body():
    def begin(self):
        return _ArrayCursor(self)

    def end(self):
        return _ArrayCursor(self, True)

    return {"begin": begin, "cbegin": begin, "end": end, "cend": end}


MIntArray = _v1(_om2.MIntArray, _array_body())


def _i64_set_length(self, length):
    _om2.MInt64Array.setLength(self, length)
    return None


def _i64_copy(self, source):
    _om2.MInt64Array.copy(self, source)
    return None


MInt64Array = _v1(_om2.MInt64Array, dict(_array_body(), setLength=_i64_set_length, copy=_i64_copy))
MUint64Array = _v1(
    _om2.MUint64Array,
    dict(
        _array_body(),
        setLength=_array_status(_om2.MUint64Array.setLength),
        remove=_array_status(_om2.MUint64Array.remove),
        insert=_array_status(_om2.MUint64Array.insert),
        append=_array_status(_om2.MUint64Array.append),
        copy=_array_status(_om2.MUint64Array.copy),
    ),
)
MFloatArray = _v1(_om2.MFloatArray, dict(_array_body(), **_array_iter_body()))
MDoubleArray = _v1(_om2.MDoubleArray, _array_body())


def _sa_index_of(self, element):
    """1.0 indexOf: -1 where the list's index would raise ValueError."""
    try:
        return list.index(self, element)
    except ValueError:
        return -1


MStringArray = _v1(
    _om2.MStringArray,
    dict(_array_body(), indexOf=_sa_index_of, begin=_array_begin, cbegin=_array_begin, end=_array_end, cend=_array_end),
)
MUintArray = _v1(_om2.MIntArray, dict(_array_body(), begin=_array_begin, cbegin=_array_begin, end=_array_end, cend=_array_end), "MUintArray")
_V1[_om2.MIntArray] = MIntArray
MVector = _v1(_om2.MVector, {"get": lambda self, ptr: _put(ptr, self.x, self.y, self.z)})
MFloatVector = _v1(_om2.MFloatVector, {"get": lambda self, ptr: _put(ptr, self.x, self.y, self.z)})
MPoint = _v1(_om2.MPoint, {"get": lambda self, ptr: _put(ptr, self.x, self.y, self.z, self.w)})
MFloatPoint = _v1(_om2.MFloatPoint, {"get": lambda self, ptr: _put(ptr, self.x, self.y, self.z, self.w)})
MColor = _v1(_om2.MColor, {"get": lambda self, ptr: _put(ptr, self.r, self.g, self.b, self.a)})


def _matrix_get(self, ptr):
    _put(ptr, *[self.getElement(r, c) for r in range(4) for c in range(4)])


class _Row:
    """m[r][c] and MScriptUtil.getDoubleArrayItem(m[r], c), as 1.0 indexes a matrix by row."""

    def __init__(self, m, r):
        self.m, self.r = m, r

    def __getitem__(self, c):
        return self.m.getElement(self.r, c)

    def __setitem__(self, c, v):
        self.m.setElement(self.r, c, v)


def _matrix_body():
    def call(self, r, c):
        return self.getElement(r, c)

    def getitem(self, i):
        return _Row(self, i)

    return {"__call__": call, "__getitem__": getitem, "get": _matrix_get}


MMatrix = _v1(_om2.MMatrix, _matrix_body())
MFloatMatrix = _v1(_om2.MFloatMatrix, _matrix_body())
_row_get = MScriptUtil.getDoubleArrayItem


def _array_item(ptr, i):
    if isinstance(ptr, _Row):
        return ptr[i]
    return _row_get(ptr, i)


MScriptUtil.getDoubleArrayItem = staticmethod(_array_item)
MScriptUtil.getFloatArrayItem = staticmethod(_array_item)

MPointArray = _v1(_om2.MPointArray, dict(_array_body(), _item=staticmethod(lambda x: MPoint(x)), _blank=staticmethod(MPoint)))
MFloatPointArray = _v1(_om2.MFloatPointArray, dict(_array_body(), _item=staticmethod(lambda x: MFloatPoint(x)), _blank=staticmethod(MFloatPoint)))
MVectorArray = _v1(_om2.MVectorArray, dict(_array_body(), _item=staticmethod(lambda x: MVector(x)), _blank=staticmethod(MVector)))
MFloatVectorArray = _v1(
    _om2.MFloatVectorArray,
    dict(_array_body(), begin=_array_begin, cbegin=_array_begin, end=_array_end, cend=_array_end, _item=staticmethod(lambda x: MFloatVector(x)), _blank=staticmethod(MFloatVector)),
)
MMatrixArray = _v1(
    _om2.MMatrixArray,
    dict(_array_body(), begin=_array_begin, cbegin=_array_begin, end=_array_end, cend=_array_end, _item=staticmethod(lambda x: MMatrix(x)), _blank=staticmethod(MMatrix)),
)
MColorArray = _v1(_om2.MColorArray, dict(_array_body(), _item=staticmethod(lambda x: MColor(x)), _blank=staticmethod(MColor)))
MAngle = _v1(_om2.MAngle)
MURI = _v1(_om2.MURI)
MFnGeometryData = _v1(_om2.MFnGeometryData)
MFnStandardSurfaceShader = _v1(_om2.MFnStandardSurfaceShader)
MFnAssembly = _v1(_om2.MFnAssembly)
def _dist_unit(self):
    return self._unit


def _dist_value(self):
    return self._value


def _dist_set_unit(self, unit):
    if int(unit) not in _om2.MDistance._to_cm:
        _om2._fail(message="Invalid linear unit")
    self._unit = int(unit)
    return None


def _dist_set_value(self, value):
    self._value = float(value)
    return None


MDistance = _v1(
    _om2.MDistance,
    {
        "unit": _dist_unit,
        "value": _dist_value,
        "setUnit": _dist_set_unit,
        "setValue": _dist_set_value,
        "as": lambda self, unit: self.asUnits(unit),
        "className": staticmethod(lambda: "MDistance"),
    },
)
MFnSubdNames = _v1(_om2.MFnSubdNames)
MNamespace = _v1(_om2.MNamespace)
MTime = _v1(_om2.MTime)
# 1.0 spells these value() and unit(), 2.0 spells them value and unit. Keep the property so both spellings read the
# same field, and so assigning to it still sets it.
MTime.value = property(_om2.MTime.value.fget, _om2.MTime.value.fset)
MTime.unit = property(_om2.MTime.unit.fget, _om2.MTime.unit.fset)
MTimeArray = _v1(_om2.MTimeArray, dict(_array_body(), _item=staticmethod(lambda x: MTime(x)), _blank=staticmethod(MTime), **_array_iter_body()))
def _bb_corner(which):
    def call(self):
        p = getattr(self, which)
        return MPoint(p) if p is not None else MPoint()

    return call


def _bb_center(self):
    a, b = _bb_corner("_min")(self), _bb_corner("_max")(self)
    return MPoint((a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2)


MBoundingBox = _v1(
    _om2.MBoundingBox,
    {
        "min": _bb_corner("_min"),
        "max": _bb_corner("_max"),
        "center": _bb_center,
        "width": lambda self: _bb_corner("_max")(self).x - _bb_corner("_min")(self).x,
        "height": lambda self: _bb_corner("_max")(self).y - _bb_corner("_min")(self).y,
        "depth": lambda self: _bb_corner("_max")(self).z - _bb_corner("_min")(self).z,
        "__repr__": lambda self: "aztek.OpenAztek.MBoundingBox(%s, %s)" % (self.min(), self.max()),
    },
)
MPlane = _v1(_om2.MPlane)
MTypeId = _v1(_om2.MTypeId)
MEulerRotation = _v1(_om2.MEulerRotation)


def _q_get_axis_angle(self, axis, theta=None):
    """1.0 getAxisAngle fills the axis and the angle pointer, and reports success."""
    v, angle = _om2.MQuaternion.asAxisAngle(self)
    _copy(axis, v)
    if theta is not None:
        _put(theta, angle)
    return True


def _q_set_axis_angle(self, axis, theta):
    """1.0 setAxisAngle turns the quaternion to the rotation about axis."""
    _copy(self, _om2.MQuaternion(theta, axis))


MQuaternion = _v1(
    _om2.MQuaternion,
    {
        "get": lambda self, ptr: _put(ptr, self.x, self.y, self.z, self.w),
        "getAxisAngle": _q_get_axis_angle,
        "setAxisAngle": _q_set_axis_angle,
    },
)


def _tm_get_rotation(self, out, order=None, space=None):
    _fill_rotation(out, _om2.MTransformationMatrix.rotation(self, False))
    if isinstance(order, _Ptr):
        _put(order, self.rotationOrder())


def _tm_set_rotation(self, rot, order=None, space=None):
    if isinstance(rot, _Ptr):
        rot = _om2.MEulerRotation(rot.v[0], rot.v[1], rot.v[2], int(order) if order is not None else 0)
    _om2.MTransformationMatrix.setRotation(self, rot)


def _tm_get_scale(self, ptr, space=MSpace.kTransform):
    _put(ptr, *_om2.MTransformationMatrix.scale(self, space))


def _tm_set_scale(self, ptr, space=MSpace.kTransform):
    v = ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr)
    _om2.MTransformationMatrix.setScale(self, v, space)


MTransformationMatrix = _v1(
    _om2.MTransformationMatrix,
    {
        "getTranslation": lambda self, space=MSpace.kTransform: _to1(_om2.MTransformationMatrix.translation(self, space)),
        "rotation": lambda self: _to1(_om2.MTransformationMatrix.rotation(self, True)),
        "eulerRotation": lambda self: _to1(_om2.MTransformationMatrix.rotation(self, False)),
        "getRotation": _tm_get_rotation,
        "setRotation": _tm_set_rotation,
        "rotateTo": lambda self, rot, space=None: _om2.MTransformationMatrix.setRotation(self, rot),
        "getRotationQuaternion": lambda self, x, y, z, w, space=None: (
            lambda q: (_put(x, q.x), _put(y, q.y), _put(z, q.z), _put(w, q.w))
        )(_om2.MTransformationMatrix.rotation(self, True)),
        "setRotationQuaternion": lambda self, x, y, z, w, space=None: _om2.MTransformationMatrix.setRotation(
            self, _om2.MQuaternion(x, y, z, w)
        ),
        "getScale": _tm_get_scale,
        "setScale": _tm_set_scale,
        "addScale": lambda self, ptr, space=MSpace.kTransform: _om2.MTransformationMatrix.scaleBy(self, ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr), space),
        "getShear": lambda self, ptr, space=MSpace.kTransform: _put(ptr, *_om2.MTransformationMatrix.shear(self, space)),
        "setShear": lambda self, ptr, space=MSpace.kTransform: _om2.MTransformationMatrix.setShear(self, ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr), space),
        "addShear": lambda self, ptr, space=MSpace.kTransform: _om2.MTransformationMatrix.addShear(self, ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr), space),
        "addRotation": lambda self, ptr, order, space=MSpace.kTransform: _om2.MTransformationMatrix.addRotation(self, ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr), order, space),
        "addRotationQuaternion": lambda self, x, y, z, w, space=MSpace.kTransform: _om2.MTransformationMatrix.addRotationQuaternion(self, x, y, z, w, space),
        "setToRotationAxis": lambda self, axis, rotation: _om2.MTransformationMatrix.setToRotationAxis(self, axis, rotation),
        "addTranslation": lambda self, v, space=MSpace.kTransform: _om2.MTransformationMatrix.translateBy(self, v, space),
    },
)

# ---------------------------------------------------------------------------------------------------------------------
# Objects, paths and plugs

MObject = _v1(_om2.MObject, {"__repr__": lambda self: "<aztek.OpenAztek.MObject %s>" % (_om2.MObject.apiTypeStr.__get__(self),)})
MObject.kNullObj = MObject()
MObjectHandle = _v1(_om2.MObjectHandle)


def _arr_fill(dst, src):
    if dst is not None:
        dst[:] = list(src)
        _to1(dst)


def _dp_get_a_path_to(obj, path=None):
    p = _om2.MDagPath.getAPathTo(obj)
    if path is None:
        return _to1(p)
    _copy(path, p)


def _dp_get_all_paths_to(obj, paths=None):
    ps = _om2.MDagPath.getAllPathsTo(obj)
    if paths is None:
        return _to1(ps)
    _arr_fill(paths, ps)


def _dp_shapes_below(self, ptr=None):
    n = _om2.MDagPath.numberOfShapesDirectlyBelow(self)
    if ptr is None:
        return n
    _put(ptr, n)


def _dp_get_path(self, path=None):
    if path is None:
        return _to1(_om2.MDagPath(self))
    _copy(path, self)


def _dp_paths_below(self, out=None):
    got = _om2.MDagPath.getAllPathsBelow(self)
    if out is None:
        return _to1(got)
    _arr_fill(out, [_to1(x) for x in got])
    return None


def _dp_is_templated(self, status=None):
    _put(status, 0)
    return _om2.MDagPath.isTemplated(self)


def _dp_path_count(self, status=None):
    _put(status, 0)
    return _om2.MDagPath.pathCount(self)


def _dp_match_transform(source, target, relative, out, *args, **kwargs):
    flags = [kwargs.get("preserveOffsetParentMatrix", True), kwargs.get("preservePivot", True), kwargs.get("preservePivotOffset", False)]
    if len(args) >= 3:
        flags = list(args[:3])
    result = _om2.MDagPath.matchTransform(source, target, relative, *flags)
    _copy(out, result)
    return None


MDagPath = _v1(
    _om2.MDagPath,
    {
        "getAPathTo": staticmethod(_dp_get_a_path_to),
        "getAllPathsTo": staticmethod(_dp_get_all_paths_to),
        "numberOfShapesDirectlyBelow": _dp_shapes_below,
        "getPath": _dp_get_path,
        "getAllPathsBelow": _dp_paths_below,
        "isTemplated": _dp_is_templated,
        "pathCount": _dp_path_count,
        "matchTransform": staticmethod(_dp_match_transform),
    },
)
MDagPathArray = _v1(_om2.MDagPathArray, dict(_array_body(), _item=staticmethod(lambda x: MDagPath(x)), _blank=staticmethod(MDagPath), **_array_iter_body()))
MObjectArray = _v1(_om2.MObjectArray, dict(_array_body(), _item=staticmethod(lambda x: MObject(x)), _blank=staticmethod(MObject)))
MTrimBoundaryArray = _v1(_om2.MTrimBoundaryArray)


def _plug_connected_to(self, *args):
    if args and isinstance(args[0], list):
        arr, as_dst, as_src = args[0], args[1], args[2]
        got = _om2.MPlug.connectedTo(self, as_dst, as_src)
        _arr_fill(arr, got)
        return len(got) > 0
    return _to1(_om2.MPlug.connectedTo(self, *args))


def _plug_indices(self, arr=None):
    got = _om2.MPlug.getExistingArrayAttributeIndices(self)
    if arr is None:
        return _to1(got)
    _arr_fill(arr, got)
    return len(got)


def _plug_get_value(self, out):
    """1.0's getValue(int&/double&/...) through an MScriptUtil pointer, or an MObject/MString to fill."""
    if isinstance(out, _Ptr):
        _put(out, out.cast(self.asDouble() if out.cast is float else self.asInt() if out.cast is int else self.asBool()))
    elif isinstance(out, _om2.MObject):
        _copy(out, self.asMObject())
    elif isinstance(out, _om2.MAngle):
        _copy(out, self.asMAngle())
    elif isinstance(out, _om2.MDistance):
        _copy(out, self.asMDistance())
    elif isinstance(out, _om2.MTime):
        _copy(out, self.asMTime())


def _plug_set_value(self, v):
    if isinstance(v, bool):
        self.setBool(v)
    elif isinstance(v, int):
        self.setInt(v)
    elif isinstance(v, float):
        self.setDouble(v)
    elif isinstance(v, str):
        self.setString(v)
    elif isinstance(v, _om2.MObject):
        self.setMObject(v)
    elif isinstance(v, _om2.MAngle):
        self.setMAngle(v)
    elif isinstance(v, _om2.MDistance):
        self.setMDistance(v)
    elif isinstance(v, _om2.MTime):
        self.setMTime(v)


MPlug = _v1(
    _om2.MPlug,
    {
        "connectedTo": _plug_connected_to,
        "getExistingArrayAttributeIndices": _plug_indices,
        "getValue": _plug_get_value,
        "setValue": _plug_set_value,
        "setAttribute": _array_status(_om2.MPlug.setAttribute),
        "getSetAttrCmds": _array_status(_om2.MPlug.getSetAttrCmds),
        "selectAncestorLogicalIndex": _array_status(_om2.MPlug.selectAncestorLogicalIndex),
        "setNumElements": _array_status(_om2.MPlug.setNumElements),
        "setInt64": _array_status(_om2.MPlug.setInt64),
        "setMDataHandle": _array_status(_om2.MPlug.setMDataHandle),
        "setMPxData": _array_status(_om2.MPlug.setMPxData),
        "setCaching": _array_status(_om2.MPlug.setCaching),
        "setChannelBox": _array_status(_om2.MPlug.setChannelBox),
    },
)
MPlugArray = _v1(_om2.MPlugArray, dict(_array_body(), _item=staticmethod(lambda x: MPlug(x)), _blank=staticmethod(MPlug), **_array_iter_body()))


def _sl_get_dag_path(self, i, path=None, comp=None):
    if path is None:
        return _to1(_om2.MSelectionList.getDagPath(self, i))
    _copy(path, _om2.MSelectionList.getDagPath(self, i))
    if comp is not None:
        p, c = _om2.MSelectionList.getComponent(self, i)
        _copy(comp, c)


def _sl_get_depend_node(self, i, obj=None):
    o = _om2.MSelectionList.getDependNode(self, i)
    if obj is None:
        return _to1(o)
    _copy(obj, o)


def _sl_get_plug(self, i, plug=None):
    p = _om2.MSelectionList.getPlug(self, i)
    if plug is None:
        return _to1(p)
    _copy(plug, p)


def _sl_strings(self, *args):
    if args and isinstance(args[-1], list):
        out = args[-1]
        got = _om2.MSelectionList.getSelectionStrings(self, *args[:-1])
        _arr_fill(out, got)
        return None
    return _to1(_om2.MSelectionList.getSelectionStrings(self, *args))


def _sl_add(self, item, *rest):
    # 1.0 add(dagPath, component, merge) or add(name or object, merge).
    if rest and isinstance(rest[0], _om2.MObject) and isinstance(item, _om2.MDagPath):
        if rest[0].isNull():
            return _om2.MSelectionList.add(self, item, *rest[1:])
        return _om2.MSelectionList.add(self, (item, rest[0]), *rest[1:])
    return _om2.MSelectionList.add(self, item, *rest)


MSelectionList = _v1(
    _om2.MSelectionList,
    {
        "getDagPath": _sl_get_dag_path,
        "getDependNode": _sl_get_depend_node,
        "getPlug": _sl_get_plug,
        "getSelectionStrings": _sl_strings,
        "add": _sl_add,
    },
)


def _g_active(sel=None, ordered=False):
    got = _om2.MGlobal.getActiveSelectionList(ordered)
    if sel is None:
        return _to1(got)
    _om2.MSelectionList.clear(sel)
    _om2.MSelectionList.merge(sel, got)


def _g_by_name(name, sel=None):
    got = _om2.MGlobal.getSelectionListByName(name)
    if sel is None:
        return _to1(got)
    _om2.MSelectionList.merge(sel, got)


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
        if isinstance(v, list):
            if all(isinstance(x, str) for x in v):
                return self.kStringArray
            if all(isinstance(x, int) for x in v):
                return self.kIntArray
            return self.kDoubleArray
        return self.kInvalid

    def stringResult(self):
        return MString(self._v if isinstance(self._v, str) else str(self._v))

    def getResult(self, out):
        v = self._v
        if isinstance(out, list):
            out[:] = v if isinstance(v, list) else [v]
        else:
            _put(out, v)


def _g_execute(command, *args):
    """executeCommand(cmd[, result][, display[, undoable]]): a result argument (int or double pointer, array or
    MCommandResult) takes what the command gave back."""
    out = None
    if args and not isinstance(args[0], bool):
        out, args = args[0], args[1:]
    if out is None:
        return _om2.MGlobal.executeCommand(command, *args)
    r = _om2.MGlobal._mel(command)
    if isinstance(out, MCommandResult):
        out._v = r
    elif isinstance(out, list):
        out[:] = r if isinstance(r, list) else ([] if r is None else [r])
    elif isinstance(out, _Ptr):
        _put(out, r[0] if isinstance(r, list) else r)
    return None


def _g_execute_python(command, *args):
    out = None
    if args and not isinstance(args[0], bool):
        out, args = args[0], args[1:]
    r = _om2.MGlobal.executePythonCommandStringResult(command, *args) if out is not None else _om2.MGlobal.executePythonCommand(command, *args)
    if isinstance(out, list):
        out[:] = [r]
    elif isinstance(out, _Ptr):
        _put(out, r)
    return None if out is not None else r


MGlobal = _v1(
    _om2.MGlobal,
    {
        "getActiveSelectionList": staticmethod(_g_active),
        "getSelectionListByName": staticmethod(_g_by_name),
        "executeCommand": staticmethod(_g_execute),
        "executePythonCommand": staticmethod(_g_execute_python),
        "getLiveList": staticmethod(lambda sel: None),
    },
)

MSelectionMask = _v1(_om2.MSelectionMask)
def _rich_symmetry(self, dest=None):
    if dest is None:
        return MSelectionList(self._head)
    dest.copy(self._head)
    return MStatus(MStatus.kSuccess)


def _rich_symmetry_matrix(self, *args):
    # The reference's two forms: (matrix, space*) and (path, space, matrix).
    mat = args[2] if len(args) > 2 else args[0]
    space = args[1] if len(args) > 2 else (args[1] if len(args) > 1 else None)
    _copy(mat, MMatrix([-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]))
    if isinstance(space, _Ptr):
        _put(space, MSpace.kObject)
    return MStatus(MStatus.kSuccess)


def _rich_symmetry_plane(self, path, space, plane):
    plane.setPlane(1.0, 0.0, 0.0, 0.0)
    return MStatus(MStatus.kSuccess)


MRichSelection = _v1(
    _om2.MRichSelection,
    {
        "className": staticmethod(lambda: "MRichSelection"),
        "clear": lambda self: (self._selection.clear(), self._head.clear(), MStatus(MStatus.kSuccess))[2],
        "getSymmetry": _rich_symmetry,
        "getSymmetryMatrix": _rich_symmetry_matrix,
        "getSymmetryPlane": _rich_symmetry_plane,
    },
)

MDGModifier = _v1(_om2.MDGModifier)
MDagModifier = _v1(_om2.MDagModifier)

# ---------------------------------------------------------------------------------------------------------------------
# Function sets


def _status_of(f):
    """A 2.0 setter that returns its function set; 1.0 returns nothing (an MStatus that raises on failure)."""

    def call(self, *a, **k):
        f(self, *a, **k)

    return call


MFnBase = _v1(_om2.MFnBase, {"setObject": _status_of(_om2.MFnBase.setObject)})


def _dn_connections(self, arr=None):
    got = _om2.MFnDependencyNode.getConnections(self)
    if arr is None:
        return _to1(got)
    _arr_fill(arr, got)


def _dn_attribute(self, a):
    return _to1(_om2.MFnDependencyNode.attribute(self, a))


# --- The rest of the dependency node's documented calls ---------------------------------------------------------

_DN_ALIASES = {}
_DN_FLAGS = {}
_DN_TIMERS = {}
_DN_DO_NOT_WRITE = set()
_DN_AFFECTS_ANIM = set()
_DN_ICONS = {}
_DN_UUIDS = {}
_DN_PLUGIN_FLAGS = {}


def _dn_state(self):
    key = self._id()
    state = _DN_ALIASES.get(key)
    if state is None:
        state = _DN_ALIASES[key] = {"by_alias": {}, "by_attr": {}}
    return state


def _dn_attr_text(attr):
    return _om2._attr_name(attr)


def _dn_plug_text(plug):
    try:
        return plug.name()
    except Exception:
        return str(plug)


def _dn_attr_info(self, attr):
    name = _dn_attr_text(attr)
    if not name:
        return None
    try:
        return _om2._api("plug.info", name=self._nm() + "." + name)
    except RuntimeError:
        return None


def _dn_attribute_class(self, attr, status=None):
    info = _dn_attr_info(self, attr)
    if info is None:
        return 4
    if info.get("extension"):
        return 3
    if info.get("user"):
        return 1
    return 2


def _dn_is_new_attribute(self, attr, status=None):
    info = _dn_attr_info(self, attr)
    return bool(info and (info.get("user") or info.get("extension")))


def _dn_reordered_attribute(self, index, status=None):
    return _om2.MFnDependencyNode.attribute(self, index)


def _dn_has_unique_name(self, status=None):
    return True


def _dn_unique_name(self, status=None):
    return self.name()


def _dn_parent_namespace(self, status=None):
    name = self.name()
    return name.rsplit(":", 1)[0] if ":" in name else ""


def _dn_can_be_written(self, status=None):
    return self._id() not in _DN_DO_NOT_WRITE


def _dn_set_do_not_write(self, flag):
    key = self._id()
    if flag:
        _DN_DO_NOT_WRITE.add(key)
    else:
        _DN_DO_NOT_WRITE.discard(key)
    return None


def _dn_affects_animation(self, status=None):
    return self._id() in _DN_AFFECTS_ANIM


def _dn_set_affects_animation(self):
    _DN_AFFECTS_ANIM.add(self._id())
    return None


def _dn_is_tracking_edits(self, status=None):
    return False


def _dn_icon(self, status=None):
    return _DN_ICONS.get(self._id(), "")


def _dn_set_icon(self, filename):
    _DN_ICONS[self._id()] = str(filename)
    return None


def _dn_set_locked(self, locked):
    _om2._cmds.lockNode(self._nm(), lock=bool(locked))
    return None


def _dn_uuid(self, status=None):
    key = self._id()
    text = _DN_UUIDS.get(key)
    if text is None:
        value = MUuid()
        value.generate()
        text = _DN_UUIDS[key] = value.asString()
    return MUuid(text)


def _dn_set_uuid(self, value, status=None):
    if not isinstance(value, MUuid):
        _om2._fail(status="kInvalidParameter", message="An MUuid is needed")
    _DN_UUIDS[self._id()] = value.asString()
    return None


def _dn_get_alias_list(self, array, status=None):
    aliases = sorted(_dn_state(self)["by_alias"])
    _arr_fill(array, aliases)
    return None


def _dn_set_alias(self, alias, name, plug, add=True, status=None):
    state = _dn_state(self)
    attr = _dn_attr_text(plug) or str(name)
    if add:
        state["by_alias"][str(alias)] = attr
        state["by_attr"][attr] = str(alias)
    else:
        state["by_alias"].pop(str(alias), None)
        if state["by_attr"].get(attr) == str(alias):
            state["by_attr"].pop(attr, None)
    return True


def _dn_get_alias_attr(self, force, status=None):
    state = _dn_state(self)
    if not state["by_alias"]:
        return MObject()
    first = sorted(state["by_alias"])[0]
    try:
        return self.attribute(state["by_alias"][first])
    except RuntimeError:
        return MObject()


def _dn_plugs_alias(self, plug, status=None):
    attr = _dn_attr_text(plug)
    return _dn_state(self)["by_attr"].get(attr, "") if attr else ""


def _dn_get_plugs_alias(self, plug, alias_name, status=None):
    text = _dn_plugs_alias(self, plug)
    if isinstance(alias_name, list):
        alias_name[:] = [text]
    return bool(text)


def _dn_set_flag(self, flag, state):
    flags = _DN_FLAGS.setdefault(self._id(), set())
    if state:
        flags.add(int(flag))
    else:
        flags.discard(int(flag))
    return None


def _dn_is_flag_set(self, flag, status=None):
    return int(flag) in _DN_FLAGS.get(self._id(), ())


def _dn_get_affected_by(self, attr, array, status=None):
    _arr_fill(array, [])
    return None


def _dn_external_content(self, table, status=None):
    if isinstance(table, list):
        table[:] = []
    return None


def _dn_add_external_content(self, table, attr, status=None):
    if isinstance(table, list):
        table[:] = []
    return None


def _dn_set_external_content(self, table):
    return None


def _dn_set_external_content_attr(self, attr, table):
    return None


def _dn_metadata(self, status=None):
    return None


def _dn_set_metadata(self, data):
    return None


def _dn_delete_metadata(self):
    return None


def _dn_validate_metadata(self, errors, status=None):
    if isinstance(errors, list):
        errors[:] = [""]
    return None


def _dn_timer_key(self):
    return self._id()


def _dn_timer_on(self):
    _DN_TIMERS[self._id()] = 1
    return None


def _dn_timer_off(self):
    _DN_TIMERS[self._id()] = 0
    return None


def _dn_timer_reset(self):
    _DN_TIMERS[self._id()] = 0
    return None


def _dn_timer_state(self, status=None):
    return _DN_TIMERS.get(self._id(), 2)


def _dn_timer(self, metric, timer_type, status=None):
    return 0.0


def _dn_dg_callbacks(self, timer_type, names, values, status=None):
    _arr_fill(names, [])
    _arr_fill(values, [])
    return None


def _dn_dg_callback_ids(self, timer_type, callback_name, ids, values, status=None):
    _arr_fill(ids, [])
    _arr_fill(values, [])
    return None


def _dn_allocate_flag(plugin_name, status=None):
    name = str(plugin_name)
    used = _DN_PLUGIN_FLAGS.setdefault(name, set())
    flag = 1
    while flag in used:
        flag += 1
    used.add(flag)
    return flag


def _dn_deallocate_flag(plugin_name, flag, status=None):
    used = _DN_PLUGIN_FLAGS.get(str(plugin_name), set())
    if int(flag) not in used:
        _om2._fail(status="kNotFound", message="Cannot find item of required type")
    used.discard(int(flag))
    return None


def _dn_deallocate_all_flags(plugin_name, status=None):
    _DN_PLUGIN_FLAGS.pop(str(plugin_name), None)
    return None


def _dn_enable_dg_timing(enable):
    return None


_DN_CLASSIFICATION = {
    "transform": "drawdb/geometry/transform",
    "mesh": "drawdb/geometry/mesh",
    "nurbsSurface": "drawdb/geometry/nurbsSurface",
    "nurbsCurve": "drawdb/geometry/nurbsCurve",
    "camera": "drawdb/camera",
    "joint": "drawdb/geometry/joint",
    "locator": "drawdb/geometry/locator",
    "lambert": "drawdb/shader/surface/lambert",
    "phong": "drawdb/shader/surface/phong",
    "blinn": "drawdb/shader/surface/blinn",
    "standardSurface": "drawdb/shader/surface/standardSurface",
    "shadingEngine": "drawdb/shader/surface/shadingEngine",
    "file": "drawdb/shader/texture2d/file",
    "multiplyDivide": "utility/general/multiplyDivide",
}


def _dn_classification(node_type_name, status=None):
    return _DN_CLASSIFICATION.get(str(node_type_name), "")


MFnDependencyNode = _v1(
    _om2.MFnDependencyNode,
    {
        "kLocalDynamicAttr": 1,
        "kNormalAttr": 2,
        "kExtensionAttr": 3,
        "kInvalidAttr": 4,
        "kTimerOff": 0,
        "kTimerOn": 1,
        "kTimerUninitialized": 2,
        "kTimerInvalidState": 3,
        "kTimerMetric_callback": 0,
        "kTimerMetric_compute": 1,
        "kTimerMetric_dirty": 2,
        "kTimerMetric_draw": 3,
        "kTimerMetric_fetch": 4,
        "kTimerMetric_callbackViaAPI": 5,
        "kTimerMetric_callbackNotViaAPI": 6,
        "kTimerMetric_computeDuringCallback": 7,
        "kTimerMetric_computeNotDuringCallback": 8,
        "kTimerMetrics": 9,
        "kTimerType_self": 0,
        "kTimerType_inclusive": 1,
        "kTimerType_count": 2,
        "kTimerTypes": 3,
        "getConnections": _dn_connections,
        "attribute": _dn_attribute,
        "setObject": _status_of(_om2.MFnDependencyNode.setObject) if hasattr(_om2.MFnDependencyNode, "setObject") else _status_of(_om2.MFnBase.setObject),
        "attributeClass": _dn_attribute_class,
        "isNewAttribute": _dn_is_new_attribute,
        "reorderedAttribute": _dn_reordered_attribute,
        "hasUniqueName": _dn_has_unique_name,
        "uniqueName": _dn_unique_name,
        "parentNamespace": _dn_parent_namespace,
        "canBeWritten": _dn_can_be_written,
        "setDoNotWrite": _dn_set_do_not_write,
        "affectsAnimation": _dn_affects_animation,
        "setAffectsAnimation": _dn_set_affects_animation,
        "isTrackingEdits": _dn_is_tracking_edits,
        "icon": _dn_icon,
        "setIcon": _dn_set_icon,
        "setLocked": _dn_set_locked,
        "uuid": _dn_uuid,
        "setUuid": _dn_set_uuid,
        "getAliasList": _dn_get_alias_list,
        "setAlias": _dn_set_alias,
        "getAliasAttr": _dn_get_alias_attr,
        "plugsAlias": _dn_plugs_alias,
        "getPlugsAlias": _dn_get_plugs_alias,
        "setFlag": _dn_set_flag,
        "isFlagSet": _dn_is_flag_set,
        "getAffectedByAttributes": _dn_get_affected_by,
        "getExternalContent": _dn_external_content,
        "addExternalContentForFileAttr": _dn_add_external_content,
        "setExternalContent": _dn_set_external_content,
        "setExternalContentForFileAttr": _dn_set_external_content_attr,
        "metadata": _dn_metadata,
        "setMetadata": _dn_set_metadata,
        "deleteMetadata": _dn_delete_metadata,
        "validateMetadata": _dn_validate_metadata,
        "dgTimerOn": _dn_timer_on,
        "dgTimerOff": _dn_timer_off,
        "dgTimerReset": _dn_timer_reset,
        "dgTimerQueryState": _dn_timer_state,
        "dgTimer": _dn_timer,
        "dgCallbacks": _dn_dg_callbacks,
        "dgCallbackIds": _dn_dg_callback_ids,
        "allocateFlag": staticmethod(_dn_allocate_flag),
        "deallocateFlag": staticmethod(_dn_deallocate_flag),
        "deallocateAllFlags": staticmethod(_dn_deallocate_all_flags),
        "enableDGTiming": staticmethod(_dn_enable_dg_timing),
        "classification": staticmethod(_dn_classification),
    },
)


class MFnContainerNode(MFnDependencyNode):
    """A node that groups others. Membership is the container's member list; one container can be current."""

    kParentAnchor = 0
    kChildAnchor = 1
    kGeneric = 2

    _current = None

    def _check(self, obj):
        _om2.MFnDependencyNode._check(self, obj)
        info = _om2._api("node.info", id=obj._id)
        if info.get("type") not in ("container", "dagContainer"):
            _om2._fail()

    def _texts(self, attr):
        """The stored strings of one string-array attribute, by index."""
        name = self.name()
        try:
            indexes = _om2._cmds.getAttr(name + "." + attr, multiIndices=True) or []
        except Exception:
            return []
        out = []
        for i in sorted(indexes):
            try:
                out.append(str(_om2._cmds.getAttr("%s.%s[%d]" % (name, attr, i))))
            except Exception:
                pass
        return out

    def _member_ids(self):
        out = []
        for text in self._texts("member"):
            short = text.split("|")[-1]
            if not short:
                continue
            try:
                out.append(_om2._node_id_named(short))
            except RuntimeError:
                pass
        return out

    def _published(self):
        """(stored text, resolved node id or 0) for each published member."""
        out = []
        for text in self._texts("publishedNode"):
            short = text.split("|")[-1]
            nid = 0
            if short:
                try:
                    nid = _om2._node_id_named(short)
                except RuntimeError:
                    pass
            out.append((text, nid))
        return out

    def _objects(self):
        return [_to1(_om2._node_object(i)) for i in self._member_ids()]

    def getMembers(self, members=None):
        got = self._objects()
        if members is None:
            return MObjectArray(got)
        _arr_fill(members, got)
        return None

    def getSubcontainers(self, members=None):
        got = [
            _to1(_om2._node_object(i))
            for i in self._member_ids()
            if _om2._api("node.info", id=i).get("type") in ("container", "dagContainer")
        ]
        if members is None:
            return MObjectArray(got)
        _arr_fill(members, got)
        return None

    def getParentContainer(self, parent=None):
        # Membership points down only, so the host records no parent container.
        if parent is None:
            return MObject()
        _copy(parent, MObject())
        return None

    def getRootTransform(self, root=None):
        # A container here is a plain dependency node, not a DAG root.
        if root is None:
            return MObject()
        _copy(root, MObject())
        return None

    def getPublishedNames(self, names=None, unboundOnly=False):
        got = []
        for text, nid in self._published():
            if nid and not unboundOnly:
                got.append(_om2.MFnDependencyNode(_om2._node_object(nid)).name())
            elif not nid and unboundOnly:
                got.append(text.split("|")[-1])
        if names is None:
            return MStringArray(got)
        _arr_fill(names, got)
        return None

    def getPublishedNodes(self, kind, names=None, nodes=None):
        # The host's published list has no parent/child anchor, so only the generic list is filled.
        pairs = []
        if kind == MFnContainerNode.kGeneric:
            for text, nid in self._published():
                if nid:
                    pairs.append((_om2.MFnDependencyNode(_om2._node_object(nid)).name(), _to1(_om2._node_object(nid))))
                else:
                    pairs.append((text.split("|")[-1], MObject()))
        if names is None and nodes is None:
            return (MStringArray([p[0] for p in pairs]), MObjectArray([p[1] for p in pairs]))
        _arr_fill(names, [p[0] for p in pairs])
        _arr_fill(nodes, [p[1] for p in pairs])
        return None

    def getPublishedPlugs(self, plugs=None, names=None):
        # Published plugs name attributes of the members; the host publishes nodes only.
        if plugs is None and names is None:
            return (MPlugArray(), MStringArray())
        _arr_fill(plugs, [])
        _arr_fill(names, [])
        return None

    def clear(self):
        name = self.name()
        for attr in ("member", "publishedNode"):
            try:
                indexes = _om2._cmds.getAttr(name + "." + attr, multiIndices=True) or []
            except Exception:
                continue
            for i in sorted(indexes, reverse=True):
                try:
                    _om2._cmds.removeMultiInstance("%s.%s[%d]" % (name, attr, i), b=True)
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

    @staticmethod
    def className():
        return "MFnContainerNode"


MEvaluationNode = _v1(_om2.MEvaluationNode)
MEvaluationNodeIterator = _v1(_om2.MEvaluationNodeIterator)


class MEvaluationGraph:
    """An evaluation graph: the context it evaluates in, its root node and whether it is partial.

    The host evaluates its dependency graph directly and keeps no evaluation graphs, so a graph is an empty value: its
    node is the empty evaluation node, partialEvaluation is false and ownerGraph answers a graph of its own.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, root=None, context=None):
        self._root = root if isinstance(root, MEvaluationNode) else MEvaluationNode()
        self._context = context

    def context(self, status=None):
        _ns_status(status)
        return self._context if self._context is not None else MDGContext()

    def partialEvaluation(self):
        return False

    def rootNode(self):
        return self._root

    @staticmethod
    def ownerGraph(evalNode):
        return MEvaluationGraph()

    @staticmethod
    def className():
        return "MEvaluationGraph"


class MPluginCallableInfo:
    """Information about a plug-in callable. The reference class has no members of its own; an instance is a value
    a script can hold and pass on."""

    __module__ = "aztek.OpenAztek"


class MGraphNodeIterator:
    """Walks the evaluation nodes of a custom evaluator's cluster.

    The host has no evaluation manager or evaluator clusters, so an iterator is finished from the start and its
    current node is the empty evaluation node; reset and next leave it where it is.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, cluster=None, status=None):
        self._cluster = cluster
        _ns_status(status)

    def isDone(self, status=None):
        _ns_status(status)
        return True

    def currentEvaluationNode(self, status=None):
        _ns_status(status)
        return MEvaluationNode()

    def next(self, status=None):
        _ns_status(status)
        return None

    def reset(self, status=None):
        _ns_status(status)
        return None

    @staticmethod
    def className():
        return "MGraphNodeIterator"


MFnExpression = _v1(_om2.MFnExpression)


class MFnAnisotropyShader(MFnDependencyNode):
    """The anisotropic material: its highlight direction, spread and refraction."""

    def _check(self, obj):
        _om2.MFnDependencyNode._check(self, obj)
        if obj._kind == "node" and obj.apiType() != _om2.MFn.kAnisotropy:
            _om2._fail(message="Object is not an anisotropic shader")

    def _node(self):
        return _om2.MFnDependencyNode(self._obj).name()

    def _exists(self, attr):
        try:
            _om2._cmds.getAttr(self._node() + "." + attr)
            return True
        except Exception:
            return False

    def _add(self, attr, short, color=False, kind="double"):
        if self._exists(attr):
            return
        n = _om2.MFnNumericAttribute()
        if color:
            a = n.createColor(attr, short)
        elif kind == "bool":
            a = n.create(attr, short, _om2.MFnNumericData.kBoolean, False)
        else:
            a = n.create(attr, short, _om2.MFnNumericData.kDouble, 0.0)
        _om2.MFnDependencyNode(self._obj).addAttribute(a)

    def _ensure(self):
        for attr, short, color, kind in (
            ("tangentUCamera", "tuc", True, "double"),
            ("tangentVCamera", "tvc", True, "double"),
            ("correlationX", "cx", False, "double"),
            ("correlationY", "cy", False, "double"),
            ("anisotropicReflectivity", "ar", False, "bool"),
        ):
            self._add(attr, short, color, kind)
        if not self._exists("angle"):
            self._add("angle", "a")

    def _get(self, attr, default=0.0):
        try:
            return _om2._cmds.getAttr(self._node() + "." + attr)
        except Exception:
            return default

    def _set(self, attr, *value):
        self._ensure()
        _om2._cmds.setAttr(self._node() + "." + attr, *value)

    def create(self, UIvisible=True, status=None):
        name = _om2._cmds.createNode("anisotropic", skipSelect=True)
        self._obj = _om2.MSelectionList().add(name).getDependNode(0)
        self._ensure()
        _put(status, 0)
        return _to1(self._obj)

    def tangentUCamera(self, status=None):
        _put(status, 0)
        return _to1(_om2.MColor(*self._get("tangentUCamera", [0.0, 0.0, 0.0])))

    def setTangentUCamera(self, value):
        self._set("tangentUCamera", value.r, value.g, value.b)

    def tangentVCamera(self, status=None):
        _put(status, 0)
        return _to1(_om2.MColor(*self._get("tangentVCamera", [0.0, 0.0, 0.0])))

    def setTangentVCamera(self, value):
        self._set("tangentVCamera", value.r, value.g, value.b)

    def correlationX(self, status=None):
        _put(status, 0)
        return float(self._get("correlationX", 0.0))

    def setCorrelationX(self, value):
        self._set("correlationX", float(value))

    def correlationY(self, status=None):
        _put(status, 0)
        return float(self._get("correlationY", 0.0))

    def setCorrelationY(self, value):
        self._set("correlationY", float(value))

    def roughness(self, status=None):
        _put(status, 0)
        return float(self._get("roughness", 0.7))

    def setRoughness(self, value):
        self._set("roughness", float(value))

    def rotateAngle(self, status=None):
        _put(status, 0)
        return float(self._get("angle", 0.0))

    def setRotateAngle(self, value):
        self._set("angle", float(value))

    def refractiveIndex(self, status=None):
        _put(status, 0)
        return float(self._get("refractiveIndex", 1.0))

    def setRefractiveIndex(self, value):
        self._set("refractiveIndex", float(value))

    def anisotropicReflectivity(self, status=None):
        _put(status, 0)
        return bool(self._get("anisotropicReflectivity", False))

    def setAnisotropicReflectivity(self, value):
        self._set("anisotropicReflectivity", bool(value))

    @staticmethod
    def className():
        return "MFnAnisotropyShader"


def _dag_get_path(self, path=None):
    p = _om2.MFnDagNode.getPath(self)
    if path is None:
        return _to1(p)
    _copy(path, p)


def _dag_all_paths(self, arr=None):
    got = _om2.MFnDagNode.getAllPaths(self)
    if arr is None:
        return _to1(got)
    _arr_fill(arr, got)


def _dag_set_intermediate(self, on):
    """1.0 setIntermediateObject; the 2.0 call is the property setter setIsIntermediateObject."""
    _om2.MFnDagNode.isIntermediateObject.fset(self, on)


def _dag_draw_override_color(self, color=None):
    ok, c = _om2.MFnDagNode.drawOverrideColor(self)
    if ok and color is not None:
        _copy(color, c)
    return ok


def _dag_members(self, instanceNumber, sets, comps, renderableSetsOnly=False):
    s, c = _om2.MFnDagNode.getConnectedSetsAndMembers(self, instanceNumber, renderableSetsOnly)
    _arr_fill(sets, s)
    _arr_fill(comps, c)


MFnDagNode = _v1(
    _om2.MFnDagNode,
    {
        "getPath": _dag_get_path,
        "getAllPaths": _dag_all_paths,
        "setObject": _status_of(_om2.MFnDagNode.setObject),
        "setIntermediateObject": _dag_set_intermediate,
        "setObjectColor": _status_of(_om2.MFnDagNode.setObjectColor),
        "setUseObjectColor": _status_of(_om2.MFnDagNode.setUseObjectColor),
        "setObjectColorType": _status_of(_om2.MFnDagNode.setObjectColorType),
        "drawOverrideColor": _dag_draw_override_color,
        "getConnectedSetsAndMembers": _dag_members,
    },
)


MFnLambertShader = _v1(_om2.MFnLambertShader)
MFnReflectShader = _v1(_om2.MFnReflectShader)
MFnPhongEShader = _v1(_om2.MFnPhongEShader)
MFnSpotLight = _v1(_om2.MFnSpotLight)
MFnVolumeLight = _v1(_om2.MFnVolumeLight)
MFnLayeredShader = _v1(_om2.MFnLayeredShader)

# ---------------------------------------------------------------------------------------------------------------------
# Subdivision surfaces
#
# A subdivision surface here is a polygon cage kept on a real mesh node. The base cage's points and faces are the node's
# own; the finer levels are worked out from that cage when they are needed. Per-vertex edits, creases and per-polygon UVs
# live beside the cage in this module, keyed by the shape's id.

_SUBD = {}
_SUBD_MAX_LEVEL = 10


def _subd_node(node_id):
    o = MObject()
    o._kind, o._id = "node", node_id
    return o


def _subd_path(node_id):
    return _om2.MDagPath.getAPathTo(_subd_node(node_id))


def _subd_matrix(node_id):
    m = _subd_path(node_id).inclusiveMatrix()
    return [m.getElement(r, c) for r in range(4) for c in range(4)]


def _subd_parent_id(node_id):
    p = _om2.MFnDagNode(_subd_node(node_id)).parent(0)
    return p._id if getattr(p, "_kind", None) == "node" else None


def _subd_face_normal(pts, face):
    n = [0.0, 0.0, 0.0]
    for k in range(len(face)):
        a, b = pts[face[k]], pts[face[(k + 1) % len(face)]]
        n[0] += (a[1] - b[1]) * (a[2] + b[2])
        n[1] += (a[2] - b[2]) * (a[0] + b[0])
        n[2] += (a[0] - b[0]) * (a[1] + b[1])
    d = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) ** 0.5
    return [n[0] / d, n[1] / d, n[2] / d] if d > 1e-12 else [0.0, 0.0, 0.0]


def _subd_add(a, b, s=1.0):
    return [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]


def _subd_scale(a, s):
    return [a[0] * s, a[1] * s, a[2] * s]


def _subd_level(prev, creases, boundary_creases):
    """One Catmull-Clark step: vertex points, then edge points, then face points, and a quad per corner."""
    verts, faces = prev["verts"], prev["faces"]
    # Faces round each edge, and the corners that meet at each vertex.
    edge_faces, edge_key = {}, {}
    edges = []
    for f, face in enumerate(faces):
        for k in range(len(face)):
            a, b = face[k], face[(k + 1) % len(face)]
            key = (a, b) if a < b else (b, a)
            if key not in edge_faces:
                edge_key[key] = len(edges)
                edges.append(key)
                edge_faces[key] = []
            edge_faces[key].append(f)
    face_pts = []
    for face in faces:
        p = [0.0, 0.0, 0.0]
        for v in face:
            p = _subd_add(p, verts[v])
        face_pts.append(_subd_scale(p, 1.0 / len(face)))
    edge_pts = []
    for key in edges:
        a, b = key
        around = edge_faces[key]
        sharp = len(around) != 2 or key in boundary_creases
        if sharp:
            edge_pts.append(_subd_scale(_subd_add(verts[a], verts[b]), 0.5))
        else:
            p = _subd_add(_subd_add(verts[a], verts[b]), face_pts[around[0]])
            p = _subd_add(p, face_pts[around[1]])
            edge_pts.append(_subd_scale(p, 0.25))
    vertex_pts = []
    for v, p in enumerate(verts):
        around = [edge_key[key] for key in edges if v in key]
        sharp = v in creases
        face_ring = [f for f in range(len(faces)) if v in faces[f]]
        boundary = [e for e in around if len(edge_faces[edges[e]]) == 1]
        crease_ends = []
        for e in around:
            a, b = edges[e]
            if (a, b) in boundary_creases or (b, a) in boundary_creases:
                crease_ends.append(b if a == v else a)
        ends = []
        for e in boundary:
            a, b = edges[e]
            ends.append(b if a == v else a)
        ends = list(dict.fromkeys(ends + crease_ends))
        if ends or sharp:
            if len(ends) >= 2:
                vertex_pts.append(_subd_scale(_subd_add(_subd_add(_subd_scale(p, 6.0), verts[ends[0]]), verts[ends[-1]]), 1.0 / 8.0))
            elif ends:
                vertex_pts.append(_subd_add(_subd_scale(p, 0.75), verts[ends[0]], 0.25))
            else:
                vertex_pts.append(p)
        else:
            n = float(len(around))
            q = [0.0, 0.0, 0.0]
            for e in around:
                a, b = edges[e]
                q = _subd_add(q, verts[a] if b == v else verts[b])
            q = _subd_scale(q, 1.0 / n)
            r = [0.0, 0.0, 0.0]
            for f in face_ring:
                r = _subd_add(r, face_pts[f])
            r = _subd_scale(r, 1.0 / len(face_ring))
            vertex_pts.append(_subd_add(_subd_add(_subd_scale(q, 1.0), _subd_scale(r, 2.0)), p, (n - 3.0) / n))
    new_verts = vertex_pts + edge_pts + face_pts
    ev = len(vertex_pts)
    fp = len(vertex_pts) + len(edge_pts)
    new_faces, face_parent, corner_face = [], [], []
    for f, face in enumerate(faces):
        for k in range(len(face)):
            a, b = face[k], face[(k + 1) % len(face)]
            prev_v = face[k - 1]
            eb = face[(k + 1) % len(face)]
            key = (a, b) if a < b else (b, a)
            keyp = (prev_v, a) if prev_v < a else (a, prev_v)
            new_faces.append([a, ev + edge_key[key], fp + f, ev + edge_key[keyp]])
            face_parent.append(("f", f))
            corner_face.append(f)
    parent_v = [("v", i) for i in range(len(vertex_pts))]
    parent_v += [("e", i) for i in range(len(edge_pts))]
    parent_v += [("f", i) for i in range(len(face_pts))]
    return {
        "verts": new_verts,
        "faces": new_faces,
        "edges": None,
        "parent_v": parent_v,
        "face_parent": face_parent,
        "corner_face": corner_face,
        "edge_faces": edge_faces,
    }


def _subd_edges(level):
    if level.get("edges") is not None:
        if level.get("edge_key") is None:
            level["edge_key"] = {(a, b) if a < b else (b, a): e for e, (a, b) in enumerate(level["edges"])}
        return level["edges"]
    seen, edges, around = {}, [], []
    for f, face in enumerate(level["faces"]):
        for k in range(len(face)):
            a, b = face[k], face[(k + 1) % len(face)]
            key = (a, b) if a < b else (b, a)
            if key not in seen:
                seen[key] = len(edges)
                edges.append(key)
                around.append([f])
            else:
                around[seen[key]].append(f)
    level["edges"] = edges
    level["edge_faces"] = around
    level["edge_key"] = seen
    return edges


def _subd_state(shape_id):
    st = _SUBD.get(shape_id)
    if st is None:
        st = _SUBD[shape_id] = {
            "sig": None,
            "levels": [],
            "edits": {},
            "creased_v": set(),
            "creased_e": set(),
            "uv": {},
            "use_uv": set(),
            "max_level": 0,
        }
    return st


def _subd_layout(st):
    """The id ranges of the levels: vertices, edges and polygons each in their own space."""
    vo, eo, po = [0], [0], [0]
    for lv in st["levels"]:
        vo.append(vo[-1] + len(lv["verts"]))
        eo.append(eo[-1] + len(_subd_edges(lv)))
        po.append(po[-1] + len(lv["faces"]))
    st["offsets"], st["edge_offsets"], st["poly_offsets"] = vo, eo, po


def _subd_offsets(st, level):
    if len(st["offsets"]) <= level:
        _subd_ensure(st, level)
    return st["offsets"]


def _subd_ensure(st, level):
    if level < 0 or level > _SUBD_MAX_LEVEL:
        return False
    while len(st["levels"]) <= level:
        if not st["levels"]:
            base = st["base"]
            st["levels"].append(base)
        else:
            at = len(st["levels"]) - 1
            lo = st["offsets"][at]
            hi = st["offsets"][at + 1]
            local_creases = {g - lo for g in st["creased_v"] if lo <= g < hi}
            local_edges = set()
            prev = st["levels"][at]
            edges = _subd_edges(prev)
            for g in st["creased_e"]:
                if st["edge_offsets"][at] <= g < st["edge_offsets"][at + 1]:
                    local_edges.add(edges[g - st["edge_offsets"][at]])
            st["levels"].append(_subd_level(prev, local_creases, local_edges))
        _subd_layout(st)
    st["max_level"] = max(st["max_level"], level)
    return True


def _subd_find_level(st, gid, kind="v"):
    offs = _subd_offsets(st, 0)
    for level in range(len(offs) - 1):
        if offs[level] <= gid < offs[level + 1]:
            return level, gid - offs[level]
    return None, None


def _subd_vertex_id(st, level, index):
    _subd_ensure(st, level)
    return _subd_offsets(st, level)[level] + index


def _subd_global_poly(st, level, index):
    _subd_ensure(st, level)
    return st["poly_offsets"][level] + index


class MFnSubd(MFnDagNode):
    """A subdivision surface function set over a polygon cage on a mesh node."""

    def __init__(self, obj=None, ret=None):
        MFnDagNode.__init__(self)
        if obj is not None:
            self.setObject(obj)

    @staticmethod
    def className():
        return "MFnSubd"

    def type(self):
        return MFn.kSubdiv

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _fail()
            if not path.hasFn(MFn.kMesh):
                _fail()
            self._path = path
            self._obj = path.node()
            return self
        if isinstance(obj, MObject) and obj.hasFn(MFn.kMesh):
            self._obj = MObject(obj)
            self._path = None
            return self
        _fail()

    # The cage

    def _sid(self):
        if self._obj is not None and self._obj._kind == "node":
            return self._obj._id
        _fail(message="The subdivision surface has no object")

    def _mesh(self):
        return _om2.MFnMesh(_subd_node(self._sid()))

    def _read_base(self):
        m = self._mesh()
        pts = m.getPoints()
        counts, conn = m.getVertices()
        verts = [[float(p.x), float(p.y), float(p.z)] for p in pts]
        faces, at = [], 0
        for c in counts:
            c = int(c)
            faces.append([int(i) for i in conn[at : at + c]])
            at += c
        return verts, faces

    def _state(self):
        sid = self._sid()
        st = _subd_state(sid)
        verts, faces = self._read_base()
        sig = (len(verts), len(faces), tuple(len(f) for f in faces))
        if st["sig"] != sig:
            base = {
                "verts": verts,
                "faces": faces,
                "parent_v": [("v", i) for i in range(len(verts))],
                "face_parent": [("f", i) for i in range(len(faces))],
                "corner_face": [f for f, face in enumerate(faces) for _ in face],
                "edges": None,
            }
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
            _fail(message="Subdivision level %d is outside 0..%d" % (level, _SUBD_MAX_LEVEL))
        return st

    def _verts_of_level(self, level):
        st = self._level(level)
        return st, st["levels"][int(level)]["verts"]

    def _to_space(self, p, space):
        if space == MSpace.kWorld:
            a = _subd_matrix(self._sid())
            return MPoint(p[0] * a[0] + p[1] * a[4] + p[2] * a[8] + a[12], p[0] * a[1] + p[1] * a[5] + p[2] * a[9] + a[13], p[0] * a[2] + p[1] * a[6] + p[2] * a[10] + a[14], 1.0)
        return MPoint(p[0], p[1], p[2], 1.0)

    def _vector_space(self, v, space):
        if space == MSpace.kWorld:
            a = _subd_matrix(self._sid())
            return MVector(v[0] * a[0] + v[1] * a[4] + v[2] * a[8], v[0] * a[1] + v[1] * a[5] + v[2] * a[9], v[0] * a[2] + v[1] * a[6] + v[2] * a[10])
        return MVector(v[0], v[1], v[2])

    def _from_space(self, point, space):
        if isinstance(point, _Ptr):
            p = list(point.v[:3])
        elif isinstance(point, (list, tuple)):
            p = [float(point[0]), float(point[1]), float(point[2])]
        else:
            p = [float(point.x), float(point.y), float(point.z)]
        if space == MSpace.kWorld:
            a = _subd_matrix(self._sid())
            m = _om2.MMatrix(a).inverse()
            return [p[0] * m[0] + p[1] * m[4] + p[2] * m[8] + m[12], p[0] * m[1] + p[1] * m[5] + p[2] * m[9] + m[13], p[0] * m[2] + p[1] * m[6] + p[2] * m[10] + m[14]]
        return p

    def _position(self, gid, edit=True):
        st = self._state()
        level, index = _subd_find_level(st, int(gid))
        if level is None:
            _fail(message="%d is not a vertex id" % gid)
        p = st["levels"][level]["verts"][index]
        if edit and gid in st["edits"]:
            p = _subd_add(p, st["edits"][gid])
        return p

    # Making one

    def createBaseMesh(self, reverseNormal, numVertices, numPolygons, vertexArray, polygonCounts, polygonConnects, parentOrOwner=None, ret=None):
        pts = [[float(p[0]), float(p[1]), float(p[2])] for p in vertexArray]
        counts = [int(c) for c in polygonCounts]
        conn = [int(i) for i in polygonConnects]
        faces, at = [], 0
        for c in counts:
            face = conn[at : at + c]
            if reverseNormal:
                face.reverse()
            faces.append(face)
            at += c
        if at != len(conn):
            _fail(message="polygonCounts and polygonConnects don't agree")
        mesh = _om2.MFnMesh()
        made = mesh.create([(p[0], p[1], p[2]) for p in pts], counts, conn if not reverseNormal else [i for f in faces for i in f])
        path = _om2.MFnDagNode(made).getPath()
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        shape = path.node()
        if parentOrOwner is not None and isinstance(parentOrOwner, MObject) and not parentOrOwner.isNull() and parentOrOwner._kind == "node":
            import maya.cmds as cmds

            cmds.parent(path.fullPathName(), _subd_path(parentOrOwner._id).fullPathName(), relative=True)
        self._obj, self._path = shape, None
        self._state()
        return MObject(shape)

    def copy(self, source, parentOrOwner=None, ret=None):
        src = source
        if isinstance(src, MFnSubd):
            src = src._obj
        if not isinstance(src, MObject):
            _fail()
        m = _om2.MFnMesh(MObject(src))
        pts = m.getPoints()
        counts, conn = m.getVertices()
        made = _om2.MFnMesh().create([(p.x, p.y, p.z) for p in pts], list(counts), list(conn))
        path = _om2.MFnDagNode(made).getPath()
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        if parentOrOwner is not None and isinstance(parentOrOwner, MObject) and not parentOrOwner.isNull():
            import maya.cmds as cmds

            cmds.parent(path.fullPathName(), _subd_path(parentOrOwner._id).fullPathName(), relative=True)
        return MObject(path.node())

    def collapse(self, level, makeNewNodeInvisible, ret=None):
        made = self.tesselate(True, int(level), 1, None, ret)
        if makeNewNodeInvisible:
            import maya.cmds as cmds

            cmds.setAttr(_subd_path(made._id).fullPathName() + ".visibility", False)
        return made

    def _rebuild(self, verts, faces):
        """Puts a new cage under this shape's transform, keeping the name where it can."""
        import maya.cmds as cmds

        sid = self._sid()
        info = {"path": _subd_path(sid).fullPathName(), "parent": _subd_parent_id(sid)}
        old_path, parent = info["path"], info["parent"]
        counts = [len(f) for f in faces]
        conn = [i for f in faces for i in f]
        made = _om2.MFnMesh().create([(p[0], p[1], p[2]) for p in verts], counts, conn)
        path = _om2.MFnDagNode(made).getPath()
        if path.hasFn(MFn.kTransform):
            path.extendToShape()
        new_shape = path.node()
        leaf = old_path.rsplit("|", 1)[-1]
        if parent:
            cmds.parent(path.fullPathName(), _subd_path(parent).fullPathName(), shape=True, relative=True)
        try:
            cmds.delete(old_path)
        except Exception:
            pass
        try:
            cmds.rename(_subd_path(new_shape._id).fullPathName(), leaf)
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
            _fail()
        while len(verts) <= i:
            verts.append([0.0, 0.0, 0.0])
        verts[i] = [float(x), float(y), float(z)]
        self._rebuild(verts, faces)
        return MStatus.kSuccess

    def polygonBaseMeshAdd(self, vertexCount, vertexIds, ret=None):
        verts, faces = self._read_base()
        ids = [int(i) for i in vertexIds]
        if len(ids) != int(vertexCount) or any(i < 0 or i >= len(verts) for i in ids):
            _fail()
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
        for gid, off in st["edits"].items():
            level, index = _subd_find_level(st, gid)
            if level == 0:
                st["levels"][0]["verts"][index] = _subd_add(st["levels"][0]["verts"][index], off)
        st["edits"].clear()
        self._mesh().setPoints([_om2.MPoint(p[0], p[1], p[2]) for p in st["levels"][0]["verts"]])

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
            _fail()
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
            _fail()
        p = self._from_space(position, space)
        base = st["levels"][level]["verts"][index]
        if updateEdits:
            off = [p[0] - base[0], p[1] - base[1], p[2] - base[2]]
            if abs(off[0]) + abs(off[1]) + abs(off[2]) < 1e-15:
                st["edits"].pop(gid, None)
            else:
                st["edits"][gid] = off
            if level == 0:
                _write = self._mesh()
                _write.setPoint(index, _om2.MPoint(p[0], p[1], p[2]), MSpace.kObject)
                st["edits"].pop(gid, None)
                st["levels"][0]["verts"][index] = p
        else:
            if level != 0:
                _fail(message="Only base vertices have a base position")
            st["edits"].pop(gid, None)
            st["levels"][0]["verts"][index] = p
            self._mesh().setPoint(index, _om2.MPoint(p[0], p[1], p[2]), MSpace.kObject)
        return MStatus.kSuccess

    def vertexEditSet(self, vertId, edit, updateEdits, space=MSpace.kObject):
        st = self._state()
        gid = int(vertId)
        level, index = _subd_find_level(st, gid)
        if level is None or level == 0:
            _fail(message="A base vertex has no separate edit")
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
            _fail(message="The base mesh has %d vertices" % len(st["levels"][0]["verts"]))
        self._mesh().setPoints([_om2.MPoint(p[0], p[1], p[2]) for p in verts])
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
            _fail()
        self.vertexBaseMeshSet(pts, MSpace.kObject)
        return MStatus.kSuccess

    # Vertices

    def _incident(self, level, index, want):
        faces = []
        for f, face in enumerate(level["faces"]):
            if index in face:
                faces.append(f)
        if want == "faces":
            return faces
        edges = _subd_edges(level)
        return [e for e, (a, b) in enumerate(edges) if a == index or b == index]

    def vertexValence(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fail()
        return len(self._incident(st["levels"][level], index, "edges"))

    def vertexNormal(self, vertId, normal):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            _fail()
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
            _fail()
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
            _fail()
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
            _fail()
        out = [_subd_global_poly(st, level, f) for f in self._incident(st["levels"][level], index, "faces")]
        _arr_fill(polyList, out)
        return MStatus.kSuccess

    def vertexIsBoundary(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            return False
        lv = st["levels"][level]
        edges = _subd_edges(lv)
        around = lv["edge_faces"]
        return any(len(around[e]) == 1 for e in self._incident(lv, index, "edges"))

    def vertexIsValid(self, vertId, ret=None):
        st = self._state()
        level, _ = _subd_find_level(st, int(vertId))
        if level is None:
            return False
        return 0 <= _subd_find_level(st, int(vertId))[1] < len(st["levels"][level]["verts"])

    def vertexIsCreased(self, vertId, ret=None):
        return int(vertId) in self._state()["creased_v"]

    def vertexCreaseRelevant(self, vertId, ret=None):
        st = self._state()
        level, index = _subd_find_level(st, int(vertId))
        if level is None:
            return False
        return self.vertexIsBoundary(vertId) or any(self._edge_creases_vertex(st, level, index))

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
        edges = _subd_edges(lv)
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

    # Edges

    def edgeCount(self, level=0, ret=None):
        st = self._level(int(level))
        return len(_subd_edges(st["levels"][int(level)]))

    def edgeBetween(self, vertex1, vertex2, ret=None):
        st = self._state()
        l1, i1 = _subd_find_level(st, int(vertex1))
        l2, i2 = _subd_find_level(st, int(vertex2))
        if l1 is None or l1 != l2:
            _fail()
        edges = _subd_edges(st["levels"][l1])
        key = (i1, i2) if i1 < i2 else (i2, i1)
        for e, pair in enumerate(edges):
            if pair == key:
                return self._global_edge(st, l1, e)
        _fail(message="The vertices share no edge")

    def edgeVertices(self, edge, v1, v2):
        st = self._state()
        level, index = self._edge_at(st, int(edge))
        if level is None:
            _fail()
        a, b = _subd_edges(st["levels"][level])[index]
        _put(v1, _subd_vertex_id(st, level, a))
        _put(v2, _subd_vertex_id(st, level, b))
        return MStatus.kSuccess

    def edgeAdjacentPolygon(self, edge, polys):
        st = self._state()
        level, index = self._edge_at(st, int(edge))
        if level is None:
            _fail()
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
        # The edge's point at the next level is its vertex at that edge's index.
        a, b = _subd_edges(st["levels"][level])[index]
        point = len(st["levels"][level]["verts"]) + index
        out = [e for e, pair in enumerate(edges) if point in pair]
        _arr_fill(children, [self._global_edge(st, level + 1, e) for e in out])
        return MStatus.kSuccess

    # Polygons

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
            _fail()
        return len(st["levels"][level]["faces"][index])

    def polygonVertices(self, polyId, vertIds):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fail()
        _arr_fill(vertIds, [_subd_vertex_id(st, level, v) for v in st["levels"][level]["faces"][index]])
        return MStatus.kSuccess

    def polygonEdgeCount(self, polyId, ret=None):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fail()
        return len(st["levels"][level]["faces"][index])

    def polygonEdges(self, polyId, edgeIds):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fail()
        lv = st["levels"][level]
        key = lv["edge_key"]
        face = lv["faces"][index]
        _arr_fill(edgeIds, [self._global_edge(st, level, key[(face[k], face[(k + 1) % len(face)]) if face[k] < face[(k + 1) % len(face)] else (face[(k + 1) % len(face)], face[k])]) for k in range(len(face))])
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
            _fail()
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
            _fail()
        st["uv"][int(polyId)] = ([float(u) for u in uValues], [float(v) for v in vValues])
        st["use_uv"].add(int(polyId))
        return MStatus.kSuccess

    def polygonGetCenterUV(self, polyId, u, v):
        st = self._state()
        us, vs = st["uv"].get(int(polyId), ([], []))
        if not us:
            _put(u, 0.0)
            _put(v, 0.0)
        else:
            _put(u, sum(us) / len(us))
            _put(v, sum(vs) / len(vs))
        return MStatus.kSuccess

    def _poly_frame(self, polyId):
        st = self._state()
        level, index = self._poly_at(st, int(polyId))
        if level is None:
            _fail()
        lv = st["levels"][level]
        face = lv["faces"][index]
        return lv, [lv["verts"][v] for v in face], face

    def _surface_point(self, verts, u, v, normalized):
        n = len(verts)
        if n == 0:
            return [0.0, 0.0, 0.0]
        uu, vv = (u, v) if normalized else (min(max(u, 0.0), 1.0), min(max(v, 0.0), 1.0))
        uu = min(max(uu, 0.0), 1.0)
        vv = min(max(vv, 0.0), 1.0)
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
        import maya.cmds as cmds

        name = _subd_path(self._sid()).fullPathName()
        found = cmds.listConnections(name, type="shadingEngine") or []
        objs = []
        for s in found:
            sel = _om2.MSelectionList()
            sel.add(s)
            objs.append(_to1(sel.getDependNode(0)))
        _arr_fill(shaders, objs)
        st = self._state()
        _arr_fill(faces, [0] * len(found))
        _arr_fill(indices, list(range(len(found))))
        return MStatus.kSuccess

    def _new_mesh(self, level, parentOrOwner=None):
        st = self._state()
        if not _subd_ensure(st, int(level)):
            _fail()
        lv = st["levels"][int(level)]
        counts = [len(f) for f in lv["faces"]]
        conn = [i for f in lv["faces"] for i in f]
        made = _om2.MFnMesh().create([(p[0], p[1], p[2]) for p in lv["verts"]], counts, conn)
        path = _om2.MFnDagNode(made).getPath()
        if path.hasFn(MFn.kTransform):
            if parentOrOwner is not None and isinstance(parentOrOwner, MObject) and not parentOrOwner.isNull():
                import maya.cmds as cmds

                cmds.parent(path.fullPathName(), _subd_path(parentOrOwner._id).fullPathName(), relative=True)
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


class _MItSubdBase:
    """The walk over one subdivision surface's vertices or edges at a level."""

    def __init__(self, subdObject, ret=None):
        self._fn = MFnSubd()
        self._valid = False
        self._level = 0
        self._at = 0
        self._count = 0
        try:
            self._fn.setObject(subdObject)
            self._valid = True
            self._measure()
        except Exception:
            self._valid = False
        _put(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)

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
            _put(ret, MStatus.kInvalidParameter)
            return False
        return True

    def reset(self):
        self._at = 0
        return MStatus(MStatus.kSuccess)

    def next(self):
        if not self._valid:
            return MStatus(MStatus.kInvalidParameter)
        self._at += 1
        return MStatus(MStatus.kSuccess)

    def isDone(self, ret=None):
        _put(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return (not self._valid) or self._at >= self._count

    def isValid(self, ret=None):
        _put(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return self._valid

    def level(self, ret=None):
        _put(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return self._level

    def setLevel(self, level, ret=None):
        if not self._valid:
            _put(ret, MStatus.kInvalidParameter)
            return None
        new = int(level)
        try:
            self._fn._level(new)
        except Exception:
            _put(ret, MStatus.kInvalidParameter)
            return None
        self._level = new
        self._at = 0
        self._measure()
        _put(ret, MStatus.kSuccess if self._valid else MStatus.kInvalidParameter)
        return None

    def index(self, ret=None):
        if not self._check(ret):
            return 0
        st = self._fn._state()
        return self._global_index(st)


class MItSubdVertex(_MItSubdBase):
    """Walk the vertices of a subdivision surface, by their MUint64 ids."""

    def _items_at(self, level):
        return self._fn.vertexCount(level)

    def _global_index(self, st):
        return _subd_vertex_id(st, self._level, self._at)


class MItSubdEdge(_MItSubdBase):
    """Walk the edges of a subdivision surface, and read or set their sharpness."""

    def _items_at(self, level):
        return self._fn.edgeCount(level)

    def _global_index(self, st):
        _subd_ensure(st, self._level)
        return self._fn._global_edge(st, self._level, self._at)

    def isSharp(self, ret=None):
        if not self._check(ret):
            return False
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
        _put(ret, MStatus.kSuccess)
        return None

    def isBoundary(self, ret=None):
        if not self._check(ret):
            return False
        return self._fn.edgeIsBoundary(self.index())
class MItSubdFace:
    """Walks the faces of a subdivision surface at one level, in that level's face order."""

    def __init__(self, subdObject, ret=None):
        if isinstance(subdObject, MFnSubd):
            self._fn = subdObject
        else:
            self._fn = MFnSubd(subdObject)
        self._level = 0
        self._index = 0

    @staticmethod
    def className():
        return "MItSubdFace"

    def _state(self):
        return self._fn._level(self._level)

    def reset(self):
        self._index = 0
        return self

    def next(self):
        self._index += 1
        return self

    def isDone(self, ret=None):
        st = self._state()
        return self._index >= len(st["levels"][self._level]["faces"])

    def isValid(self, ret=None):
        if not 0 <= self._level <= _SUBD_MAX_LEVEL:
            return False
        try:
            self._state()
        except RuntimeError:
            return False
        return True

    def level(self, ret=None):
        return self._level

    def setLevel(self, level, ret=None):
        self._level = int(level)
        self._index = 0
        self._state()
        return self

    def index(self, ret=None):
        if self.isDone():
            _fail(message="The iterator is past the last face")
        st = self._state()
        return st["poly_offsets"][self._level] + self._index


def _tf_get_rotation(self, out, space=MSpace.kTransform, *rest):
    if isinstance(out, _om2.MQuaternion):
        _copy(out, _om2.MFnTransform.rotation(self, space, True))
    elif isinstance(out, _om2.MEulerRotation):
        _copy(out, _om2.MFnTransform.rotation(self, space, False))
    elif isinstance(out, _Ptr):
        e = _om2.MFnTransform.rotation(self, MSpace.kTransform, False)
        _put(out, e.x, e.y, e.z)
        if isinstance(space, _Ptr):
            _put(space, e.order)


def _tf_set_rotation(self, rot, *rest):
    if isinstance(rot, _Ptr):
        order = int(rest[0]) if rest else 0
        _om2.MFnTransform.setRotation(self, _om2.MEulerRotation(rot.v[0], rot.v[1], rot.v[2], order), MSpace.kTransform)
    else:
        _om2.MFnTransform.setRotation(self, rot, *rest)


def _tf_get_scale(self, ptr):
    _put(ptr, *_om2.MFnTransform.scale(self))


def _tf_set_scale(self, ptr):
    _om2.MFnTransform.setScale(self, ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr))


def _tf_scale_by(self, ptr):
    _om2.MFnTransform.scaleBy(self, ptr.v[:3] if isinstance(ptr, _Ptr) else list(ptr))


def _tf_get_shear(self, ptr):
    _put(ptr, *_om2.MFnTransform.shear(self))


def _tf_get_quat(self, x, y, z, w, space=MSpace.kTransform):
    q = _om2.MFnTransform.rotation(self, space, True)
    _put(x, q.x)
    _put(y, q.y)
    _put(z, q.z)
    _put(w, q.w)


MFnTransform = _v1(
    _om2.MFnTransform,
    {
        "getRotation": _tf_get_rotation,
        "setRotation": _tf_set_rotation,
        "rotation": lambda self, space=MSpace.kTransform: _to1(_om2.MFnTransform.rotation(self, space, False)),
        "getScale": _tf_get_scale,
        "setScale": _tf_set_scale,
        "scaleBy": _tf_scale_by,
        "getShear": _tf_get_shear,
        "getRotationQuaternion": _tf_get_quat,
        "setRotationQuaternion": lambda self, x, y, z, w, space=MSpace.kTransform: _om2.MFnTransform.setRotation(self, _om2.MQuaternion(x, y, z, w), space),
        "setObject": _status_of(_om2.MFnTransform.setObject) if "setObject" in vars(_om2.MFnTransform) else _status_of(_om2.MFnDagNode.setObject),
    },
)


def _quiet_setters(cls):
    """The reference's 1.0 camera setters return nothing; a failure is an exception, as MStatus is."""
    for name, value in list(vars(cls).items()):
        if name.startswith("set") and callable(value):
            setattr(cls, name, _status_of(value))
    return cls


MFnCamera = _quiet_setters(_v1(_om2.MFnCamera, {"setObject": _status_of(_om2.MFnDagNode.setObject)}))


def _out(dst, value):
    """Fills an out argument (an array, a point, a vector, an MObject) or a pointer with `value`."""
    if dst is None:
        return _to1(value)
    if isinstance(dst, _Ptr):
        _put(dst, *(value if isinstance(value, (list, tuple)) else [value]))
    elif isinstance(dst, list):
        _arr_fill(dst, value)
    else:
        _copy(dst, value)
    return None


def _space_of(*args, default=MSpace.kObject):
    for a in args:
        if isinstance(a, int) and not isinstance(a, bool):
            return a
    return default


def _m_get_points(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    given = arr is not None
    if not given:
        arr = MPointArray()
    pts = _om2.MFnMesh._point_list(self, space, MFloatPoint if isinstance(arr, _om2.MFloatPointArray) else MPoint)
    list.clear(arr)
    list.extend(arr, pts)
    return None if given else arr


def _m_get_float_points(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MFnMesh.getFloatPoints(self, space))


def _m_get_point(self, i, pt=None, space=MSpace.kObject):
    if isinstance(pt, int) and not isinstance(pt, bool):
        pt, space = None, pt
    return _out(pt, _om2.MFnMesh.getPoint(self, i, space))


def _m_get_vertices(self, counts=None, ids=None):
    c, v = _om2.MFnMesh.getVertices(self)
    if counts is None:
        return _to1((c, v))
    _arr_fill(counts, c)
    _arr_fill(ids, v)


def _m_poly_verts(self, i, ids=None):
    return _out(ids, _om2.MFnMesh.getPolygonVertices(self, i))


def _m_edge_verts(self, e, ptr=None):
    v = _om2.MFnMesh.getEdgeVertices(self, e)
    if ptr is None:
        return tuple(v)
    _put(ptr, v[0], v[1])


def _m_triangles(self, counts=None, verts=None):
    c, v = _om2.MFnMesh.getTriangles(self)
    if counts is None:
        return _to1((c, v))
    _arr_fill(counts, c)
    _arr_fill(verts, v)


def _m_normals(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MFnMesh.getNormals(self, space))


def _m_vertex_normal(self, vid, *args):
    # 1.0: (vertexId, normal, space) or (vertexId, angleWeighted, normal, space).
    weighted, out, space = False, None, MSpace.kObject
    rest = list(args)
    if rest and isinstance(rest[0], bool):
        weighted = rest.pop(0)
    if rest and isinstance(rest[0], _om2.MVector) or (rest and isinstance(rest[0], _om2.MFloatVector)):
        out = rest.pop(0)
    if rest:
        space = rest.pop(0)
    return _out(out, _om2.MFnMesh.getVertexNormal(self, vid, weighted, space))


def _m_vertex_normals(self, weighted, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MFnMesh.getVertexNormals(self, weighted, space))


def _m_face_vertex_normal(self, face, vert, out=None, space=MSpace.kObject):
    if isinstance(out, int) and not isinstance(out, bool):
        out, space = None, out
    return _out(out, _om2.MFnMesh.getFaceVertexNormal(self, face, vert, space))


def _m_face_vertex_normals(self, face, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MFnMesh.getFaceVertexNormals(self, face, space))


def _m_poly_normal(self, i, out=None, space=MSpace.kObject):
    if isinstance(out, int) and not isinstance(out, bool):
        out, space = None, out
    return _out(out, _om2.MFnMesh.getPolygonNormal(self, i, space))


def _m_uvs(self, *args):
    # 1.0: (uArray, vArray, uvSet=None).
    if len(args) >= 2 and isinstance(args[0], list):
        u, v = _om2.MFnMesh.getUVs(self, args[2] if len(args) > 2 and args[2] else "")
        _arr_fill(args[0], u)
        _arr_fill(args[1], v)
        return None
    return _to1(_om2.MFnMesh.getUVs(self, *args))


def _m_assigned_uvs(self, *args):
    if len(args) >= 2 and isinstance(args[0], list):
        c, i = _om2.MFnMesh.getAssignedUVs(self, args[2] if len(args) > 2 and args[2] else "")
        _arr_fill(args[0], c)
        _arr_fill(args[1], i)
        return None
    return _to1(_om2.MFnMesh.getAssignedUVs(self, *args))


def _m_uv_set_names(self, arr=None):
    return _out(arr, _om2.MFnMesh.getUVSetNames(self))


def _m_current_uv_set(self, *args):
    name = _om2.MFnMesh.getCurrentUVSetName(self)
    if args and isinstance(args[0], list):
        args[0][:] = [name]
        return None
    return MString(name)


def _m_polygon_uv(self, face, vert, u=None, v=None, uv_set=""):
    uv = _om2.MFnMesh.getPolygonUV(self, face, vert, uv_set or "")
    if u is None:
        return uv
    _put(u, uv[0])
    _put(v, uv[1])


def _m_polygon_uv_id(self, face, vert, ptr=None, uv_set=""):
    i = _om2.MFnMesh.getPolygonUVid(self, face, vert, uv_set or "")
    if ptr is None:
        return i
    _put(ptr, i)


def _m_closest_point(self, point, out=None, space=MSpace.kObject, face_ptr=None, accel=None):
    if isinstance(out, int) and not isinstance(out, bool):
        out, space, face_ptr = None, out, space if isinstance(space, _Ptr) else None
    p, f = _om2.MFnMesh.getClosestPoint(self, point, space)
    if out is None:
        return _to1((p, f))
    _copy(out, p)
    _put(face_ptr, f)


def _m_closest_point_and_normal(self, point, out_p=None, out_n=None, space=MSpace.kObject, face_ptr=None, accel=None):
    p, n, f = _om2.MFnMesh.getClosestPointAndNormal(self, point, space)
    if out_p is None:
        return _to1((p, n, f))
    _copy(out_p, p)
    _copy(out_n, n)
    _put(face_ptr, f)


def _m_closest_normal(self, point, out=None, space=MSpace.kObject, face_ptr=None, accel=None):
    n, f = _om2.MFnMesh.getClosestNormal(self, point, space)
    if out is None:
        return _to1((n, f))
    _copy(out, n)
    _put(face_ptr, f)


def _ids_list(x):
    return None if x is None or (isinstance(x, list) and not x) and False else x


def _v1_ray_args(args):
    """The 1.0 ray calls start with faceIds (None or an array) where 2.0 starts with the space."""
    return len(args) >= 9 and not (isinstance(args[0], int) and not isinstance(args[0], bool))


def _ray_ids(x):
    return list(x) if x else None


def _m_closest_intersection(self, source, direction, *args, **kw):
    # 1.0: (raySource, rayDirection, faceIds, triIds, idsSorted, space, maxParam, testBothDirections, accelParams,
    #       hitPoint, hitRayParam*, hitFace*, hitTriangle*, hitBary1*, hitBary2*, tolerance) -> bool.
    if not _v1_ray_args(args):
        return _to1(_om2.MFnMesh.closestIntersection(self, source, direction, *args, **kw))
    face_ids, tri_ids, sorted_, space, max_param, both, accel = args[:7]
    outs = list(args[7:13])
    tol = args[13] if len(args) > 13 else kw.get("tolerance", 1e-6)
    hp, param, face, tri, b1, b2 = _om2.MFnMesh.closestIntersection(
        self, source, direction, space, max_param, both, _ray_ids(face_ids), _ray_ids(tri_ids), bool(sorted_), accel, tol
    )
    hit = face >= 0
    if hit:
        if outs and outs[0] is not None:
            _copy(outs[0], hp)
        for ptr, v in zip(outs[1:6], (param, face, tri, b1, b2)):
            _put(ptr, v)
    return hit


def _m_all_intersections(self, source, direction, *args, **kw):
    # 1.0: (raySource, rayDirection, faceIds, triIds, idsSorted, space, maxParam, testBothDirections, accelParams,
    #       sortHits, hitPoints, hitRayParams, hitFaces, hitTriangles, hitBary1s, hitBary2s, tolerance) -> bool.
    if not _v1_ray_args(args):
        return _to1(_om2.MFnMesh.allIntersections(self, source, direction, *args, **kw))
    face_ids, tri_ids, sorted_, space, max_param, both, accel, sort_hits = args[:8]
    outs = list(args[8:14])
    tol = args[14] if len(args) > 14 else kw.get("tolerance", 1e-6)
    got = _om2.MFnMesh.allIntersections(
        self, source, direction, space, max_param, both, _ray_ids(face_ids), _ray_ids(tri_ids), bool(sorted_), accel, bool(sort_hits), tol
    )
    for dst, src in zip(outs, got):
        if isinstance(dst, list):
            _arr_fill(dst, src)
    return len(got[0]) > 0


MFnMesh = _v1(
    _om2.MFnMesh,
    {
        "getPoints": _m_get_points,
        "getFloatPoints": _m_get_float_points,
        "getPoint": _m_get_point,
        "getVertices": _m_get_vertices,
        "getPolygonVertices": _m_poly_verts,
        "getEdgeVertices": _m_edge_verts,
        "getTriangles": _m_triangles,
        "getNormals": _m_normals,
        "getVertexNormal": _m_vertex_normal,
        "getVertexNormals": _m_vertex_normals,
        "getFaceVertexNormal": _m_face_vertex_normal,
        "getFaceVertexNormals": _m_face_vertex_normals,
        "getPolygonNormal": _m_poly_normal,
        "getUVs": _m_uvs,
        "getAssignedUVs": _m_assigned_uvs,
        "getUVSetNames": _m_uv_set_names,
        "getCurrentUVSetName": _m_current_uv_set,
        "getPolygonUV": _m_polygon_uv,
        "getPolygonUVid": _m_polygon_uv_id,
        "getClosestPoint": _m_closest_point,
        "getClosestPointAndNormal": _m_closest_point_and_normal,
        "getClosestNormal": _m_closest_normal,
        "closestIntersection": _m_closest_intersection,
        "anyIntersection": _m_closest_intersection,
        "allIntersections": _m_all_intersections,
        "setObject": _status_of(_om2.MFnMesh.setObject),
    },
)
MMeshIsectAccelParams = _v1(_om2.MMeshIsectAccelParams)
MMeshSmoothOptions = _v1(_om2.MMeshSmoothOptions)


def _curve_shape_object(name):
    path = _om2.MSelectionList().add(str(name)).getDagPath(0)
    if path.hasFn(_om2.MFn.kTransform):
        path.extendToShape()
    return path.node()


def _curve_samples(self, count=256, space=MSpace.kObject):
    lo, hi = _om2.MFnNurbsCurve.knotDomain.fget(self)
    step = (hi - lo) / count if count else 0.0
    pts = []
    for i in range(count + 1):
        pts.append(_om2.MFnNurbsCurve.getPointAtParam(self, lo + step * i, space))
    return pts


def _curve_plane_normal(points):
    n = MVector(0.0, 0.0, 0.0)
    for i, p in enumerate(points):
        q = points[(i + 1) % len(points)]
        n = n + MVector(p.y * q.z - p.z * q.y, p.z * q.x - p.x * q.z, p.x * q.y - p.y * q.x)
    return n


def _c_area(self, tolerance=1e-3, status=None):
    pts = _curve_samples(self)
    _put(status, 0)
    return _curve_plane_normal(pts).length() * 0.5


def _c_copy(self, source, parent=None, status=None):
    src = _om2.MFnNurbsCurve(source)
    made = _om2.MFnNurbsCurve.create(self, src.cvPositions(), src.knots(), src.degree, src.form, False, False, parent)
    _put(status, 0)
    return _to1(made)


def _c_create_with_edit_points(self, points, degree, form, is2D=False, rational=False, uniform=False, parent=None, status=None):
    pts = [[p.x, p.y, p.z] for p in points]
    periodic = int(form) == 3
    name = _om2._cmds.curve(ep=pts, d=int(degree), per=periodic)
    name = name[0] if isinstance(name, list) else name
    if parent is not None and not parent.isNull() and parent._kind == "node":
        _om2._cmds.parent(_om2._api("node.info", id=_om2._node_id_named(name))["path"], _om2._api("node.info", id=parent._id)["path"])
    node = _curve_shape_object(name)
    self._obj = node
    _put(status, 0)
    return _to1(node)


def _c_cv(self, index, status=None):
    _om2._fail(status="kNotImplemented", message="The host has no object that stands for a single CV")
    _put(status, 6)
    return MObject()


def _c_cvs(self, start, end, status=None):
    _om2._fail(status="kNotImplemented", message="The host has no object that stands for a CV range")
    _put(status, 6)
    return MObject()


def _c_distance(self, point, space=MSpace.kObject, status=None):
    p, _ = _om2.MFnNurbsCurve.closestPoint(self, point, False, 1e-6, space)
    _put(status, 0)
    return p.distanceTo(MPoint(point))


def _c_derivatives(self, param, pos, d_u, space=MSpace.kObject, d_uu=None):
    h = 1e-4
    lo, hi = _om2.MFnNurbsCurve.knotDomain.fget(self)
    a = max(lo, float(param) - h)
    b = min(hi, float(param) + h)
    step = b - a
    if step <= 0.0:
        step = h
    p0 = _om2.MFnNurbsCurve.getPointAtParam(self, a, space)
    p1 = _om2.MFnNurbsCurve.getPointAtParam(self, (a + b) * 0.5, space)
    p2 = _om2.MFnNurbsCurve.getPointAtParam(self, b, space)
    _copy(pos, p1)
    _copy(d_u, MVector((p2 - p0) / step))
    if d_uu is not None:
        _copy(d_uu, MVector((p2 - p1 * 2.0 + p0) / (step * step * 0.25)))
    return None


def _c_has_history(self, status=None):
    _put(status, 0)
    try:
        history = _om2._cmds.listHistory(_om2.MFnDependencyNode.name(self)) or []
    except Exception:
        return False
    own = _om2.MFnDependencyNode.name(self)
    for name in history:
        if name != own and not str(name).startswith(own):
            return True
    return False


def _c_is_planar(self, plane_normal=None, status=None):
    pts = _curve_samples(self)
    n = _curve_plane_normal(pts)
    length = n.length()
    if length <= 1e-12:
        if plane_normal is not None:
            _copy(plane_normal, MVector(0.0, 0.0, 0.0))
        _put(status, 0)
        return True
    unit = n / length
    if plane_normal is not None:
        _copy(plane_normal, unit)
    p0 = pts[0]
    flat = all(abs(MVector(q.x - p0.x, q.y - p0.y, q.z - p0.z) * unit) <= 1e-3 for q in pts)
    _put(status, 0)
    return flat


def _c_normal(self, param, space=MSpace.kObject, status=None):
    h = 1e-4
    lo, hi = _om2.MFnNurbsCurve.knotDomain.fget(self)
    a = max(lo, float(param) - h)
    b = min(hi, float(param) + h)
    step = b - a
    if step <= 0.0:
        _put(status, 1)
        return MVector(0.0, 0.0, 0.0)
    p0 = _om2.MFnNurbsCurve.getPointAtParam(self, a, space)
    p1 = _om2.MFnNurbsCurve.getPointAtParam(self, (a + b) * 0.5, space)
    p2 = _om2.MFnNurbsCurve.getPointAtParam(self, b, space)
    second = MVector((p2 - p1 * 2.0 + p0) / (step * step * 0.25))
    _put(status, 0)
    if second.length() <= 1e-12:
        return MVector(0.0, 0.0, 0.0)
    return second.normal()


def _c_rebuild(self, spans, degree=3, keepRange=1, endKnots=0, keepEndPoints=True, keepTangents=True, keepControlPoints=False, tolerance=0.01, status=None):
    res = _om2._cmds.rebuildCurve(
        _om2.MFnDependencyNode.name(self), ch=False, spans=int(spans), degree=int(degree), keepRange=int(keepRange),
        endKnots=int(endKnots), keepEndPoints=bool(keepEndPoints), keepTangents=bool(keepTangents),
        keepControlPoints=bool(keepControlPoints), tolerance=float(tolerance), rebuildType=0,
    )
    name = res[0] if isinstance(res, list) else res
    _put(status, 0)
    return _to1(_curve_shape_object(name))


def _c_reverse(self, constructionHistory=False, status=None):
    _om2._cmds.reverseCurve(_om2.MFnDependencyNode.name(self), ch=bool(constructionHistory))
    _put(status, 0)
    return None


def _c_make_multiple_end_knots(self, status=None):
    degree = _om2.MFnNurbsCurve.degree.fget(self)
    _om2._cmds.rebuildCurve(
        _om2.MFnDependencyNode.name(self), ch=False, spans=0, degree=int(degree), keepRange=1, endKnots=1,
        keepEndPoints=True, keepTangents=True, rebuildType=3,
    )
    _put(status, 0)
    return None


def _c_no_knot_edit(self, *args, **kwargs):
    status = kwargs.get("status")
    _om2._fail(status="kNotImplemented", message="The host cannot rewrite a curve's knot vector in place")
    _put(status, 6)
    return None


def _c_get_cvs(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MFnNurbsCurve.cvPositions(self, space))


def _c_get_cv(self, i, pt=None, space=MSpace.kObject):
    if isinstance(pt, int) and not isinstance(pt, bool):
        pt, space = None, pt
    return _out(pt, _om2.MFnNurbsCurve.cvPosition(self, i, space))


def _c_point_at_param(self, param, pt=None, space=MSpace.kObject):
    if isinstance(pt, int) and not isinstance(pt, bool):
        pt, space = None, pt
    return _out(pt, _om2.MFnNurbsCurve.getPointAtParam(self, param, space))


def _c_param_at_point(self, point, ptr=None, *args):
    if isinstance(ptr, _Ptr):
        tol = next((a for a in args if isinstance(a, float)), 0.001)
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), MSpace.kObject)
        _put(ptr, _om2.MFnNurbsCurve.getParamAtPoint(self, point, tol, space))
        return None
    rest = ([ptr] if ptr is not None else []) + list(args)
    return _om2.MFnNurbsCurve.getParamAtPoint(self, point, *rest)


def _c_closest_point(self, point, *args):
    # 1.0: closestPoint(point, double* param=None, tolerance, space) -> MPoint.
    ptr = args[0] if args and (isinstance(args[0], _Ptr) or args[0] is None) else None
    rest = args[1:] if ptr is not None or (args and args[0] is None) else args
    tol = next((a for a in rest if isinstance(a, float)), 0.001)
    space = next((a for a in rest if isinstance(a, int) and not isinstance(a, bool)), MSpace.kObject)
    p, t = _om2.MFnNurbsCurve.closestPoint(self, point, False, tol, space)
    _put(ptr, t)
    return _to1(p) if (ptr is not None or args) else _to1((p, t))


def _c_knots(self, arr=None):
    return _out(arr, _om2.MFnNurbsCurve.knots(self))


MFnNurbsCurve = _v1(
    _om2.MFnNurbsCurve,
    {
        "getCVs": _c_get_cvs,
        "setCVs": lambda self, pts, space=MSpace.kObject: _om2.MFnNurbsCurve.setCVPositions(self, pts, space),
        "getCV": _c_get_cv,
        "setCV": lambda self, i, pt, space=MSpace.kObject: _om2.MFnNurbsCurve.setCVPosition(self, i, pt, space),
        "getPointAtParam": _c_point_at_param,
        "getParamAtPoint": _c_param_at_point,
        "closestPoint": _c_closest_point,
        "getKnots": _c_knots,
        "getKnotDomain": lambda self, a, b: (lambda d: (_put(a, d[0]), _put(b, d[1])))(_om2.MFnNurbsCurve.knotDomain.fget(self)),
        "setObject": _status_of(_om2.MFnNurbsCurve.setObject),
        "area": _c_area,
        "copy": _c_copy,
        "createWithEditPoints": _c_create_with_edit_points,
        "cv": _c_cv,
        "cvs": _c_cvs,
        "distanceToPoint": _c_distance,
        "getDerivativesAtParm": _c_derivatives,
        "hasHistoryOnCreate": _c_has_history,
        "isPlanar": _c_is_planar,
        "makeMultipleEndKnots": _c_make_multiple_end_knots,
        "normal": _c_normal,
        "rebuild": _c_rebuild,
        "removeKnot": _c_no_knot_edit,
        "reverse": _c_reverse,
        "setKnot": _c_no_knot_edit,
        "setKnots": _c_no_knot_edit,
    },
)


def _set_members(self, sel, flatten=False):
    if isinstance(sel, list) or isinstance(sel, _om2.MSelectionList):
        got = _om2.MFnSet.getMembers(self, flatten)
        _om2.MSelectionList.clear(sel)
        _om2.MSelectionList.merge(sel, got)
        return None
    return _to1(_om2.MFnSet.getMembers(self, sel))


MFnSet = _v1(
    _om2.MFnSet,
    {
        "getMembers": _set_members,
        "getUnion": _status_of(_om2.MFnSet.getUnion),
        "getIntersection": _status_of(_om2.MFnSet.getIntersection),
        "setAnnotation": _status_of(_om2.MFnSet.setAnnotation),
    },
)
MFnComponent = _v1(_om2.MFnComponent)


def _sic_elements(self, arr=None):
    return _out(arr, _om2.MFnSingleIndexedComponent.getElements(self))


def _dic_elements(self, a=None, b=None):
    got = _om2.MFnDoubleIndexedComponent.getElements(self)
    if a is None:
        return _to1(got)
    _arr_fill(a, [x[0] for x in got])
    _arr_fill(b, [x[1] for x in got])


def _dic_element(self, i, a=None, b=None):
    got = _om2.MFnDoubleIndexedComponent.getElement(self, i)
    if a is None:
        return got
    _put(a, got[0])
    _put(b, got[1])


def _dic_complete(self, u_out=None, v_out=None):
    u, v = _om2.MFnDoubleIndexedComponent.getCompleteData(self)
    if u_out is None and v_out is None:
        return (u, v)
    _put(u_out, u)
    _put(v_out, v)
    return None


MFnSingleIndexedComponent = _v1(_om2.MFnSingleIndexedComponent, {"getElements": _sic_elements})
MFnDoubleIndexedComponent = _v1(
    _om2.MFnDoubleIndexedComponent,
    {"getElements": _dic_elements, "getElement": _dic_element, "getCompleteData": _dic_complete},
)


class MFnUint64SingleIndexedComponent:
    """A component list of 64-bit indices: its elements, its complete range and the created component object."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, obj=None, status=None):
        self._obj = _om2.MObject()
        if obj is not None:
            self.setObject(obj)
        _st(status)

    @staticmethod
    def className():
        return "MFnUint64SingleIndexedComponent"

    def setObject(self, obj):
        if isinstance(obj, _om2.MDagPath):
            obj = obj.node()
        if not isinstance(obj, _om2.MObject) or obj._kind != "comp":
            _om2._fail()
        self._obj = _om2.MObject(obj)
        return self

    def object(self):
        return _to1(_om2.MObject(self._obj))

    def hasObj(self, obj):
        return True

    def type(self):
        return self._obj.apiType() if not self._obj.isNull() else MFn.kInvalid

    def create(self, compType, status=None):
        made = _om2._component_object(int(compType), [])
        made._state["uint64"] = True
        self._obj = made
        _st(status)
        return _to1(made)

    def addElement(self, element):
        self._obj._comp.append(int(element))
        return MStatus()

    def addElements(self, elements):
        self._obj._comp.extend(int(element) for element in elements)
        return MStatus()

    def element(self, index, status=None):
        i = int(index)
        ids = self._obj._comp
        if i < 0 or i >= len(ids):
            _st(status, MStatus.kFailure)
            return 0
        _st(status)
        return int(ids[i])

    def getElements(self, elements, status=None):
        elements[:] = list(self._obj._comp)
        _st(status)
        return MStatus()

    def setCompleteData(self, numElements):
        self._obj._comp = list(range(int(numElements)))
        return MStatus()

    def getCompleteData(self, numElements=None, status=None):
        count = len(self._obj._comp)
        _st(status)
        if numElements is None:
            return count
        _put(numElements, count)
        return MStatus()


def _tic_elements(self, s_out=None, t_out=None, u_out=None):
    got = _om2.MFnTripleIndexedComponent.getElements(self)
    if s_out is None:
        return _to1(got)
    _arr_fill(s_out, got[0])
    _arr_fill(t_out, got[1])
    _arr_fill(u_out, got[2])


def _tic_element(self, i, s_out=None, t_out=None, u_out=None):
    got = _om2.MFnTripleIndexedComponent.getElement(self, i)
    if s_out is None:
        return got
    _put(s_out, got[0])
    _put(t_out, got[1])
    _put(u_out, got[2])


def _tic_complete(self, s_out=None, t_out=None, u_out=None):
    s, t, u = _om2.MFnTripleIndexedComponent.getCompleteData(self)
    if s_out is None and t_out is None and u_out is None:
        return (s, t, u)
    _put(s_out, s)
    _put(t_out, t)
    _put(u_out, u)
    return None


MFnTripleIndexedComponent = _v1(
    _om2.MFnTripleIndexedComponent,
    {"getElements": _tic_elements, "getElement": _tic_element, "getCompleteData": _tic_complete},
)
MFnAttribute = _v1(_om2.MFnAttribute)


def _light_child_name(o):
    """The name of a child attribute given to MFnLightDataAttribute.create."""
    if isinstance(o, _om2.MObject) and o._kind == "attr":
        a = o._attr
        return a["name"] if isinstance(a, dict) else str(a)
    if isinstance(o, str):
        return o
    return ""


def _light_defaults(self):
    """The default light data kept with the attribute: direction, colour, the three flags and the two fractions."""
    spec = _om2.MFnAttribute._spec(self)
    d = spec.get("lightDefault")
    if d is None:
        d = {
            "direction": [0.0, 0.0, -1.0],
            "intensity": [1.0, 1.0, 1.0],
            "ambient": False,
            "diffuse": True,
            "specular": True,
            "shadowFraction": 1.0,
            "preShadowIntensity": 1.0,
            "blindData": 0,
        }
        spec["lightDefault"] = d
    return d


class MFnLightDataAttribute(_om2.MFnAttribute):
    """The data attribute a light's channels travel in: the eight child attributes and the default light they carry."""

    def type(self):
        return MFn.kLightDataAttribute

    def create(self, fullName, briefName, direction, intensity, ambient, diffuse, specular, shadowFraction, preShadowIntensity, blindData, status=None):
        kids = [direction, intensity, ambient, diffuse, specular, shadowFraction, preShadowIntensity, blindData]
        spec = {
            "name": str(fullName),
            "short": str(briefName),
            "type": "data",
            "dataType": "lightData",
            "children": [_light_child_name(o) for o in kids],
            "lightChildren": kids,
        }
        o = _om2.MObject()
        o._kind, o._attr, o._fn = "attr", spec, MFn.kLightDataAttribute
        self._obj = o
        _st(status)
        return MObject(o)

    def getDefault(self, *outs):
        """Writes the default direction, intensity colour, ambient/diffuse/specular flags, shadow fractions and the
        blind-data handle in the reference's order; a missing out argument is left alone."""
        d = _light_defaults(self)
        vals = list(d["direction"]) + list(d["intensity"]) + [d["ambient"], d["diffuse"], d["specular"], d["shadowFraction"], d["preShadowIntensity"], d["blindData"]]
        for out, v in zip(outs, vals):
            if out is not None:
                _put(out, 1 if v is True else 0 if v is False else v)
        return None

    def setDefault(self, defDirectionX, defDirectionY, defDirectionZ, defIntensityR, defIntensityG, defIntensityB, defAmbient, defDiffuse, defSpecular, defShadowFraction, defPreShadowIntensity, defBlindData=None):
        d = _light_defaults(self)
        d["direction"] = [float(defDirectionX), float(defDirectionY), float(defDirectionZ)]
        d["intensity"] = [float(defIntensityR), float(defIntensityG), float(defIntensityB)]
        d["ambient"] = bool(defAmbient)
        d["diffuse"] = bool(defDiffuse)
        d["specular"] = bool(defSpecular)
        d["shadowFraction"] = float(defShadowFraction)
        d["preShadowIntensity"] = float(defPreShadowIntensity)
        d["blindData"] = defBlindData
        return None

    def child(self, index, status=None):
        """The child attribute at an index, in the order create was given them."""
        spec = _om2.MFnAttribute._spec(self)
        kids = spec.get("lightChildren") or []
        i = int(index)
        if i < 0 or i >= len(kids):
            _st(status, MStatus.kInvalidParameter)
            _fail(message="(kInvalidParameter): No light data child at index %d" % i)
        _st(status)
        return MObject(kids[i])


def _na_child(self, index, ret=None):
    spec = _om2.MFnNumericAttribute._spec(self)
    kids = spec.get("children") or []
    i = int(index)
    if i < 0 or i >= len(kids):
        _fail(message="No numeric child at index %d" % i)
    child = dict(kids[i]) if isinstance(kids[i], dict) else {"name": str(kids[i]), "short": "", "type": "float"}
    o = MObject()
    o._kind, o._fn, o._attr = "attr", MFn.kNumericAttribute, child
    return o


def _na_create_addr(self, longName, shortName, defaultValue=None, ret=None):
    o = MObject()
    o._kind = "attr"
    o._fn = MFn.kNumericAttribute
    o._attr = {
        "name": str(longName), "short": str(shortName), "type": "double", "default": 0.0,
        "numeric": _om2.MFnNumericData.kAddr,
    }
    self._obj = o
    return MObject(o)


def _na_unit_type(self, ret=None):
    spec = _om2.MFnNumericAttribute._spec(self)
    if "numeric" in spec:
        return spec["numeric"]
    t = spec.get("type")
    if t == "vec3":
        return _om2.MFnNumericData.k3Float
    if t == "bool":
        return _om2.MFnNumericData.kBoolean
    if t == "int":
        return _om2.MFnNumericData.kLong
    return _om2.MFnNumericData.kDouble


def _na_default(self, *ptrs):
    spec = _om2.MFnNumericAttribute._spec(self)
    d = spec.get("default", 0)
    vals = list(d) if isinstance(d, (list, tuple)) else [d]
    for i, p in enumerate(ptrs):
        _put(p, vals[i] if i < len(vals) else 0)
    return MStatus(MStatus.kSuccess)


def _na_get_soft(self, key, ptr):
    _put(ptr, float(_om2.MFnNumericAttribute._spec(self).get(key, 0.0)))
    return MStatus(MStatus.kSuccess)


def _na_create(self, longName, shortName, *args):
    if args and isinstance(args[0], MObject):
        kids = []
        for child in args:
            if child is None or child.isNull():
                continue
            kids.append(dict(child._attr) if isinstance(child._attr, dict) else {"name": str(child._attr), "short": "", "type": "float"})
        o = MObject()
        o._kind, o._fn = "attr", MFn.kCompoundAttribute
        o._attr = {"name": str(longName), "short": str(shortName), "type": "compound", "default": None, "children": kids}
        self._obj = o
        return MObject(o)
    return _to1(_om2.MFnNumericAttribute.create(self, longName, shortName, *args))


MFnNumericAttribute = _v1(
    _om2.MFnNumericAttribute,
    {
        "create": _na_create,
        "createAddr": _na_create_addr,
        "child": _na_child,
        "unitType": _na_unit_type,
        "getDefault": _na_default,
        "getSoftMin": lambda self, ptr, ret=None: _na_get_soft(self, "softMin", ptr),
        "getSoftMax": lambda self, ptr, ret=None: _na_get_soft(self, "softMax", ptr),
        "hasSoftMin": lambda self, ret=None: "softMin" in _om2.MFnNumericAttribute._spec(self),
        "hasSoftMax": lambda self, ret=None: "softMax" in _om2.MFnNumericAttribute._spec(self),
    },
)
def _ua_out_value(self, value, out):
    """Puts a unit attribute's value into a pointer or the unit value the reference's overloads take."""
    kind = _om2.MFnUnitAttribute.unitType(self)
    if isinstance(out, _Ptr):
        _put(out, value)
        return
    if isinstance(out, _om2.MAngle):
        if kind != _om2.MFnUnitAttribute.kAngle:
            _om2._fail(status="kInvalidParameter", message="Unknown type")
        out._value = float(value)
        out._unit = _om2.MAngle._internal
        return
    if isinstance(out, _om2.MDistance):
        if kind != _om2.MFnUnitAttribute.kDistance:
            _om2._fail(status="kInvalidParameter", message="Unknown type")
        out._value = float(value)
        out._unit = _om2.MDistance.internalUnit()
        return
    if isinstance(out, _om2.MTime):
        if kind != _om2.MFnUnitAttribute.kTime:
            _om2._fail(status="kInvalidParameter", message="Unknown type")
        _put_time(out, value)


def _ua_default(self, *outs):
    value = _om2.MFnUnitAttribute.getDefault(self)
    for out in outs:
        _ua_out_value(self, value, out)
    return MStatus(MStatus.kSuccess)


def _ua_soft(self, name, out, ret=None):
    value = getattr(_om2.MFnUnitAttribute, name)(self)
    _ua_out_value(self, value, out)
    return MStatus(MStatus.kSuccess)


MFnUnitAttribute = _v1(
    _om2.MFnUnitAttribute,
    {
        "getDefault": _ua_default,
        "getSoftMin": lambda self, ptr, ret=None: _ua_soft(self, "getSoftMin", ptr),
        "getSoftMax": lambda self, ptr, ret=None: _ua_soft(self, "getSoftMax", ptr),
        "hasSoftMin": lambda self, ret=None: _om2.MFnUnitAttribute.hasSoftMin(self),
        "hasSoftMax": lambda self, ret=None: _om2.MFnUnitAttribute.hasSoftMax(self),
    },
)
MFnTypedAttribute = _v1(_om2.MFnTypedAttribute)
MFnEnumAttribute = _v1(_om2.MFnEnumAttribute)
MFnCompoundAttribute = _v1(_om2.MFnCompoundAttribute)


def _ma_default(self, out=None, ret=None):
    # The 1.0 class spells the property as a call, so read the property's getter directly.
    m = _om2.MFnMatrixAttribute.default.fget(self)
    if out is None:
        return _to1(m)
    _copy(out, _om2.MFloatMatrix(m) if isinstance(out, _om2.MFloatMatrix) else m)
    return MStatus(MStatus.kSuccess)


MFnMatrixAttribute = _v1(_om2.MFnMatrixAttribute, {"getDefault": _ma_default})
MFnMessageAttribute = _v1(_om2.MFnMessageAttribute)
MFnGenericAttribute = _v1(_om2.MFnGenericAttribute)
MFnData = _v1(_om2.MFnData)
MFnNurbsCurveData = _v1(_om2.MFnNurbsCurveData)
MFnSubdData = _v1(_om2.MFnSubdData)
MFnFalloffData = _v1(_om2.MFnFalloffData)
MFnToolContext = _v1(_om2.MFnToolContext)
MFnDoubleArrayData = _v1(_om2.MFnDoubleArrayData, {"set": _status_of(_om2.MFnDoubleArrayData.set), "copyTo": _status_of(_om2.MFnDoubleArrayData.copyTo)})
MFnIntArrayData = _v1(_om2.MFnIntArrayData)
MFnPointArrayData = _v1(_om2.MFnPointArrayData, {"set": _status_of(_om2.MFnPointArrayData.set), "copyTo": _status_of(_om2.MFnPointArrayData.copyTo)})
MFnSphereData = _v1(_om2.MFnSphereData)
MFnComponentListData = _v1(
    _om2.MFnComponentListData,
    {
        "add": _status_of(_om2.MFnComponentListData.add),
        "remove": _status_of(_om2.MFnComponentListData.remove),
        "clear": _status_of(_om2.MFnComponentListData.clear),
    },
)


class _FnArrayData:
    """A data object holding an integer array: created empty or from an array, read and written in place."""

    _fn = MFn.kData
    _array_type = MIntArray

    def __init__(self, obj=None, status=None):
        self._obj = _om2.MObject()
        if obj is not None:
            self.setObject(obj)
        _st(status)

    @classmethod
    def className(cls):
        return cls.__name__

    def setObject(self, obj):
        if isinstance(obj, _om2.MDagPath):
            obj = obj.node()
        if not isinstance(obj, _om2.MObject) or not obj.hasFn(self._fn):
            _om2._fail()
        self._obj = _om2.MObject(obj)
        return self

    def object(self):
        return _to1(_om2.MObject(self._obj))

    def hasObj(self, obj):
        return True

    def type(self):
        return self._fn if not self._obj.isNull() else MFn.kInvalid

    def _items(self):
        if self._obj.isNull():
            return []
        if self._obj._data is None:
            self._obj._data = []
        return self._obj._data

    def _cast(self, value):
        return int(value)

    def length(self, status=None):
        count = len(self._items())
        _st(status, MStatus.kFailure if self._obj.isNull() else MStatus.kSuccess)
        return count

    def __len__(self):
        return len(self._items())

    def __getitem__(self, index):
        return self._items()[index]

    def __setitem__(self, index, value):
        self._items()[index] = self._cast(value)

    def array(self, status=None):
        got = self._array_type([self._cast(value) for value in self._items()])
        _st(status, MStatus.kFailure if self._obj.isNull() else MStatus.kSuccess)
        return got

    def copyTo(self, out, status=None):
        out[:] = [self._cast(value) for value in self._items()]
        failed = self._obj.isNull()
        _st(status, MStatus.kFailure if failed else MStatus.kSuccess)
        return MStatus(MStatus.kFailure if failed else MStatus.kSuccess)

    def set(self, first, second=None, status=None):
        if self._obj.isNull():
            _st(status, MStatus.kFailure)
            return MStatus(MStatus.kFailure)
        if second is None:
            self._items()[:] = [self._cast(value) for value in first]
            _st(status)
            return MStatus()
        items = self._items()
        index = int(second)
        if index < 0 or index >= len(items):
            _st(status, MStatus.kFailure)
            return MStatus(MStatus.kFailure)
        items[index] = self._cast(first)
        _st(status)
        return MStatus()

    def create(self, data=None, status=None):
        values = [] if data is None else [self._cast(value) for value in data]
        made = _om2.MObject()
        made._kind = "data"
        made._fn = self._fn
        made._data = values
        made._state = {}
        self._obj = made
        _st(status)
        return _to1(made)


class MFnUintArrayData(_FnArrayData):
    """The unsigned int array data function set: 32-bit elements, an MUintArray and kUintArrayData."""

    _fn = MFn.kUintArrayData
    _array_type = MUintArray

    def _cast(self, value):
        return int(value) & 0xFFFFFFFF


class MFnIntArrayData(_FnArrayData):
    """The int array data function set: 32-bit elements, an MIntArray and the kIntArrayData data object."""

    _fn = MFn.kIntArrayData
    _array_type = MIntArray




def _adata_set(self, element, index=None):
    """1.0's set: a whole array, or one element at an index."""
    if index is None:
        _om2._MFnArrayData.set(self, element)
    else:
        items = _om2._MFnArrayData._items(self)
        i = int(index)
        if i < 0 or i >= len(items):
            _fail(message="(kInvalidParameter): index is outside the array")
        items[i] = _om2._MFnArrayData._item(self, element)
    return MStatus(MStatus.kSuccess)


def _adata_length(self, ret=None):
    return _om2._MFnArrayData.length(self)


def _adata_array(self, ret=None):
    return _to1(_om2._MFnArrayData.array(self))


def _adata_copy_to(self, out, ret=None):
    _arr_fill(out, _om2._MFnArrayData._items(self))
    return MStatus(MStatus.kSuccess)


def _adata_create(self, array=None, ret=None):
    if isinstance(array, _Ptr) and ret is None:
        ret, array = array, None
    made = _om2._MFnArrayData.create(self, array)
    _put(ret, 0)
    return _to1(made)


def _adata_getitem(self, i):
    return _to1(_om2._MFnArrayData._items(self)[i])


def _adata_setitem(self, i, value):
    _om2._MFnArrayData._items(self)[i] = _om2._MFnArrayData._item(self, value)


_ADATA_1 = {
    "set": _adata_set,
    "length": _adata_length,
    "array": _adata_array,
    "copyTo": _adata_copy_to,
    "create": _adata_create,
    "__getitem__": _adata_getitem,
    "__setitem__": _adata_setitem,
}


MFnFloatVectorArrayData = _v1(_om2.MFnFloatVectorArrayData, _ADATA_1)
MFnUInt64ArrayData = _v1(_om2.MFnUInt64ArrayData, _ADATA_1)
MFnFloatArrayData = _v1(_om2.MFnFloatArrayData)
MUserData = _v1(_om2.MUserData)
MWeight = _om2.MWeight


def _nd_values(self):
    got = _om2.MFnNumericData.getData(self)
    return list(got) if isinstance(got, (list, tuple)) else [got]


def _nd_get_data(self, *ptrs):
    got = _nd_values(self)
    if not ptrs:
        return got
    for p, v in zip(ptrs, got):
        _put(p, v)


def _nd_create(self, dataType, ret=None):
    made = _om2.MFnNumericData.create(self, int(dataType))
    made._comp = int(dataType)
    self._obj = made
    return _to1(made)


def _nd_numeric_type(self, ret=None):
    kind = self._obj._comp
    if kind is not None:
        return int(kind)
    vals = _nd_values(self)
    first = vals[0] if vals else 0.0
    if isinstance(first, bool):
        return _om2.MFnNumericData.kBoolean
    if isinstance(first, int):
        return {1: _om2.MFnNumericData.kLong, 2: _om2.MFnNumericData.k2Long, 3: _om2.MFnNumericData.k3Long}.get(len(vals), _om2.MFnNumericData.kLong)
    return {1: _om2.MFnNumericData.kDouble, 2: _om2.MFnNumericData.k2Double, 3: _om2.MFnNumericData.k3Double, 4: _om2.MFnNumericData.k4Double}.get(len(vals), _om2.MFnNumericData.kDouble)


def _nd_getn(self, want, ptrs):
    vals = _nd_values(self)
    for i, p in enumerate(ptrs):
        _put(p, vals[i] if i < len(vals) else 0)
    return MStatus(MStatus.kSuccess)


def _nd_setn(self, values):
    self._obj._data = list(values)
    return MStatus(MStatus.kSuccess)


def _nd_get2(self, a, b, ret=None): return _nd_getn(self, 2, (a, b))
def _nd_get3(self, a, b, c): return _nd_getn(self, 3, (a, b, c))
def _nd_get4(self, a, b, c, d): return _nd_getn(self, 4, (a, b, c, d))
def _nd_set2i(self, a, b, ret=None): return _nd_setn(self, (int(a), int(b)))
def _nd_set3i(self, a, b, c, ret=None): return _nd_setn(self, (int(a), int(b), int(c)))
def _nd_set2f(self, a, b, ret=None): return _nd_setn(self, (float(a), float(b)))
def _nd_set3f(self, a, b, c, ret=None): return _nd_setn(self, (float(a), float(b), float(c)))
def _nd_set4(self, a, b, c, d, ret=None): return _nd_setn(self, (float(a), float(b), float(c), float(d)))


MFnNumericData = _v1(
    _om2.MFnNumericData,
    {
        "getData": _nd_get_data,
        "create": _nd_create,
        "numericType": _nd_numeric_type,
        "getData2Short": _nd_get2,
        "getData2Int": _nd_get2,
        "getData2Float": _nd_get2,
        "getData2Double": _nd_get2,
        "getData3Short": _nd_get3,
        "getData3Int": _nd_get3,
        "getData3Float": _nd_get3,
        "getData3Double": _nd_get3,
        "getData4Double": _nd_get4,
        "setData2Short": _nd_set2i,
        "setData2Int": _nd_set2i,
        "setData2Float": _nd_set2f,
        "setData2Double": _nd_set2f,
        "setData3Short": _nd_set3i,
        "setData3Int": _nd_set3i,
        "setData3Float": _nd_set3f,
        "setData3Double": _nd_set3f,
        "setData4Double": _nd_set4,
    },
)
MFnMatrixData = _v1(_om2.MFnMatrixData)
MFnStringData = _v1(_om2.MFnStringData)
MFnStringArrayData = _v1(_om2.MFnStringArrayData)


class MFnNurbsSurfaceData(MFnGeometryData):
    """NURBS-surface geometry as a value.

    The host has no nurbsSurfaceData channel on a node, so create() makes a data object held by the Python API for the
    session and the geometric calls inherited from MFnGeometryData work on that value.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, obj=None, status=None):
        MFnGeometryData.__init__(self)
        if obj is not None:
            self.setObject(obj)
        _ns_status(status)

    def _check(self, obj):
        if not isinstance(obj, _om2.MObject):
            _fail()
        if obj._kind == "data" and obj._fn == _om2.MFn.kNurbsSurfaceData:
            return
        _fail(message="(kInvalidParameter): Object is not NURBS surface data")

    def type(self):
        return MFn.kNurbsSurfaceData

    def create(self, status=None):
        _ns_status(status)
        o = MObject()
        o._kind, o._fn = "data", _om2.MFn.kNurbsSurfaceData
        self._obj = o
        return MObject(o)

    @staticmethod
    def className():
        return "MFnNurbsSurfaceData"


class MFnLatticeData(MFnGeometryData):
    """Lattice geometry as a value.

    The host has no latticeData channel on a node, so create() makes a data object held by the Python API for the
    session. It carries no lattice geometry, so lattice() answers the null object.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, obj=None, status=None):
        MFnGeometryData.__init__(self)
        if obj is not None:
            self.setObject(obj)
        _ns_status(status)

    def _check(self, obj):
        if not isinstance(obj, _om2.MObject):
            _fail()
        if obj._kind == "data" and obj._fn == _om2.MFn.kLatticeData:
            return
        _fail(message="(kInvalidParameter): Object is not lattice data")

    def type(self):
        return MFn.kLatticeData

    def create(self, status=None):
        _ns_status(status)
        o = MObject()
        o._kind, o._fn, o._data = "data", _om2.MFn.kLatticeData, None
        self._obj = o
        return MObject(o)

    def lattice(self, status=None):
        _ns_status(status)
        self._check(self._obj)
        held = getattr(self._obj, "_data", None)
        if isinstance(held, _om2.MObject) and not held.isNull():
            return held
        return MObject()

    @staticmethod
    def className():
        return "MFnLatticeData"


class MFnArrayAttrsData(MFnData):
    """The named vector, double, int and string arrays of a dynamics array-attrs value."""

    kVectorArray = 1
    kDoubleArray = 2
    kIntArray = 3
    kStringArray = 4

    def __init__(self, obj=None, ret=None):
        self._obj = MObject()
        self._path = None
        if obj is not None:
            self.setObject(obj)

    @staticmethod
    def className():
        return "MFnArrayAttrsData"

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            obj = obj.node()
        if not isinstance(obj, MObject):
            _fail()
        self._check(obj)
        self._obj = MObject(obj)
        return self

    def object(self):
        return MObject(self._obj)

    def type(self):
        return getattr(MFn, "kDynArrayAttrsData", MFn.kBase)

    def create(self, ret=None):
        o = MObject()
        o._kind, o._fn, o._data = "data", MFn.kDynArrayAttrsData, {}
        self._obj = o
        return MObject(o)

    def _check(self, obj):
        if obj._kind != "data" or obj._fn != MFn.kDynArrayAttrsData:
            _fail()

    def _items(self):
        return self._obj._data

    def clear(self):
        self._items().clear()
        return MStatus(MStatus.kSuccess)

    def count(self):
        return len(self._items())

    def list(self, ret=None):
        out = MStringArray()
        for name in sorted(self._items()):
            out.append(name)
        return out

    def checkArrayExist(self, attrName, arrayType=None, ret=None):
        arr = self._items().get(str(attrName))
        if arr is None:
            return False
        kind = {
            MVectorArray: MFnArrayAttrsData.kVectorArray,
            MDoubleArray: MFnArrayAttrsData.kDoubleArray,
            MIntArray: MFnArrayAttrsData.kIntArray,
            MStringArray: MFnArrayAttrsData.kStringArray,
        }.get(type(arr), 0)
        for base, value in ((_om2.MVectorArray, 1), (_om2.MDoubleArray, 2), (_om2.MIntArray, 3), (_om2.MStringArray, 4)):
            if isinstance(arr, base):
                kind = value
        if isinstance(arrayType, _Ptr):
            _put(arrayType, kind)
        return True

    def _array(self, attrName, cls):
        items = self._items()
        name = str(attrName)
        if name not in items or not isinstance(items[name], cls):
            items[name] = cls()
        return items[name]

    def vectorArray(self, attrName, ret=None):
        return self._array(attrName, MVectorArray)

    def doubleArray(self, attrName, ret=None):
        return self._array(attrName, MDoubleArray)

    def intArray(self, attrName, ret=None):
        return self._array(attrName, MIntArray)

    def stringArray(self, attrName, ret=None):
        return self._array(attrName, MStringArray)

    def getVectorData(self, attrName, ret=None):
        return self.vectorArray(attrName)

    def getDoubleData(self, attrName, ret=None):
        return self.doubleArray(attrName)

    def getIntData(self, attrName, ret=None):
        return self.intArray(attrName)

    def getStringData(self, attrName, ret=None):
        return self.stringArray(attrName)

# ---------------------------------------------------------------------------------------------------------------------
# Iterators


def _it_set_index(base):
    def set_index(self, i, prev=None):
        p = base.setIndex(self, i)
        if prev is None:
            return p
        _put(prev, p)

    return set_index


def _it_ints(base, name):
    f = getattr(base, name)

    def call(self, arr=None):
        return _out(arr, f(self))

    return call


def _it_count(base, name):
    f = getattr(base, name)

    def call(self, ptr=None):
        n = f(self)
        if ptr is None:
            return n
        _put(ptr, n)

    return call


def _iv_normal(self, out=None, *args):
    if out is None or isinstance(out, int) and not isinstance(out, bool):
        return _to1(_om2.MItMeshVertex.getNormal(self, *([out] if out is not None else []) + list(args)))
    space = _space_of(*args)
    return _out(out, _om2.MItMeshVertex.getNormal(self, space))


def _iv_normals(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MItMeshVertex.getNormals(self, space))


def _iv_normal_indices(self, arr=None):
    return _out(arr, _om2.MItMeshVertex.getNormalIndices(self))


def _iv_colors(self, arr=None, colorSetName=None):
    return _out(arr, _om2.MItMeshVertex.getColors(self, colorSetName))


def _iv_color_indices(self, arr=None, colorSetName=None):
    return _out(arr, _om2.MItMeshVertex.getColorIndices(self, colorSetName))


def _iv_uv_indices(self, arr=None, uvSet=""):
    return _out(arr, _om2.MItMeshVertex.getUVIndices(self, uvSet))


def _iv_opposite(self, a, b=None):
    if b is None:
        return _om2.MItMeshVertex.getOppositeVertex(self, a)
    _put(a, _om2.MItMeshVertex.getOppositeVertex(self, b))


def _iv_set_uv(self, *args):
    return _om2.MItMeshVertex.setUV(self, *args)


def _iv_set_uvs(self, *args):
    return _om2.MItMeshVertex.setUVs(self, *args)


def _iv_uv(self, *args):
    # 1.0: getUV(float2 ptr, uvSet=None).
    if args and isinstance(args[0], _Ptr):
        uv = _om2.MItMeshVertex.getUV(self, *args[1:])
        _put(args[0], uv[0], uv[1])
        return None
    return _om2.MItMeshVertex.getUV(self, *args)


def _iv_uvs(self, *args):
    if len(args) >= 2 and isinstance(args[0], list):
        got = _om2.MItMeshVertex.getUVs(self, args[3] if len(args) > 3 and args[3] else "")
        for dst, src in zip(args[:3], got):
            _arr_fill(dst, src)
        return None
    return _to1(_om2.MItMeshVertex.getUVs(self, *args))


MItMeshVertex = _v1(
    _om2.MItMeshVertex,
    {
        "setIndex": _it_set_index(_om2.MItMeshVertex),
        "getConnectedVertices": _it_ints(_om2.MItMeshVertex, "getConnectedVertices"),
        "getConnectedFaces": _it_ints(_om2.MItMeshVertex, "getConnectedFaces"),
        "getConnectedEdges": _it_ints(_om2.MItMeshVertex, "getConnectedEdges"),
        "numConnectedEdges": _it_count(_om2.MItMeshVertex, "numConnectedEdges"),
        "numConnectedFaces": _it_count(_om2.MItMeshVertex, "numConnectedFaces"),
        "numUVs": _it_count(_om2.MItMeshVertex, "numUVs"),
        "getNormal": _iv_normal,
        "getNormals": _iv_normals,
        "getNormalIndices": _iv_normal_indices,
        "getColors": _iv_colors,
        "getColorIndices": _iv_color_indices,
        "getUVIndices": _iv_uv_indices,
        "getOppositeVertex": _iv_opposite,
        "setUV": _iv_set_uv,
        "setUVs": _iv_set_uvs,
        "getUV": _iv_uv,
        "getUVs": _iv_uvs,
    },
)


def _ip_normal(self, out=None, *args):
    if out is None or isinstance(out, int) and not isinstance(out, bool):
        return _to1(_om2.MItMeshPolygon.getNormal(self, *([out] if out is not None else []) + list(args)))
    return _out(out, _om2.MItMeshPolygon.getNormal(self, _space_of(*args)))


def _ip_points(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MItMeshPolygon.getPoints(self, space))


def _ip_normals(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MItMeshPolygon.getNormals(self, space))


def _ip_area(self, ptr=None, space=MSpace.kObject):
    if isinstance(ptr, int) and not isinstance(ptr, bool):
        ptr, space = None, ptr
    a = _om2.MItMeshPolygon.getArea(self, space)
    if ptr is None:
        return a
    _put(ptr, a)


def _ip_triangles(self, pts=None, ids=None, space=MSpace.kObject):
    if isinstance(pts, int) and not isinstance(pts, bool):
        pts, space = None, pts
    p, v = _om2.MItMeshPolygon.getTriangles(self, space)
    if pts is None:
        return _to1((p, v))
    _arr_fill(pts, p)
    _arr_fill(ids, v)


def _ip_uv(self, which, *args):
    if args and isinstance(args[0], _Ptr):
        uv = _om2.MItMeshPolygon.getUV(self, which, *args[1:])
        _put(args[0], uv[0], uv[1])
        return None
    return _om2.MItMeshPolygon.getUV(self, which, *args)


def _ip_uvs(self, *args):
    if len(args) >= 2 and isinstance(args[0], list):
        u, v = _om2.MItMeshPolygon.getUVs(self, args[2] if len(args) > 2 and args[2] else "")
        _arr_fill(args[0], u)
        _arr_fill(args[1], v)
        return None
    return _to1(_om2.MItMeshPolygon.getUVs(self, *args))


def _ip_uv_index(self, which, *args):
    if args and isinstance(args[0], _Ptr):
        _put(args[0], _om2.MItMeshPolygon.getUVIndex(self, which, *args[1:]))
        return None
    return _om2.MItMeshPolygon.getUVIndex(self, which, *args)


def _ip_connected_to_edge(self, index):
    """1.0 predicate; the 2.0 call returns the whole list of connected edges."""
    return index in _om2.MItMeshPolygon.connectedEdges(self)


def _ip_connected_to_face(self, index):
    """1.0 predicate; the 2.0 call returns the whole list of connected faces."""
    return index in _om2.MItMeshPolygon.connectedFaces(self)


def _ip_connected_to_vertex(self, index):
    """1.0 predicate; the 2.0 call returns the whole list of connected vertices."""
    return index in _om2.MItMeshPolygon.connectedVertices(self)


def _ip_color(self, *args):
    if args and isinstance(args[0], _om2.MColor):
        _copy(args[0], _om2.MItMeshPolygon.getColor(self, *args[1:]))
        return None
    return _to1(_om2.MItMeshPolygon.getColor(self, *args))


def _ip_colors(self, colors=None, colorSetName=None):
    if isinstance(colors, str) and colorSetName is None:
        colors, colorSetName = None, colors
    return _out(colors, _om2.MItMeshPolygon.getColors(self, colorSetName))


def _ip_num_colors(self, ptr=None, colorSetName=None):
    if isinstance(ptr, str) and colorSetName is None:
        ptr, colorSetName = None, ptr
    n = _om2.MItMeshPolygon.numColors(self, colorSetName)
    if ptr is None:
        return n
    _put(ptr, n)


def _ip_color_index(self, vertexIndex, ptr=None, colorSetName=None):
    n = _om2.MItMeshPolygon.getColorIndex(self, vertexIndex, colorSetName)
    if ptr is None:
        return n
    _put(ptr, n)


def _ip_color_indices(self, colors=None, colorSetName=None):
    if isinstance(colors, str) and colorSetName is None:
        colors, colorSetName = None, colors
    return _out(colors, _om2.MItMeshPolygon.getColorIndices(self, colorSetName))


def _ip_uv_set_names(self, names=None):
    return _out(names, _om2.MItMeshPolygon.getUVSetNames(self))


def _ip_uv_area(self, ptr=None, uvSet=None):
    if isinstance(ptr, str) and uvSet is None:
        ptr, uvSet = None, ptr
    a = _om2.MItMeshPolygon.getUVArea(self, uvSet)
    if ptr is None:
        return a
    _put(ptr, a)


def _ip_uv_at_point(self, point, *args):
    if args and isinstance(args[0], _Ptr):
        space = _space_of(*args[1:])
        uv_set = next((a for a in args[1:] if isinstance(a, str)), None)
        u, v = _om2.MItMeshPolygon.getUVAtPoint(self, point, space, uv_set)
        _put(args[0], u, v)
        return None
    return _to1(_om2.MItMeshPolygon.getUVAtPoint(self, point, *args))


def _ip_point_at_uv(self, point, *args):
    if args and isinstance(args[0], _Ptr):
        rest = args[1:]
        space = _space_of(*rest)
        uv_set = next((a for a in rest if isinstance(a, str)), None)
        tolerance = next((a for a in rest if isinstance(a, float)), 0.0)
        _copy(point, _om2.MItMeshPolygon.getPointAtUV(self, args[0], space, uv_set, tolerance))
        return None
    return _to1(_om2.MItMeshPolygon.getPointAtUV(self, *args))


def _ip_axis_at_uv(self, normal, u_tangent, v_tangent, uv, *args):
    space = _space_of(*args)
    uv_set = next((a for a in args if isinstance(a, str)), None)
    tolerance = next((a for a in args if isinstance(a, float)), 0.0)
    n, u, v = _om2.MItMeshPolygon.getAxisAtUV(self, uv, space, uv_set, tolerance)
    _copy(normal, n)
    _copy(u_tangent, u)
    _copy(v_tangent, v)
    return None


MItMeshPolygon = _v1(
    _om2.MItMeshPolygon,
    {
        "setIndex": _it_set_index(_om2.MItMeshPolygon),
        "getVertices": _it_ints(_om2.MItMeshPolygon, "getVertices"),
        "getEdges": _it_ints(_om2.MItMeshPolygon, "getEdges"),
        "getConnectedFaces": _it_ints(_om2.MItMeshPolygon, "getConnectedFaces"),
        "getConnectedEdges": _it_ints(_om2.MItMeshPolygon, "getConnectedEdges"),
        "getConnectedVertices": _it_ints(_om2.MItMeshPolygon, "getConnectedVertices"),
        "numTriangles": _it_count(_om2.MItMeshPolygon, "numTriangles"),
        "numConnectedFaces": _it_count(_om2.MItMeshPolygon, "numConnectedFaces"),
        "numConnectedEdges": _it_count(_om2.MItMeshPolygon, "numConnectedEdges"),
        "numUVs": _it_count(_om2.MItMeshPolygon, "numUVs"),
        "getNormal": _ip_normal,
        "getNormals": _ip_normals,
        "getPoints": _ip_points,
        "getArea": _ip_area,
        "getTriangles": _ip_triangles,
        "getUV": _ip_uv,
        "getUVs": _ip_uvs,
        "getUVIndex": _ip_uv_index,
        "isConnectedToEdge": _ip_connected_to_edge,
        "isConnectedToFace": _ip_connected_to_face,
        "isConnectedToVertex": _ip_connected_to_vertex,
        "getColor": _ip_color,
        "getColors": _ip_colors,
        "numColors": _ip_num_colors,
        "getColorIndex": _ip_color_index,
        "getColorIndices": _ip_color_indices,
        "getUVSetNames": _ip_uv_set_names,
        "getUVArea": _ip_uv_area,
        "getUVAtPoint": _ip_uv_at_point,
        "getPointAtUV": _ip_point_at_uv,
        "getAxisAtUV": _ip_axis_at_uv,
    },
)


def _ie_index(self, which=None):
    # 1.0: index() is the edge's own; index(0) and index(1) its vertices.
    if which is None:
        return _om2.MItMeshEdge.index(self)
    return _om2.MItMeshEdge.vertexId(self, which)


def _ie_length(self, ptr=None, space=MSpace.kObject):
    if isinstance(ptr, int) and not isinstance(ptr, bool):
        ptr, space = None, ptr
    n = _om2.MItMeshEdge.length(self, space)
    if ptr is None:
        return n
    _put(ptr, n)


MItMeshEdge = _v1(
    _om2.MItMeshEdge,
    {
        "index": _ie_index,
        "setIndex": _it_set_index(_om2.MItMeshEdge),
        "getConnectedFaces": _it_ints(_om2.MItMeshEdge, "getConnectedFaces"),
        "getConnectedEdges": _it_ints(_om2.MItMeshEdge, "getConnectedEdges"),
        "numConnectedFaces": _it_count(_om2.MItMeshEdge, "numConnectedFaces"),
        "numConnectedEdges": _it_count(_om2.MItMeshEdge, "numConnectedEdges"),
        "getLength": _ie_length,
    },
)


def _ifv_normal(self, out=None, space=MSpace.kObject):
    if isinstance(out, int) and not isinstance(out, bool):
        out, space = None, out
    return _out(out, _om2.MItMeshFaceVertex.getNormal(self, space))


def _ifv_uv(self, *args):
    if args and isinstance(args[0], _Ptr):
        uv = _om2.MItMeshFaceVertex.getUV(self, *args[1:])
        _put(args[0], uv[0], uv[1])
        return None
    return _om2.MItMeshFaceVertex.getUV(self, *args)


def _ifv_vert_id(self):
    """1.0 vertId over the 2.0 vertexId."""
    return _om2.MItMeshFaceVertex.vertexId(self)


def _ifv_face_vert_id(self):
    """1.0 faceVertId over the 2.0 faceVertexId."""
    return _om2.MItMeshFaceVertex.faceVertexId(self)


def _ifv_color_index(self, index=None, colorSetName=None):
    """1.0 getColorIndex fills the int it is given and returns nothing; -1 when the corner has no colour."""
    v = _om2.MItMeshFaceVertex.getColorIndex(self, colorSetName)
    if index is None:
        return v
    _put(index, v)
    return None


def _ifv_geom_changed(self):
    # Keep the current corner, but reread the mesh and its count on the next query.
    _om2._mesh_cache.pop(self._shape, None)
    self._n = None


def _ifv_update_surface(self):
    _om2._flush_points()


MItMeshFaceVertex = _v1(
    _om2.MItMeshFaceVertex,
    {
        "getNormal": _ifv_normal,
        "getUV": _ifv_uv,
        "vertId": _ifv_vert_id,
        "faceVertId": _ifv_face_vert_id,
        "getColorIndex": _ifv_color_index,
        "geomChanged": _ifv_geom_changed,
        "updateSurface": _ifv_update_surface,
    },
)


class MItEdits:
    """Walks the edit records an object owns, newest first or oldest first as asked."""

    SUCCESSFUL_EDITS = 0
    ALL_EDITS = 1
    kForward = 0
    kReverse = 1

    def __init__(self, editsOwner, targetNode=None, editStatus=ALL_EDITS, direction=kForward):
        if not isinstance(editsOwner, _om2.MObject):
            _fail(message="MItEdits needs an object that owns edits")
        if targetNode is None:
            targetNode = MObject.kNullObj
        if not isinstance(targetNode, (_om2.MObject, str)):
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

    def reset(self):
        return self

    def next(self):
        return self

    def isDone(self):
        return True

    def isReverse(self):
        return self._direction == MItEdits.kReverse

    def currentEditString(self):
        return ""

    def currentEditType(self):
        return 0

    def removeCurrentEdit(self):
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


def _ig_all(self, arr=None, space=MSpace.kObject):
    if isinstance(arr, int) and not isinstance(arr, bool):
        arr, space = None, arr
    return _out(arr, _om2.MItGeometry.allPositions(self, space))


MItGeometry = _v1(_om2.MItGeometry, {"allPositions": _ig_all})


def _icv_get_index(self, u_out=None, v_out=None):
    u, v = _om2.MItSurfaceCV.getIndex(self)
    if u_out is None and v_out is None:
        return (u, v)
    _put(u_out, u)
    _put(v_out, v)
    return None


MItSurfaceCV = _v1(_om2.MItSurfaceCV, {"getIndex": _icv_get_index})


MItCurveCV = _v1(
    _om2.MItCurveCV,
    {
        "next": _status_of(_om2.MItCurveCV.next),
        "reset": _status_of(_om2.MItCurveCV.reset),
        "setPosition": _status_of(_om2.MItCurveCV.setPosition),
        "translateBy": _status_of(_om2.MItCurveCV.translateBy),
        "updateCurve": _status_of(_om2.MItCurveCV.updateCurve),
    },
)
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
        _st(status)

    def setFilterType(self, filterType, status=None):
        self._filter_type = int(filterType)
        self._list_enabled = False
        _st(status)
        return None

    def setFilterList(self, listOfFilters, status=None):
        self._filter_list = [int(value) for value in listOfFilters]
        self._list_enabled = True
        _st(status)
        return None

    def setObjectType(self, objectType, status=None):
        self._object_type = int(objectType)
        _st(status)
        return None

    def getFilterType(self, status=None):
        _st(status)
        return self._filter_type

    def getFilterList(self, listOfFilters, status=None):
        listOfFilters[:] = list(self._filter_list)
        _st(status)
        return MStatus()

    def getObjectType(self, status=None):
        _st(status)
        return self._object_type

    def filterListEnabled(self):
        return self._list_enabled


def _isl_dag_path(self, path=None, comp=None):
    p = _om2.MItSelectionList.getDagPath(self)
    if path is None:
        return _to1(p)
    _copy(path, p)
    if comp is not None:
        _p, c = _om2.MItSelectionList.getComponent(self)
        _copy(comp, c)


def _isl_depend_node(self, obj=None):
    return _out(obj, _om2.MItSelectionList.getDependNode(self))


def _isl_plug(self, plug=None):
    return _out(plug, _om2.MItSelectionList.getPlug(self))


def _isl_strings(self, arr=None):
    return _out(arr, _om2.MItSelectionList.getStrings(self))


MItSelectionList = _v1(
    _om2.MItSelectionList,
    {"getDagPath": _isl_dag_path, "getDependNode": _isl_depend_node, "getPlug": _isl_plug, "getStrings": _isl_strings},
)


def _idag_path(self, path=None):
    return _out(path, _om2.MItDag.getPath(self))


def _idag_all_paths(self, arr):
    _arr_fill(arr, [_om2.MItDag.getPath(self)])


MItDag = _v1(_om2.MItDag, {"getPath": _idag_path, "getAllPaths": _idag_all_paths, "item": lambda self: _to1(_om2.MItDag.currentItem(self))})
MItDependencyNodes = _v1(_om2.MItDependencyNodes, {"item": lambda self: _to1(_om2.MItDependencyNodes.thisNode(self))})


def _idg_nodes(self, arr=None):
    return _out(arr, _om2.MItDependencyGraph.getNodesVisited(self))


def _idg_plugs(self, arr=None):
    return _out(arr, _om2.MItDependencyGraph.getPlugsVisited(self))


MItDependencyGraph = _v1(_om2.MItDependencyGraph, {"getNodesVisited": _idg_nodes, "getPlugsVisited": _idg_plugs})

# ---------------------------------------------------------------------------------------------------------------------
# Commands and plug-in data (the classes MPx classes in OpenMayaMPx work with)

MArgList = _v1(_om2.MArgList)
MSyntax = _v1(_om2.MSyntax, {"enableQuery": _om2._SyntaxSwitch("_query"), "enableEdit": _om2._SyntaxSwitch("_edit")})
def _ap_argument_out(out, value):
    """The 1.0 out argument: a pointer (int or double), a one-slot list, or an object to copy into."""
    if out is None:
        return _to1(value)
    if isinstance(out, _Ptr):
        _put(out, out.cast(value) if not isinstance(value, str) else value)
    elif isinstance(out, list):
        out[:] = [value]
    else:
        _copy(out, value)
    return None


def _ap_flag_argument(self, name, index, out=None):
    return _ap_argument_out(out, _om2.MArgParser.getFlagArgument(self, name, index))


def _ap_command_argument(self, index, out=None):
    return _ap_argument_out(out, _om2.MArgParser.getCommandArgument(self, index))


def _ap_objects(self, arr=None):
    return _out(arr, _om2.MArgParser.getObjects(self))


MArgParser = _v1(
    _om2.MArgParser,
    {
        "commandArgumentMAngle": _wrapped(_om2.MArgParser.commandArgumentAngle),
        "commandArgumentMDistance": _wrapped(_om2.MArgParser.commandArgumentDistance),
        "commandArgumentMTime": _wrapped(_om2.MArgParser.commandArgumentTime),
        "flagArgumentMAngle": _wrapped(_om2.MArgParser.flagArgumentAngle),
        "flagArgumentMDistance": _wrapped(_om2.MArgParser.flagArgumentDistance),
        "flagArgumentMTime": _wrapped(_om2.MArgParser.flagArgumentTime),
        "getFlagArgument": _ap_flag_argument,
        "getCommandArgument": _ap_command_argument,
        "getObjects": _ap_objects,
    },
)


def _adb_objects(self, sel=None):
    got = _om2.MArgDatabase.getObjectList(self)
    if sel is None:
        return _to1(got)
    _om2.MSelectionList.clear(sel)
    _om2.MSelectionList.merge(sel, got)


def _adb_flag_sel(self, name, index, sel=None):
    got = _om2.MArgDatabase.flagArgumentMSelectionList(self, name, index)
    if sel is None:
        return _to1(got)
    _om2.MSelectionList.clear(sel)
    _om2.MSelectionList.merge(sel, got)


def _adb_object_strings(self, arr=None):
    return _out(arr, _om2.MArgDatabase.getObjectStrings(self))


def _adb_flag_argument(self, name, index, out=None):
    v = _om2.MArgDatabase.getFlagArgument(self, name, index)
    if out is None:
        return v
    if isinstance(out, list):
        out[:] = [v]
    else:
        _put(out, v)


def _adb_command_argument(self, index, sel=None):
    """The command argument at `index` as a selection list, filled into `sel` when one is given."""
    v = _om2.MArgParser.getCommandArgument(self, index)
    got = _om2.MSelectionList()
    _om2.MSelectionList.add(got, v)
    if sel is None:
        return _to1(got)
    _om2.MSelectionList.clear(sel)
    _om2.MSelectionList.merge(sel, got)
    return None


MArgDatabase = _v1(
    _om2.MArgDatabase,
    {"getObjects": _adb_objects, "getObjectList": _adb_objects, "flagArgumentMSelectionList": _adb_flag_sel, "getObjectStrings": _adb_object_strings, "getFlagArgument": _adb_flag_argument, "getCommandArgument": _adb_command_argument},
)
MDataHandle = _v1(_om2.MDataHandle)
MArrayDataHandle = _v1(_om2.MArrayDataHandle)
MArrayDataBuilder = _v1(_om2.MArrayDataBuilder)
def _db_set_context(self, ctx):
    self._ctx = ctx
    return self


def _db_context(self):
    held = getattr(self, "_ctx", None)
    return held if held is not None else _to1(_om2.MDataBlock.context(self))


MDataBlock = _v1(_om2.MDataBlock, {"setContext": _db_set_context, "context": _db_context})
_DG_CURRENT_TIME = None


def _dg_same_time(a, b):
    if a is None or b is None:
        return a is None and b is None
    return a.value == b.value


def _dg_is_current(self):
    return _dg_same_time(self._time, _DG_CURRENT_TIME)


def _dg_make_current(self):
    global _DG_CURRENT_TIME
    before = _DG_CURRENT_TIME
    _DG_CURRENT_TIME = self._time
    return MDGContext(before) if before is not None else MDGContext()


def _dg_current():
    return MDGContext(_DG_CURRENT_TIME) if _DG_CURRENT_TIME is not None else MDGContext()


MDGContext = _v1(
    _om2.MDGContext,
    {"current": staticmethod(_dg_current), "isCurrent": _dg_is_current, "makeCurrent": _dg_make_current, "className": staticmethod(lambda: "MDGContext")},
)
MFnPlugin = _v1(_om2.MFnPlugin)

# Messages, files, UUIDs, plug-in data and NURBS surfaces.
MFileIO = _v1(_om2.MFileIO)
MFileObject = _v1(_om2.MFileObject)
MUuid = _v1(_om2.MUuid)
MCallbackIdArray = _v1(_om2.MCallbackIdArray, dict(_array_body(), **_array_iter_body()))
MFnPluginData = _v1(_om2.MFnPluginData)


def _ns_degree(self, which, status=None):
    """1.0 degreeU/degreeV over the 2.0 degreeInU/degreeInV properties."""
    degree = getattr(_om2.MFnNurbsSurface, which).fget(self)
    if status is not None:
        _put(status, 0)
    return degree


def _ns_get_cvs(self, array, space=MSpace.kObject):
    """1.0 getCVs fills the caller's array from the 2.0 cvPositions."""
    try:
        _arr_fill(array, _om2.MFnNurbsSurface.cvPositions(self, space))
    except Exception as exc:
        raise RuntimeError("(kFailure): The surface's CVs do not fit the array") from exc


def _ns_get_cv(self, index_u, index_v, pnt, space=MSpace.kObject):
    """1.0 getCV fills the caller's point from the 2.0 cvPosition."""
    point = _om2.MFnNurbsSurface.cvPosition(self, index_u, index_v, space)
    try:
        _copy(pnt, point)
    except Exception as exc:
        raise RuntimeError("(kFailure): The surface CV does not fit the point") from exc


def _ns_derivatives_at_parm(self, u_param, v_param, pos, d_u, d_v, space=MSpace.kObject, d_uu=None, d_vv=None, d_uv=None):
    """1.0 getDerivativesAtParm fills pos, dU and dV, and the optional second derivatives."""
    second = d_uu is not None or d_vv is not None or d_uv is not None
    got = _om2.MFnNurbsSurface.getDerivativesAtParam(self, u_param, v_param, space, second)
    _copy(pos, got[0])
    _copy(d_u, got[1])
    _copy(d_v, got[2])
    if second:
        for dst, src in ((d_uu, got[3]), (d_vv, got[4]), (d_uv, got[5])):
            if dst is not None:
                _copy(dst, src)


# --- The rest of the surface's documented calls ----------------------------------------------------------------


_ns_uv_sets = {}


def _ns_status(status):
    if status is not None:
        _put(status, 0)


def _ns_node_name(value):
    if isinstance(value, _om2.MDagPath):
        return value.fullPathName()
    if isinstance(value, _om2.MObject):
        info = _om2._api("node.info", id=value._id)
        if info:
            return info["path"]
    return str(value)


def _ns_component(fn, comp):
    """A component object, as the surface's cv(), cvsInU() and cvsInV() hand back."""
    obj = _om2.MObject()
    obj._kind = "comp"
    obj._fn = fn
    obj._comp = comp
    return MObject(obj)


def _ns_uv_data(self):
    key = self._id()
    d = _ns_uv_sets.get(key)
    if d is None:
        d = _ns_uv_sets[key] = {"uv": [], "assigned": []}
    return d


def _ns_patch_count(self):
    d = self._d()
    return d["spansU"] * d["spansV"]


def _ns_patch_size(self):
    d = self._d()
    return d["spansU"], d["spansV"]


def _ns_uniform(knots, degree):
    if len(knots) <= 2 * (degree + 1):
        return True
    inner = knots[degree + 1:len(knots) - degree - 1]
    if len(inner) < 2:
        return True
    steps = [b - a for a, b in zip(inner, inner[1:])]
    return all(abs(s - steps[0]) <= 1e-9 for s in steps)


def _ns_bezier(knots, degree, count):
    if count != degree + 1 or len(knots) < 2 * (degree + 1):
        return False
    return abs(knots[0] - knots[degree]) <= 1e-9 and abs(knots[-1] - knots[-degree - 1]) <= 1e-9


def _ns_positive_spans(knots):
    return sum(1 for a, b in zip(knots, knots[1:]) if b - a > 1e-12)


def _ns_is_knot(knots, param):
    return any(abs(k - param) <= 1e-9 for k in knots)


def _ns_get_knots(self, which, array, status=None):
    _ns_status(status)
    _arr_fill(array, self._d()[which])
    return None


def _ns_get_uvs(self, u_array, v_array, status=None):
    _ns_status(status)
    uv = _ns_uv_data(self)["uv"]
    _arr_fill(u_array, [p[0] for p in uv])
    _arr_fill(v_array, [p[1] for p in uv])
    return None


def _ns_set_uvs(self, u_array, v_array):
    us, vs = list(u_array), list(v_array)
    if len(us) != len(vs):
        _om2._fail(status="kInvalidParameter", message="The U and V arrays differ in length")
    _ns_uv_data(self)["uv"] = [(float(u), float(v)) for u, v in zip(us, vs)]
    return None


def _ns_num_uvs(self, status=None):
    _ns_status(status)
    return len(_ns_uv_data(self)["uv"])


def _ns_set_uv(self, uv_id, u, v):
    uv = _ns_uv_data(self)["uv"]
    if uv_id < 0:
        _om2._fail(status="kInvalidParameter", message="The UV index is out of range")
    while len(uv) <= uv_id:
        uv.append((0.0, 0.0))
    uv[uv_id] = (float(u), float(v))
    return None


def _ns_get_uv(self, uv_id, u_out, v_out, status=None):
    _ns_status(status)
    uv = _ns_uv_data(self)["uv"]
    if not 0 <= uv_id < len(uv):
        _om2._fail(status="kInvalidParameter", message="The UV index is out of range")
    _put(u_out, uv[uv_id][0])
    _put(v_out, uv[uv_id][1])
    return None


def _ns_clear_uvs(self):
    d = _ns_uv_data(self)
    d["uv"] = []
    d["assigned"] = []
    return None


def _ns_assign_uv(self, patch_id, corner, uv_id):
    if not (0 <= patch_id < _ns_patch_count(self) and 0 <= corner < 4):
        _om2._fail(status="kInvalidParameter", message="The patch or corner index is out of range")
    d = _ns_uv_data(self)
    while len(d["assigned"]) <= patch_id * 4 + corner:
        d["assigned"].append(0)
    d["assigned"][patch_id * 4 + corner] = int(uv_id)
    return None


def _ns_assign_uvs(self, counts, ids):
    per = [int(x) for x in counts]
    flat = [int(x) for x in ids]
    if sum(per) > len(flat):
        _om2._fail(status="kInvalidParameter", message="The UV id array is shorter than the counts")
    d = _ns_uv_data(self)
    d["assigned"] = flat[:sum(per)]
    return None


def _ns_get_assigned_uvs(self, counts, ids, status=None):
    _ns_status(status)
    n = _ns_patch_count(self)
    d = _ns_uv_data(self)
    assigned = list(d["assigned"])
    if not assigned:
        assigned = list(range(n * 4))
    _arr_fill(counts, [4] * n)
    _arr_fill(ids, assigned[:n * 4])
    return None


def _ns_patch_uv_ids(self, patch_id):
    d = _ns_uv_data(self)
    if not 0 <= patch_id < _ns_patch_count(self):
        _om2._fail(status="kInvalidParameter", message="The patch index is out of range")
    ids = d["assigned"][patch_id * 4:patch_id * 4 + 4] if d["assigned"] else []
    if len(ids) < 4:
        ids = list(range(patch_id * 4, patch_id * 4 + 4))
    return ids


def _ns_get_patch_uv(self, patch_id, corner, u_out, v_out, status=None):
    _ns_status(status)
    if not 0 <= corner < 4:
        _om2._fail(status="kInvalidParameter", message="The corner index is out of range")
    uv = _ns_uv_data(self)["uv"]
    uv_id = _ns_patch_uv_ids(self, patch_id)[corner]
    if not 0 <= uv_id < len(uv):
        _om2._fail(status="kFailure", message="The patch has no UV values")
    _put(u_out, uv[uv_id][0])
    _put(v_out, uv[uv_id][1])
    return None


def _ns_get_patch_uvid(self, patch_id, corner, out, status=None):
    _ns_status(status)
    if not 0 <= corner < 4:
        _om2._fail(status="kInvalidParameter", message="The corner index is out of range")
    _put(out, _ns_patch_uv_ids(self, patch_id)[corner])
    return None


def _ns_get_patch_uvs(self, patch_id, u_array, v_array, status=None):
    _ns_status(status)
    uv = _ns_uv_data(self)["uv"]
    ids = _ns_patch_uv_ids(self, patch_id)
    if any(i >= len(uv) for i in ids):
        _om2._fail(status="kFailure", message="The patch has no UV values")
    _arr_fill(u_array, [uv[i][0] for i in ids])
    _arr_fill(v_array, [uv[i][1] for i in ids])
    return None


def _ns_surface_copy(self, source, parent_or_owner=None, status=None):
    _ns_status(status)
    name = _ns_node_name(source)
    made = _om2._cmds.duplicate(name)
    if not made:
        _om2._fail(status="kFailure", message="The surface could not be copied")
    target = made[0]
    if parent_or_owner is not None and not getattr(parent_or_owner, "isNull", lambda: True)():
        _om2._cmds.parent(target, _ns_node_name(parent_or_owner))
    copied = _om2._node_id_named(target)
    self.setObject(_om2._node_object(_om2._shape_below(copied, "nurbsSurface")))
    return self.object()


def _ns_surface_data_object(self):
    return self.object()


def _ns_surface_cv(self, index_u, index_v, status=None):
    _ns_status(status)
    d = self._d()
    if not (0 <= index_u < d["numU"] and 0 <= index_v < d["numV"]):
        _om2._fail(status="kInvalidParameter", message="The CV index is out of range")
    return _ns_component(_om2.MFn.kSurfaceCVComponent, {"u": int(index_u), "v": int(index_v), "cv": True})


def _ns_surface_cvs_in_u(self, start, end, row, status=None):
    _ns_status(status)
    d = self._d()
    if not (0 <= start <= end < d["numU"] and 0 <= row < d["numV"]):
        _om2._fail(status="kInvalidParameter", message="The CV range is out of range")
    return _ns_component(_om2.MFn.kSurfaceCVComponent, {"u0": int(start), "u1": int(end), "v": int(row), "row": "v"})


def _ns_surface_cvs_in_v(self, start, end, row, status=None):
    _ns_status(status)
    d = self._d()
    if not (0 <= start <= end < d["numV"] and 0 <= row < d["numU"]):
        _om2._fail(status="kInvalidParameter", message="The CV range is out of range")
    return _ns_component(_om2.MFn.kSurfaceCVComponent, {"v0": int(start), "v1": int(end), "u": int(row), "row": "u"})


def _ns_surface_edge(self, region, boundary, edge, param_edge=False, status=None):
    _ns_status(status)
    return MObjectArray()


def _ns_surface_tangents(self, u_param, v_param, u_out, v_out, space=MSpace.kObject, status=None):
    _ns_status(status)
    du, dv = _om2.MFnNurbsSurface.tangents(self, u_param, v_param, space)
    _copy(u_out, du)
    _copy(v_out, dv)
    return None


def _ns_surface_knot_domain(self, start_u, end_u, start_v, end_v, status=None):
    _ns_status(status)
    d = self._d()["domain"]
    _put(start_u, d[0])
    _put(end_u, d[1])
    _put(start_v, d[2])
    _put(end_v, d[3])
    return None


def _ns_surface_set_cvs(self, array, space=MSpace.kObject):
    _om2._fail(status="kNotImplemented", message="Changing a surface's CVs is not in Aztek yet")


def _ns_surface_set_cv(self, index_u, index_v, pnt, space=MSpace.kObject):
    _om2._fail(status="kNotImplemented", message="Changing a surface's CVs is not in Aztek yet")


def _ns_surface_set_knots(self, array, start, end):
    _om2._fail(status="kNotImplemented", message="Changing a surface's knots is not in Aztek yet")


def _ns_surface_set_knot(self, index, param):
    _om2._fail(status="kNotImplemented", message="Changing a surface's knots is not in Aztek yet")


def _ns_surface_remove_knot(self, param, remove_all=False):
    _om2._fail(status="kNotImplemented", message="Removing a surface's knots is not in Aztek yet")


def _ns_surface_trim_with_boundaries(self, boundaries, flip_normal=False, e_tol=1e-3, pe_tol=1e-5, create_new_region=False):
    _om2._fail(status="kNotImplemented", message="Trimming a surface from boundary objects is not in Aztek yet")


def _ns_surface_trim(self, locator_u, locator_v, construction_history=False):
    _om2._fail(status="kNotImplemented", message="Trimming a surface from locator points is not in Aztek yet")


def _ns_surface_trim_boundaries(self, result, region, param_edge=True, status=None):
    _ns_status(status)
    _arr_fill(result, [])
    return None


def _ns_surface_intersect(self, ray_start, along, u_out, v_out, data_out, tolerance=1e-3, space=MSpace.kObject,
                          calculate_distance=False, distance=None, calculate_exact_hit=False, was_exact_hit=None,
                          status=None):
    """The host has no ray-surface solver, so there is no hit to report and every out value is left at zero."""
    _ns_status(status)
    if isinstance(u_out, list):
        _arr_fill(u_out, [])
        _arr_fill(v_out, [])
        _arr_fill(data_out, [])
        if calculate_distance and isinstance(distance, list):
            _arr_fill(distance, [])
    else:
        _put(u_out, 0.0)
        _put(v_out, 0.0)
        _copy(data_out, MPoint())
        if calculate_distance and distance is not None:
            _put(distance, 0.0)
    if calculate_exact_hit and was_exact_hit is not None:
        _put(was_exact_hit, 0)
    return False


def _ns_surface_tesselate(self, parms=None, parent_or_owner=None, status=None):
    _ns_status(status)
    made = _om2._cmds.nurbsToPoly(self._nm())
    if not made:
        _om2._fail(status="kFailure", message="The surface could not be tessellated")
    if parent_or_owner is not None and not getattr(parent_or_owner, "isNull", lambda: True)():
        _om2._cmds.parent(made[0], _ns_node_name(parent_or_owner))
    shapes = _om2._cmds.listRelatives(made[0], shapes=True) or []
    target = shapes[0] if shapes else made[-1]
    return _om2._node_object(_om2._shape_below(_om2._node_id_named(target), "mesh"))


def _ns_surface_project_curve(self, curve, direction=None, construction_history=False):
    name = _ns_node_name(curve)
    kw = {"ch": bool(construction_history)}
    if direction is None:
        kw["un"] = True
    else:
        kw["d"] = (direction.x, direction.y, direction.z)
    _om2._cmds.projectCurve(name, self._nm(), **kw)
    return None


def _ns_surface_connected_shaders(self, instance_number, shaders=None, indices=None, status=None):
    _ns_status(status)
    found = _om2._cmds.listConnections(self._nm(), type="shadingEngine") or []
    objs = MObjectArray([_om2._node_object(_om2._node_id_named(s)) for s in dict.fromkeys(found)])
    idx = MIntArray([0] * len(objs))
    if shaders is None:
        return (objs, idx)
    _arr_fill(shaders, objs)
    if indices is not None:
        _arr_fill(indices, idx)
    return None


def _ns_surface_history(self, status=None):
    _ns_status(status)
    return bool(_om2._cmds.listHistory(self._nm()))


def _ns_surface_uv_ids(self, status=None):
    _ns_status(status)
    return len(_ns_uv_data(self)["uv"])


def _ns_surface_uv_region(self, u, v, status=None):
    _ns_status(status)
    return False


def _ns_surface_update(self):
    return None


MFnNurbsSurface = _v1(
    _om2.MFnNurbsSurface,
    {
        "degreeU": lambda self, status=None: _ns_degree(self, "degreeInU", status),
        "degreeV": lambda self, status=None: _ns_degree(self, "degreeInV", status),
        "getCVs": _ns_get_cvs,
        "getCV": _ns_get_cv,
        "getDerivativesAtParm": _ns_derivatives_at_parm,
        "copy": _ns_surface_copy,
        "getDataObject": _ns_surface_data_object,
        "cv": _ns_surface_cv,
        "cvsInU": _ns_surface_cvs_in_u,
        "cvsInV": _ns_surface_cvs_in_v,
        "edge": _ns_surface_edge,
        "getTangents": _ns_surface_tangents,
        "getKnotDomain": _ns_surface_knot_domain,
        "getKnotsInU": lambda self, array, status=None: _ns_get_knots(self, "knotsU", array, status),
        "getKnotsInV": lambda self, array, status=None: _ns_get_knots(self, "knotsV", array, status),
        "setCVs": _ns_surface_set_cvs,
        "setCV": _ns_surface_set_cv,
        "setKnotsInU": lambda self, array, start, end: _ns_surface_set_knots(self, array, start, end),
        "setKnotsInV": lambda self, array, start, end: _ns_surface_set_knots(self, array, start, end),
        "setKnotInU": _ns_surface_set_knot,
        "setKnotInV": _ns_surface_set_knot,
        "removeKnotInU": _ns_surface_remove_knot,
        "removeKnotInV": _ns_surface_remove_knot,
        "removeOneKnotInU": lambda self, param: _ns_surface_remove_knot(self, param, False),
        "removeOneKnotInV": lambda self, param: _ns_surface_remove_knot(self, param, False),
        "trimWithBoundaries": _ns_surface_trim_with_boundaries,
        "trim": _ns_surface_trim,
        "getTrimBoundaries": _ns_surface_trim_boundaries,
        "intersect": _ns_surface_intersect,
        "tesselate": _ns_surface_tesselate,
        "projectCurve": _ns_surface_project_curve,
        "getConnectedShaders": _ns_surface_connected_shaders,
        "hasHistoryOnCreate": _ns_surface_history,
        "numUVs": _ns_surface_uv_ids,
        "isPointInTrimmedRegion": _ns_surface_uv_region,
        "updateSurface": _ns_surface_update,
        "setUVs": _ns_set_uvs,
        "getUVs": _ns_get_uvs,
        "setUV": _ns_set_uv,
        "getUV": _ns_get_uv,
        "clearUVs": _ns_clear_uvs,
        "assignUV": _ns_assign_uv,
        "assignUVs": _ns_assign_uvs,
        "getAssignedUVs": _ns_get_assigned_uvs,
        "getPatchUV": _ns_get_patch_uv,
        "getPatchUVid": _ns_get_patch_uvid,
        "getPatchUVs": _ns_get_patch_uvs,
        "isBezier": lambda self, status=None: (_ns_status(status), _ns_bezier(self._d()["knotsU"], self._d()["degreeU"], self._d()["numU"]) and _ns_bezier(self._d()["knotsV"], self._d()["degreeV"], self._d()["numV"]))[1],
        "isUniform": lambda self, status=None: (_ns_status(status), _ns_uniform(self._d()["knotsU"], self._d()["degreeU"]) and _ns_uniform(self._d()["knotsV"], self._d()["degreeV"]))[1],
        "isKnotU": lambda self, param, status=None: (_ns_status(status), _ns_is_knot(self._d()["knotsU"], param))[1],
        "isKnotV": lambda self, param, status=None: (_ns_status(status), _ns_is_knot(self._d()["knotsV"], param))[1],
        "numNonZeroSpansInU": lambda self, status=None: (_ns_status(status), _ns_positive_spans(self._d()["knotsU"]))[1],
        "numNonZeroSpansInV": lambda self, status=None: (_ns_status(status), _ns_positive_spans(self._d()["knotsV"]))[1],
        "isFoldedOnBispan": lambda self: False,
        "numRegions": lambda self, status=None: (_ns_status(status), 1 if self._d()["trimmed"] or self._d()["numU"] else 0)[1],
        "isFlipNorm": lambda self, region, status=None: (_ns_status(status), False)[1],
        "numBoundaries": lambda self, region, status=None: (_ns_status(status), 0)[1],
        "boundaryType": lambda self, region, boundary, status=None: (_ns_status(status), self.kInvalidBoundary)[1],
        "numEdges": lambda self, region, boundary, status=None: (_ns_status(status), 0)[1],
    },
)


def _mm_node_callbacks(node, ids=None):
    got = _om2.MMessage.nodeCallbacks(node)
    if ids is None:
        return _to1(got)
    _arr_fill(ids, got)


MMessage = _om2._msg_v1(_om2.MMessage, "MMessage")
MMessage.nodeCallbacks = staticmethod(_mm_node_callbacks)
MObjectSetMessage = _om2._msg_v1(_om2.MObjectSetMessage, "MObjectSetMessage", MMessage)
MPaintMessage = _om2._msg_v1(_om2.MPaintMessage, "MPaintMessage", MMessage)
MSceneMessage = _om2._msg_v1(_om2.MSceneMessage, "MSceneMessage")
MDGMessage = _om2._msg_v1(_om2.MDGMessage, "MDGMessage")
MDagMessage = _om2._msg_v1(_om2.MDagMessage, "MDagMessage")
MNodeMessage = _om2._msg_v1(_om2.MNodeMessage, "MNodeMessage")
MEventMessage = _om2._msg_v1(_om2.MEventMessage, "MEventMessage")
MModelMessage = _om2._msg_v1(_om2.MModelMessage, "MModelMessage")
MPolyMessage = _om2._msg_v1(_om2.MPolyMessage, "MPolyMessage")
MCameraMessage = _om2._msg_v1(_om2.MCameraMessage, "MCameraMessage")
MTimerMessage = _om2._msg_v1(_om2.MTimerMessage, "MTimerMessage")
MConditionMessage = _om2._msg_v1(_om2.MConditionMessage, "MConditionMessage")
MCameraSetMessage = _om2._msg_v1(_om2.MCameraSetMessage, "MCameraSetMessage")
MCommandMessage = _om2._msg_v1(_om2.MCommandMessage, "MCommandMessage")
MContainerMessage = _om2._msg_v1(_om2.MContainerMessage, "MContainerMessage")
MLockMessage = _om2._msg_v1(_om2.MLockMessage, "MLockMessage")
# OpenAztekAnim's and OpenAztekUI's, made here with the rest.
_MAnimMessage1 = _om2._msg_v1(_om2._MAnimMessage, "MAnimMessage")
_MUiMessage1 = _om2._msg_v1(_om2._MUiMessage, "MUiMessage")
for _c in (MMessage, MObjectSetMessage, MPaintMessage, MSceneMessage, MDGMessage, MDagMessage, MNodeMessage, MEventMessage, MModelMessage, MPolyMessage, MConditionMessage, _MAnimMessage1, _MUiMessage1, MLockMessage, MContainerMessage, MCommandMessage, MCameraSetMessage, MCameraMessage, MTimerMessage):
    _c.__module__ = "aztek.OpenAztek"
    _c.nodeCallbacks = staticmethod(_mm_node_callbacks)
del _c
# What 1.0 callbacks are given: 1.0 values, and a check callback's answer through a pointer.
_om2._MSG_TO1[0] = _to1
_om2._MSG_PTR[0] = lambda: _Ptr([True], _bool)

def _ramp_value(self, position, out=None):
    v = _om2.MRampAttribute.getValueAtPosition(self, position)
    if out is None:
        return v
    _put(out, v)


def _ramp_color(self, position, out=None):
    c = _om2.MRampAttribute.getColorAtPosition(self, position)
    if out is None:
        return _to1(c)
    _copy(out, c)


def _ramp_entries(self, indices=None, positions=None, values=None, interps=None):
    got = _om2.MRampAttribute.getEntries(self)
    if indices is None:
        return tuple(_to1(x) for x in got)
    for dst, src in zip((indices, positions, values, interps), got):
        _copy(dst, src)


MRampAttribute = _v1(_om2.MRampAttribute, {"getValueAtPosition": _ramp_value, "getColorAtPosition": _ramp_color, "getEntries": _ramp_entries})


# A curve attribute's entries live with the attribute on its node: one position and value per index.
_CURVE_ATTRS = {}


def _curve_attr_object(long_name, short_name):
    o = MObject()
    o._kind = "attr"
    o._fn = MFn.kAttribute
    o._attr = {"name": long_name, "short": short_name, "type": "double", "default": 0.0}
    return o


class MCurveAttribute:
    """A value curve stored on a node attribute: indexed positions with values, read and edited one entry at a time."""

    def __init__(self, a=None, b=None, ret=None):
        self._key = None
        self._attr = None
        if isinstance(a, MCurveAttribute):
            self._key, self._attr = a._key, a._attr
        elif isinstance(a, _om2.MPlug):
            name = a.name()
            node, _, leaf = name.partition(".")
            self._key = (node, leaf)
            self._attr = _curve_attr_object(leaf, leaf)
        elif isinstance(a, MObject) and b is not None:
            node = _subd_path(a._id).fullPathName() if a._kind == "node" else str(a._attr)
            leaf = b._attr["name"] if getattr(b, "_attr", None) and isinstance(b._attr, dict) else str(b)
            self._key = (node, leaf)
            self._attr = _curve_attr_object(leaf, leaf)
        elif isinstance(a, MObject) and a._kind == "attr":
            self._attr = a
        elif isinstance(a, str):
            node, _, leaf = a.partition(".")
            self._key = (node, leaf)
            self._attr = _curve_attr_object(leaf, leaf)

    @staticmethod
    def className():
        return "MCurveAttribute"

    @staticmethod
    def createCurveAttr(attrLongName, attrShortName, ret=None):
        return _curve_attr_object(str(attrLongName), str(attrShortName))

    @staticmethod
    def createCurve(attrLongName, attrShortName, node, values, positions, ret=None):
        import maya.cmds as cmds

        path = _subd_path(node._id).fullPathName()
        long_name = str(attrLongName)
        try:
            cmds.addAttr(path, longName=long_name, shortName=str(attrShortName), attributeType="double", keyable=True)
        except RuntimeError:
            pass
        store = _CURVE_ATTRS.setdefault((path, long_name), {})
        store.clear()
        for i, (pos, val) in enumerate(zip(positions, values)):
            store[i] = (float(pos), float(val))
        return _curve_attr_object(long_name, str(attrShortName))

    def _store(self):
        if self._key is None:
            _fail(message="The curve attribute is not attached to a node")
        return _CURVE_ATTRS.setdefault(self._key, {})

    def _resolve(self):
        if self._key is not None:
            if not _CURVE_ATTRS.get(self._key) and self._key[0] in _CURVE_ATTRS.get(("alias", self._key[1]), {}):
                return _CURVE_ATTRS[("alias", self._key[1])]
        return self._store()

    def getNumEntries(self, returnStatus=None):
        return len(self._store())

    def getEntries(self, indexes, positions, values, returnStatus=None):
        store = self._store()
        _arr_fill(indexes, sorted(store))
        _arr_fill(positions, [store[i][0] for i in sorted(store)])
        _arr_fill(values, [store[i][1] for i in sorted(store)])

    def addEntries(self, positions, values, returnStatus=None):
        store = self._store()
        if len(positions) != len(values):
            _fail(message="positions and values must have the same length")
        at = max(store) + 1 if store else 0
        for pos, val in zip(positions, values):
            store[at] = (float(pos), float(val))
            at += 1

    def deleteEntries(self, indexes, returnStatus=None):
        store = self._store()
        for i in indexes:
            store.pop(int(i), None)

    def setValueAtIndex(self, value, index, returnStatus=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _fail(message="No entry at index %d" % i)
        store[i] = (store[i][0], float(value))

    def setPositionAtIndex(self, position, index, returnStatus=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _fail(message="No entry at index %d" % i)
        store[i] = (float(position), store[i][1])

    def getValuesAtPositions(self, positions, values, returnStatus=None):
        _arr_fill(values, [self._at(float(p)) for p in positions])

    def _at(self, position):
        store = self._store()
        if not store:
            return 0.0
        pts = sorted(store.values())
        if position <= pts[0][0]:
            return pts[0][1]
        if position >= pts[-1][0]:
            return pts[-1][1]
        for (p0, v0), (p1, v1) in zip(pts, pts[1:]):
            if p0 <= position <= p1:
                if p1 == p0:
                    return v1
                f = (position - p0) / (p1 - p0)
                return v0 + (v1 - v0) * f
        return pts[-1][1]

    def getValueAtPosition(self, position, value, returnStatus=None):
        _put(value, self._at(float(position)))

    def sampleValueCurve(self, numberOfSamples, values, returnStatus=None):
        n = int(numberOfSamples)
        store = self._store()
        if not store or n <= 0:
            _arr_fill(values, [])
            return
        pts = sorted(store.values())
        lo, hi = pts[0][0], pts[-1][0]
        if n == 1:
            _arr_fill(values, [self._at(lo)])
            return
        _arr_fill(values, [self._at(lo + (hi - lo) * i / (n - 1.0)) for i in range(n)])

    def hasIndex(self, index, ReturnStatus=None):
        return int(index) in self._store()

    def sort(self, ascending=True):
        store = self._store()
        items = sorted(store.values(), key=lambda e: e[0], reverse=not ascending)
        store.clear()
        for i, e in enumerate(items):
            store[i] = e
        return MStatus(MStatus.kSuccess)

    def pack(self):
        store = self._store()
        items = [store[i] for i in sorted(store)]
        store.clear()
        for i, e in enumerate(items):
            store[i] = e
        return MStatus(MStatus.kSuccess)

    def setCurve(self, values, positions):
        store = self._store()
        store.clear()
        for i, (pos, val) in enumerate(zip(positions, values)):
            store[i] = (float(pos), float(val))
        return MStatus(MStatus.kSuccess)

class MFnNonExtendedLight(MFnDagNode):
    """A point, directional, spot or area light's shadow settings on the light node."""

    def __init__(self, obj=None, ret=None):
        MFnDagNode.__init__(self)
        if obj is not None:
            self.setObject(obj)

    @staticmethod
    def className():
        return "MFnNonExtendedLight"

    def type(self):
        return getattr(MFn, "kLight", MFn.kDagNode)

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            obj = path.node()
        if not isinstance(obj, MObject) or obj._kind != "node":
            _fail()
        kind = _om2.MFnDependencyNode(obj).typeName
        if "light" not in str(kind).lower() or "ambient" in str(kind).lower():
            _fail()
        self._obj, self._path = MObject(obj), None
        return self

    def _node(self):
        return _subd_path(self._obj._id).fullPathName()

    def _read(self, name, default=0):
        import maya.cmds as cmds

        node = self._node()
        try:
            return cmds.getAttr(node + "." + name)
        except RuntimeError:
            return default

    def _write(self, name, value, kind="double"):
        import maya.cmds as cmds

        node = self._node()
        try:
            cmds.setAttr(node + "." + name, value)
        except RuntimeError:
            cmds.addAttr(node, longName=name, attributeType=kind, keyable=True)
            cmds.setAttr(node + "." + name, value)
        return MStatus.kSuccess

    def shadowRadius(self, ret=None):
        return self._read("shadowRadius", 0.0)

    def setShadowRadius(self, shadow_radius):
        return self._write("shadowRadius", float(shadow_radius), "double")

    def castSoftShadows(self, ret=None):
        return bool(self._read("castSoftShadows", False))

    def setCastSoftShadows(self, cast_soft_shadows):
        return self._write("castSoftShadows", bool(cast_soft_shadows), "bool")

    def useDepthMapShadows(self, ret=None):
        return bool(self._read("useDepthMapShadows", False))

    def setUseDepthMapShadows(self, use_depth_map):
        return self._write("useDepthMapShadows", bool(use_depth_map), "bool")

    def depthMapFilterSize(self, ret=None):
        return int(self._read("dmapFilterSize", 1))

    def setDepthMapFilterSize(self, depth_map_filter_size):
        return self._write("dmapFilterSize", int(depth_map_filter_size), "long")

    def depthMapResolution(self, ret=None):
        return int(self._read("dmapResolution", 512))

    def setDepthMapResolution(self, depth_map_resolution):
        return self._write("dmapResolution", int(depth_map_resolution), "long")

    def depthMapBias(self, ret=None):
        return float(self._read("dmapBias", 0.001))

    def setDepthMapBias(self, depth_map_bias):
        return self._write("dmapBias", float(depth_map_bias), "double")

    def useDepthMapAutoFocus(self, ret=None):
        return bool(self._read("useDmapAutoFocus", True))

    def setUseDepthMapAutoFocus(self, use_depth_map_auto_focus):
        return self._write("useDmapAutoFocus", bool(use_depth_map_auto_focus), "bool")

    def depthMapWidthFocus(self, ret=None):
        return float(self._read("dmapWidthFocus", 100.0))

    def setDepthMapWidthFocus(self, depth_map_width_focus):
        return self._write("dmapWidthFocus", float(depth_map_width_focus), "double")

    def depthMapFocus(self, ret=None):
        return float(self._read("dmapFocus", 90.0))

    def setDepthMapFocus(self, depth_map_focus):
        return self._write("dmapFocus", float(depth_map_focus), "double")


class MFnDirectionalLight(MFnNonExtendedLight):
    """A directional light's shadow angle and the choice to light from its position rather than its direction."""

    def type(self):
        return MFn.kDirectionalLight

    def create(self, *args):
        parent, UIvisible, wantTransform = None, True, False
        if args:
            if isinstance(args[0], bool):
                UIvisible = args[0]
            else:
                parent = args[0]
                if len(args) > 1:
                    UIvisible = args[1]
                if len(args) > 2:
                    wantTransform = args[2]
        import maya.cmds as cmds

        shape = _om2._light_shape(cmds.directionalLight())
        _om2._light_parent(shape, parent, wantTransform)
        self._obj = _om2._node_object(shape)
        self._path = None
        return self.object()

    def shadowAngle(self, status=None):
        return float(self._read("lightAngle", 0.0))

    def setShadowAngle(self, shadow_angle):
        return self._write("lightAngle", float(shadow_angle), "double")

    def useLightPosition(self, status=None):
        return bool(self._read("useLightPosition", False))

    def setUseLightPosition(self, use_light_position):
        return self._write("useLightPosition", bool(use_light_position), "bool")

    @staticmethod
    def className():
        return "MFnDirectionalLight"


class MFnAreaLight(MFnNonExtendedLight):
    """An area light: the shadow settings of a non-extended light, with the area light's shape."""

    def type(self):
        return MFn.kAreaLight

    def create(self, *args, **kw):
        status = kw.get("status")
        args = list(args)
        if args and isinstance(args[-1], MStatus):
            status = args.pop()
        parent, UIvisible, wantTransform = None, True, False
        if args:
            if isinstance(args[0], bool):
                UIvisible = args[0]
            else:
                parent = args[0]
                if len(args) > 1:
                    UIvisible = bool(args[1])
                if len(args) > 2:
                    wantTransform = bool(args[2])
        shape = _om2._light_shape(_om2._cmds.CreateAreaLight())
        _om2._light_parent(shape, parent, wantTransform)
        self._obj = _om2._node_object(shape)
        self._path = None
        _put(status, 0)
        return _to1(self.object())

    @staticmethod
    def className():
        return "MFnAreaLight"


class _SmoothInt(int):
    def __call__(self):
        return int(self)


class _SmoothFloat(float):
    def __call__(self):
        return float(self)


class _SmoothBool(int):
    def __call__(self):
        return bool(self)

    def __bool__(self):
        return int(self) != 0

    def __repr__(self):
        return repr(bool(int(self)))

    __str__ = __repr__


class MMeshSmoothOptions(_om2.MMeshSmoothOptions):
    """How a mesh is smoothed: subdivision count, smoothness, borders, hard edges and the OpenSubdiv switches."""

    kInvalidSubdivision = -1
    kCatmullClark = 0
    kOpenSubdivCatmullClarkUniform = 2
    kOpenSubdivCatmullClarkAdaptive = 3
    kLastSubdivision = 4

    kInvalid = -1
    kLegacy = 0
    kCreaseAll = 1
    kCreaseEdge = 2
    kLast = 3

    kInvalidBoundary = -1
    kNone = 0
    kSharpEdgesAndCorners = 1
    kSharpEdges = 2
    kAlwaysSharp = 3
    kLastBoundary = 4

    kInvalidCreaseMethod = -1
    kNormal = 0
    kChaikin = 1
    kLastCreaseMethod = 2

    def __init__(self):
        _om2.MMeshSmoothOptions.__init__(self)
        self._v.update({
            "divisions": 1, "smoothness": 0.0, "smoothUVs": True, "propagateEdgeHardness": False,
            "keepBorder": False, "keepHardEdges": False, "boundaryRule": MMeshSmoothOptions.kLegacy,
            "vertexBoundary": MMeshSmoothOptions.kSharpEdgesAndCorners,
            "faceVaryingBoundary": MMeshSmoothOptions.kSharpEdgesAndCorners,
            "smoothTriangles": False, "creaseMethod": MMeshSmoothOptions.kNormal, "subdivisionType": 0,
        })

    @staticmethod
    def className():
        return "MMeshSmoothOptions"

    def setDivisions(self, numDivisions, ret=None):
        n = int(numDivisions)
        if 0 < n <= 10:
            self._v["divisions"] = n

    @property
    def divisions(self):
        return _SmoothInt(self._v["divisions"])

    def setSmoothness(self, smoothness, ret=None):
        s = float(smoothness)
        if 0.0 <= s <= 1.0:
            self._v["smoothness"] = s

    @property
    def smoothness(self):
        return _SmoothFloat(self._v["smoothness"])

    def setSmoothUVs(self, smoothUVs, ret=None):
        self._v["smoothUVs"] = bool(smoothUVs)

    @property
    def smoothUVs(self):
        return _SmoothBool(self._v["smoothUVs"])

    def setPropEdgeHardness(self, propEdgeHardness, ret=None):
        self._v["propagateEdgeHardness"] = bool(propEdgeHardness)

    @property
    def propEdgeHardness(self):
        return _SmoothBool(self._v["propagateEdgeHardness"])

    def setKeepBorderEdge(self, keepBorderEdge, ret=None):
        self._v["keepBorder"] = bool(keepBorderEdge)

    @property
    def keepBorderEdge(self):
        return _SmoothBool(self._v["keepBorder"])

    def setKeepHardEdge(self, keepHardEdge, ret=None):
        self._v["keepHardEdges"] = bool(keepHardEdge)

    @property
    def keepHardEdge(self):
        return _SmoothBool(self._v["keepHardEdges"])

    def setBoundaryRule(self, rule, ret=None):
        if int(rule) in (MMeshSmoothOptions.kLegacy, MMeshSmoothOptions.kCreaseAll, MMeshSmoothOptions.kCreaseEdge):
            self._v["boundaryRule"] = int(rule)

    @property
    def boundaryRule(self):
        return _SmoothInt(self._v["boundaryRule"])

    def setOpenSubdivVertexBoundary(self, rule, ret=None):
        if int(rule) in (MMeshSmoothOptions.kNone, MMeshSmoothOptions.kSharpEdgesAndCorners, MMeshSmoothOptions.kSharpEdges, MMeshSmoothOptions.kAlwaysSharp):
            self._v["vertexBoundary"] = int(rule)

    @property
    def openSubdivVertexBoundary(self):
        return _SmoothInt(self._v["vertexBoundary"])

    def setOpenSubdivFaceVaryingBoundary(self, smoothing, ret=None):
        if int(smoothing) in (MMeshSmoothOptions.kNone, MMeshSmoothOptions.kSharpEdgesAndCorners, MMeshSmoothOptions.kSharpEdges, MMeshSmoothOptions.kAlwaysSharp):
            self._v["faceVaryingBoundary"] = int(smoothing)

    @property
    def openSubdivFaceVaryingBoundary(self):
        return _SmoothInt(self._v["faceVaryingBoundary"])

    def setOpenSubdivSmoothTriangles(self, smoothTriangles, ret=None):
        self._v["smoothTriangles"] = bool(smoothTriangles)

    @property
    def openSubdivSmoothTriangles(self):
        return _SmoothBool(self._v["smoothTriangles"])

    def setOpenSubdivCreaseMethod(self, method, ret=None):
        if int(method) in (MMeshSmoothOptions.kNormal, MMeshSmoothOptions.kChaikin):
            self._v["creaseMethod"] = int(method)

    @property
    def openSubdivCreaseMethod(self):
        return _SmoothInt(self._v["creaseMethod"])

    def setSubdivisionType(self, subdivision, ret=None):
        # 1.0 names the Catmull-Clark forms; the mesh commands take their own numbering, uniform being 1 there.
        mapped = {
            MMeshSmoothOptions.kCatmullClark: 0,
            MMeshSmoothOptions.kOpenSubdivCatmullClarkUniform: 1,
            MMeshSmoothOptions.kOpenSubdivCatmullClarkAdaptive: 2,
        }
        if int(subdivision) in mapped:
            self._v["subdivisionType"] = int(subdivision)
            self._v["method"] = mapped[int(subdivision)]

    @property
    def subdivisionType(self):
        return _SmoothInt(self._v["subdivisionType"])


_V1[_om2.MMeshSmoothOptions] = MMeshSmoothOptions


class MProfiler:
    """Process-wide timing events, categories and their recording, in the reference's units: nanosecond times."""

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

    _categories = []
    _events = []
    _open = {}
    _active = False
    _from_file = False
    _buffer = 10
    _origin = 0

    @staticmethod
    def className():
        return "MProfiler"

    @staticmethod
    def _find(name):
        for i, c in enumerate(MProfiler._categories):
            if c["name"] == name:
                return i
        return -1

    @staticmethod
    def addCategory(categoryName, categoryInfo=""):
        i = MProfiler._find(categoryName)
        if i >= 0:
            MProfiler._categories[i]["info"] = categoryInfo
            return i
        MProfiler._categories.append({"name": categoryName, "info": categoryInfo, "on": True})
        return len(MProfiler._categories) - 1

    @staticmethod
    def removeCategory(categoryName):
        i = MProfiler._find(categoryName)
        if i < 0:
            return -1
        MProfiler._categories.pop(i)
        return i

    @staticmethod
    def getAllCategories(categoryNames, categoryInfo=None):
        _arr_fill(categoryNames, [c["name"] for c in MProfiler._categories])
        if categoryInfo is not None:
            _arr_fill(categoryInfo, [c["info"] for c in MProfiler._categories])

    @staticmethod
    def getCategoryIndex(categoryName):
        return MProfiler._find(categoryName)

    @staticmethod
    def getCategoryName(categoryId):
        i = int(categoryId)
        return MProfiler._categories[i]["name"] if 0 <= i < len(MProfiler._categories) else ""

    @staticmethod
    def getCategoryInfo(categoryId):
        i = int(categoryId)
        return MProfiler._categories[i]["info"] if 0 <= i < len(MProfiler._categories) else ""

    @staticmethod
    def categoryRecording(category):
        i = category if isinstance(category, int) and not isinstance(category, bool) else MProfiler._find(category)
        return 0 <= i < len(MProfiler._categories) and MProfiler._categories[i]["on"]

    @staticmethod
    def setCategoryRecording(category, active):
        i = category if isinstance(category, int) and not isinstance(category, bool) else MProfiler._find(category)
        if 0 <= i < len(MProfiler._categories):
            MProfiler._categories[i]["on"] = bool(active)

    @staticmethod
    def _stamp():
        import time

        return time.perf_counter_ns() - MProfiler._origin

    @staticmethod
    def _watch(categoryId, colorIndex, eventName, description, signal):
        i = int(categoryId)
        if not MProfiler._active or not (0 <= i < len(MProfiler._categories)) or not MProfiler._categories[i]["on"]:
            return -1
        if MProfiler._origin == 0:
            import time

            MProfiler._origin = time.perf_counter_ns()
        import os
        import threading

        ev = {
            "time": MProfiler._stamp(),
            "duration": 0,
            "thread": threading.get_ident() & 0x7FFFFFFF,
            "cpu": (os.getpid() + threading.get_ident()) % (os.cpu_count() or 1),
            "name": eventName,
            "desc": description or "",
            "category": i,
            "color": int(colorIndex),
            "signal": bool(signal),
        }
        MProfiler._events.append(ev)
        return len(MProfiler._events) - 1

    @staticmethod
    def signalEvent(categoryId, colorIndex, eventName, description=""):
        MProfiler._watch(categoryId, colorIndex, eventName, description, True)

    @staticmethod
    def eventBegin(categoryId, colorIndex, eventName, description=""):
        import time

        ev = MProfiler._watch(categoryId, colorIndex, eventName, description, False)
        if ev >= 0:
            MProfiler._open[ev] = time.perf_counter_ns()
        return ev

    @staticmethod
    def eventEnd(eventId):
        import time

        e = int(eventId)
        if e in MProfiler._open:
            start = MProfiler._open.pop(e)
            now = time.perf_counter_ns()
            MProfiler._events[e]["duration"] = now - start
            MProfiler._events[e]["threadDuration"] = now - start
        elif 0 <= e < len(MProfiler._events):
            MProfiler._events[e]["signal"] = True

    @staticmethod
    def _event(index):
        i = int(index)
        return MProfiler._events[i] if 0 <= i < len(MProfiler._events) else None

    @staticmethod
    def getEventCount():
        return len(MProfiler._events)

    @staticmethod
    def getEventTime(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["time"] if ev else 0

    @staticmethod
    def getEventDuration(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["duration"] if ev else 0

    @staticmethod
    def getThreadDuration(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev.get("threadDuration", ev["duration"]) if ev else 0

    @staticmethod
    def getEventName(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["name"] if ev else ""

    @staticmethod
    def getDescription(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["desc"] if ev else ""

    @staticmethod
    def getEventCategory(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["category"] if ev else -1

    @staticmethod
    def getThreadId(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["thread"] if ev else -1

    @staticmethod
    def getCPUId(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["cpu"] if ev else -1

    @staticmethod
    def isSignalEvent(eventIndex):
        ev = MProfiler._event(eventIndex)
        return bool(ev and ev["signal"])

    @staticmethod
    def getColor(eventIndex):
        ev = MProfiler._event(eventIndex)
        return ev["color"] if ev else MProfiler.kColorCount

    @staticmethod
    def getBufferSize():
        return MProfiler._buffer

    @staticmethod
    def setBufferSize(sizeInMegaytes):
        size = int(sizeInMegaytes)
        if size <= 0:
            return MStatus(MStatus.kInvalidParameter)
        MProfiler._buffer = size
        return MStatus(MStatus.kSuccess)

    @staticmethod
    def recordingActive():
        return MProfiler._active

    @staticmethod
    def eventDataAvailable():
        return bool(MProfiler._events)

    @staticmethod
    def resetRecording():
        MProfiler._events.clear()
        MProfiler._open.clear()
        MProfiler._from_file = False
        return True

    @staticmethod
    def setRecordingActive(val):
        import time

        on = bool(val)
        if on and not MProfiler._active:
            MProfiler._origin = time.perf_counter_ns()
        MProfiler._active = on

    @staticmethod
    def saveRecording(fileName):
        import json

        try:
            with open(str(fileName), "w") as f:
                json.dump({
                    "version": 1,
                    "buffer": MProfiler._buffer,
                    "categories": MProfiler._categories,
                    "events": MProfiler._events,
                }, f)
            return True
        except OSError:
            return False

    @staticmethod
    def loadRecording(fileName):
        import json

        try:
            with open(str(fileName)) as f:
                data = json.load(f)
        except (OSError, ValueError):
            return False
        MProfiler._categories = [dict(c, on=c.get("on", True)) for c in data.get("categories", [])]
        MProfiler._events = list(data.get("events", []))
        MProfiler._open.clear()
        MProfiler._buffer = int(data.get("buffer", 10))
        MProfiler._from_file = True
        return True

    @staticmethod
    def isDataFromFile():
        return MProfiler._from_file

    @staticmethod
    def getNumberOfCPUs():
        import os

        return os.cpu_count() or 1


class MStringResource:
    """The plug-in string table: registerString records the default text under its plugin id and key, and getString
    answers it. Until MStringResourceId is a class of its own, an id is its (pluginId, keyString, defaultValue) triple,
    or any object with those three attributes."""

    __module__ = "aztek.OpenAztek"
    _strings = {}

    def __init__(self):
        self._ids = []

    @staticmethod
    def _parts(id):
        if isinstance(id, (tuple, list)) and len(id) >= 3:
            return (str(id[0]), str(id[1])), MString(id[2])
        try:
            return (str(getattr(id, "pluginId")), str(getattr(id, "key"))), MString(getattr(id, "defaultValue"))
        except AttributeError:
            _om2._fail(status="kInvalidParameter", message="A string resource id is its pluginId, key and defaultValue")

    @staticmethod
    def registerString(id):
        key, default = MStringResource._parts(id)
        MStringResource._strings[key] = default
        return MStatus()

    @staticmethod
    def getString(id, status):
        key, default = MStringResource._parts(id)
        if key in MStringResource._strings:
            _st(status)
            return MStringResource._strings[key]
        _st(status, MStatus.kFailure)
        return MString("")

    @staticmethod
    def className():
        return "MStringResource"


class MSharedPtr:
    """A shared handle to one object. Python erases the template parameter, so a handle holds any object: get answers
    it, bool says whether it holds one, reset drops it, and an attribute read passes through to the held object as
    operator-> does in C++."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, obj=None):
        if isinstance(obj, MSharedPtr):
            self._value = obj._value
        else:
            self._value = obj

    def get(self):
        return self._value

    def reset(self):
        self._value = None
        return None

    def __bool__(self):
        return self._value is not None

    def __getattr__(self, name):
        if name.startswith("_"):
            raise AttributeError(name)
        value = self.__dict__.get("_value")
        if value is None:
            raise AttributeError(name)
        return getattr(value, name)

    def __eq__(self, other):
        return self._value == (other._value if isinstance(other, MSharedPtr) else other)

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._value)

    def __repr__(self):
        return "aztek.OpenAztek.MSharedPtr(%r)" % (self._value,)

    @staticmethod
    def className():
        return "MSharedPtr"


class MaterialInputData:
    """The inputs a viewport shader receives for one material: its shininess, its four colours and whether it is
    transparent. It is a plain value object, as the documented public attributes make it."""

    __module__ = "aztek.OpenAztek"
    shininess = 0.0
    ambient = None
    diffuse = None
    emission = None
    specular = None
    hasTransparency = False

    def __init__(self, shininess=0.0, ambient=None, diffuse=None, emission=None, specular=None, hasTransparency=False):
        self.shininess = float(shininess)
        self.ambient = MColor(ambient) if ambient is not None else MColor()
        self.diffuse = MColor(diffuse) if diffuse is not None else MColor()
        self.emission = MColor(emission) if emission is not None else MColor()
        self.specular = MColor(specular) if specular is not None else MColor()
        self.hasTransparency = bool(hasTransparency)

    def __repr__(self):
        return "aztek.OpenAztek.MaterialInputData(%r, %r, %r, %r, %r, %r)" % (
            self.shininess, self.ambient, self.diffuse, self.emission, self.specular, self.hasTransparency)


class MTopologyClusterNode:
    """A node of a topology evaluation cluster. The host evaluates its dependency graph directly and keeps no
    topology clusters, so a cluster node stands for the one a caller builds: its evaluator is a fresh base evaluator,
    its owner graph is empty and asMObject answers the object the node was made from or a null object."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, node=None):
        self._node = MObject(node) if isinstance(node, MObject) else MObject()

    def evaluator(self, ReturnStatus=None):
        _st(ReturnStatus)
        try:
            import aztek.OpenAztekMPx as _ompx
            return _ompx.MPxTopologyEvaluator()
        except Exception:
            return None

    def ownerGraph(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MEvaluationGraph()

    def asMObject(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MObject(self._node) if isinstance(self._node, MObject) else MObject()

    @staticmethod
    def className():
        return "MTopologyClusterNode"


class MTemplateAction(_om2.MPxCommand):
    """A command template: the action is the subclass, and the template's command name and syntax are class data.
    Python has no template parameters, so a subclass sets commandName and commandSyntax, or the constructor takes
    them. doIt records its arguments and succeeds; a subclass replaces it with the action. registerCommand and
    deregisterCommand register the class through an MFnPlugin or a plug-in function set that already has one."""

    __module__ = "aztek.OpenAztek"
    commandName = ""
    commandSyntax = None

    def __init__(self, commandName="", commandSyntax=None):
        _om2.MPxCommand.__init__(self)
        if commandName:
            self.commandName = str(commandName)
        if commandSyntax is not None:
            self.commandSyntax = commandSyntax
        self._args = None

    def doIt(self, args):
        self._args = args
        return None

    def redoIt(self):
        return self.doIt(self._args)

    def undoIt(self):
        return None

    def isUndoable(self):
        return False

    @classmethod
    def creator(cls):
        return cls()

    @classmethod
    def syntaxCreator(cls):
        syntax = cls.commandSyntax
        if callable(syntax):
            return syntax()
        return syntax if syntax is not None else MSyntax()

    @classmethod
    def _command_name(cls):
        return cls.commandName or cls.__name__

    @classmethod
    def _plugin_of(cls, obj):
        if hasattr(obj, "registerCommand"):
            return obj
        from aztek.OpenAztekMPx import MFnPlugin
        return MFnPlugin(obj)

    @classmethod
    def registerCommand(cls, obj):
        try:
            cls._plugin_of(obj).registerCommand(cls._command_name(), cls.creator, cls.syntaxCreator)
            return MStatus()
        except Exception:
            return MStatus(MStatus.kFailure)

    @classmethod
    def deregisterCommand(cls, obj):
        try:
            cls._plugin_of(obj).deregisterCommand(cls._command_name())
            return MStatus()
        except Exception:
            return MStatus(MStatus.kFailure)


class MTemplateCommand(MTemplateAction):
    """A template action that is undoable: the host's undo stack takes it, and a subclass supplies undoIt and redoIt
    for its own action."""

    __module__ = "aztek.OpenAztek"

    def isUndoable(self):
        return True


class MTemplateCreateNodeCommand(MTemplateCommand):
    """A template command that creates a node of the template's node type (the NodeName parameter) and deletes it
    again on undo. Without a node type it records its arguments and creates nothing."""

    __module__ = "aztek.OpenAztek"
    nodeName = ""

    def __init__(self, nodeType="", commandName="", commandSyntax=None):
        MTemplateCommand.__init__(self, commandName, commandSyntax)
        self.nodeType = str(nodeType) if nodeType else self.nodeName
        self._node = ""

    def _create(self):
        if not self.nodeType:
            return ""
        import maya.cmds as cmds
        try:
            self._node = cmds.createNode(self.nodeType)
        except Exception:
            self._node = ""
        return self._node

    def doIt(self, args):
        self._args = args
        self._create()
        return None

    def redoIt(self):
        return self.doIt(self._args)

    def undoIt(self):
        if self._node:
            import maya.cmds as cmds
            try:
                cmds.delete(self._node)
            except Exception:
                pass
            self._node = ""
        return None


# The reference's 1.0 module also holds these names.
MStatus.kSuccess = 0
MFn.kInvalid = getattr(MFn, "kInvalid", 0)
MTesselationParams.fsDefaultTesselationParams = MTesselationParams()


# ---------------------------------------------------------------------------------------------------------------------
# Images

_IMG_DEFAULT_FORMAT = "iff"


def _image_name(value):
    return str(value)


def _image_format(pathname, output_format):
    ext = _image_name(pathname).rsplit(".", 1)[-1].lower() if "." in _image_name(pathname) else ""
    asked = str(output_format).lower() if output_format is not None else ""
    if asked in ("", _IMG_DEFAULT_FORMAT):
        asked = ext
    return {"jpg": "JPG", "jpeg": "JPG", "png": "PNG", "bmp": "BMP", "tga": "TGA", "tif": "TIFF", "tiff": "TIFF"}.get(asked, "")


def _image_qt():
    try:
        from PySide6 import QtGui
        return QtGui
    except Exception:
        return None


class _ImagePixels:
    """A byte or float pixel buffer that can be indexed, sliced and handed back to MImage."""

    __slots__ = ("_a", "_kind")

    def __init__(self, count, kind):
        import ctypes
        self._kind = kind
        self._a = (ctypes.c_ubyte * count)() if kind == "byte" else (ctypes.c_float * count)()

    def __len__(self):
        return len(self._a)

    def __getitem__(self, i):
        return self._a[i]

    def __setitem__(self, i, v):
        self._a[i] = v

    def __iter__(self):
        return iter(self._a)

    def _bytes(self):
        return bytes(memoryview(self._a).cast("B")) if self._kind == "byte" else bytes(memoryview(self._a).cast("B"))

    def _floats(self):
        return list(self._a)


class MImage:
    """An RGBA image and its optional depth map."""

    __module__ = "aztek.OpenAztek"
    kUnknown = 0
    kByte = 1
    kFloat = 2
    kNoFormat = 0
    kHeightFieldBumpFormat = 1
    kNormalMapBumpFormat = 2
    kUnknownFormat = 3

    def __init__(self, src=None):
        self._w = 0
        self._h = 0
        self._channels = 4
        self._type = self.kByte
        self._rgba = False
        self._pix = None
        self._fpix = None
        self._depth = None
        self._depth_w = 0
        self._depth_h = 0
        if isinstance(src, MImage):
            self._w, self._h, self._channels, self._type = src._w, src._h, src._channels, src._type
            self._rgba = src._rgba
            self._pix = _ImagePixels(len(src._pix), "byte") if src._pix is not None else None
            if self._pix is not None:
                for i, v in enumerate(src._pix):
                    self._pix[i] = v
            self._fpix = _ImagePixels(len(src._fpix), "float") if src._fpix is not None else None
            if self._fpix is not None:
                for i, v in enumerate(src._fpix):
                    self._fpix[i] = v
            self._depth = list(src._depth) if src._depth is not None else None
            self._depth_w, self._depth_h = src._depth_w, src._depth_h

    @staticmethod
    def className():
        return "MImage"

    def _set_size(self, width, height):
        self._w, self._h = int(width), int(height)
        self._pix = None
        self._fpix = None

    def _store_byte(self, data, width, height, channels):
        data = bytes(data)
        self._w, self._h, self._channels = int(width), int(height), int(channels)
        n = max(self._w * self._h * self._channels, 0)
        self._pix = _ImagePixels(n, "byte")
        self._fpix = None
        for i in range(min(n, len(data))):
            self._pix[i] = data[i]

    def _store_float(self, data, width, height, channels):
        data = list(data)
        self._w, self._h, self._channels = int(width), int(height), int(channels)
        n = max(self._w * self._h * self._channels, 0)
        self._fpix = _ImagePixels(n, "float")
        self._pix = None
        for i in range(min(n, len(data))):
            self._fpix[i] = float(data[i])

    def _rgba_bytes(self):
        if self._pix is not None:
            raw = bytearray(self._pix._bytes())
            if self._channels == 3:
                out = bytearray(self._w * self._h * 4)
                for p in range(self._w * self._h):
                    out[p * 4:p * 4 + 3] = raw[p * 3:p * 3 + 3]
                    out[p * 4 + 3] = 255
                return bytes(out)
            return bytes(raw)
        if self._fpix is not None:
            out = bytearray(self._w * self._h * 4)
            step = self._channels
            for p in range(self._w * self._h):
                for c in range(min(4, step)):
                    v = int(max(0.0, min(1.0, self._fpix[p * step + c])) * 255.0 + 0.5)
                    out[p * 4 + c] = v
                if step < 4:
                    out[p * 4 + 3] = 255
            return bytes(out)
        return b""

    def create(self, width, height, channels=4, type=kByte):
        if width < 0 or height < 0:
            _om2._fail(status="kInvalidParameter", message="The image size is negative")
        self._rgba = False
        if type == self.kFloat:
            self._store_float([0.0] * (int(width) * int(height) * int(channels)), width, height, channels)
            self._type = self.kFloat
        else:
            self._store_byte(bytes(int(width) * int(height) * int(channels)), width, height, channels)
            self._type = self.kByte
        return None

    def readFromFile(self, pathname, type=kByte):
        name = _image_name(pathname)
        QtGui = _image_qt()
        if QtGui is None:
            _om2._fail(status="kNotImplemented", message="Image files need Qt in this build")
        image = QtGui.QImage(name)
        if image.isNull():
            _om2._fail(status="kFailure", message="The image could not be read: %s" % (name,))
        image = image.convertToFormat(QtGui.QImage.Format_RGBA8888)
        width, height = image.width(), image.height()
        raw = bytes(image.bits())
        stride = image.bytesPerLine()
        if stride != width * 4:
            raw = b"".join(raw[y * stride:y * stride + width * 4] for y in range(height))
        if type == self.kFloat:
            self._store_float([b / 255.0 for b in raw], width, height, 4)
            self._type = self.kFloat
        else:
            self._store_byte(raw, width, height, 4)
            self._type = self.kByte
        self._rgba = True
        return None

    def readFromTextureNode(self, file_texture_object, type=kByte):
        try:
            plug = _om2.MFnDependencyNode(file_texture_object).findPlug("fileTextureName", False)
            name = plug.asString()
        except Exception:
            _om2._fail(status="kInvalidParameter", message="The object is not a file texture")
        if not name:
            _om2._fail(status="kFailure", message="The file texture has no image")
        return self.readFromFile(name, type)

    def getSize(self, width=None, height=None, status=None):
        if width is None:
            return (self._w, self._h)
        _put(width, self._w)
        _put(height, self._h)
        return None

    def pixelType(self):
        return self._type

    def pixels(self):
        if self._pix is None:
            return None
        return self._pix

    def floatPixels(self):
        if self._fpix is None:
            return None
        return self._fpix

    def setPixels(self, pixels, width, height):
        if pixels is None:
            _om2._fail(status="kInvalidParameter", message="No pixels were given")
        if hasattr(pixels, "_bytes"):
            data = pixels._bytes()
        elif isinstance(pixels, (bytes, bytearray, memoryview)):
            data = bytes(pixels)
        else:
            try:
                data = bytes(int(v) & 0xFF for v in pixels)
            except Exception:
                _om2._fail(status="kInvalidParameter", message="The pixels cannot be read")
        self._store_byte(data, width, height, 4)
        self._type = self.kByte
        return None

    def setFloatPixels(self, pixels, width, height, channels=4):
        if pixels is None:
            _om2._fail(status="kInvalidParameter", message="No pixels were given")
        if hasattr(pixels, "_floats"):
            data = pixels._floats()
        else:
            data = list(pixels)
        self._store_float(data, width, height, channels)
        self._type = self.kFloat
        return None

    def depth(self):
        return self._channels

    def getDepthMapSize(self, width=None, height=None, status=None):
        if width is None:
            return (self._depth_w, self._depth_h)
        _put(width, self._depth_w)
        _put(height, self._depth_h)
        return None

    def getDepthMapRange(self, min_value=None, max_value=None, status=None):
        if self._depth is None or not self._depth:
            lo, hi = 0.0, 1.0
        else:
            lo, hi = min(self._depth), max(self._depth)
        if min_value is None:
            return (lo, hi)
        _put(min_value, lo)
        _put(max_value, hi)
        return None

    def setDepthMap(self, depth, width, height):
        values = depth._floats() if hasattr(depth, "_floats") else list(depth)
        values = [float(v) for v in values[:int(width) * int(height)]]
        self._depth = values
        self._depth_w, self._depth_h = int(width), int(height)
        return None

    def depthMap(self, status=None):
        if self._depth is None:
            _om2._fail(status="kFailure", message="The image has no depth map")
        d = _ImagePixels(len(self._depth), "float")
        for i, v in enumerate(self._depth):
            d[i] = v
        return d

    def readDepthMap(self, pathname):
        name = _image_name(pathname)
        QtGui = _image_qt()
        if QtGui is None:
            _om2._fail(status="kNotImplemented", message="Image files need Qt in this build")
        image = QtGui.QImage(name)
        if image.isNull():
            _om2._fail(status="kFailure", message="The depth map could not be read: %s" % (name,))
        image = image.convertToFormat(QtGui.QImage.Format_Grayscale8)
        self._depth_w, self._depth_h = image.width(), image.height()
        raw = bytes(image.bits())
        stride = image.bytesPerLine()
        self._depth = [b / 255.0 for y in range(self._depth_h) for b in raw[y * stride:y * stride + self._depth_w]]
        return None

    def resize(self, width, height, preserveAspectRatio=True):
        if width == self._w and height == self._h:
            return None
        if width <= 0 or height <= 0:
            _om2._fail(status="kInvalidParameter", message="The image size is not positive")
        QtGui = _image_qt()
        raw = self._rgba_bytes()
        if QtGui is not None:
            image = QtGui.QImage(raw, self._w, self._h, self._w * 4, QtGui.QImage.Format_RGBA8888)
            mode = QtGui.Qt.KeepAspectRatio if preserveAspectRatio else QtGui.Qt.IgnoreAspectRatio
            image = image.scaled(int(width), int(height), mode, QtGui.Qt.SmoothTransformation)
            raw = bytes(image.bits())
            nw, nh = image.width(), image.height()
            stride = image.bytesPerLine()
            if stride != nw * 4:
                raw = b"".join(raw[y * stride:y * stride + nw * 4] for y in range(nh))
        else:
            nw, nh = int(width), int(height)
            out = bytearray(nw * nh * 4)
            for y in range(nh):
                sy = min(self._h - 1, y * self._h // nh)
                for x in range(nw):
                    sx = min(self._w - 1, x * self._w // nw)
                    out[(y * nw + x) * 4:(y * nw + x) * 4 + 4] = raw[(sy * self._w + sx) * 4:(sy * self._w + sx) * 4 + 4]
            raw = bytes(out)
        self._store_byte(raw, nw, nh, 4)
        self._type = self.kByte
        return None

    def filter(self, source_format, target_format, scale=1.0, offset=0.0):
        if not self.filterExists(source_format, target_format):
            _om2._fail(status="kFailure", message="The image filter is not available")
        raw = self._rgba_bytes()
        width, height = self._w, self._h
        out = bytearray(width * height * 4)
        height_at = lambda x, y: raw[(max(0, min(height - 1, y)) * width + max(0, min(width - 1, x))) * 4] / 255.0
        for y in range(height):
            for x in range(width):
                dx = (height_at(x + 1, y) - height_at(x - 1, y)) * scale
                dy = (height_at(x, y + 1) - height_at(x, y - 1)) * scale
                nx, ny, nz = -dx, -dy, 1.0
                length = (nx * nx + ny * ny + nz * nz) ** 0.5 or 1.0
                k = (y * width + x) * 4
                out[k] = int(max(0.0, min(1.0, nx / length * 0.5 + 0.5 + offset)) * 255.0 + 0.5)
                out[k + 1] = int(max(0.0, min(1.0, ny / length * 0.5 + 0.5 + offset)) * 255.0 + 0.5)
                out[k + 2] = int(max(0.0, min(1.0, nz / length * 0.5 + 0.5 + offset)) * 255.0 + 0.5)
                out[k + 3] = 255
        self._store_byte(out, width, height, 4)
        self._type = self.kByte
        return None

    @staticmethod
    def filterExists(source_format, target_format):
        return source_format == MImage.kHeightFieldBumpFormat and target_format == MImage.kNormalMapBumpFormat

    def writeToFile(self, pathname, output_format=_IMG_DEFAULT_FORMAT):
        name = _image_name(pathname)
        fmt = _image_format(name, output_format)
        if not fmt:
            _om2._fail(status="kFailure", message="The image format is not available")
        QtGui = _image_qt()
        if QtGui is None:
            _om2._fail(status="kNotImplemented", message="Image files need Qt in this build")
        raw = self._rgba_bytes()
        image = QtGui.QImage(raw, self._w, self._h, self._w * 4, QtGui.QImage.Format_RGBA8888)
        if not image.save(name, fmt):
            _om2._fail(status="kFailure", message="The image could not be written: %s" % (name,))
        return None

    def writeToFileWithDepth(self, pathname, output_format=_IMG_DEFAULT_FORMAT, write_depth=False):
        self.writeToFile(pathname, output_format)
        if write_depth and self._depth is not None:
            name = _image_name(pathname)
            base, dot, _ = name.rpartition(".")
            depth_name = (base if dot else name) + "_depth.png"
            depth = bytearray(int(max(0.0, min(1.0, v)) * 255.0 + 0.5) for v in self._depth)
            QtGui = _image_qt()
            if QtGui is not None:
                image = QtGui.QImage(bytes(depth), self._depth_w, self._depth_h, self._depth_w, QtGui.QImage.Format_Grayscale8)
                image.save(depth_name, "PNG")
        return None

    def release(self):
        self._w = self._h = 0
        self._channels = 4
        self._type = self.kByte
        self._rgba = False
        self._pix = self._fpix = None
        self._depth = None
        self._depth_w = self._depth_h = 0
        return None

    def verticalFlip(self):
        if self._w == 0 or self._h == 0:
            return None
        raw = self._rgba_bytes()
        out = bytearray(len(raw))
        row = self._w * 4
        for y in range(self._h):
            out[y * row:(y + 1) * row] = raw[(self._h - 1 - y) * row:(self._h - y) * row]
        self._store_byte(out, self._w, self._h, 4)
        self._type = self.kByte
        return None

    def setRGBA(self, rgba_format):
        self._rgba = bool(rgba_format)
        return None

    def isRGBA(self):
        return self._rgba

    def haveDepth(self):
        return self._depth is not None

    def convertPixelFormat(self, type, scale=1.0, offset=0.0):
        if type == self.kFloat:
            if self._fpix is not None:
                return None
            raw = self._rgba_bytes()
            self._store_float([b / 255.0 * scale + offset for b in raw], self._w, self._h, 4)
            self._type = self.kFloat
        else:
            if self._pix is not None:
                return None
            raw = self._rgba_bytes() if self._fpix is None else None
            if raw is None:
                out = bytearray(self._w * self._h * 4)
                step = self._channels
                for p in range(self._w * self._h):
                    for c in range(min(4, step)):
                        v = (self._fpix[p * step + c] - offset) / (scale if scale else 1.0)
                        out[p * 4 + c] = int(max(0.0, min(1.0, v)) * 255.0 + 0.5)
                    if step < 4:
                        out[p * 4 + 3] = 255
                raw = bytes(out)
            self._store_byte(raw, self._w, self._h, 4)
            self._type = self.kByte
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Lights

_LIGHT_VALUES = {}


def _light_attr(self, name, default=0.0):
    try:
        value = _om2._cmds.getAttr(self._nm() + "." + name)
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


def _light_color_attr(self, name):
    value = _LIGHT_VALUES.get((self._id(), name)) or _light_attr(self, name, (0.0, 0.0, 0.0))
    if isinstance(value, (int, float)):
        return MColor(float(value), float(value), float(value), 1.0)
    return MColor(value[0], value[1], value[2], 1.0)


def _light_set_attr(self, name, value):
    if isinstance(value, (list, tuple)):
        _om2._cmds.setAttr(self._nm() + "." + name, float(value[0]), float(value[1]), float(value[2]))
    else:
        _om2._cmds.setAttr(self._nm() + "." + name, value)
    return None


def _light_set_color_attr(self, name, value):
    return _light_set_attr(self, name, (value.r, value.g, value.b))


def _light_direction(self, instance=0, space=MSpace.kWorld, status=None):
    _ns_status(status)
    if space == MSpace.kObject:
        return MFloatVector(0.0, 0.0, -1.0)
    m = _om2._api("dag.matrices", id=self._id())["world"]
    if "directional" in _om2.MFnDependencyNode.typeName.fget(self):
        d = (-m[8], -m[9], -m[10])
    else:
        d = (-m[12], -m[13], -m[14])
    length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) ** 0.5
    if length == 0.0:
        return MFloatVector(0.0, 0.0, 0.0)
    return MFloatVector(d[0] / length, d[1] / length, d[2] / length)


class _MIFIUnset:
    pass


_MIFI_UNSET = _MIFIUnset()


class MImageFileInfo:
    """An image file's size and pixel description, filled once and then read back."""

    __module__ = "aztek.OpenAztek"
    kHwTextureUnknown = 0
    kHwTexture1D = 1
    kHwTexture2D = 2
    kHwTexture3D = 3
    kHwTextureRectangle = 4
    kHwTextureCubeMap = 5
    kImageTypeUnknown = 0
    kImageTypeColor = 1
    kImageTypeNormal = 2
    kImageTypeBump = 3

    def __init__(self, other=None):
        self._width = 0
        self._height = 0
        self._channels = 0
        self._images = 0
        self._pixel = MImage.kByte
        self._image = MImageFileInfo.kImageTypeUnknown
        self._hardware = MImageFileInfo.kHwTextureUnknown
        self._alpha = False
        self._mips = False
        if isinstance(other, MImageFileInfo):
            self.__dict__.update(other.__dict__)

    @staticmethod
    def className():
        return "MImageFileInfo"

    def width(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._width
        self._width = int(value)
        return None

    def height(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._height
        self._height = int(value)
        return None

    def channels(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._channels
        self._channels = int(value)
        return None

    def numberOfImages(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._images
        self._images = int(value)
        return None

    def pixelType(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._pixel
        if value not in (MImage.kUnknown, MImage.kByte, MImage.kFloat):
            raise RuntimeError("(kInvalidParameter): Unknown pixel type")
        self._pixel = int(value)
        return None

    def imageType(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._image
        if value not in (self.kImageTypeUnknown, self.kImageTypeColor, self.kImageTypeNormal, self.kImageTypeBump):
            raise RuntimeError("(kInvalidParameter): Unknown image type")
        self._image = int(value)
        return None

    def hardwareType(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._hardware
        if not 0 <= int(value) <= self.kHwTextureCubeMap:
            raise RuntimeError("(kInvalidParameter): Unknown hardware texture type")
        self._hardware = int(value)
        return None

    def hasAlpha(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._alpha
        self._alpha = bool(value)
        return None

    def hasMipMaps(self, value=_MIFI_UNSET):
        if value is _MIFI_UNSET:
            return self._mips
        self._mips = bool(value)
        return None


class MFnLight(MFnDagNode):
    """A light shape's colour, intensity, shadows and output values."""

    __module__ = "aztek.OpenAztek"

    def setObject(self, obj):
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                try:
                    path.extendToShape()
                except RuntimeError:
                    _om2._fail()
            self._path = path
            self._obj = path.node()
            return self
        return MFnDagNode.setObject(self, obj)

    def _check(self, obj):
        MFnDagNode._check(self, obj)
        if not obj.hasFn(MFn.kLight):
            _om2._fail()

    def color(self, status=None):
        _ns_status(status)
        return _light_color_attr(self, "color")

    def setColor(self, col):
        return _light_set_color_attr(self, "color", col)

    def intensity(self, status=None):
        _ns_status(status)
        return float(_light_attr(self, "intensity", 1.0))

    def setIntensity(self, intens):
        return _light_set_attr(self, "intensity", float(intens))

    def useRayTraceShadows(self, status=None):
        _ns_status(status)
        return bool(_light_attr(self, "useRayTraceShadows", True))

    def setUseRayTraceShadows(self, value):
        return _light_set_attr(self, "useRayTraceShadows", bool(value))

    def shadowColor(self, status=None):
        _ns_status(status)
        return _light_color_attr(self, "shadowColor")

    def setShadowColor(self, col):
        return _light_set_color_attr(self, "shadowColor", col)

    def centerOfIllumination(self, status=None):
        _ns_status(status)
        return float(_light_attr(self, "centerOfIllumination", 5.0))

    def setCenterOfIllumination(self, dist):
        return _light_set_attr(self, "centerOfIllumination", float(dist))

    def numShadowSamples(self, status=None):
        _ns_status(status)
        return int(_light_attr(self, "shadowRays", 1))

    def setNumShadowSamples(self, count):
        return _light_set_attr(self, "shadowRays", int(count))

    def rayDepthLimit(self, status=None):
        _ns_status(status)
        return int(_light_attr(self, "rayDepthLimit", 3))

    def setRayDepthLimit(self, limit):
        return _light_set_attr(self, "rayDepthLimit", int(limit))

    def opticalFXvisibility(self, status=None):
        _ns_status(status)
        return _light_color_attr(self, "opticalFXvisibility")

    def setOpticalFXvisibility(self, visibility):
        _LIGHT_VALUES[(self._id(), "opticalFXvisibility")] = (visibility.r, visibility.g, visibility.b)
        return None

    def lightIntensity(self, status=None):
        _ns_status(status)
        if self.typeName() == "ambientLight":
            return MColor(0.0, 0.0, 0.0, 1.0)
        c = self.color()
        return MColor(c.r * self.intensity(), c.g * self.intensity(), c.b * self.intensity(), 1.0)

    def lightDirection(self, instance=0, space=MSpace.kWorld, status=None):
        return _light_direction(self, instance, space, status)

    def lightAmbient(self, status=None):
        _ns_status(status)
        return self.typeName() == "ambientLight"

    def lightDiffuse(self, status=None):
        _ns_status(status)
        return self.typeName() != "ambientLight"

    def lightSpecular(self, status=None):
        _ns_status(status)
        return self.typeName() != "ambientLight"

    @staticmethod
    def className():
        return "MFnLight"


# ---------------------------------------------------------------------------------------------------------------------
# Camera sets

_CAMERA_SETS = {}
_CAMERA_SET_COUNT = [0]


def _camset_layers(self):
    key = self._id()
    layers = _CAMERA_SETS.get(key)
    if layers is None:
        layers = _CAMERA_SETS[key] = []
    return layers


def _camset_camera_id(value):
    if isinstance(value, _om2.MDagPath):
        return value.fullPathName()
    if isinstance(value, _om2.MObject):
        info = _om2._api("node.info", id=value._id)
        return info["path"] if info else ""
    return str(value)


def _camset_camera_path(value):
    return _om2.MDagPath._of(_om2._node_id_named(value))


def _camset_check(self, index):
    layers = _camset_layers(self)
    if not 0 <= index < len(layers):
        _om2._fail(status="kInvalidParameter", message="The layer index is out of range")
    return layers[index]


def _camset_add(self, index, camera, scene_data=None):
    layer = {"camera": _camset_camera_id(camera), "set": MObject(scene_data) if scene_data is not None else MObject(), "active": True, "order": -1, "clear_depth": True}
    layers = _camset_layers(self)
    if index is None or index >= len(layers):
        layers.append(layer)
    else:
        layers.insert(max(0, int(index)), layer)
    return None


def _camset_create_node(name=None):
    if not name:
        _CAMERA_SET_COUNT[0] += 1
        name = "cameraSet%d" % (_CAMERA_SET_COUNT[0],)
    node = _om2._cmds.createNode("transform", n=str(name), skipSelect=True)
    id = _om2._node_id_named(node)
    _CAMERA_SETS[id] = []
    return _om2._node_object(id)


def _camset_create(self, *args, **kw):
    status = kw.get("status")
    args = list(args)
    if args and isinstance(args[-1], MStatus):
        status = args.pop()
    name = None
    cameras = None
    sets = None
    for value in args:
        if isinstance(value, str):
            name = value
        elif isinstance(value, (list, tuple)) and value and isinstance(value[0], _om2.MObject) and value[0]._kind == "attr":
            sets = value
        elif isinstance(value, (list, tuple)):
            cameras = value
        elif isinstance(value, _om2.MDagPathArray):
            cameras = value
        elif isinstance(value, _om2.MObjectArray):
            sets = value
    obj = _camset_create_node(name)
    self.setObject(obj)
    if cameras:
        for i, path in enumerate(cameras):
            _camset_add(self, None, path, sets[i] if sets is not None and i < len(sets) else None)
    _ns_status(status)
    return self.object()


def _camset_append(self, camera, scene_data=None):
    _camset_add(self, None, camera, scene_data)
    return None


def _camset_insert(self, index, camera, scene_data=None):
    _camset_add(self, int(index), camera, scene_data)
    return None


def _camset_delete(self, index):
    layers = _camset_layers(self)
    if not 0 <= index < len(layers):
        _om2._fail(status="kInvalidParameter", message="The layer index is out of range")
    layers.pop(index)
    return None


def _camset_clear(self):
    _CAMERA_SETS[self._id()] = []
    return None


def _camset_num_layers(self, status=None):
    _ns_status(status)
    return len(_camset_layers(self))


def _camset_set_camera(self, index, camera):
    _camset_check(self, index)["camera"] = _camset_camera_id(camera)
    return None


def _camset_get_camera(self, index, camera, status=None):
    _ns_status(status)
    path = _camset_camera_path(_camset_check(self, index)["camera"])
    _copy(camera, path)
    return None


def _camset_set_scene(self, index, scene_data):
    _camset_check(self, index)["set"] = MObject(scene_data)
    return None


def _camset_get_scene(self, index, scene_data, status=None):
    _ns_status(status)
    _copy(scene_data, _camset_check(self, index)["set"])
    return None


def _camset_set_active(self, index, active):
    _camset_check(self, index)["active"] = bool(active)
    return None


def _camset_is_active(self, index, status=None):
    _ns_status(status)
    return bool(_camset_check(self, index)["active"])


def _camset_set_order(self, index, order):
    _camset_check(self, index)["order"] = int(order)
    return None


def _camset_get_order(self, index, order, status=None):
    _ns_status(status)
    _put(order, int(_camset_check(self, index)["order"]))
    return None


def _camset_sorted(self, indices, status=None):
    _ns_status(status)
    layers = _camset_layers(self)
    order = sorted(range(len(layers)), key=lambda i: layers[i]["order"], reverse=True)
    _arr_fill(indices, order)
    return None


def _camset_set_depth(self, index, depth):
    _camset_check(self, index)["clear_depth"] = bool(depth)
    return None


def _camset_get_depth(self, index, depth, status=None):
    _ns_status(status)
    _put(depth, bool(_camset_check(self, index)["clear_depth"]))
    return None


class MFnNonAmbientLight(MFnLight):
    """A light that is not an ambient light: its distance decay rate."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, object=None, ret=None):
        MFnDagNode.__init__(self)
        if object is not None:
            self.setObject(object)

    def setObject(self, obj):
        MFnLight.setObject(self, obj)
        if str(_om2.MFnDependencyNode(self._obj).typeName) == "ambientLight":
            _om2._fail(message="The object is an ambient light, not a non-ambient light")
        return self

    def type(self):
        return MFn.kNonAmbientLight

    def decayRate(self, status=None):
        _ns_status(status)
        return int(_light_attr(self, "decayRate", 0))

    def setDecayRate(self, decay_rate):
        return _light_set_attr(self, "decayRate", int(decay_rate))

    @staticmethod
    def className():
        return "MFnNonAmbientLight"


class MFnCameraSet(MFnDependencyNode):
    """A camera set: its ordered camera layers and each layer's active and depth state."""

    __module__ = "aztek.OpenAztek"

    def type(self):
        return _om2.MFn.kCameraSet

    def create(self, *args, **kw):
        return _camset_create(self, *args, **kw)

    def appendLayer(self, camera, scene_data=None):
        return _camset_append(self, camera, scene_data)

    def insertLayer(self, index, camera, scene_data=None):
        return _camset_insert(self, index, camera, scene_data)

    def deleteLayer(self, index):
        return _camset_delete(self, index)

    def clear(self):
        return _camset_clear(self)

    def getNumLayers(self, status=None):
        return _camset_num_layers(self, status)

    def setLayerCamera(self, index, camera):
        return _camset_set_camera(self, index, camera)

    def getLayerCamera(self, index, camera, status=None):
        return _camset_get_camera(self, index, camera, status)

    def setLayerSceneData(self, index, scene_data):
        return _camset_set_scene(self, index, scene_data)

    def getLayerSceneData(self, index, scene_data, status=None):
        return _camset_get_scene(self, index, scene_data, status)

    def setLayerActive(self, index, active):
        return _camset_set_active(self, index, active)

    def isLayerActive(self, index, status=None):
        return _camset_is_active(self, index, status)

    def setLayerOrder(self, index, order):
        return _camset_set_order(self, index, order)

    def getLayerOrder(self, index, order, status=None):
        return _camset_get_order(self, index, order, status)

    def getSortedIndices(self, indices, status=None):
        return _camset_sorted(self, indices, status)

    def setLayerClearDepthValue(self, index, depth):
        return _camset_set_depth(self, index, depth)

    def getLayerClearDepthValue(self, index, depth, status=None):
        return _camset_get_depth(self, index, depth, status)

    @staticmethod
    def className():
        return "MFnCameraSet"


# ---------------------------------------------------------------------------------------------------------------------
# Attribute pattern arrays


class _AttributePatternIterator:
    __slots__ = ("_a", "_i")

    def __init__(self, array, at, end=False):
        self._a = array
        self._i = len(array) if end else at

    def isDone(self):
        return self._i >= len(self._a)

    def next(self):
        self._i += 1
        return self

    def item(self):
        if self.isDone():
            _om2._fail(status="kInvalidParameter", message="The iterator is past the end")
        return self._a[self._i]

    def __iter__(self):
        return self

    def __next__(self):
        if self.isDone():
            raise StopIteration
        value = self._a[self._i]
        self._i += 1
        return value


class MAttributePatternArray(_om2._Array):
    """An array of attribute patterns, with the reference's value-index insert order."""

    __module__ = "aztek.OpenAztek"
    _item = staticmethod(lambda x: x)
    _blank = staticmethod(lambda: None)

    def __init__(self, *args):
        list.__init__(self)
        self._increment = 0
        if not args:
            return
        if len(args) == 2:
            list.extend(self, [self._item(args[1]) for _ in range(args[0])])
        elif isinstance(args[0], int):
            list.extend(self, [self._blank() for _ in range(args[0])])
        else:
            list.extend(self, [self._item(x) for x in args[0]])

    def length(self):
        return len(self)

    def set(self, element, index):
        list.__setitem__(self, int(index), self._item(element))
        return None

    def begin(self):
        return _AttributePatternIterator(self, 0)

    def end(self):
        return _AttributePatternIterator(self, len(self))

    def cbegin(self):
        return self.begin()

    def cend(self):
        return self.end()

    def sizeIncrement(self, value=None):
        if value is None:
            return getattr(self, "_increment", 0)
        self._increment = int(value)
        return None

    def setSizeIncrement(self, value):
        self._increment = int(value)
        return None

    @staticmethod
    def className():
        return "MAttributePatternArray"


# ---------------------------------------------------------------------------------------------------------------------
# References

_REFERENCE_IGNORE_EDITS = [False]


def _reference_name(self):
    return _om2.MFnDependencyNode.name(self)


def _reference_query(self, **flags):
    return _om2._cmds.referenceQuery(_reference_name(self), **flags)


def _reference_file_name(self, resolved_name, include_path, include_copy_number, status=None):
    _ns_status(status)
    kw = {"filename": True}
    if not resolved_name:
        kw["unresolvedName"] = True
    if not include_path:
        kw["shortName"] = True
    if not include_copy_number:
        kw["withoutCopyNumber"] = True
    try:
        return str(_reference_query(self, **kw))
    except RuntimeError:
        _om2._fail(status="kFailure", message="The object is not a valid reference")


def _reference_namespace(self, short_name, status=None):
    _ns_status(status)
    try:
        return str(_reference_query(self, namespace=True, shortName=bool(short_name)))
    except RuntimeError:
        _om2._fail(status="kFailure", message="The object is not a valid reference")


def _reference_parent_file(self, resolved_name, include_path, include_copy_number, status=None):
    _ns_status(status)
    kw = {"filename": True, "parent": True}
    if not resolved_name:
        kw["unresolvedName"] = True
    if not include_path:
        kw["shortName"] = True
    if not include_copy_number:
        kw["withoutCopyNumber"] = True
    try:
        value = _reference_query(self, **kw)
    except RuntimeError:
        return ""
    return "" if value is None else str(value)


def _reference_parent(self, status=None):
    _ns_status(status)
    try:
        name = _reference_query(self, referenceNode=True, parent=True)
    except RuntimeError:
        return MObject()
    return _reference_object(name) if name else MObject()


def _reference_object(name):
    if not name:
        return MObject()
    try:
        return _om2._node_object(_om2._node_id_named(str(name)))
    except RuntimeError:
        return MObject()


def _reference_contains(self, node, exactly=False, status=None):
    _ns_status(status)
    if not isinstance(node, _om2.MObject):
        return False
    info = _om2._api("node.info", id=node._id)
    if not info:
        return False
    names = list(_reference_query(self, nodes=True))
    if exactly:
        return info["name"] in names or info["full"] in names
    wanted = {info["name"], info["path"], info["full"]}
    return any(n in wanted or n.rsplit("|", 1)[-1] in wanted for n in names)


def _reference_nodes(self, nodes, status=None):
    _ns_status(status)
    made = []
    for name in _reference_query(self, nodes=True):
        try:
            made.append(_om2._node_object(_om2._node_id_named(str(name))))
        except RuntimeError:
            pass
    _arr_fill(nodes, made)
    return None


def _reference_loaded(self, status=None):
    _ns_status(status)
    try:
        return bool(_reference_query(self, isLoaded=True))
    except RuntimeError:
        return False


def _reference_locked(self, status=None):
    _ns_status(status)
    try:
        return bool(_om2._cmds.getAttr(_reference_name(self) + ".locked"))
    except Exception:
        return False


def _reference_export_edits(self, status=None):
    _ns_status(status)
    try:
        return bool(_reference_query(self, isExportEdits=True))
    except RuntimeError:
        return False


class MFnReference(MFnDependencyNode):
    """A reference node: its file, namespace, parent and the nodes it brought in."""

    __module__ = "aztek.OpenAztek"

    def isValidReference(self, status=None):
        _ns_status(status)
        try:
            _reference_query(self, referenceNode=True)
            return True
        except RuntimeError:
            return False

    def fileName(self, resolved_name=True, include_path=True, include_copy_number=True, status=None):
        return _reference_file_name(self, resolved_name, include_path, include_copy_number, status)

    def associatedNamespace(self, short_name=False, status=None):
        return _reference_namespace(self, short_name, status)

    def parentFileName(self, resolved_name=True, include_path=True, include_copy_number=True, status=None):
        return _reference_parent_file(self, resolved_name, include_path, include_copy_number, status)

    def parentReference(self, status=None):
        return _reference_parent(self, status)

    def parentAssembly(self, status=None):
        _ns_status(status)
        return MObject()

    def containsNode(self, node, status=None):
        return _reference_contains(self, node, False, status)

    def containsNodeExactly(self, node, status=None):
        return _reference_contains(self, node, True, status)

    def nodes(self, nodes, status=None):
        return _reference_nodes(self, nodes, status)

    def isLoaded(self, status=None):
        return _reference_loaded(self, status)

    def isLocked(self, status=None):
        return _reference_locked(self, status)

    def isExportEditsFile(self, status=None):
        return _reference_export_edits(self, status)

    @staticmethod
    def ignoreReferenceEdits():
        return _REFERENCE_IGNORE_EDITS[0]

    @staticmethod
    def setIgnoreReferenceEdits(ignore_edits):
        _REFERENCE_IGNORE_EDITS[0] = bool(ignore_edits)
        return None

    @staticmethod
    def className():
        return "MFnReference"
def _iff_tag_bytes(tag):
    """A four-byte chunk id from an int, a four-character string or a tag object."""
    if isinstance(tag, bytes):
        return tag[:4].ljust(4, b" ")
    if isinstance(tag, str):
        return tag.encode("latin-1", "replace")[:4].ljust(4, b" ")
    if isinstance(tag, int):
        return tag.to_bytes(4, "big", signed=False)
    for name in ("_tag", "tag", "_value", "value"):
        if hasattr(tag, name):
            return _iff_tag_bytes(getattr(tag, name))
    raise TypeError("A chunk tag is a four-byte value")


def _iff_tag_text(raw):
    return raw.decode("latin-1")


def _iff_write_tag(dst, raw):
    """Fills a passed tag holder with the four-character id, or gives the id back when there is none."""
    text = _iff_tag_text(raw)
    if dst is None:
        return text
    try:
        if isinstance(dst, list):
            dst[:] = [text]
        elif isinstance(dst, bytearray):
            dst[:] = raw
        else:
            for name in ("_tag", "tag", "_value", "value"):
                if hasattr(dst, name):
                    setattr(dst, name, text)
                    break
    except Exception:
        pass
    return None


class MIffFile:
    """A read-only IFF file: its groups, chunks and the numbers inside them, all big-endian."""

    def __init__(self, fileName=None):
        self._data = None
        self._groups = []
        self._at = 0
        self._chunk = None
        self._chunk_at = 0
        if fileName is not None:
            self.open(fileName)

    @staticmethod
    def className():
        return "MIffFile"

    def open(self, fileName):
        try:
            with open(fileName, "rb") as fh:
                self._data = fh.read()
        except OSError as e:
            raise RuntimeError("(kFailure): " + str(e))
        self._groups = []
        self._at = 0
        self._chunk = None
        self._chunk_at = 0
        return None

    def close(self):
        self._data = None
        self._groups = []
        self._at = 0
        self._chunk = None
        self._chunk_at = 0
        return None

    def isActive(self):
        return self._data is not None

    def _end(self):
        return self._groups[-1] if self._groups else len(self._data or b"")

    def _header(self, at):
        if self._data is None or at + 8 > len(self._data):
            _om2._fail(status="kFailure", message="Unexpected end of file")
        raw = self._data[at : at + 4]
        size = int.from_bytes(self._data[at + 4 : at + 8], "big")
        return raw, size

    def beginReadGroup(self, tag=None, type=None):
        raw, size = self._header(self._at)
        if self._at + 8 + size > len(self._data):
            _om2._fail(status="kFailure", message="Unexpected end of file")
        kind = self._data[self._at + 8 : self._at + 12]
        end = self._at + 8 + size
        self._groups.append(end)
        self._at = self._at + 12
        self._chunk = None
        got = (_iff_tag_text(raw), _iff_tag_text(kind))
        if tag is None and type is None:
            return got
        _iff_write_tag(tag, raw)
        _iff_write_tag(type, kind)
        return None

    def endReadGroup(self):
        if self._groups:
            self._at = self._groups.pop()
        self._chunk = None
        return None

    def getChunk(self, tag=None, byteCount=None):
        want = None if tag is None else _iff_tag_bytes(tag)
        limit = self._end()
        while self._at + 8 <= limit:
            raw, size = self._header(self._at)
            data_at = self._at + 8
            end = data_at + size
            if end > len(self._data):
                break
            if want is None or raw == want:
                body = self._data[data_at:end]
                self._chunk = body
                self._chunk_at = 0
                self._at = end + (size & 1)
                if byteCount is not None:
                    _put(byteCount, size)
                return body
            self._at = end + (size & 1)
        _om2._fail(status="kFailure", message="Chunk not found")

    def beginGet(self, tag=None, byteCount=None):
        self.getChunk(tag, byteCount)
        return None

    def endGet(self):
        self._chunk = None
        self._chunk_at = 0
        return None

    def _take(self, count):
        if self._chunk is not None:
            body = self._chunk[self._chunk_at : self._chunk_at + count]
            self._chunk_at += len(body)
            return body
        if self._data is None:
            _om2._fail(status="kFailure", message="Invalid object")
        body = self._data[self._at : self._at + count]
        self._at += len(body)
        return body

    def get(self, buf, byteCount, stat=None):
        body = self._take(int(byteCount))
        try:
            if isinstance(buf, bytearray):
                buf[:] = body
            elif isinstance(buf, list):
                buf[:] = list(body)
            else:
                buf[: len(body)] = body
        except Exception:
            pass
        return len(body)

    def _number(self, width, decode, out):
        body = self._take(width)
        if len(body) < width:
            _om2._fail(status="kFailure", message="Unexpected end of file")
        value = decode(body)
        if out is None:
            return value
        _put(out, value)
        return None

    def iffGetShort(self, result=None):
        return self._number(2, lambda b: int.from_bytes(b, "big", signed=True), result)

    def iffGetInt(self, result=None):
        return self._number(4, lambda b: int.from_bytes(b, "big", signed=True), result)

    def iffGetFloat(self, result=None):
        return self._number(4, lambda b: _struct.unpack(">f", b)[0], result)


class MPointOnNurbs:
    """A point on a NURBS surface: its position, its parameters and its normal."""

    __module__ = "aztek.OpenAztek"
    __slots__ = ("point", "u", "v", "normal")

    def __init__(self, point=None, u=0.0, v=0.0, normal=None):
        self.point = MPoint(point) if point is not None else MPoint()
        self.u = float(u)
        self.v = float(v)
        self.normal = MVector(normal) if normal is not None else MVector()

    def __repr__(self):
        return "MPointOnNurbs(%r, %r, %r)" % (self.point, self.u, self.v)


def _ni_ray_hit(origin, direction, a, b, c):
    """The distance along a ray to a triangle, or None: Moller-Trumbore."""
    e1 = b - a
    e2 = c - a
    pvec = direction ^ e2
    det = e1 * pvec
    if abs(det) < 1e-12:
        return None
    inv = 1.0 / det
    tvec = origin - a
    u = (tvec * pvec) * inv
    if u < -1e-9 or u > 1.0 + 1e-9:
        return None
    qvec = tvec ^ e1
    v = (direction * qvec) * inv
    if v < -1e-9 or u + v > 1.0 + 1e-9:
        return None
    t = (e2 * qvec) * inv
    if t < -1e-9:
        return None
    return t, u, v


class MNurbsIntersector:
    """Closest points and ray hits on a NURBS surface.

    The host evaluates surfaces but has no intersection structure, so ray hits come from a grid of surface samples
    split into triangles: a hit is accurate to the sample spacing, not to a root finder.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        self._fn = None
        self._matrix = MMatrix()
        self._inverse = MMatrix()

    @staticmethod
    def className():
        return "MNurbsIntersector"

    def create(self, nurbsObject, matrix=None):
        obj = nurbsObject
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            obj = path.node()
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kNurbsSurface):
            _om2._fail(message="The object is not a NURBS surface")
        self._fn = _om2.MFnNurbsSurface(obj)
        self._matrix = MMatrix(matrix) if matrix is not None else MMatrix()
        self._inverse = self._matrix.inverse()
        return None

    def isCreated(self):
        return self._fn is not None

    def _need(self):
        if self._fn is None:
            _om2._fail(status="kFailure", message="The intersector has no surface")
        return self._fn

    def _to_world(self, point):
        return MPoint(point) * self._matrix

    def _to_local_vector(self, vector):
        return MVector(vector) * self._inverse

    def getClosestPoint(self, point, nurbsPoint, maxDistance=1.7976931348623157e308):
        fn = self._need()
        local = MPoint(point) * self._inverse
        found, u, v = fn.closestPoint(local)
        distance = MPoint(found).distanceTo(local)
        if distance > float(maxDistance):
            _om2._fail(status="kFailure", message="No point is within the maximum distance")
        if isinstance(nurbsPoint, MPointOnNurbs):
            nurbsPoint.point = self._to_world(found)
            nurbsPoint.u = float(u)
            nurbsPoint.v = float(v)
            nurbsPoint.normal = MVector(fn.normal(u, v)) * self._matrix
        else:
            _om2._fail(message="getClosestPoint needs an MPointOnNurbs to fill")
        return None

    def _hits(self, origin, direction, tolerance):
        fn = self._need()
        u0, u1 = fn.knotDomainInU
        v0, v1 = fn.knotDomainInV
        n = 24
        grid = []
        for i in range(n + 1):
            u = u0 + (u1 - u0) * i / n
            row = []
            for j in range(n + 1):
                v = v0 + (v1 - v0) * j / n
                row.append(fn.getPointAtParam(u, v))
            grid.append(row)
        hits = []
        for i in range(n):
            for j in range(n):
                ua, ub = u0 + (u1 - u0) * i / n, u0 + (u1 - u0) * (i + 1) / n
                va, vb = v0 + (v1 - v0) * j / n, v0 + (v1 - v0) * (j + 1) / n
                corners = ((grid[i][j], ua, va), (grid[i + 1][j], ub, va), (grid[i + 1][j + 1], ub, vb), (grid[i][j + 1], ua, vb))
                for tri in ((0, 1, 2), (0, 2, 3)):
                    a, uu_a, vv_a = corners[tri[0]]
                    b, uu_b, vv_b = corners[tri[1]]
                    c, uu_c, vv_c = corners[tri[2]]
                    got = _ni_ray_hit(origin, direction, a, b, c)
                    if got is None:
                        continue
                    t, ba, bb = got
                    point = origin + direction * t
                    u = uu_a + (uu_b - uu_a) * ba + (uu_c - uu_a) * bb
                    v = vv_a + (vv_b - vv_a) * ba + (vv_c - vv_a) * bb
                    hits.append((t, u, v, point))
        hits.sort(key=lambda h: h[0])
        out = []
        for hit in hits:
            if out and abs(hit[0] - out[-1][0]) <= max(float(tolerance), 1e-5):
                continue
            out.append(hit)
        return out

    def getIntersects(self, rayStartingPoint, alongThisDirection, uArray, vArray, points, tolerance):
        origin = MPoint(rayStartingPoint) * self._inverse
        direction = self._to_local_vector(alongThisDirection)
        if direction.length() == 0.0:
            raise RuntimeError("(kInvalidParameter): The ray has no direction")
        hits = self._hits(origin, direction, tolerance)
        uArray[:] = [float(h[1]) for h in hits]
        vArray[:] = [float(h[2]) for h in hits]
        points[:] = [self._to_world(h[3]) for h in hits]
        return None

    def getIntersect(self, rayStartingPoint, alongThisDirection, u, v, pntOfIntersection, tolerance):
        origin = MPoint(rayStartingPoint) * self._inverse
        direction = self._to_local_vector(alongThisDirection)
        if direction.length() == 0.0:
            raise RuntimeError("(kInvalidParameter): The ray has no direction")
        hits = self._hits(origin, direction, tolerance)
        if not hits:
            _om2._fail(status="kFailure", message="The ray does not hit the surface")
        t, uu, vv, point = hits[0]
        _put(u, float(uu))
        _put(v, float(vv))
        _copy(pntOfIntersection, self._to_world(point))
        return None


def _all_names():
    return [n for n in globals() if n.startswith("M") or n == "kUnknownParameter"]


__all__ = _all_names()

_NODE_CLASS_CLASSIFICATIONS = dict(_DN_CLASSIFICATION)


def _node_class_attr(d, long=None, short=None, kind=None):
    """An attribute of a node type as an MObject, carrying the flags the type has for it."""
    long = d["long"] if long is None else long
    short = d["short"] if short is None else short
    kind = d["type"] if kind is None else kind
    o = MObject()
    o._kind = "attr"
    o._attr = {
        "name": long,
        "short": short,
        "type": kind,
        "array": d["array"],
        "readable": d["input"] or not d["output"],
        "connectable": d["input"] or d["output"],
        "keyable": d["keyable"],
        "storable": d["storable"],
        "hidden": d["hidden"],
        "channelBox": d["channelBox"],
        "color": d["color"],
        "nice": d["nice"],
        "dynamic": d["user"],
        "extension": d["extension"],
        "children": list(d["children"]),
    }
    o._fn = _om2._attr_fn(kind, long)
    o._data = 0
    return o


def _node_class_child(d, name):
    children = d["children"]
    shorts = d["childShort"]
    for i, long in enumerate(children):
        short = shorts[i] if i < len(shorts) else ""
        if name in (long, short):
            return long, short
    return None


def _node_class_type_name(value):
    if isinstance(value, str):
        return str(value)
    if isinstance(value, (MTypeId, _om2.MTypeId)):
        try:
            return _om2._node_type_of_id(value)
        except RuntimeError:
            _om2._fail(status="kInvalidParameter", message="No node type has that id")
    raise TypeError("MNodeClass needs a node type name or an MTypeId")


def _node_class_info(name):
    return _om2._api("node.typeAttrs", type=name)


class MNodeClass:
    """A node type: its id and name, classification, plug-in and attributes."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, nodeClass):
        self._name = _node_class_type_name(nodeClass)
        _node_class_info(self._name)

    def typeId(self, status=None):
        _ns_status(status)
        return _to1(_om2._type_id_of(self._name))

    def typeName(self, status=None):
        _ns_status(status)
        return self._name

    def classification(self, status=None):
        _ns_status(status)
        return _NODE_CLASS_CLASSIFICATIONS.get(self._name, "")

    def addToClassification(self, text):
        current = _NODE_CLASS_CLASSIFICATIONS.get(self._name, "")
        parts = [p for p in current.split(":") if p]
        for token in str(text).split(":"):
            if token and token not in parts:
                parts.append(token)
        _NODE_CLASS_CLASSIFICATIONS[self._name] = ":".join(parts)
        return None

    def removeFromClassification(self, text):
        gone = {p for p in str(text).split(":") if p}
        parts = [p for p in _NODE_CLASS_CLASSIFICATIONS.get(self._name, "").split(":") if p and p not in gone]
        _NODE_CLASS_CLASSIFICATIONS[self._name] = ":".join(parts)
        return None

    def pluginName(self, status=None):
        _ns_status(status)
        return _node_class_info(self._name)["owner"]

    def addExtensionAttribute(self, attr):
        spec = attr._attr if isinstance(attr, MObject) and attr._kind == "attr" else None
        if not isinstance(spec, dict):
            _om2._fail(status="kInvalidParameter", message="An attribute is needed")
        _om2._cmds.addExtension(**_om2._extension_flags(self._name, spec))
        return None

    def removeExtensionAttribute(self, attr):
        spec = attr._attr if isinstance(attr, MObject) and attr._kind == "attr" else None
        if not isinstance(spec, dict):
            _om2._fail(status="kInvalidParameter", message="An attribute is needed")
        _om2._cmds.deleteExtension(nt=self._name, at=spec["name"], fd=True)
        return None

    def removeExtensionAttributeIfUnset(self, attr):
        spec = attr._attr if isinstance(attr, MObject) and attr._kind == "attr" else None
        if not isinstance(spec, dict):
            _om2._fail(status="kInvalidParameter", message="An attribute is needed")
        if not _om2._cmds.addExtension(nt=self._name, ln=spec["name"], q=True, exists=True):
            _om2._fail(status="kInvalidParameter", message="That is not an extension attribute of this node type")
        _om2._cmds.deleteExtension(nt=self._name, at=spec["name"], fd=False)
        if _om2._cmds.addExtension(nt=self._name, ln=spec["name"], q=True, exists=True):
            _om2._fail(status="kFailure", message="The attribute is in use, so it was kept")
        return None

    def getAttributes(self, attrs):
        _arr_fill(attrs, [_node_class_attr(d) for d in _node_class_info(self._name)["attrs"]])
        return None

    def attributeCount(self, status=None):
        _ns_status(status)
        return len(_node_class_info(self._name)["attrs"])

    def attribute(self, which, status=None):
        attrs = _node_class_info(self._name)["attrs"]
        if isinstance(which, int):
            if not 0 <= which < len(attrs):
                _om2._fail(status="kInvalidParameter", message="The attribute index is out of range")
            return _node_class_attr(attrs[which])
        for d in attrs:
            if which in (d["long"], d["short"]):
                _ns_status(status)
                return _node_class_attr(d)
            child = _node_class_child(d, which)
            if child is not None:
                _ns_status(status)
                return _node_class_attr(d, child[0], child[1], "float")
        _om2._fail(status="kInvalidParameter", message="Cannot find attribute named '%s'" % (which,))

    def hasAttribute(self, name, status=None):
        _ns_status(status)
        for d in _node_class_info(self._name)["attrs"]:
            if str(name) in (d["long"], d["short"]) or _node_class_child(d, str(name)) is not None:
                return True
        return False

    @staticmethod
    def className():
        return "MNodeClass"


_ATTRIBUTE_PATTERN_OBJECTS = {}


def _attribute_pattern_host_names():
    try:
        return [str(n) for n in (_om2._cmds.listAttrPatterns() or [])]
    except Exception:
        return []


def _attribute_pattern_known(name):
    p = _ATTRIBUTE_PATTERN_OBJECTS.get(name)
    if p is None and name in _attribute_pattern_host_names():
        p = MAttributePattern(name)
    return p


class MAttributePattern:
    """A named set of root attributes. The host's createAttrPatterns store supplies the names; the roots are the
    attributes a script adds here."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, name=None):
        copying = isinstance(name, MAttributePattern)
        if copying:
            self._name = name._name
            self._roots = [MObject(a) for a in name._roots]
        else:
            self._name = "" if name is None else str(name)
            self._roots = []
        if self._name and not copying:
            _ATTRIBUTE_PATTERN_OBJECTS[self._name] = self

    def __eq__(self, other):
        return isinstance(other, MAttributePattern) and self._name == other._name and self._roots == other._roots

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash((self._name, len(self._roots)))

    def name(self, status=None):
        _ns_status(status)
        return self._name

    def rootAttrCount(self, status=None):
        _ns_status(status)
        return len(self._roots)

    def rootAttr(self, index, status=None):
        if not isinstance(index, int) or not 0 <= index < len(self._roots):
            _om2._fail(status="kInvalidParameter", message="The root attribute index is out of range")
        _ns_status(status)
        return MObject(self._roots[index])

    def removeRootAttr(self, which):
        if isinstance(which, int):
            if not 0 <= which < len(self._roots):
                _om2._fail(status="kInvalidParameter", message="The root attribute index is out of range")
            del self._roots[which]
            return None
        if not isinstance(which, MObject) or which._kind != "attr":
            _om2._fail(status="kInvalidParameter", message="An attribute is needed")
        for i, held in enumerate(self._roots):
            if held == which:
                del self._roots[i]
                return None
        _om2._fail(status="kInvalidParameter", message="That attribute is not a root of this pattern")

    def addRootAttr(self, attr):
        if not isinstance(attr, MObject) or attr._kind != "attr":
            _om2._fail(status="kInvalidParameter", message="An attribute is needed")
        if not any(held == attr for held in self._roots):
            self._roots.append(MObject(attr))
        return None

    @staticmethod
    def findPattern(name):
        return _attribute_pattern_known(str(name))

    @staticmethod
    def attrPatternCount():
        names = []
        for n in _attribute_pattern_host_names() + list(_ATTRIBUTE_PATTERN_OBJECTS):
            if n not in names:
                names.append(n)
        return len(names)

    @staticmethod
    def attrPattern(n):
        names = []
        for name in _attribute_pattern_host_names() + list(_ATTRIBUTE_PATTERN_OBJECTS):
            if name not in names:
                names.append(name)
        if not isinstance(n, int) or not 0 <= n < len(names):
            return None
        return _attribute_pattern_known(names[n])

    @staticmethod
    def className():
        return "MAttributePattern"


class MComputation:
    """A progress range and its bar, driven by the host's progress window when one is shown."""

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        self._min = 0
        self._max = 100
        self._progress = 0
        self._status = ""
        self._started = False

    def beginComputation(self, showProgressBar=False, isInterruptable=True, useWaitCursor=True):
        self._started = True
        if showProgressBar:
            try:
                _om2._cmds.progressWindow(
                    title="Computation",
                    progress=self._progress,
                    status=self._status,
                    minValue=self._min,
                    maxValue=self._max,
                    isInterruptable=bool(isInterruptable),
                )
            except Exception:
                pass
        return None

    def isInterruptRequested(self):
        if not self._started:
            return False
        try:
            return bool(_om2._cmds.progressWindow(q=True, isCancelled=True))
        except Exception:
            return False

    def endComputation(self):
        self._started = False
        try:
            _om2._cmds.progressWindow(endProgress=True)
        except Exception:
            pass
        return None

    def setProgressRange(self, minValue, maxValue):
        lo, hi = int(minValue), int(maxValue)
        if lo > hi:
            _om2._fail(status="kInvalidParameter", message="The progress minimum is more than its maximum")
        self._min, self._max = lo, hi
        if self._progress < lo:
            self._progress = lo
        elif self._progress > hi:
            self._progress = hi
        if self._started:
            try:
                _om2._cmds.progressWindow(edit=True, minValue=self._min, maxValue=self._max, progress=self._progress)
            except Exception:
                pass
        return None

    def progressMin(self, status=None):
        _ns_status(status)
        return self._min

    def progressMax(self, status=None):
        _ns_status(status)
        return self._max

    def setProgress(self, amount):
        self._progress = max(self._min, min(self._max, int(amount)))
        if self._started:
            try:
                _om2._cmds.progressWindow(edit=True, progress=self._progress)
            except Exception:
                pass
        return None

    def progress(self, status=None):
        _ns_status(status)
        return self._progress

    def setProgressStatus(self, text):
        self._status = str(text)
        if self._started:
            try:
                _om2._cmds.progressWindow(edit=True, status=self._status)
            except Exception:
                pass
        return None

    @staticmethod
    def className():
        return "MComputation"


class MItInstancer:
    """Walks a particle instancer. The host has no instancer nodes, so the walk is finished from the start and every
    item it would give is empty."""

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        pass

    def reset(self):
        return None

    def next(self):
        return None

    def nextParticle(self):
        return None

    def nextInstancer(self):
        return None

    def isDone(self):
        return True

    def instancer(self):
        return MObject()

    def instancerPath(self):
        return MDagPath()

    def path(self):
        return MDagPath()

    def matrix(self):
        return MMatrix()

    def instancerId(self):
        return 0

    def particleId(self):
        return 0

    def pathId(self):
        return 0

    @staticmethod
    def className():
        return "MItInstancer"


class MAutoCLKernel:
    """A borrowed OpenCL kernel handle. The host has no OpenCL device, so the handle is only moved, compared and reset;
    nothing runs it."""

    __module__ = "aztek.OpenAztek"

    class NoRef:
        pass

    def __init__(self, value=None, dummy=None):
        if isinstance(value, MAutoCLKernel):
            self._handle = value._handle
        elif value is None:
            self._handle = None
        else:
            self._handle = value

    def attach(self, value):
        self._handle = value
        return None

    def detach(self):
        value = self._handle
        self._handle = None
        return value

    def reset(self):
        self._handle = None
        return None

    def get(self):
        return self._handle

    def isNull(self):
        return self._handle is None or self._handle == 0

    def getReadOnlyRef(self):
        # A pointer to the handle, in the reference: in Python the handle itself is as near as a read-only view gets.
        return None if self.isNull() else self._handle

    def getReferenceForAssignment(self):
        # The handle is the slot itself here; assigning it needs attach().
        return None if self.isNull() else self._handle

    def __eq__(self, other):
        if isinstance(other, MAutoCLKernel):
            return self._handle == other._handle
        return self._handle == other

    def __ne__(self, other):
        return not self == other

    def __bool__(self):
        return not self.isNull()

    def swap(self, other):
        if not isinstance(other, MAutoCLKernel):
            _om2._fail(status="kInvalidParameter", message="Another MAutoCLKernel is needed")
        self._handle, other._handle = other._handle, self._handle
        return None

    def __lt__(self, other):
        mine = 0 if self._handle is None else self._handle
        theirs = 0 if other._handle is None else other._handle
        return mine < theirs

    @staticmethod
    def className():
        return "MAutoCLKernel"


class MEdit:
    """One recorded edit. The host keeps no edit records for an object, so an edit is the state a script gives it."""

    __module__ = "aztek.OpenAztek"

    kNullEdit = 0
    kSetAttrEdit = 1
    kConnectDisconnectEdit = 2
    kAddRemoveAttrEdit = 3
    kParentEdit = 4
    kFcurveEdit = 5

    def __init__(self):
        self._applied = False
        self._failed = False
        self._top = True

    def editType(self, status=None):
        _ns_status(status)
        return MEdit.kNullEdit

    def getString(self, status=None):
        _ns_status(status)
        return ""

    def isApplied(self, status=None):
        _ns_status(status)
        return self._applied

    def isFailed(self, status=None):
        _ns_status(status)
        return self._failed

    def isTopLevel(self, status=None):
        _ns_status(status)
        return self._top

    def setApplied(self, isApplied):
        self._applied = bool(isApplied)
        return None

    def setFailed(self, failed):
        self._failed = bool(failed)
        return None

    def hasEditData(self):
        return False

    def matches(self, editData):
        return False

    @staticmethod
    def className():
        return "MEdit"


class MAddRemoveAttrEdit(MEdit):
    """An edit that added or removed an attribute on a node. The host keeps no edit history, so the node, names and
    direction are the ones a script gives the object."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, node=None, attributeName="", nodeName="", isAttributeAdded=False):
        MEdit.__init__(self)
        self._node = MObject(node) if node is not None else MObject()
        self._attribute_name = MString(attributeName)
        self._node_name = MString(nodeName)
        self._added = bool(isAttributeAdded)

    def node(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MObject(self._node)

    def attributeName(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MString(self._attribute_name)

    def nodeName(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MString(self._node_name)

    def isAttributeAdded(self):
        return self._added

    def editType(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MEdit.kAddRemoveAttrEdit

    @staticmethod
    def className():
        return "MAddRemoveAttrEdit"
def _edit_plug(value):
    """An MPlug kept by an edit record: a plug or a plug name, and a null plug for anything else."""
    if isinstance(value, _om2.MPlug):
        plug = MPlug()
        _copy(plug, value)
        return plug
    if isinstance(value, str):
        try:
            return _to1(_om2.MPlug._named(value))
        except Exception:
            return MPlug()
    return MPlug()


def _edit_node(value):
    """An MObject kept by an edit record, copied out of a node object or a node name."""
    if isinstance(value, _om2.MObject):
        node = MObject()
        _copy(node, value)
        return node
    if isinstance(value, str):
        try:
            return _to1(_om2.MSelectionList().add(value).getDependNode(0))
        except Exception:
            return MObject()
    return MObject()


def _node_name_of(obj):
    if not isinstance(obj, _om2.MObject) or obj.isNull():
        return ""
    try:
        return _om2.MFnDependencyNode(obj).name()
    except Exception:
        return ""


class MSetAttrEdit(MEdit):
    """One recorded attribute-set edit: the plug that was set. The host keeps no edit records, so the plug is the one a
    caller gives the constructor and the getters answer the documented empty forms until then."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, plug=None):
        MEdit.__init__(self)
        self._plug = _edit_plug(plug)

    def plug(self, ReturnStatus=None):
        _st(ReturnStatus)
        return self._plug

    def plugName(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MString("" if self._plug.isNull() else self._plug.name())

    def editType(self, ReturnStatus=None):
        _st(ReturnStatus)
        return MEdit.kSetAttrEdit

    @staticmethod
    def className():
        return "MSetAttrEdit"


class MConnectDisconnectAttrEdit(MEdit):
    """One recorded connect or disconnect edit: the source and destination plugs and which of the two it is.

    The host keeps no edit records, so an edit is the value a script or the iterator gives it. The constructor takes the
    pair and the flag for a caller building one; the getters answer the documented empty forms until then.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, src_plug=None, dst_plug=None, is_connection=False):
        MEdit.__init__(self)
        self._src = _edit_plug(src_plug)
        self._dst = _edit_plug(dst_plug)
        self._connection = bool(is_connection)

    def srcPlug(self, status=None):
        _ns_status(status)
        return self._src

    def dstPlug(self, status=None):
        _ns_status(status)
        return self._dst

    def srcPlugName(self, status=None):
        _ns_status(status)
        return MString("" if self._src.isNull() else self._src.name())

    def dstPlugName(self, status=None):
        _ns_status(status)
        return MString("" if self._dst.isNull() else self._dst.name())

    def isConnection(self):
        return self._connection

    def editType(self, status=None):
        _ns_status(status)
        return MEdit.kConnectDisconnectEdit

    @staticmethod
    def className():
        return "MConnectDisconnectAttrEdit"


class MParentingEdit(MEdit):
    """One recorded re-parenting edit: the object that moved and its new parent.

    The host keeps no edit records, so an edit is the value a script or the iterator gives it. The constructor takes the
    object and its new parent for a caller building one; the getters answer the documented empty forms until then.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self, parented_object=None, parent=None):
        MEdit.__init__(self)
        self._object = _edit_node(parented_object)
        self._parent = _edit_node(parent)

    def parentedObject(self, status=None):
        _ns_status(status)
        return self._object

    def parent(self, status=None):
        _ns_status(status)
        return self._parent

    def parentedObjectName(self, status=None):
        _ns_status(status)
        return MString(_node_name_of(self._object))

    def parentName(self, status=None):
        _ns_status(status)
        return MString(_node_name_of(self._parent))

    def editType(self, status=None):
        _ns_status(status)
        return MEdit.kParentEdit

    @staticmethod
    def className():
        return "MParentingEdit"


class MFnAmbientLight(MFnLight):
    """An ambient light: its shade and its soft shadows."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, object=None, ret=None):
        MFnDagNode.__init__(self)
        if object is not None:
            self.setObject(object)

    def setObject(self, obj):
        MFnLight.setObject(self, obj)
        if str(_om2.MFnDependencyNode(self._obj).typeName) != "ambientLight":
            _om2._fail(message="The object is not an ambient light")
        return self

    def type(self):
        return MFn.kAmbientLight

    def create(self, *args, **kw):
        status = kw.get("status")
        args = list(args)
        if args and isinstance(args[-1], MStatus):
            status = args.pop()
        parent, UIvisible, wantTransform = None, True, False
        if args:
            if isinstance(args[0], bool):
                UIvisible = args[0]
            else:
                parent = args[0]
                if len(args) > 1:
                    UIvisible = bool(args[1])
                if len(args) > 2:
                    wantTransform = bool(args[2])
        shape = _om2._light_shape(_om2._cmds.ambientLight())
        _om2._light_parent(shape, parent, wantTransform)
        self._obj = _om2._node_object(shape)
        self._path = None
        _put(status, 0)
        return _to1(self.object())

    def ambientShade(self, status=None):
        _ns_status(status)
        return float(_light_attr(self, "ambientShade", 0.45))

    def setAmbientShade(self, ambient_shade):
        return _light_set_attr(self, "ambientShade", float(ambient_shade))

    def castSoftShadows(self, status=None):
        _ns_status(status)
        return bool(_light_attr(self, "castSoftShadows", False))

    def setCastSoftShadows(self, cast_soft_shadows):
        return _light_set_attr(self, "castSoftShadows", bool(cast_soft_shadows))

    def shadowRadius(self, status=None):
        _ns_status(status)
        return float(_light_attr(self, "shadowRadius", 0.0))

    def setShadowRadius(self, shadow_radius):
        return _light_set_attr(self, "shadowRadius", float(shadow_radius))

    @staticmethod
    def className():
        return "MFnAmbientLight"


class MFnBlinnShader(MFnLambertShader):
    """The blinn material: the lambert channels plus its eccentricity and specular roll-off."""

    __module__ = "aztek.OpenAztek"

    def _check(self, obj):
        _om2.MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kBlinn):
            _om2._fail(message="The object is not a blinn shader")

    def type(self):
        return MFn.kBlinn

    def create(self, UIvisible=True, status=None):
        self._obj = _om2._node_object(_om2._node_id_named(_om2._cmds.shadingNode("blinn", asShader=True)))
        _put(status, 0)
        return _to1(self.object())

    def eccentricity(self, status=None):
        _ns_status(status)
        return float(_om2._shader_number(self, "eccentricity"))

    def setEccentricity(self, eccentricity):
        _om2._shader_set_number(self, "eccentricity", float(eccentricity))

    def specularRollOff(self, status=None):
        _ns_status(status)
        return float(_om2._shader_number(self, "specularRollOff"))

    def setSpecularRollOff(self, specular_rolloff):
        _om2._shader_set_number(self, "specularRollOff", float(specular_rolloff))

    @staticmethod
    def className():
        return "MFnBlinnShader"


class MFnPhongShader(MFnReflectShader):
    """The phong material: the reflect channels plus its cosine power for the highlight."""

    __module__ = "aztek.OpenAztek"

    def _check(self, obj):
        _om2.MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kPhong):
            _om2._fail(message="The object is not a phong shader")

    def type(self):
        return MFn.kPhong

    def create(self, UIvisible=True, status=None):
        self._obj = _om2._node_object(_om2._node_id_named(_om2._cmds.shadingNode("phong", asShader=True)))
        _put(status, 0)
        return _to1(self.object())

    def cosPower(self, status=None):
        _ns_status(status)
        return float(_om2._shader_number(self, "cosinePower"))

    def setCosPower(self, cos_power):
        _om2._shader_set_number(self, "cosinePower", float(cos_power))
        return None

    @staticmethod
    def className():
        return "MFnPhongShader"


class MFnPartition(MFnDependencyNode):
    """A partition: the sets that share no member."""

    __module__ = "aztek.OpenAztek"

    def _check(self, obj):
        _om2.MFnDependencyNode._check(self, obj)
        if not obj.hasFn(MFn.kPartition):
            _om2._fail(message="The object is not a partition")

    def type(self):
        return MFn.kPartition

    def create(self, isRenderPartition=False, status=None):
        made = _om2._cmds.partition(render=bool(isRenderPartition))
        self._obj = _om2._node_object(_om2._node_id_named(made))
        _put(status, 0)
        return _to1(self.object())

    def isRenderPartition(self, status=None):
        _ns_status(status)
        return bool(_om2._cmds.partition(self.name(), q=True, re=True))

    def addMember(self, setObject):
        member = _om2.MFnDependencyNode(setObject).name()
        _om2._cmds.partition(member, addSet=self.name())
        return None

    def removeMember(self, setObject):
        member = _om2.MFnDependencyNode(setObject).name()
        _om2._cmds.partition(member, removeSet=self.name())
        return None

    @staticmethod
    def className():
        return "MFnPartition"


class _MFn1ArrayData(MFnData):
    """A data object holding an array of values, read and written in place."""

    _fn = MFn.kData
    _array = list
    _item = staticmethod(lambda v: v)

    def _check(self, obj):
        if not obj.hasFn(self._fn):
            _om2._fail(message="The object is not that kind of array data")

    def _items(self):
        if self._obj.isNull() or self._obj._kind != "data":
            _om2._fail(status="kInvalidParameter", message="No data object")
        if self._obj._data is None:
            self._obj._data = []
        return self._obj._data

    def type(self):
        return self._fn

    def length(self, status=None):
        _ns_status(status)
        return len(self._items())

    def copyTo(self, array):
        array[:] = [self._item(v) for v in self._items()]
        _to1(array)
        return None

    def array(self, status=None):
        _ns_status(status)
        return self._array([self._item(v) for v in self._items()])

    def create(self, values=None, status=None):
        if isinstance(values, MStatus):
            status, values = values, None
        o = MObject()
        o._kind = "data"
        o._fn = self._fn
        o._data = [self._item(v) for v in (values or [])]
        self._obj = o
        _put(status, 0)
        return MObject(o)

    def set(self, *args):
        if len(args) == 2:
            element, index = args
            if not isinstance(index, int) or not 0 <= index < len(self._items()):
                _om2._fail(status="kInvalidParameter", message="The array index is out of range")
            self._items()[index] = self._item(element)
            return None
        if len(args) != 1:
            _om2._fail(status="kInvalidParameter", message="Give an array, or one element and its index")
        self._items()[:] = [self._item(v) for v in args[0]]
        return None

    def __len__(self):
        return len(self._items())

    def __getitem__(self, index):
        return _to1(self._items()[index])

    def __setitem__(self, index, value):
        self._items()[index] = self._item(value)


class MFnVectorArrayData(_MFn1ArrayData):
    _fn = MFn.kVectorArrayData
    _array = MVectorArray
    _item = staticmethod(lambda v: MVector(v))

    @staticmethod
    def className():
        return "MFnVectorArrayData"


class MFnMatrixArrayData(_MFn1ArrayData):
    _fn = MFn.kMatrixArrayData
    _array = MMatrixArray
    _item = staticmethod(lambda v: MMatrix(v))

    @staticmethod
    def className():
        return "MFnMatrixArrayData"


def _status_code(status, code):
    """Writes a status through an MStatus, a pointer or a one-slot sequence."""
    if status is None:
        return
    if isinstance(status, MStatus):
        status._code = int(code)
    else:
        _put(status, int(code))


class MCustomEvaluatorClusterNode:
    """A node a custom evaluator schedules: its type, its graph and the two evaluation calls."""

    __module__ = "aztek.OpenAztek"

    kSerial = 0
    kGloballySerial = 1
    kUntrusted = 2
    kLast = 3

    def __init__(self, obj=None):
        self._obj = MObject(obj) if isinstance(obj, MObject) else MObject()
        self._evaluated = False

    @staticmethod
    def className():
        return "MCustomEvaluatorClusterNode"

    def evaluator(self, status=None):
        _status_code(status, 1)
        _om2._fail(status="kNotImplemented", message="The host has no custom evaluator for this cluster")

    def ownerGraph(self, status=None):
        _status_code(status, 1)
        _om2._fail(status="kNotImplemented", message="The host has no evaluation graph for this cluster")

    def schedulingType(self, status=None):
        _ns_status(status)
        return self.kSerial

    def evaluate(self, status=None):
        self._evaluated = True
        _ns_status(status)
        return None

    def evaluateNode(self, node, status=None):
        if not isinstance(node, _om2.MEvaluationNode):
            _om2._fail(status="kInvalidParameter", message="evaluateNode needs an MEvaluationNode")
        self._evaluated = True
        _ns_status(status)
        return None

    def asMObject(self, status=None):
        _ns_status(status)
        return MObject(self._obj)


class _MThreadRootTask:
    """The tasks createTask collects; executeAndJoin runs them one after the other on the calling thread."""

    def __init__(self):
        self.tasks = []


class MThreadPool:
    """The host's work pool: tasks run in the order they were made, on the calling thread.

    The host may not be reached from another thread, so the pool prepares the same task tree a threaded pool would
    and runs its leaves sequentially; a plug-in still gets the documented init/newParallelRegion/createTask/
    executeAndJoin/release sequence and each task sees its own data.
    """

    __module__ = "aztek.OpenAztek"
    _running = False

    @staticmethod
    def init():
        MThreadPool._running = True
        return None

    @staticmethod
    def newParallelRegion(func, data):
        if not callable(func):
            _om2._fail(status="kInvalidParameter", message="newParallelRegion needs a callable")
        root = _MThreadRootTask()
        func(data, root)
        return MThreadPool.executeAndJoin(root)

    @staticmethod
    def createTask(func, data, root):
        if not callable(func):
            _om2._fail(status="kInvalidParameter", message="createTask needs a callable")
        if not isinstance(root, _MThreadRootTask):
            _om2._fail(status="kInvalidParameter", message="createTask needs the region's root task")
        root.tasks.append((func, data))
        return None

    @staticmethod
    def executeAndJoin(root):
        if not isinstance(root, _MThreadRootTask):
            _om2._fail(status="kInvalidParameter", message="executeAndJoin needs a root task")
        tasks, root.tasks = root.tasks, []
        for func, data in tasks:
            func(data)
        return None

    @staticmethod
    def release():
        MThreadPool._running = False
        return None

    @staticmethod
    def className():
        return "MThreadPool"


class MThreadAsync:
    """Asynchronous tasks. The host may not be reached from another thread, so createTask runs the function on the
    calling thread and then its completion callback, and answers success; a script gets the documented sequence without
    a second thread touching the scene."""

    __module__ = "aztek.OpenAztek"
    _running = False

    @staticmethod
    def init():
        MThreadAsync._running = True
        return None

    @staticmethod
    def createTask(func, data, afunc, root):
        if not callable(func):
            _om2._fail(status="kInvalidParameter", message="createTask needs a callable")
        if root is not None and not isinstance(root, _MThreadRootTask):
            _om2._fail(status="kInvalidParameter", message="createTask needs a root task")
        func(data)
        if afunc is not None:
            if not callable(afunc):
                _om2._fail(status="kInvalidParameter", message="the completion callback is not callable")
            afunc(data)
        return None

    @staticmethod
    def release():
        MThreadAsync._running = False
        return None

    @staticmethod
    def className():
        return "MThreadAsync"


class MThreadUtils:
    """The host's thread count and cache-line size; there is no separate pool to synchronise, so
    syncNumOpenMPThreads does nothing."""

    __module__ = "aztek.OpenAztek"

    @staticmethod
    def getNumThreads():
        return _os.cpu_count() or 1

    @staticmethod
    def syncNumOpenMPThreads():
        return None

    @staticmethod
    def getCacheLineSize():
        return 64

    @staticmethod
    def className():
        return "MThreadUtils"


class MPointOnMesh:
    """A point on a mesh: its position, normal, face and triangle, and its barycentric weights."""

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        self._point = MFloatPoint()
        self._normal = MFloatVector()
        self._u = 0.0
        self._v = 0.0
        self._face = -1
        self._triangle = -1

    def getPoint(self):
        return MFloatPoint(self._point)

    def getNormal(self):
        return MFloatVector(self._normal)

    def getBarycentricCoords(self, u=None, v=None):
        if u is None and v is None:
            return (float(self._u), float(self._v))
        _put(u, self._u)
        _put(v, self._v)
        return None

    def faceIndex(self):
        return int(self._face)

    def triangleIndex(self):
        return int(self._triangle)


def _closest_on_triangle(point, a, b, c):
    """The point of triangle abc nearest p, with its weights on a, b and c."""
    ab = [b[i] - a[i] for i in range(3)]
    ac = [c[i] - a[i] for i in range(3)]
    ap = [point[i] - a[i] for i in range(3)]
    d1 = sum(ab[i] * ap[i] for i in range(3))
    d2 = sum(ac[i] * ap[i] for i in range(3))
    bw = cw = 0.0
    if d1 <= 0.0 and d2 <= 0.0:
        pass
    else:
        bp = [point[i] - b[i] for i in range(3)]
        cp = [point[i] - c[i] for i in range(3)]
        d3 = sum(ab[i] * bp[i] for i in range(3))
        d4 = sum(ac[i] * bp[i] for i in range(3))
        d5 = sum(ab[i] * cp[i] for i in range(3))
        d6 = sum(ac[i] * cp[i] for i in range(3))
        vc = d1 * d4 - d3 * d2
        vb = d5 * d2 - d1 * d6
        va = d3 * d6 - d5 * d4
        if d3 >= 0.0 and d4 <= d3:
            bw = 1.0
        elif vc <= 0.0 and d1 >= 0.0 and d3 <= 0.0:
            bw = d1 / (d1 - d3)
        elif d6 >= 0.0 and d5 <= d6:
            cw = 1.0
        elif vb <= 0.0 and d2 >= 0.0 and d6 <= 0.0:
            cw = d2 / (d2 - d6)
        elif va <= 0.0 and (d4 - d3) >= 0.0 and (d5 - d6) >= 0.0:
            cw = (d4 - d3) / ((d4 - d3) + (d5 - d6))
            bw = 1.0 - cw
        else:
            denom = 1.0 / (va + vb + vc)
            bw = vb * denom
            cw = vc * denom
    weights = (1.0 - bw - cw, bw, cw)
    out = [a[i] + ab[i] * bw + ac[i] * cw for i in range(3)]
    return out, weights


class MMeshIntersector:
    """Closest points on a polygon mesh, every triangle tried.

    The mesh's points and triangles are taken once through MFnMesh; the point asked about is taken through the
    inverse of the matrix given to create, and the point found is in the mesh's own space.
    """

    __module__ = "aztek.OpenAztek"

    def __init__(self):
        self._points = []
        self._tris = []
        self._tri_face = []
        self._tri_index = []
        self._inverse = MMatrix()
        self._created = False

    @staticmethod
    def className():
        return "MMeshIntersector"

    def create(self, meshObject, matrix=None, facesOfInterest=None):
        obj = meshObject
        if isinstance(obj, MDagPath):
            path = MDagPath(obj)
            if path.hasFn(MFn.kTransform):
                path.extendToShape()
            obj = path.node()
        if not isinstance(obj, MObject) or not obj.hasFn(MFn.kMesh):
            _om2._fail(status="kInvalidParameter", message="The object is not a polygon mesh")
        fn = _om2.MFnMesh(obj)
        points = []
        for p in fn.getPoints():
            points.extend((float(p.x), float(p.y), float(p.z)))
        counts, verts = fn.getTriangles()
        wanted = None
        if facesOfInterest is not None:
            wanted = set(int(f) for f in facesOfInterest)
        tris, tri_face, tri_index = [], [], []
        offset = 0
        for face in range(len(counts)):
            for t in range(int(counts[face])):
                if offset + 2 >= len(verts):
                    break
                if wanted is None or face in wanted:
                    tris.extend((int(verts[offset]), int(verts[offset + 1]), int(verts[offset + 2])))
                    tri_face.append(face)
                    tri_index.append(t)
                offset += 3
        if wanted is not None and not tris:
            _om2._fail(status="kFailure", message="None of the faces of interest has a triangle")
        self._points, self._tris = points, tris
        self._tri_face, self._tri_index = tri_face, tri_index
        self._inverse = MMatrix(matrix).inverse() if matrix is not None else MMatrix()
        self._created = True
        return None

    def isCreated(self):
        return self._created

    def getClosestPoint(self, point, meshPoint, maxDistance=1.7976931348623157e308):
        if not self._created:
            _om2._fail(status="kFailure", message="The intersector has no mesh")
        if not isinstance(meshPoint, MPointOnMesh):
            _om2._fail(status="kInvalidParameter", message="getClosestPoint needs an MPointOnMesh to fill")
        local = MPoint(point) * self._inverse
        p = (float(local.x), float(local.y), float(local.z))
        best = float(maxDistance) * float(maxDistance)
        found = -1
        best_point = (0.0, 0.0, 0.0)
        best_w = (0.0, 0.0, 0.0)
        for t in range(len(self._tris) // 3):
            ids = self._tris[t * 3:t * 3 + 3]
            a = self._points[ids[0] * 3:ids[0] * 3 + 3]
            b = self._points[ids[1] * 3:ids[1] * 3 + 3]
            c = self._points[ids[2] * 3:ids[2] * 3 + 3]
            q, w = _closest_on_triangle(p, a, b, c)
            d = sum((q[i] - p[i]) ** 2 for i in range(3))
            if d < best:
                best, found = d, t
                best_point, best_w = tuple(q), tuple(w)
        if found < 0:
            _om2._fail(status="kFailure", message="No triangle is within the maximum distance")
        ids = self._tris[found * 3:found * 3 + 3]
        a = self._points[ids[0] * 3:ids[0] * 3 + 3]
        b = self._points[ids[1] * 3:ids[1] * 3 + 3]
        c = self._points[ids[2] * 3:ids[2] * 3 + 3]
        normal = MVector(b[0] - a[0], b[1] - a[1], b[2] - a[2]) ^ MVector(c[0] - a[0], c[1] - a[1], c[2] - a[2])
        normal.normalize()
        meshPoint._point = MFloatPoint(best_point[0], best_point[1], best_point[2])
        meshPoint._normal = MFloatVector(float(normal.x), float(normal.y), float(normal.z))
        meshPoint._face = self._tri_face[found]
        meshPoint._triangle = self._tri_index[found]
        meshPoint._u = float(best_w[0])
        meshPoint._v = float(best_w[1])
        return None


def _string_out(dst, value):
    """Fills an MString or a one-slot sequence given as an out argument."""
    text = str(value)
    if dst is None:
        return
    if isinstance(dst, MString):
        dst.set(text)
    elif isinstance(dst, list):
        dst[:] = [MString(text)]
    else:
        _put(dst, text)


class MExternalContentLocationTable:
    """Where the files an external-content entry names are kept: keyed locations, in the order they were added."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, data=None):
        self._entries = []
        if isinstance(data, MExternalContentLocationTable):
            self._entries = [(k, v) for k, v in data._entries]
        elif isinstance(data, dict):
            self._entries = [(str(k), str(v)) for k, v in data.items()]

    def addEntry(self, key, location):
        self._entries.append((str(key), str(location)))
        return None

    def getEntry(self, index, key, location):
        i = int(index)
        if not 0 <= i < len(self._entries):
            _om2._fail(status="kInvalidParameter", message="The entry index is outside the table")
        k, v = self._entries[i]
        _string_out(key, k)
        _string_out(location, v)
        return None

    def getLocation(self, key, location):
        name = str(key)
        for k, v in self._entries:
            if k == name:
                _string_out(location, v)
                return None
        _om2._fail(status="kFailure", message="The table has no entry for %s" % (name,))

    def length(self):
        return len(self._entries)

class MIffTag:
    """A four-character IFF block tag, held most significant byte first so a word and the equivalent integer compare
    equal. The constants are the tags an image file's groups and chunks use."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, *args):
        if not args:
            self._value = 0
        elif len(args) == 1:
            value = args[0]
            if isinstance(value, MIffTag):
                self._value = value._value
            elif isinstance(value, str):
                text = value.encode("latin-1") if hasattr(value, "encode") else value
                if len(text) != 4:
                    _om2._fail(status="kInvalidParameter", message="An IFF tag is four characters")
                self._value = int.from_bytes(text, "big")
            else:
                self._value = int(value) & 0xFFFFFFFF
        elif len(args) == 4:
            self._value = 0
            for byte in args:
                if isinstance(byte, str) and len(byte) == 1:
                    byte = ord(byte)
                byte = int(byte)
                if not 0 <= byte <= 255:
                    _om2._fail(status="kInvalidParameter", message="Each IFF tag byte is 0 to 255")
                self._value = (self._value << 8) | byte
        else:
            _om2._fail(status="kInvalidParameter", message="An IFF tag takes a word or four bytes")

    def __int__(self):
        return self._value

    def __index__(self):
        return self._value

    def __eq__(self, other):
        return isinstance(other, MIffTag) and self._value == other._value

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._value)

    def __str__(self):
        return self._value.to_bytes(4, "big").decode("latin-1")

    def __repr__(self):
        return "aztek.OpenAztek.MIffTag(%r)" % (str(self),)


MIffTag.kFORM = MIffTag("FORM")
MIffTag.kCAT = MIffTag("CAT ")
MIffTag.kLIST = MIffTag("LIST")
MIffTag.kPROP = MIffTag("PROP")
MIffTag.kFOR4 = MIffTag("FOR4")
MIffTag.kFOR8 = MIffTag("FOR8")
MIffTag.kCAT4 = MIffTag("CAT4")
MIffTag.kCAT8 = MIffTag("CAT8")
MIffTag.kLIS4 = MIffTag("LIS4")
MIffTag.kLIS8 = MIffTag("LIS8")
MIffTag.kPRO4 = MIffTag("PRO4")
MIffTag.kPRO8 = MIffTag("PRO8")


class MFcurveEdit(MEdit):
    """An edit to an animation curve in a referenced or assembled file. The host keeps no edit records, so the curve
    is the object a script gives the constructor and the getters return it and its node name."""

    __module__ = "aztek.OpenAztek"

    def __init__(self, fcurve=None):
        MEdit.__init__(self)
        self._fcurve = _edit_node(fcurve)

    def fcurve(self, status=None):
        _ns_status(status)
        return MObject(self._fcurve)

    def fcurveName(self, status=None):
        _ns_status(status)
        return MString(_node_name_of(self._fcurve))

    def editType(self, status=None):
        _ns_status(status)
        return MEdit.kFcurveEdit

    @staticmethod
    def className():
        return "MFcurveEdit"


class MEvaluationManager:
    """The evaluation manager's process-wide state. The host evaluates its dependency graph directly, so the manager is
    never active and no graph is being constructed or executed."""

    __module__ = "aztek.OpenAztek"

    @staticmethod
    def graphConstructionActive():
        return False

    @staticmethod
    def evaluationManagerActive(context=None):
        return False

    @staticmethod
    def evaluationInExecution(context=None):
        return False

    @staticmethod
    def className():
        return "MEvaluationManager"


class MDAGDrawOverrideInfo:
    """What a path's draw override asks for, with the display-type and level-of-detail constants a script compares."""

    __module__ = "aztek.OpenAztek"

    kDisplayTypeNormal = 0
    kDisplayTypeReference = 1
    kDisplayTypeTemplate = 2
    kLODFull = 0
    kLODBoundingBox = 1


_cache_rule_filters = {}
_cache_registering_script = [False]


class MCacheConfigRuleRegistry:
    """The named cache rule filter creators a script or plug-in registers. A filter is held by name and can be removed;
    the host's cache evaluator does not run rules, so a registered creator is kept but never asked for a filter."""

    __module__ = "aztek.OpenAztek"

    @staticmethod
    def registerFilter(filterName, creatorFunction):
        name = str(filterName)
        if not name:
            _om2._fail(status="kInvalidParameter", message="A cache rule filter needs a name")
        if not callable(creatorFunction):
            _om2._fail(status="kInvalidParameter", message="The cache rule filter creator is not callable")
        _cache_rule_filters[name] = creatorFunction
        return None

    @staticmethod
    def unregisterFilter(filterName):
        if str(filterName) not in _cache_rule_filters:
            _om2._fail(status="kFailure", message="No cache rule filter named %s" % (filterName,))
        del _cache_rule_filters[str(filterName)]
        return None

    @staticmethod
    def setRegisteringCallableScript():
        _cache_registering_script[0] = True
        return None

    @staticmethod
    def registeringCallableScript():
        return _cache_registering_script[0]

    @staticmethod
    def className():
        return "MCacheConfigRuleRegistry"

