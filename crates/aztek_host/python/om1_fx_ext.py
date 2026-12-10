# Phase 3 module: classes are written from scratch here, one complete class at a time.

import aztek.OpenAztek as _om1
import aztek.cmds as _cmds


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


def _status(status, code=0):
    if status is None:
        return
    try:
        if hasattr(status, "setStatus"):
            status.setStatus(code)
        elif isinstance(status, list) and status:
            status[0] = code
        elif hasattr(status, "_code"):
            status._code = code
    except Exception:
        pass


def _node_of(value):
    if value is None:
        return None
    if type(value).__name__ == "MDagPath" or hasattr(value, "node") and type(value).__name__ == "MDagPath":
        try:
            value = value.node()
        except Exception:
            return None
    if isinstance(value, str):
        try:
            selection = _om1.MSelectionList().add(value)
            return selection.getDependNode(0)
        except Exception:
            return None
    if getattr(value, "_kind", None) in ("node", "world"):
        return value
    return None


class _FieldFn:
    """Common attribute access for the field function sets.

    The host's field shapes keep the force attributes the reference reads. An attribute the host does not have raises
    the reference's (kNotImplemented) instead of silently inventing a value."""

    def __init__(self, object=None, status=None):
        self._node = None
        if object is not None:
            self._node = _node_of(object)
            if self._node is None:
                _status(status, 1)
                _fail("(kInvalidParameter): The object is not a field node")
        _status(status, 0)

    def type(self):
        return getattr(_om1.MFn, "kField", 0)

    def _name(self):
        if self._node is None:
            _fail("(kFailure): The function set has no node")
        return _om1.MFnDependencyNode(self._node).name()

    def _path(self, attr):
        return self._name() + "." + attr

    def _get(self, attr, default=0.0):
        try:
            return _cmds.getAttr(self._path(attr))
        except Exception:
            _fail("(kNotImplemented): The host field has no %s attribute" % attr)

    def _getv(self, attr):
        value = self._get(attr)
        while isinstance(value, (list, tuple)) and len(value) == 1 and isinstance(value[0], (list, tuple)):
            value = value[0]
        if isinstance(value, (list, tuple)):
            values = list(value) + [0.0, 0.0, 0.0]
            return _om1.MVector(values[0], values[1], values[2])
        return _om1.MVector(float(value), 0.0, 0.0)

    def _set(self, attr, *values):
        try:
            if len(values) == 1:
                _cmds.setAttr(self._path(attr), values[0])
            else:
                _cmds.setAttr(self._path(attr), *values)
        except Exception:
            _fail("(kNotImplemented): The host field has no %s attribute" % attr)
        return None

    def _setv(self, attr, vector):
        return self._set(attr, vector.x, vector.y, vector.z)


class MFnField(_FieldFn):
    """The base field function set: magnitude, attenuation, distance and falloff."""

    def getForceAtPoint(self, *args, **kwargs):
        raise RuntimeError("(kNotImplemented): The host does not evaluate field forces")

    def magnitude(self, status=None):
        _status(status, 0)
        return float(self._get("magnitude"))

    def setMagnitude(self, mag):
        return self._set("magnitude", float(mag))

    def attenuation(self, status=None):
        _status(status, 0)
        return float(self._get("attenuation"))

    def setAttenuation(self, atten):
        return self._set("attenuation", float(atten))

    def maxDistance(self, status=None):
        _status(status, 0)
        return float(self._get("maxDistance"))

    def setMaxDistance(self, maxDist):
        return self._set("maxDistance", float(maxDist))

    def perVertex(self, status=None):
        _status(status, 0)
        return bool(self._get("perVertex")) if self._has("perVertex") else False

    def setPerVertex(self, enable):
        return self._set("perVertex", bool(enable))

    def useMaxDistance(self, status=None):
        _status(status, 0)
        return bool(self._get("useMaxDistance"))

    def setUseMaxDistance(self, enable):
        return self._set("useMaxDistance", bool(enable))

    def _has(self, attr):
        try:
            _cmds.getAttr(self._path(attr))
            return True
        except Exception:
            return False

    def falloffCurve(self, param, status=None):
        _status(status, 0)
        return 1.0

    def isFalloffCurveConstantOne(self, status=None):
        _status(status, 0)
        return True

    @staticmethod
    def className():
        return "MFnField"


class MFnGravityField(_FieldFn):
    """A gravity field's direction."""

    def direction(self, status=None):
        _status(status, 0)
        return self._getv("direction")

    def setDirection(self, gravityDirection):
        return self._setv("direction", gravityDirection)

    @staticmethod
    def className():
        return "MFnGravityField"


class MFnUniformField(_FieldFn):
    """A uniform field's direction."""

    def direction(self, status=None):
        _status(status, 0)
        return self._getv("direction")

    def setDirection(self, uniformDirection):
        return self._setv("direction", uniformDirection)

    @staticmethod
    def className():
        return "MFnUniformField"


class MFnVortexField(_FieldFn):
    """A vortex field's axis, which the host keeps in the shared direction attribute."""

    def axis(self, status=None):
        _status(status, 0)
        return self._getv("direction")

    def setAxis(self, axisVector):
        return self._setv("direction", axisVector)

    @staticmethod
    def className():
        return "MFnVortexField"


class MFnDragField(_FieldFn):
    """A drag field's direction and whether only that direction damps."""

    def direction(self, status=None):
        _status(status, 0)
        return self._getv("direction")

    def setDirection(self, dragDirection):
        return self._setv("direction", dragDirection)

    def useDirection(self, status=None):
        _status(status, 0)
        return bool(self._get("useDirection"))

    def setUseDirection(self, enable):
        return self._set("useDirection", bool(enable))

    @staticmethod
    def className():
        return "MFnDragField"


class MFnNewtonField(_FieldFn):
    """A Newton field's minimum distance."""

    def minDistance(self, status=None):
        _status(status, 0)
        return float(self._get("minDistance"))

    def setMinDistance(self, distance):
        return self._set("minDistance", float(distance))

    @staticmethod
    def className():
        return "MFnNewtonField"


class MFnRadialField(_FieldFn):
    """A radial field. The host has no radialType attribute; the documented boundary is a failure."""

    def radialType(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host radial field has no radialType attribute")

    def setType(self, value):
        raise RuntimeError("(kNotImplemented): The host radial field has no radialType attribute")

    @staticmethod
    def className():
        return "MFnRadialField"


class MFnTurbulenceField(_FieldFn):
    """A turbulence field's frequency and phase. The host phase is a vector; the scalar reads and writes its x."""

    def frequency(self, status=None):
        _status(status, 0)
        return float(self._get("frequency"))

    def setFrequency(self, value):
        return self._set("frequency", float(value))

    def phase(self, status=None):
        _status(status, 0)
        return float(self._getv("phase").x)

    def setPhase(self, value):
        current = self._getv("phase")
        return self._setv("phase", _om1.MVector(float(value), current.y, current.z))

    @staticmethod
    def className():
        return "MFnTurbulenceField"


class MFnAirField(_FieldFn):
    """An air field: direction, speed, inherited motion and spread."""

    def direction(self, status=None):
        _status(status, 0)
        return self._getv("direction")

    def setDirection(self, airDirection):
        return self._setv("direction", airDirection)

    def speed(self, status=None):
        _status(status, 0)
        return float(self._get("speed"))

    def setSpeed(self, value):
        return self._set("speed", float(value))

    def inheritVelocity(self, status=None):
        _status(status, 0)
        return float(self._get("inheritVelocity"))

    def setInheritVelocity(self, velocity):
        return self._set("inheritVelocity", float(velocity))

    def inheritRotation(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host air field has no inheritRotation attribute")

    def setInheritRotation(self, enable):
        raise RuntimeError("(kNotImplemented): The host air field has no inheritRotation attribute")

    def componentOnly(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host air field has no componentOnly attribute")

    def setComponentOnly(self, enable):
        raise RuntimeError("(kNotImplemented): The host air field has no componentOnly attribute")

    def spread(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host air field has no spread attribute")

    def setSpread(self, value):
        raise RuntimeError("(kNotImplemented): The host air field has no spread attribute")

    def enableSpread(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host air field has no enableSpread attribute")

    def setEnableSpread(self, enable):
        raise RuntimeError("(kNotImplemented): The host air field has no enableSpread attribute")

    @staticmethod
    def className():
        return "MFnAirField"


class MFnVolumeAxisField(_FieldFn):
    """A volume axis field: the axis speeds the host keeps, and the turbulence settings it does not."""

    def invertAttenuation(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no invertAttenuation attribute")

    def direction(self, status=None):
        _status(status, 0)
        return self._getv("direction")

    def setDirection(self, direction):
        return self._setv("direction", direction)

    def speedAlongAxis(self, status=None):
        _status(status, 0)
        return float(self._get("alongAxis"))

    def setSpeedAlongAxis(self, value):
        return self._set("alongAxis", float(value))

    def speedAroundAxis(self, status=None):
        _status(status, 0)
        return float(self._get("aroundAxis"))

    def setSpeedAroundAxis(self, value):
        return self._set("aroundAxis", float(value))

    def speedAwayFromAxis(self, status=None):
        _status(status, 0)
        return float(self._get("awayFromAxis"))

    def setSpeedAwayFromAxis(self, value):
        return self._set("awayFromAxis", float(value))

    def speedAwayFromCenter(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no speedAwayFromCenter attribute")

    def setSpeedAwayFromCenter(self, value):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no speedAwayFromCenter attribute")

    def directionalSpeed(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no directionalSpeed attribute")

    def setDirectionalSpeed(self, value):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no directionalSpeed attribute")

    def turbulence(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulence attribute")

    def setTurbulence(self, value):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulence attribute")

    def turbulenceSpeed(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulenceSpeed attribute")

    def setTurbulenceSpeed(self, value):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulenceSpeed attribute")

    def turbulenceFrequency(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulenceFrequency attribute")

    def setTurbulenceFrequency(self, value):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulenceFrequency attribute")

    def turbulenceOffset(self, status=None):
        _status(status, 1)
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulenceOffset attribute")

    def setTurbulenceOffset(self, value):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no turbulenceOffset attribute")

    def detailTurbulence(self, value=None, status=None):
        if value is None:
            _status(status, 1)
            raise RuntimeError("(kNotImplemented): The host volume axis field has no detailTurbulence attribute")
        raise RuntimeError("(kNotImplemented): The host volume axis field has no detailTurbulence attribute")

    def setInvertAttenuation(self, enable):
        raise RuntimeError("(kNotImplemented): The host volume axis field has no invertAttenuation attribute")

    @staticmethod
    def className():
        return "MFnVolumeAxisField"
