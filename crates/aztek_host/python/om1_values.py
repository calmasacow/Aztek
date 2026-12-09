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


class MTimeArray(list):
    """The 1.0 time array: a list that keeps its items as MTime and walks them by position."""

    def __init__(self, *args):
        list.__init__(self)
        if not args:
            return
        if len(args) == 2:
            list.extend(self, [MTime(args[1]) for _ in range(int(args[0]))])
        elif isinstance(args[0], int):
            list.extend(self, [MTime() for _ in range(args[0])])
        else:
            list.extend(self, [MTime(value) for value in args[0]])

    def length(self):
        return len(self)

    def set(self, value, index):
        self[index] = value

    def get(self, pointer):
        _put(pointer, *self)

    def clear(self):
        list.clear(self)
        return None

    def append(self, value):
        list.append(self, MTime(value))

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
