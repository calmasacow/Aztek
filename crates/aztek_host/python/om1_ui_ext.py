# Python API 1.0: Agent 5, UI, render, anim and the long tail, written from scratch.
# Loaded after om1 so these definitions are the 1.0 classes. Do not copy 2.0 code and do not edit another batch module.
#
# The classes below are written from the C++ reference in docs/openmaya_work/reference/ and from the 1.0 tests. They
# keep their own state; the only host contact is the command layer (`cmds`) and the small `_aztek` ABI, reached through
# the helpers the branch already provides (`_put`, `_get`, `_Ptr`, `MStatus`, the values module and the lists it owns).

import math as _a5_math
import os as _a5_os
import struct as _a5_struct
import time as _a5_time

# The pilot matrix answers __getitem__ for any row, so Python's sequence iteration of it never ends: 2.0 code that
# turns a matrix into a list would allocate without bound. Give it the 16 numbers as its iterator, which is also what
# the 2.0 matrix constructor expects from a flat sequence.
try:
    if "__iter__" not in _MatrixBase.__dict__:
        def _a5_matrix_numbers(self):
            return iter(self._m)

        _MatrixBase.__iter__ = _a5_matrix_numbers
except NameError:
    pass


def _a5_fail(message):
    raise RuntimeError(message)


def _a5_status(status, code=0):
    """Report a code through an MStatus the caller passed; a pointer or a plain value is left alone."""
    if status is None:
        return
    try:
        if int(code) == 0:
            status.setSuccess()
        else:
            status.set(False, int(code))
    except Exception:
        try:
            status._code = int(code)
        except Exception:
            pass


def _a5_ptr_cast(pointer):
    """The numeric type an MScriptUtil pointer writes: int for the integer pointers, float for the real ones."""
    return getattr(pointer, "cast", None)


def _a5_is_int_ptr(pointer):
    cast = _a5_ptr_cast(pointer)
    return cast is None or cast is int or cast is bool or getattr(cast, "__name__", "") == "_bool"


def _a5_out_str(out, value):
    """Fill an MString or a one-item list handed in as a string out argument."""
    text = str(value)
    if out is None:
        return
    if isinstance(out, list):
        out[:] = [MString(text)]
        return
    try:
        out.set(text)
    except Exception:
        pass


def _a5_out_strs(out, values):
    if out is None:
        return
    items = [MString(str(v)) for v in values]
    if isinstance(out, list):
        out[:] = items
        return
    try:
        out.set(items)
    except Exception:
        pass


def _a5_out_array(out, values):
    """Fill a 1.0 array or a plain list handed in for an array out argument."""
    if out is None:
        return
    out[:] = list(values)


def _a5_out_time(out, value):
    if out is None:
        return
    try:
        out.value = float(value)
    except Exception:
        pass


def _a5_node_object(name):
    """The MObject of a node named in the scene, or a null MObject."""
    try:
        selection = MSelectionList()
        selection.add(str(name))
        node = MObject()
        selection.getDependNode(0, node)
        return node
    except Exception:
        return MObject()


def _a5_plug_object(name):
    """The MPlug of a plug named in the scene, or a null MPlug."""
    try:
        selection = MSelectionList()
        selection.add(str(name))
        plug = MPlug()
        selection.getPlug(0, plug)
        return plug
    except Exception:
        return MPlug()


def _a5_plug_name(name):
    """A plug's long name, or the name as written when the plug cannot be resolved."""
    plug = _a5_plug_object(name)
    try:
        if not plug.isNull():
            return str(plug.name())
    except Exception:
        pass
    return str(name)


def _a5_node_name(obj):
    """A node MObject's name, or '' for a null or non-node object."""
    try:
        if obj is None or obj.isNull():
            return ""
        return str(MFnDependencyNode(obj).name())
    except Exception:
        return ""


def _a5_attr_object(long_name, short_name, spec=None, fn=None):
    """A standalone attribute MObject the reference's attribute functions accept."""
    obj = MObject()
    obj._kind = "attr"
    obj._fn = MFn.kAttribute if fn is None else fn
    detail = {"name": str(long_name), "short": str(short_name), "type": "double", "default": 0.0}
    if spec:
        detail.update(spec)
    obj._attr = detail
    return obj


def _a5_same_object(a, b):
    try:
        return a == b
    except Exception:
        return a is b


# ---------------------------------------------------------------------------------------------------------------------
# Arrays


class _A5Array(_Array):
    """A 1.0 array: the pilot's list base, with the reference's size increment and its assignment spellings."""

    _item = staticmethod(lambda x: x)
    _blank = staticmethod(lambda: 0)
    _increment = 0
    _copy_returns_self = False

    def __init__(self, *args):
        self._inc = int(type(self)._increment)
        list.__init__(self)
        if not args:
            return
        if len(args) == 2:
            if isinstance(args[0], int):
                list.extend(self, [self._item(args[1]) for _ in range(int(args[0]))])
            else:
                list.extend(self, [self._item(x) for x in list(args[0])[: int(args[1])]])
        elif isinstance(args[0], int):
            list.extend(self, [self._blank() for _ in range(int(args[0]))])
        elif isinstance(args[0], MAttributeSpec):
            list.extend(self, [self._item(args[0])])
        else:
            list.extend(self, [self._item(x) for x in args[0]])

    @classmethod
    def className(cls):
        return cls.__name__

    def sizeIncrement(self):
        return self._inc

    def isSizeIncrement(self):
        return self._inc

    def setSizeIncrement(self, increment):
        self._inc = int(increment)
        return None

    def setLength(self, length):
        _Array.setLength(self, length)
        return None

    def copy(self, source=None):
        if source is None:
            return type(self)(self) if self._copy_returns_self else None
        self[:] = [self._item(x) for x in source]
        return self if self._copy_returns_self else None

    def assign(self, source):
        self[:] = [self._item(x) for x in source]
        return self

    def get(self, pointer):
        _put(pointer, *self)
        return None

    def append(self, value):
        list.append(self, self._item(value))
        return None

    def insert(self, value, index):
        list.insert(self, int(index), self._item(value))
        return None

    def remove(self, index):
        del self[int(index)]
        return None

    def set(self, value, index):
        list.__setitem__(self, int(index), self._item(value))
        return None

    def clear(self):
        list.clear(self)
        return None

    def __add__(self, other):
        out = type(self)(self)
        list.extend(out, [self._item(x) for x in other])
        return out

    def __radd__(self, other):
        out = type(self)([self._item(x) for x in other])
        list.extend(out, list(self))
        return out

    def __iadd__(self, other):
        list.extend(self, [self._item(x) for x in other])
        return self


class _A5DoneCursor(_ArrayCursor):
    """The array iterator the reference's own arrays expose: isDone/next/item as well as Python iteration."""

    def isDone(self):
        return self._at >= len(self._array)

    def item(self):
        return self._array[self._at]

    def next(self):
        self._at += 1
        return None


class MDoubleArray(_A5Array):
    _item = staticmethod(float)
    _blank = staticmethod(float)
    _increment = 0

    def begin(self):
        return _ArrayCursor(self)

    cbegin = begin

    def end(self):
        return _ArrayCursor(self, True)

    cend = end


class MFloatArray(MDoubleArray):
    pass


class MIntArray(MDoubleArray):
    _item = staticmethod(int)
    _blank = staticmethod(int)


class MUintArray(MIntArray):
    pass


class MInt64Array(MIntArray):
    _increment = 8

    def assign(self, source):
        self[:] = [int(x) for x in source]
        return self


class MUint64Array(MInt64Array):
    _increment = 0
    _item = staticmethod(lambda x: int(x) & 0xFFFFFFFFFFFFFFFF)
    _blank = staticmethod(int)


class MAttributePatternArray(_A5Array):
    _item = staticmethod(lambda x: x)
    _blank = staticmethod(lambda: None)
    _increment = 0
    _copy_returns_self = False

    def copy(self, source=None):
        if source is None:
            return type(self)(self)
        self[:] = list(source)
        return self

    def setLength(self, length):
        length = int(length)
        if length < len(self):
            del self[length:]
        else:
            list.extend(self, [None] * (length - len(self)))
        return self

    def begin(self):
        return _A5DoneCursor(self)

    def end(self):
        return _A5DoneCursor(self, True)

    cbegin = begin
    cend = end


class MAttributeSpecArray(_A5Array):
    _item = staticmethod(lambda x: MAttributeSpec(x))
    _blank = staticmethod(lambda: MAttributeSpec())
    _increment = 8

    def append(self, value):
        if not isinstance(value, MAttributeSpec):
            raise TypeError("MAttributeSpecArray holds MAttributeSpec values")
        list.append(self, MAttributeSpec(value))

    def insert(self, value, index):
        if not isinstance(value, MAttributeSpec):
            raise TypeError("MAttributeSpecArray holds MAttributeSpec values")
        list.insert(self, int(index), MAttributeSpec(value))

    def set(self, value, index):
        if not isinstance(value, MAttributeSpec):
            raise TypeError("MAttributeSpecArray holds MAttributeSpec values")
        list.__setitem__(self, int(index), MAttributeSpec(value))

    def __setitem__(self, index, value):
        if isinstance(index, slice):
            list.__setitem__(self, index, [MAttributeSpec(v) for v in value])
        else:
            list.__setitem__(self, index, MAttributeSpec(value))

    def begin(self):
        return _ArrayCursor(self)

    cbegin = begin

    def end(self):
        return _ArrayCursor(self, True)

    cend = end


class MTrimBoundaryArray(_A5Array):
    _item = staticmethod(lambda x: x)
    _blank = staticmethod(lambda: MObjectArray())
    _increment = 0

    def _checked(self, boundary):
        if not isinstance(boundary, MObjectArray):
            raise RuntimeError("(kInvalidParameter): A trim boundary is an MObjectArray")
        return boundary

    def append(self, boundary):
        list.append(self, self._checked(boundary))

    def insert(self, boundary, index):
        list.insert(self, int(index), self._checked(boundary))

    def set(self, boundary, index):
        list.__setitem__(self, int(index), self._checked(boundary))

    def assign(self, source):
        self[:] = list(source)
        return None

    def reserve(self, length):
        return None

    def size(self):
        return len(self)

    def get(self, index):
        return self[int(index)]

    def getMergedBoundary(self, index, status=None):
        i = int(index)
        if i < 0 or i >= len(self):
            _a5_fail("(kFailure): The trim boundary index is out of range")
        boundary = self[i]
        if len(boundary) == 0:
            _a5_fail("(kFailure): The trim boundary is NULL")
        first = boundary[0]
        merged = first
        for item in boundary[1:]:
            if not _a5_same_object(item, first):
                merged = MObject()
                break
        _a5_status(status, MStatus.kSuccess)
        return merged

    def begin(self):
        return _ArrayCursor(self)

    cbegin = begin

    def end(self):
        return _ArrayCursor(self, True)

    cend = end


# ---------------------------------------------------------------------------------------------------------------------
# Attribute indexes, specs and patterns


class MAttributeIndex:
    """One index of an attribute spec: an integer or a float value with optional bounds."""

    kInteger = 0
    kFloat = 1

    def __init__(self, value=None):
        self._type = self.kInteger
        self._value = None
        self._lower = None
        self._upper = None
        if isinstance(value, MAttributeIndex):
            self._type = value._type
            self._value = value._value
            self._lower = value._lower
            self._upper = value._upper
        elif isinstance(value, float):
            self._type = self.kFloat
            self._value = float(value)
        elif value is not None:
            self._type = self.kInteger
            self._value = int(value)
    @classmethod
    def className(cls):
        return cls.__name__

    def type(self):
        return self._type

    def setType(self, index_type):
        self._type = int(index_type)
        self._value = None
        return None

    def assign(self, other):
        if not isinstance(other, MAttributeIndex):
            raise TypeError("assign needs an MAttributeIndex")
        self._type = other._type
        self._value = other._value
        self._lower = other._lower
        self._upper = other._upper
        return None

    def hasRange(self):
        return self._lower is not None or self._upper is not None

    def hasValidRange(self):
        if not self.hasRange():
            return True
        if self._lower is None or self._upper is None:
            return True
        return self._lower <= self._upper

    def hasLowerBound(self):
        return self._lower is not None

    def hasUpperBound(self):
        return self._upper is not None

    def isBounded(self):
        return self._value is not None or (self._lower is not None and self._upper is not None)

    def _store(self, value, real):
        if real or (self._type == self.kFloat and not isinstance(value, int)):
            self._type = self.kFloat
            self._value = float(value)
        else:
            self._type = self.kInteger
            self._value = int(value)
        return None

    def setValue(self, value):
        self._lower = None
        self._upper = None
        return self._store(value, isinstance(value, float))

    def setLower(self, value):
        self._lower = float(value) if self._type == self.kFloat else int(value)
        return None

    def setUpper(self, value):
        self._upper = float(value) if self._type == self.kFloat else int(value)
        return None

    def _check(self, pointer, value):
        if value is None:
            _a5_fail("(kFailure): The attribute index has no value")
        if self._type == self.kInteger and not _a5_is_int_ptr(pointer):
            _a5_fail("(kFailure): The attribute index is an integer")
        if self._type == self.kFloat and _a5_is_int_ptr(pointer):
            _a5_fail("(kFailure): The attribute index is a float")

    def getValue(self, pointer):
        self._check(pointer, self._value)
        _put(pointer, self._value)
        return None

    def getLower(self, pointer):
        if self._lower is None:
            _a5_fail("(kFailure): The attribute index has no lower bound")
        self._check(pointer, self._lower)
        _put(pointer, self._lower)
        return None

    def getUpper(self, pointer):
        if self._upper is None:
            _a5_fail("(kFailure): The attribute index has no upper bound")
        self._check(pointer, self._upper)
        _put(pointer, self._upper)
        return None

    def __eq__(self, other):
        return (
            isinstance(other, MAttributeIndex)
            and self._type == other._type
            and self._value == other._value
            and self._lower == other._lower
            and self._upper == other._upper
        )

    def __ne__(self, other):
        return not self == other


class MAttributeSpec:
    """A named attribute with a dimension count and one MAttributeIndex per dimension."""

    def __init__(self, other=None):
        self._name = ""
        self._dimensions = 0
        self._indexes = {}
        if isinstance(other, MAttributeSpec):
            self._name = other._name
            self._dimensions = other._dimensions
            self._indexes = {k: MAttributeIndex(v) for k, v in other._indexes.items()}
        elif other is not None:
            self._name = str(other)
    @classmethod
    def className(cls):
        return cls.__name__

    def name(self):
        return MString(self._name)

    def setName(self, name):
        self._name = str(name)
        return None

    def dimensions(self):
        return self._dimensions

    def setDimensions(self, dimensions):
        self._dimensions = int(dimensions)
        return None

    def assign(self, other):
        if not isinstance(other, MAttributeSpec):
            raise TypeError("assign needs an MAttributeSpec")
        self._name = other._name
        self._dimensions = other._dimensions
        self._indexes = {k: MAttributeIndex(v) for k, v in other._indexes.items()}
        return None

    def __getitem__(self, index):
        i = int(index)
        if i not in self._indexes:
            self._indexes[i] = MAttributeIndex()
        return self._indexes[i]

    def __eq__(self, other):
        if not isinstance(other, MAttributeSpec):
            return False
        if self._name != other._name or self._dimensions != other._dimensions:
            return False
        keys = set(self._indexes) | set(other._indexes)
        return all(self._indexes.get(k, MAttributeIndex()) == other._indexes.get(k, MAttributeIndex()) for k in keys)

    def __ne__(self, other):
        return not self == other


class MAttributePattern:
    """A named set of root attributes the host can apply to nodes."""

    _patterns = {}

    def __init__(self, source=None):
        self._name = ""
        self._roots = []
        if isinstance(source, MAttributePattern):
            self._name = source._name
            self._roots = list(source._roots)
        elif source is not None:
            self._name = str(source)
            MAttributePattern._patterns[self._name] = self
    @classmethod
    def className(cls):
        return cls.__name__

    def name(self):
        return MString(self._name)

    def addRootAttr(self, attribute):
        self._roots.append(attribute)
        return None

    def rootAttrCount(self):
        return len(self._roots)

    def rootAttr(self, index):
        i = int(index)
        if i < 0 or i >= len(self._roots):
            _a5_fail("(kFailure): The root attribute index is out of range")
        return self._roots[i]

    def removeRootAttr(self, attribute):
        if isinstance(attribute, MObject):
            for i, held in enumerate(self._roots):
                if _a5_same_object(held, attribute):
                    del self._roots[i]
                    return None
            return None
        i = int(attribute)
        if 0 <= i < len(self._roots):
            del self._roots[i]
        return None

    @staticmethod
    def findPattern(name):
        key = str(name)
        held = MAttributePattern._patterns.get(key)
        if held is not None:
            return held
        try:
            import maya.cmds as cmds

            if key in (cmds.listAttrPatterns() or []):
                made = MAttributePattern(key)
                return made
        except Exception:
            pass
        return None

    @staticmethod
    def attrPatternCount():
        count = 0
        try:
            import maya.cmds as cmds

            count = len(cmds.listAttrPatterns() or [])
        except Exception:
            count = 0
        return max(count, len(MAttributePattern._patterns))

    @staticmethod
    def attrPattern(index):
        i = int(index)
        try:
            import maya.cmds as cmds

            names = cmds.listAttrPatterns() or []
        except Exception:
            names = []
        if 0 <= i < len(names):
            return MAttributePattern.findPattern(names[i])
        local = list(MAttributePattern._patterns.values())
        j = i - len(names)
        if 0 <= j < len(local):
            return local[j]
        return None

    def __eq__(self, other):
        return isinstance(other, MAttributePattern) and self._name == other._name and self._roots == other._roots

    def __ne__(self, other):
        return not self == other


# ---------------------------------------------------------------------------------------------------------------------
# External content tables


class MExternalContentInfoTable:
    """The external files a scene's nodes point at: written name, resolved name, node and roles."""

    def __init__(self, source=None):
        self._entries = []
        if isinstance(source, MExternalContentInfoTable):
            self._entries = [dict(e) for e in source._entries]

    def _add(self, args):
        key = str(args[0])
        unresolved = str(args[1])
        resolved = str(args[2])
        context = ""
        roles = []
        rest = list(args[3:])
        if rest and isinstance(rest[0], (list, tuple, MStringArray)):
            roles = [str(r) for r in rest[0]]
        elif len(rest) >= 2:
            context = str(rest[0])
            roles = [str(r) for r in rest[1]]
        for entry in self._entries:
            if entry["key"] == key:
                entry.update({"unresolved": unresolved, "resolved": resolved, "context": context, "roles": roles})
                return None
        self._entries.append(
            {"key": key, "unresolved": unresolved, "resolved": resolved, "context": context, "roles": roles}
        )
        return None

    def addResolvedEntry(self, *args):
        return self._add(args)

    def addUnresolvedEntry(self, *args):
        return self._add((args[0], args[1], "", "") + tuple(args[2:]))

    def length(self):
        return len(self._entries)

    def _entry(self, key):
        for entry in self._entries:
            if entry["key"] == str(key):
                return entry
        _a5_fail("(kFailure): No external content entry has that key")
        return None

    def getInfo(self, key, *outs):
        return self._fill(self._entry(key), outs)

    def getEntry(self, index, key, *outs):
        i = int(index)
        if i < 0 or i >= len(self._entries):
            _a5_fail("(kFailure): The external content entry index is out of range")
        _a5_out_str(key, self._entries[i]["key"])
        return self._fill(self._entries[i], outs)

    def _fill(self, entry, outs):
        outs = list(outs)
        if len(outs) >= 4:
            _a5_out_str(outs[0], entry["unresolved"])
            _a5_out_str(outs[1], entry["resolved"])
            _a5_out_str(outs[2], entry["context"])
            _a5_out_strs(outs[3], entry["roles"])
        elif len(outs) == 3:
            _a5_out_str(outs[0], entry["unresolved"])
            _a5_out_str(outs[1], entry["resolved"])
            _a5_out_strs(outs[2], entry["roles"])
        elif len(outs) == 2:
            _a5_out_str(outs[0], entry["unresolved"])
            _a5_out_str(outs[1], entry["resolved"])
        return None


class MExternalContentLocationTable:
    """Where each external file is: a key and its location."""

    def __init__(self, source=None):
        self._entries = []
        if isinstance(source, MExternalContentLocationTable):
            self._entries = [tuple(e) for e in source._entries]

    def addEntry(self, key, location):
        entry = (str(key), str(location))
        for i, held in enumerate(self._entries):
            if held[0] == entry[0]:
                self._entries[i] = entry
                return None
        self._entries.append(entry)
        return None

    def length(self):
        return len(self._entries)

    def getEntry(self, index, key, location):
        i = int(index)
        if i < 0 or i >= len(self._entries):
            _a5_fail("(kFailure): The location entry index is out of range")
        _a5_out_str(key, self._entries[i][0])
        _a5_out_str(location, self._entries[i][1])
        return None

    def getLocation(self, key, location):
        for held in self._entries:
            if held[0] == str(key):
                _a5_out_str(location, held[1])
                return None
        _a5_fail("(kFailure): No location entry has that key")
        return None


# ---------------------------------------------------------------------------------------------------------------------
# IFF tags, timers, atomics, locks and threads


class MIffTag:
    """A four-character IFF chunk tag."""

    def _make(text):
        return (ord(text[0]) << 24) | (ord(text[1]) << 16) | (ord(text[2]) << 8) | ord(text[3])

    def __init__(self, *args):
        self._tag = 0
        if not args:
            return
        if len(args) == 1:
            value = args[0]
            if isinstance(value, MIffTag):
                self._tag = value._tag
            elif isinstance(value, str):
                if len(value) != 4:
                    _a5_fail("(kInvalidParameter): An IFF tag is exactly four characters")
                self._tag = MIffTag._make(value)
            else:
                self._tag = int(value) & 0xFFFFFFFF
            return
        if len(args) == 4:
            def byte(value):
                return ord(value) if isinstance(value, str) else int(value)

            self._tag = (
                (byte(args[0]) & 0xFF) << 24
                | (byte(args[1]) & 0xFF) << 16
                | (byte(args[2]) & 0xFF) << 8
                | (byte(args[3]) & 0xFF)
            )
            return
        _a5_fail("(kInvalidParameter): An IFF tag is four characters or one number")

    def __int__(self):
        return self._tag

    def __index__(self):
        return self._tag

    def __str__(self):
        return "".join(chr((self._tag >> shift) & 0xFF) for shift in (24, 16, 8, 0))

    def __repr__(self):
        return "MIffTag(%r)" % str(self)

    def __eq__(self, other):
        if isinstance(other, MIffTag):
            return self._tag == other._tag
        if isinstance(other, int):
            return self._tag == (other & 0xFFFFFFFF)
        return NotImplemented

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._tag)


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


class MAtomic:
    """The reference's atomic integer operations over a caller's int pointer."""

    @staticmethod
    def _read(pointer):
        return int(_get(pointer))

    @staticmethod
    def _write(pointer, value):
        _put(pointer, int(value))
        return int(value)

    @staticmethod
    def preIncrement(pointer):
        return MAtomic._write(pointer, MAtomic._read(pointer) + 1)

    @staticmethod
    def postIncrement(pointer):
        old = MAtomic._read(pointer)
        MAtomic._write(pointer, old + 1)
        return old

    @staticmethod
    def increment(pointer, incrementValue):
        return MAtomic._write(pointer, MAtomic._read(pointer) + int(incrementValue))

    @staticmethod
    def preDecrement(pointer):
        return MAtomic._write(pointer, MAtomic._read(pointer) - 1)

    @staticmethod
    def postDecrement(pointer):
        old = MAtomic._read(pointer)
        MAtomic._write(pointer, old - 1)
        return old

    @staticmethod
    def decrement(pointer, decrementValue):
        return MAtomic._write(pointer, MAtomic._read(pointer) - int(decrementValue))

    @staticmethod
    def set(pointer, newValue):
        return MAtomic._write(pointer, int(newValue))

    @staticmethod
    def compareAndSwap(pointer, compareValue, swapValue):
        old = MAtomic._read(pointer)
        if old == int(compareValue):
            MAtomic._write(pointer, int(swapValue))
        return old


class MSpinLock:
    """A lock the caller takes and leaves; tryLock reports whether it took it."""

    def __init__(self):
        self._held = False

    def lock(self):
        while self._held:
            _a5_time.sleep(0)
        self._held = True
        return None

    def tryLock(self):
        if self._held:
            return False
        self._held = True
        return True

    def unlock(self):
        self._held = False
        return None


class MMutexLock:
    """A mutual-exclusion lock over a boolean the calling thread owns."""

    def __init__(self):
        self._held = False

    @classmethod
    def className(cls):
        return cls.__name__

    def lock(self):
        while self._held:
            _a5_time.sleep(0)
        self._held = True
        return None

    def tryLock(self):
        if self._held:
            return False
        self._held = True
        return True

    def unlock(self):
        self._held = False
        return None


class MTimer:
    """A stopped clock: the time between beginTimer and endTimer, accumulated across runs."""

    def __init__(self, source=None):
        self._elapsed = 0.0
        self._start = None
        if isinstance(source, MTimer):
            self._elapsed = source._elapsed
            self._start = source._start

    def beginTimer(self):
        self._start = _a5_time.perf_counter()
        return None

    def endTimer(self):
        if self._start is not None:
            self._elapsed += _a5_time.perf_counter() - self._start
            self._start = None
        return None

    def elapsedTime(self):
        total = self._elapsed
        if self._start is not None:
            total += _a5_time.perf_counter() - self._start
        return total

    def clear(self):
        self._elapsed = 0.0
        self._start = None
        return None

    def __eq__(self, other):
        return isinstance(other, MTimer) and abs(self.elapsedTime() - other.elapsedTime()) < 1e-9

    def __ne__(self, other):
        return not self == other


class MThreadUtils:
    """The process's thread count and cache line size."""

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def getNumThreads():
        return _a5_os.cpu_count() or 1

    @staticmethod
    def syncNumOpenMPThreads():
        return None

    @staticmethod
    def getCacheLineSize():
        return 64


class MThreadAsync:
    """Runs a task and then its asynchronous callback, on the calling thread in this host."""

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def init():
        return None

    @staticmethod
    def createTask(function, data, asyncCallback, root):
        if not callable(function):
            _a5_fail("(kInvalidParameter): The task is not callable")
        if asyncCallback is not None and not callable(asyncCallback):
            _a5_fail("(kInvalidParameter): The asynchronous callback is not callable")
        if root is not None and not hasattr(root, "__a5_thread_root__"):
            _a5_fail("(kInvalidParameter): The root task is not a thread root")
        function(data)
        if asyncCallback is not None:
            asyncCallback(data)
        return None

    @staticmethod
    def release():
        return None


class _A5ThreadRoot:
    __a5_thread_root__ = True

    def __init__(self):
        self.tasks = []


class MThreadPool:
    """A parallel region: tasks made inside it run in the order they were made."""

    _current = None

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def init():
        return None

    @staticmethod
    def newParallelRegion(function, data):
        if not callable(function):
            _a5_fail("(kInvalidParameter): The region function is not callable")
        root = _A5ThreadRoot()
        outer = MThreadPool._current
        MThreadPool._current = root
        try:
            function(data, root)
        finally:
            MThreadPool._current = outer
        for task, task_data in root.tasks:
            task(task_data)
        return None

    @staticmethod
    def createTask(function, data, root):
        if not hasattr(root, "__a5_thread_root__"):
            _a5_fail("(kInvalidParameter): The root task is not a thread root")
        root.tasks.append((function, data))
        return None

    @staticmethod
    def executeAndJoin(root):
        if not hasattr(root, "__a5_thread_root__"):
            _a5_fail("(kInvalidParameter): The root task is not a thread root")
        for task, task_data in root.tasks:
            task(task_data)
        root.tasks = []
        return None

    @staticmethod
    def release():
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Unique strings, UUIDs, weights, boxes and planes


class MUniqueString:
    """An interned string: the same text is the same object, and its hash is FNV-1a over the bytes."""

    _pool = {}

    def __new__(cls, value=""):
        held = object.__new__(cls)
        held._text = value._text if isinstance(value, MUniqueString) else str(value)
        return held

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def intern(value):
        text = value._text if isinstance(value, MUniqueString) else str(value)
        held = MUniqueString._pool.get(text)
        if held is None:
            held = MUniqueString(text)
            MUniqueString._pool[text] = held
        return held

    def string(self):
        return MString(self._text)

    def hash(self):
        value = 0xCBF29CE484222325
        for byte in self._text.encode("utf-8"):
            value ^= byte
            value = (value * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
        return value

    def _other(self, other):
        if isinstance(other, MUniqueString):
            return other._text
        return str(other)

    def __eq__(self, other):
        if isinstance(other, (MUniqueString, str)):
            return self._text == self._other(other)
        return NotImplemented

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    def __lt__(self, other):
        return self._text < self._other(other)

    def __le__(self, other):
        return self._text <= self._other(other)

    def __gt__(self, other):
        return self._text > self._other(other)

    def __ge__(self, other):
        return self._text >= self._other(other)

    def __hash__(self):
        return hash(self._text)

    def __str__(self):
        return self._text

    def __repr__(self):
        return "MUniqueString(%r)" % self._text


class MUuid:
    """A 128-bit identifier, sixteen bytes in the reference's order."""

    def __init__(self, value=None):
        self._bytes = bytes(16)
        if isinstance(value, MUuid):
            self._bytes = value._bytes
        elif isinstance(value, str):
            text = value.strip().strip("{}").replace("-", "")
            if len(text) != 32:
                _a5_fail("(kInvalidParameter): A UUID string has 32 hexadecimal digits")
            try:
                self._bytes = bytes.fromhex(text)
            except ValueError:
                _a5_fail("(kInvalidParameter): A UUID string has 32 hexadecimal digits")
        elif isinstance(value, (bytes, bytearray)) and len(value) == 16:
            self._bytes = bytes(value)
        elif value is not None:
            raw = list(value)
            if len(raw) == 4:
                self._bytes = b"".join(int(x).to_bytes(4, "big") for x in raw)
            elif len(raw) >= 16:
                self._bytes = bytes(int(x) & 0xFF for x in raw[:16])

    @classmethod
    def className(cls):
        return cls.__name__

    def get(self, pointer):
        _put(pointer, *self._bytes)
        return None

    def asString(self):
        text = self._bytes.hex().upper()
        return MString("%s-%s-%s-%s-%s" % (text[0:8], text[8:12], text[12:16], text[16:20], text[20:32]))

    def copy(self, other):
        if not isinstance(other, MUuid):
            raise TypeError("copy needs an MUuid")
        self._bytes = other._bytes
        return None

    def valid(self):
        return any(self._bytes)

    def generate(self):
        self._bytes = _a5_os.urandom(16)
        return None

    def __eq__(self, other):
        return isinstance(other, MUuid) and self._bytes == other._bytes

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._bytes)


class MWeight:
    """A skin weight: an influence and a seam value."""

    def __init__(self, influence=0.0, seam=0.0):
        if isinstance(influence, MWeight):
            self._influence = influence._influence
            self._seam = influence._seam
        else:
            self._influence = float(influence)
            self._seam = float(seam)

    @classmethod
    def className(cls):
        return cls.__name__

    def influence(self):
        return self._influence

    def seam(self):
        return self._seam

    def setInfluence(self, influence):
        self._influence = float(influence)
        return None

    def setSeam(self, seam):
        self._seam = float(seam)
        return None

    def __eq__(self, other):
        return isinstance(other, MWeight) and self._influence == other._influence and self._seam == other._seam

    def __ne__(self, other):
        return not self == other


class MBoundingBox:
    """An axis-aligned box: two corners, the sizes and the containment tests."""

    def __init__(self, corner1=None, corner2=None):
        self._min = None
        self._max = None
        if isinstance(corner1, MBoundingBox):
            if corner1._min is not None:
                self._min = MPoint(corner1._min)
                self._max = MPoint(corner1._max)
        elif corner1 is not None:
            self.expand(MPoint(corner1))
            if corner2 is not None:
                self.expand(MPoint(corner2))

    def _corner(self, value):
        return MPoint(value) if value is not None else MPoint(0.0, 0.0, 0.0)

    def clear(self):
        self._min = None
        self._max = None
        return None

    def expand(self, point):
        if isinstance(point, MBoundingBox):
            if point._min is not None:
                self.expand(point._min)
                self.expand(point._max)
            return None
        p = MPoint(point)
        if self._min is None:
            self._min = MPoint(p)
            self._max = MPoint(p)
        else:
            self._min = MPoint(min(self._min.x, p.x), min(self._min.y, p.y), min(self._min.z, p.z))
            self._max = MPoint(max(self._max.x, p.x), max(self._max.y, p.y), max(self._max.z, p.z))
        return None

    def transformUsing(self, matrix):
        m = MMatrix(matrix)
        if self._min is None:
            return None
        corners = [
            MPoint(self._min.x, self._min.y, self._min.z) * m,
            MPoint(self._min.x, self._min.y, self._max.z) * m,
            MPoint(self._min.x, self._max.y, self._min.z) * m,
            MPoint(self._min.x, self._max.y, self._max.z) * m,
            MPoint(self._max.x, self._min.y, self._min.z) * m,
            MPoint(self._max.x, self._min.y, self._max.z) * m,
            MPoint(self._max.x, self._max.y, self._min.z) * m,
            MPoint(self._max.x, self._max.y, self._max.z) * m,
        ]
        self.clear()
        for corner in corners:
            self.expand(corner)
        return None

    def min(self):
        return self._corner(self._min)

    def max(self):
        return self._corner(self._max)

    def center(self):
        a, b = self.min(), self.max()
        return MPoint((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, (a.z + b.z) / 2.0)

    def width(self):
        return self.max().x - self.min().x

    def height(self):
        return self.max().y - self.min().y

    def depth(self):
        return self.max().z - self.min().z

    def contains(self, point):
        p = MPoint(point)
        if self._min is None:
            return False
        return (
            self._min.x <= p.x <= self._max.x
            and self._min.y <= p.y <= self._max.y
            and self._min.z <= p.z <= self._max.z
        )

    def __eq__(self, other):
        return (
            isinstance(other, MBoundingBox)
            and self.min() == other.min()
            and self.max() == other.max()
        )

    def __ne__(self, other):
        return not self == other

    def intersects(self, box, tol=0.0):
        if not isinstance(box, MBoundingBox) or self._min is None or box._min is None:
            return False
        t = float(tol)
        return (
            self._min.x <= box._max.x + t
            and self._max.x + t >= box._min.x
            and self._min.y <= box._max.y + t
            and self._max.y + t >= box._min.y
            and self._min.z <= box._max.z + t
            and self._max.z + t >= box._min.z
        )


class MPlane:
    """A plane n.x + d = 0, and the distances of points from it."""

    def __init__(self, a=None, b=None, c=None, d=None):
        self._normal = MVector(0.0, 0.0, 1.0)
        self._distance = 0.0
        if isinstance(a, MPlane):
            self._normal, self._distance = MVector(a._normal), a._distance
        elif a is not None and b is not None and c is not None and d is not None:
            self.setPlane(a, b, c, d)

    @classmethod
    def className(cls):
        return cls.__name__

    def normal(self):
        return MVector(self._normal)

    def distance(self, *args):
        if args:
            return abs(self.directedDistance(args[0]))
        return self._distance

    def relativeDistance(self, point):
        return abs(self.directedDistance(point))

    def directedDistance(self, point):
        p = MVector(point)
        return self._normal.x * p.x + self._normal.y * p.y + self._normal.z * p.z + self._distance

    def setPlane(self, *args):
        if len(args) == 2:
            normal = MVector(args[0])
            length = _a5_math.sqrt(normal.x * normal.x + normal.y * normal.y + normal.z * normal.z)
            if length == 0.0:
                _a5_fail("(kInvalidParameter): A plane needs a normal")
            self._normal = MVector(normal.x / length, normal.y / length, normal.z / length)
            self._distance = float(args[1]) / length
            return None
        if len(args) == 4:
            return self.setPlane(MVector(float(args[0]), float(args[1]), float(args[2])), float(args[3]))
        _a5_fail("(kInvalidParameter): setPlane takes a normal and a distance, or four numbers")

    def __eq__(self, other):
        return (
            isinstance(other, MPlane)
            and self._normal == other._normal
            and abs(self._distance - other._distance) < 1e-12
        )

    def __ne__(self, other):
        return not self == other


class MSharedPtr:
    """A shared pointer to a 1.0 value: get, reset, and the value's own attributes through it."""

    def __init__(self, value=None):
        if isinstance(value, MSharedPtr):
            self._value = value._value
        else:
            self._value = value

    @classmethod
    def className(cls):
        return cls.__name__

    def get(self):
        return self._value

    def reset(self):
        self._value = None
        return None

    def __bool__(self):
        return self._value is not None

    def __eq__(self, other):
        if isinstance(other, MSharedPtr):
            return self._value is other._value or self._value == other._value
        return self._value == other

    def __ne__(self, other):
        return not self == other

    def __getattr__(self, name):
        if name.startswith("_"):
            raise AttributeError(name)
        value = self.__dict__.get("_value")
        if value is None:
            raise AttributeError(name)
        return getattr(value, name)


class MProfilingScope:
    """A profiler event that ends when the scope is destroyed."""

    def __init__(self, categoryId, colorIndex, eventName, description=None, associatedNode=None, status=None):
        self._event = MProfiler.eventBegin(int(categoryId), int(colorIndex), str(eventName), str(description or ""))
        _a5_status(status, MStatus.kSuccess)

    @classmethod
    def className(cls):
        return cls.__name__

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self._end()
        return False

    def _end(self):
        if self._event is not None and self._event >= 0:
            MProfiler.eventEnd(self._event)
            self._event = None

    def __del__(self):
        try:
            self._end()
        except Exception:
            pass


# ---------------------------------------------------------------------------------------------------------------------
# Computation, cache descriptions and the long-tail records


class MComputation:
    """A long operation's progress range and its interruption flag."""

    def __init__(self):
        self._min = 0
        self._max = 100
        self._progress = 0
        self._interrupt = False

    @classmethod
    def className(cls):
        return cls.__name__

    def beginComputation(self, showProgressBar=False, isInterruptable=True, useWaitCursor=True):
        self._interrupt = False
        return None

    def endComputation(self):
        return None

    def isInterruptRequested(self):
        return self._interrupt

    def setProgressRange(self, minValue, maxValue):
        if int(minValue) > int(maxValue):
            _a5_fail("(kInvalidParameter): The progress range is empty")
        self._min = int(minValue)
        self._max = int(maxValue)
        return None

    def progressMin(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._min

    def progressMax(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._max

    def setProgress(self, amount):
        self._progress = max(self._min, min(self._max, int(amount)))
        return None

    def progress(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._progress

    def setProgressStatus(self, text):
        return None


class MCacheFormatDescription:
    """A geometry cache format: its channels, their sampling and its description."""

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

    def __init__(self, source=None):
        self._distribution = self.kNoFile
        self._time_per_frame = MTime(1.0)
        self._info = []
        self._channels = []
        if isinstance(source, MCacheFormatDescription):
            self._distribution = source._distribution
            self._time_per_frame = MTime(source._time_per_frame)
            self._info = list(source._info)
            self._channels = [dict(c) for c in source._channels]

    @classmethod
    def className(cls):
        return cls.__name__

    def setDistribution(self, distribution):
        self._distribution = int(distribution)
        return None

    def getDistribution(self):
        return self._distribution

    def setTimePerFrame(self, frame):
        self._time_per_frame = MTime(frame)
        return None

    def getTimePerFrame(self):
        return MTime(self._time_per_frame)

    def addDescriptionInfo(self, info):
        self._info.append(MString(str(info)))
        return None

    def getDescriptionInfo(self, info=None):
        if info is None:
            return MStringArray([MString(x) for x in self._info])
        _a5_out_strs(info, self._info)
        return None

    def addChannel(self, name, interpretation, dataType, samplingType, samplingRate, startTime, endTime, status=None):
        index = len(self._channels)
        self._channels.append(
            {
                "name": str(name),
                "interpretation": str(interpretation),
                "type": int(dataType),
                "sampling": int(samplingType),
                "rate": MTime(samplingRate),
                "start": MTime(startTime),
                "end": MTime(endTime),
            }
        )
        _a5_status(status, MStatus.kSuccess)
        if isinstance(status, _Ptr):
            _put(status, MStatus.kSuccess)
        return index

    def getNumChannels(self):
        return len(self._channels)

    def _channel(self, index):
        i = int(index)
        if i < 0 or i >= len(self._channels):
            _a5_fail("(kFailure): The cache channel index is out of range")
        return self._channels[i]

    def getChannelName(self, index):
        return MString(self._channel(index)["name"])

    def getChannelInterpretation(self, index):
        return MString(self._channel(index)["interpretation"])

    def getChannelDataType(self, index):
        return self._channel(index)["type"]

    def getChannelSamplingType(self, index):
        return self._channel(index)["sampling"]

    def getChannelSamplingRate(self, index):
        return MTime(self._channel(index)["rate"])

    def getChannelStartTime(self, index):
        return MTime(self._channel(index)["start"])

    def getChannelEndTime(self, index):
        return MTime(self._channel(index)["end"])

    def getStartAndEndTimes(self, startTime, endTime):
        if not self._channels:
            _a5_out_time(startTime, 0.0)
            _a5_out_time(endTime, 0.0)
            return None
        start = min(MTime(c["start"]).value for c in self._channels)
        end = max(MTime(c["end"]).value for c in self._channels)
        _a5_out_time(startTime, start)
        _a5_out_time(endTime, end)
        return None


class MCacheConfigRuleRegistry:
    """The cache configuration rule filters a plug-in registers."""

    _filters = {}
    _registering = False

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def setRegisteringCallableScript():
        MCacheConfigRuleRegistry._registering = True
        return None

    @staticmethod
    def registeringCallableScript():
        return MCacheConfigRuleRegistry._registering

    @staticmethod
    def registerFilter(name, creator):
        key = str(name)
        if not key:
            _a5_fail("(kInvalidParameter): A cache config rule filter needs a name")
        if not callable(creator):
            _a5_fail("(kInvalidParameter): The creator is not callable")
        MCacheConfigRuleRegistry._filters[key] = creator
        return None

    @staticmethod
    def unregisterFilter(name):
        key = str(name)
        if key not in MCacheConfigRuleRegistry._filters:
            _a5_fail("(kFailure): No cache config rule filter has that name")
        del MCacheConfigRuleRegistry._filters[key]
        return None


class MDAGDrawOverrideInfo:
    """The two draw-override choices: display type and level of detail."""

    kDisplayTypeNormal = 0
    kDisplayTypeReference = 1
    kDisplayTypeTemplate = 2
    kLODFull = 0
    kLODBoundingBox = 1


class MaterialInputData:
    """The material inputs a shading function reads: shininess, colours and transparency."""

    shininess = 0.0
    ambient = MColor(0.0, 0.0, 0.0, 1.0)
    diffuse = MColor(0.0, 0.0, 0.0, 1.0)
    emission = MColor(0.0, 0.0, 0.0, 1.0)
    specular = MColor(0.0, 0.0, 0.0, 1.0)
    hasTransparency = False

    def __init__(self, shininess=0.0, ambient=None, diffuse=None, emission=None, specular=None, hasTransparency=False):
        self.shininess = float(shininess)
        self.ambient = MColor(ambient) if ambient is not None else MColor(0.0, 0.0, 0.0, 1.0)
        self.diffuse = MColor(diffuse) if diffuse is not None else MColor(0.0, 0.0, 0.0, 1.0)
        self.emission = MColor(emission) if emission is not None else MColor(0.0, 0.0, 0.0, 1.0)
        self.specular = MColor(specular) if specular is not None else MColor(0.0, 0.0, 0.0, 1.0)
        self.hasTransparency = bool(hasTransparency)


class MImageFileInfo:
    """An image file's size, channels and pixel description."""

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

    def __init__(self, source=None):
        self._width = 0
        self._height = 0
        self._channels = 0
        self._images = 0
        self._pixel = MImage.kByte
        self._image = self.kImageTypeUnknown
        self._hardware = self.kHwTextureUnknown
        self._alpha = False
        self._mips = False
        if isinstance(source, MImageFileInfo):
            self._width, self._height, self._channels, self._images = source._width, source._height, source._channels, source._images
            self._pixel, self._image, self._hardware = source._pixel, source._image, source._hardware
            self._alpha, self._mips = source._alpha, source._mips

    @classmethod
    def className(cls):
        return cls.__name__

    def width(self, value=None):
        if value is None:
            return self._width
        self._width = int(value)
        return None

    def height(self, value=None):
        if value is None:
            return self._height
        self._height = int(value)
        return None

    def channels(self, value=None):
        if value is None:
            return self._channels
        self._channels = int(value)
        return None

    def numberOfImages(self, value=None):
        if value is None:
            return self._images
        self._images = int(value)
        return None

    def pixelType(self, value=None):
        if value is None:
            return self._pixel
        if int(value) not in (MImage.kUnknown, MImage.kByte, MImage.kFloat):
            _a5_fail("(kInvalidParameter): That pixel type is not an MImage pixel type")
        self._pixel = int(value)
        return None

    def imageType(self, value=None):
        if value is None:
            return self._image
        if int(value) not in (self.kImageTypeUnknown, self.kImageTypeColor, self.kImageTypeNormal, self.kImageTypeBump):
            _a5_fail("(kInvalidParameter): That image type is not an image type")
        self._image = int(value)
        return None

    def hardwareType(self, value=None):
        if value is None:
            return self._hardware
        if int(value) not in (
            self.kHwTextureUnknown,
            self.kHwTexture1D,
            self.kHwTexture2D,
            self.kHwTexture3D,
            self.kHwTextureRectangle,
            self.kHwTextureCubeMap,
        ):
            _a5_fail("(kInvalidParameter): That hardware type is not a texture type")
        self._hardware = int(value)
        return None

    def hasAlpha(self, value=None):
        if value is None:
            return self._alpha
        self._alpha = bool(value)
        return None

    def hasMipMaps(self, value=None):
        if value is None:
            return self._mips
        self._mips = bool(value)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Edits


class MEdit:
    """The base of the reference's edit records: what kind of edit it is and where it stands."""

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

    @classmethod
    def className(cls):
        return cls.__name__

    def editType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kNullEdit

    def getString(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString("")

    def isApplied(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._applied

    def isFailed(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._failed

    def isTopLevel(self, status=None):
        _a5_status(status, MStatus.kSuccess)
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


class MSetAttrEdit(MEdit):
    """A recorded attribute set: the plug and its full name."""

    def __init__(self, plug=None):
        MEdit.__init__(self)
        self._plug = MPlug(plug) if isinstance(plug, MPlug) else None
        self._name = ""
        if isinstance(plug, MPlug):
            try:
                self._name = str(plug.name())
            except Exception:
                self._name = ""

    def plug(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPlug(self._plug) if self._plug is not None else MPlug()

    def plugName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._name)

    def editType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kSetAttrEdit


class MConnectDisconnectAttrEdit(MEdit):
    """A recorded connection or disconnection between two plugs."""

    def __init__(self, srcName=None, dstName=None, isConnection=False):
        MEdit.__init__(self)
        self._src_name = str(srcName) if srcName is not None else ""
        self._dst_name = str(dstName) if dstName is not None else ""
        self._connection = bool(isConnection)
        self._src = None
        self._dst = None
        if srcName is not None:
            self._src = _a5_plug_object(srcName)
            self._src_name = _a5_plug_name(srcName)
        if dstName is not None:
            self._dst = _a5_plug_object(dstName)
            self._dst_name = _a5_plug_name(dstName)

    def srcPlugName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._src_name)

    def dstPlugName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._dst_name)

    def srcPlug(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPlug(self._src) if self._src is not None else MPlug()

    def dstPlug(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPlug(self._dst) if self._dst is not None else MPlug()

    def isConnection(self):
        return self._connection

    def editType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kConnectDisconnectEdit


class MAddRemoveAttrEdit(MEdit):
    """A recorded attribute addition or removal on a node."""

    def __init__(self, node=None, attributeName="", nodeName="", added=False):
        MEdit.__init__(self)
        self._node = MObject(node) if isinstance(node, MObject) else MObject()
        self._attribute = str(attributeName or "")
        self._node_name = str(nodeName or "")
        self._added = bool(added)

    def node(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject(self._node)

    def attributeName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._attribute)

    def nodeName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._node_name)

    def isAttributeAdded(self):
        return self._added

    def editType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kAddRemoveAttrEdit


class MParentingEdit(MEdit):
    """A recorded reparenting: the object that moved and its new parent."""

    def __init__(self, parentedName=None, parentName=None):
        MEdit.__init__(self)
        self._parented_name = str(parentedName) if parentedName is not None else ""
        self._parent_name = str(parentName) if parentName is not None else ""
        self._parented = _a5_node_object(parentedName) if parentedName is not None else MObject()
        self._parent = _a5_node_object(parentName) if parentName is not None else MObject()
        if parentedName is not None:
            self._parented_name = _a5_node_name(self._parented) or self._parented_name
        if parentName is not None:
            self._parent_name = _a5_node_name(self._parent) or self._parent_name

    def parentedObject(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject(self._parented)

    def parentedObjectName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._parented_name)

    def parent(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject(self._parent)

    def parentName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._parent_name)

    def editType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kParentEdit


class MFcurveEdit(MEdit):
    """A recorded F-curve edit: the curve it changed."""

    def __init__(self, curveName=None):
        MEdit.__init__(self)
        self._curve_name = str(curveName) if curveName is not None else ""
        self._curve = _a5_node_object(curveName) if curveName is not None else MObject()
        if curveName is not None:
            self._curve_name = _a5_node_name(self._curve) or self._curve_name

    def fcurve(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject(self._curve)

    def fcurveName(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MString(self._curve_name)

    def editType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kFcurveEdit


# ---------------------------------------------------------------------------------------------------------------------
# The evaluation graph


class MEvaluationNodeIterator:
    """The plug iterator of one evaluation node."""

    def __init__(self, source=None):
        self._node = source if isinstance(source, MEvaluationNode) else None
        self._done = True

    @classmethod
    def className(cls):
        return cls.__name__

    def isDone(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._done

    def plug(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPlug()

    def next(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        self._done = True
        return None

    def reset(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        self._done = True
        return None


class MEvaluationNode:
    """One node of the evaluation graph: its parents, children, plugs and the datablock it evaluates."""

    def __init__(self, source=None):
        self._parents = []
        self._children = []
        self._skips = {}
        if isinstance(source, MEvaluationNode):
            self._parents = list(source._parents)
            self._children = list(source._children)
            self._skips = dict(source._skips)

    @classmethod
    def className(cls):
        return cls.__name__

    def parentCount(self):
        return len(self._parents)

    def parent(self, index):
        i = int(index)
        if 0 <= i < len(self._parents):
            return MEvaluationNode(self._parents[i])
        return MEvaluationNode()

    def childCount(self):
        return len(self._children)

    def child(self, index):
        i = int(index)
        if 0 <= i < len(self._children):
            return MEvaluationNode(self._children[i])
        return MEvaluationNode()

    def connect(self, child, status=None):
        if not isinstance(child, MEvaluationNode):
            _a5_fail("(kInvalidParameter): connect needs an MEvaluationNode")
        self._children.append(MEvaluationNode(child))
        child._parents.append(MEvaluationNode(self))
        _a5_status(status, MStatus.kSuccess)
        return None

    def iterator(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MEvaluationNodeIterator(self)

    def _attr_key(self, attribute):
        try:
            return str(MFnAttribute(attribute).name())
        except Exception:
            return str(attribute)

    def dirtyPlugExists(self, attribute, status=None):
        _a5_status(status, MStatus.kSuccess)
        return False

    def dirtyPlug(self, attribute, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPlug()

    def dependencyNode(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject()

    def datablock(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        try:
            return MDataBlock()
        except Exception:
            return object()

    def skipEvaluation(self, attribute, allowSingleDownstreamDependency=False, status=None):
        self._skips[self._attr_key(attribute)] = bool(allowSingleDownstreamDependency)
        _a5_status(status, MStatus.kSuccess)
        return None

    def skippingEvaluation(self, attribute, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._attr_key(attribute) in self._skips


class MEvaluationGraph:
    """The graph a node is evaluated in, its context and its root."""

    def __init__(self, source=None):
        self._time = source._time if isinstance(source, MEvaluationGraph) else None
        self._root = MEvaluationNode()

    @classmethod
    def className(cls):
        return cls.__name__

    def partialEvaluation(self):
        return False

    def rootNode(self):
        return MEvaluationNode(self._root)

    def context(self, status=None):
        if isinstance(status, _Ptr):
            _put(status, MStatus.kSuccess)
        else:
            _a5_status(status, MStatus.kSuccess)
        return MDGContext(self._time)

    @staticmethod
    def ownerGraph(evalNode):
        return MEvaluationGraph()


class MEvaluationManager:
    """Whether the evaluation manager is building a graph or evaluating in this call."""

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def graphConstructionActive():
        return False

    @staticmethod
    def evaluationManagerActive(context=None):
        return False

    @staticmethod
    def evaluationInExecution(context=None):
        return False


class MGraphNodeIterator:
    """A walk over a cluster's evaluation nodes."""

    def __init__(self, source=None):
        self._at = 0

    @classmethod
    def className(cls):
        return cls.__name__

    def isDone(self, status=None):
        if isinstance(status, _Ptr):
            _put(status, MStatus.kSuccess)
        else:
            _a5_status(status, MStatus.kSuccess)
        return True

    def currentEvaluationNode(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MEvaluationNode()

    def next(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return None

    def reset(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        self._at = 0
        return None


class MCustomEvaluatorClusterNode:
    """A cluster evaluated by a custom evaluator: its scheduling and node walk."""

    kSerial = 0
    kGloballySerial = 1
    kUntrusted = 2
    kLast = 3

    def __init__(self):
        self._graph = None

    @classmethod
    def className(cls):
        return cls.__name__

    def schedulingType(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self.kSerial

    def asMObject(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject()

    def evaluate(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return None

    def evaluateNode(self, node, status=None):
        if not isinstance(node, MEvaluationNode):
            _a5_status(status, MStatus.kInvalidParameter)
            _a5_fail("(kInvalidParameter): evaluateNode needs an MEvaluationNode")
        _a5_status(status, MStatus.kSuccess)
        return None

    def evaluator(self, status=None):
        _a5_status(status, MStatus.kFailure)
        _a5_fail("(kFailure): There is no evaluator for this cluster node")

    def ownerGraph(self, status=None):
        _a5_status(status, MStatus.kFailure)
        _a5_fail("(kFailure): There is no owner graph for this cluster node")


class MTopologyClusterNode:
    """A cluster evaluated by a topology evaluator."""

    def __init__(self):
        self._evaluator = None

    @classmethod
    def className(cls):
        return cls.__name__

    def asMObject(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MObject()

    def ownerGraph(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MEvaluationGraph()

    def evaluator(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        if self._evaluator is None:
            self._evaluator = _a5_topology_evaluator()
        return self._evaluator


def _a5_topology_evaluator():
    try:
        import maya.OpenMayaMPx as mpx

        return mpx.MPxTopologyEvaluator()
    except Exception:
        return _A5TopologyEvaluatorFallback()


class _A5TopologyEvaluatorFallback:
    """A topology evaluator for builds without the MPx module: an inactive hook set."""

    def __init__(self):
        self._active = False

    @classmethod
    def className(cls):
        return "MPxTopologyEvaluator"

    def active(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._active

    def setActive(self, isNowActive, status=None):
        self._active = bool(isNowActive)
        _a5_status(status, MStatus.kSuccess)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Curve and ramp attributes


def _a5_attr_name(attribute):
    if isinstance(attribute, MObject):
        try:
            return str(MFnAttribute(attribute).name())
        except Exception:
            pass
        try:
            spec = getattr(attribute, "_attr", None)
            if isinstance(spec, dict):
                return str(spec.get("name", ""))
        except Exception:
            pass
    return str(attribute)


_CURVE_ATTRS = {}
_RAMP_ATTRS = {}


def _a5_node_key(node):
    if isinstance(node, MObject):
        return _a5_node_name(node)
    return str(node)


class MCurveAttribute:
    """A value curve on a node attribute: indexed positions with values."""

    def __init__(self, a=None, b=None, status=None):
        self._key = None
        if isinstance(a, MCurveAttribute):
            self._key = a._key
        elif isinstance(a, MPlug):
            try:
                name = str(a.name())
            except Exception:
                name = ""
            node, _, leaf = name.partition(".")
            self._key = (node, leaf)
        elif isinstance(a, MObject) and b is not None:
            self._key = (_a5_node_key(a), _a5_attr_name(b))
        elif isinstance(a, str):
            node, _, leaf = a.partition(".")
            self._key = (node, leaf)
        _a5_status(status, MStatus.kSuccess)

    @classmethod
    def className(cls):
        return cls.__name__

    def _store(self):
        if self._key is None:
            _a5_fail("(kFailure): The curve attribute is not attached to a node")
        return _CURVE_ATTRS.setdefault(self._key, {})

    def _sorted(self):
        store = self._store()
        return [store[k] for k in sorted(store, key=lambda i: (store[i][0], i))]

    def getNumEntries(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return len(self._store())

    def getEntries(self, indexes, positions, values, status=None):
        store = self._store()
        ids = sorted(store)
        _a5_out_array(indexes, ids)
        _a5_out_array(positions, [store[i][0] for i in ids])
        _a5_out_array(values, [store[i][1] for i in ids])
        _a5_status(status, MStatus.kSuccess)
        return None

    def addEntries(self, positions, values, status=None):
        store = self._store()
        if len(positions) != len(values):
            _a5_status(status, MStatus.kInvalidParameter)
            _a5_fail("(kInvalidParameter): positions and values must have the same length")
        at = max(store) + 1 if store else 0
        for position, value in zip(positions, values):
            store[at] = (float(position), float(value))
            at += 1
        _a5_status(status, MStatus.kSuccess)
        return None

    def deleteEntries(self, indexes, status=None):
        store = self._store()
        for index in indexes:
            store.pop(int(index), None)
        _a5_status(status, MStatus.kSuccess)
        return None

    def setValueAtIndex(self, value, index, status=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _a5_status(status, MStatus.kInvalidParameter)
            _a5_fail("(kInvalidParameter): No entry has that index")
        store[i] = (store[i][0], float(value))
        _a5_status(status, MStatus.kSuccess)
        return None

    def setPositionAtIndex(self, position, index, status=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _a5_status(status, MStatus.kInvalidParameter)
            _a5_fail("(kInvalidParameter): No entry has that index")
        store[i] = (float(position), store[i][1])
        _a5_status(status, MStatus.kSuccess)
        return None

    def hasIndex(self, index, status=None):
        _a5_status(status, MStatus.kSuccess)
        return int(index) in self._store()

    def _at(self, position):
        points = self._sorted()
        if not points:
            return 0.0
        if position <= points[0][0]:
            return points[0][1]
        if position >= points[-1][0]:
            return points[-1][1]
        for (p0, v0), (p1, v1) in zip(points, points[1:]):
            if p0 <= position <= p1:
                if p1 == p0:
                    return v1
                return v0 + (v1 - v0) * (position - p0) / (p1 - p0)
        return points[-1][1]

    def getValueAtPosition(self, position, value, status=None):
        _put(value, self._at(float(position)))
        _a5_status(status, MStatus.kSuccess)
        return None

    def getValuesAtPositions(self, positions, values, status=None):
        _a5_out_array(values, [self._at(float(p)) for p in positions])
        _a5_status(status, MStatus.kSuccess)
        return None

    def sampleValueCurve(self, numberOfSamples, values, status=None):
        n = int(numberOfSamples)
        if n < 2:
            _a5_status(status, MStatus.kInvalidParameter)
            _a5_fail("(kInvalidParameter): The parameter must be at least two samples")
        points = self._sorted()
        if not points:
            _a5_out_array(values, [])
            return None
        start, end = points[0][0], points[-1][0]
        step = (end - start) / float(n - 1)
        _a5_out_array(values, [self._at(start + step * i) for i in range(n)])
        _a5_status(status, MStatus.kSuccess)
        return None

    def sort(self, ascending=True, status=None):
        store = self._store()
        ordered = sorted(store.values(), key=lambda e: e[0], reverse=not bool(ascending))
        store.clear()
        for i, entry in enumerate(ordered):
            store[i] = entry
        _a5_status(status, MStatus.kSuccess)
        return MStatus.kSuccess

    def pack(self, status=None):
        store = self._store()
        ordered = [store[k] for k in sorted(store)]
        store.clear()
        for i, entry in enumerate(ordered):
            store[i] = entry
        _a5_status(status, MStatus.kSuccess)
        return MStatus.kSuccess

    def setCurve(self, values, positions, status=None):
        store = self._store()
        store.clear()
        for i, (position, value) in enumerate(zip(positions, values)):
            store[i] = (float(position), float(value))
        _a5_status(status, MStatus.kSuccess)
        return None

    @staticmethod
    def createCurveAttr(attrLongName, attrShortName, status=None):
        _a5_status(status, MStatus.kSuccess)
        return _a5_attr_object(str(attrLongName), str(attrShortName))

    @staticmethod
    def createCurve(attrLongName, attrShortName, node, values, positions, status=None):
        name = _a5_node_key(node)
        long_name = str(attrLongName)
        try:
            import maya.cmds as cmds

            cmds.addAttr(name, longName=long_name, shortName=str(attrShortName), attributeType="double", keyable=True)
        except Exception:
            pass
        store = _CURVE_ATTRS.setdefault((name, long_name), {})
        store.clear()
        for i, (position, value) in enumerate(zip(positions, values)):
            store[i] = (float(position), float(value))
        _a5_status(status, MStatus.kSuccess)
        return _a5_attr_object(long_name, str(attrShortName))

    def __eq__(self, other):
        return isinstance(other, MCurveAttribute) and self._key == other._key

    def __ne__(self, other):
        return not self == other


class MRampAttribute:
    """A colour or value ramp on a node attribute: indexed positions with values and interpolation."""

    kNone = 0
    kLinear = 1
    kSmooth = 2
    kSpline = 3

    def __init__(self, a=None, b=None, status=None):
        self._key = None
        self._color = False
        if isinstance(a, MRampAttribute):
            self._key = a._key
            self._color = a._color
        elif isinstance(a, MPlug):
            try:
                name = str(a.name())
            except Exception:
                name = ""
            node, _, leaf = name.partition(".")
            self._key = (node, leaf)
            self._color = _RAMP_ATTRS.get(self._key, {}).get("color", False)
        elif isinstance(a, MObject) and b is not None:
            self._key = (_a5_node_key(a), _a5_attr_name(b))
            self._color = _RAMP_ATTRS.get(self._key, {}).get("color", False)
        _a5_status(status, MStatus.kSuccess)

    @classmethod
    def className(cls):
        return cls.__name__

    def _store(self):
        if self._key is None:
            _a5_fail("(kFailure): The ramp attribute is not attached to a node")
        return _RAMP_ATTRS.setdefault(self._key, {"color": self._color, "entries": {}})["entries"]

    def _kind(self):
        entry = _RAMP_ATTRS.get(self._key)
        if entry is None:
            return self._color
        if "color" in entry:
            return bool(entry["color"])
        entries = entry.get("entries") or {}
        if entries:
            first = entries[min(entries)]
            return len(first[1]) >= 3
        return self._color

    def isCurveRamp(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return not self._kind()

    def isColorRamp(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._kind()

    def getNumEntries(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return len(self._store())

    def numEntries(self):
        return len(self._store())

    def hasIndex(self, index, status=None):
        _a5_status(status, MStatus.kSuccess)
        return int(index) in self._store()

    def _entry_list(self):
        store = self._store()
        return [store[k] for k in sorted(store, key=lambda i: (store[i][0], i))]

    def getEntries(self, *args):
        store = self._store()
        ids = sorted(store)
        color = self._kind()
        values = (
            MColorArray([MColor(*store[i][1]) if len(store[i][1]) >= 3 else MColor(store[i][1][0], store[i][1][0], store[i][1][0]) for i in ids])
            if color
            else MFloatArray([store[i][1][0] for i in ids])
        )
        result = (
            MIntArray(ids),
            MFloatArray([store[i][0] for i in ids]),
            values,
            MIntArray([store[i][2] for i in ids]),
        )
        if args:
            outs = list(args)
            if len(outs) >= 4:
                for out, value in zip(outs[:4], result):
                    _a5_out_array(out, value)
                if len(outs) > 4:
                    _a5_status(outs[4], MStatus.kSuccess)
                return None
        return result

    def addEntries(self, positions, values, interps, status=None):
        store = self._store()
        color = self._kind()
        at = max(store) + 1 if store else 0
        for i, position in enumerate(positions):
            if color:
                c = MColor(values[i]) if i < len(values) else MColor(0.0, 0.0, 0.0, 1.0)
                store[at] = (float(position), [c.r, c.g, c.b], int(interps[i]) if i < len(interps) else self.kLinear)
            else:
                store[at] = (float(position), [float(values[i])], int(interps[i]) if i < len(interps) else self.kLinear)
            at += 1
        _a5_status(status, MStatus.kSuccess)
        return None

    def deleteEntries(self, indexes, status=None):
        store = self._store()
        for index in indexes:
            store.pop(int(index), None)
        _a5_status(status, MStatus.kSuccess)
        return None

    def setValueAtIndex(self, value, index, status=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _a5_fail("(kInvalidParameter): No entry has that index")
        store[i] = (store[i][0], [float(value)], store[i][2])
        _a5_status(status, MStatus.kSuccess)
        return None

    def setColorAtIndex(self, color, index, status=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _a5_fail("(kInvalidParameter): No entry has that index")
        c = MColor(color)
        store[i] = (store[i][0], [c.r, c.g, c.b], store[i][2])
        _a5_status(status, MStatus.kSuccess)
        return None

    def setPositionAtIndex(self, position, index, status=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _a5_fail("(kInvalidParameter): No entry has that index")
        store[i] = (float(position), store[i][1], store[i][2])
        _a5_status(status, MStatus.kSuccess)
        return None

    def setInterpolationAtIndex(self, interp, index, status=None):
        store = self._store()
        i = int(index)
        if i not in store:
            _a5_fail("(kInvalidParameter): No entry has that index")
        store[i] = (store[i][0], store[i][1], int(interp))
        _a5_status(status, MStatus.kSuccess)
        return None

    def setRamp(self, *args):
        store = self._store()
        color = self._kind()
        if len(args) >= 3:
            values, positions, interps = args[0], args[1], args[2]
            store.clear()
            for i, position in enumerate(positions):
                if isinstance(values[0], MColor):
                    c = MColor(values[i])
                    store[i] = (float(position), [c.r, c.g, c.b], int(interps[i]) if i < len(interps) else self.kLinear)
                else:
                    store[i] = (float(position), [float(values[i])], int(interps[i]) if i < len(interps) else self.kLinear)
            return None
        value = args[0]
        position = float(args[1]) if len(args) > 1 else 1.0
        interp = int(args[2]) if len(args) > 2 else self.kLinear
        store.clear()
        if isinstance(value, MColor):
            store[0] = (position, [value.r, value.g, value.b], interp)
        else:
            store[0] = (position, [float(value)], interp)
        return None

    def _at(self, position):
        points = self._entry_list()
        if not points:
            return [0.0]
        if position <= points[0][0]:
            return list(points[0][1])
        if position >= points[-1][0]:
            return list(points[-1][1])
        for (p0, v0, _), (p1, v1, _) in zip(points, points[1:]):
            if p0 <= position <= p1:
                if p1 == p0:
                    return list(v1)
                f = (position - p0) / (p1 - p0)
                return [a + (b - a) * f for a, b in zip(v0, v1)]
        return list(points[-1][1])

    def getValueAtPosition(self, position, value=None, status=None, *rest):
        got = self._at(float(position))
        if value is None:
            return got[0]
        _put(value, got[0])
        _a5_status(status, MStatus.kSuccess)
        return None

    def getColorAtPosition(self, position, color=None, status=None, *rest):
        got = self._at(float(position))
        made = MColor(got[0], got[1] if len(got) > 1 else got[0], got[2] if len(got) > 2 else got[0], 1.0)
        if color is None:
            return made
        try:
            color.r, color.g, color.b, color.a = made.r, made.g, made.b, 1.0
        except Exception:
            pass
        _a5_status(status, MStatus.kSuccess)
        return None

    def _samples(self, numberOfSamples):
        n = int(numberOfSamples)
        if n < 2:
            _a5_fail("(kInvalidParameter): The parameter must be at least two samples")
        points = self._entry_list()
        if not points:
            return []
        start, end = points[0][0], points[-1][0]
        step = (end - start) / float(n - 1)
        return [self._at(start + step * i) for i in range(n)]

    def sampleValueRamp(self, numberOfSamples, values=None, status=None):
        samples = [s[0] for s in self._samples(numberOfSamples)]
        made = MFloatArray(samples)
        if values is None:
            return made
        _a5_out_array(values, made)
        _a5_status(status, MStatus.kSuccess)
        return None

    def sampleColorRamp(self, numberOfSamples, colors=None, status=None):
        samples = self._samples(numberOfSamples)
        made = MColorArray([MColor(s[0], s[1] if len(s) > 1 else s[0], s[2] if len(s) > 2 else s[0], 1.0) for s in samples])
        if colors is None:
            return made
        _a5_out_array(colors, made)
        _a5_status(status, MStatus.kSuccess)
        return None

    def sort(self, ascending=True, status=None):
        store = self._store()
        ordered = sorted(store.values(), key=lambda e: e[0], reverse=not bool(ascending))
        store.clear()
        for i, entry in enumerate(ordered):
            store[i] = entry
        _a5_status(status, MStatus.kSuccess)
        return MStatus.kSuccess

    def pack(self, status=None):
        store = self._store()
        ordered = [store[k] for k in sorted(store)]
        store.clear()
        for i, entry in enumerate(ordered):
            store[i] = entry
        _a5_status(status, MStatus.kSuccess)
        return MStatus.kSuccess

    @staticmethod
    def _make(name, short, node, color, entries):
        key = (_a5_node_key(node), str(name))
        _RAMP_ATTRS[key] = {"color": bool(color), "entries": entries}
        return _a5_attr_object(str(name), str(short), {"ramp": "color" if color else "curve"})

    @staticmethod
    def createCurveRamp(attrLongName, attrShortName, status=None):
        _a5_status(status, MStatus.kSuccess)
        key = ("", str(attrLongName))
        _RAMP_ATTRS[key] = {"color": False, "entries": {}}
        return _a5_attr_object(str(attrLongName), str(attrShortName), {"ramp": "curve"})

    @staticmethod
    def createColorRamp(attrLongName, attrShortName, status=None):
        _a5_status(status, MStatus.kSuccess)
        key = ("", str(attrLongName))
        _RAMP_ATTRS[key] = {"color": True, "entries": {}}
        return _a5_attr_object(str(attrLongName), str(attrShortName), {"ramp": "color"})

    @staticmethod
    def createRamp(attrLongName, attrShortName, node, value, position=1.0, interp=None, status=None):
        color = isinstance(value, MColor)
        entries = {}
        if isinstance(value, (MFloatArray, MColorArray)):
            positions = position if isinstance(position, (list, tuple, MFloatArray)) else [position]
            interps = interp if isinstance(interp, (list, tuple, MIntArray)) else [interp if interp is not None else MRampAttribute.kLinear]
            for i, pos in enumerate(positions):
                if color and i < len(value):
                    c = MColor(value[i])
                    entries[i] = (float(pos), [c.r, c.g, c.b], int(interps[i]) if i < len(interps) else MRampAttribute.kLinear)
                elif i < len(value):
                    entries[i] = (float(pos), [float(value[i])], int(interps[i]) if i < len(interps) else MRampAttribute.kLinear)
        elif color:
            c = MColor(value)
            entries[0] = (float(position), [c.r, c.g, c.b], int(interp) if interp is not None else MRampAttribute.kLinear)
        else:
            entries[0] = (float(position), [float(value)], int(interp) if interp is not None else MRampAttribute.kLinear)
        _a5_status(status, MStatus.kSuccess)
        return MRampAttribute._make(attrLongName, attrShortName, node, color, entries)

    def __eq__(self, other):
        return isinstance(other, MRampAttribute) and self._key == other._key

    def __ne__(self, other):
        return not self == other


# ---------------------------------------------------------------------------------------------------------------------
# Streams


class MStreamUtils:
    """Reading and writing the reference's stream arguments: text by default, little-endian when binary."""

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def stdOutStream():
        import sys

        return sys.stdout

    @staticmethod
    def stdErrorStream():
        import sys

        return sys.stderr

    @staticmethod
    def _ok(failed):
        return MStatus(MStatus.kFailure if failed else MStatus.kSuccess)

    @staticmethod
    def writeChar(out, value, binary=False):
        try:
            code = int(value) & 0xFF if isinstance(value, int) else ord(str(value)[0]) & 0xFF
            out.write(bytes([code]) if binary else chr(code))
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def writeCharBuffer(out, value, binary=False):
        try:
            text = str(value)
            out.write(text.encode("latin-1", "replace") if binary else text)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def _write_number(out, value, binary, packer, text):
        try:
            if binary:
                out.write(packer(value))
            else:
                out.write(text)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def writeInt(out, value, binary=False):
        return MStreamUtils._write_number(out, int(value), binary, lambda v: _a5_struct.pack("<i", v), str(int(value)))

    @staticmethod
    def writeFloat(out, value, binary=False):
        return MStreamUtils._write_number(
            out, float(value), binary, lambda v: _a5_struct.pack("<f", v), _a5_number_text(float(value))
        )

    @staticmethod
    def writeDouble(out, value, binary=False):
        return MStreamUtils._write_number(out, float(value), binary, lambda v: _a5_struct.pack("<d", v), _a5_number_text(float(value)))

    @staticmethod
    def readChar(stream, value, binary=False):
        try:
            data = stream.read(1)
            if not data:
                return MStatus(MStatus.kFailure)
            if isinstance(data, bytes):
                _put(value, data[0])
            else:
                _put(value, ord(data[0]))
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def readCharBuffer(stream, value, length, binary=False):
        try:
            data = stream.read(int(length))
            if not data:
                return MStatus(MStatus.kFailure)
            if value is None:
                return data.decode("latin-1") if isinstance(data, bytes) else data
            if isinstance(value, bytearray):
                value[: len(data)] = data
            elif isinstance(value, list):
                values = list(data) if isinstance(data, bytes) else [ord(c) for c in data]
                value[: len(values)] = values
            else:
                _put(value, *list(data))
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def readInt(stream, value, binary=False):
        try:
            data = stream.read(4 if binary else 12)
            if not data:
                return MStatus(MStatus.kFailure)
            number = _a5_struct.unpack("<i", data[:4])[0] if binary else int(data.split()[0])
            _put(value, number)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def readFloat(stream, value, binary=False):
        try:
            if binary:
                data = stream.read(4)
                if len(data) < 4:
                    return MStatus(MStatus.kFailure)
                number = _a5_struct.unpack("<f", data)[0]
            else:
                number = float(stream.read(64).split()[0])
            _put(value, number)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @staticmethod
    def readDouble(stream, value, binary=False):
        try:
            if binary:
                data = stream.read(8)
                if len(data) < 8:
                    return MStatus(MStatus.kFailure)
                number = _a5_struct.unpack("<d", data)[0]
            else:
                number = float(stream.read(64).split()[0])
            _put(value, number)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)


def _a5_number_text(value):
    if value == int(value) and abs(value) < 1e16:
        return str(int(value)) + ".0"
    return repr(value)


# ---------------------------------------------------------------------------------------------------------------------
# PNG: the image class reads and writes the format with the standard library only


def _a5_png_encode(width, height, rgba):
    import zlib

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(rgba[y * stride:(y + 1) * stride])
    header = b"\x89PNG\r\n\x1a\n"
    ihdr = _a5_struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return header + _a5_png_chunk(b"IHDR", ihdr) + _a5_png_chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + _a5_png_chunk(b"IEND", b"")


def _a5_png_chunk(tag, body):
    import zlib

    return _a5_struct.pack(">I", len(body)) + tag + body + _a5_struct.pack(">I", zlib.crc32(tag + body) & 0xFFFFFFFF)


def _a5_png_decode(data):
    """A PNG's size and RGBA bytes; raises ValueError for a file this reader cannot take."""
    import zlib

    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    at = 8
    width = height = depth = color = 0
    palette = b""
    compressed = bytearray()
    while at + 8 <= len(data):
        size = _a5_struct.unpack(">I", data[at:at + 4])[0]
        tag = data[at + 4:at + 8]
        body = data[at + 8:at + 8 + size]
        at += 12 + size
        if tag == b"IHDR":
            width, height, depth, color, _, _, interlace = _a5_struct.unpack(">IIBBBBB", body)
            if interlace:
                raise ValueError("interlaced PNG")
        elif tag == b"PLTE":
            palette = body
        elif tag == b"IDAT":
            compressed.extend(body)
        elif tag == b"IEND":
            break
    if width == 0 or height == 0:
        raise ValueError("no PNG header")
    if depth not in (8, 16):
        raise ValueError("PNG bit depth")
    channels = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}.get(color)
    if channels is None:
        raise ValueError("PNG colour type")
    step = channels * (2 if depth == 16 else 1)
    raw = zlib.decompress(bytes(compressed))
    stride = width * step
    rows = []
    prior = bytearray(stride)
    pos = 0
    for _ in range(height):
        kind = raw[pos]
        pos += 1
        line = bytearray(raw[pos:pos + stride])
        pos += stride
        for i in range(stride):
            left = line[i - step] if i >= step else 0
            up = prior[i]
            upleft = prior[i - step] if i >= step else 0
            if kind == 1:
                line[i] = (line[i] + left) & 0xFF
            elif kind == 2:
                line[i] = (line[i] + up) & 0xFF
            elif kind == 3:
                line[i] = (line[i] + ((left + up) >> 1)) & 0xFF
            elif kind == 4:
                p = left + up - upleft
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - upleft)
                nearest = left if pa <= pb and pa <= pc else (up if pb <= pc else upleft)
                line[i] = (line[i] + nearest) & 0xFF
            elif kind != 0:
                raise ValueError("PNG filter")
        rows.append(bytes(line))
        prior = line
    out = bytearray(width * height * 4)
    for y, line in enumerate(rows):
        for x in range(width):
            base = x * step
            if color == 0:
                v = line[base]
                r = g = b = v
                a = 255
            elif color == 4:
                r = g = b = line[base]
                a = line[base + (2 if depth == 16 else 1)]
            elif color == 2:
                r, g, b = line[base], line[base + (2 if depth == 16 else 1)], line[base + (4 if depth == 16 else 2)]
                a = 255
            elif color == 6:
                r, g, b, a = line[base], line[base + (2 if depth == 16 else 1)], line[base + (4 if depth == 16 else 2)], line[base + (6 if depth == 16 else 3)]
            else:
                index = line[base]
                r, g, b = palette[index * 3:index * 3 + 3] if palette else (0, 0, 0)
                a = 255
            at4 = (y * width + x) * 4
            out[at4:at4 + 4] = bytes((r, g, b, a))
    return width, height, out


class _A5Pixels(list):
    """A pixel buffer that indexes like a list and hands out its bytes."""

    def _bytes(self):
        return bytes(int(v) & 0xFF for v in self)

    def _floats(self):
        return [float(v) for v in self]


class MImage:
    """A byte or float RGBA image, its optional depth map, and the file forms it reads and writes."""

    kUnknown = 0
    kByte = 1
    kFloat = 2
    kNoFormat = 0
    kHeightFieldBumpFormat = 1
    kNormalMapBumpFormat = 2
    kUnknownFormat = 3

    def __init__(self, source=None):
        self._width = 0
        self._height = 0
        self._channels = 4
        self._type = self.kByte
        self._rgba = False
        self._byte = None
        self._float = None
        self._depth = None
        self._depth_width = 0
        self._depth_height = 0
        if isinstance(source, MImage):
            self._width, self._height, self._channels, self._type = source._width, source._height, source._channels, source._type
            self._rgba = source._rgba
            self._byte = _A5Pixels(source._byte) if source._byte is not None else None
            self._float = _A5Pixels(source._float) if source._float is not None else None
            self._depth = list(source._depth) if source._depth is not None else None
            self._depth_width, self._depth_height = source._depth_width, source._depth_height

    @classmethod
    def className(cls):
        return cls.__name__

    def _store_byte(self, data, width, height, channels):
        self._width, self._height, self._channels = int(width), int(height), int(channels)
        count = max(self._width * self._height * self._channels, 0)
        self._byte = _A5Pixels(int(v) & 0xFF for v in list(data)[:count])
        while len(self._byte) < count:
            self._byte.append(0)
        self._float = None

    def _store_float(self, data, width, height, channels):
        self._width, self._height, self._channels = int(width), int(height), int(channels)
        count = max(self._width * self._height * self._channels, 0)
        self._float = _A5Pixels(float(v) for v in list(data)[:count])
        while len(self._float) < count:
            self._float.append(0.0)
        self._byte = None

    def create(self, width, height, channels=4, type=kByte):
        if int(width) < 0 or int(height) < 0:
            _a5_fail("(kInvalidParameter): The image size is negative")
        self._rgba = False
        if int(type) == self.kFloat:
            self._store_float([0.0] * (int(width) * int(height) * int(channels)), width, height, channels)
            self._type = self.kFloat
        else:
            self._store_byte(bytes(int(width) * int(height) * int(channels)), width, height, channels)
            self._type = self.kByte
        return None

    def _rgba_bytes(self):
        if self._byte is not None:
            raw = list(self._byte)
            if self._channels == 3:
                out = bytearray(self._width * self._height * 4)
                for p in range(self._width * self._height):
                    out[p * 4:p * 4 + 3] = raw[p * 3:p * 3 + 3]
                    out[p * 4 + 3] = 255
                return bytes(out)
            return bytes(raw)
        out = bytearray(self._width * self._height * 4)
        step = max(1, self._channels)
        for p in range(self._width * self._height):
            for c in range(min(4, step)):
                if p * step + c < len(self._float):
                    out[p * 4 + c] = int(max(0.0, min(1.0, self._float[p * step + c])) * 255.0 + 0.5)
            if step < 4:
                out[p * 4 + 3] = 255
        return bytes(out)

    def _read_format(self, pathname):
        name = str(pathname)
        with open(name, "rb") as handle:
            data = handle.read()
        try:
            return _a5_png_decode(data)
        except ValueError:
            raise RuntimeError("(kFailure): The image could not be read: %s" % name)

    def readFromFile(self, pathname, type=kByte):
        width, height, rgba = self._read_format(pathname)
        if int(type) == self.kFloat:
            self._store_float([v / 255.0 for v in rgba], width, height, 4)
            self._type = self.kFloat
        else:
            self._store_byte(rgba, width, height, 4)
            self._type = self.kByte
        self._rgba = True
        return None

    def readFromTextureNode(self, fileTextureObject, type=kByte):
        try:
            plug = MFnDependencyNode(fileTextureObject).findPlug("fileTextureName", False)
            name = plug.asString()
        except Exception:
            _a5_fail("(kInvalidParameter): The object is not a file texture")
        if not name:
            _a5_fail("(kFailure): The file texture has no image")
        return self.readFromFile(name, type)

    def getSize(self, width=None, height=None):
        if width is None and height is None:
            return (self._width, self._height)
        _put(width, self._width)
        _put(height, self._height)
        return None

    def pixelType(self):
        return self._type

    def depth(self):
        return self._channels

    def isRGBA(self):
        return self._rgba

    def setRGBA(self, rgbaFormat):
        self._rgba = bool(rgbaFormat)
        return None

    def pixels(self):
        return self._byte

    def floatPixels(self):
        return self._float

    def setPixels(self, pixels, width, height):
        if pixels is None:
            _a5_fail("(kInvalidParameter): No pixels were given")
        if hasattr(pixels, "_bytes"):
            data = pixels._bytes()
        elif isinstance(pixels, (bytes, bytearray, memoryview)):
            data = bytes(pixels)
        else:
            data = bytes(int(v) & 0xFF for v in pixels)
        self._store_byte(data, width, height, 4)
        self._type = self.kByte
        return None

    def setFloatPixels(self, pixels, width, height, channels=4):
        if pixels is None:
            _a5_fail("(kInvalidParameter): No pixels were given")
        data = pixels._floats() if hasattr(pixels, "_floats") else list(pixels)
        self._store_float(data, width, height, channels)
        self._type = self.kFloat
        return None

    def convertPixelFormat(self, type, scale=1.0, offset=0.0):
        if int(type) == self.kFloat:
            if self._float is not None:
                return None
            raw = self._rgba_bytes()
            self._store_float([b / 255.0 * float(scale) + float(offset) for b in raw], self._width, self._height, 4)
            self._type = self.kFloat
            return None
        if self._byte is not None:
            return None
        out = bytearray(self._width * self._height * 4)
        step = max(1, self._channels)
        for p in range(self._width * self._height):
            for c in range(min(4, step)):
                if p * step + c < len(self._float):
                    v = (self._float[p * step + c] - float(offset)) / (float(scale) or 1.0)
                    out[p * 4 + c] = int(max(0.0, min(1.0, v)) * 255.0 + 0.5)
            if step < 4:
                out[p * 4 + 3] = 255
        self._store_byte(out, self._width, self._height, 4)
        self._type = self.kByte
        return None

    def writeToFile(self, pathname, outputFormat="iff"):
        name = str(pathname)
        fmt = _a5_image_format(name, outputFormat)
        if not fmt:
            _a5_fail("(kFailure): The image format is not available")
        data = _a5_png_encode(self._width, self._height, self._rgba_bytes())
        with open(name, "wb") as handle:
            handle.write(data)
        return None

    def writeToFileWithDepth(self, pathname, outputFormat="iff", writeDepth=False):
        self.writeToFile(pathname, outputFormat)
        if writeDepth and self._depth is not None:
            name = str(pathname)
            base, dot, _ = name.rpartition(".")
            depth_name = (base if dot else name) + "_depth.png"
            values = bytearray(int(max(0.0, min(1.0, v)) * 255.0 + 0.5) for v in self._depth)
            rows = bytearray()
            stride = max(self._depth_width, 1)
            for y in range(self._depth_height):
                rows.append(0)
                rows.extend(values[y * stride:(y + 1) * stride])
            import zlib

            ihdr = _a5_struct.pack(">IIBBBBB", self._depth_width, self._depth_height, 8, 0, 0, 0, 0)
            png = b"\x89PNG\r\n\x1a\n" + _a5_png_chunk(b"IHDR", ihdr) + _a5_png_chunk(b"IDAT", zlib.compress(bytes(rows), 9))
            png += _a5_png_chunk(b"IEND", b"")
            with open(depth_name, "wb") as handle:
                handle.write(png)
        return None

    def setDepthMap(self, depth, width, height):
        values = depth._floats() if hasattr(depth, "_floats") else list(depth)
        self._depth = [float(v) for v in values[: int(width) * int(height)]]
        self._depth_width, self._depth_height = int(width), int(height)
        return None

    def haveDepth(self):
        return self._depth is not None

    def getDepthMapSize(self, width=None, height=None):
        if width is None and height is None:
            return (self._depth_width, self._depth_height)
        _put(width, self._depth_width)
        _put(height, self._depth_height)
        return None

    def getDepthMapRange(self, minValue=None, maxValue=None):
        lo, hi = (0.0, 1.0) if not self._depth else (min(self._depth), max(self._depth))
        if minValue is None and maxValue is None:
            return (lo, hi)
        _put(minValue, lo)
        _put(maxValue, hi)
        return None

    def depthMap(self):
        if self._depth is None:
            _a5_fail("(kFailure): The image has no depth map")
        return MFloatArray(self._depth)

    def readDepthMap(self, pathname):
        width, height, rgba = self._read_format(pathname)
        self._depth_width, self._depth_height = width, height
        self._depth = []
        for p in range(width * height):
            r, g, b = rgba[p * 4], rgba[p * 4 + 1], rgba[p * 4 + 2]
            self._depth.append((0.299 * r + 0.587 * g + 0.114 * b) / 255.0)
        return None

    def resize(self, width, height, preserveAspectRatio=True):
        if int(width) == self._width and int(height) == self._height:
            return None
        if int(width) <= 0 or int(height) <= 0:
            _a5_fail("(kInvalidParameter): The image size is not positive")
        raw = self._rgba_bytes()
        if preserveAspectRatio and self._width and self._height:
            aspect = self._width / float(self._height)
            w, h = int(width), int(height)
            if w / float(h) > aspect:
                w = max(1, int(round(h * aspect)))
            else:
                h = max(1, int(round(w / aspect)))
        else:
            w, h = int(width), int(height)
        out = bytearray(w * h * 4)
        for y in range(h):
            sy = min(self._height - 1, y * self._height // h)
            for x in range(w):
                sx = min(self._width - 1, x * self._width // w)
                out[(y * w + x) * 4:(y * w + x) * 4 + 4] = raw[(sy * self._width + sx) * 4:(sy * self._width + sx) * 4 + 4]
        self._store_byte(out, w, h, 4)
        self._type = self.kByte
        return None

    def verticalFlip(self):
        if self._width == 0 or self._height == 0:
            return None
        raw = self._rgba_bytes()
        row = self._width * 4
        out = bytearray(len(raw))
        for y in range(self._height):
            out[y * row:(y + 1) * row] = raw[(self._height - 1 - y) * row:(self._height - y) * row]
        self._store_byte(out, self._width, self._height, 4)
        self._type = self.kByte
        return None

    def release(self):
        self._width = self._height = 0
        self._channels = 4
        self._type = self.kByte
        self._rgba = False
        self._byte = self._float = None
        self._depth = None
        self._depth_width = self._depth_height = 0
        return None

    @staticmethod
    def filterExists(sourceFormat, targetFormat):
        return int(sourceFormat) == MImage.kHeightFieldBumpFormat and int(targetFormat) == MImage.kNormalMapBumpFormat

    def filter(self, sourceFormat, targetFormat, scale=1.0, offset=0.0):
        if not MImage.filterExists(sourceFormat, targetFormat):
            _a5_fail("(kFailure): The image filter is not available")
        raw = self._rgba_bytes()
        width, height = self._width, self._height
        out = bytearray(width * height * 4)

        def height_at(x, y):
            return raw[(max(0, min(height - 1, y)) * width + max(0, min(width - 1, x))) * 4] / 255.0

        for y in range(height):
            for x in range(width):
                dx = (height_at(x + 1, y) - height_at(x - 1, y)) * float(scale)
                dy = (height_at(x, y + 1) - height_at(x, y - 1)) * float(scale)
                nx, ny, nz = -dx, -dy, 1.0
                length = (nx * nx + ny * ny + nz * nz) ** 0.5 or 1.0
                k = (y * width + x) * 4
                out[k] = int(max(0.0, min(1.0, nx / length * 0.5 + 0.5 + float(offset))) * 255.0 + 0.5)
                out[k + 1] = int(max(0.0, min(1.0, ny / length * 0.5 + 0.5 + float(offset))) * 255.0 + 0.5)
                out[k + 2] = int(max(0.0, min(1.0, nz / length * 0.5 + 0.5 + float(offset))) * 255.0 + 0.5)
                out[k + 3] = 255
        self._store_byte(out, width, height, 4)
        self._type = self.kByte
        return None


def _a5_image_format(pathname, output_format):
    ext = str(pathname).rsplit(".", 1)[-1].lower() if "." in str(pathname) else ""
    asked = str(output_format).lower() if output_format is not None else ""
    if asked in ("", "iff"):
        asked = ext
    return {"png": "PNG", "jpg": "JPG", "jpeg": "JPG", "bmp": "BMP", "tga": "TGA", "tif": "TIFF", "tiff": "TIFF"}.get(asked, "")


# ---------------------------------------------------------------------------------------------------------------------
# IFF files


class MIffFile:
    """A reader for the reference's IFF files: the FORM group, its chunks and the numbers in them."""

    def __init__(self, fileName=None):
        self._data = b""
        self._active = False
        self._chunks = {}
        self._group = None
        self._read_tag = None
        self._read_at = 0
        self._read_end = 0
        if fileName is not None:
            self.open(fileName)

    @classmethod
    def className(cls):
        return cls.__name__

    def open(self, fileName):
        try:
            with open(str(fileName), "rb") as handle:
                self._data = handle.read()
        except Exception:
            self._active = False
            _a5_fail("(kFailure): The IFF file could not be opened: %s" % str(fileName))
        self._active = True
        self._chunks = {}
        return None

    def close(self):
        self._data = b""
        self._active = False
        self._chunks = {}
        self._group = None
        return None

    def isActive(self):
        return self._active

    def _tag_text(self, value):
        if isinstance(value, MIffTag):
            return str(value)
        if isinstance(value, int):
            return "".join(chr((value >> shift) & 0xFF) for shift in (24, 16, 8, 0))
        return str(value)

    def _parse_group(self, at):
        if at + 12 > len(self._data) or self._data[at:at + 4] != b"FORM":
            _a5_fail("(kFailure): The file has no FORM group")
        size = _a5_struct.unpack(">I", self._data[at + 4:at + 8])[0]
        kind = self._data[at + 8:at + 12].decode("latin-1")
        end = min(len(self._data), at + 8 + size)
        chunks = {}
        pos = at + 12
        while pos + 8 <= end:
            tag = self._data[pos:pos + 4].decode("latin-1")
            length = _a5_struct.unpack(">I", self._data[pos + 4:pos + 8])[0]
            body = self._data[pos + 8:pos + 8 + length]
            chunks.setdefault(tag, (pos + 8, length))
            pos += 8 + length + (length % 2)
        return kind, chunks

    def beginReadGroup(self, tag=None, kind=None):
        try:
            kind_text, chunks = self._parse_group(0)
        except RuntimeError:
            _a5_fail("(kFailure): The file has no FORM group")
        self._chunks = chunks
        self._group = ("FORM", kind_text)
        if tag is None and kind is None:
            return ("FORM", kind_text)
        _a5_out_str(tag, "FORM")
        _a5_out_str(kind, kind_text)
        return None

    def endReadGroup(self):
        self._chunks = {}
        return None

    def _chunk(self, chunkTag):
        key = self._tag_text(chunkTag)
        if key not in self._chunks:
            _a5_fail("(kFailure): The IFF file has no Chunk tagged %s" % key)
        return self._chunks[key]

    def getChunk(self, chunkTag, byteCount=None):
        at, length = self._chunk(chunkTag)
        body = self._data[at:at + length]
        if byteCount is None:
            return body
        _put(byteCount, length)
        return body

    def beginGet(self, chunkTag, byteCount):
        at, length = self._chunk(chunkTag)
        self._read_at = at
        self._read_end = at + length
        self._read_tag = chunkTag
        _put(byteCount, length)
        return None

    def _read(self, count):
        count = int(count)
        if self._read_at + count > self._read_end:
            count = max(0, self._read_end - self._read_at)
        chunk = self._data[self._read_at:self._read_at + count]
        self._read_at += count
        return chunk

    def endGet(self):
        self._read_tag = None
        self._read_at = 0
        self._read_end = 0
        return None

    def get(self, buf, byteCount, *rest):
        data = self._read(byteCount)
        if isinstance(buf, bytearray):
            buf[: len(data)] = data
        elif isinstance(buf, list):
            buf[: len(data)] = list(data)
        elif buf is not None:
            for i, value in enumerate(data):
                _put(buf, *data)
                break
        return len(data)

    def iffGetShort(self, result):
        data = self._read(2)
        if len(data) < 2:
            _a5_fail("(kFailure): The IFF chunk has no short")
        _put(result, _a5_struct.unpack(">h", data)[0])
        return None

    def iffGetInt(self, result):
        data = self._read(4)
        if len(data) < 4:
            _a5_fail("(kFailure): The IFF chunk has no int")
        _put(result, _a5_struct.unpack(">i", data)[0])
        return None

    def iffGetFloat(self, result):
        data = self._read(4)
        if len(data) < 4:
            _a5_fail("(kFailure): The IFF chunk has no float")
        _put(result, _a5_struct.unpack(">f", data)[0])
        return None


# ---------------------------------------------------------------------------------------------------------------------
# OpenCL handles: the host builds without an OpenCL device, so the handles are empty and the calls refuse or report failure


class MAutoCLEvent:
    """A reference-counted OpenCL event handle; empty in this host."""

    def __init__(self, value=None, *rest):
        self._value = None
        if isinstance(value, MAutoCLEvent):
            self._value = value._value
        elif value is not None:
            self._value = int(value)

    @classmethod
    def className(cls):
        return cls.__name__

    def attach(self, value):
        self._value = int(value)
        return None

    def detach(self):
        value = self._value
        self._value = None
        return 0 if value is None else int(value)

    def reset(self):
        self._value = None
        return None

    def get(self):
        return 0 if self._value is None else int(self._value)

    def isNull(self):
        return self._value is None

    def getReadOnlyRef(self):
        return self._value

    def getReferenceForAssignment(self):
        return self._value

    def swap(self, other):
        self._value, other._value = other._value, self._value
        return None

    def _number(self):
        return -1 if self._value is None else int(self._value)

    def __bool__(self):
        return self._value is not None

    def __eq__(self, other):
        if isinstance(other, MAutoCLEvent):
            return self._value == other._value
        if other is None:
            return self._value is None
        return self._value is not None and int(self._value) == int(other)

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    def __lt__(self, other):
        return self._number() < (other._number() if isinstance(other, MAutoCLEvent) else int(other))

    def __hash__(self):
        return 0 if self._value is None else hash(self._value)


class MAutoCLKernel:
    """A reference-counted OpenCL kernel handle; empty in this host."""

    class NoRef:
        pass

    def __init__(self, value=None, *rest):
        self._value = None
        if isinstance(value, MAutoCLKernel):
            self._value = value._value
        elif value is not None:
            self._value = int(value)

    @classmethod
    def className(cls):
        return cls.__name__

    def attach(self, value):
        self._value = int(value)
        return None

    def detach(self):
        value = self._value
        self._value = None
        return value

    def reset(self):
        self._value = None
        return None

    def get(self):
        return self._value

    def isNull(self):
        return self._value is None

    def getReadOnlyRef(self):
        return self._value

    def getReferenceForAssignment(self):
        return self._value

    def swap(self, other):
        self._value, other._value = other._value, self._value
        return None

    def _number(self):
        return -1 if self._value is None else int(self._value)

    def __bool__(self):
        return self._value is not None

    def __eq__(self, other):
        if isinstance(other, MAutoCLKernel):
            return self._value == other._value
        if other is None:
            return self._value is None
        return self._value is not None and int(self._value) == int(other)

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    def __lt__(self, other):
        return self._number() < (other._number() if isinstance(other, MAutoCLKernel) else int(other))

    def __hash__(self):
        return 0 if self._value is None else hash(self._value)


class MAutoCLMem:
    """A reference-counted OpenCL memory handle; empty in this host."""

    def __init__(self, value=None, *rest):
        self._value = None
        if isinstance(value, MAutoCLMem):
            self._value = value._value
        elif value is not None and isinstance(value, int):
            self._value = int(value)

    @classmethod
    def className(cls):
        return cls.__name__

    def attach(self, value):
        self._value = int(value)
        return None

    def detach(self):
        value = self._value
        self._value = None
        return value

    def reset(self):
        self._value = None
        return None

    def get(self):
        return self._value

    def isNull(self):
        return self._value is None

    def getReadOnlyRef(self):
        return self._value

    def getReferenceForAssignment(self):
        return self._value

    def swap(self, other):
        self._value, other._value = other._value, self._value
        return None

    def _number(self):
        return -1 if self._value is None else int(self._value)

    def __bool__(self):
        return self._value is not None

    def __eq__(self, other):
        if isinstance(other, MAutoCLMem):
            return self._value == other._value
        if other is None:
            return self._value is None
        return self._value is not None and int(self._value) == int(other)

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    def __lt__(self, other):
        return self._number() < (other._number() if isinstance(other, MAutoCLMem) else int(other))

    def __hash__(self):
        return 0 if self._value is None else hash(self._value)


class MOpenCLBuffer:
    """An OpenCL buffer: empty in a build without an OpenCL device, as here."""

    def __init__(self, gpuContext=None, flags=0, size=None, hostPtr=None, err=None):
        self._buffer = MAutoCLMem()
        if err is not None:
            _put(err, -1)

    def buffer(self):
        return self._buffer

    def bufferReadyEvent(self):
        return None

    def ensureBufferSize(self, size):
        return -1

    def uploadDataToGPU(self, gpuQueue, blockingWrite, offset, size, hostPtr, numEvents, events):
        return -1

    def reset(self):
        self._buffer = MAutoCLMem()
        return None


class MOpenCLInfo:
    """The OpenCL entry points; the host has no device, so the handles are absent and the kernels cannot be built."""

    @classmethod
    def className(cls):
        return cls.__name__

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
    def getOpenCLKernel(kernelPath, kernelName, *rest):
        return None

    @staticmethod
    def getOpenCLKernelFromString(source, programName, kernelName, *rest):
        return None

    @staticmethod
    def releaseOpenCLKernel(kernel):
        return False

    @staticmethod
    def supportsDoublePrecision():
        return False

    @staticmethod
    def appendMessage(messages, format, *args):
        try:
            text = str(format) % args if args else str(format)
        except Exception:
            text = str(format)
        messages.append(MString(text))
        return None

    @staticmethod
    def checkCLErrorStatus(status):
        if int(status) != 0:
            _a5_fail("(kFailure): OpenCL error %d" % int(status))
        return None


# ---------------------------------------------------------------------------------------------------------------------
# MScriptUtil: the 1.0 pointers


class MScriptUtil:
    """The reference's numbers passed by pointer: a value store that hands out typed views of it."""

    def __init__(self, *args):
        self._v = [0] * 16
        if len(args) == 1 and isinstance(args[0], (list, tuple)):
            self.createFromList(args[0], len(args[0]))
        elif args:
            self._v = list(args) + [0] * 16

    def _ptr(self, cast):
        return _Ptr(self._v, cast)

    def createFromInt(self, *values):
        self._v = [int(x) for x in values] + [0] * 16
        return None

    def createFromDouble(self, *values):
        self._v = [float(x) for x in values] + [0.0] * 16
        return None

    def createFromList(self, values, count):
        self._v = list(values)[: int(count)] + [0] * 16
        return None

    def asIntPtr(self):
        return self._ptr(int)

    asUintPtr = asShortPtr = asUshortPtr = asCharPtr = asUcharPtr = asIntPtr

    def asBoolPtr(self):
        return self._ptr(_bool)

    def asFloatPtr(self):
        return self._ptr(float)

    asDoublePtr = asFloatPtr
    asInt2Ptr = asInt3Ptr = asInt4Ptr = asIntPtr
    asUint2Ptr = asUint3Ptr = asUint4Ptr = asUintPtr
    asShort2Ptr = asShort3Ptr = asShort4Ptr = asShortPtr
    asFloat2Ptr = asFloat3Ptr = asFloat4Ptr = asFloatPtr
    asDouble2Ptr = asDouble3Ptr = asDouble4Ptr = asDoublePtr

    def asInt(self):
        return int(self._v[0])

    asUint = asShort = asUshort = asChar = asUchar = asInt

    def asBool(self):
        return bool(self._v[0])

    def asFloat(self):
        return float(self._v[0])

    asDouble = asFloat

    @staticmethod
    def getInt(pointer):
        return int(_get(pointer))

    getUint = getShort = getUshort = getChar = getUchar = getInt

    @staticmethod
    def getFloat(pointer):
        return float(_get(pointer))

    getDouble = getFloat

    @staticmethod
    def getBool(pointer):
        return bool(_get(pointer))

    @staticmethod
    def setInt(pointer, value):
        _put(pointer, int(value))
        return None

    setUint = setShort = setUshort = setChar = setUchar = setBool = setFloat = setDouble = setInt

    @staticmethod
    def _index(pointer, index):
        return int(index)

    @staticmethod
    def _item(pointer, index):
        i = int(index)
        if isinstance(pointer, _Ptr):
            return pointer.v[i] if i < len(pointer.v) else 0
        return pointer[i]

    @staticmethod
    def getIntArrayItem(pointer, index):
        return int(MScriptUtil._item(pointer, index))

    getUintArrayItem = getShortArrayItem = getUshortArrayItem = getCharArrayItem = getUcharArrayItem = getIntArrayItem

    @staticmethod
    def getFloatArrayItem(pointer, index):
        return float(MScriptUtil._item(pointer, index))

    getDoubleArrayItem = getFloatArrayItem

    @staticmethod
    def getBoolArrayItem(pointer, index):
        return bool(MScriptUtil._item(pointer, index))

    @staticmethod
    def _set_item(pointer, index, value):
        if isinstance(pointer, _Ptr):
            i = int(index)
            while len(pointer.v) <= i:
                pointer.v.append(0)
            pointer.v[i] = pointer.cast(value)

    @staticmethod
    def setIntArray(pointer, index, value):
        MScriptUtil._set_item(pointer, index, int(value))
        return None

    setUintArray = setShortArray = setUshortArray = setCharArray = setUcharArray = setIntArray
    setBoolArray = setIntArray
    setFloatArray = setDoubleArray = setIntArray

    @staticmethod
    def _get_rc(pointer, row, column, width):
        return _get(pointer, int(row) * int(width) + int(column))

    @staticmethod
    def _set_rc(pointer, row, column, width, value):
        MScriptUtil._set_item(pointer, int(row) * int(width) + int(column), value)
        return None

    @staticmethod
    def getInt2ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 2))

    @staticmethod
    def getInt3ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 3))

    @staticmethod
    def getInt4ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 4))

    @staticmethod
    def getShort2ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 2))

    @staticmethod
    def getShort3ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 3))

    @staticmethod
    def getShort4ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 4))

    @staticmethod
    def getUint2ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 2))

    @staticmethod
    def getUint3ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 3))

    @staticmethod
    def getUint4ArrayItem(pointer, row, column):
        return int(MScriptUtil._get_rc(pointer, row, column, 4))

    @staticmethod
    def getFloat2ArrayItem(pointer, row, column):
        return float(MScriptUtil._get_rc(pointer, row, column, 2))

    @staticmethod
    def getFloat3ArrayItem(pointer, row, column):
        return float(MScriptUtil._get_rc(pointer, row, column, 3))

    @staticmethod
    def getFloat4ArrayItem(pointer, row, column):
        return float(MScriptUtil._get_rc(pointer, row, column, 4))

    getDouble2ArrayItem = getFloat2ArrayItem
    getDouble3ArrayItem = getFloat3ArrayItem
    getDouble4ArrayItem = getFloat4ArrayItem

    @staticmethod
    def setInt2ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 2, int(value))

    @staticmethod
    def setInt3ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 3, int(value))

    @staticmethod
    def setInt4ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 4, int(value))

    @staticmethod
    def setShort2ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 2, int(value))

    @staticmethod
    def setShort3ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 3, int(value))

    @staticmethod
    def setShort4ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 4, int(value))

    @staticmethod
    def setUint2ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 2, int(value))

    @staticmethod
    def setUint3ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 3, int(value))

    @staticmethod
    def setUint4ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 4, int(value))

    @staticmethod
    def setFloat2ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 2, float(value))

    @staticmethod
    def setFloat3ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 3, float(value))

    @staticmethod
    def setFloat4ArrayItem(pointer, row, column, value):
        return MScriptUtil._set_rc(pointer, row, column, 4, float(value))

    setDouble2ArrayItem = setFloat2ArrayItem
    setDouble3ArrayItem = setFloat3ArrayItem
    setDouble4ArrayItem = setFloat4ArrayItem

    @staticmethod
    def createMatrixFromList(values, matrix):
        numbers = [float(x) for x in list(values)[:16]]
        while len(numbers) < 16:
            numbers.append(0.0)
        for i, value in enumerate(numbers):
            matrix.setElement(i // 4, i % 4, value)
        return None

    @staticmethod
    def createFloatMatrixFromList(values, matrix):
        numbers = [float(x) for x in list(values)[:16]]
        while len(numbers) < 16:
            numbers.append(0.0)
        for i, value in enumerate(numbers):
            matrix.setElement(i // 4, i % 4, value)
        return None

    @staticmethod
    def createIntArrayFromList(values, array):
        _a5_out_array(array, [int(x) for x in values])
        return None

    @staticmethod
    def createFloatArrayFromList(values, array):
        _a5_out_array(array, [float(x) for x in values])
        return None

    @staticmethod
    def createDoubleArrayFromList(values, array):
        _a5_out_array(array, [float(x) for x in values])
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Rotations


def _a5_clamp(value, low=-1.0, high=1.0):
    return low if value < low else (high if value > high else value)


def _a5_axis_matrix(axis, angle):
    """One right-handed rotation about x, y or z, in the reference's row-vector form."""
    c, s = _a5_math.cos(angle), _a5_math.sin(angle)
    if axis == 0:
        return [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]
    if axis == 1:
        return [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
    return [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]


def _a5_mat3_mul(a, b):
    return [[sum(a[r][k] * b[k][c] for k in range(3)) for c in range(3)] for r in range(3)]


def _a5_euler_mat3(order, angles):
    """The matrix of x, y and z in `order`: the axes multiply in that order, each angle on its own axis."""
    axes = _A5_EULER_AXES[int(order) % 6]
    out = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    for axis in axes:
        out = _a5_mat3_mul(out, _a5_axis_matrix(axis, float(angles[axis])))
    return out


_A5_EULER_AXES = ((0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0))
_A5_EULER_CYCLIC = {(0, 1, 2), (1, 2, 0), (2, 0, 1)}


def _a5_decompose(mat3, order):
    """The x, y, z of `mat3` in the given rotation order; the middle angle stays within +-pi/2."""
    i, j, k = _A5_EULER_AXES[int(order) % 6]
    if (i, j, k) in _A5_EULER_CYCLIC:
        middle = _a5_math.asin(_a5_clamp(-mat3[i][k]))
        first = _a5_math.atan2(mat3[j][k], mat3[k][k])
        third = _a5_math.atan2(mat3[i][j], mat3[i][i])
    else:
        middle = _a5_math.asin(_a5_clamp(mat3[i][k]))
        first = _a5_math.atan2(-mat3[j][k], mat3[k][k])
        third = _a5_math.atan2(-mat3[i][j], mat3[i][i])
    angles = [0.0, 0.0, 0.0]
    angles[i], angles[j], angles[k] = first, middle, third
    return angles[0], angles[1], angles[2]


def _a5_bound_angle(value):
    return _a5_math.atan2(_a5_math.sin(value), _a5_math.cos(value))


def _a5_mat3_from_quaternion(x, y, z, w):
    # The reference's row-vector form is the transpose of the textbook column-vector one.
    column = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
    return [[column[c][r] for c in range(3)] for r in range(3)]


def _a5_quat_from_mat3(m):
    """The quaternion of a *column-vector* rotation matrix; row-vector callers pass the transpose."""
    trace = m[0][0] + m[1][1] + m[2][2]
    if trace > 0.0:
        s = _a5_math.sqrt(trace + 1.0) * 2.0
        w = 0.25 * s
        x = (m[2][1] - m[1][2]) / s
        y = (m[0][2] - m[2][0]) / s
        z = (m[1][0] - m[0][1]) / s
    elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
        s = _a5_math.sqrt(1.0 + m[0][0] - m[1][1] - m[2][2]) * 2.0
        w = (m[2][1] - m[1][2]) / s
        x = 0.25 * s
        y = (m[0][1] + m[1][0]) / s
        z = (m[0][2] + m[2][0]) / s
    elif m[1][1] > m[2][2]:
        s = _a5_math.sqrt(1.0 + m[1][1] - m[0][0] - m[2][2]) * 2.0
        w = (m[0][2] - m[2][0]) / s
        x = (m[0][1] + m[1][0]) / s
        y = 0.25 * s
        z = (m[1][2] + m[2][1]) / s
    else:
        s = _a5_math.sqrt(1.0 + m[2][2] - m[0][0] - m[1][1]) * 2.0
        w = (m[1][0] - m[0][1]) / s
        x = (m[0][2] + m[2][0]) / s
        y = (m[1][2] + m[2][1]) / s
        z = 0.25 * s
    return x, y, z, w


def _a5_is_quaternion(value):
    return all(hasattr(value, part) for part in ("x", "y", "z", "w"))


def _a5_quat_product(left, right):
    """The reference's product: the left quaternion is applied first, as the left matrix is in a matrix product."""
    a = MQuaternion(left)
    b = MQuaternion(right)
    x1, y1, z1, w1 = b.x, b.y, b.z, b.w
    x2, y2, z2, w2 = a.x, a.y, a.z, a.w
    return MQuaternion(
        w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2,
        w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2,
        w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2,
        w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2,
    )


class MQuaternion:
    """A rotation as a unit quaternion: x, y, z and the scalar w."""

    kTolerance = 1e-10
    x = 0.0
    y = 0.0
    z = 0.0
    w = 1.0

    def __init__(self, *args):
        self.x = 0.0
        self.y = 0.0
        self.z = 0.0
        self.w = 1.0
        if not args:
            return
        if len(args) == 1:
            value = args[0]
            if isinstance(value, MQuaternion):
                self.x, self.y, self.z, self.w = value.x, value.y, value.z, value.w
            elif isinstance(value, MEulerRotation):
                q = value.asQuaternion()
                self.x, self.y, self.z, self.w = q.x, q.y, q.z, q.w
            elif isinstance(value, _MatrixBase):
                self._set_matrix(value)
            elif isinstance(value, (list, tuple)):
                numbers = list(value)
                if len(numbers) == 4:
                    self.x, self.y, self.z, self.w = (float(v) for v in numbers)
                else:
                    _a5_fail("(kInvalidParameter): A quaternion needs four numbers")
            elif all(hasattr(value, part) for part in ("x", "y", "z", "w")):
                self.x, self.y, self.z, self.w = float(value.x), float(value.y), float(value.z), float(value.w)
            else:
                _a5_fail("(kInvalidParameter): A quaternion needs four numbers")
            return
        if len(args) in (2, 3) and isinstance(args[0], (MVector, MPoint, list, tuple)):
            self._set_between(MVector(args[0]), MVector(args[1]), float(args[2]) if len(args) > 2 else 1.0)
            return
        if len(args) == 2:
            angle, axis = float(args[0]), MVector(args[1])
            self._set_axis_angle(axis, angle)
            return
        if len(args) >= 4:
            self.x, self.y, self.z, self.w = (float(args[i]) for i in range(4))
            return
        _a5_fail("(kInvalidParameter): A quaternion needs four numbers")

    @classmethod
    def className(cls):
        return cls.__name__

    def _set_matrix(self, matrix):
        m = [[matrix.getElement(c, r) for c in range(3)] for r in range(3)]
        self.x, self.y, self.z, self.w = _a5_quat_from_mat3(m)
        return self

    def _set_axis_angle(self, axis, angle):
        length = _a5_math.sqrt(axis.x * axis.x + axis.y * axis.y + axis.z * axis.z)
        if length == 0.0:
            self.x = self.y = self.z = 0.0
            self.w = 1.0
            return
        half = float(angle) / 2.0
        s = _a5_math.sin(half) / length
        self.x, self.y, self.z = axis.x * s, axis.y * s, axis.z * s
        self.w = _a5_math.cos(half)

    def _set_between(self, first, second, factor):
        a, b = first.normal(), second.normal()
        dot = max(-1.0, min(1.0, a * b))
        if dot > 1.0 - 1e-12:
            self.x = self.y = self.z = 0.0
            self.w = 1.0
            return
        if dot < -1.0 + 1e-12:
            axis = MVector(1.0, 0.0, 0.0) ^ a
            if axis.length() < 1e-6:
                axis = MVector(0.0, 1.0, 0.0) ^ a
            self._set_axis_angle(axis, _a5_math.pi * factor)
            return
        self._set_axis_angle(a ^ b, _a5_math.acos(dot) * factor)

    def setValue(self, *args):
        if len(args) == 1:
            other = args[0]
            if isinstance(other, MQuaternion):
                self.x, self.y, self.z, self.w = other.x, other.y, other.z, other.w
                return None
            if isinstance(other, (list, tuple)) and len(other) == 4:
                args = tuple(other)
            else:
                _a5_fail("(kInvalidParameter): A quaternion needs four numbers")
        if len(args) >= 4:
            self.x, self.y, self.z, self.w = (float(args[i]) for i in range(4))
        return None

    def get(self, pointer):
        _put(pointer, self.x, self.y, self.z, self.w)
        return None

    def setAxisAngle(self, axis, angle):
        self._set_axis_angle(MVector(axis), float(angle))
        return None

    def getAxisAngle(self, axis=None, theta=None):
        x, y, z, w = self.x, self.y, self.z, self.w
        length = _a5_math.sqrt(x * x + y * y + z * z + w * w) or 1.0
        x, y, z, w = x / length, y / length, z / length, w / length
        if w < 0.0:
            x, y, z, w = -x, -y, -z, -w
        s = _a5_math.sqrt(max(0.0, 1.0 - w * w))
        angle = 2.0 * _a5_math.acos(_a5_clamp(w))
        if s < 1e-12:
            vector = MVector(1.0, 0.0, 0.0)
        else:
            vector = MVector(x / s, y / s, z / s)
        if axis is None:
            return (vector, angle)
        if isinstance(axis, MVector):
            axis.x, axis.y, axis.z = vector.x, vector.y, vector.z
        elif isinstance(axis, list):
            axis[:] = [vector.x, vector.y, vector.z]
        else:
            _put(axis, vector.x, vector.y, vector.z)
        if theta is not None:
            _put(theta, angle)
        return True

    def asAxisAngle(self):
        return self.getAxisAngle()

    def setToXAxis(self, theta):
        self._set_axis_angle(MVector(1.0, 0.0, 0.0), float(theta))
        return self

    def setToYAxis(self, theta):
        self._set_axis_angle(MVector(0.0, 1.0, 0.0), float(theta))
        return self

    def setToZAxis(self, theta):
        self._set_axis_angle(MVector(0.0, 0.0, 1.0), float(theta))
        return self

    def asMatrix(self):
        m = _a5_mat3_from_quaternion(self.x, self.y, self.z, self.w)
        return MMatrix([m[0][0], m[0][1], m[0][2], 0.0, m[1][0], m[1][1], m[1][2], 0.0, m[2][0], m[2][1], m[2][2], 0.0, 0.0, 0.0, 0.0, 1.0])

    def asEulerRotation(self, order=0):
        x, y, z = _a5_decompose([[self.asMatrix().getElement(r, c) for c in range(3)] for r in range(3)], order)
        return MEulerRotation(x, y, z, order)

    def scaleIt(self, scale):
        s = float(scale)
        self.x *= s
        self.y *= s
        self.z *= s
        self.w *= s
        return self

    def normal(self):
        length = _a5_math.sqrt(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w)
        if length == 0.0:
            return MQuaternion(0.0, 0.0, 0.0, 1.0)
        return MQuaternion(self.x / length, self.y / length, self.z / length, self.w / length)

    def normalizeIt(self):
        length = _a5_math.sqrt(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w)
        if length:
            self.x, self.y, self.z, self.w = self.x / length, self.y / length, self.z / length, self.w / length
        return self

    def conjugate(self):
        return MQuaternion(-self.x, -self.y, -self.z, self.w)

    def conjugateIt(self):
        self.x, self.y, self.z = -self.x, -self.y, -self.z
        return self

    def inverse(self):
        norm = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w
        if norm == 0.0:
            return MQuaternion(0.0, 0.0, 0.0, 1.0)
        return MQuaternion(-self.x / norm, -self.y / norm, -self.z / norm, self.w / norm)

    def invertIt(self):
        other = self.inverse()
        self.x, self.y, self.z, self.w = other.x, other.y, other.z, other.w
        return self

    def negateIt(self):
        self.x, self.y, self.z, self.w = -self.x, -self.y, -self.z, -self.w
        return self

    def rotateVector(self, vector):
        v = MVector(vector)
        qv = MVector(self.x, self.y, self.z)
        t = (qv ^ v) * 2.0
        return v + t * self.w + (qv ^ t)

    def exp(self):
        v = MVector(self.x, self.y, self.z)
        length = v.length()
        out = MQuaternion()
        if length < 1e-15:
            out.x, out.y, out.z, out.w = self.x, self.y, self.z, _a5_math.exp(self.w)
            return out
        scale = _a5_math.exp(self.w)
        factor = _a5_math.sin(length) / length
        out.x, out.y, out.z, out.w = v.x * factor * scale, v.y * factor * scale, v.z * factor * scale, _a5_math.cos(length) * scale
        return out

    def log(self):
        v = MVector(self.x, self.y, self.z)
        length = v.length()
        norm = _a5_math.sqrt(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w)
        out = MQuaternion()
        if norm == 0.0:
            return out
        if length < 1e-15:
            out.x = out.y = out.z = 0.0
            out.w = _a5_math.log(norm)
            return out
        factor = _a5_math.acos(_a5_clamp(self.w / norm)) / length
        out.x, out.y, out.z, out.w = v.x * factor, v.y * factor, v.z * factor, _a5_math.log(norm)
        return out

    def isEquivalent(self, other, tolerance=None):
        if not isinstance(other, MQuaternion):
            return False
        tol = self.kTolerance if tolerance is None else float(tolerance)
        a, b = self.normal(), other.normal()
        same = abs(a.x - b.x) <= tol and abs(a.y - b.y) <= tol and abs(a.z - b.z) <= tol and abs(a.w - b.w) <= tol
        negated = abs(a.x + b.x) <= tol and abs(a.y + b.y) <= tol and abs(a.z + b.z) <= tol and abs(a.w + b.w) <= tol
        return same or negated

    @staticmethod
    def slerp(a, b, t):
        q1, q2 = MQuaternion(a).normal(), MQuaternion(b).normal()
        dot = q1.x * q2.x + q1.y * q2.y + q1.z * q2.z + q1.w * q2.w
        if dot < 0.0:
            q2 = MQuaternion(-q2.x, -q2.y, -q2.z, -q2.w)
            dot = -dot
        if dot > 0.9995:
            out = MQuaternion(
                q1.x + (q2.x - q1.x) * t,
                q1.y + (q2.y - q1.y) * t,
                q1.z + (q2.z - q1.z) * t,
                q1.w + (q2.w - q1.w) * t,
            )
            return out.normal()
        theta = _a5_math.acos(_a5_clamp(dot))
        sin_theta = _a5_math.sin(theta)
        wa = _a5_math.sin((1.0 - t) * theta) / sin_theta
        wb = _a5_math.sin(t * theta) / sin_theta
        return MQuaternion(
            q1.x * wa + q2.x * wb,
            q1.y * wa + q2.y * wb,
            q1.z * wa + q2.z * wb,
            q1.w * wa + q2.w * wb,
        )

    @staticmethod
    def squad(q1, q2, q3, q4, t):
        return MQuaternion.slerp(MQuaternion.slerp(q1, q2, t), MQuaternion.slerp(q3, q4, t), t)

    @staticmethod
    def dslerp(p, q, t, direction):
        """Slerp with a chosen direction: a negative direction takes the long way round, otherwise the short way."""
        a = MQuaternion(p).normal()
        b = MQuaternion(q).normal()
        t = float(t)
        dot = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w
        if (int(direction) < 0 and dot > 0.0) or (int(direction) >= 0 and dot < 0.0):
            b = -b
            dot = -dot
        if dot > 1.0 - 1e-9:
            return MQuaternion(
                a.x + (b.x - a.x) * t,
                a.y + (b.y - a.y) * t,
                a.z + (b.z - a.z) * t,
                a.w + (b.w - a.w) * t,
            ).normal()
        theta = _a5_math.acos(_a5_clamp(dot))
        sine = _a5_math.sin(theta)
        wa = _a5_math.sin((1.0 - t) * theta) / sine
        wb = _a5_math.sin(t * theta) / sine
        return MQuaternion(a.x * wa + b.x * wb, a.y * wa + b.y * wb, a.z * wa + b.z * wb, a.w * wa + b.w * wb)

    @staticmethod
    def squadPt(q0, q1, q2):
        """The intermediate squad control point at q1, from the average tangent of the arcs to q0 and q2."""
        middle = MQuaternion(q1).normal()
        inverse = middle.inverse()
        first = (inverse * MQuaternion(q0)).log()
        last = (inverse * MQuaternion(q2)).log()
        tangent = MQuaternion(-(first.x + last.x) * 0.25, -(first.y + last.y) * 0.25, -(first.z + last.z) * 0.25, 0.0)
        return (middle * tangent.exp()).normal()

    def __len__(self):
        return 4

    def __getitem__(self, index):
        return (self.x, self.y, self.z, self.w)[index]

    def __setitem__(self, index, value):
        setattr(self, ("x", "y", "z", "w")[index], float(value))

    def __iter__(self):
        return iter((self.x, self.y, self.z, self.w))

    def __add__(self, other):
        other = MQuaternion(other) if not isinstance(other, MQuaternion) else other
        return MQuaternion(self.x + other.x, self.y + other.y, self.z + other.z, self.w + other.w)

    def __sub__(self, other):
        other = MQuaternion(other) if not isinstance(other, MQuaternion) else other
        return MQuaternion(self.x - other.x, self.y - other.y, self.z - other.z, self.w - other.w)

    def __neg__(self):
        return MQuaternion(-self.x, -self.y, -self.z, -self.w)

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return MQuaternion(self.x * other, self.y * other, self.z * other, self.w * other)
        if isinstance(other, _MatrixBase) or hasattr(other, "getElement"):
            return MMatrix(other) * self.asMatrix()
        if _a5_is_quaternion(other):
            return _a5_quat_product(other, self)
        return NotImplemented

    def __imul__(self, other):
        result = self * other
        self.x, self.y, self.z, self.w = result.x, result.y, result.z, result.w
        return self

    def __mul__(self, other):
        if _a5_is_quaternion(other):
            return _a5_quat_product(self, other)
        if isinstance(other, (int, float)):
            return MQuaternion(self.x * other, self.y * other, self.z * other, self.w * other)
        if isinstance(other, _MatrixBase) or hasattr(other, "getElement"):
            return self.asMatrix() * MMatrix(other)
        return NotImplemented

    def __eq__(self, other):
        return (
            isinstance(other, MQuaternion)
            and self.x == other.x
            and self.y == other.y
            and self.z == other.z
            and self.w == other.w
        )

    def __ne__(self, other):
        return not self == other

    def __repr__(self):
        return "MQuaternion(%r, %r, %r, %r)" % (self.x, self.y, self.z, self.w)


MQuaternion.kIdentity = MQuaternion()
MQuaternion.identity = MQuaternion.kIdentity


class MEulerRotation:
    """A rotation as three angles in one of the six orders; the row-vector form the reference uses."""

    kXYZ = 0
    kXZY = 1
    kYXZ = 2
    kYZX = 3
    kZXY = 4
    kZYX = 5
    kTolerance = 1e-10
    x = 0.0
    y = 0.0
    z = 0.0
    order = 0

    def __init__(self, *args, **kwargs):
        order = int(kwargs.get("order", 0))
        self.x = self.y = self.z = 0.0
        self.order = order
        if not args:
            return
        if len(args) == 1:
            value = args[0]
            if isinstance(value, MEulerRotation):
                self.x, self.y, self.z, self.order = value.x, value.y, value.z, value.order
            elif isinstance(value, MQuaternion):
                other = value.asEulerRotation(self.order)
                self.x, self.y, self.z = other.x, other.y, other.z
            elif isinstance(value, (list, tuple)) and len(value) == 3:
                self.x, self.y, self.z = (float(v) for v in value)
            elif isinstance(value, MVector):
                self.x, self.y, self.z = float(value.x), float(value.y), float(value.z)
            elif all(hasattr(value, part) for part in ("x", "y", "z")):
                self.x, self.y, self.z = float(value.x), float(value.y), float(value.z)
                self.order = int(getattr(value, "order", self.order))
            else:
                _a5_fail("(kInvalidParameter): A rotation needs three numbers")
            return
        if len(args) == 3:
            self.x, self.y, self.z = (float(args[i]) for i in range(3))
            return
        if len(args) >= 4:
            self.x, self.y, self.z = (float(args[i]) for i in range(3))
            self.order = int(args[3])
            return
        _a5_fail("(kInvalidParameter): A rotation needs three numbers")

    @classmethod
    def className(cls):
        return cls.__name__

    def _mat3(self):
        return _a5_euler_mat3(self.order, (self.x, self.y, self.z))

    def asMatrix(self):
        m = self._mat3()
        return MMatrix([m[0][0], m[0][1], m[0][2], 0.0, m[1][0], m[1][1], m[1][2], 0.0, m[2][0], m[2][1], m[2][2], 0.0, 0.0, 0.0, 0.0, 1.0])

    def asQuaternion(self):
        m = self._mat3()
        x, y, z, w = _a5_quat_from_mat3([[m[c][r] for c in range(3)] for r in range(3)])
        return MQuaternion(x, y, z, w)

    def asVector(self):
        return MVector(self.x, self.y, self.z)

    def setValue(self, *args):
        if len(args) == 1 and isinstance(args[0], MEulerRotation):
            other = args[0]
            self.x, self.y, self.z, self.order = other.x, other.y, other.z, other.order
            return None
        if len(args) == 1 and isinstance(args[0], (list, tuple)):
            args = tuple(args[0])
        if len(args) >= 3:
            self.x, self.y, self.z = (float(args[i]) for i in range(3))
            if len(args) >= 4:
                self.order = int(args[3])
        return None

    def setToIdentity(self):
        self.x = self.y = self.z = 0.0
        return self

    def isZero(self, tolerance=None):
        tol = self.kTolerance if tolerance is None else float(tolerance)
        return abs(self.x) <= tol and abs(self.y) <= tol and abs(self.z) <= tol

    def isEquivalent(self, other, tolerance=None):
        if isinstance(other, MEulerRotation):
            a, b = self.asMatrix(), other.asMatrix()
        elif isinstance(other, MQuaternion):
            a, b = self.asMatrix(), other.asMatrix()
        else:
            return False
        tol = self.kTolerance if tolerance is None else float(tolerance)
        return a.isEquivalent(b, tol)

    def inverse(self):
        a, b = self.asQuaternion(), self.order
        inv = a.inverse()
        return inv.asEulerRotation(b)

    def invertIt(self):
        other = self.inverse()
        self.x, self.y, self.z = other.x, other.y, other.z
        return self

    def reorder(self, order):
        return MEulerRotation.decompose(self.asMatrix(), int(order))

    def reorderIt(self, order):
        other = self.reorder(order)
        self.x, self.y, self.z, self.order = other.x, other.y, other.z, other.order
        return self

    def bound(self):
        return MEulerRotation(_a5_bound_angle(self.x), _a5_bound_angle(self.y), _a5_bound_angle(self.z), self.order)

    def boundIt(self):
        self.x, self.y, self.z = _a5_bound_angle(self.x), _a5_bound_angle(self.y), _a5_bound_angle(self.z)
        return self

    def alternateSolution(self):
        return MEulerRotation(self.x + _a5_math.pi, _a5_math.pi - self.y, self.z + _a5_math.pi, self.order)

    def setToAlternateSolution(self):
        other = self.alternateSolution()
        self.x, self.y, self.z = other.x, other.y, other.z
        return None

    def closestSolution(self, other):
        alt = self.alternateSolution()
        target = MEulerRotation(other)
        here = sum((a - b) ** 2 for a, b in zip((self.x, self.y, self.z), (target.x, target.y, target.z)))
        there = sum((a - b) ** 2 for a, b in zip((alt.x, alt.y, alt.z), (target.x, target.y, target.z)))
        return alt if there < here else MEulerRotation(self)

    def setToClosestSolution(self, other):
        got = self.closestSolution(other)
        self.x, self.y, self.z = got.x, got.y, got.z
        return None

    def closestCut(self, other):
        target = MEulerRotation(other)
        values = []
        for value, want in zip((self.x, self.y, self.z), (target.x, target.y, target.z)):
            values.append(value + 2.0 * _a5_math.pi * round((want - value) / (2.0 * _a5_math.pi)))
        return MEulerRotation(values[0], values[1], values[2], self.order)

    def setToClosestCut(self, other):
        got = self.closestCut(other)
        self.x, self.y, self.z = got.x, got.y, got.z
        return None

    def computeAlternateSolution(self, other=None):
        return self.alternateSolution()

    def computeBound(self):
        return self.bound()

    def computeClosestCut(self, other):
        return self.closestCut(other)

    def computeClosestSolution(self, other):
        return self.closestSolution(other)

    def incrementalRotateBy(self, vector, space=None):
        step = MEulerRotation(float(vector[0]), float(vector[1]), float(vector[2]), self.order)
        current = self.asMatrix()
        added = step.asMatrix()
        world = space == MSpace.kWorld
        result = added * current if world else current * added
        got = MEulerRotation.decompose(result, self.order)
        self.x, self.y, self.z = got.x, got.y, got.z
        return None

    @staticmethod
    def decompose(matrix, order=0):
        mat = MMatrix(matrix)
        m = [[mat.getElement(r, c) for c in range(3)] for r in range(3)]
        x, y, z = _a5_decompose(m, int(order))
        return MEulerRotation(x, y, z, int(order))

    def __eq__(self, other):
        return (
            isinstance(other, MEulerRotation)
            and self.x == other.x
            and self.y == other.y
            and self.z == other.z
            and self.order == other.order
        )

    def __ne__(self, other):
        return not self == other

    def __repr__(self):
        return "MEulerRotation(%r, %r, %r, %r)" % (self.x, self.y, self.z, self.order)


MEulerRotation.kIdentity = MEulerRotation()


_A5_TM_TO_EULER = {1: 0, 2: 3, 3: 4, 4: 1, 5: 2, 6: 5}
_A5_EULER_TO_TM = {v: k for k, v in _A5_TM_TO_EULER.items()}


def _a5_identity4():
    return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def _a5_translate4(x, y, z):
    return [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, float(x), float(y), float(z), 1.0]


def _a5_scale4(x, y, z):
    return [float(x), 0.0, 0.0, 0.0, 0.0, float(y), 0.0, 0.0, 0.0, 0.0, float(z), 0.0, 0.0, 0.0, 0.0, 1.0]


def _a5_shear4(shear):
    return [1.0, 0.0, 0.0, 0.0, float(shear[0]), 1.0, 0.0, 0.0, float(shear[1]), float(shear[2]), 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]


def _a5_mat4_mul(a, b):
    am, bm = list(a), list(b)
    return [sum(am[r * 4 + t] * bm[t * 4 + c] for t in range(4)) for r in range(4) for c in range(4)]


def _a5_mat4_many(*matrices):
    out = _a5_identity4()
    for matrix in matrices:
        out = _a5_mat4_mul(out, matrix)
    return out


class MTransformationMatrix:
    """A transform as its parts: translation, rotation, scale, shear and the pivots the reference keeps.

    The fields are the ones the 1.0 callers that copy a transform between classes write: `_t`, `_q`, `_order`,
    `_s`, `_sh`, `_rp`, `_rpt`, `_sp`, `_spt` and `_ro`."""

    kInvalid = 0
    kXYZ = 1
    kYZX = 2
    kZXY = 3
    kXZY = 4
    kYXZ = 5
    kZYX = 6
    kLast = 7
    kTolerance = 1e-10

    def __init__(self, source=None):
        self._t = MVector(0.0, 0.0, 0.0)
        self._q = MQuaternion()
        self._order = 0
        self._euler = None
        self._s = [1.0, 1.0, 1.0]
        self._sh = [0.0, 0.0, 0.0]
        self._rp = MVector(0.0, 0.0, 0.0)
        self._rpt = MVector(0.0, 0.0, 0.0)
        self._sp = MVector(0.0, 0.0, 0.0)
        self._spt = MVector(0.0, 0.0, 0.0)
        self._ro = MQuaternion()
        if isinstance(source, MTransformationMatrix):
            self._adopt(source)
        elif isinstance(source, _MatrixBase) or hasattr(source, "getElement"):
            self._from_matrix(source)

    @classmethod
    def className(cls):
        return cls.__name__

    def _adopt(self, other):
        """Take another transform's parts, whichever value classes they are held in."""
        t, q, ro = other._t, other._q, other._ro
        self._t = MVector(t.x, t.y, t.z)
        self._q = MQuaternion(q)
        self._order = int(getattr(other, "_order", 0)) % 6
        euler = getattr(other, "_euler", None)
        self._euler = MEulerRotation(euler) if euler is not None else None
        self._s = [float(v) for v in list(other._s)[:3]]
        self._sh = [float(v) for v in list(other._sh)[:3]]
        for name in ("_rp", "_rpt", "_sp", "_spt"):
            value = getattr(other, name, None)
            if value is not None:
                setattr(self, name, MVector(value.x, value.y, value.z))
        self._ro = MQuaternion(ro)

    def _from_matrix(self, matrix):
        m = MMatrix(matrix)
        self._t = MVector(m.getElement(3, 0), m.getElement(3, 1), m.getElement(3, 2))
        rows = [MVector(m.getElement(r, 0), m.getElement(r, 1), m.getElement(r, 2)) for r in range(3)]
        sx = rows[0].length() or 1.0
        r0 = rows[0] / sx
        xy = r0 * rows[1]
        r1 = rows[1] - r0 * xy
        sy = r1.length() or 1.0
        r1 = r1 / sy
        xz = r0 * rows[2]
        yz = r1 * rows[2]
        r2 = rows[2] - r0 * xz - r1 * yz
        sz = r2.length() or 1.0
        r2 = r2 / sz
        if (r0 ^ r1) * r2 < 0.0:
            sx = -sx
            xy, xz = -xy, -xz
            r0 = -r0
        self._s = [sx, sy, sz]
        self._sh = [xy / sy if sy else 0.0, xz / sz if sz else 0.0, yz / sz if sz else 0.0]
        rotation = MMatrix(
            [r0.x, r0.y, r0.z, 0.0, r1.x, r1.y, r1.z, 0.0, r2.x, r2.y, r2.z, 0.0, 0.0, 0.0, 0.0, 1.0]
        )
        self._order = 0
        self._euler = MEulerRotation.decompose(rotation, self._order)
        self._q = self._euler.asQuaternion()

    def _euler_order(self):
        return int(self._order) % 6

    def _rotation_euler(self):
        if self._euler is None:
            self._euler = MEulerRotation.decompose(MQuaternion(self._q).asMatrix(), self._euler_order())
        return self._euler

    def _set_quaternion(self, quaternion):
        self._q = MQuaternion(quaternion)
        self._euler = None

    def _translate_matrix(self, vector, sign=1.0):
        return MMatrix(
            [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
             vector.x * sign, vector.y * sign, vector.z * sign, 1.0]
        )

    def _scale_matrix(self):
        sx, sy, sz = self._s
        return MMatrix([sx, 0.0, 0.0, 0.0, 0.0, sy, 0.0, 0.0, 0.0, 0.0, sz, 0.0, 0.0, 0.0, 0.0, 1.0])

    def _shear_matrix(self):
        xy, xz, yz = self._sh
        return MMatrix([1.0, 0.0, 0.0, 0.0, xy, 1.0, 0.0, 0.0, xz, yz, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0])

    def asMatrix(self, percent=None):
        p = 1.0 if percent is None else float(percent)
        if p != 1.0:
            partial = MTransformationMatrix(self)
            partial._t = MVector(self._t.x * p, self._t.y * p, self._t.z * p)
            partial._q = MQuaternion.slerp(MQuaternion(), self._q, p)
            partial._euler = None
            partial._s = [1.0 + (value - 1.0) * p for value in self._s]
            partial._sh = [value * p for value in self._sh]
            return partial.asMatrix()
        matrix = self._translate_matrix(self._sp, -1.0) * self._scale_matrix() * self._shear_matrix()
        matrix = matrix * self._translate_matrix(MVector(self._sp.x + self._spt.x, self._sp.y + self._spt.y, self._sp.z + self._spt.z))
        matrix = matrix * self._translate_matrix(self._rp, -1.0) * MQuaternion(self._ro).asMatrix() * MQuaternion(self._q).asMatrix()
        matrix = matrix * self._translate_matrix(
            MVector(self._rp.x + self._rpt.x, self._rp.y + self._rpt.y, self._rp.z + self._rpt.z)
        )
        matrix = matrix * self._translate_matrix(self._t)
        return matrix

    def asMatrixInverse(self):
        return self.asMatrix().inverse()

    def asScaleMatrix(self):
        return self._scale_matrix() * self._shear_matrix()

    def asRotateMatrix(self):
        return MQuaternion(self._ro).asMatrix() * MQuaternion(self._q).asMatrix()

    def translation(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MVector(self._t)

    def getTranslation(self, space=None, status=None):
        return self.translation(space, status)

    def setTranslation(self, vector, space=None, status=None):
        self._t = MVector(vector)
        _a5_status(status, MStatus.kSuccess)
        return None

    def addTranslation(self, vector, space=None, status=None):
        v = MVector(vector)
        if space == MSpace.kPreTransform:
            v = v * MQuaternion(self._q).asMatrix()
        self._t = MVector(self._t.x + v.x, self._t.y + v.y, self._t.z + v.z)
        _a5_status(status, MStatus.kSuccess)
        return None

    def translateBy(self, vector, space=None, status=None):
        return self.addTranslation(vector, space, status)

    def scale(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return list(self._s)

    def getScale(self, pointer, space=None, status=None):
        _put(pointer, *self._s)
        _a5_status(status, MStatus.kSuccess)
        return None

    def setScale(self, values, space=None, status=None):
        self._s = [float(v) for v in (values.v[:3] if isinstance(values, _Ptr) else list(values)[:3])]
        while len(self._s) < 3:
            self._s.append(1.0)
        _a5_status(status, MStatus.kSuccess)
        return None

    def addScale(self, values, space=None, status=None):
        numbers = [float(v) for v in (values.v[:3] if isinstance(values, _Ptr) else list(values)[:3])]
        for i in range(3):
            self._s[i] *= numbers[i]
        _a5_status(status, MStatus.kSuccess)
        return None

    def scaleBy(self, values, space=None, status=None):
        numbers = [float(v) for v in (values.v[:3] if isinstance(values, _Ptr) else list(values)[:3])]
        for i in range(3):
            self._s[i] *= numbers[i]
        _a5_status(status, MStatus.kSuccess)
        return None

    def shear(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return list(self._sh)

    def getShear(self, pointer, space=None, status=None):
        _put(pointer, *self._sh)
        _a5_status(status, MStatus.kSuccess)
        return None

    def setShear(self, values, space=None, status=None):
        self._sh = [float(v) for v in (values.v[:3] if isinstance(values, _Ptr) else list(values)[:3])]
        while len(self._sh) < 3:
            self._sh.append(0.0)
        _a5_status(status, MStatus.kSuccess)
        return None

    def addShear(self, values, space=None, status=None):
        numbers = [float(v) for v in (values.v[:3] if isinstance(values, _Ptr) else list(values)[:3])]
        for i in range(3):
            self._sh[i] *= numbers[i]
        _a5_status(status, MStatus.kSuccess)
        return self

    def shearBy(self, values, space=None, status=None):
        numbers = [float(v) for v in (values.v[:3] if isinstance(values, _Ptr) else list(values)[:3])]
        for i in range(3):
            self._sh[i] *= numbers[i]
        _a5_status(status, MStatus.kSuccess)
        return None

    def rotation(self):
        return MQuaternion(self._q)

    def eulerRotation(self):
        return MEulerRotation(self._rotation_euler())

    def rotationComponents(self, asQuaternion=False, out=None):
        if asQuaternion:
            values = [self._q.x, self._q.y, self._q.z, self._q.w]
        else:
            e = self._rotation_euler()
            values = [e.x, e.y, e.z, self.rotationOrder()]
        if out is None:
            return values
        if isinstance(out, _Ptr):
            _put(out, *values)
            return None
        try:
            out[:] = values
        except Exception:
            pass
        return None

    def setRotationComponents(self, values, asQuaternion=False, space=None):
        numbers = [float(v) for v in (values.v if isinstance(values, _Ptr) else list(values))]
        if asQuaternion:
            self._set_quaternion(MQuaternion(numbers[0], numbers[1], numbers[2], numbers[3]))
        elif len(numbers) >= 3:
            order = self._euler_order()
            if len(numbers) >= 4:
                order = _A5_TM_TO_EULER.get(int(numbers[3]), order)
            self._order = order
            self._euler = MEulerRotation(numbers[0], numbers[1], numbers[2], order)
            self._q = self._euler.asQuaternion()
        return None

    def rotationOrder(self, status=None):
        _a5_status(status, MStatus.kSuccess)
        return self._euler_order() + 1

    def setRotation(self, rotation, order=None, space=None, status=None):
        if isinstance(rotation, _Ptr):
            values = rotation.v
            if order is not None and not isinstance(order, _Ptr):
                self._order = _A5_TM_TO_EULER.get(int(order), 0)
            self._euler = MEulerRotation(values[0], values[1], values[2], self._euler_order())
            self._q = self._euler.asQuaternion()
        elif isinstance(rotation, MQuaternion):
            if order is not None and not isinstance(order, _Ptr):
                self._order = _A5_TM_TO_EULER.get(int(order), self._euler_order())
            self._set_quaternion(rotation)
        elif isinstance(rotation, MEulerRotation):
            if order is not None and not isinstance(order, _Ptr):
                self._order = _A5_TM_TO_EULER.get(int(order), 0)
            else:
                self._order = int(rotation.order) % 6
            self._euler = MEulerRotation(rotation.x, rotation.y, rotation.z, self._euler_order())
            self._q = self._euler.asQuaternion()
        else:
            values = list(rotation) if not isinstance(rotation, (int, float)) else [rotation, 0.0, 0.0]
            self._euler = MEulerRotation(
                float(values[0]), float(values[1]) if len(values) > 1 else 0.0,
                float(values[2]) if len(values) > 2 else 0.0, self._euler_order(),
            )
            self._q = self._euler.asQuaternion()
        _a5_status(status, MStatus.kSuccess)
        return None

    def getRotation(self, out=None, order=None, space=None):
        if isinstance(out, _Ptr):
            e = self._rotation_euler()
            _put(out, e.x, e.y, e.z)
            if order is not None:
                _put(order, self.rotationOrder())
            return None
        if isinstance(out, MQuaternion):
            q = self.rotation()
            out.x, out.y, out.z, out.w = q.x, q.y, q.z, q.w
            return None
        if isinstance(out, MEulerRotation):
            e = self._rotation_euler()
            out.x, out.y, out.z, out.order = e.x, e.y, e.z, self._euler_order()
            if order is not None and isinstance(order, _Ptr):
                _put(order, self.rotationOrder())
            return None
        return self.eulerRotation()

    def getRotationQuaternion(self, x=None, y=None, z=None, w=None):
        q = self.rotation()
        if x is None:
            return q
        _put(x, q.x)
        _put(y, q.y)
        _put(z, q.z)
        _put(w, q.w)
        return None

    def setRotationQuaternion(self, x, y=None, z=None, w=None, space=None):
        if isinstance(x, MQuaternion):
            quaternion = MQuaternion(x)
        elif y is None:
            quaternion = MQuaternion(x)
        else:
            quaternion = MQuaternion(float(x), float(y), float(z), float(w))
        self._set_quaternion(quaternion.normal())
        return None

    def addRotationQuaternion(self, x, y=None, z=None, w=None, space=None, status=None):
        if isinstance(x, MQuaternion):
            quaternion = MQuaternion(x)
        elif y is None:
            quaternion = MQuaternion(x)
        else:
            quaternion = MQuaternion(float(x), float(y), float(z), float(w))
        self._compose_quaternion(quaternion.normal(), space)
        _a5_status(status, MStatus.kSuccess)
        return self

    def addRotation(self, rotation, order=None, space=None, status=None):
        values = rotation.v[:3] if isinstance(rotation, _Ptr) else list(rotation)[:3]
        euler_order = _A5_TM_TO_EULER.get(int(order), self._euler_order()) if order is not None and not isinstance(order, _Ptr) else self._euler_order()
        added = MEulerRotation(float(values[0]), float(values[1]), float(values[2]), euler_order)
        self._compose_quaternion(added.asQuaternion(), space)
        _a5_status(status, MStatus.kSuccess)
        return self

    def _compose_quaternion(self, quaternion, space):
        current = MQuaternion(self._q)
        if space in (MSpace.kObject, MSpace.kPreTransform):
            self._set_quaternion(quaternion * current)
        else:
            self._set_quaternion(current * quaternion)

    def reorderRotation(self, order, status=None):
        self._order = _A5_TM_TO_EULER.get(int(order), 0)
        self._euler = None
        _a5_status(status, MStatus.kSuccess)
        return None

    def setToRotationAxis(self, axis, angle):
        vector = MVector(axis)
        self._q = MQuaternion() if vector.length() == 0.0 else MQuaternion(float(angle), vector)
        self._euler = None
        return self

    def rotateTo(self, rotation):
        if isinstance(rotation, MQuaternion):
            self._set_quaternion(rotation)
        else:
            self.setRotation(rotation)
        return self

    def rotateBy(self, rotation, space=None, status=None):
        if isinstance(rotation, MQuaternion):
            self._compose_quaternion(rotation, space)
        else:
            self._compose_quaternion(MEulerRotation(rotation).asQuaternion(), space)
        _a5_status(status, MStatus.kSuccess)
        return self

    def rotationOrientation(self):
        return MQuaternion(self._ro)

    def setRotationOrientation(self, quaternion):
        self._ro = MQuaternion(quaternion)
        return self

    def rotatePivot(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPoint(self._rp.x, self._rp.y, self._rp.z)

    def setRotatePivot(self, point, space=None, balance=True, status=None):
        p = MVector(point)
        if balance:
            before = self.asMatrix()
            self._rp = p
            after = self.asMatrix()
            self._rpt = MVector(
                self._rpt.x + before.getElement(3, 0) - after.getElement(3, 0),
                self._rpt.y + before.getElement(3, 1) - after.getElement(3, 1),
                self._rpt.z + before.getElement(3, 2) - after.getElement(3, 2),
            )
        else:
            self._rp = p
        _a5_status(status, MStatus.kSuccess)
        return None

    def scalePivot(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MPoint(self._sp.x, self._sp.y, self._sp.z)

    def setScalePivot(self, point, space=None, balance=True, status=None):
        p = MVector(point)
        if balance:
            before = self.asMatrix()
            self._sp = p
            after = self.asMatrix()
            self._spt = MVector(
                self._spt.x + before.getElement(3, 0) - after.getElement(3, 0),
                self._spt.y + before.getElement(3, 1) - after.getElement(3, 1),
                self._spt.z + before.getElement(3, 2) - after.getElement(3, 2),
            )
        else:
            self._sp = p
        _a5_status(status, MStatus.kSuccess)
        return None

    def rotatePivotTranslation(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MVector(self._rpt)

    def setRotatePivotTranslation(self, vector, space=None, status=None):
        self._rpt = MVector(vector)
        _a5_status(status, MStatus.kSuccess)
        return None

    def scalePivotTranslation(self, space=None, status=None):
        _a5_status(status, MStatus.kSuccess)
        return MVector(self._spt)

    def setScalePivotTranslation(self, vector, space=None, status=None):
        self._spt = MVector(vector)
        _a5_status(status, MStatus.kSuccess)
        return None

    def isEquivalent(self, other, tolerance=None):
        if not isinstance(other, MTransformationMatrix):
            return False
        tol = self.kTolerance if tolerance is None else float(tolerance)
        return self.asMatrix().isEquivalent(other.asMatrix(), tol)

    def __eq__(self, other):
        return isinstance(other, MTransformationMatrix) and self.asMatrix() == other.asMatrix()

    def __ne__(self, other):
        return not self == other


MTransformationMatrix.kIdentity = MTransformationMatrix()


# ---------------------------------------------------------------------------------------------------------------------
# Smooth mesh options and tesselation parameters


class _A5CallableInt(int):
    def __call__(self):
        return int(self)


class _A5CallableFloat(float):
    def __call__(self):
        return float(self)


class _A5CallableBool(int):
    def __call__(self):
        return bool(int(self))

    def __bool__(self):
        return int(self) != 0

    def __repr__(self):
        return repr(bool(int(self)))

    __str__ = __repr__


class MMeshSmoothOptions:
    """How a smooth mesh is displayed: divisions, the subdivision method, borders and creases."""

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

    _names = {
        "divisions": "divisions",
        "smoothness": "smoothness",
        "smoothUVs": "smoothUVs",
        "propEdgeHardness": "propagateEdgeHardness",
        "propagateEdgeHardness": "propagateEdgeHardness",
        "keepBorderEdge": "keepBorder",
        "keepBorder": "keepBorder",
        "keepHardEdge": "keepHardEdges",
        "keepHardEdges": "keepHardEdges",
        "keepMapBorders": "keepMapBorders",
        "boundaryRule": "boundaryRule",
        "openSubdivVertexBoundary": "vertexBoundary",
        "openSubdivFaceVaryingBoundary": "faceVaryingBoundary",
        "openSubdivSmoothTriangles": "smoothTriangles",
        "openSubdivCreaseMethod": "creaseMethod",
        "subdivisionType": "subdivisionType",
        "method": "subdivisionType",
        "subdivisionLevels": "divisions",
    }

    def __init__(self, source=None):
        self._v = {
            "divisions": 1,
            "smoothness": 0.0,
            "smoothUVs": True,
            "propagateEdgeHardness": False,
            "keepBorder": False,
            "keepHardEdges": False,
            "keepMapBorders": 1,
            "boundaryRule": self.kLegacy,
            "vertexBoundary": self.kSharpEdgesAndCorners,
            "faceVaryingBoundary": self.kSharpEdgesAndCorners,
            "smoothTriangles": False,
            "creaseMethod": self.kNormal,
            "subdivisionType": 0,
        }
        if isinstance(source, MMeshSmoothOptions):
            self._v.update(source._v)
        elif isinstance(source, dict):
            self._v.update(source)

    @classmethod
    def className(cls):
        return cls.__name__

    # mapping protocol: the 1.0 settings read as a dictionary by the function sets it is passed to
    def keys(self):
        return self._v.keys()

    def __getitem__(self, key):
        return self._v[key]

    def __iter__(self):
        return iter(self._v)

    def __len__(self):
        return len(self._v)

    def __getattr__(self, name):
        if name.startswith("_"):
            raise AttributeError(name)
        key = MMeshSmoothOptions._names.get(name)
        if key is None:
            raise AttributeError(name)
        value = self._v[key]
        if isinstance(value, bool) or key in ("smoothUVs", "propagateEdgeHardness", "keepBorder", "keepHardEdges", "smoothTriangles"):
            return _A5CallableBool(value)
        if key in ("smoothness",):
            return _A5CallableFloat(value)
        return _A5CallableInt(value)

    def getDivisions(self):
        return self._v["divisions"]

    def getSmoothness(self):
        return self._v["smoothness"]

    def getMethod(self):
        return self._v["subdivisionType"]

    def setDivisions(self, value, *rest):
        n = int(value)
        if 0 < n <= 10:
            self._v["divisions"] = n
        return None

    def setSmoothness(self, value, *rest):
        s = float(value)
        if 0.0 <= s <= 1.0:
            self._v["smoothness"] = s
        return None

    def setSmoothUVs(self, value, *rest):
        self._v["smoothUVs"] = bool(value)
        return None

    def setPropEdgeHardness(self, value, *rest):
        self._v["propagateEdgeHardness"] = bool(value)
        return None

    def setKeepBorderEdge(self, value, *rest):
        self._v["keepBorder"] = bool(value)
        return None

    def setKeepHardEdge(self, value, *rest):
        self._v["keepHardEdges"] = bool(value)
        return None

    def _choice(self, key, value, low, high):
        n = int(value)
        if low <= n <= high:
            self._v[key] = n

    def setBoundaryRule(self, value, *rest):
        self._choice("boundaryRule", value, self.kInvalidBoundary + 1, self.kLastBoundary - 1)
        return None

    def setOpenSubdivVertexBoundary(self, value, *rest):
        self._choice("vertexBoundary", value, self.kInvalidBoundary + 1, self.kLastBoundary - 1)
        return None

    def setOpenSubdivFaceVaryingBoundary(self, value, *rest):
        self._choice("faceVaryingBoundary", value, self.kInvalidBoundary + 1, self.kLastBoundary - 1)
        return None

    def setOpenSubdivSmoothTriangles(self, value, *rest):
        self._v["smoothTriangles"] = bool(value)
        return None

    def setOpenSubdivCreaseMethod(self, value, *rest):
        self._choice("creaseMethod", value, self.kInvalidCreaseMethod + 1, self.kLastCreaseMethod - 1)
        return None

    def setSubdivisionType(self, value, *rest):
        self._choice("subdivisionType", value, self.kCatmullClark, self.kLastSubdivision - 1)
        return None


def _a5_smooth_setting(key, kind):
    def get(self):
        value = self._v[key]
        if kind == "bool":
            return _A5CallableBool(value)
        if kind == "float":
            return _A5CallableFloat(value)
        return _A5CallableInt(value)

    return property(get)


for _a5_name, _a5_key, _a5_kind in (
    ("divisions", "divisions", "int"),
    ("smoothness", "smoothness", "float"),
    ("smoothUVs", "smoothUVs", "bool"),
    ("propEdgeHardness", "propagateEdgeHardness", "bool"),
    ("propagateEdgeHardness", "propagateEdgeHardness", "bool"),
    ("keepBorderEdge", "keepBorder", "bool"),
    ("keepBorder", "keepBorder", "bool"),
    ("keepHardEdge", "keepHardEdges", "bool"),
    ("keepHardEdges", "keepHardEdges", "bool"),
    ("keepMapBorders", "keepMapBorders", "int"),
    ("boundaryRule", "boundaryRule", "int"),
    ("openSubdivVertexBoundary", "vertexBoundary", "int"),
    ("openSubdivFaceVaryingBoundary", "faceVaryingBoundary", "int"),
    ("openSubdivSmoothTriangles", "smoothTriangles", "bool"),
    ("openSubdivCreaseMethod", "creaseMethod", "int"),
    ("subdivisionType", "subdivisionType", "int"),
    ("method", "subdivisionType", "int"),
    ("subdivisionLevels", "divisions", "int"),
):
    setattr(MMeshSmoothOptions, _a5_name, _a5_smooth_setting(_a5_key, _a5_kind))
del _a5_name, _a5_key, _a5_kind


class MTesselationParams:
    """The options a tessellation takes: its fit, its output polygons and the subdivision flags."""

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

    def __init__(self, formatType=None, outputType=None):
        self._values = {}
        if formatType is not None:
            self._values["formatType"] = int(formatType)
        if outputType is not None:
            self._values["outputType"] = int(outputType)

    @classmethod
    def className(cls):
        return cls.__name__

    def _set(self, name, value):
        self._values[name] = value

    def assign(self, other):
        if not isinstance(other, MTesselationParams):
            raise TypeError("assign needs MTesselationParams")
        self._values = dict(other._values)
        return None

    def setFormatType(self, value):
        return self._set("formatType", int(value))

    def setOutputType(self, value):
        return self._set("outputType", int(value))

    def setTriangleCount(self, value):
        return self._set("triangleCount", int(value))

    def setStdChordHeightRatio(self, value):
        return self._set("stdChordHeightRatio", float(value))

    def setStdFractionalTolerance(self, value):
        return self._set("stdFractionalTolerance", float(value))

    def setStdMinEdgeLength(self, value):
        return self._set("stdMinEdgeLength", float(value))

    def setSubdivisionFlag(self, flag, value):
        self._values.setdefault("subdivisionFlags", {})[int(flag)] = bool(value)
        return None

    def setFitTolerance(self, value):
        return self._set("fitTolerance", float(value))

    def setChordHeightRatio(self, value):
        return self._set("chordHeightRatio", float(value))

    def setMinEdgeLength(self, value):
        return self._set("minEdgeLength", float(value))

    def setMaxEdgeLength(self, value):
        return self._set("maxEdgeLength", float(value))

    def setMaxNumberPolys(self, value):
        return self._set("maxNumberPolys", int(value))

    def setMaxSubdivisionLevel(self, value):
        return self._set("maxSubdivisionLevel", float(value))

    def setMinScreenSize(self, width, height):
        self._values["minScreenSize"] = (float(width), float(height))
        return None

    def setWorldspaceToScreenTransform(self, matrix):
        self._values["worldspaceToScreenTransform"] = MMatrix(matrix)
        return None

    def setMaxUVRectangleSize(self, width, height):
        self._values["maxUVRectangleSize"] = (float(width), float(height))
        return None

    def setRelativeFitTolerance(self, value):
        return self._set("relativeFitTolerance", float(value))

    def setEdgeSmoothFactor(self, value):
        return self._set("edgeSmoothFactor", float(value))

    def set3DDelta(self, value):
        return self._set("3DDelta", float(value))

    def setUIsoparmType(self, value):
        return self._set("uIsoparmType", int(value))

    def setVIsoparmType(self, value):
        return self._set("vIsoparmType", int(value))

    def setUNumber(self, value):
        return self._set("uNumber", int(value))

    def setVNumber(self, value):
        return self._set("vNumber", int(value))

    def setBoundingBoxDiagonal(self, value):
        return self._set("boundingBoxDiagonal", float(value))

    def setUDistanceFraction(self, value):
        return self._set("uDistanceFraction", float(value))

    def setVDistanceFraction(self, value):
        return self._set("vDistanceFraction", float(value))


MTesselationParams.fsDefaultTesselationParams = MTesselationParams()


# ---------------------------------------------------------------------------------------------------------------------
# Command templates


class MTemplateAction:
    """A command a plug-in writes: its name, its doIt/undoIt/redoIt, and its registration with a plug-in."""

    commandName = ""
    kNoArg = 0
    kLong = 1
    kDouble = 2
    kString = 3

    def __init__(self):
        self._result = None
        self._result_array = False

    @classmethod
    def creator(cls):
        return cls()

    @classmethod
    def syntaxCreator(cls):
        return MSyntax()

    @classmethod
    def registerCommand(cls, plugin):
        try:
            plugin.registerCommand(cls.commandName, cls.creator, cls.syntaxCreator)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    @classmethod
    def deregisterCommand(cls, plugin):
        try:
            plugin.deregisterCommand(cls.commandName)
            return MStatus(MStatus.kSuccess)
        except Exception:
            return MStatus(MStatus.kFailure)

    def doIt(self, args):
        return None

    def undoIt(self):
        return None

    def redoIt(self):
        return None

    def isUndoable(self):
        return False

    @property
    def commandSyntax(self):
        return MSyntax()

    def hasSyntax(self):
        return False

    def syntax(self):
        return MSyntax()

    def setResult(self, value):
        self._result = value
        self._result_array = isinstance(value, (list, tuple))
        return None

    def appendToResult(self, value):
        if isinstance(self._result, list):
            self._result.append(value)
        else:
            self._result = [value] if self._result is None else [self._result, value]
        self._result_array = isinstance(self._result, list)
        return None

    def clearResult(self):
        self._result = None
        self._result_array = False
        return None

    def currentResult(self, *rest):
        return self._result

    def currentResultType(self):
        value = self._result
        if isinstance(value, bool):
            return self.kLong
        if isinstance(value, int):
            return self.kLong
        if isinstance(value, float):
            return self.kDouble
        if isinstance(value, str):
            return self.kString
        return self.kNoArg

    def isCurrentResultArray(self):
        return self._result_array

    def displayError(self, message):
        return None

    def displayInfo(self, message):
        return None

    def displayWarning(self, message):
        return None


class MTemplateCommand(MTemplateAction):
    """A template command: an undoable action."""

    def isUndoable(self):
        return True


class MTemplateCreateNodeCommand(MTemplateCommand):
    """A template command that makes a node of one type and can take it back."""

    def __init__(self, nodeType=None):
        MTemplateCommand.__init__(self)
        self.nodeType = str(nodeType) if nodeType is not None else ""
        self._node_type = self.nodeType
        self._node = ""

    def doIt(self, args):
        if not self._node_type:
            return None
        import maya.cmds as cmds

        made = cmds.createNode(self._node_type)
        self._node = made if isinstance(made, str) else (made[0] if made else "")
        return None

    def undoIt(self):
        if self._node:
            import maya.cmds as cmds

            try:
                cmds.delete(self._node)
            except Exception:
                pass
            self._node = ""
        return None

    def redoIt(self):
        return self.doIt([])

    @property
    def nodeName(self):
        return self._node


# ---------------------------------------------------------------------------------------------------------------------
# Intersectors


def _a5_api(op, **args):
    import json

    import _aztek

    reply = _aztek.api(op, json.dumps(args))
    return json.loads(reply) if reply else None


def _a5_node_id(obj):
    """The host node id behind a node MObject."""
    try:
        name = str(MFnDependencyNode(obj).name())
    except Exception:
        _a5_fail("(kInvalidParameter): Object is incompatible with this method")
    found = _a5_api("node.find", name=name)
    if found is None:
        _a5_fail("(kInvalidParameter): Object is incompatible with this method")
    return int(found)


class MPointOnMesh:
    """A point on a mesh: its position, normal, face, triangle and barycentric coordinates."""

    def __init__(self, point=None, normal=None, faceIndex=-1, triangleIndex=-1, u=0.0, v=0.0):
        self._point = MFloatPoint(point if point is not None else (0.0, 0.0, 0.0))
        self._normal = MFloatVector(normal if normal is not None else (0.0, 0.0, 0.0))
        self._face = int(faceIndex)
        self._triangle = int(triangleIndex)
        self._u = float(u)
        self._v = float(v)

    @classmethod
    def className(cls):
        return cls.__name__

    def getPoint(self):
        return MFloatPoint(self._point)

    def getNormal(self):
        return MFloatVector(self._normal)

    def faceIndex(self):
        return self._face

    def triangleIndex(self):
        return self._triangle

    def getBarycentricCoords(self, u=None, v=None):
        if u is None and v is None:
            return (self._u, self._v)
        if isinstance(u, list):
            u[:] = [self._u]
        else:
            _put(u, self._u)
        if isinstance(v, list):
            v[:] = [self._v]
        else:
            _put(v, self._v)
        return None

    def _set(self, point, normal, face, triangle, u, v):
        self._point = MFloatPoint(point)
        self._normal = MFloatVector(normal)
        self._face, self._triangle = int(face), int(triangle)
        self._u, self._v = float(u), float(v)
        return self


class MMeshIntersector:
    """The closest point on a mesh, through the host's own triangle search."""

    def __init__(self):
        self._mesh = None
        self._mesh_id = None
        self._matrix = MMatrix()
        self._inverse = MMatrix()

    @classmethod
    def className(cls):
        return cls.__name__

    def isCreated(self):
        return self._mesh is not None

    def create(self, mesh, matrix=None):
        if matrix is not None:
            self._matrix = MMatrix(matrix)
            try:
                self._inverse = MMatrix(matrix).inverse()
            except Exception:
                self._inverse = MMatrix()
        else:
            self._matrix = MMatrix()
            self._inverse = MMatrix()
        self._mesh = mesh
        self._mesh_id = _a5_node_id(mesh)
        return None

    def getClosestPoint(self, point, pointOnMesh, maxDistance=None):
        if self._mesh is None:
            _a5_fail("(kFailure): The intersector has no mesh")
        local = MPoint(point) * self._inverse
        found = _a5_api("mesh.closest", id=self._mesh_id, point=[local.x, local.y, local.z])
        if found is None:
            _a5_fail("(kFailure): The mesh has no point to find")
        position = MPoint(found[0], found[1], found[2]) * self._matrix
        if maxDistance is not None and MPoint(position).distanceTo(MPoint(point)) > float(maxDistance):
            _a5_fail("(kFailure): No point is within the maximum distance")
        face = int(found[3])
        normal = self._face_normal(face)
        if isinstance(pointOnMesh, MPointOnMesh):
            pointOnMesh._set(position, normal, face, 0, 1.0 / 3.0, 1.0 / 3.0)
        else:
            _a5_fail("(kInvalidParameter): getClosestPoint needs an MPointOnMesh to fill")
        return None

    def _face_normal(self, face):
        try:
            fn = MFnMesh(self._mesh)
            points = MPointArray()
            fn.getPoints(points, MSpace.kObject)
            ids = MIntArray()
            fn.getPolygonVertices(face, ids)
            if len(ids) < 3:
                return MVector(0.0, 1.0, 0.0)
            a = points[ids[0]]
            b = points[ids[1]]
            c = points[ids[2]]
            e1 = MVector(b.x - a.x, b.y - a.y, b.z - a.z)
            e2 = MVector(c.x - a.x, c.y - a.y, c.z - a.z)
            normal = (e1 ^ e2).normal()
            return MVector(normal) * self._matrix
        except Exception:
            return MVector(0.0, 1.0, 0.0)


class MNurbsIntersector:
    """The closest point and the ray hits on a NURBS surface, through the host's surface evaluation."""

    def __init__(self):
        self._surface = None
        self._surface_id = None
        self._matrix = MMatrix()
        self._inverse = MMatrix()
        self._domain = (0.0, 1.0, 0.0, 1.0)

    @classmethod
    def className(cls):
        return cls.__name__

    def isCreated(self):
        return self._surface is not None

    def create(self, surface, matrix=None):
        self._surface = None
        self._surface_id = None
        try:
            node_id = _a5_node_id(surface)
            data = _a5_api("surface.data", id=node_id)
        except RuntimeError:
            data = None
        if not isinstance(data, dict):
            _a5_fail("(kInvalidParameter): The object is not a NURBS surface")
        self._surface = surface
        self._surface_id = node_id
        self._domain = tuple(float(v) for v in data.get("domain", (0.0, 1.0, 0.0, 1.0)))
        if matrix is not None:
            self._matrix = MMatrix(matrix)
            try:
                self._inverse = MMatrix(matrix).inverse()
            except Exception:
                self._inverse = MMatrix()
        else:
            self._matrix = MMatrix()
            self._inverse = MMatrix()
        return None

    def _need(self):
        if self._surface is None:
            _a5_fail("(kFailure): The intersector has no NURBS surface")

    def _eval(self, what, **args):
        return _a5_api("surface.eval", id=self._surface_id, what=what, **args)

    def _closest_local(self, point):
        got = self._eval("closest", point=[point.x, point.y, point.z])
        return MVector(got["point"][0], got["point"][1], got["point"][2]), float(got["u"]), float(got["v"])

    def getClosestPoint(self, point, nurbsPoint, maxDistance=None):
        self._need()
        local = MPoint(point) * self._inverse
        found, u, v = self._closest_local(local)
        distance = MPoint(found).distanceTo(local)
        if maxDistance is not None and distance > float(maxDistance):
            _a5_fail("(kFailure): No point is within the maximum distance")
        world = MPoint(found) * self._matrix
        normal = self._eval("normal", u=u, v=v)
        for name, value in (
            ("point", world),
            ("u", u),
            ("v", v),
            ("normal", MVector(normal[0], normal[1], normal[2]) * self._matrix),
        ):
            try:
                setattr(nurbsPoint, name, value)
            except Exception:
                pass
        return None

    def _ray_point(self, u, v):
        got = self._eval("point", u=u, v=v)
        return MVector(got[0], got[1], got[2]) * self._matrix

    def _hit(self, origin, direction, tolerance):
        o = MVector(origin)
        d = MVector(direction)
        length = d.length()
        if length == 0.0:
            _a5_fail("(kInvalidParameter): The ray needs a direction")
        d = d / length
        u0, u1, v0, v1 = self._domain
        seeds = [
            ((u0 + u1) / 2.0, (v0 + v1) / 2.0),
            (u0 + (u1 - u0) * 0.25, v0 + (v1 - v0) * 0.25),
            (u0 + (u1 - u0) * 0.75, v0 + (v1 - v0) * 0.75),
            (u0 + (u1 - u0) * 0.25, v0 + (v1 - v0) * 0.75),
            (u0 + (u1 - u0) * 0.75, v0 + (v1 - v0) * 0.25),
        ]
        hits = []
        for seed_u, seed_v in seeds:
            u, v = seed_u, seed_v
            for _ in range(60):
                point = self._ray_point(u, v)
                ahead = (point - o) * d
                on_ray = o + d * ahead
                local = on_ray * self._inverse
                found, next_u, next_v = self._closest_local(local)
                du = abs(next_u - u)
                dv = abs(next_v - v)
                u, v = next_u, next_v
                if du + dv < 1e-10:
                    break
            point = self._ray_point(u, v)
            ahead = (point - o) * d
            off_ray = (point - (o + d * ahead)).length()
            if ahead >= -1e-9 and off_ray <= max(float(tolerance), 1e-9) * max(1.0, point.length()):
                world = MPoint(0.0 if abs(point.x) < 1e-12 else point.x, 0.0 if abs(point.y) < 1e-12 else point.y, 0.0 if abs(point.z) < 1e-12 else point.z)
                if not any(abs(world.x - h[0].x) < 1e-7 and abs(world.y - h[0].y) < 1e-7 and abs(world.z - h[0].z) < 1e-7 for h in hits):
                    hits.append((world, u, v))
        hits.sort(key=lambda h: MVector(h[0].x - o.x, h[0].y - o.y, h[0].z - o.z).length())
        return hits

    def getIntersects(self, origin, direction, uArray, vArray, points, tolerance=0.0, *rest):
        self._need()
        for point, u, v in self._hit(origin, direction, tolerance):
            uArray.append(u)
            vArray.append(v)
            points.append(point)
        return None

    def getIntersect(self, origin, direction, uPointer, vPointer, point, tolerance=0.0, *rest):
        self._need()
        hits = self._hit(origin, direction, tolerance)
        if not hits:
            _a5_fail("(kFailure): The ray does not hit the surface")
        world, u, v = hits[0]
        _put(uPointer, u)
        _put(vPointer, v)
        if isinstance(point, MPoint):
            point.x, point.y, point.z, point.w = world.x, world.y, world.z, 1.0
        else:
            _put(point, world.x, world.y, world.z, 1.0)
        return None


# ---------------------------------------------------------------------------------------------------------------------
# The rich selection


class MRichSelection:
    """The selection the manipulators work with, its head, and the symmetry it is mirrored by."""

    def __init__(self, source=None):
        self._selection = MSelectionList()
        self._head = MSelectionList()
        if isinstance(source, MRichSelection):
            self._selection = MSelectionList(source._selection)
            self._head = MSelectionList(source._head)

    @classmethod
    def className(cls):
        return cls.__name__

    def setSelection(self, selection, status=None):
        self._selection = MSelectionList(selection)
        _a5_status(status, MStatus.kSuccess)
        return self

    def getSelection(self, selection=None, status=None):
        if selection is None:
            return MSelectionList(self._selection)
        _a5_selection_fill(selection, self._selection)
        _a5_status(status, MStatus.kSuccess)
        return None

    def setHeadSelection(self, selection, status=None):
        self._head = MSelectionList(selection)
        _a5_status(status, MStatus.kSuccess)
        return None

    def getHeadSelection(self, selection, status=None):
        _a5_selection_fill(selection, self._head)
        _a5_status(status, MStatus.kSuccess)
        return None

    def copy(self, other, status=None):
        if isinstance(other, MRichSelection):
            self._selection = MSelectionList(other._selection)
            self._head = MSelectionList(other._head)
        return None

    def clear(self, status=None):
        self._selection = MSelectionList()
        self._head = MSelectionList()
        _a5_status(status, MStatus.kSuccess)
        return MStatus(MStatus.kSuccess)

    def getSymmetry(self, selection, status=None):
        try:
            selection.clear()
        except Exception:
            pass
        _a5_selection_add(selection, self._head)
        _a5_status(status, MStatus.kSuccess)
        return MStatus(MStatus.kSuccess)

    def getSymmetryMatrix(self, *args):
        """getSymmetryMatrix(matrix[, space]) or getSymmetryMatrix(path, space, matrix): the x mirror."""
        matrix = None
        space = MSpace.kObject
        if len(args) >= 3:
            matrix = args[2]
            space = args[1]
        elif len(args) == 2 and isinstance(args[1], _Ptr):
            matrix = args[0]
        elif len(args) >= 1 and isinstance(args[0], _BaseMatrixLike):
            matrix = args[0]
        elif len(args) >= 1 and hasattr(args[0], "setElement"):
            matrix = args[0]
        values = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        if matrix is not None:
            for i, value in enumerate(values):
                matrix.setElement(i // 4, i % 4, value)
        if len(args) == 2 and isinstance(args[1], _Ptr):
            _put(args[1], int(space))
        _a5_status(None, MStatus.kSuccess)
        return MStatus(MStatus.kSuccess)

    def getSymmetryPlane(self, path, space, plane, status=None):
        if isinstance(plane, MPlane):
            plane.setPlane(MVector(1.0, 0.0, 0.0), 0.0)
        _a5_status(status, MStatus.kSuccess)
        return MStatus(MStatus.kSuccess)


class _BaseMatrixLike:
    """The marker the symmetry matrix accepts for a matrix out argument."""

    pass


def _a5_selection_strings(selection):
    try:
        return [str(s) for s in selection.getSelectionStrings()]
    except Exception:
        return []


def _a5_selection_add(out, selection):
    for text in _a5_selection_strings(selection):
        try:
            out.add(text)
        except Exception:
            pass


def _a5_selection_fill(out, selection):
    if out is None:
        return
    try:
        out.clear()
    except Exception:
        pass
    _a5_selection_add(out, selection)
