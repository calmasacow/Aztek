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


class MDynSweptLine:
    """A line swept over one time step: two endpoints at t=0 and t=1."""

    def __init__(self):
        self._previous = [_om1.MPoint(), _om1.MPoint()]
        self._current = [_om1.MPoint(), _om1.MPoint()]

    def _set(self, start, end, previousStart=None, previousEnd=None):
        self._current = [_om1.MPoint(start), _om1.MPoint(end)]
        self._previous = [_om1.MPoint(previousStart if previousStart is not None else start),
                          _om1.MPoint(previousEnd if previousEnd is not None else end)]
        return self

    def _at(self, index, t):
        a = self._previous[index]
        b = self._current[index]
        t = float(t)
        return _om1.MPoint(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t, a.w + (b.w - a.w) * t)

    def vertex(self, vertexId, t=1.0):
        return self._at(0 if int(vertexId) == 0 else 1, t)

    def normal(self, x, y, z, t=1.0):
        point = _om1.MVector(x, y, z)
        start = self._at(0, t)
        end = self._at(1, t)
        tangent = _om1.MVector(end.x - start.x, end.y - start.y, end.z - start.z)
        length = tangent.length()
        if length <= 1e-12:
            return _om1.MVector()
        tangent = tangent.normal()
        delta = _om1.MVector(point.x - start.x, point.y - start.y, point.z - start.z)
        projected = tangent * (delta * tangent)
        normal = delta - projected
        size = normal.length()
        return normal / size if size > 1e-12 else _om1.MVector()

    def tangent(self, t=1.0):
        start = self._at(0, t)
        end = self._at(1, t)
        vector = _om1.MVector(end.x - start.x, end.y - start.y, end.z - start.z)
        return vector.normal() if vector.length() > 1e-12 else vector

    def length(self, t=1.0):
        start = self._at(0, t)
        end = self._at(1, t)
        return _om1.MVector(end.x - start.x, end.y - start.y, end.z - start.z).length()

    @staticmethod
    def className():
        return "MDynSweptLine"


class MDynSweptTriangle:
    """A triangle swept over one time step: three vertices at t=0 and t=1."""

    def __init__(self):
        self._previous = [_om1.MPoint(), _om1.MPoint(), _om1.MPoint()]
        self._current = [_om1.MPoint(), _om1.MPoint(), _om1.MPoint()]
        self._uv = [_om1.MVector(), _om1.MVector(), _om1.MVector()]

    def _set(self, vertices, previous=None, uv=None):
        self._current = [_om1.MPoint(v) for v in vertices]
        self._previous = [_om1.MPoint(v) for v in (previous if previous is not None else vertices)]
        if uv is not None:
            self._uv = [_om1.MVector(v) for v in uv]
        return self

    def _triangle(self, t):
        points = []
        for index in range(3):
            a = self._previous[index]
            b = self._current[index]
            points.append(_om1.MPoint(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t))
        return points

    def vertex(self, vertexId, t=1.0):
        return self._triangle(float(t))[int(vertexId) % 3]

    def _normal(self, t):
        points = self._triangle(t)
        edge1 = _om1.MVector(points[1].x - points[0].x, points[1].y - points[0].y, points[1].z - points[0].z)
        edge2 = _om1.MVector(points[2].x - points[0].x, points[2].y - points[0].y, points[2].z - points[0].z)
        normal = edge1 ^ edge2
        return normal.normal() if normal.length() > 1e-12 else normal

    def normal(self, t=1.0):
        return self._normal(float(t))

    def normalToPoint(self, x, y, z, t=1.0):
        return self._normal(float(t))

    def uvPoint(self, vertexId):
        return _om1.MVector(self._uv[int(vertexId) % 3])

    def area(self):
        points = self._triangle(1.0)
        edge1 = _om1.MVector(points[1].x - points[0].x, points[1].y - points[0].y, points[1].z - points[0].z)
        edge2 = _om1.MVector(points[2].x - points[0].x, points[2].y - points[0].y, points[2].z - points[0].z)
        return 0.5 * (edge1 ^ edge2).length()

    @staticmethod
    def className():
        return "MDynSweptTriangle"


class MDynamicsUtil:
    """The run-up state the dynamics evaluator asks for; 2D texture evaluation needs a host texture."""

    _runup = False
    _types = set()

    @staticmethod
    def hasValidDynamics2dTexture(node, texAttr, status=None):
        _status(status, 1)
        return False

    @staticmethod
    def evalDynamics2dTexture(node, texAttr, uCoords, vCoords, resultColors=None, resultAlphas=None):
        _status(None, 1)
        raise RuntimeError("(kNotImplemented): The host has no dynamics 2D texture evaluator")

    @staticmethod
    def inRunup():
        return MDynamicsUtil._runup

    @staticmethod
    def runupIfRequired():
        MDynamicsUtil._runup = True
        return True

    @staticmethod
    def addNodeTypeToRunup(nodeTypeName):
        name = str(nodeTypeName)
        if name in MDynamicsUtil._types:
            return False
        MDynamicsUtil._types.add(name)
        return True

    @staticmethod
    def removeNodeTypeFromRunup(nodeTypeName):
        name = str(nodeTypeName)
        if name not in MDynamicsUtil._types:
            return False
        MDynamicsUtil._types.discard(name)
        return True


class MFnDynSweptGeometryData:
    """A data object holding the swept lines and triangles of one time step."""

    def __init__(self, object=None, status=None):
        self._lines = []
        self._triangles = []
        self._node = _node_of(object) if object is not None else None
        _status(status, 0)

    def type(self):
        return getattr(_om1.MFn, "kDynSweptGeometryData", 742)

    def lineCount(self, status=None):
        _status(status, 0)
        return len(self._lines)

    def triangleCount(self, status=None):
        _status(status, 0)
        return len(self._triangles)

    def sweptLine(self, index, status=None):
        index = int(index)
        if not 0 <= index < len(self._lines):
            _status(status, 1)
            return MDynSweptLine()
        _status(status, 0)
        source = self._lines[index]
        line = MDynSweptLine()
        line._previous = [_om1.MPoint(p) for p in source._previous]
        line._current = [_om1.MPoint(p) for p in source._current]
        return line

    def sweptTriangle(self, index, status=None):
        index = int(index)
        if not 0 <= index < len(self._triangles):
            _status(status, 1)
            return MDynSweptTriangle()
        _status(status, 0)
        source = self._triangles[index]
        triangle = MDynSweptTriangle()
        triangle._previous = [_om1.MPoint(p) for p in source._previous]
        triangle._current = [_om1.MPoint(p) for p in source._current]
        triangle._uv = [_om1.MVector(v) for v in source._uv]
        return triangle

    def create(self, status=None):
        _status(status, 1)
        return _om1.MObject()

    @staticmethod
    def className():
        return "MFnDynSweptGeometryData"


class MFnNIdData:
    """The nucleus id data function set; the host keeps no nucleus data object for it."""

    def __init__(self, object=None, status=None):
        self._node = _node_of(object) if object is not None else None
        _status(status, 0)

    def type(self):
        return getattr(_om1.MFn, "kNIdData", 0)

    def create(self):
        return _om1.MObject()

    def getObjectPtr(self, ptr=None, status=None):
        _status(status, 1)
        return None

    @staticmethod
    def className():
        return "MFnNIdData"


class MFnNObjectData:
    """A nucleus object's data: its cloth, rigid or particle pointer and its cache state."""

    def __init__(self, object=None, status=None):
        self._node = _node_of(object) if object is not None else None
        self._ptr = None
        self._cached = False
        self._collide = False
        _status(status, 0)

    def type(self):
        return getattr(_om1.MFn, "kNObjectData", 0)

    def create(self):
        return _om1.MObject()

    def getObjectPtr(self, ptr=None, status=None):
        _status(status, 0 if self._ptr is not None else 1)
        return self._ptr

    def getClothObjectPtr(self, status=None):
        _status(status, 0 if isinstance(self._ptr, MnCloth) else 1)
        return self._ptr if isinstance(self._ptr, MnCloth) else None

    def getRigidObjectPtr(self, status=None):
        _status(status, 0 if isinstance(self._ptr, MnRigid) else 1)
        return self._ptr if isinstance(self._ptr, MnRigid) else None

    def getParticleObjectPtr(self, status=None):
        _status(status, 0 if isinstance(self._ptr, MnParticle) else 1)
        return self._ptr if isinstance(self._ptr, MnParticle) else None

    def setObjectPtr(self, ptr):
        self._ptr = ptr
        return None

    def getCollide(self, out=None):
        if out is not None:
            try:
                out[0] = self._collide
            except Exception:
                pass
        return None

    def getCached(self, out=None):
        if out is not None:
            try:
                out[0] = self._cached
            except Exception:
                pass
        return None

    def isCached(self, status=None):
        _status(status, 0)
        return self._cached

    def setCached(self, cached):
        self._cached = bool(cached)
        return None

    @staticmethod
    def className():
        return "MFnNObjectData"


class MRenderLine:
    """One render line: the points, widths, colours and transparency of a paint-effect strand."""

    def __init__(self):
        self._line = _om1.MVectorArray()
        self._twist = _om1.MVectorArray()
        self._width = _om1.MDoubleArray()
        self._flatness = _om1.MDoubleArray()
        self._parameter = _om1.MDoubleArray()
        self._color = _om1.MVectorArray()
        self._incandescence = _om1.MVectorArray()
        self._transparency = _om1.MVectorArray()

    def _set(self, line=None, twist=None, width=None, flatness=None, parameter=None, color=None,
             incandescence=None, transparency=None):
        for name, value in (("_line", line), ("_twist", twist), ("_color", color),
                            ("_incandescence", incandescence), ("_transparency", transparency)):
            if value is not None:
                setattr(self, name, _om1.MVectorArray(list(value)))
        for name, value in (("_width", width), ("_flatness", flatness), ("_parameter", parameter)):
            if value is not None:
                setattr(self, name, _om1.MDoubleArray(list(value)))
        return self

    def getLine(self):
        return _om1.MVectorArray(list(self._line))

    def getTwist(self):
        return _om1.MVectorArray(list(self._twist))

    def getWidth(self):
        return _om1.MDoubleArray(list(self._width))

    def getFlatness(self):
        return _om1.MDoubleArray(list(self._flatness))

    def getParameter(self):
        return _om1.MDoubleArray(list(self._parameter))

    def getColor(self):
        return _om1.MVectorArray(list(self._color))

    def getIncandescence(self):
        return _om1.MVectorArray(list(self._incandescence))

    def getTransparency(self):
        return _om1.MVectorArray(list(self._transparency))

    @staticmethod
    def className():
        return "MRenderLine"


class MRenderLineArray:
    """The render lines a paint-effect geometry hands back."""

    def __init__(self):
        self._lines = []

    def _add(self, line):
        self._lines.append(line)
        return None

    def deleteArray(self):
        self._lines = []
        return None

    def length(self):
        return len(self._lines)

    def renderLine(self, index, status=None):
        index = int(index)
        if not 0 <= index < len(self._lines):
            _status(status, 1)
            return MRenderLine()
        _status(status, 0)
        source = self._lines[index]
        line = MRenderLine()
        return line._set(source._line, source._twist, source._width, source._flatness,
                         source._parameter, source._color, source._incandescence, source._transparency)

    @staticmethod
    def className():
        return "MRenderLineArray"


def _fill_floats(out, values):
    if out is None:
        return
    try:
        out.clear()
    except Exception:
        try:
            del out[:]
        except Exception:
            pass
    for value in values:
        try:
            out.append(float(value))
        except Exception:
            pass


def _fill_points(out, values):
    if out is None:
        return
    try:
        out.clear()
    except Exception:
        try:
            del out[:]
        except Exception:
            pass
    for value in values:
        try:
            out.append(_om1.MPoint(value))
        except Exception:
            pass


def _series(value, count=1):
    if isinstance(value, (list, tuple)):
        return [float(v) for v in value]
    return [float(value)] * max(1, int(count))


class MnObject:
    """Base of the Nucleus data objects: the pointer the solver keeps."""

    def __init__(self):
        self._nobject = None

    def setNObject(self, nObj, own):
        self._nobject = nObj
        self._own = bool(own)
        return None


class MnParticle(MnObject):
    """An nParticle body: its positions, velocities and the material settings."""

    def __init__(self):
        MnObject.__init__(self)
        self._positions = []
        self._velocities = []
        self._thickness = []
        self._inverse_mass = []
        self._bounce = []
        self._friction = []
        self._damping = 0.0
        self._gravity = True
        self._liquid = False
        self._incompressibility = 0.0
        self._rest_density = 0.0
        self._liquid_radius_scale = 1.0
        self._viscosity = 0.0
        self._surface_tension = 0.0
        self._max_iterations = 0
        self._max_self_iterations = 0
        self._self_collision_softness = 0.0
        self._drag = 0.0
        self._lift = 0.0
        self._collide = True
        self._self_collide = True
        self._self_collide_width = 0.0

    def createNParticle(self):
        return None

    def setTopology(self, numPoints):
        n = int(numPoints)
        self._positions = [_om1.MPoint() for _ in range(n)]
        self._velocities = [_om1.MPoint() for _ in range(n)]
        self._thickness = [0.0] * n
        self._inverse_mass = [0.0] * n
        self._bounce = [0.0] * n
        self._friction = [0.0] * n
        return None

    def setPositions(self, positions, startFrame=True):
        self._positions = [_om1.MPoint(p) for p in positions]
        return None

    def setVelocities(self, velocities):
        self._velocities = [_om1.MPoint(v) for v in velocities]
        return None

    def setThickness(self, radius):
        self._thickness = _series(radius, len(self._positions))
        return None

    def setInverseMass(self, invMass):
        self._inverse_mass = _series(invMass, len(self._positions))
        return None

    def setBounce(self, bounce):
        self._bounce = _series(bounce, len(self._positions))
        return None

    def setFriction(self, friction):
        self._friction = _series(friction, len(self._positions))
        return None

    def setDamping(self, damping):
        self._damping = float(damping)
        return None

    def setDisableGravity(self, b):
        self._gravity = not bool(b)
        return None

    def setLiquidSimulation(self, b):
        self._liquid = bool(b)
        return None

    def setIncompressibility(self, incompressibility):
        self._incompressibility = float(incompressibility)
        return None

    def setRestDensity(self, restDensity):
        self._rest_density = float(restDensity)
        return None

    def setLiquidRadiusScale(self, liquidRadiusScale):
        self._liquid_radius_scale = float(liquidRadiusScale)
        return None

    def setViscosity(self, viscosity):
        self._viscosity = float(viscosity)
        return None

    def setSurfaceTension(self, surfaceTension):
        self._surface_tension = float(surfaceTension)
        return None

    def setMaxIterations(self, it):
        self._max_iterations = int(it)
        return None

    def setMaxSelfCollisionIterations(self, it):
        self._max_self_iterations = int(it)
        return None

    def setSelfCollisionSoftness(self, softness):
        self._self_collision_softness = float(softness)
        return None

    def setDragAndLift(self, drag, lift):
        self._drag = float(drag)
        self._lift = float(lift)
        return None

    def setCollide(self, b):
        self._collide = bool(b)
        return None

    def setSelfCollide(self, b):
        self._self_collide = bool(b)
        return None

    def setSelfCollideWidth(self, width):
        self._self_collide_width = float(width)
        return None

    def getNumVertices(self, out=None):
        if out is not None:
            try:
                out[0] = len(self._positions)
            except Exception:
                pass
        return None

    def getPositions(self, out=None):
        _fill_points(out, self._positions)
        return None

    def getVelocities(self, out=None):
        _fill_points(out, self._velocities)
        return None

    def getThickness(self, out=None):
        _fill_floats(out, self._thickness)
        return None

    def getInverseMass(self, out=None):
        _fill_floats(out, self._inverse_mass)
        return None

    def getBounce(self, out=None):
        _fill_floats(out, self._bounce)
        return None

    def getFriction(self, out=None):
        _fill_floats(out, self._friction)
        return None

    def setNParticle(self, nObj, own):
        return self.setNObject(nObj, own)


class MnRigid(MnObject):
    """An nRigid body: its positions, material settings and collision flags."""

    def __init__(self):
        MnObject.__init__(self)
        self._positions = []
        self._velocities = []
        self._thickness = []
        self._bounce = []
        self._friction = []
        self._inverse_mass = []
        self._collision = {}

    def createNRigid(self):
        return None

    def setTopology(self, numFaces, numVertsPerFace, faces, numEdges, edges):
        self._topology = (int(numFaces), list(numVertsPerFace or []), list(faces or []), int(numEdges), list(edges or []))
        return None

    def setPositions(self, positions, startFrame=True):
        self._positions = [_om1.MPoint(p) for p in positions]
        return None

    def setVelocities(self, velocities):
        self._velocities = [_om1.MPoint(v) for v in velocities]
        return None

    def setThickness(self, radius):
        self._thickness = _series(radius, len(self._positions))
        return None

    def setBounce(self, bounce):
        self._bounce = _series(bounce, len(self._positions))
        return None

    def setFriction(self, friction):
        self._friction = _series(friction, len(self._positions))
        return None

    def setCollisionFlags(self, vertToVert, edgeToEdge=False, faceToFace=False):
        self._collision = {"vertToVert": bool(vertToVert), "edgeToEdge": bool(edgeToEdge), "faceToFace": bool(faceToFace)}
        return None

    def getNumVertices(self, out=None):
        if out is not None:
            try:
                out[0] = len(self._positions)
            except Exception:
                pass
        return None

    def getPositions(self, out=None):
        _fill_points(out, self._positions)
        return None

    def getVelocities(self, out=None):
        _fill_points(out, self._velocities)
        return None

    def getThickness(self, out=None):
        _fill_floats(out, self._thickness)
        return None

    def getInverseMass(self, out=None):
        _fill_floats(out, self._inverse_mass)
        return None

    def getBounce(self, out=None):
        _fill_floats(out, self._bounce)
        return None

    def getFriction(self, out=None):
        _fill_floats(out, self._friction)
        return None

    def setNRigid(self, nObj, own):
        return self.setNObject(nObj, own)


class MnSolver(MnObject):
    """The Nucleus solver settings and its objects."""

    def __init__(self):
        MnObject.__init__(self)
        self._objects = []
        self._gravity = 9.8
        self._gravity_dir = _om1.MVector(0, -1, 0)
        self._air_density = 0.0
        self._wind_speed = 0.0
        self._wind_dir = _om1.MVector(1, 0, 0)
        self._wind_noise = 0.0
        self._disabled = False
        self._substeps = 1
        self._max_iterations = 0
        self._start_time = 0.0
        self._collide = True

    def createNSolver(self):
        return None

    def addNObject(self, obj):
        if obj is not None and obj not in self._objects:
            self._objects.append(obj)
        return None

    def removeNObject(self, obj):
        try:
            self._objects.remove(obj)
        except ValueError:
            pass
        return None

    def setGravity(self, grav):
        self._gravity = float(grav)
        return None

    def setGravityDir(self, gravX, gravY, gravZ):
        self._gravity_dir = _om1.MVector(gravX, gravY, gravZ)
        return None

    def setAirDensity(self, dens):
        self._air_density = float(dens)
        return None

    def setWindSpeed(self, speed):
        self._wind_speed = float(speed)
        return None

    def setWindDir(self, windX, windY, windZ):
        self._wind_dir = _om1.MVector(windX, windY, windZ)
        return None

    def setWindNoiseIntensity(self, noise):
        self._wind_noise = float(noise)
        return None

    def setDisabled(self, disabled):
        self._disabled = bool(disabled)
        return None

    def setSubsteps(self, substeps):
        self._substeps = int(substeps)
        return None

    def setMaxIterations(self, maxIter):
        self._max_iterations = int(maxIter)
        return None

    def setStartTime(self, startTime):
        self._start_time = float(startTime)
        return None

    def makeAllCollide(self):
        self._collide = True
        return None

    def removeAllCollisions(self):
        self._collide = False
        return None

    def solve(self, solveTime):
        if self._disabled:
            return None
        for obj in self._objects:
            if obj is not None and hasattr(obj, "_solved"):
                obj._solved = True
        return None


class MnCloth(MnParticle):
    """An nCloth body: the particle state plus the cloth material and pressure settings."""

    def __init__(self):
        MnParticle.__init__(self)
        self._settings = {}

    def createNCloth(self):
        return None

    def _set(self, name, value):
        self._settings[name] = value
        return None

    def setBendRestAngleFromPositions(self, positions):
        return self._set("bendRestAngle", [_om1.MPoint(p) for p in positions])

    def setLinksRestLengthFromPositions(self, positions):
        return self._set("linksRestLength", [_om1.MPoint(p) for p in positions])

    def setInputMeshAttractPositions(self, positions):
        return self._set("inputMeshAttract", [_om1.MPoint(p) for p in positions])

    def setInputMeshAttractDamping(self, damping):
        return self._set("inputMeshAttractDamping", float(damping))

    def setInputMeshAttractAndRigidStrength(self, inputAttractArray, rigidArray, deformArray):
        return self._set("strength", (list(inputAttractArray), list(rigidArray), list(deformArray)))

    def setComputeRestLength(self, b):
        return self._set("computeRestLength", bool(b))

    def setComputeRestAngles(self, b):
        return self._set("computeRestAngles", bool(b))

    def setSelfCollisionFlags(self, vertToVert, vertToEdge=False, vertToFace=False, edgeToEdge=False, edgeToFace=False):
        return self._set("selfCollision", (bool(vertToVert), bool(vertToEdge), bool(vertToFace), bool(edgeToEdge), bool(edgeToFace)))

    def setCollisionFlags(self, vertToVert, edgeToEdge=False, faceToFace=False):
        self._collision = {"vertToVert": bool(vertToVert), "edgeToEdge": bool(edgeToEdge), "faceToFace": bool(faceToFace)}
        return None

    def setSelfTrappedCheck(self, on):
        return self._set("selfTrappedCheck", bool(on))

    def setSelfCrossoverPush(self, val):
        return self._set("selfCrossoverPush", float(val))

    def setTangentialDrag(self, tangentialDrag):
        return self._set("tangentialDrag", float(tangentialDrag))

    def setStartPressure(self, startPressure):
        return self._set("startPressure", float(startPressure))

    def setSealHoles(self, seal):
        return self._set("sealHoles", bool(seal))

    def setPressure(self, pressure):
        return self._set("pressure", float(pressure))

    def setTrackVolume(self, track):
        return self._set("trackVolume", bool(track))

    def setPressureDamping(self, damp):
        return self._set("pressureDamping", float(damp))

    def setPumpRate(self, pump):
        return self._set("pumpRate", float(pump))

    def setAirTightness(self, airTightness):
        return self._set("airTightness", float(airTightness))

    def setAddCrossLinks(self, addCrossLinks):
        return self._set("addCrossLinks", bool(addCrossLinks))

    def setBendAngleDropoff(self, dropoff):
        return self._set("bendAngleDropoff", float(dropoff))

    def setShearResistance(self, resistance):
        return self._set("shearResistance", float(resistance))

    def setStretchAndCompressionResistance(self, stretchResist, compressionResist=None):
        if compressionResist is None and isinstance(stretchResist, (list, tuple)):
            values = list(stretchResist)
            return self._set("stretchCompression", (list(values), list(values)))
        return self._set("stretchCompression", (_series(stretchResist), _series(compressionResist)))

    def setBendAngleScale(self, scale):
        return self._set("bendAngleScale", float(scale))

    def setRestitutionAngle(self, angle):
        return self._set("restitutionAngle", float(angle))

    def setRestitutionTension(self, tension):
        return self._set("restitutionTension", float(tension))

    def setBendResistance(self, strength):
        return self._set("bendResistance", float(strength))

    def setNCloth(self, nObj, own):
        return self.setNObject(nObj, own)


def _attr(name):
    o = _om1.MObject()
    o._kind = "attr"
    o._attr = name
    try:
        o._fn = _om1.MFn.kAttribute
    except Exception:
        pass
    return o


class MFnInstancer(_FieldFn):
    """An instancer function set; the host has no instancer node, so the lists come back empty."""

    def type(self):
        return getattr(_om1.MFn, "kInstancer", 761)

    def particleCount(self):
        return 0

    def instancesForParticle(self, p, paths=None, matrix=None, status=None):
        if paths is not None:
            try:
                paths.clear()
            except Exception:
                pass
        if matrix is not None:
            try:
                matrix.__dict__.update(_om1.MMatrix().__dict__)
            except Exception:
                pass
        _status(status, 0)
        return 0

    def allInstances(self, paths=None, matrices=None, particlePathStartIndices=None, pathIndices=None):
        for out in (paths, matrices, particlePathStartIndices, pathIndices):
            if out is not None:
                try:
                    out.clear()
                except Exception:
                    try:
                        del out[:]
                    except Exception:
                        pass
        return None

    @staticmethod
    def className():
        return "MFnInstancer"


class MFnPfxGeometry(_FieldFn):
    """A paint-effect geometry. The host has no pfx geometry node; line data is the documented boundary."""

    def type(self):
        return getattr(_om1.MFn, "kPfxGeometry", 943)

    def getLineData(self, mainLines=None, leafLines=None, flowerLines=None, doLines=True, doTwist=True,
                    doWidth=True, doFlatness=True, doParameter=True, doColor=True, doIncandescence=True,
                    doTransparency=True, worldSpace=True):
        for out in (mainLines, leafLines, flowerLines):
            if out is not None and hasattr(out, "deleteArray"):
                out.deleteArray()
        raise RuntimeError("(kNotImplemented): The host has no paint-effect geometry data")

    def getBoundingBox(self, minimum=None, maximum=None):
        for out in (minimum, maximum):
            if out is not None:
                try:
                    out[0] = out[1] = out[2] = 0.0
                except Exception:
                    pass
        return None

    @staticmethod
    def className():
        return "MFnPfxGeometry"


class MHairSystem:
    """Hair-system collision solvers and the objects attached to a hair system."""

    _collide = None
    _pre_frame = None
    _registering = False

    @staticmethod
    def registerCollisionSolverCollide(fn):
        if not callable(fn):
            _fail("(kInvalidParameter): The collision solver is not callable")
        MHairSystem._collide = fn
        return None

    @staticmethod
    def registerCollisionSolverPreFrame(fn):
        if not callable(fn):
            _fail("(kInvalidParameter): The collision solver is not callable")
        MHairSystem._pre_frame = fn
        return None

    @staticmethod
    def unregisterCollisionSolverCollide():
        MHairSystem._collide = None
        return None

    @staticmethod
    def unregisterCollisionSolverPreFrame():
        MHairSystem._pre_frame = None
        return None

    @staticmethod
    def getCollisionObject(hairSystem, index=None, status=None, objects=None, logicalIndices=None):
        if objects is not None:
            try:
                objects.clear()
            except Exception:
                pass
        if logicalIndices is not None:
            try:
                logicalIndices.clear()
            except Exception:
                pass
        _status(status, 0)
        return None

    @staticmethod
    def getFollicle(hairSystem, index=None, status=None, follicles=None, logicalIndices=None):
        if follicles is not None:
            try:
                follicles.clear()
            except Exception:
                pass
        if logicalIndices is not None:
            try:
                logicalIndices.clear()
            except Exception:
                pass
        _status(status, 0)
        return None

    @staticmethod
    def setRegisteringCallableScript():
        MHairSystem._registering = True
        return None

    @staticmethod
    def registeringCallableScript():
        return MHairSystem._registering

    @staticmethod
    def className():
        return "MHairSystem"


class MFnFluid(_FieldFn):
    """A fluid grid the function set owns locally: resolution, dimensions and the scalar grids."""

    kZero = 0
    kStaticGrid = 1
    kDynamicGrid = 2
    kGradient = 3

    kConstant = 0
    kXGradient = 1
    kYGradient = 2
    kZGradient = 3
    kNegXGradient = 4
    kNegYGradient = 5
    kNegZGradient = 6
    kCenterGradient = 7

    kNoFalloffGrid = 0
    kStaticFalloffGrid = 1

    kUseShadingColor = 0
    kStaticColorGrid = 1
    kDynamicColorGrid = 2

    kFixed = 0
    kGrid = 1

    def __init__(self, object=None, status=None):
        _FieldFn.__init__(self, object, status)
        self._xres = 0
        self._yres = 0
        self._zres = 0
        self._dims = [0.0, 0.0, 0.0]
        self._density_grid = []
        self._falloff_grid = []
        self._pressure_grid = []
        self._temperature_grid = []
        self._fuel_grid = []
        self._velocity = ([], [], [])
        self._coordinates = ([], [], [])
        self._colors = ([], [], [])
        self._modes = {"density": (0, 0), "velocity": (0, 0), "temperature": (0, 0),
                       "fuel": (0, 0), "falloff": 0, "coordinate": 0, "color": 0}

    def create3D(self, Xres, Yres, Zres, Xdim, Ydim, Zdim, parentOrOwner=None, status=None):
        self._resize(int(Xres), int(Yres), int(Zres), float(Xdim), float(Ydim), float(Zdim))
        _status(status, 1)
        return _om1.MObject()

    def create2D(self, Xres, Yres, Xdim, Ydim, parentOrOwner=None, status=None):
        self._resize(int(Xres), int(Yres), 1, float(Xdim), float(Ydim), 0.0)
        _status(status, 1)
        return _om1.MObject()

    def _resize(self, x, y, z, dx, dy, dz):
        self._xres, self._yres, self._zres = x, y, z
        self._dims = [dx, dy, dz]
        count = max(0, x * y * z)
        self._density_grid = [0.0] * count
        self._falloff_grid = [0.0] * count
        self._pressure_grid = [0.0] * count
        self._temperature_grid = [0.0] * count
        self._fuel_grid = [0.0] * count
        self._velocity = ([0.0] * count, [0.0] * count, [0.0] * count)
        self._coordinates = ([0.0] * count, [0.0] * count, [0.0] * count)
        self._colors = ([0.0] * count, [0.0] * count, [0.0] * count)

    def getResolution(self, Xres=None, Yres=None, Zres=None, *args):
        outs = (Xres, Yres, Zres) + args
        values = (self._xres, self._yres, self._zres)
        for out, value in zip(outs, values):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def getDimensions(self, Xdim=None, Ydim=None, Zdim=None):
        for out, value in zip((Xdim, Ydim, Zdim), self._dims):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def setSize(self, *args):
        if len(args) == 5:
            Xres, Yres, Xdim, Ydim, resample = args
            self._resize(int(Xres), int(Yres), 1, float(Xdim), float(Ydim), 0.0)
        elif len(args) >= 6:
            Xres, Yres, Zres, Xdim, Ydim, Zdim = args[:6]
            self._resize(int(Xres), int(Yres), int(Zres), float(Xdim), float(Ydim), float(Zdim))
        else:
            _fail("(kInvalidParameter): setSize needs five or six values")
        return None

    def gridSize(self, status=None):
        _status(status, 0)
        return len(self._density_grid)

    def velocityGridSizes(self, xsize=None, ysize=None, zsize=None):
        for out, value in zip((xsize, ysize, zsize), (self._xres, self._yres, self._zres)):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def falloff(self, status=None):
        _status(status, 0)
        return self._falloff_grid

    def density(self, status=None):
        _status(status, 0)
        return self._density_grid

    def getVelocity(self, Xvel=None, Yvel=None, Zvel=None):
        for out, values in zip((Xvel, Yvel, Zvel), self._velocity):
            if out is not None:
                try:
                    out[:] = list(values)
                except Exception:
                    pass
        return None

    def pressure(self, status=None):
        _status(status, 0)
        return self._pressure_grid

    def temperature(self, status=None):
        _status(status, 0)
        return self._temperature_grid

    def fuel(self, status=None):
        _status(status, 0)
        return self._fuel_grid

    def getCoordinates(self, u=None, v=None, w=None):
        for out, values in zip((u, v, w), self._coordinates):
            if out is not None:
                try:
                    out[:] = list(values)
                except Exception:
                    pass
        return None

    def getColors(self, r=None, g=None, b=None):
        for out, values in zip((r, g, b), self._colors):
            if out is not None:
                try:
                    out[:] = list(values)
                except Exception:
                    pass
        return None

    def setFalloffMode(self, mode):
        self._modes["falloff"] = int(mode)
        return None

    def getFalloffMode(self, mode=None):
        if mode is not None:
            try:
                mode[0] = self._modes["falloff"]
            except Exception:
                pass
        return None

    def _set_mode(self, name, mode, gradient):
        self._modes[name] = (int(mode), int(gradient))
        return None

    def _get_mode(self, name, mode, gradient):
        pair = self._modes[name]
        for out, value in zip((mode, gradient), pair):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def setDensityMode(self, mode, gradient):
        return self._set_mode("density", mode, gradient)

    def getDensityMode(self, mode=None, gradient=None):
        return self._get_mode("density", mode, gradient)

    def setVelocityMode(self, mode, gradient):
        return self._set_mode("velocity", mode, gradient)

    def getVelocityMode(self, mode=None, gradient=None):
        return self._get_mode("velocity", mode, gradient)

    def setTemperatureMode(self, mode, gradient):
        return self._set_mode("temperature", mode, gradient)

    def getTemperatureMode(self, mode=None, gradient=None):
        return self._get_mode("temperature", mode, gradient)

    def setFuelMode(self, mode, gradient):
        return self._set_mode("fuel", mode, gradient)

    def getFuelMode(self, mode=None, gradient=None):
        return self._get_mode("fuel", mode, gradient)

    def setCoordinateMode(self, mode):
        self._modes["coordinate"] = int(mode)
        return None

    def getCoordinateMode(self, mode=None):
        if mode is not None:
            try:
                mode[0] = self._modes["coordinate"]
            except Exception:
                pass
        return None

    def setColorMode(self, mode):
        self._modes["color"] = int(mode)
        return None

    def getColorMode(self, mode=None):
        if mode is not None:
            try:
                mode[0] = self._modes["color"]
            except Exception:
                pass
        return None

    def getForceAtPoint(self, *args, **kwargs):
        raise RuntimeError("(kNotImplemented): The host fluid does not evaluate force at a point")

    def toGridIndex(self, objectSpacePoint, gridCoords=None, status=None):
        if self._dims[0] <= 0 or self._dims[1] <= 0:
            _status(status, 1)
            return False
        x = int((objectSpacePoint.x / self._dims[0] + 0.5) * self._xres)
        y = int((objectSpacePoint.y / self._dims[1] + 0.5) * self._yres)
        z = int((objectSpacePoint.z / self._dims[2] + 0.5) * self._zres) if self._dims[2] else 0
        x = max(0, min(self._xres - 1, x))
        y = max(0, min(self._yres - 1, y))
        z = max(0, min(max(0, self._zres - 1), z))
        if gridCoords is not None:
            try:
                gridCoords[:] = [x, y, z]
            except Exception:
                try:
                    gridCoords.x, gridCoords.y, gridCoords.z = x, y, z
                except Exception:
                    pass
        _status(status, 0)
        return True

    def voxelCenterPosition(self, xi, yi, zi, objectSpacePoint=None):
        if objectSpacePoint is not None:
            try:
                objectSpacePoint.x = (int(xi) + 0.5) / max(1, self._xres) * self._dims[0] - self._dims[0] * 0.5
                objectSpacePoint.y = (int(yi) + 0.5) / max(1, self._yres) * self._dims[1] - self._dims[1] * 0.5
                objectSpacePoint.z = (int(zi) + 0.5) / max(1, self._zres) * self._dims[2] - self._dims[2] * 0.5
            except Exception:
                pass
        return None

    def updateGrid(self):
        return None

    def emitIntoArrays(self, val, x, y, z, density, heat, fuel, doColor, emitColor):
        index = self.index(x, y, z)
        for grid, amount in ((self._density_grid, density), (self._temperature_grid, heat), (self._fuel_grid, fuel)):
            if 0 <= index < len(grid):
                grid[index] += float(amount)
        return None

    def index(self, *args):
        if len(args) == 1:
            ai = int(args[0])
            z = ai // max(1, self._xres * self._yres)
            remain = ai - z * self._xres * self._yres
            y = remain // max(1, self._xres)
            x = remain - y * self._xres
            return x, y, z
        if len(args) == 2:
            return int(args[1]) * self._xres + int(args[0])
        if len(args) == 3:
            x, y, z = int(args[0]), int(args[1]), int(args[2])
            return x + self._xres * (y + self._yres * z)
        if len(args) == 4:
            ai, xo, yo, zo = args
            x, y, z = self.index(int(ai))
            for out, value in ((xo, x), (yo, y), (zo, z)):
                if out is not None:
                    try:
                        out[0] = value
                    except Exception:
                        pass
            return None
        if len(args) == 6:
            xi, yi, zi, xr, yr, zr = (int(v) for v in args)
            return xi + xr * (yi + yr * zi)
        ai, xr, yr, zr, xo, yo, zo = args
        ai, xr, yr, zr = int(ai), int(xr), int(yr), int(zr)
        z = ai // max(1, xr * yr)
        remain = ai - z * xr * yr
        y = remain // max(1, xr)
        x = remain - y * xr
        for out, value in ((xo, x), (yo, y), (zo, z)):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def isAutoResize(self):
        return False

    def isResizeToEmitter(self):
        return False

    def expandToInclude(self, minimum, maximum):
        self._dims = [max(self._dims[0], maximum.x - minimum.x),
                      max(self._dims[1], maximum.y - minimum.y),
                      max(self._dims[2], maximum.z - minimum.z)]
        return None

    @staticmethod
    def className():
        return "MFnFluid"


class MFnParticleSystem(_FieldFn):
    """A local particle system: emitted points, their arrays and the per-particle attributes."""

    kCloud = 0
    kTube = 1
    kBlobby = 2
    kMultiPoint = 3
    kMultiStreak = 4
    kNumeric = 5
    kPoints = 6
    kSpheres = 7
    kSprites = 8
    kStreak = 9

    def __init__(self, object=None, status=None):
        _FieldFn.__init__(self, object, status)
        self._particles = []
        self._velocities = []
        self._ages = []
        self._lifespans = []
        self._radii = []
        self._rgb = []
        self._opacity = []
        self._mass = []
        self._emission = []
        self._render_type = MFnParticleSystem.kPoints
        self._attrs = {}
        self._valid = object is not None and self._node is not None

    def create(self, parent=None, status=None):
        _status(status, 1)
        return _om1.MObject()

    def emit(self, position, velocity=None):
        if isinstance(position, (list, tuple)):
            for index, point in enumerate(position):
                self._particles.append(_om1.MPoint(point))
                self._velocities.append(_om1.MVector(velocity[index]) if velocity is not None and index < len(velocity) else _om1.MVector())
                self._ages.append(0.0)
                self._lifespans.append(1.0)
                self._radii.append(0.1)
                self._rgb.append(_om1.MVector(1, 1, 1))
                self._opacity.append(1.0)
                self._mass.append(1.0)
                self._emission.append(_om1.MVector())
        else:
            self._particles.append(_om1.MPoint(position))
            self._velocities.append(_om1.MVector(velocity) if velocity is not None else _om1.MVector())
            self._ages.append(0.0)
            self._lifespans.append(1.0)
            self._radii.append(0.1)
            self._rgb.append(_om1.MVector(1, 1, 1))
            self._opacity.append(1.0)
            self._mass.append(1.0)
            self._emission.append(_om1.MVector())
        return None

    def saveInitialState(self):
        self._initial = [(_om1.MPoint(p), _om1.MVector(v)) for p, v in zip(self._particles, self._velocities)]
        return None

    def evaluateDynamics(self, to, runupFromStart):
        return None

    def isValid(self):
        return self._valid

    def particleName(self):
        return self._name() if self._node is not None else ""

    def count(self):
        return len(self._particles)

    def setCount(self, count):
        count = int(count)
        if count < len(self._particles):
            for values in (self._particles, self._velocities, self._ages, self._lifespans, self._radii,
                           self._rgb, self._opacity, self._mass, self._emission):
                del values[count:]
        while len(self._particles) < count:
            self.emit(_om1.MPoint())
        return None

    def renderType(self):
        return self._render_type

    def position(self, out=None):
        _fill_points(out, self._particles)

    def velocity(self, out=None):
        _fill_points(out, self._velocities)

    def acceleration(self, out=None):
        _fill_points(out, [])

    def position0(self, out=None):
        _fill_points(out, [])

    def position1(self, out=None):
        _fill_points(out, self._particles)

    def radius(self, out=None):
        _fill_floats(out, self._radii)

    def radius0(self, out=None):
        _fill_floats(out, [])

    def radius1(self, out=None):
        _fill_floats(out, self._radii)

    def surfaceShading(self):
        return 0.0

    def threshold(self):
        return 0.0

    def betterIllum(self):
        return False

    def flatShaded(self):
        return False

    def disableCloudAxis(self):
        return False

    def tailSize(self):
        return 0.0

    def particleIds(self, out=None):
        if out is not None:
            try:
                out.clear()
            except Exception:
                try:
                    del out[:]
                except Exception:
                    pass
            for index in range(len(self._particles)):
                try:
                    out.append(index)
                except Exception:
                    pass
        return None

    def age(self, out=None):
        _fill_floats(out, self._ages)

    def lifespan(self, out=None):
        _fill_floats(out, self._lifespans)

    def rgb(self, out=None):
        _fill_points(out, self._rgb)

    def opacity(self, out=None):
        _fill_floats(out, self._opacity)

    def mass(self, out=None):
        _fill_floats(out, self._mass)

    def emission(self, out=None):
        _fill_points(out, self._emission)

    def hasLifespan(self):
        return bool(self._lifespans)

    def hasRgb(self):
        return bool(self._rgb)

    def hasOpacity(self):
        return bool(self._opacity)

    def hasEmission(self):
        return any(v.x or v.y or v.z for v in self._emission)

    def primaryVisibility(self):
        return True

    def visibleInReflections(self):
        return True

    def visibleInRefractions(self):
        return True

    def castsShadows(self):
        return True

    def receiveShadows(self):
        return True

    def getPerParticleAttribute(self, attrName, out=None, status=None):
        values = self._attrs.get(str(attrName), [])
        if out is not None and hasattr(out, "__class__") and type(out).__name__ == "MIntArray":
            if out is not None:
                try:
                    out.clear()
                    for value in values:
                        out.append(int(value))
                except Exception:
                    pass
        elif out is not None and type(out).__name__ == "MVectorArray":
            _fill_points(out, values)
        else:
            _fill_floats(out, values)
        _status(status, 0 if str(attrName) in self._attrs else 1)
        return len(values)

    def setPerParticleAttribute(self, attrName, values, status=None):
        self._attrs[str(attrName)] = [_om1.MVector(v) if hasattr(v, "x") else float(v) for v in values]
        _status(status, 0)
        return None

    def isPerParticleIntAttribute(self, attrName, status=None):
        _status(status, 0)
        values = self._attrs.get(str(attrName))
        return bool(values) and all(isinstance(v, int) for v in values)

    def isPerParticleDoubleAttribute(self, attrName, status=None):
        _status(status, 0)
        values = self._attrs.get(str(attrName))
        return bool(values) and all(isinstance(v, float) for v in values)

    def isPerParticleVectorAttribute(self, attrName, status=None):
        _status(status, 0)
        values = self._attrs.get(str(attrName))
        return bool(values) and all(hasattr(v, "x") for v in values)

    def isDeformedParticleShape(self, status=None):
        _status(status, 0)
        return False

    def deformedParticleShape(self, status=None):
        _status(status, 1)
        return _om1.MObject()

    def originalParticleShape(self, status=None):
        _status(status, 1)
        return _om1.MObject()

    @staticmethod
    def className():
        return "MFnParticleSystem"


def _block_value(block, name, default=None):
    values = getattr(block, "_values", None)
    if values is None and isinstance(block, dict):
        values = block
    if values:
        value = values.get(name)
        if value is None and isinstance(name, str):
            value = values.get(name.replace("m", "", 1).lower())
        if value is not None:
            return value
    return default


def _mobject():
    return _om1.MObject()


def _mtime(value):
    if value is None:
        return _om1.MTime()
    if type(value).__name__ == "MTime":
        return value
    try:
        return _om1.MTime(float(value))
    except Exception:
        return _om1.MTime()


try:
    from aztek.OpenAztekMPx import MPxNode as _MPxNodeBase
except Exception:
    class _MPxNodeBase:
        kDependNode = 0


class MPxEmitterNode(_MPxNodeBase):
    """Base of the emitter nodes: its plugs, random state and the owner data the reference hands over."""

    kDirectional = 0
    kOmni = 1
    kSurface = 2
    kCurve = 3
    kVolume = 4

    mEmitterType = _attr("emitterType")
    mRate = _attr("rate")
    mSpeed = _attr("speed")
    mDirection = _attr("direction")
    mDirectionX = _attr("directionX")
    mDirectionY = _attr("directionY")
    mDirectionZ = _attr("directionZ")
    mOwnerPosData = _attr("ownerPosData")
    mOwnerVelData = _attr("ownerVelData")
    mOwnerCentroid = _attr("ownerCentroid")
    mOwnerCentroidX = _attr("ownerCentroidX")
    mOwnerCentroidY = _attr("ownerCentroidY")
    mOwnerCentroidZ = _attr("ownerCentroidZ")
    mSweptGeometry = _attr("sweptGeometry")
    mWorldMatrix = _attr("worldMatrix")
    mStartTime = _attr("startTime")
    mDeltaTime = _attr("deltaTime")
    mIsFull = _attr("isFull")
    mInheritFactor = _attr("inheritFactor")
    mSeed = _attr("seed")
    mRandState = _attr("randState")
    mCurrentTime = _attr("currentTime")
    mOutput = _attr("output")
    mMinDistance = _attr("minDistance")
    mMaxDistance = _attr("maxDistance")

    def __init__(self):
        self._random = [1] * 4
        self._random_states = {}

    def type(self):
        return getattr(_MPxNodeBase, "kDependNode", 0)

    def compute(self, plug, dataBlock):
        return None

    def draw(self, view, path, style, status):
        return None

    def getEmitterType(self, block):
        return int(_block_value(block, "emitterType", 0))

    def getOwnerShape(self):
        return _mobject()

    def getCurrentTime(self, block):
        return _mtime(_block_value(block, "currentTime", 0.0))

    def getStartTime(self, plugIndex, block):
        return _mtime(_block_value(block, "startTime", 0.0))

    def getDeltaTime(self, plugIndex, block):
        return _mtime(_block_value(block, "deltaTime", 0.0))

    def getRandomSeed(self, plugIndex, block):
        return int(_block_value(block, "seed", 0))

    def getRandomState(self, plugIndex, block):
        return int(self._random_states.get(int(plugIndex), 0))

    def setRandomState(self, plugIndex, block):
        self._random_states[int(plugIndex)] = int(_block_value(block, "randState", 0))
        return None

    def resetRandomState(self, plugIndex, block):
        self._random_states[int(plugIndex)] = 0
        return None

    def randgen(self):
        self._random[0] = (self._random[0] * 1103515245 + 12345) & 0x7FFFFFFF
        return self._random[0] / 2147483647.0

    def getRate(self, block):
        return float(_block_value(block, "rate", 0.0))

    def getMinDistance(self, block):
        return float(_block_value(block, "minDistance", 0.0))

    def getMaxDistance(self, block):
        return float(_block_value(block, "maxDistance", 0.0))

    def getWorldPosition(self):
        value = getattr(self, "_world_position", None)
        return _om1.MPoint(value) if value is not None else _om1.MPoint()

    def getWorldMatrix(self):
        value = getattr(self, "_world_matrix", None)
        return _om1.MMatrix(value) if value is not None else _om1.MMatrix()

    def volumePrimitiveBoundingBox(self, box):
        if box is not None:
            try:
                box.clear()
                box.expand(_om1.MPoint(-0.5, -0.5, -0.5))
                box.expand(_om1.MPoint(0.5, 0.5, 0.5))
            except Exception:
                pass
        return True

    def volumePrimitivePointInside(self, worldPoint, emitterWorldMatrix):
        local = _om1.MPoint(worldPoint) * _om1.MMatrix(emitterWorldMatrix).inverse()
        return -0.5 <= local.x <= 0.5 and -0.5 <= local.y <= 0.5 and -0.5 <= local.z <= 0.5

    def volumePrimitiveDistanceFromAxis(self, worldPoint, emitterWorldMatrix):
        local = _om1.MPoint(worldPoint) * _om1.MMatrix(emitterWorldMatrix).inverse()
        return (local.x * local.x + local.z * local.z) ** 0.5

    def hasValidEmission2dTexture(self, texAttr, status=None):
        _status(status, 1)
        return False

    def evalEmission2dTexture(self, texAttr, uCoords, vCoords, resultColors=None, resultAlphas=None):
        raise RuntimeError("(kNotImplemented): The host has no emission 2D texture evaluator")

    @staticmethod
    def className():
        return "MPxEmitterNode"


class MPxFieldNode(_MPxNodeBase):
    """Base of the field nodes: its plugs and the force and falloff calls a plug-in overrides."""

    mMagnitude = _attr("magnitude")
    mAttenuation = _attr("attenuation")
    mMaxDistance = _attr("maxDistance")
    mUseMaxDistance = _attr("useMaxDistance")
    mApplyPerVertex = _attr("applyPerVertex")
    mInputData = _attr("inputData")
    mInputPositions = _attr("inputPositions")
    mInputVelocities = _attr("inputVelocities")
    mInputMass = _attr("inputMass")
    mDeltaTime = _attr("deltaTime")
    mInputForce = _attr("inputForce")
    mOutputForce = _attr("outputForce")
    mOwnerCentroidX = _attr("ownerCentroidX")
    mOwnerCentroidY = _attr("ownerCentroidY")
    mOwnerCentroidZ = _attr("ownerCentroidZ")
    mOwnerCentroid = _attr("ownerCentroid")
    mOwnerPosData = _attr("ownerPosData")
    mOwnerVelData = _attr("ownerVelData")
    mWorldMatrix = _attr("worldMatrix")
    mInputPPData = _attr("inputPPData")
    mOwnerPPData = _attr("ownerPPData")

    def __init__(self):
        pass

    def type(self):
        return getattr(_MPxNodeBase, "kDependNode", 0)

    def compute(self, plug, dataBlock):
        return None

    def getForceAtPoint(self, point, velocity, mass, force, deltaTime):
        raise RuntimeError("(kNotImplemented): The base field node computes no force")

    def iconSizeAndOrigin(self, width=None, height=None, xbo=None, ybo=None):
        for out in (width, height, xbo, ybo):
            if out is not None:
                try:
                    out[0] = 0
                except Exception:
                    pass
        return None

    def iconBitmap(self, bitmap=None):
        return None

    def draw(self, view, path, style, status):
        return None

    def falloffCurve(self, param, ReturnStatus=None):
        _status(ReturnStatus, 0)
        return 1.0

    def isFalloffCurveConstantOne(self, ReturnStatus=None):
        _status(ReturnStatus, 0)
        return True

    @staticmethod
    def className():
        return "MPxFieldNode"


class MPxFluidEmitterNode(MPxEmitterNode):
    """Base of the fluid emitters: their emission plugs and the fluid emission callback."""

    mFluidDensityEmission = _attr("fluidDensityEmission")
    mFluidHeatEmission = _attr("fluidHeatEmission")
    mFluidFuelEmission = _attr("fluidFuelEmission")
    mEmitFluidColor = _attr("emitFluidColor")
    mFluidColor = _attr("fluidColor")
    mFluidColorR = _attr("fluidColorR")
    mFluidColorG = _attr("fluidColorG")
    mFluidColorB = _attr("fluidColorB")
    mFluidDropoff = _attr("fluidDropoff")
    mTurbulence = _attr("turbulence")
    mFluidJitter = _attr("fluidJitter")
    mEmissionFunction = _attr("emissionFunction")

    def type(self):
        return getattr(_MPxNodeBase, "kDependNode", 0)

    def compute(self, plug, dataBlock):
        return None

    def fluidEmitter(self, fluidObj, worldMatrix, plugIndex):
        return None

    def fluidDensityEmission(self, block):
        return float(_block_value(block, "fluidDensityEmission", 0.0))

    def fluidHeatEmission(self, block):
        return float(_block_value(block, "fluidHeatEmission", 0.0))

    def fluidFuelEmission(self, block):
        return float(_block_value(block, "fluidFuelEmission", 0.0))

    def fluidEmitColor(self, block):
        return bool(_block_value(block, "emitFluidColor", False))

    def fluidColor(self, block):
        value = _block_value(block, "fluidColor", [0.0, 0.0, 0.0, 1.0])
        try:
            return _om1.MColor(value[0], value[1], value[2], value[3] if len(value) > 3 else 1.0)
        except Exception:
            return _om1.MColor()

    def fluidDropoff(self, block):
        return float(_block_value(block, "fluidDropoff", 0.0))

    def turbulence(self, block):
        return float(_block_value(block, "turbulence", 0.0))

    def fluidJitter(self, block):
        return bool(_block_value(block, "fluidJitter", False))

    @staticmethod
    def className():
        return "MPxFluidEmitterNode"


class MPxParticleAttributeMapperNode(_MPxNodeBase):
    """Base of the particle attribute mapper nodes: its plugs and an empty compute."""

    computeNode = _attr("computeNode")
    uCoordPP = _attr("uCoordPP")
    vCoordPP = _attr("vCoordPP")
    outMinValue = _attr("outMinValue")
    outMaxValue = _attr("outMaxValue")
    computeNodeColor = _attr("computeNodeColor")
    computeNodeColorR = _attr("computeNodeColorR")
    computeNodeColorG = _attr("computeNodeColorG")
    computeNodeColorB = _attr("computeNodeColorB")
    time = _attr("time")
    outColorPP = _attr("outColorPP")
    outValuePP = _attr("outValuePP")

    def __init__(self):
        pass

    def type(self):
        return getattr(_MPxNodeBase, "kDependNode", 0)

    def compute(self, plug, dataBlock):
        return None

    @staticmethod
    def className():
        return "MPxParticleAttributeMapperNode"


class MPxSpringNode(_MPxNodeBase):
    """Base of the spring nodes: the spring law the plug-in overrides."""

    mEnd1Weight = _attr("end1Weight")
    mEnd2Weight = _attr("end2Weight")
    mDeltaTime = _attr("deltaTime")

    def __init__(self):
        pass

    def type(self):
        return getattr(_MPxNodeBase, "kDependNode", 0)

    def applySpringLaw(self, stiffness, damping, restLength, endMass1, endMass2, endP1, endP2, endV1, endV2, forceV1, forceV2):
        delta = endP2 - endP1
        length = delta.length()
        direction = delta / length if length > 1e-12 else _om1.MVector()
        extension = length - restLength
        relative_velocity = (endV2 - endV1) * direction
        spring = stiffness * extension + damping * relative_velocity
        force = direction * spring
        forceV1.x, forceV1.y, forceV1.z = force.x, force.y, force.z
        forceV2.x, forceV2.y, forceV2.z = -force.x, -force.y, -force.z
        return None

    @staticmethod
    def className():
        return "MPxSpringNode"
