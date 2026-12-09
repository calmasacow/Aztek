# Private value implementations for Python API 1.0. Loaded before om1.py, so the 1.0 classes can be built on
# these without importing aztek.OpenAztek. This is the pilot's private core for the value and unit classes:
# no scene access, no 2.0 public module.
from json import loads as _json_loads
import math as _math
import struct as _struct


def _f32(x):
    return _struct.unpack("f", _struct.pack("f", x))[0]


def _fail(status="kInvalidParameter", message="Object is incompatible with this method"):
    text = "(%s): %s" % (status, message)
    # openMayaPref -errlog: the host writes it, with where it came from, when the log is on.
    try:
        import _aztek

        if _aztek.api_errlog():
            import traceback

            _aztek.api_error(text, "".join(traceback.format_stack(limit=6)[:-1]))
    except Exception:
        pass
    raise RuntimeError(text)


def _num(x):
    return "%.6g" % x

class MAngle:
    kInvalid = 0
    kRadians = 1
    kDegrees = 2
    kAngMinutes = 3
    kAngSeconds = 4
    kLast = 5
    _ui = 2
    _internal = 1
    _to_rad = {1: 1.0, 2: _math.pi / 180.0, 3: _math.pi / 10800.0, 4: _math.pi / 648000.0}

    def __init__(self, value=0.0, unit=1):
        if isinstance(value, MAngle):
            self._value, self._unit = value._value, value._unit
        else:
            self._value, self._unit = float(value), unit

    def value(self):
        return self._value

    def unit(self):
        return self._unit

    def setValue(self, value):
        self._value = float(value)
        return None

    def setUnit(self, unit):
        if unit not in (MAngle.kRadians, MAngle.kDegrees, MAngle.kAngMinutes, MAngle.kAngSeconds):
            _fail(message="Unknown angle unit")
        self._unit = unit
        return None

    def assign(self, other):
        if not isinstance(other, MAngle):
            _fail(message="assign needs an MAngle")
        self._value, self._unit = other._value, other._unit
        return None

    def asUnits(self, unit):
        return self._value * self._to_rad[self._unit] / self._to_rad[unit]

    def asRadians(self):
        return self.asUnits(1)

    def asDegrees(self):
        return self.asUnits(2)

    def asAngMinutes(self):
        return self.asUnits(3)

    def asAngSeconds(self):
        return self.asUnits(4)

    @staticmethod
    def uiUnit():
        import _aztek

        name = _json_loads(_aztek.call("currentUnit", "[]", '{"query": true, "queried": ["angle"]}'))
        return {"deg": MAngle.kDegrees, "rad": MAngle.kRadians, "min": MAngle.kAngMinutes, "sec": MAngle.kAngSeconds}.get(name, MAngle.kDegrees)

    @staticmethod
    def setUIUnit(unit):
        import _aztek

        name = {MAngle.kDegrees: "deg", MAngle.kRadians: "rad", MAngle.kAngMinutes: "min", MAngle.kAngSeconds: "sec"}[unit]
        _aztek.call("currentUnit", "[]", '{"angle": "%s"}' % name)

    @staticmethod
    def internalUnit():
        return MAngle._internal

    @staticmethod
    def setInternalUnit(unit):
        if unit not in (MAngle.kRadians, MAngle.kDegrees, MAngle.kAngMinutes, MAngle.kAngSeconds):
            _fail(message="Unknown angle unit")
        MAngle._internal = unit
        return None

    @staticmethod
    def internalToUI(v):
        return v * MAngle._to_rad[MAngle._internal] / MAngle._to_rad[MAngle.uiUnit()]

    @staticmethod
    def uiToInternal(v):
        return v * MAngle._to_rad[MAngle.uiUnit()] / MAngle._to_rad[MAngle._internal]

    def __repr__(self):
        return "aztek.OpenAztek.MAngle(%s, %d)" % (_num(self._value), self._unit)


def _angle_as(self, otherUnit, status=None):
    """The reference's `as`, which is not a Python identifier; it goes on the class under its own name."""
    return self.asUnits(otherUnit)


setattr(MAngle, "as", _angle_as)


class MDistance:
    kInvalid = 0
    kInches = 1
    kFeet = 2
    kYards = 3
    kMiles = 4
    kMillimeters = 5
    kCentimeters = 6
    _UNIT_NAMES = {"in": 1, "ft": 2, "yd": 3, "mi": 4, "mm": 5, "cm": 6, "km": 7, "m": 8}
    kKilometers = 7
    kMeters = 8
    kLast = 9
    _ui = 6
    _to_cm = {1: 2.54, 2: 30.48, 3: 91.44, 4: 160934.4, 5: 0.1, 6: 1.0, 7: 100000.0, 8: 100.0}

    _internal = 6

    def __init__(self, value=0.0, unit=6):
        if isinstance(value, MDistance):
            self._value, self._unit = value._value, value._unit
        else:
            self._value, self._unit = float(value), int(unit)

    @property
    def value(self):
        return self._value

    @value.setter
    def value(self, v):
        self._value = float(v)

    @property
    def unit(self):
        return self._unit

    @unit.setter
    def unit(self, u):
        self._unit = int(u)

    def asUnits(self, unit):
        if unit not in self._to_cm:
            _fail(message="Invalid linear unit")
        if self._unit not in self._to_cm:
            _fail(message="Invalid linear unit")
        return self._value * self._to_cm[self._unit] / self._to_cm[unit]

    def asInches(self):
        return self.asUnits(1)

    def asFeet(self):
        return self.asUnits(2)

    def asYards(self):
        return self.asUnits(3)

    def asMiles(self):
        return self.asUnits(4)

    def asMillimeters(self):
        return self.asUnits(5)

    def asCentimeters(self):
        return self.asUnits(6)

    def asKilometers(self):
        return self.asUnits(7)

    def asMeters(self):
        return self.asUnits(8)

    @staticmethod
    def uiUnit():
        import _aztek

        name = _json_loads(_aztek.call("currentUnit", "[]", '{"query": true, "queried": ["linear"]}'))
        return MDistance._UNIT_NAMES.get(name, MDistance.kCentimeters)

    @staticmethod
    def setUIUnit(unit):
        import _aztek

        name = next(n for n, u in MDistance._UNIT_NAMES.items() if u == unit)
        _aztek.call("currentUnit", "[]", '{"linear": "%s"}' % name)

    @staticmethod
    def internalUnit():
        return MDistance._internal

    @staticmethod
    def setInternalUnit(unit):
        if unit not in MDistance._to_cm:
            _fail(message="Invalid linear unit")
        MDistance._internal = int(unit)
        return None

    @staticmethod
    def internalToUI(v):
        return v / MDistance._to_cm[MDistance.uiUnit()] * MDistance._to_cm[MDistance._internal]

    @staticmethod
    def uiToInternal(v):
        return v * MDistance._to_cm[MDistance.uiUnit()] / MDistance._to_cm[MDistance._internal]

    def __repr__(self):
        return "aztek.OpenAztek.MDistance(%s, %d)" % (_num(self._value), self._unit)



class MTime:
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
    _seconds = {1: 3600.0, 2: 60.0, 3: 1.0, 4: 0.001}
    _fps = {
        5: 15, 6: 24, 7: 25, 8: 30, 9: 48, 10: 50, 11: 60, 12: 2, 13: 3, 14: 4, 15: 5, 16: 6, 17: 8, 18: 10, 19: 12, 20: 16,
        21: 20, 22: 40, 23: 75, 24: 80, 25: 100, 26: 120, 27: 125, 28: 150, 29: 200, 30: 240, 31: 250, 32: 300, 33: 375,
        34: 400, 35: 500, 36: 600, 37: 750, 38: 1200, 39: 1500, 40: 2000, 41: 3000, 42: 6000,
    }
    # Units added after the whole-number frame rates: seconds per unit, as the reference defines them.
    _exact = {
        43: 1001.0 / 24000.0, 44: 1001.0 / 30000.0, 45: 1001.0 / 30000.0, 46: 1001.0 / 48000.0,
        47: 1001.0 / 60000.0, 48: 1.0 / 44100.0, 49: 1.0 / 48000.0, 50: 1.0 / 90.0,
        51: 1001.0 / 120000.0, 52: 52.0 / 141120000.0,
    }

    def __init__(self, value=None, unit=None):
        if isinstance(value, MTime):
            self._value, self._unit = float(value.value), value.unit
            return
        if value is None:
            self._value = 1.0
            self._unit = MTime.uiUnit() if unit is None else int(unit)
        else:
            self._value = float(value)
            self._unit = MTime.kFilm if unit is None else int(unit)

    # 1.0 reads these as value() and unit(), 2.0 as value and unit. A number that answers a call keeps both spellings
    # on one field without either one shadowing the other.
    @property
    def value(self):
        return _CallableFloat(self._value)

    @value.setter
    def value(self, v):
        self._value = float(v)

    @property
    def unit(self):
        return _CallableInt(self._unit)

    @unit.setter
    def unit(self, u):
        self._unit = int(u)

    def setValue(self, new_value):
        self._value = float(new_value)
        return None

    def setUnit(self, new_unit):
        unit = int(new_unit)
        if not 1 <= unit < MTime.kLast:
            _fail(status="kInvalidParameter", message="value not in valid range")
        # The time is kept, so the number changes with the unit.
        self._value = self.asUnits(unit)
        self._unit = unit
        return None

    def _as(self, other_unit):
        return self.asUnits(other_unit)

    @classmethod
    def _unit_seconds(cls, unit):
        if unit in cls._seconds:
            return cls._seconds[unit]
        if unit in cls._exact:
            return cls._exact[unit]
        return 1.0 / cls._fps[unit]

    def asUnits(self, unit):
        return self._value * self._unit_seconds(self._unit) / self._unit_seconds(unit)

    def _in(self, o):
        return o.asUnits(self._unit) if isinstance(o, MTime) else float(o)

    def __add__(self, o):
        return MTime(self._value + self._in(o), self._unit)

    __radd__ = __add__

    def __sub__(self, o):
        return MTime(self._value - self._in(o), self._unit)

    def __rsub__(self, o):
        return MTime(self._in(o) - self._value, self._unit)

    def __mul__(self, o):
        return MTime(self._value * o, self._unit)

    __rmul__ = __mul__

    def __truediv__(self, o):
        if isinstance(o, MTime):
            return self._value / o.asUnits(self._unit)
        return MTime(self._value / o, self._unit)

    def __neg__(self):
        return MTime(-self._value, self._unit)

    def __eq__(self, o):
        return isinstance(o, MTime) and abs(self._value - o.asUnits(self._unit)) < 1e-9

    def __ne__(self, o):
        return not self == o

    def __lt__(self, o):
        return self._value < self._in(o) - 1e-9

    def __le__(self, o):
        return self._value <= self._in(o) + 1e-9

    def __gt__(self, o):
        return self._value > self._in(o) + 1e-9

    def __ge__(self, o):
        return self._value >= self._in(o) - 1e-9

    __hash__ = None

    @staticmethod
    def uiUnit():
        if MTime._ui is None:
            MTime._ui = MTime.kFilm
        return MTime._ui

    @staticmethod
    def setUIUnit(unit):
        u = int(unit)
        if not 1 <= u < MTime.kLast:
            _fail(status="kInvalidParameter", message="value not in valid range")
        MTime._ui = u

    @staticmethod
    def ticksPerSecond():
        return 141120000

    def __repr__(self):
        return "aztek.OpenAztek.MTime(%s, %d)" % (_num(self._value), self._unit)


# `as` is a Python keyword, so the name can only be put on the class afterwards.
MTime.as_ = MTime._as
del MTime._as
setattr(MTime, "as", MTime.as_)
del MTime.as_


class _CallableFloat(float):
    """A float that also answers a call, so value and value() read the same field."""

    def __call__(self):
        return float(self)


class _CallableInt(int):
    """An int that also answers a call, so unit and unit() read the same field."""

    def __call__(self):
        return int(self)



class _Array(list):
    """A Python list that keeps its items in one type. remove takes an index, as the reference's arrays do."""

    _item = staticmethod(lambda x: x)
    _blank = staticmethod(lambda: 0)

    def __init__(self, *args):
        list.__init__(self)
        if not args:
            return
        if len(args) == 2:
            list.extend(self, [self._item(args[1]) for _ in range(args[0])])
        elif isinstance(args[0], int):
            list.extend(self, [self._blank() for _ in range(args[0])])
        else:
            list.extend(self, [self._item(x) for x in args[0]])

    def __setitem__(self, i, v):
        if isinstance(i, slice):
            list.__setitem__(self, i, [self._item(x) for x in v])
        else:
            list.__setitem__(self, i, self._item(v))

    def __getitem__(self, i):
        r = list.__getitem__(self, i)
        return type(self)(r) if isinstance(i, slice) else r

    def append(self, v):
        list.append(self, self._item(v))

    def insert(self, *args):
        # The reference's order is (value, index); Python's is (index, value).
        if len(args) == 2 and isinstance(args[1], int) and not isinstance(args[0], int):
            v, i = args
        elif len(args) == 2 and isinstance(args[0], int) and not isinstance(args[1], int):
            i, v = args
        else:
            v, i = args
        list.insert(self, i, self._item(v))

    def extend(self, seq):
        list.extend(self, [self._item(x) for x in seq])

    def remove(self, i):
        del self[i]

    def copy(self, src=None):
        if src is None:
            return type(self)(self)
        self[:] = list(src)
        return self

    # A position pair like the reference's begin/end: the iterator is the walk, and the end is one past the last
    # value, so two positions compare equal when they point at the same place in the same array.
    def begin(self):
        return _PositionIterator(self, 0)

    def cbegin(self):
        return self.begin()

    def end(self):
        return _PositionIterator(self, len(self))

    def cend(self):
        return self.end()

    def setLength(self, n):
        have = len(self)
        if n < have:
            del self[n:]
        else:
            list.extend(self, [self._blank() for _ in range(n - have)])
        return self

    def __str__(self):
        return "[%s]" % ", ".join(str(x) for x in self)

    def __repr__(self):
        return "aztek.OpenAztek.%s([%s])" % (type(self).__name__, ", ".join(repr(x) for x in self))

    @property
    def sizeIncrement(self):
        return 0

    @sizeIncrement.setter
    def sizeIncrement(self, v):
        pass



class MTimeArray(_Array):
    _item = staticmethod(lambda x: MTime(x))
    _blank = staticmethod(MTime)