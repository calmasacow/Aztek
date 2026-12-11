# Python API 1.0: the unit and time values, written for 1.0.
#
# This is original 1.0 code, not a copy of the 2.0 value module. It follows the C++ reference's constants and the 1.0
# tests: 1.0 spells the accessors as calls, keeps an internal unit, and hands results back through the values it owns.
# The only host contact is the current-unit preference query.

import math as _math


def _current_unit(kind, default):
    """The user's unit for `kind` ("angle" or "linear"), from the host preference."""
    try:
        import json
        import _aztek

        raw = _aztek.call("currentUnit", "[]", '{"query": true, "queried": ["%s"]}' % kind)
        name = json.loads(raw)
        return name if isinstance(name, str) and name else default
    except Exception:
        return default


def _set_current_unit(kind, name):
    import _aztek

    _aztek.call("currentUnit", "[]", '{"%s": "%s"}' % (kind, name))


def _fail(message):
    raise RuntimeError(message)


class MAngle:
    """An angle with a value and a unit, and the conversions the C++ class documents."""

    kInvalid = 0
    kRadians = 1
    kDegrees = 2
    kAngMinutes = 3
    kAngSeconds = 4
    kLast = 5

    _internal = kRadians
    _to_radians = {
        kRadians: 1.0,
        kDegrees: _math.pi / 180.0,
        kAngMinutes: _math.pi / 10800.0,
        kAngSeconds: _math.pi / 648000.0,
    }
    _ui_names = {kRadians: "rad", kDegrees: "deg", kAngMinutes: "min", kAngSeconds: "sec"}
    _name_units = {v: k for k, v in _ui_names.items()}

    def __init__(self, value=0.0, unit=kRadians):
        if isinstance(value, MAngle):
            self._value, self._unit = value._value, value._unit
        else:
            self._value, self._unit = float(value), int(unit)

    def value(self):
        return self._value

    def unit(self):
        return self._unit

    def setValue(self, value):
        self._value = float(value)
        return None

    def setUnit(self, unit):
        unit = int(unit)
        if unit not in self._to_radians:
            _fail("Unknown angle unit")
        self._unit = unit
        return None

    def assign(self, other):
        if not isinstance(other, MAngle):
            _fail("assign needs an MAngle")
        self._value, self._unit = other._value, other._unit
        return None

    def asUnits(self, unit):
        return self._value * self._to_radians[self._unit] / self._to_radians[int(unit)]

    def asRadians(self):
        return self.asUnits(self.kRadians)

    def asDegrees(self):
        return self.asUnits(self.kDegrees)

    def asAngMinutes(self):
        return self.asUnits(self.kAngMinutes)

    def asAngSeconds(self):
        return self.asUnits(self.kAngSeconds)

    def _as(self, unit):
        return self.asUnits(unit)

    @staticmethod
    def uiUnit():
        name = _current_unit("angle", "deg")
        return MAngle._name_units.get(name, MAngle.kDegrees)

    @staticmethod
    def setUIUnit(unit):
        _set_current_unit("angle", MAngle._ui_names[int(unit)])

    @staticmethod
    def internalUnit():
        return MAngle._internal

    @staticmethod
    def setInternalUnit(unit):
        unit = int(unit)
        if unit not in MAngle._to_radians:
            _fail("Unknown angle unit")
        MAngle._internal = unit
        return None

    @staticmethod
    def internalToUI(value):
        return value * MAngle._to_radians[MAngle._internal] / MAngle._to_radians[MAngle.uiUnit()]

    @staticmethod
    def uiToInternal(value):
        return value * MAngle._to_radians[MAngle.uiUnit()] / MAngle._to_radians[MAngle._internal]

    @staticmethod
    def className():
        return "MAngle"

    def __repr__(self):
        return "aztek.OpenAztek.MAngle(%s, %d)" % (self._value, self._unit)


def _angle_as(self, unit):
    return self.asUnits(unit)


setattr(MAngle, "as", _angle_as)


class MDistance:
    """A length with a value and a unit, and the conversions the C++ class documents."""

    kInvalid = 0
    kInches = 1
    kFeet = 2
    kYards = 3
    kMiles = 4
    kMillimeters = 5
    kCentimeters = 6
    kKilometers = 7
    kMeters = 8
    kLast = 9

    _internal = kCentimeters
    _to_cm = {
        kInches: 2.54,
        kFeet: 30.48,
        kYards: 91.44,
        kMiles: 160934.4,
        kMillimeters: 0.1,
        kCentimeters: 1.0,
        kKilometers: 100000.0,
        kMeters: 100.0,
    }
    _ui_names = {
        kInches: "in",
        kFeet: "ft",
        kYards: "yd",
        kMiles: "mi",
        kMillimeters: "mm",
        kCentimeters: "cm",
        kKilometers: "km",
        kMeters: "m",
    }
    _name_units = {v: k for k, v in _ui_names.items()}

    def __init__(self, value=0.0, unit=kCentimeters):
        if isinstance(value, MDistance):
            self._value, self._unit = value._value, value._unit
        else:
            self._value, self._unit = float(value), int(unit)

    def value(self):
        return self._value

    def unit(self):
        return self._unit

    def setValue(self, value):
        self._value = float(value)
        return None

    def setUnit(self, unit):
        unit = int(unit)
        if unit not in self._to_cm:
            _fail("Invalid linear unit")
        self._unit = unit
        return None

    def assign(self, other):
        if not isinstance(other, MDistance):
            _fail("assign needs an MDistance")
        self._value, self._unit = other._value, other._unit
        return None

    def asUnits(self, unit):
        unit = int(unit)
        if self._unit not in self._to_cm or unit not in self._to_cm:
            _fail("Invalid linear unit")
        return self._value * self._to_cm[self._unit] / self._to_cm[unit]

    def asInches(self):
        return self.asUnits(self.kInches)

    def asFeet(self):
        return self.asUnits(self.kFeet)

    def asYards(self):
        return self.asUnits(self.kYards)

    def asMiles(self):
        return self.asUnits(self.kMiles)

    def asMillimeters(self):
        return self.asUnits(self.kMillimeters)

    def asCentimeters(self):
        return self.asUnits(self.kCentimeters)

    def asKilometers(self):
        return self.asUnits(self.kKilometers)

    def asMeters(self):
        return self.asUnits(self.kMeters)

    def _as(self, unit):
        return self.asUnits(unit)

    @staticmethod
    def uiUnit():
        name = _current_unit("linear", "cm")
        return MDistance._name_units.get(name, MDistance.kCentimeters)

    @staticmethod
    def setUIUnit(unit):
        _set_current_unit("linear", MDistance._ui_names[int(unit)])

    @staticmethod
    def internalUnit():
        return MDistance._internal

    @staticmethod
    def setInternalUnit(unit):
        unit = int(unit)
        if unit not in MDistance._to_cm:
            _fail("Invalid linear unit")
        MDistance._internal = unit
        return None

    @staticmethod
    def internalToUI(value):
        return value / MDistance._to_cm[MDistance.uiUnit()] * MDistance._to_cm[MDistance._internal]

    @staticmethod
    def uiToInternal(value):
        return value * MDistance._to_cm[MDistance.uiUnit()] / MDistance._to_cm[MDistance._internal]

    @staticmethod
    def className():
        return "MDistance"

    def __repr__(self):
        return "aztek.OpenAztek.MDistance(%s, %d)" % (self._value, self._unit)


def _distance_as(self, unit):
    return self.asUnits(unit)


setattr(MDistance, "as", _distance_as)


class _CallableFloat(float):
    """A float that also answers a call, so 1.0's value() and the property spelling both work."""

    def __call__(self):
        return float(self)


class _CallableInt(int):
    """An int that also answers a call, so 1.0's unit() and the property spelling both work."""

    def __call__(self):
        return int(self)


class MTime:
    """A time with a value and a unit: film frames, seconds, or any documented frame rate."""

    kInvalid = 0
    kHours = 1
    kMinutes = 2
    kSeconds = 3
    kMilliseconds = 4
    k15FPS = 5
    kGames = 5
    k24FPS = 6
    kFilm = 6
    k25FPS = 7
    kPALFrame = 7
    k30FPS = 8
    kNTSCFrame = 8
    k48FPS = 9
    kShowScan = 9
    k50FPS = 10
    kPALField = 10
    k60FPS = 11
    kNTSCField = 11
    k2FPS = 12
    k3FPS = 13
    k4FPS = 14
    k5FPS = 15
    k6FPS = 16
    k8FPS = 17
    k10FPS = 18
    k12FPS = 19
    k16FPS = 20
    k20FPS = 21
    k40FPS = 22
    k75FPS = 23
    k80FPS = 24
    k100FPS = 25
    k120FPS = 26
    k125FPS = 27
    k150FPS = 28
    k200FPS = 29
    k240FPS = 30
    k250FPS = 31
    k300FPS = 32
    k375FPS = 33
    k400FPS = 34
    k500FPS = 35
    k600FPS = 36
    k750FPS = 37
    k1200FPS = 38
    k1500FPS = 39
    k2000FPS = 40
    k3000FPS = 41
    k6000FPS = 42
    k23_976FPS = 43
    k29_97FPS = 44
    k29_97DF = 45
    k47_952FPS = 46
    k59_94FPS = 47
    k44100FPS = 48
    k48000FPS = 49
    k90FPS = 50
    k119_88FPS = 51
    kUserDef = 52
    kLast = 53

    _ui = None
    _seconds = {kHours: 3600.0, kMinutes: 60.0, kSeconds: 1.0, kMilliseconds: 0.001}
    _fps = {
        5: 15, 6: 24, 7: 25, 8: 30, 9: 48, 10: 50, 11: 60, 12: 2, 13: 3, 14: 4, 15: 5, 16: 6, 17: 8, 18: 10,
        19: 12, 20: 16, 21: 20, 22: 40, 23: 75, 24: 80, 25: 100, 26: 120, 27: 125, 28: 150, 29: 200, 30: 240,
        31: 250, 32: 300, 33: 375, 34: 400, 35: 500, 36: 600, 37: 750, 38: 1200, 39: 1500, 40: 2000, 41: 3000,
        42: 6000,
    }
    _exact = {
        43: 1001.0 / 24000.0, 44: 1001.0 / 30000.0, 45: 1001.0 / 30000.0, 46: 1001.0 / 48000.0,
        47: 1001.0 / 60000.0, 48: 1.0 / 44100.0, 49: 1.0 / 48000.0, 50: 1.0 / 90.0, 51: 1001.0 / 120000.0,
        52: 52.0 / 141120000.0,
    }

    def __init__(self, value=None, unit=None):
        if isinstance(value, MTime):
            self._value, self._unit = float(value.value), int(value.unit)
            return
        if value is None:
            self._value = 1.0
            self._unit = self.uiUnit() if unit is None else int(unit)
        else:
            self._value = float(value)
            self._unit = self.kFilm if unit is None else int(unit)

    @property
    def value(self):
        return _CallableFloat(self._value)

    @value.setter
    def value(self, value):
        self._value = float(value)

    @property
    def unit(self):
        return _CallableInt(self._unit)

    @unit.setter
    def unit(self, unit):
        self._unit = int(unit)

    def setValue(self, value):
        self._value = float(value)
        return None

    def setUnit(self, unit):
        unit = int(unit)
        if not self.kInvalid < unit < self.kLast:
            _fail("value not in valid range")
        self._value = self.asUnits(unit)
        self._unit = unit
        return None

    def _as(self, unit):
        return self.asUnits(unit)

    @classmethod
    def _unit_seconds(cls, unit):
        unit = int(unit)
        if unit in cls._seconds:
            return cls._seconds[unit]
        if unit in cls._exact:
            return cls._exact[unit]
        return 1.0 / cls._fps[unit]

    def asUnits(self, unit):
        return self._value * self._unit_seconds(self._unit) / self._unit_seconds(unit)

    def _in(self, other):
        return other.asUnits(self._unit) if isinstance(other, MTime) else float(other)

    def __add__(self, other):
        return MTime(self._value + self._in(other), self._unit)

    __radd__ = __add__

    def __sub__(self, other):
        return MTime(self._value - self._in(other), self._unit)

    def __rsub__(self, other):
        return MTime(self._in(other) - self._value, self._unit)

    def __mul__(self, other):
        return MTime(self._value * other, self._unit)

    __rmul__ = __mul__

    def __truediv__(self, other):
        if isinstance(other, MTime):
            return self._value / other.asUnits(self._unit)
        return MTime(self._value / other, self._unit)

    def __neg__(self):
        return MTime(-self._value, self._unit)

    def __eq__(self, other):
        return isinstance(other, MTime) and abs(self._value - other.asUnits(self._unit)) < 1e-9

    def __ne__(self, other):
        return not self == other

    def __lt__(self, other):
        return self._value < self._in(other) - 1e-9

    def __le__(self, other):
        return self._value <= self._in(other) + 1e-9

    def __gt__(self, other):
        return self._value > self._in(other) + 1e-9

    def __ge__(self, other):
        return self._value >= self._in(other) - 1e-9

    __hash__ = None

    @staticmethod
    def uiUnit():
        if MTime._ui is None:
            MTime._ui = MTime.kFilm
        return MTime._ui

    @staticmethod
    def setUIUnit(unit):
        unit = int(unit)
        if not MTime.kInvalid < unit < MTime.kLast:
            _fail("value not in valid range")
        MTime._ui = unit

    @staticmethod
    def ticksPerSecond():
        return 141120000

    @staticmethod
    def className():
        return "MTime"

    def __repr__(self):
        return "aztek.OpenAztek.MTime(%s, %d)" % (self._value, self._unit)


def _time_as(self, unit):
    return self.asUnits(unit)


setattr(MTime, "as", _time_as)


class _TimeCursor:
    """A walk over an MTimeArray: what begin() and cbegin() hand back."""

    __slots__ = ("_array", "_at")

    def __init__(self, array, at):
        self._array = array
        self._at = at

    def __iter__(self):
        return self

    def __next__(self):
        if self._at >= len(self._array):
            raise StopIteration
        value = self._array[self._at]
        self._at += 1
        return value

    def __eq__(self, other):
        return isinstance(other, _TimeCursor) and self._array is other._array and self._at == other._at

    def __ne__(self, other):
        return not self == other


class MTimeArray(list):
    """The 1.0 time array: a list that keeps its items as MTime and walks them by position."""

    # The C++ kit's ArrayOf default, which its MTimeArray keeps.
    _increment = 1

    def __init__(self, *args):
        self._inc = int(type(self)._increment)
        list.__init__(self)
        if not args:
            return
        if len(args) == 2:
            if isinstance(args[0], int):
                list.extend(self, [MTime(args[1]) for _ in range(int(args[0]))])
            else:
                list.extend(self, [MTime(value) for value in list(args[0])[: int(args[1])]])
        elif isinstance(args[0], int):
            list.extend(self, [MTime() for _ in range(args[0])])
        else:
            list.extend(self, [MTime(value) for value in args[0]])

    @classmethod
    def className(cls):
        return cls.__name__

    def length(self):
        return len(self)

    def set(self, value, index):
        self[index] = value
        return None

    def get(self, pointer):
        _put(pointer, *self)
        return None

    def clear(self):
        list.clear(self)
        return None

    def append(self, value):
        list.append(self, MTime(value))
        return None

    def insert(self, value, index):
        list.insert(self, int(index), MTime(value))
        return None

    def remove(self, index):
        del self[int(index)]
        return None

    def copy(self, source=None):
        if source is None:
            return type(self)(self)
        self[:] = [MTime(value) for value in source]
        return self

    def setLength(self, length):
        length = int(length)
        if length < len(self):
            del self[length:]
        else:
            list.extend(self, [MTime() for _ in range(length - len(self))])
        return self

    def setSizeIncrement(self, increment):
        # The kit treats an increment of zero as one, so a later growth still moves.
        self._inc = max(int(increment), 1)
        return None

    def sizeIncrement(self):
        return self._inc

    def __setitem__(self, index, value):
        if isinstance(index, slice):
            list.__setitem__(self, index, [MTime(v) for v in value])
        else:
            list.__setitem__(self, index, MTime(value))

    def __getitem__(self, index):
        result = list.__getitem__(self, index)
        return MTimeArray(result) if isinstance(index, slice) else result

    def begin(self):
        return _TimeCursor(self, 0)

    def cbegin(self):
        return self.begin()

    def end(self):
        return _TimeCursor(self, len(self))

    def cend(self):
        return self.end()


# --- Vectors, points, colours and matrices ---------------------------------------------------------------
#
# Written for 1.0: row vectors (point * matrix), matrices stored row by row with the translation in the last row,
# and the 1.0 row indexing m[row][column] next to the call m(row, column).


class MSpace:
    kInvalid = 0
    kTransform = 1
    kPreTransform = 2
    kPostTransform = 3
    kWorld = 4
    kObject = 2
    kLast = 5


def _f32(value):
    import struct

    return struct.unpack("f", struct.pack("f", value))[0]


def _num(value):
    return "%.6g" % value


class _Triple:
    _conv = float
    __slots__ = ("x", "y", "z")

    def __init__(self, *args):
        c = self._conv
        if not args:
            self.x = self.y = self.z = c(0.0)
        elif len(args) == 1:
            values = list(args[0])
            if len(values) < 3:
                values += [0.0] * (3 - len(values))
            self.x, self.y, self.z = c(values[0]), c(values[1]), c(values[2])
        elif len(args) in (2, 3):
            self.x, self.y = c(args[0]), c(args[1])
            self.z = c(args[2]) if len(args) == 3 else c(0.0)
        else:
            _fail("Too many arguments")

    def __len__(self):
        return 3

    def __getitem__(self, index):
        return (self.x, self.y, self.z)[index]

    def __setitem__(self, index, value):
        setattr(self, "xyz"[index], self._conv(value))

    def __iter__(self):
        return iter((self.x, self.y, self.z))

    def __eq__(self, other):
        try:
            return self.x == other.x and self.y == other.y and self.z == other.z
        except AttributeError:
            return NotImplemented

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    __hash__ = None

    def __str__(self):
        return "(%s, %s, %s)" % (_num(self.x), _num(self.y), _num(self.z))

    def __repr__(self):
        return "aztek.OpenAztek.%s(%s, %s, %s)" % (type(self).__name__, _num(self.x), _num(self.y), _num(self.z))


class MVector(_Triple):
    """A vector: the arithmetic, the unit axes, and the rotation that takes one direction to another."""

    __slots__ = ()

    kXaxis = 0
    kYaxis = 1
    kZaxis = 2
    kWaxis = 3

    def __add__(self, other):
        return type(self)(self.x + other[0], self.y + other[1], self.z + other[2])

    __radd__ = __add__

    def __sub__(self, other):
        return type(self)(self.x - other[0], self.y - other[1], self.z - other[2])

    def __rsub__(self, other):
        return type(self)(other[0] - self.x, other[1] - self.y, other[2] - self.z)

    def __neg__(self):
        return type(self)(-self.x, -self.y, -self.z)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return type(self)(self.x * other, self.y * other, self.z * other)
        if isinstance(other, _MatrixBase):
            return type(self)(
                self.x * other.getElement(0, 0) + self.y * other.getElement(1, 0) + self.z * other.getElement(2, 0),
                self.x * other.getElement(0, 1) + self.y * other.getElement(1, 1) + self.z * other.getElement(2, 1),
                self.x * other.getElement(0, 2) + self.y * other.getElement(1, 2) + self.z * other.getElement(2, 2),
            )
        if isinstance(other, MQuaternion):
            return self.rotateBy(other)
        if isinstance(other, _Triple):
            return self.x * other.x + self.y * other.y + self.z * other.z
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return type(self)(self.x * other, self.y * other, self.z * other)
        return NotImplemented

    def transformAsNormal(self, matrix):
        """A normal takes the inverse transpose of the matrix, without its translation."""
        return self * matrix.inverse().transpose()

    def __imul__(self, other):
        result = self * other
        if not isinstance(result, _Triple):
            return NotImplemented
        self.x, self.y, self.z = result.x, result.y, result.z
        return self

    def __truediv__(self, other):
        return type(self)(self.x / other, self.y / other, self.z / other)

    def __xor__(self, other):
        return type(self)(
            self.y * other[2] - self.z * other[1],
            self.z * other[0] - self.x * other[2],
            self.x * other[1] - self.y * other[0],
        )

    def length(self):
        return _math.sqrt(self.x * self.x + self.y * self.y + self.z * self.z)

    def normal(self):
        length = self.length()
        return type(self)(self.x / length, self.y / length, self.z / length) if length else type(self)()

    def normalize(self):
        length = self.length()
        if length:
            self.x, self.y, self.z = self.x / length, self.y / length, self.z / length
        return self

    def angle(self, other):
        a = self.normal()
        b = other.normal()
        return _math.acos(max(-1.0, min(1.0, a * b)))

    def isEquivalent(self, other, tolerance=1e-10):
        return abs(self.x - other[0]) <= tolerance and abs(self.y - other[1]) <= tolerance and abs(self.z - other[2]) <= tolerance

    def isParallel(self, other, tolerance=1e-10):
        """Two directions are parallel when their unit vectors agree, in either sign."""
        a = self.normal()
        b = MVector(other).normal()
        return abs(abs(a * b) - 1.0) <= tolerance

    def rotateTo(self, other):
        """The quaternion that rotates this direction onto the other one."""
        return MQuaternion(self, MVector(other))

    def rotateBy(self, other):
        q = other if isinstance(other, MQuaternion) else MQuaternion(other)
        return q.rotateVector(self)

    def get(self, pointer):
        _put(pointer, self.x, self.y, self.z)

    def set(self, x, y=None, z=None):
        if y is None and z is None:
            x, y, z = x[0], x[1], x[2]
        self.x, self.y, self.z = self._conv(x), self._conv(y), self._conv(z)
        return self

    @staticmethod
    def className():
        return "MVector"


class MFloatVector(MVector):
    __slots__ = ()
    _conv = staticmethod(_f32)

    def isParallel(self, other, tolerance=1e-5):
        """True when the cross product is within tolerance of zero, as the kit's float vector defines it."""
        return (self ^ other).length() <= tolerance


class MPoint:
    _conv = float
    __slots__ = ("x", "y", "z", "w")

    def __init__(self, *args):
        c = self._conv
        if not args:
            self.x = self.y = self.z = self.w = c(0.0)
        elif len(args) == 1:
            values = list(args[0])
            if len(values) < 3:
                values += [0.0] * (3 - len(values))
            self.x, self.y, self.z = c(values[0]), c(values[1]), c(values[2])
            self.w = c(values[3]) if len(values) > 3 else c(1.0)
        elif len(args) in (3, 4):
            self.x, self.y, self.z = c(args[0]), c(args[1]), c(args[2])
            self.w = c(args[3]) if len(args) == 4 else c(1.0)
        else:
            _fail("Too many arguments")

    def __len__(self):
        return 4

    def __getitem__(self, index):
        return (self.x, self.y, self.z, self.w)[index]

    def __setitem__(self, index, value):
        setattr(self, "xyzw"[index], self._conv(value))

    def __iter__(self):
        return iter((self.x, self.y, self.z, self.w))

    def __eq__(self, other):
        try:
            return self.x == other.x and self.y == other.y and self.z == other.z and self.w == other.w
        except AttributeError:
            return NotImplemented

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    __hash__ = None

    def __add__(self, other):
        return type(self)(self.x + other[0], self.y + other[1], self.z + other[2], self.w)

    __radd__ = __add__

    def __sub__(self, other):
        return type(self)(self.x - other[0], self.y - other[1], self.z - other[2], self.w)

    def __rsub__(self, other):
        return type(self)(other[0] - self.x, other[1] - self.y, other[2] - self.z, self.w)

    def __neg__(self):
        return type(self)(-self.x, -self.y, -self.z, self.w)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return type(self)(self.x * other, self.y * other, self.z * other, self.w)
        if isinstance(other, _MatrixBase):
            return type(self)(
                self.x * other.getElement(0, 0) + self.y * other.getElement(1, 0) + self.z * other.getElement(2, 0) + self.w * other.getElement(3, 0),
                self.x * other.getElement(0, 1) + self.y * other.getElement(1, 1) + self.z * other.getElement(2, 1) + self.w * other.getElement(3, 1),
                self.x * other.getElement(0, 2) + self.y * other.getElement(1, 2) + self.z * other.getElement(2, 2) + self.w * other.getElement(3, 2),
                self.x * other.getElement(0, 3) + self.y * other.getElement(1, 3) + self.z * other.getElement(2, 3) + self.w * other.getElement(3, 3),
            )
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self * other
        return NotImplemented

    def __imul__(self, other):
        result = self * other
        if not isinstance(result, MPoint):
            return NotImplemented
        self.x, self.y, self.z, self.w = result.x, result.y, result.z, result.w
        return self

    def __truediv__(self, other):
        return type(self)(self.x / other, self.y / other, self.z / other, self.w)

    def distanceTo(self, other):
        return _math.sqrt((self.x - other[0]) ** 2 + (self.y - other[1]) ** 2 + (self.z - other[2]) ** 2)

    def cartesianize(self):
        if self.w not in (0.0, 1.0):
            self.x, self.y, self.z = self.x / self.w, self.y / self.w, self.z / self.w
            self.w = 1.0
        return self

    def rationalize(self):
        """Divides x, y and z by w, keeping w: the rational form the reference interpolates in."""
        if abs(self.w) > 1e-12:
            self.x = self._conv(self.x / self.w)
            self.y = self._conv(self.y / self.w)
            self.z = self._conv(self.z / self.w)
        return self

    def homogenize(self):
        """Multiplies x, y and z by w: the inverse of rationalize."""
        self.x = self._conv(self.x * self.w)
        self.y = self._conv(self.y * self.w)
        self.z = self._conv(self.z * self.w)
        return self

    def isEquivalent(self, other, tolerance=1e-10):
        return self.distanceTo(other) <= tolerance and abs(self.w - other[3]) <= tolerance

    def get(self, pointer):
        _put(pointer, self.x, self.y, self.z, self.w)

    def set(self, x, y=None, z=None, w=None):
        if y is None and z is None:
            values = list(x)
            x, y, z = values[0], values[1], values[2]
            w = values[3] if len(values) > 3 else w
        self.x, self.y, self.z = self._conv(x), self._conv(y), self._conv(z)
        self.w = self._conv(1.0 if w is None else w)
        return self

    @staticmethod
    def className():
        return "MPoint"

    def __str__(self):
        return "(%s, %s, %s, %s)" % (_num(self.x), _num(self.y), _num(self.z), _num(self.w))

    def __repr__(self):
        return "aztek.OpenAztek.%s(%s, %s, %s, %s)" % (type(self).__name__, _num(self.x), _num(self.y), _num(self.z), _num(self.w))


class MFloatPoint(MPoint):
    __slots__ = ()
    _conv = staticmethod(_f32)

    def setCast(self, value):
        """Copies a point, a vector or a four-number sequence into this point, as the C++ casts do."""
        if hasattr(value, "w"):
            self.x, self.y, self.z, self.w = self._conv(value.x), self._conv(value.y), self._conv(value.z), self._conv(value.w)
        elif all(hasattr(value, part) for part in ("x", "y", "z")):
            self.x, self.y, self.z = self._conv(value.x), self._conv(value.y), self._conv(value.z)
            self.w = self._conv(1.0)
        else:
            numbers = list(value)
            if len(numbers) not in (3, 4):
                _fail("(kInvalidParameter): A point needs three or four numbers")
            self.x, self.y, self.z = (self._conv(numbers[i]) for i in range(3))
            self.w = self._conv(numbers[3]) if len(numbers) == 4 else self._conv(1.0)
        return None

    def isEquivalent(self, other, tolerance=1e-5):
        return self.distanceTo(other) <= tolerance and abs(self.w - other[3]) <= tolerance


class MColor:
    _conv = float
    __slots__ = ("r", "g", "b", "a")

    kRGB = 0
    kHSV = 1
    kCMY = 2
    kCMYK = 3

    def __init__(self, *args):
        c = self._conv
        if not args:
            self.r = self.g = self.b = c(0.0)
            self.a = c(1.0)
        elif len(args) == 1:
            values = list(args[0])
            if len(values) < 3:
                values += [0.0] * (3 - len(values))
            self.r, self.g, self.b = c(values[0]), c(values[1]), c(values[2])
            self.a = c(values[3]) if len(values) > 3 else c(1.0)
        elif len(args) in (3, 4):
            self.r, self.g, self.b = c(args[0]), c(args[1]), c(args[2])
            self.a = c(args[3]) if len(args) == 4 else c(1.0)
        else:
            _fail("Too many arguments")

    def __len__(self):
        return 4

    def __getitem__(self, index):
        return (self.r, self.g, self.b, self.a)[index]

    def __setitem__(self, index, value):
        setattr(self, "rgba"[index], self._conv(value))

    def __iter__(self):
        return iter((self.r, self.g, self.b, self.a))

    def __eq__(self, other):
        try:
            return self.r == other.r and self.g == other.g and self.b == other.b and self.a == other.a
        except AttributeError:
            return NotImplemented

    def __ne__(self, other):
        result = self.__eq__(other)
        return result if result is NotImplemented else not result

    __hash__ = None

    def __add__(self, other):
        return type(self)(self.r + other[0], self.g + other[1], self.b + other[2], self.a + other[3])

    __radd__ = __add__

    def __sub__(self, other):
        return type(self)(self.r - other[0], self.g - other[1], self.b - other[2], self.a - other[3])

    def __mul__(self, other):
        if isinstance(other, MColor):
            return type(self)(self.r * other.r, self.g * other.g, self.b * other.b, self.a * other.a)
        return type(self)(self.r * other, self.g * other, self.b * other, self.a * other)

    def __rmul__(self, other):
        return self * other

    def __truediv__(self, other):
        return type(self)(self.r / other, self.g / other, self.b / other, self.a / other)

    def get(self, pointer):
        _put(pointer, self.r, self.g, self.b, self.a)

    def set(self, model, a, b, c, d=None):
        model = int(model)
        if model == self.kRGB:
            self.r, self.g, self.b = self._conv(a), self._conv(b), self._conv(c)
            self.a = self._conv(1.0 if d is None else d)
        elif model == self.kHSV:
            hue = float(a) % 360.0 / 60.0
            s, v = float(b), float(c)
            chunk = int(hue) % 6
            f = hue - int(hue)
            p = v * (1.0 - s)
            q = v * (1.0 - s * f)
            t = v * (1.0 - s * (1.0 - f))
            self.r, self.g, self.b = {
                0: (v, t, p), 1: (q, v, p), 2: (p, v, t),
                3: (p, q, v), 4: (t, p, v), 5: (v, p, q),
            }[chunk]
            self.a = self._conv(1.0 if d is None else d)
        elif model == self.kCMY:
            self.r, self.g, self.b = 1.0 - float(a), 1.0 - float(b), 1.0 - float(c)
            self.a = self._conv(1.0 if d is None else d)
        elif model == self.kCMYK:
            k = 0.0 if d is None else float(d)
            self.r, self.g, self.b = (1.0 - float(a)) * (1.0 - k), (1.0 - float(b)) * (1.0 - k), (1.0 - float(c)) * (1.0 - k)
            self.a = self._conv(0.0)
        return True

    @staticmethod
    def className():
        return "MColor"

    def __str__(self):
        return "(%s, %s, %s, %s)" % (_num(self.r), _num(self.g), _num(self.b), _num(self.a))

    def __repr__(self):
        return "aztek.OpenAztek.%s(%s, %s, %s, %s)" % (type(self).__name__, _num(self.r), _num(self.g), _num(self.b), _num(self.a))


class _Row:
    __slots__ = ("_matrix", "_row")

    def __init__(self, matrix, row):
        self._matrix = matrix
        self._row = row

    def __getitem__(self, column):
        return self._matrix.getElement(self._row, column)

    def __setitem__(self, column, value):
        self._matrix.setElement(self._row, column, value)

    def __iter__(self):
        return iter(self._matrix.getElement(self._row, c) for c in range(4))

    def __len__(self):
        return 4


def _minor3(m, r0, r1, r2, c0, c1, c2):
    """The determinant of the 3x3 submatrix of the flat 4x4 `m` at the given rows and columns."""
    return (
        m[r0 * 4 + c0] * (m[r1 * 4 + c1] * m[r2 * 4 + c2] - m[r1 * 4 + c2] * m[r2 * 4 + c1])
        - m[r0 * 4 + c1] * (m[r1 * 4 + c0] * m[r2 * 4 + c2] - m[r1 * 4 + c2] * m[r2 * 4 + c0])
        + m[r0 * 4 + c2] * (m[r1 * 4 + c0] * m[r2 * 4 + c1] - m[r1 * 4 + c1] * m[r2 * 4 + c0])
    )


def _matrix_adjoint(m):
    """The flat transpose of the cofactor matrix: `det * inverse`, without dividing by the determinant."""
    out = [0.0] * 16
    for r in range(4):
        rows = [i for i in range(4) if i != r]
        for c in range(4):
            columns = [i for i in range(4) if i != c]
            value = _minor3(m, rows[0], rows[1], rows[2], columns[0], columns[1], columns[2])
            out[c * 4 + r] = -value if (r + c) % 2 else value
    return out


def _matrix_det4x4(m):
    """The determinant of the flat 4x4, expanded along its first row."""
    total = 0.0
    for c in range(4):
        columns = [i for i in range(4) if i != c]
        value = m[c] * _minor3(m, 1, 2, 3, columns[0], columns[1], columns[2])
        total += -value if c % 2 else value
    return total


def _matrix_homogenize(m):
    """Each row divided by its w column, when that column is not zero."""
    out = [0.0] * 16
    for r in range(4):
        w = m[r * 4 + 3]
        for c in range(4):
            out[r * 4 + c] = m[r * 4 + c] / w if abs(w) > 1e-12 else m[r * 4 + c]
    return out


class _MatrixBase:
    __slots__ = ("_m",)
    _conv = float
    kTolerance = 1e-10

    def __init__(self, src=None):
        c = self._conv
        if src is None:
            self._m = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        elif isinstance(src, _MatrixBase):
            self._m = [c(x) for x in src._m]
        else:
            values = list(src)
            if len(values) == 4 and not isinstance(values[0], (int, float)):
                values = [x for row in values for x in row]
            if len(values) != 16:
                _fail("Matrix needs 16 values")
            self._m = [c(x) for x in values]

    def __len__(self):
        return 4

    def __iter__(self):
        return iter(self._m)

    def __getitem__(self, row):
        if not 0 <= row < 4:
            raise IndexError("matrix row out of range")
        return _Row(self, row)

    def __setitem__(self, row, values):
        """A flat element set when the index is a number and the value a scalar, else a whole row."""
        if isinstance(row, int) and isinstance(values, (int, float)) and not isinstance(values, bool):
            if not 0 <= row < 16:
                raise IndexError("matrix element out of range")
            self._m[row] = self._conv(values)
            return
        if not isinstance(row, int) or not 0 <= row < 4:
            raise IndexError("matrix row out of range")
        for column, value in enumerate(values):
            self.setElement(row, column, value)

    def __call__(self, row, column):
        return self.getElement(row, column)

    def getElement(self, row, column):
        return self._m[row * 4 + column]

    def setElement(self, row, column, value):
        self._m[row * 4 + column] = self._conv(value)
        return self

    def get(self, pointer):
        _put(pointer, *self._m)

    def setToIdentity(self):
        self._m = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
        return self

    def transpose(self):
        return type(self)([self.getElement(c, r) for r in range(4) for c in range(4)])

    def inverse(self):
        a = [[self._m[r * 4 + c] for c in range(4)] + [1.0 if r == c else 0.0 for c in range(4)] for r in range(4)]
        for i in range(4):
            pivot = max(range(i, 4), key=lambda r: abs(a[r][i]))
            if abs(a[pivot][i]) < 1e-12:
                _fail("Matrix is singular")
            if pivot != i:
                a[i], a[pivot] = a[pivot], a[i]
            d = a[i][i]
            a[i] = [x / d for x in a[i]]
            for r in range(4):
                if r != i:
                    f = a[r][i]
                    a[r] = [x - f * y for x, y in zip(a[r], a[i])]
        return type(self)([a[r][c + 4] for r in range(4) for c in range(4)])

    def __mul__(self, other):
        if isinstance(other, _MatrixBase):
            return type(self)([sum(self.getElement(r, k) * other.getElement(k, c) for k in range(4)) for r in range(4) for c in range(4)])
        if isinstance(other, MVector):
            return MVector(
                sum(self.getElement(r, c) * other[c] for c in range(4)) for r in range(3)
            )
        return NotImplemented

    def __eq__(self, other):
        return isinstance(other, _MatrixBase) and self._m == other._m

    def __ne__(self, other):
        return not self == other

    __hash__ = None

    def isEquivalent(self, other, tolerance=None):
        if not isinstance(other, _MatrixBase):
            return False
        tolerance = self.kTolerance if tolerance is None else tolerance
        return all(abs(a - b) <= tolerance for a, b in zip(self._m, other._m))

    def className(self):
        return type(self).__name__

    def __repr__(self):
        return "aztek.OpenAztek.%s(%s)" % (type(self).__name__, self._m)


class MMatrix(_MatrixBase):
    __slots__ = ()

    def setToProduct(self, left, right):
        """This matrix is set to `left * right`, the reference's in-place product, and returns itself."""
        first, second = type(self)(left), type(self)(right)
        self._m = [self._conv(sum(first._m[r * 4 + k] * second._m[k * 4 + c] for k in range(4))) for r in range(4) for c in range(4)]
        return self

    def adjoint(self):
        return type(self)(_matrix_adjoint(self._m))

    def det4x4(self):
        return self._conv(_matrix_det4x4(self._m))

    def det3x3(self):
        return self._conv(_minor3(self._m, 0, 1, 2, 0, 1, 2))

    def homogenize(self):
        return type(self)(_matrix_homogenize(self._m))

    def isSingular(self):
        """True when the matrix has no inverse: its determinant is within the reference's epsilon of zero."""
        return abs(self.det4x4()) < 1e-12


class MFloatMatrix(_MatrixBase):
    __slots__ = ()
    _conv = staticmethod(_f32)
    kTolerance = 1e-5

    def setToProduct(self, left, right):
        """This matrix is set to `left * right`, the reference's in-place product, and returns itself."""
        first, second = type(self)(left), type(self)(right)
        self._m = [self._conv(sum(first._m[r * 4 + k] * second._m[k * 4 + c] for k in range(4))) for r in range(4) for c in range(4)]
        return self

    def adjoint(self):
        return type(self)([self._conv(v) for v in _matrix_adjoint(self._m)])

    def det4x4(self):
        return self._conv(_matrix_det4x4(self._m))

    def det3x3(self):
        return self._conv(_minor3(self._m, 0, 1, 2, 0, 1, 2))

    def homogenize(self):
        return type(self)([self._conv(v) for v in _matrix_homogenize(self._m)])

    def isSingular(self):
        return abs(self.det4x4()) < 1e-12


MMatrix.kIdentity = MMatrix()
MFloatMatrix.kIdentity = MFloatMatrix()


class _Array(list):
    """A 1.0 array: a list that keeps its item type and walks itself by position."""

    _item = staticmethod(lambda x: x)
    _blank = staticmethod(lambda: 0)
    # The C++ kit's ArrayOf default; the colour and matrix arrays keep their own.
    _increment = 1
    _increment_floor = 1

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
            list.extend(self, [self._blank() for _ in range(args[0])])
        else:
            list.extend(self, [self._item(x) for x in args[0]])

    @classmethod
    def className(cls):
        return cls.__name__

    def length(self):
        return len(self)

    def set(self, value, index):
        self[index] = value
        return None

    def get(self, pointer):
        _put(pointer, *self)
        return None

    def clear(self):
        list.clear(self)
        return None

    def append(self, value):
        list.append(self, self._item(value))
        return None

    def insert(self, value, index):
        list.insert(self, index, self._item(value))
        return None

    def remove(self, index):
        del self[index]
        return None

    def setSizeIncrement(self, increment):
        self._inc = max(int(increment), int(type(self)._increment_floor))
        return None

    def sizeIncrement(self):
        return self._inc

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
            list.extend(self, [self._blank() for _ in range(length - len(self))])
        return self

    def __setitem__(self, index, value):
        if isinstance(index, slice):
            list.__setitem__(self, index, [self._item(v) for v in value])
        else:
            list.__setitem__(self, index, self._item(value))

    def __getitem__(self, index):
        result = list.__getitem__(self, index)
        return type(self)(result) if isinstance(index, slice) else result

    def begin(self):
        return _ArrayCursor(self)

    def cbegin(self):
        return self.begin()

    def end(self):
        return _ArrayCursor(self, True)

    def cend(self):
        return self.end()


class _ArrayCursor:
    __slots__ = ("_array", "_at")

    def __init__(self, array, done=False):
        self._array = array
        self._at = len(array) if done else 0

    def __iter__(self):
        return self

    def __next__(self):
        if self._at >= len(self._array):
            raise StopIteration
        value = self._array[self._at]
        self._at += 1
        return value

    def __eq__(self, other):
        return isinstance(other, _ArrayCursor) and self._array is other._array and self._at == other._at

    def __ne__(self, other):
        return not self == other


class MVectorArray(_Array):
    """A run of 1.0 vectors: the reference's construction, mutation and walk spellings."""

    _item = staticmethod(lambda x: MVector(x))
    _blank = staticmethod(MVector)


class MFloatVectorArray(_Array):
    """A run of 1.0 single-precision vectors."""

    _item = staticmethod(lambda x: MFloatVector(x))
    _blank = staticmethod(MFloatVector)


class MPointArray(_Array):
    """A run of 1.0 points; a grown array fills with the origin, as the reference's does."""

    _item = staticmethod(lambda x: MPoint(x))
    _blank = staticmethod(lambda: MPoint(0.0, 0.0, 0.0, 1.0))

    def set(self, element, index, *rest):
        if isinstance(element, (int, float)) and not isinstance(element, bool) and rest:
            # set (unsigned int index, double x, double y, double z=0, double w=1)
            _Array.set(self, self._item((index,) + rest), int(element))
            return None
        return _Array.set(self, self._item(element), index)

    def append(self, element, y=None, z=None, w=None):
        if y is not None:
            # append (double x, double y, double z=0, double w=1)
            element = (element, y, 0.0 if z is None else z, 1.0 if w is None else w)
        list.append(self, self._item(element))
        return None


class MFloatPointArray(_Array):
    """A run of 1.0 single-precision points; a grown array fills with the origin."""

    _item = staticmethod(lambda x: MFloatPoint(x))
    _blank = staticmethod(lambda: MFloatPoint(0.0, 0.0, 0.0, 1.0))

    def set(self, element, index, *rest):
        if isinstance(element, (int, float)) and not isinstance(element, bool) and rest:
            # set (unsigned int index, float x, float y, float z=0, float w=1)
            _Array.set(self, self._item((index,) + rest), int(element))
            return None
        return _Array.set(self, self._item(element), index)

    def append(self, element, y=None, z=None, w=None):
        if y is not None:
            # append (float x, float y, float z=0, float w=1)
            element = (element, y, 0.0 if z is None else z, 1.0 if w is None else w)
        list.append(self, self._item(element))
        return None


class MMatrixArray(_Array):
    """A run of 1.0 matrices, with the reference's own default growth increment."""

    _item = staticmethod(lambda x: MMatrix(x))
    _blank = staticmethod(MMatrix)
    # The kit keeps its own increment here rather than the ArrayOf default.
    _increment = 8
    _increment_floor = 0


class MColorArray(_Array):
    """A run of 1.0 colours, with the reference's element, row and RGBA mutation spellings."""

    _item = staticmethod(lambda x: MColor(x))
    _blank = staticmethod(MColor)
    # The kit keeps its own increment here rather than the ArrayOf default.
    _increment = 8
    _increment_floor = 0

    def set(self, element, index, *rest):
        if isinstance(element, int) and not isinstance(element, bool) and rest:
            # set (unsigned int index, float r, float g, float b, float a=1)
            _Array.set(self, self._item((index,) + rest), int(element))
            return None
        if isinstance(element, (list, tuple)) and element and isinstance(element[0], (list, tuple)):
            # set (float elements[][4], unsigned int size): resize, then fill from the rows given
            size = int(index)
            rows = [self._item(row) for row in list(element)[:size]]
            list.__setitem__(self, slice(None), rows + [self._blank() for _ in range(size - len(rows))])
            return None
        return _Array.set(self, self._item(element), index)

    def append(self, element, g=None, b=None, a=1.0):
        if g is not None:
            # append (float r, float g, float b, float a=1)
            element = (element, g, b, a)
        list.append(self, self._item(element))
        return None
