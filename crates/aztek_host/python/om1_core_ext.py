# Python API 1.0: Agent 1, core object, DAG, selection and plugs, written from scratch.
# Loaded after om1 so these definitions are the 1.0 classes. Do not copy 2.0 code and do not edit another batch module.
#
# The classes in this module are the reference's 1.0 proxies over the host: they own their state, call _aztek.api for
# the scene, and hand results back through the arguments the 1.0 signatures name. Nothing here inherits from or
# converts through a 2.0 class.

import math as _math
import os as _os
import re as _re

import _aztek as _az

try:
    import aztek.cmds as _cmds
except Exception:  # the module is loaded before aztek.cmds exists in some test harnesses
    _cmds = None


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


def _api(op, **kw):
    import json

    return json.loads(_az.api(op, json.dumps(kw)))


def _st(status, code=0):
    """Tells a 1.0 MStatus argument how a call ended; a pointer cell takes the code too."""
    if isinstance(status, MStatus):
        status._code = int(code)
    elif isinstance(status, list):
        if status:
            status[0] = int(code)
        else:
            status.append(int(code))
    elif hasattr(status, "v") and isinstance(getattr(status, "v"), list):
        if status.v:
            status.v[0] = int(code)
        else:
            status.v.append(int(code))
    return int(code)


def _out_text(dst, text):
    if dst is None:
        return
    if isinstance(dst, MString):
        dst._set(text)
    elif hasattr(dst, "_set"):
        dst._set(text)
    elif isinstance(dst, list):
        if dst:
            dst[0] = text
        else:
            dst.append(text)


def _truth(value):
    return bool(value)


_TWO_CLASSES = {}


# ---------------------------------------------------------------------------------------------------------------------
# MStatus


class MStatus:
    """A result code with the reference's constants and tests."""

    kSuccess = 0
    kFailure = 1
    kInsufficientMemory = 2
    kInvalidParameter = 3
    kLicenseFailure = 4
    kUnknownParameter = 5
    kNotImplemented = 6
    kNotFound = 7
    kEndOfFile = 8

    def __init__(self, code=kSuccess):
        if isinstance(code, MStatus):
            self._code = code._code
        else:
            self._code = int(code)

    def statusCode(self):
        return self._code

    def error(self):
        return self._code != self.kSuccess

    def clear(self):
        self._code = self.kSuccess
        return None

    def setSuccess(self):
        self._code = self.kSuccess
        return None

    def set(self, status, statusCode, internalStatusCode=0):
        self._code = self.kSuccess if status else int(statusCode)
        return None

    def errorString(self):
        return "(kFailure)" if self._code else ""

    def perror(self, message=""):
        if isinstance(message, MString):
            message = str(message)
        MGlobal.displayError(str(message))
        return None

    def pAPIerror(self, fileName="", line=0):
        if self._code != self.kSuccess:
            _az.write("# Error: %s(%d): API error #" % (str(fileName), int(line)), 2)
        return None

    def __bool__(self):
        return self._code == self.kSuccess

    def __eq__(self, other):
        if isinstance(other, MStatus):
            return self._code == other._code
        return self._code == other

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._code)

    def __int__(self):
        return self._code

    def __repr__(self):
        return "aztek.OpenAztek.MStatus(%d)" % self._code


kUnknownParameter = MStatus.kUnknownParameter


# ---------------------------------------------------------------------------------------------------------------------
# MString


class MString(str):
    """A string with the reference's 1.0 calls, including the setters that change it in place."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __new__(cls, value="", length=None):
        text = str(value)
        if length is not None:
            text = text[: int(length)]
        obj = str.__new__(cls, text)
        obj._text = text
        return obj

    # The text, which the setters change while the immutable str base keeps the construction value.

    def _t(self):
        return self.__dict__.get("_text", str.__str__(self))

    def _set(self, text):
        self._text = str(text)

    def __str__(self):
        return self._t()

    def __repr__(self):
        return repr(self._t())

    def __format__(self, spec):
        return format(self._t(), spec)

    def __len__(self):
        return len(self._t())

    def __getitem__(self, index):
        return self._t()[index]

    def __iter__(self):
        return iter(self._t())

    def __contains__(self, item):
        return item in self._t()

    def __hash__(self):
        return hash(self._t())

    def __eq__(self, other):
        return self._t() == (other._t() if isinstance(other, MString) else other)

    def __ne__(self, other):
        return not self == other

    def __add__(self, other):
        return MString(self._t() + str(other))

    def __radd__(self, other):
        return MString(str(other) + self._t())

    def __mul__(self, count):
        return MString(self._t() * count)

    __rmul__ = __mul__

    def encode(self, *args, **kwargs):
        return self._t().encode(*args, **kwargs)

    # C++ accessors

    def asChar(self, *args):
        text = self._t()
        if args:
            _put(args[0], len(text))
        return text

    def asUTF8(self, *args):
        return self.asChar(*args)

    def asWChar(self, *args):
        return self.asChar(*args)

    def length(self):
        return len(self._t())

    def numChars(self):
        return len(self._t())

    def isEmpty(self):
        return not self._t()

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
        self._set(str(value))
        return None

    def setWChar(self, *args):
        value = str(args[0]) if args else ""
        if len(args) > 1 and isinstance(args[1], int):
            value = value[: int(args[1])]
        self._set(value)
        return None

    def clear(self):
        self._set("")
        return None

    def index(self, char, *args):
        return self._t().find(str(char), *args)

    indexW = index

    def rindex(self, char, *args):
        return self._t().rfind(str(char), *args)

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

    # Numbers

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
        value = self._number()
        return isinstance(value, int) and -32768 <= value <= 32767

    def asShort(self):
        value = self._number()
        return int(value) if isinstance(value, (int, float)) else 0

    def isInt(self):
        value = self._number()
        return isinstance(value, int) and -2147483648 <= value <= 2147483647

    def asInt(self):
        value = self._number()
        return int(value) if isinstance(value, (int, float)) else 0

    def isUnsigned(self):
        value = self._number()
        return isinstance(value, int) and 0 <= value <= 4294967295

    def asUnsigned(self):
        value = self._number()
        return int(value) if isinstance(value, (int, float)) and value >= 0 else 0

    def isFloat(self):
        return self._number() is not None

    def asFloat(self):
        value = self._number()
        return float(value) if value is not None else 0.0

    isDouble = isFloat

    def asDouble(self):
        value = self._number()
        return float(value) if value is not None else 0.0

    # Files

    def expandEnvironmentVariablesAndTilde(self, status=None):
        _st(status)
        return MString(_os.path.expanduser(_os.path.expandvars(self._t())))

    def expandFilePath(self, status=None):
        _st(status)
        return MString(_os.path.abspath(_os.path.expanduser(_os.path.expandvars(self._t()))))

    def substitute(self, source, target):
        self._set(self._t().replace(str(source), str(target)))
        return None

    def substituteFirst(self, source, target):
        self._set(self._t().replace(str(source), str(target), 1))
        return None


def _put(ptr, *values):
    """Writes into a 1.0 pointer argument: a list cell, an MScriptUtil view, or nothing."""
    if ptr is None:
        return
    if isinstance(ptr, list):
        while len(ptr) < len(values):
            ptr.append(0)
        for i, value in enumerate(values):
            ptr[i] = value
        return
    cells = getattr(ptr, "v", None)
    if isinstance(cells, list):
        while len(cells) < len(values):
            cells.append(0)
        for i, value in enumerate(values):
            cells[i] = value
        return
    if hasattr(ptr, "_v") and isinstance(ptr._v, list):
        while len(ptr._v) < len(values):
            ptr._v.append(0)
        for i, value in enumerate(values):
            ptr._v[i] = value


def _get(ptr, index=0):
    if ptr is None:
        return 0
    if isinstance(ptr, list):
        return ptr[index] if index < len(ptr) else 0
    cells = getattr(ptr, "v", None)
    if isinstance(cells, list):
        return cells[index] if index < len(cells) else 0
    return ptr


class MTypeId:
    """A node type's numeric id, a prefix and an id."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, prefix=0, id=None):
        if hasattr(prefix, "_id"):
            self._id = int(prefix._id)
            self._prefix = int(getattr(prefix, "_prefix", 0))
        elif id is not None:
            self._prefix = int(prefix)
            self._id = (int(prefix) << 8) | int(id)
        else:
            self._prefix = 0
            self._id = int(prefix)

    def id(self, status=None):
        _st(status)
        return self._id

    def prefix(self, status=None):
        _st(status)
        return getattr(self, "_prefix", 0)

    def __eq__(self, other):
        return hasattr(other, "_id") and self._id == other._id

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self._id)

    def __int__(self):
        return self._id

    @staticmethod
    def className():
        return "MTypeId"

    def __repr__(self):
        return "aztek.OpenAztek.MTypeId(0x%x)" % self._id


class MCommonSystemUtils:
    """The environment and directory calls of the C++ helper."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    @staticmethod
    def getEnv(variable, result=None, status=None):
        # The C++ has two forms: getEnv(name, MStatus*) -> MString, and getEnv(name, MString&, MStatus*).
        if isinstance(result, MStatus) or result is None and status is None:
            st = result if isinstance(result, MStatus) else None
            value = _os.environ.get(str(variable))
            _st(st, MStatus.kSuccess if value is not None else MStatus.kNotFound)
            return MString(value or "")
        value = _os.environ.get(str(variable), "")
        _out_text(result, value)
        _st(status)
        return MString(value)

    @staticmethod
    def putEnv(variable, value):
        _os.environ[str(variable)] = str(value)
        return MStatus()

    @staticmethod
    def makeDirectory(path):
        try:
            _os.makedirs(str(path), exist_ok=True)
        except OSError:
            return MStatus(MStatus.kFailure)
        return MStatus()

    @staticmethod
    def className():
        return "MCommonSystemUtils"


class MStringResourceId:
    """A plug-in string's identity: plugin id, key and default text."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, pluginId="", key="", defaultValue=""):
        if isinstance(pluginId, MStringResourceId):
            self.pluginId, self.key, self.defaultValue = pluginId.pluginId, pluginId.key, pluginId.defaultValue
        else:
            self.pluginId = str(pluginId)
            self.key = str(key)
            self.defaultValue = MString(defaultValue)

    def __eq__(self, other):
        return isinstance(other, MStringResourceId) and (self.pluginId, self.key, str(self.defaultValue)) == (
            other.pluginId,
            other.key,
            str(other.defaultValue),
        )

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash((self.pluginId, self.key, str(self.defaultValue)))

    def __repr__(self):
        return "aztek.OpenAztek.MStringResourceId(%r, %r, %r)" % (self.pluginId, self.key, str(self.defaultValue))


class MStringResource:
    """The plug-in string table: registered defaults are handed back by their id."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    _table = {}

    def __init__(self):
        self._ids = []

    @staticmethod
    def _identity(resource_id):
        if isinstance(resource_id, MStringResourceId):
            return (resource_id.pluginId, resource_id.key), resource_id.defaultValue
        if isinstance(resource_id, (tuple, list)) and len(resource_id) >= 3:
            return (str(resource_id[0]), str(resource_id[1])), MString(resource_id[2])
        try:
            return (str(resource_id.pluginId), str(resource_id.key)), MString(resource_id.defaultValue)
        except AttributeError:
            _fail("(kInvalidParameter): A string resource id is its pluginId, key and defaultValue")

    @staticmethod
    def registerString(resource_id):
        key, default = MStringResource._identity(resource_id)
        MStringResource._table[key] = MString(default)
        return MStatus()

    @staticmethod
    def getString(resource_id, status=None):
        key, _default = MStringResource._identity(resource_id)
        value = MStringResource._table.get(key)
        if value is None:
            _st(status, MStatus.kFailure)
            return MString("")
        _st(status)
        return MString(value)

    @staticmethod
    def className():
        return "MStringResource"


# ---------------------------------------------------------------------------------------------------------------------
# Node kinds. The table is built from the reference constants, so a type name maps to the kind the C++ gives it.

_SPECIAL_TYPE_FN = {
    "objectSet": "kSet",
    "displayLayer": "kDisplayLayer",
    "animCurveTL": "kAnimCurveTimeToDistance",
    "animCurveTA": "kAnimCurveTimeToAngular",
    "animCurveTT": "kAnimCurveTimeToTime",
    "animCurveTU": "kAnimCurveTimeToUnitless",
    "animCurveUL": "kAnimCurveUnitlessToDistance",
    "animCurveUA": "kAnimCurveUnitlessToAngular",
    "animCurveUT": "kAnimCurveUnitlessToTime",
    "animCurveUU": "kAnimCurveUnitlessToUnitless",
    "mesh": "kMesh",
    "nurbsCurve": "kNurbsCurve",
    "nurbsSurface": "kNurbsSurface",
    "dependencyNode": "kDependencyNode",
    "dagNode": "kDagNode",
    "shape": "kShape",
    "transform": "kTransform",
    "joint": "kJoint",
    "camera": "kCamera",
    "locator": "kLocator",
    "ikHandle": "kIkHandle",
    "ikEffector": "kIkEffector",
    "skinCluster": "kSkinClusterFilter",
    "blendShape": "kBlendShape",
    "cluster": "kCluster",
    "polyCube": "kPolyCube",
    "polySphere": "kPolySphere",
    "polyCylinder": "kPolyCylinder",
    "polyCone": "kPolyCone",
    "polyPlane": "kPolyMesh",
    "polyTorus": "kPolyTorus",
    "particle": "kParticle",
}

# Kinds whose C++ parent kinds a value also answers to.
_FN_PARENTS = {
    "kMesh": ("kSurface", "kGeometric", "kShape", "kDagNode", "kDependencyNode"),
    "kNurbsCurve": ("kCurve", "kGeometric", "kShape", "kDagNode", "kDependencyNode"),
    "kNurbsSurface": ("kSurface", "kGeometric", "kShape", "kDagNode", "kDependencyNode"),
    "kLocator": ("kShape", "kDagNode", "kDependencyNode"),
    "kCamera": ("kShape", "kDagNode", "kDependencyNode"),
    "kShape": ("kDagNode", "kDependencyNode"),
    "kJoint": ("kTransform", "kDagNode", "kDependencyNode"),
    "kIkHandle": ("kTransform", "kDagNode", "kDependencyNode"),
    "kIkEffector": ("kTransform", "kDagNode", "kDependencyNode"),
    "kTransform": ("kDagNode", "kDependencyNode"),
    "kDagNode": ("kDependencyNode",),
    "kSkinClusterFilter": ("kGeometryFilt",),
    "kBlendShape": ("kGeometryFilt",),
    "kCluster": ("kGeometryFilt",),
    "kPolyCube": ("kPolyPrimitive",),
    "kPolySphere": ("kPolyPrimitive",),
    "kPolyCylinder": ("kPolyPrimitive",),
    "kPolyCone": ("kPolyPrimitive",),
    "kPolyMesh": ("kPolyPrimitive",),
    "kPolyTorus": ("kPolyPrimitive",),
    "kMeshVertComponent": ("kMeshComponent", "kSingleIndexedComponent", "kComponent"),
    "kMeshEdgeComponent": ("kMeshComponent", "kSingleIndexedComponent", "kComponent"),
    "kMeshPolygonComponent": ("kMeshComponent", "kSingleIndexedComponent", "kComponent"),
    "kMeshMapComponent": ("kMeshComponent", "kSingleIndexedComponent", "kComponent"),
    "kMeshVtxFaceComponent": ("kMeshComponent", "kDoubleIndexedComponent", "kComponent"),
    "kCurveCVComponent": ("kSingleIndexedComponent", "kComponent"),
    "kCurveEPComponent": ("kSingleIndexedComponent", "kComponent"),
}


class MFn:
    """The reference's object kinds, generated from the 2022 enum Type in the module reference.

    The numbers are the enum's own: kInvalid starts at 0 and each name after it is the one before
    plus one, with kLast before the four Long spellings that alias the Int kinds. The class is a
    plain namespace of constants and does not inherit the 2.0 MFn.
    """

    __module__ = "aztek.OpenAztek"

    kInvalid = 0
    kBase = 1
    kNamedObject = 2
    kModel = 3
    kDependencyNode = 4
    kAddDoubleLinear = 5
    kAffect = 6
    kAnimCurve = 7
    kAnimCurveTimeToAngular = 8
    kAnimCurveTimeToDistance = 9
    kAnimCurveTimeToTime = 10
    kAnimCurveTimeToUnitless = 11
    kAnimCurveUnitlessToAngular = 12
    kAnimCurveUnitlessToDistance = 13
    kAnimCurveUnitlessToTime = 14
    kAnimCurveUnitlessToUnitless = 15
    kResultCurve = 16
    kResultCurveTimeToAngular = 17
    kResultCurveTimeToDistance = 18
    kResultCurveTimeToTime = 19
    kResultCurveTimeToUnitless = 20
    kAngleBetween = 21
    kAudio = 22
    kBackground = 23
    kColorBackground = 24
    kFileBackground = 25
    kRampBackground = 26
    kBlend = 27
    kBlendTwoAttr = 28
    kBlendWeighted = 29
    kBlendDevice = 30
    kBlendColors = 31
    kBump = 32
    kBump3d = 33
    kCameraView = 34
    kChainToSpline = 35
    kChoice = 36
    kCondition = 37
    kContrast = 38
    kClampColor = 39
    kCreate = 40
    kAlignCurve = 41
    kAlignSurface = 42
    kAttachCurve = 43
    kAttachSurface = 44
    kAvgCurves = 45
    kAvgSurfacePoints = 46
    kAvgNurbsSurfacePoints = 47
    kBevel = 48
    kBirailSrf = 49
    kDPbirailSrf = 50
    kMPbirailSrf = 51
    kSPbirailSrf = 52
    kBoundary = 53
    kCircle = 54
    kCloseCurve = 55
    kClosestPointOnSurface = 56
    kCloseSurface = 57
    kCurveFromSurface = 58
    kCurveFromSurfaceBnd = 59
    kCurveFromSurfaceCoS = 60
    kCurveFromSurfaceIso = 61
    kCurveInfo = 62
    kDetachCurve = 63
    kDetachSurface = 64
    kExtendCurve = 65
    kExtendSurface = 66
    kExtrude = 67
    kFFblendSrf = 68
    kFFfilletSrf = 69
    kFilletCurve = 70
    kFitBspline = 71
    kFlow = 72
    kHardenPointCurve = 73
    kIllustratorCurve = 74
    kInsertKnotCrv = 75
    kInsertKnotSrf = 76
    kIntersectSurface = 77
    kNurbsTesselate = 78
    kNurbsPlane = 79
    kNurbsCube = 80
    kOffsetCos = 81
    kOffsetCurve = 82
    kPlanarTrimSrf = 83
    kPointOnCurveInfo = 84
    kPointOnSurfaceInfo = 85
    kPrimitive = 86
    kProjectCurve = 87
    kProjectTangent = 88
    kRBFsurface = 89
    kRebuildCurve = 90
    kRebuildSurface = 91
    kReverseCurve = 92
    kReverseSurface = 93
    kRevolve = 94
    kRevolvedPrimitive = 95
    kCone = 96
    kRenderCone = 97
    kCylinder = 98
    kSphere = 99
    kSkin = 100
    kStitchSrf = 101
    kSubCurve = 102
    kSurfaceInfo = 103
    kTextCurves = 104
    kTrim = 105
    kUntrim = 106
    kDagNode = 107
    kProxy = 108
    kUnderWorld = 109
    kTransform = 110
    kAimConstraint = 111
    kLookAt = 112
    kGeometryConstraint = 113
    kGeometryVarGroup = 114
    kAnyGeometryVarGroup = 115
    kCurveVarGroup = 116
    kMeshVarGroup = 117
    kSurfaceVarGroup = 118
    kIkEffector = 119
    kIkHandle = 120
    kJoint = 121
    kManipulator3D = 122
    kArrowManip = 123
    kAxesActionManip = 124
    kBallProjectionManip = 125
    kCircleManip = 126
    kScreenAlignedCircleManip = 127
    kCircleSweepManip = 128
    kConcentricProjectionManip = 129
    kCubicProjectionManip = 130
    kCylindricalProjectionManip = 131
    kDiscManip = 132
    kFreePointManip = 133
    kCenterManip = 134
    kLimitManip = 135
    kEnableManip = 136
    kFreePointTriadManip = 137
    kPropMoveTriadManip = 138
    kTowPointManip = 139
    kPolyCreateToolManip = 140
    kPolySplitToolManip = 141
    kGeometryOnLineManip = 142
    kCameraPlaneManip = 143
    kToggleOnLineManip = 144
    kStateManip = 145
    kIsoparmManip = 146
    kLineManip = 147
    kManipContainer = 148
    kAverageCurveManip = 149
    kBarnDoorManip = 150
    kBevelManip = 151
    kBlendManip = 152
    kButtonManip = 153
    kCameraManip = 154
    kCoiManip = 155
    kCpManip = 156
    kCreateCVManip = 157
    kCreateEPManip = 158
    kCurveEdManip = 159
    kCurveSegmentManip = 160
    kDirectionManip = 161
    kDofManip = 162
    kDropoffManip = 163
    kExtendCurveDistanceManip = 164
    kExtrudeManip = 165
    kIkSplineManip = 166
    kIkRPManip = 167
    kJointClusterManip = 168
    kLightManip = 169
    kMotionPathManip = 170
    kOffsetCosManip = 171
    kOffsetCurveManip = 172
    kProjectionManip = 173
    kPolyProjectionManip = 174
    kProjectionUVManip = 175
    kProjectionMultiManip = 176
    kProjectTangentManip = 177
    kPropModManip = 178
    kQuadPtOnLineManip = 179
    kRbfSrfManip = 180
    kReverseCurveManip = 181
    kReverseCrvManip = 182
    kReverseSurfaceManip = 183
    kRevolveManip = 184
    kRevolvedPrimitiveManip = 185
    kSpotManip = 186
    kSpotCylinderManip = 187
    kTriplanarProjectionManip = 188
    kTrsManip = 189
    kDblTrsManip = 190
    kPivotManip2D = 191
    kManip2DContainer = 192
    kPolyMoveUVManip = 193
    kPolyMappingManip = 194
    kPolyModifierManip = 195
    kPolyMoveVertexManip = 196
    kPolyVertexNormalManip = 197
    kTexSmudgeUVManip = 198
    kTexLatticeDeformManip = 199
    kTexLattice = 200
    kTexSmoothManip = 201
    kTrsTransManip = 202
    kTrsInsertManip = 203
    kTrsXformManip = 204
    kManipulator2D = 205
    kTranslateManip2D = 206
    kPlanarProjectionManip = 207
    kPointOnCurveManip = 208
    kTowPointOnCurveManip = 209
    kMarkerManip = 210
    kPointOnLineManip = 211
    kPointOnSurfaceManip = 212
    kTranslateUVManip = 213
    kRotateBoxManip = 214
    kRotateManip = 215
    kHandleRotateManip = 216
    kRotateLimitsManip = 217
    kScaleLimitsManip = 218
    kScaleManip = 219
    kScalingBoxManip = 220
    kScriptManip = 221
    kSphericalProjectionManip = 222
    kTextureManip3D = 223
    kToggleManip = 224
    kTranslateBoxManip = 225
    kTranslateLimitsManip = 226
    kTranslateManip = 227
    kTrimManip = 228
    kJointTranslateManip = 229
    kManipulator = 230
    kCirclePointManip = 231
    kDimensionManip = 232
    kFixedLineManip = 233
    kLightProjectionGeometry = 234
    kLineArrowManip = 235
    kPointManip = 236
    kTriadManip = 237
    kNormalConstraint = 238
    kOrientConstraint = 239
    kPointConstraint = 240
    kSymmetryConstraint = 241
    kParentConstraint = 242
    kPoleVectorConstraint = 243
    kScaleConstraint = 244
    kTangentConstraint = 245
    kUnknownTransform = 246
    kWorld = 247
    kShape = 248
    kBaseLattice = 249
    kCamera = 250
    kCluster = 251
    kSoftMod = 252
    kCollision = 253
    kDummy = 254
    kEmitter = 255
    kField = 256
    kAir = 257
    kDrag = 258
    kGravity = 259
    kNewton = 260
    kRadial = 261
    kTurbulence = 262
    kUniform = 263
    kVortex = 264
    kGeometric = 265
    kCurve = 266
    kNurbsCurve = 267
    kNurbsCurveGeom = 268
    kDimension = 269
    kAngle = 270
    kAnnotation = 271
    kDistance = 272
    kArcLength = 273
    kRadius = 274
    kParamDimension = 275
    kDirectedDisc = 276
    kRenderRect = 277
    kEnvFogShape = 278
    kLattice = 279
    kLatticeGeom = 280
    kLocator = 281
    kDropoffLocator = 282
    kMarker = 283
    kOrientationMarker = 284
    kPositionMarker = 285
    kOrientationLocator = 286
    kTrimLocator = 287
    kPlane = 288
    kSketchPlane = 289
    kGroundPlane = 290
    kOrthoGrid = 291
    kSprite = 292
    kSurface = 293
    kNurbsSurface = 294
    kNurbsSurfaceGeom = 295
    kMesh = 296
    kMeshGeom = 297
    kRenderSphere = 298
    kFlexor = 299
    kClusterFlexor = 300
    kGuideLine = 301
    kLight = 302
    kAmbientLight = 303
    kNonAmbientLight = 304
    kAreaLight = 305
    kLinearLight = 306
    kNonExtendedLight = 307
    kDirectionalLight = 308
    kPointLight = 309
    kSpotLight = 310
    kParticle = 311
    kPolyToolFeedbackShape = 312
    kRigidConstraint = 313
    kRigid = 314
    kSpring = 315
    kUnknownDag = 316
    kDefaultLightList = 317
    kDeleteComponent = 318
    kDispatchCompute = 319
    kShadingEngine = 320
    kDisplacementShader = 321
    kDistanceBetween = 322
    kDOF = 323
    kDummyConnectable = 324
    kDynamicsController = 325
    kGeoConnectable = 326
    kExpression = 327
    kExtract = 328
    kFilter = 329
    kFilterClosestSample = 330
    kFilterEuler = 331
    kFilterSimplify = 332
    kGammaCorrect = 333
    kGeometryFilt = 334
    kBendLattice = 335
    kBlendShape = 336
    kCombinationShape = 337
    kBulgeLattice = 338
    kFFD = 339
    kFfdDualBase = 340
    kRigidDeform = 341
    kSculpt = 342
    kTextureDeformer = 343
    kTextureDeformerHandle = 344
    kTweak = 345
    kWeightGeometryFilt = 346
    kClusterFilter = 347
    kSoftModFilter = 348
    kJointCluster = 349
    kDeltaMush = 350
    kTension = 351
    kMorph = 352
    kSolidify = 353
    kProximityWrap = 354
    kWire = 355
    kGroupId = 356
    kGroupParts = 357
    kGuide = 358
    kHsvToRgb = 359
    kHyperGraphInfo = 360
    kHyperLayout = 361
    kHyperView = 362
    kIkSolver = 363
    kMCsolver = 364
    kPASolver = 365
    kSCsolver = 366
    kRPsolver = 367
    kSplineSolver = 368
    kIkSystem = 369
    kImagePlane = 370
    kLambert = 371
    kReflect = 372
    kBlinn = 373
    kPhong = 374
    kPhongExplorer = 375
    kLayeredShader = 376
    kStandardSurface = 377
    kLightInfo = 378
    kLeastSquares = 379
    kLightFogMaterial = 380
    kEnvFogMaterial = 381
    kLightList = 382
    kLightSource = 383
    kLuminance = 384
    kMakeGroup = 385
    kMaterial = 386
    kDiffuseMaterial = 387
    kLambertMaterial = 388
    kBlinnMaterial = 389
    kPhongMaterial = 390
    kLightSourceMaterial = 391
    kMaterialInfo = 392
    kMaterialTemplate = 393
    kMatrixAdd = 394
    kMatrixHold = 395
    kMatrixMult = 396
    kMatrixPass = 397
    kMatrixWtAdd = 398
    kMidModifier = 399
    kMidModifierWithMatrix = 400
    kPolyBevel = 401
    kPolyTweak = 402
    kPolyAppend = 403
    kPolyChipOff = 404
    kPolyCloseBorder = 405
    kPolyCollapseEdge = 406
    kPolyCollapseF = 407
    kPolyCylProj = 408
    kPolyDelEdge = 409
    kPolyDelFacet = 410
    kPolyDelVertex = 411
    kPolyExtrudeFacet = 412
    kPolyMapCut = 413
    kPolyMapDel = 414
    kPolyMapSew = 415
    kPolyMergeEdge = 416
    kPolyMergeFacet = 417
    kPolyMoveEdge = 418
    kPolyMoveFacet = 419
    kPolyMoveFacetUV = 420
    kPolyMoveUV = 421
    kPolyMoveVertex = 422
    kPolyMoveVertexUV = 423
    kPolyNormal = 424
    kPolyPlanProj = 425
    kPolyProj = 426
    kPolyQuad = 427
    kPolySmooth = 428
    kPolySoftEdge = 429
    kPolySphProj = 430
    kPolySplit = 431
    kPolySubdEdge = 432
    kPolySubdFacet = 433
    kPolyTriangulate = 434
    kPolyCreator = 435
    kPolyPrimitive = 436
    kPolyCone = 437
    kPolyCube = 438
    kPolyCylinder = 439
    kPolyMesh = 440
    kPolySphere = 441
    kPolyTorus = 442
    kPolyCreateFacet = 443
    kPolyUnite = 444
    kMotionPath = 445
    kPluginMotionPathNode = 446
    kMultilisterLight = 447
    kMultiplyDivide = 448
    kOldGeometryConstraint = 449
    kOpticalFX = 450
    kParticleAgeMapper = 451
    kParticleCloud = 452
    kParticleColorMapper = 453
    kParticleIncandecenceMapper = 454
    kParticleTransparencyMapper = 455
    kPartition = 456
    kPlace2dTexture = 457
    kPlace3dTexture = 458
    kPluginDependNode = 459
    kPluginLocatorNode = 460
    kPlusMinusAverage = 461
    kPointMatrixMult = 462
    kPolySeparate = 463
    kPostProcessList = 464
    kProjection = 465
    kRecord = 466
    kRenderUtilityList = 467
    kReverse = 468
    kRgbToHsv = 469
    kRigidSolver = 470
    kSet = 471
    kTextureBakeSet = 472
    kVertexBakeSet = 473
    kSetRange = 474
    kShaderGlow = 475
    kShaderList = 476
    kShadingMap = 477
    kSamplerInfo = 478
    kShapeFragment = 479
    kSimpleVolumeShader = 480
    kSl60 = 481
    kSnapshot = 482
    kStoryBoard = 483
    kSummaryObject = 484
    kSuper = 485
    kControl = 486
    kSurfaceLuminance = 487
    kSurfaceShader = 488
    kTextureList = 489
    kTextureEnv = 490
    kEnvBall = 491
    kEnvCube = 492
    kEnvChrome = 493
    kEnvSky = 494
    kEnvSphere = 495
    kTexture2d = 496
    kBulge = 497
    kChecker = 498
    kCloth = 499
    kFileTexture = 500
    kFractal = 501
    kGrid = 502
    kMountain = 503
    kRamp = 504
    kStencil = 505
    kWater = 506
    kTexture3d = 507
    kBrownian = 508
    kCloud = 509
    kCrater = 510
    kGranite = 511
    kLeather = 512
    kMarble = 513
    kRock = 514
    kSnow = 515
    kSolidFractal = 516
    kStucco = 517
    kTxSl = 518
    kWood = 519
    kTime = 520
    kTimeToUnitConversion = 521
    kRenderSetup = 522
    kRenderGlobals = 523
    kRenderGlobalsList = 524
    kRenderQuality = 525
    kResolution = 526
    kHardwareRenderGlobals = 527
    kArrayMapper = 528
    kUnitConversion = 529
    kUnitToTimeConversion = 530
    kUseBackground = 531
    kUnknown = 532
    kVectorProduct = 533
    kVolumeShader = 534
    kComponent = 535
    kCurveCVComponent = 536
    kCurveEPComponent = 537
    kCurveKnotComponent = 538
    kCurveParamComponent = 539
    kIsoparmComponent = 540
    kPivotComponent = 541
    kSurfaceCVComponent = 542
    kSurfaceEPComponent = 543
    kSurfaceKnotComponent = 544
    kEdgeComponent = 545
    kLatticeComponent = 546
    kSurfaceRangeComponent = 547
    kDecayRegionCapComponent = 548
    kDecayRegionComponent = 549
    kMeshComponent = 550
    kMeshEdgeComponent = 551
    kMeshPolygonComponent = 552
    kMeshFrEdgeComponent = 553
    kMeshVertComponent = 554
    kMeshFaceVertComponent = 555
    kOrientationComponent = 556
    kSubVertexComponent = 557
    kMultiSubVertexComponent = 558
    kSetGroupComponent = 559
    kDynParticleSetComponent = 560
    kSelectionItem = 561
    kDagSelectionItem = 562
    kNonDagSelectionItem = 563
    kItemList = 564
    kAttribute = 565
    kNumericAttribute = 566
    kDoubleAngleAttribute = 567
    kFloatAngleAttribute = 568
    kDoubleLinearAttribute = 569
    kFloatLinearAttribute = 570
    kTimeAttribute = 571
    kEnumAttribute = 572
    kUnitAttribute = 573
    kTypedAttribute = 574
    kCompoundAttribute = 575
    kGenericAttribute = 576
    kLightDataAttribute = 577
    kMatrixAttribute = 578
    kFloatMatrixAttribute = 579
    kMessageAttribute = 580
    kPlugin = 581
    kData = 582
    kComponentListData = 583
    kDoubleArrayData = 584
    kIntArrayData = 585
    kUintArrayData = 586
    kLatticeData = 587
    kMatrixData = 588
    kMeshData = 589
    kNurbsSurfaceData = 590
    kNurbsCurveData = 591
    kNumericData = 592
    kData2Double = 593
    kData2Float = 594
    kData2Int = 595
    kData2Short = 596
    kData3Double = 597
    kData3Float = 598
    kData3Int = 599
    kData3Short = 600
    kPluginData = 601
    kPointArrayData = 602
    kMatrixArrayData = 603
    kSphereData = 604
    kStringData = 605
    kStringArrayData = 606
    kVectorArrayData = 607
    kSelectionList = 608
    kTransformGeometry = 609
    kCommEdgePtManip = 610
    kCommEdgeOperManip = 611
    kCommEdgeSegmentManip = 612
    kCommCornerManip = 613
    kCommCornerOperManip = 614
    kPluginDeformerNode = 615
    kTorus = 616
    kPolyBoolOp = 617
    kSingleShadingSwitch = 618
    kDoubleShadingSwitch = 619
    kTripleShadingSwitch = 620
    kNurbsSquare = 621
    kAnisotropy = 622
    kNonLinear = 623
    kDeformFunc = 624
    kDeformBend = 625
    kDeformTwist = 626
    kDeformSquash = 627
    kDeformFlare = 628
    kDeformSine = 629
    kDeformWave = 630
    kDeformBendManip = 631
    kDeformTwistManip = 632
    kDeformSquashManip = 633
    kDeformFlareManip = 634
    kDeformSineManip = 635
    kDeformWaveManip = 636
    kSoftModManip = 637
    kDistanceManip = 638
    kScript = 639
    kCurveFromMeshEdge = 640
    kCurveCurveIntersect = 641
    kNurbsCircular3PtArc = 642
    kNurbsCircular2PtArc = 643
    kOffsetSurface = 644
    kRoundConstantRadius = 645
    kRoundRadiusManip = 646
    kRoundRadiusCrvManip = 647
    kRoundConstantRadiusManip = 648
    kThreePointArcManip = 649
    kTwoPointArcManip = 650
    kTextButtonManip = 651
    kOffsetSurfaceManip = 652
    kImageData = 653
    kImageLoad = 654
    kImageSave = 655
    kImageNetSrc = 656
    kImageNetDest = 657
    kImageRender = 658
    kImageAdd = 659
    kImageDiff = 660
    kImageMultiply = 661
    kImageOver = 662
    kImageUnder = 663
    kImageColorCorrect = 664
    kImageBlur = 665
    kImageFilter = 666
    kImageDepth = 667
    kImageDisplay = 668
    kImageView = 669
    kImageMotionBlur = 670
    kViewColorManager = 671
    kMatrixFloatData = 672
    kSkinShader = 673
    kComponentManip = 674
    kSelectionListData = 675
    kObjectFilter = 676
    kObjectMultiFilter = 677
    kObjectNameFilter = 678
    kObjectTypeFilter = 679
    kObjectAttrFilter = 680
    kObjectRenderFilter = 681
    kObjectScriptFilter = 682
    kSelectionListOperator = 683
    kSubdiv = 684
    kPolyToSubdiv = 685
    kSkinClusterFilter = 686
    kCharacter = 687
    kCharacterOffset = 688
    kDagPose = 689
    kStitchAsNurbsShell = 690
    kExplodeNurbsShell = 691
    kNurbsBoolean = 692
    kStitchSrfManip = 693
    kForceUpdateManip = 694
    kPluginManipContainer = 695
    kPolySewEdge = 696
    kPolyMergeVert = 697
    kPolySmoothFacet = 698
    kSmoothCurve = 699
    kGlobalStitch = 700
    kSubdivCVComponent = 701
    kSubdivEdgeComponent = 702
    kSubdivFaceComponent = 703
    kUVManip2D = 704
    kTranslateUVManip2D = 705
    kRotateUVManip2D = 706
    kScaleUVManip2D = 707
    kPolyTweakUV = 708
    kMoveUVShellManip2D = 709
    kPluginShape = 710
    kGeometryData = 711
    kSingleIndexedComponent = 712
    kDoubleIndexedComponent = 713
    kTripleIndexedComponent = 714
    kExtendSurfaceDistanceManip = 715
    kSquareSrf = 716
    kSquareSrfManip = 717
    kSubdivToPoly = 718
    kDynBase = 719
    kDynEmitterManip = 720
    kDynFieldsManip = 721
    kDynBaseFieldManip = 722
    kDynAirManip = 723
    kDynNewtonManip = 724
    kDynTurbulenceManip = 725
    kDynSpreadManip = 726
    kDynAttenuationManip = 727
    kDynArrayAttrsData = 728
    kPluginFieldNode = 729
    kPluginEmitterNode = 730
    kPluginSpringNode = 731
    kDisplayLayer = 732
    kDisplayLayerManager = 733
    kPolyColorPerVertex = 734
    kCreateColorSet = 735
    kDeleteColorSet = 736
    kCopyColorSet = 737
    kBlendColorSet = 738
    kPolyColorMod = 739
    kPolyColorDel = 740
    kCharacterMappingData = 741
    kDynSweptGeometryData = 742
    kWrapFilter = 743
    kMeshVtxFaceComponent = 744
    kBinaryData = 745
    kAttribute2Double = 746
    kAttribute2Float = 747
    kAttribute2Short = 748
    kAttribute2Int = 749
    kAttribute3Double = 750
    kAttribute3Float = 751
    kAttribute3Short = 752
    kAttribute3Int = 753
    kReference = 754
    kBlindData = 755
    kBlindDataTemplate = 756
    kPolyBlindData = 757
    kPolyNormalPerVertex = 758
    kNurbsToSubdiv = 759
    kPluginIkSolver = 760
    kInstancer = 761
    kMoveVertexManip = 762
    kStroke = 763
    kBrush = 764
    kStrokeGlobals = 765
    kPluginGeometryData = 766
    kLightLink = 767
    kDynGlobals = 768
    kPolyReduce = 769
    kLodThresholds = 770
    kChooser = 771
    kLodGroup = 772
    kMultDoubleLinear = 773
    kFourByFourMatrix = 774
    kTowPointOnSurfaceManip = 775
    kSurfaceEdManip = 776
    kSurfaceFaceComponent = 777
    kClipScheduler = 778
    kClipLibrary = 779
    kSubSurface = 780
    kSmoothTangentSrf = 781
    kRenderPass = 782
    kRenderPassSet = 783
    kRenderLayer = 784
    kRenderLayerManager = 785
    kPassContributionMap = 786
    kPrecompExport = 787
    kRenderTarget = 788
    kRenderedImageSource = 789
    kImageSource = 790
    kPolyFlipEdge = 791
    kPolyExtrudeEdge = 792
    kAnimBlend = 793
    kAnimBlendInOut = 794
    kPolyAppendVertex = 795
    kUvChooser = 796
    kSubdivCompId = 797
    kVolumeAxis = 798
    kDeleteUVSet = 799
    kSubdHierBlind = 800
    kSubdBlindData = 801
    kCharacterMap = 802
    kLayeredTexture = 803
    kSubdivCollapse = 804
    kParticleSamplerInfo = 805
    kCopyUVSet = 806
    kCreateUVSet = 807
    kClip = 808
    kPolySplitVert = 809
    kSubdivData = 810
    kSubdivGeom = 811
    kUInt64ArrayData = 812
    kInt64ArrayData = 813
    kPolySplitEdge = 814
    kSubdivReverseFaces = 815
    kMeshMapComponent = 816
    kSectionManip = 817
    kXsectionSubdivEdit = 818
    kSubdivToNurbs = 819
    kEditCurve = 820
    kEditCurveManip = 821
    kCrossSectionManager = 822
    kCreateSectionManip = 823
    kCrossSectionEditManip = 824
    kDropOffFunction = 825
    kSubdBoolean = 826
    kSubdModifyEdge = 827
    kModifyEdgeCrvManip = 828
    kModifyEdgeManip = 829
    kScalePointManip = 830
    kTransformBoxManip = 831
    kSymmetryLocator = 832
    kSymmetryMapVector = 833
    kSymmetryMapCurve = 834
    kCurveFromSubdivEdge = 835
    kCreateBPManip = 836
    kModifyEdgeBaseManip = 837
    kSubdExtrudeFace = 838
    kSubdivSurfaceVarGroup = 839
    kSfRevolveManip = 840
    kCurveFromSubdivFace = 841
    kUnused1 = 842
    kUnused2 = 843
    kUnused3 = 844
    kUnused4 = 845
    kUnused5 = 846
    kUnused6 = 847
    kPolyTransfer = 848
    kPolyAverageVertex = 849
    kPolyAutoProj = 850
    kPolyLayoutUV = 851
    kPolyMapSewMove = 852
    kSubdModifier = 853
    kSubdMoveVertex = 854
    kSubdMoveEdge = 855
    kSubdMoveFace = 856
    kSubdDelFace = 857
    kSnapshotShape = 858
    kSubdivMapComponent = 859
    kJiggleDeformer = 860
    kGlobalCacheControls = 861
    kDiskCache = 862
    kSubdCloseBorder = 863
    kSubdMergeVert = 864
    kBoxData = 865
    kBox = 866
    kRenderBox = 867
    kSubdSplitFace = 868
    kVolumeFog = 869
    kSubdTweakUV = 870
    kSubdMapCut = 871
    kSubdLayoutUV = 872
    kSubdMapSewMove = 873
    kOcean = 874
    kVolumeNoise = 875
    kSubdAutoProj = 876
    kSubdSubdivideFace = 877
    kNoise = 878
    kAttribute4Double = 879
    kData4Double = 880
    kSubdPlanProj = 881
    kSubdTweak = 882
    kSubdProjectionManip = 883
    kSubdMappingManip = 884
    kHardwareReflectionMap = 885
    kPolyNormalizeUV = 886
    kPolyFlipUV = 887
    kHwShaderNode = 888
    kPluginHardwareShader = 889
    kPluginHwShaderNode = 890
    kSubdAddTopology = 891
    kSubdCleanTopology = 892
    kImplicitCone = 893
    kImplicitSphere = 894
    kRampShader = 895
    kVolumeLight = 896
    kOceanShader = 897
    kBevelPlus = 898
    kStyleCurve = 899
    kPolyCut = 900
    kPolyPoke = 901
    kPolyWedgeFace = 902
    kPolyCutManipContainer = 903
    kPolyCutManip = 904
    kPolyMirrorManipContainer = 905
    kPolyPokeManip = 906
    kFluidTexture3D = 907
    kFluidTexture2D = 908
    kPolyMergeUV = 909
    kPolyStraightenUVBorder = 910
    kAlignManip = 911
    kPluginTransformNode = 912
    kFluid = 913
    kFluidGeom = 914
    kFluidData = 915
    kSmear = 916
    kStringShadingSwitch = 917
    kStudioClearCoat = 918
    kFluidEmitter = 919
    kHeightField = 920
    kGeoConnector = 921
    kSnapshotPath = 922
    kPluginObjectSet = 923
    kQuadShadingSwitch = 924
    kPolyExtrudeVertex = 925
    kPairBlend = 926
    kTextManip = 927
    kViewManip = 928
    kXformManip = 929
    kMute = 930
    kConstraint = 931
    kTrimWithBoundaries = 932
    kCurveFromMeshCoM = 933
    kFollicle = 934
    kHairSystem = 935
    kRemapValue = 936
    kRemapColor = 937
    kRemapHsv = 938
    kHairConstraint = 939
    kTimeFunction = 940
    kObjectBinFilter = 941
    kPolySmoothProxy = 942
    kPfxGeometry = 943
    kPfxHair = 944
    kHairTubeShader = 945
    kPsdFileTexture = 946
    kKeyframeDelta = 947
    kKeyframeDeltaMove = 948
    kKeyframeDeltaScale = 949
    kKeyframeDeltaAddRemove = 950
    kKeyframeDeltaBlockAddRemove = 951
    kKeyframeDeltaInfType = 952
    kKeyframeDeltaTangent = 953
    kKeyframeDeltaWeighted = 954
    kKeyframeDeltaBreakdown = 955
    kPolyMirror = 956
    kPolyCreaseEdge = 957
    kPolyPinUV = 958
    kHikEffector = 959
    kHikIKEffector = 960
    kHikFKJoint = 961
    kHikSolver = 962
    kHikHandle = 963
    kProxyManager = 964
    kPolyAutoProjManip = 965
    kPolyPrism = 966
    kPolyPyramid = 967
    kPolySplitRing = 968
    kPfxToon = 969
    kToonLineAttributes = 970
    kPolyDuplicateEdge = 971
    kFacade = 972
    kMaterialFacade = 973
    kEnvFacade = 974
    kAISEnvFacade = 975
    kLineModifier = 976
    kPolyArrow = 977
    kPolyPrimitiveMisc = 978
    kPolyPlatonicSolid = 979
    kPolyPipe = 980
    kHikFloorContactMarker = 981
    kHikGroundPlane = 982
    kPolyComponentData = 983
    kPolyHelix = 984
    kCacheFile = 985
    kHistorySwitch = 986
    kClosestPointOnMesh = 987
    kUVPin = 988
    kProximityPin = 989
    kTransferAttributes = 990
    kDynamicConstraint = 991
    kNComponent = 992
    kPolyBridgeEdge = 993
    kCacheableNode = 994
    kNucleus = 995
    kNBase = 996
    kCacheBase = 997
    kCacheBlend = 998
    kCacheTrack = 999
    kKeyframeRegionManip = 1000
    kCurveNormalizerAngle = 1001
    kCurveNormalizerLinear = 1002
    kHyperLayoutDG = 1003
    kPluginImagePlaneNode = 1004
    kNCloth = 1005
    kNParticle = 1006
    kNRigid = 1007
    kPluginParticleAttributeMapperNode = 1008
    kCameraSet = 1009
    kPluginCameraSet = 1010
    kContainer = 1011
    kFloatVectorArrayData = 1012
    kNObjectData = 1013
    kNObject = 1014
    kPluginConstraintNode = 1015
    kAsset = 1016
    kPolyEdgeToCurve = 1017
    kAnimLayer = 1018
    kBlendNodeBase = 1019
    kBlendNodeBoolean = 1020
    kBlendNodeDouble = 1021
    kBlendNodeDoubleAngle = 1022
    kBlendNodeDoubleLinear = 1023
    kBlendNodeEnum = 1024
    kBlendNodeFloat = 1025
    kBlendNodeFloatAngle = 1026
    kBlendNodeFloatLinear = 1027
    kBlendNodeInt16 = 1028
    kBlendNodeInt32 = 1029
    kBlendNodeAdditiveScale = 1030
    kBlendNodeAdditiveRotation = 1031
    kPluginManipulatorNode = 1032
    kNIdData = 1033
    kNId = 1034
    kFloatArrayData = 1035
    kMembrane = 1036
    kMergeVertsToolManip = 1037
    kUint64SingleIndexedComponent = 1038
    kPolyToolFeedbackManip = 1039
    kPolySelectEditFeedbackManip = 1040
    kWriteToFrameBuffer = 1041
    kWriteToColorBuffer = 1042
    kWriteToVectorBuffer = 1043
    kWriteToDepthBuffer = 1044
    kWriteToLabelBuffer = 1045
    kStereoCameraMaster = 1046
    kBlendNodeTime = 1047
    kCreateBezierManip = 1048
    kBezierCurve = 1049
    kBezierCurveData = 1050
    kNurbsCurveToBezier = 1051
    kBezierCurveToNurbs = 1052
    kPolySpinEdge = 1053
    kPolyHoleFace = 1054
    kPointOnPolyConstraint = 1055
    kPolyConnectComponents = 1056
    kSkinBinding = 1057
    kVolumeBindManip = 1058
    kVertexWeightSet = 1059
    kNearestPointOnCurve = 1060
    kColorProfile = 1061
    kAdskMaterial = 1062
    kContainerBase = 1063
    kDagContainer = 1064
    kPolyUVRectangle = 1065
    kHardwareRenderingGlobals = 1066
    kPolyProjectCurve = 1067
    kRenderingList = 1068
    kPolyExtrudeManip = 1069
    kPolyExtrudeManipContainer = 1070
    kThreadedDevice = 1071
    kClientDevice = 1072
    kPluginClientDevice = 1073
    kPluginThreadedDevice = 1074
    kTimeWarp = 1075
    kAssembly = 1076
    kClipGhostShape = 1077
    kClipToGhostData = 1078
    kMandelbrot = 1079
    kMandelbrot3D = 1080
    kGreasePlane = 1081
    kGreasePlaneRenderShape = 1082
    kGreasePencilSequence = 1083
    kEditMetadata = 1084
    kPolyEditEdgeFlow = 1085
    kFosterParent = 1086
    kSnapUVManip2D = 1087
    kToolContext = 1088
    kNLE = 1089
    kShrinkWrapFilter = 1090
    kEditsManager = 1091
    kPolyBevel2 = 1092
    kGeomBind = 1093
    kColorMgtGlobals = 1094
    kPolyBevel3 = 1095
    kTimeEditorClipBase = 1096
    kTimeEditorClipEvaluator = 1097
    kTimeEditorClip = 1098
    kTimeEditor = 1099
    kTimeEditorTracks = 1100
    kTimeEditorInterpolator = 1101
    kTimeEditorAnimSource = 1102
    kCaddyManipBase = 1103
    kPolyCaddyManip = 1104
    kPolyModifierManipContainer = 1105
    kPolyRemesh = 1106
    kPolyContourProj = 1107
    kContourProjectionManip = 1108
    kNodeGraphEditorInfo = 1109
    kNodeGraphEditorBookmarks = 1110
    kNodeGraphEditorBookmarkInfo = 1111
    kPluginSkinCluster = 1112
    kPluginGeometryFilter = 1113
    kPluginBlendShape = 1114
    kTrackInfoManager = 1115
    kPolyClean = 1116
    kShapeEditorManager = 1117
    kOceanDeformer = 1118
    kPoseInterpolatorManager = 1119
    kControllerTag = 1120
    kCustomEvaluatorClusterNode = 1121
    kPolyCircularize = 1122
    kLast = 1123
    kAttribute2Long = kAttribute2Int
    kAttribute3Long = kAttribute3Int
    kData2Long = kData2Int
    kData3Long = kData3Int


def _fn_table():
    table = {}
    for name, value in vars(MFn).items():
        if not name.startswith("k") or not isinstance(value, int):
            continue
        lower = name[1].lower() + name[2:]
        table.setdefault(lower, value)
    for type_name, const_name in _SPECIAL_TYPE_FN.items():
        value = getattr(MFn, const_name, None)
        if isinstance(value, int):
            table[type_name] = value
    return table


_FN_FOR_TYPE = _fn_table()
_FN_NAME_FOR_VALUE = {}
for _n, _v in vars(MFn).items():
    if _n.startswith("k") and isinstance(_v, int):
        _FN_NAME_FOR_VALUE.setdefault(_v, _n)
del _n, _v

# The 2.0 message layer's keyframe deltas still carry the 2.0 kind numbers; a 1.0 callback answers
# with the reference's 1.0 kind for the same delta.
_DELTA_2_VALUES = {
    950: 947,  # kKeyframeDelta
    951: 948,  # kKeyframeDeltaMove
    952: 949,  # kKeyframeDeltaScale
    953: 950,  # kKeyframeDeltaAddRemove
    954: 951,  # kKeyframeDeltaBlockAddRemove
    955: 952,  # kKeyframeDeltaInfType
    956: 953,  # kKeyframeDeltaTangent
    957: 954,  # kKeyframeDeltaWeighted
    958: 955,  # kKeyframeDeltaBreakdown
}


def _fn_named(const_name):
    return getattr(MFn, const_name, MFn.kInvalid)


class MObject:
    """A handle on a node, an attribute, a component or a data value."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    __slots__ = ("_kind", "_id", "_attr", "_comp", "_data", "_fn", "_source", "_state")

    def __init__(self, source=None):
        self._kind = None
        self._id = 0
        self._attr = None
        self._comp = None
        self._data = None
        self._fn = None
        self._source = None
        self._state = {}
        if source is not None and hasattr(source, "_kind") and hasattr(source, "_data"):
            self._kind = source._kind
            self._id = source._id
            self._attr = source._attr
            self._comp = source._comp
            self._data = source._data
            self._fn = source._fn
            self._source = source._source
            self._state = source._state

    def isNull(self):
        return self._kind is None

    def _node_info(self):
        if self._kind != "node" or not self._id:
            return None
        try:
            return _api("node.info", id=self._id)
        except RuntimeError:
            return None

    def _fns(self):
        kind = self._kind
        if kind == "world":
            return [MFn.kWorld]
        if kind == "node":
            info = self._node_info()
            if not info:
                return []
            found = []
            for type_name in info.get("chain", []):
                value = _FN_FOR_TYPE.get(type_name)
                if value is None:
                    continue
                if value not in found:
                    found.append(value)
                for parent_name in _FN_PARENTS.get(_FN_NAME_FOR_VALUE.get(value, ""), ()):
                    parent = _fn_named(parent_name)
                    if parent not in found:
                        found.append(parent)
            if not found:
                found.append(MFn.kDependencyNode)
            if info.get("owner"):
                found.insert(0, MFn.kPluginDependNode)
            return found
        if kind == "attr":
            if self._fn in (MFn.kAttribute3Double, MFn.kAttribute3Float, MFn.kAttribute2Double, MFn.kAttribute2Float):
                return [self._fn, MFn.kCompoundAttribute, MFn.kNumericAttribute, MFn.kAttribute]
            return [self._fn, MFn.kAttribute]
        if kind == "comp":
            return [self._fn] + [_fn_named(n) for n in _FN_PARENTS.get(_FN_NAME_FOR_VALUE.get(self._fn, ""), ("kComponent",))]
        if kind in ("data", "plugin"):
            fn = self._fn
            # The 2.0 message layer makes its keyframe deltas with the 2.0 kind numbers. A 1.0 callback
            # receives those objects, so answer the reference's 1.0 kind for them.
            fn = _DELTA_2_VALUES.get(fn, fn)
            return [fn] + [_fn_named(n) for n in _FN_PARENTS.get(_FN_NAME_FOR_VALUE.get(fn, ""), ())]
        return []

    def apiType(self):
        if self._kind is None:
            return MFn.kInvalid
        fns = self._fns()
        return fns[0] if fns else MFn.kDependencyNode

    def apiTypeStr(self):
        return _FN_NAME_FOR_VALUE.get(self.apiType(), "kInvalid")

    def isApiTypeStr(self, name):
        return self.apiTypeStr() == str(name)

    def hasFn(self, fn):
        if fn in (MFn.kBase, MFn.kNamedObject, MFn.kModel):
            return self._kind is not None
        if fn == MFn.kWorld:
            return self._kind == "world"
        if fn == MFn.kDependencyNode:
            return self._kind == "node"
        if fn == MFn.kDagNode:
            return self._kind == "node" and bool(self._node_info() and self._node_info().get("dag"))
        if fn == MFn.kAttribute:
            return self._kind == "attr"
        if fn == MFn.kComponent:
            return self._kind == "comp"
        if fn == MFn.kShape:
            info = self._node_info()
            return bool(info and ("shape" in info.get("chain", []) or any(t.endswith("Shape") for t in info.get("chain", []))))
        if fn == MFn.kTransform:
            info = self._node_info()
            return bool(info and "transform" in info.get("chain", []))
        return fn in self._fns()

    def __eq__(self, other):
        if not isinstance(other, MObject):
            return False
        if self._kind != other._kind:
            return False
        kind = self._kind
        if kind == "node":
            return self._id == other._id
        if kind == "attr":
            return _attr_name(self) == _attr_name(other)
        if kind == "comp":
            return self._fn == other._fn and self._comp == other._comp
        if kind == "data":
            return self._data is other._data
        return True

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        name = _attr_name(self) if self._kind == "attr" else None
        return hash((self._kind, self._id, name))

    def __repr__(self):
        return "<aztek.OpenAztek.MObject %s>" % (self.apiTypeStr(),)


MObject.kNullObj = MObject()


def _node_object(node_id):
    obj = MObject()
    obj._kind, obj._id = "node", int(node_id)
    return obj


def _world_object():
    obj = MObject()
    obj._kind = "world"
    return obj


def _check_node(obj):
    if not isinstance(obj, MObject) or obj._kind != "node" or not _api("node.exists", id=obj._id):
        _fail()
    return obj._id


def _node_id_named(name):
    try:
        return _api("node.find", name=str(name))
    except RuntimeError as error:
        _fail(str(error))


def _shape_below(node_id, wanted=None):
    info = _api("node.info", id=node_id)
    if "transform" not in info.get("chain", []):
        return node_id
    fallback = None
    for child in info.get("children", []):
        child_info = _api("node.info", id=child)
        if "transform" in child_info.get("chain", []) or not child_info.get("dag"):
            continue
        if wanted and wanted not in child_info.get("chain", []):
            continue
        if not child_info.get("intermediate"):
            return child
        fallback = fallback or child
    return fallback or node_id


def _attr_name(attribute):
    if isinstance(attribute, str):
        return attribute
    if isinstance(attribute, MObject) and attribute._kind == "attr":
        return attribute._attr if isinstance(attribute._attr, str) else attribute._attr.get("name")
    return None


def _attr_object(node_id, long_name, type_name):
    obj = MObject()
    obj._kind = "attr"
    obj._id = int(node_id)
    obj._attr = {"name": long_name, "type": type_name}
    obj._fn = MFn.kAttribute
    return obj


class MObjectHandle:
    """A handle that says whether the object it names is still alive."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, obj=None):
        self._o = MObject(obj) if obj is not None else MObject()

    def assign(self, obj):
        self._o = MObject(obj)
        return self

    def object(self):
        return MObject(self._o)

    def objectRef(self):
        return MObject(self._o)

    def isValid(self):
        if self._o._kind is None:
            return False
        return self._o._kind != "node" or bool(_api("node.exists", id=self._o._id))

    isAlive = isValid

    @staticmethod
    def objectHashCode(obj):
        obj = MObject(obj)
        return 0 if obj.isNull() else hash(obj) & 0xFFFFFFFF

    def hashCode(self):
        return MObjectHandle.objectHashCode(self._o)

    def __eq__(self, other):
        if isinstance(other, MObjectHandle):
            return self._o == other._o
        if isinstance(other, MObject):
            return self._o == other
        return False

    def __ne__(self, other):
        return not self == other

    __hash__ = None

    def __repr__(self):
        return "aztek.OpenAztek.MObjectHandle(%r)" % (self._o,)


class MObjectArray(_Array):
    """An array of MObjects, walked by position."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    _item = staticmethod(lambda x: MObject(x))
    _blank = staticmethod(MObject)

    def isSizeIncrement(self):
        return False

    def setSizeIncrement(self, value):
        return None

    def sizeIncrement(self):
        return 0

    @staticmethod
    def className():
        return "MObjectArray"


# ---------------------------------------------------------------------------------------------------------------------
# MDagPath


class MDagPath:
    """The chain of nodes from the world to one DAG node, and the queries the reference makes on it."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    kInvalid = 0

    def __init__(self, source=None):
        self._nodes = []
        if source is not None and hasattr(source, "_nodes"):
            self._nodes = list(source._nodes)
        elif isinstance(source, MObject) and source._kind == "node":
            self._nodes = MDagPath._of(_check_node(source))._nodes
        elif isinstance(source, int) and source:
            self._nodes = MDagPath._of(source)._nodes

    @staticmethod
    def _of(node_id):
        path = MDagPath()
        chain = []
        while node_id:
            chain.append(node_id)
            node_id = _api("node.info", id=node_id).get("parent", 0)
        path._nodes = chain[::-1]
        return path

    def _leaf(self):
        if not self._nodes:
            _fail("(kInvalidParameter): Object does not exist")
        return self._nodes[-1]

    def _info(self):
        return _api("node.info", id=self._leaf())

    # Construction and assignment

    def set(self, source):
        self._nodes = list(source._nodes)
        return None

    def assign(self, source):
        self._nodes = list(source._nodes)
        return None

    def copy(self, source):
        return self.assign(source)

    @staticmethod
    def getAPathTo(node, path=None, status=None):
        node_id = _check_node(node)
        info = _api("node.info", id=node_id)
        if not info.get("dag"):
            _st(status, MStatus.kInvalidParameter)
            _fail()
        made = MDagPath._of(node_id)
        _st(status)
        if path is not None:
            path._nodes = list(made._nodes)
            return None
        return made

    @staticmethod
    def getAllPathsTo(node, array=None, status=None):
        made = MDagPathArray([MDagPath.getAPathTo(node)])
        _st(status)
        if array is not None:
            array[:] = list(made)
            return None
        return made

    @staticmethod
    def matchTransform(source, target, relative, matrix, preserveOffsetParentMatrix=True, preservePivot=True, preservePivotOffset=False):
        delta = source.inclusiveMatrix().inverse() * target.inclusiveMatrix()
        world = relative.inclusiveMatrix() * delta
        local = MMatrix(world * relative.exclusiveMatrix().inverse())
        if matrix is not None:
            if hasattr(matrix, "_from_matrix"):
                matrix._from_matrix(list(local._m))
            elif hasattr(matrix, "_m"):
                matrix._m = list(local._m)
        return None

    @staticmethod
    def className():
        return "MDagPath"

    # State

    def isValid(self, status=None):
        ok = bool(self._nodes) and bool(_api("node.exists", id=self._nodes[-1]))
        _st(status, MStatus.kSuccess if ok else MStatus.kInvalidParameter)
        return ok

    def pathCount(self, status=None):
        ok = self.isValid()
        _st(status, MStatus.kSuccess if ok else MStatus.kInvalidParameter)
        return 1 if ok else 0

    def length(self, status=None):
        _st(status)
        return len(self._nodes)

    def node(self, status=None):
        if not self.isValid():
            _st(status, MStatus.kInvalidParameter)
            return MObject()
        _st(status)
        return _node_object(self._leaf())

    def transform(self, status=None):
        for node_id in reversed(self._nodes):
            if "transform" in _api("node.info", id=node_id).get("chain", []):
                _st(status)
                return _node_object(node_id)
        _st(status, MStatus.kInvalidParameter)
        _fail("(kInvalidParameter): Object does not exist")

    def apiType(self, status=None):
        _st(status)
        return self.node().apiType()

    def hasFn(self, fn, status=None):
        _st(status)
        return self.node().hasFn(fn)

    # Axes

    def childCount(self, status=None):
        _st(status)
        return len(self._info().get("children", []))

    def child(self, index, status=None):
        children = self._info().get("children", [])
        if not 0 <= int(index) < len(children):
            _st(status, MStatus.kInvalidParameter)
            raise IndexError("MDagPath child index out of range")
        _st(status)
        return _node_object(children[int(index)])

    def push(self, child, status=None):
        node_id = _check_node(child)
        if not self.isValid():
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Object does not exist")
        self._nodes.append(node_id)
        _st(status)
        return None

    def pop(self, count=1, status=None):
        count = int(count)
        if count == 0:
            _st(status)
            return None
        if count < 0 or count > len(self._nodes):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Cannot pop that many")
        del self._nodes[len(self._nodes) - count :]
        _st(status)
        return None

    def fullPathName(self, status=None):
        if not self.isValid():
            _st(status, MStatus.kInvalidParameter)
            return MString("")
        _st(status)
        return MString(self._info()["full"])

    def partialPathName(self, status=None):
        if not self.isValid():
            _st(status, MStatus.kInvalidParameter)
            return MString("")
        _st(status)
        return MString(self._info()["path"])

    def getAllPathsBelow(self, array=None, status=None):
        made = MDagPathArray()
        pending = list(self._info().get("children", []))
        while pending:
            node_id = pending.pop(0)
            made.append(MDagPath._of(node_id))
            pending[:0] = list(_api("node.info", id=node_id).get("children", []))
        _st(status)
        if array is not None:
            array[:] = list(made)
            return None
        return made

    def getPath(self, path=None, index=0, status=None):
        index = int(index)
        if self._nodes and 0 <= index < max(1, 1):
            made = MDagPath(self)
        else:
            made = MDagPath()
        _st(status, MStatus.kSuccess if made._nodes else MStatus.kInvalidParameter)
        if path is not None:
            path._nodes = list(made._nodes)
            return None
        return made

    def _shapes(self):
        out = []
        for child in self._info().get("children", []):
            info = _api("node.info", id=child)
            if "shape" in info.get("chain", []) or any(t.endswith("Shape") for t in info.get("chain", [])):
                out.append(child)
        return out

    def numberOfShapesDirectlyBelow(self, out=None, status=None):
        count = len(self._shapes())
        _put(out, count)
        _st(status)
        return count

    def extendToShape(self, status=None):
        if not self.isValid():
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Object does not exist")
        if "shape" in self._info().get("chain", []):
            _st(status)
            return self
        shapes = self._shapes()
        if not shapes:
            _st(status, MStatus.kFailure)
            _fail("(kFailure): Object has no shape below it")
        self._nodes.append(shapes[0])
        _st(status)
        return self

    def extendToShapeDirectlyBelow(self, index, status=None):
        shapes = self._shapes()
        index = int(index)
        if not shapes or not 0 <= index < len(shapes):
            _st(status, MStatus.kFailure)
            _fail("(kFailure): Object has no such shape below it")
        self._nodes.append(shapes[index])
        _st(status)
        return self

    # Matrices

    def _matrices(self):
        return _api("dag.matrices", id=self._leaf())

    def inclusiveMatrix(self, status=None):
        _st(status)
        return MMatrix(self._matrices()["world"])

    def exclusiveMatrix(self, status=None):
        _st(status)
        return MMatrix(self._matrices()["parent"])

    def inclusiveMatrixInverse(self, status=None):
        _st(status)
        return MMatrix(self.inclusiveMatrix().inverse())

    def exclusiveMatrixInverse(self, status=None):
        _st(status)
        return MMatrix(self.exclusiveMatrix().inverse())

    def matchLocalMatrix(self, matrix, preserveOffsetParentMatrix=True):
        return MMatrix(MMatrix(matrix) * self.exclusiveMatrix().inverse())

    # Instances and display

    def isInstanced(self, status=None):
        _st(status)
        return False

    def instanceNumber(self, status=None):
        _st(status)
        return 0

    def isVisible(self, status=None):
        _st(status)
        for node_id in self._nodes:
            name = _api("node.info", id=node_id)["path"]
            try:
                if not _cmds.getAttr(name + ".visibility"):
                    return False
            except RuntimeError:
                pass
        return True

    def isTemplated(self, status=None):
        for node_id in self._nodes:
            name = _api("node.info", id=node_id)["path"]
            try:
                if _cmds.getAttr(name + ".template"):
                    _st(status, MStatus.kSuccess)
                    return True
            except RuntimeError:
                pass
        _st(status, MStatus.kFailure)
        return False

    def getDisplayStatus(self):
        if not self.isValid():
            return MDAGDrawOverrideInfo.kDisplayTypeNormal
        if self.isTemplated():
            return MDAGDrawOverrideInfo.kDisplayTypeTemplate
        return MDAGDrawOverrideInfo.kDisplayTypeNormal if self.isVisible() else MDAGDrawOverrideInfo.kDisplayTypeNormal

    def getDrawOverrideInfo(self):
        # The host's draw overrides belong to the viewport, not to a scene path.
        return None

    # Comparisons

    def __eq__(self, other):
        if not isinstance(other, MDagPath):
            return False
        if self._nodes == other._nodes:
            return True
        try:
            return self.fullPathName() == other.fullPathName()
        except RuntimeError:
            return False

    def __ne__(self, other):
        return not self == other

    __hash__ = None

    def __str__(self):
        return str(self.partialPathName()) if self._nodes else ""

    def __repr__(self):
        name = str(self.fullPathName()) if self._nodes else ""
        return "aztek.OpenAztek.MDagPath(%s)" % name


class MDagPathArray(_Array):
    """An array of DAG paths, walked by position."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    _item = staticmethod(lambda x: MDagPath(x))
    _blank = staticmethod(MDagPath)

    def isSizeIncrement(self):
        return False

    def setSizeIncrement(self, value):
        return None

    def sizeIncrement(self):
        return 0

    @staticmethod
    def className():
        return "MDagPathArray"


# ---------------------------------------------------------------------------------------------------------------------
# MPlug


def _f32(value):
    import struct

    return struct.unpack("f", struct.pack("f", float(value)))[0]


def _num_text(value):
    if isinstance(value, float):
        return repr(value)
    return str(value)


_ANGLE_PLUGS = {
    "rotate", "rotateX", "rotateY", "rotateZ", "r", "rx", "ry", "rz",
    "jointOrient", "jointOrientX", "jointOrientY", "jointOrientZ", "jo", "jox", "joy", "joz",
    "rotateAxis", "rotateAxisX", "rotateAxisY", "rotateAxisZ", "ra", "rax", "ray", "raz",
}

_DATA_FN_BY_TYPE = {
    "matrix": MFn.kMatrixData,
    "string": MFn.kStringData,
    "vec3": MFn.kNumericData,
    "mesh": MFn.kMeshData,
    "data": MFn.kNumericData,
}

_DATA_TYPE_BY_FN = {
    MFn.kDoubleArrayData: "doubleArray",
    MFn.kIntArrayData: "intArray",
    MFn.kPointArrayData: "pointArray",
    MFn.kVectorArrayData: "vectorArray",
    MFn.kFloatVectorArrayData: "floatVectorArray",
    MFn.kStringArrayData: "stringArray",
    MFn.kMeshData: "mesh",
    MFn.kComponentListData: "componentList",
    MFn.kNurbsCurveData: "nurbsCurve",
    MFn.kNurbsSurfaceData: "nurbsSurface",
}

_ARRAY_DATA_FN = {
    "doubleArray": MFn.kDoubleArrayData,
    "intArray": MFn.kIntArrayData,
    "pointArray": MFn.kPointArrayData,
    "vectorArray": MFn.kVectorArrayData,
    "floatVectorArray": MFn.kFloatVectorArrayData,
    "stringArray": MFn.kStringArrayData,
    "mesh": MFn.kMeshData,
    "componentList": MFn.kComponentListData,
}


def _split_plug(name):
    node, _, attr = str(name).partition(".")
    if not attr:
        _fail("(kInvalidParameter): %r is not a plug name" % (name,))
    return _node_id_named(node), attr


class _PlugValueBlock:
    """The little data block a plug's own handle reads and writes through."""

    def __init__(self, plug):
        self._plug = plug
        self._values = {plug._leaf_attr(): plug._value()}
        self._units = {}
        self._children = {}
        self._groups = {}
        self._out = {}
        self._clean = set()
        self._time = 0.0
        self._attrs = []

    def _spec(self, attr):
        try:
            info = _api("plug.info", name=self._plug._nodename() + "." + attr)
        except RuntimeError:
            return None
        return {"name": info["long"], "short": info["short"], "type": info["type"], "default": info["default"]}

    def _write(self, attr, value, element=None):
        name = self._plug._nodename() + "." + attr
        if isinstance(value, (list, tuple)):
            if len(value) == 16:
                _cmds.setAttr(name, list(value), type="matrix")
            elif len(value) == 3:
                _cmds.setAttr(name, float(value[0]), float(value[1]), float(value[2]))
            else:
                _cmds.setAttr(name, list(value))
        else:
            _cmds.setAttr(name, value)
        self._values[attr] = value
        return self

    def inputValue(self, item):
        name = item._leaf_attr() if isinstance(item, MPlug) else _attr_name(item)
        return MDataHandle(self, name, self._values.get(name, 0.0))


class MPlug:
    """One attribute of one node, with the reference's shape, connection and value calls."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    kAll = 0
    kNonDefault = 1
    kChanged = 2
    kLastAttrSelector = 3

    kFreeToChange = 0
    kNotFreeToChange = 1
    kChildrenNotFreeToChange = 2

    def __init__(self, node=None, attribute=None):
        self._node = 0
        self._attr = None
        if node is not None and hasattr(node, "_node") and hasattr(node, "_attr"):
            self._node, self._attr = node._node, node._attr
        elif node is not None:
            self._node = _check_node(node)
            self._attr = _attr_name(attribute)
            if self._attr is None:
                _fail()
            self._info()

    @staticmethod
    def _of(node_id, attr):
        plug = MPlug()
        plug._node, plug._attr = int(node_id), str(attr)
        return plug

    @staticmethod
    def _named(name):
        return MPlug._of(*_split_plug(name))

    @staticmethod
    def className():
        return "MPlug"

    def _nodename(self):
        if not self._node:
            _fail("(kInvalidParameter): Plug is not valid")
        try:
            return _api("node.info", id=self._node)["path"]
        except RuntimeError:
            _fail("(kInvalidParameter): Plug is not valid")

    def _hostname(self):
        return self._nodename() + "." + self._attr

    def _host_attr(self):
        return self._attr

    def _info(self):
        try:
            info = _api("plug.info", name=self._hostname())
        except RuntimeError:
            _fail("(kInvalidParameter): Cannot find plug or attribute named %r" % (self._attr,))
        child = info["component"]
        if child >= 0:
            info["parent"] = info["long"]
            info["long"], info["short"] = info["children"][child], info["childShort"][child]
            info["children"], info["childShort"] = [], []
            info["type"] = "float"
            if isinstance(info.get("default"), (list, tuple)) and len(info["default"]) > child:
                info["default"] = info["default"][child]
        return info

    def _leaf_attr(self):
        return self._attr.rsplit("[", 1)[0] if self._attr.endswith("]") else self._attr

    def _is_one_element(self):
        return self._leaf_attr() in {"worldMatrix", "wm", "parentMatrix", "pm", "worldInverseMatrix", "wim", "parentInverseMatrix", "pim", "worldSpace", "ws"}

    # Names and shape

    def name(self, status=None):
        if self.isNull():
            _st(status, MStatus.kInvalidParameter)
            return MString("")
        info = self._info()
        attr = self._attr if "." in self._attr or self._attr.endswith("]") else info["long"]
        _st(status)
        return MString(_api("node.info", id=info["node"])["path"] + "." + attr)

    def partialName(self, includeNodeName=False, includeNonMandatoryIndices=False, includeInstancedIndices=False, useAlias=False, useFullAttributePath=False, useLongNames=False, status=None):
        info = self._info()
        base = info["long"] if useLongNames else (info["short"] or info["long"])
        if self._attr.endswith("]"):
            base += "[" + self._attr.rsplit("[", 1)[1]
        if includeNodeName:
            base = _api("node.info", id=info["node"])["name"] + "." + base
        _st(status)
        return MString(base)

    def info(self, status=None):
        _st(status)
        return MString(self.name())

    def isInfo(self, status=None):
        _st(status)
        return False

    def node(self, status=None):
        _st(status)
        return _node_object(self._info()["node"])

    def attribute(self, status=None):
        info = self._info()
        obj = MObject()
        obj._kind, obj._id = "attr", info["node"]
        obj._attr = {
            "name": info["long"],
            "short": info.get("short", ""),
            "type": info["type"],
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
        for key in ("min", "max", "softMin", "softMax"):
            if info.get(key) is not None:
                obj._attr[key] = info[key]
        obj._fn = MFn.kAttribute
        _st(status)
        return obj

    def setAttribute(self, attribute, status=None):
        name = _attr_name(attribute)
        if name is None:
            _st(status, MStatus.kInvalidParameter)
            _fail()
        self._attr = name
        self._info()
        _st(status)
        return None

    def isNull(self, status=None):
        _st(status)
        return not self._node or self._attr is None

    def isArray(self, status=None):
        _st(status)
        if self._attr.endswith("]"):
            return False
        return bool(self._info()["array"] or self._is_one_element())

    def isElement(self, status=None):
        _st(status)
        return self._attr.endswith("]")

    def isCompound(self, status=None):
        _st(status)
        return bool(self._info()["children"])

    def isChild(self, status=None):
        _st(status)
        return "parent" in self._info()

    def isProcedural(self, status=None):
        _st(status)
        return False

    def isNetworked(self, status=None):
        _st(status)
        return self.isConnected()

    def logicalIndex(self, status=None):
        if not self._attr.endswith("]"):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not an array element")
        _st(status)
        return int(self._attr.rsplit("[", 1)[1][:-1])

    def selectAncestorLogicalIndex(self, index, attribute=None, status=None):
        base = self._attr
        if attribute is not None:
            name = _attr_name(attribute)
            if name is None:
                _st(status, MStatus.kInvalidParameter)
                _fail()
            base = name
        if base.endswith("]"):
            base = base.rsplit("[", 1)[0]
        self._attr = "%s[%d]" % (base, int(index))
        self._info()
        _st(status)
        return None

    def numChildren(self, status=None):
        _st(status)
        return len(self._info()["children"])

    def child(self, which, status=None):
        kids = self._info()["children"]
        if isinstance(which, MObject):
            name = _attr_name(which)
            for child_name, short in zip(kids, self._info()["childShort"]):
                if name in (child_name, short):
                    _st(status)
                    return MPlug._of(self._node, child_name)
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Attribute is not a child of this plug")
        index = int(which)
        if not 0 <= index < len(kids):
            _st(status, MStatus.kInvalidParameter)
            raise IndexError("MPlug child index out of range")
        _st(status)
        return MPlug._of(self._node, kids[index])

    def parent(self, status=None):
        parent = self._info().get("parent")
        if not parent:
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not a child")
        _st(status)
        return MPlug._of(self._node, parent)

    def array(self, status=None):
        if not self._attr.endswith("]"):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not an array element")
        _st(status)
        return MPlug._of(self._node, self._leaf_attr())

    def elementByLogicalIndex(self, index, status=None):
        if not self.isArray():
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not an array")
        _st(status)
        return MPlug._of(self._node, "%s[%d]" % (self._attr, int(index)))

    def _indices(self):
        if self._is_one_element():
            return [0]
        try:
            return _api("plug.elements", name=self._hostname())
        except RuntimeError:
            return []

    def elementByPhysicalIndex(self, index, status=None):
        indices = self._indices()
        index = int(index)
        if not 0 <= index < len(indices):
            _st(status, MStatus.kInvalidParameter)
            raise IndexError("MPlug physical index out of range")
        _st(status)
        return self.elementByLogicalIndex(indices[index])

    def numElements(self, status=None):
        if not self.isArray():
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not an array")
        _st(status)
        return len(self._indices())

    evaluateNumElements = numElements

    def setNumElements(self, count, status=None):
        if not self.isArray():
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not an array")
        base = self._leaf_attr()
        have = set(self._indices())
        count = int(count)
        for index in range(count):
            if index not in have:
                try:
                    _cmds.setAttr("%s.%s[%d]" % (self._nodename(), base, index), 0)
                except RuntimeError:
                    pass
        for index in sorted(have):
            if index >= count:
                try:
                    _cmds.removeMultiInstance("%s.%s[%d]" % (self._nodename(), base, index), b=True)
                except RuntimeError:
                    pass
        _st(status)
        return None

    def getExistingArrayAttributeIndices(self, indices=None, status=None):
        values = self._indices()
        _st(status)
        if indices is not None:
            indices[:] = values
            return len(values)
        import aztek.OpenAztek as _module

        return _module.MIntArray(values)

    def connectionByPhysicalIndex(self, index, status=None):
        connections = _api("plug.connections", name=self._hostname())
        names = connections["dests"] + ([connections["source"]] if connections["source"] else [])
        index = int(index)
        if not 0 <= index < len(names):
            _st(status, MStatus.kInvalidParameter)
            return MPlug()
        _st(status)
        return MPlug._named(names[index])

    def numConnectedElements(self, status=None):
        count = 0
        if self.isArray():
            for index in self._indices():
                try:
                    if self.elementByLogicalIndex(index).isConnected():
                        count += 1
                except RuntimeError:
                    pass
        _st(status)
        return count

    def numConnectedChildren(self, status=None):
        count = 0
        for child_name in self._info()["children"]:
            try:
                if MPlug._of(self._node, child_name).isConnected():
                    count += 1
            except RuntimeError:
                pass
        _st(status)
        return count

    # Connections

    def isConnected(self, status=None):
        _st(status)
        found = _api("plug.connections", name=self._hostname())
        return bool(found["source"] or found["dests"])

    def isDestination(self, status=None):
        _st(status)
        return bool(_api("plug.connections", name=self._hostname())["source"])

    def isSource(self, status=None):
        _st(status)
        return bool(_api("plug.connections", name=self._hostname())["dests"])

    def source(self, status=None):
        _st(status)
        name = _api("plug.connections", name=self._hostname())["source"]
        return MPlug._named(name) if name else MPlug()

    sourceWithConversion = source

    def destinations(self, array=None, status=None):
        found = _api("plug.connections", name=self._hostname())["dests"]
        made = MPlugArray([MPlug._named(name) for name in found])
        _st(status)
        if array is not None:
            array[:] = list(made)
            return bool(made)
        return made

    destinationsWithConversions = destinations

    def connectedTo(self, *args):
        # 1.0: connectedTo(array, asDst, asSrc) -> bool, or connectedTo(asDst, asSrc) -> MPlugArray.
        array = None
        if args and isinstance(args[0], (MPlugArray, list)):
            array, args = args[0], args[1:]
        as_dst = bool(args[0]) if len(args) > 0 else True
        as_src = bool(args[1]) if len(args) > 1 else True
        found = _api("plug.connections", name=self._hostname())
        names = []
        if as_dst and found["source"]:
            names.append(found["source"])
        if as_src:
            names.extend(found["dests"])
        if array is not None:
            array[:] = [MPlug._named(name) for name in names]
            return bool(names)
        return MPlugArray([MPlug._named(name) for name in names])

    # Flags

    def isKeyable(self, status=None):
        _st(status)
        return bool(self._info()["keyable"])

    def setKeyable(self, keyable, status=None):
        _api("plug.setFlag", name=self._hostname(), flag="keyable", on=bool(keyable))
        _st(status)
        return None

    def isLocked(self, status=None):
        _st(status)
        return bool(self._info()["locked"])

    def setLocked(self, locked, status=None):
        _cmds.setAttr(self._hostname(), lock=bool(locked))
        _st(status)
        return None

    def isChannelBoxFlagSet(self, status=None):
        _st(status)
        return bool(self._info()["channelBox"])

    isChannelBox = isChannelBoxFlagSet

    def setChannelBox(self, channelBox, status=None):
        _api("plug.setFlag", name=self._hostname(), flag="channelBox", on=bool(channelBox))
        _st(status)
        return None

    def isCachingFlagSet(self, status=None):
        _st(status)
        return False

    isCaching = isCachingFlagSet

    def setCaching(self, caching, status=None):
        _st(status)
        return None

    def isFromReferencedFile(self, status=None):
        _st(status)
        return False

    def isDynamic(self, status=None):
        _st(status)
        return bool(self._info()["user"])

    def isIgnoredWhenRendering(self, status=None):
        _st(status)
        return not _cmds.shadingConnection(self._hostname(), query=True, connectionState=True)

    def isDefaultValue(self, forceEval=True, status=None):
        _st(status)
        try:
            return self._value() == self._info().get("default")
        except RuntimeError:
            return False

    def isFreeToChange(self, checkParents=True, checkChildren=True, status=None):
        _st(status)
        if self.isLocked() or self.isDestination():
            return self.kNotFreeToChange
        if checkChildren and self._info()["children"]:
            for child_name in self._info()["children"]:
                try:
                    child = MPlug._of(self._node, child_name)
                    if child.isLocked() or child.isDestination():
                        return self.kChildrenNotFreeToChange
                except RuntimeError:
                    pass
        return self.kFreeToChange

    # Values

    def _value(self):
        value = _cmds.getAttr(self._hostname())
        if isinstance(value, list) and len(value) == 1 and isinstance(value[0], tuple):
            return list(value[0])
        return value

    def _number(self):
        value = self._value()
        if isinstance(value, (list, str)) or value is None:
            _fail("(kFailure): Plug is not numeric")
        return value

    def asDouble(self, *args):
        return float(self._number())

    def asFloat(self, *args):
        return _f32(self.asDouble())

    def asInt(self, *args):
        return int(self.asDouble())

    asShort = asInt
    asChar = asInt
    asInt64 = asInt
    asLong = asInt

    def asBool(self, *args):
        return bool(self._number())

    def asString(self, *args):
        value = self._value()
        if isinstance(value, str):
            return MString(value)
        info = self._info()
        if isinstance(value, (int, float)) and not isinstance(value, bool) and info["type"] == "enum":
            names = info["enum"]
            return MString(names[int(value)] if 0 <= int(value) < len(names) else "")
        return MString("" if value is None else str(value))

    def asMAngle(self, *args):
        return MAngle(self.asDouble(), MAngle.kRadians)

    def asMDistance(self, *args):
        return MDistance(float(self._number()), MDistance.kCentimeters)

    def asMTime(self, *args):
        return MTime(float(self._number()))

    def asMObject(self, *args):
        info = self._info()
        obj = MObject()
        obj._kind = "data"
        obj._source = str(self.name())
        array_fn = _ARRAY_DATA_FN.get(info.get("arrayData"))
        if array_fn is not None:
            raw = _cmds.getAttr(self._hostname()) or []
            obj._fn = array_fn
            obj._data = [MPoint(point) for point in raw] if array_fn == MFn.kPointArrayData else list(raw)
            return obj
        value = self._value()
        obj._data = value
        kind = info["type"]
        if kind == "matrix":
            obj._fn = MFn.kMatrixData
            obj._data = MMatrix(value)
        elif kind == "string":
            obj._fn = MFn.kStringData
        elif kind in ("mesh", "data"):
            obj._fn = MFn.kMeshData if kind == "mesh" else MFn.kNumericData
        else:
            obj._fn = MFn.kNumericData
        return obj

    def _set(self, value):
        _cmds.setAttr(self._hostname(), value)
        return self

    def setDouble(self, value, status=None):
        self._set(float(value))
        _st(status)
        return None

    setFloat = setDouble

    def setInt(self, value, status=None):
        self._set(int(value))
        _st(status)
        return None

    setShort = setInt
    setChar = setInt
    setInt64 = setInt
    setLong = setInt

    def setBool(self, value, status=None):
        self._set(bool(value))
        _st(status)
        return None

    def setString(self, value, status=None):
        self._set(str(value))
        _st(status)
        return None

    def setMAngle(self, value, status=None):
        self._set(value.asRadians())
        _st(status)
        return None

    def setMDistance(self, value, status=None):
        self._set(value.asCentimeters())
        _st(status)
        return None

    def setMTime(self, value, status=None):
        self._set(value.asUnits(MTime.uiUnit()))
        _st(status)
        return None

    def setMObject(self, value, status=None):
        if not isinstance(value, MObject) or value._kind != "data":
            _st(status, MStatus.kInvalidParameter)
            _fail()
        name = _DATA_TYPE_BY_FN.get(value._fn)
        if name == "pointArray":
            points = [tuple(MPoint(point)) for point in (value._data or [])]
            _cmds.setAttr(self._hostname(), len(points), *points, type=name)
            _st(status)
            return None
        if name is not None and value._fn in (MFn.kDoubleArrayData, MFn.kIntArrayData, MFn.kStringArrayData):
            _cmds.setAttr(self._hostname(), list(value._data or []), type=name)
            _st(status)
            return None
        data = value._data
        if isinstance(data, MMatrix):
            data = list(data._m)
        self._set(data)
        _st(status)
        return None

    def asMDataHandle(self, *args):
        block = _PlugValueBlock(self)
        return MDataHandle(block, self._leaf_attr(), self._value())

    def setMDataHandle(self, handle, status=None):
        self._set(getattr(handle, "_v", handle))
        _st(status)
        return None

    def constructHandle(self, block=None):
        if block is not None:
            try:
                return block.inputValue(self)
            except (RuntimeError, AttributeError):
                pass
        return self.asMDataHandle()

    def destructHandle(self, handle):
        return None

    def setMPxData(self, data, status=None):
        _st(status, MStatus.kNotImplemented)
        _fail("(kNotImplemented): Plug-in data cannot be written to a scene plug here")

    def setValue(self, value, *args):
        if isinstance(value, MObject):
            return self.setMObject(value)
        if isinstance(value, MAngle):
            return self.setMAngle(value)
        if isinstance(value, MDistance):
            return self.setMDistance(value)
        if isinstance(value, MTime):
            return self.setMTime(value)
        if isinstance(value, MDataHandle):
            return self.setMDataHandle(value)
        if isinstance(value, bool):
            return self.setBool(value)
        if isinstance(value, int):
            return self.setInt(value)
        if isinstance(value, float):
            return self.setDouble(value)
        return self.setString(value)

    setValueBool = setBool
    setValueDouble = setDouble
    setValueFloat = setDouble
    setValueInt = setInt
    setValueShort = setInt
    setValueInt64 = setInt
    setValueChar = setInt
    setValueString = setString
    setValueMAngle = setMAngle
    setValueMDistance = setMDistance
    setValueMTime = setMTime
    setValueMObject = setMObject

    def getValue(self, out, context=None):
        import aztek.OpenAztek as _module

        if isinstance(out, MObject):
            source = self.asMObject()
            out._kind, out._id, out._attr = source._kind, source._id, source._attr
            out._comp, out._data, out._fn = source._comp, source._data, source._fn
            out._source = source._source
        elif isinstance(out, MString):
            out._set(str(self.asString()))
        elif isinstance(out, MAngle):
            out._value, out._unit = self.asMAngle()._value, MAngle.kRadians
        elif isinstance(out, MDistance):
            out._value, out._unit = self.asMDistance()._value, MDistance.kCentimeters
        elif isinstance(out, MTime):
            out._value = self.asMTime()._value
        elif isinstance(out, MDataHandle):
            out._v = self._value()
        elif isinstance(out, list):
            if out:
                out[0] = self._value()
            else:
                out.append(self._value())
        else:
            _put(out, self.asDouble() if not isinstance(getattr(out, "cast", None), int) else self.asInt())
        return None

    getValueAsDouble = getValue
    getValueAsInt = getValue
    getValueAsBool = getValue
    getValueAsString = getValue
    getValueAsMObject = getValue

    def getSetAttrCmds(self, commands, valueSelector=kAll, useLongNames=False, status=None):
        value = self._value()
        if valueSelector in (self.kNonDefault, self.kChanged) and value == self._info().get("default"):
            _st(status)
            return None
        name = str(self.name())
        if isinstance(value, str):
            commands.append('setAttr "%s" -type "string" "%s";' % (name, value.replace('"', '\\"')))
        elif isinstance(value, (list, tuple)):
            commands.append('setAttr "%s" %s;' % (name, " ".join(_num_text(x) for x in value)))
        else:
            commands.append('setAttr "%s" %s;' % (name, _num_text(value)))
        _st(status)
        return None

    # Operators

    def __eq__(self, other):
        if isinstance(other, MObject):
            name = _attr_name(other)
            if name is None or self.isNull():
                return False
            info = self._info()
            return name in (info["long"], info["short"])
        if not isinstance(other, MPlug) or self._node != other._node:
            return False
        if self._attr == other._attr:
            return True
        if self.isNull() or other.isNull():
            return False
        left, right = self._info(), other._info()
        return left["long"] == right["long"] and left.get("element") == right.get("element")

    def __ne__(self, other):
        return not self == other

    __hash__ = None

    def __getitem__(self, which):
        if isinstance(which, MObject):
            return self.child(which)
        return self.elementByPhysicalIndex(which)

    def __bool__(self):
        return not self.isNull()

    def __str__(self):
        return str(self.name())

    def __repr__(self):
        return "aztek.OpenAztek.MPlug(%s)" % (self.name() if not self.isNull() else "")


class MPlugArray(_Array):
    """An array of plugs, walked by position."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    _item = staticmethod(lambda x: MPlug(x))
    _blank = staticmethod(MPlug)

    def isSizeIncrement(self):
        return False

    def setSizeIncrement(self, value):
        return None

    def sizeIncrement(self):
        return 0

    @staticmethod
    def className():
        return "MPlugArray"


# ---------------------------------------------------------------------------------------------------------------------
# MSelectionList


_COMPONENT_NAMES = {
    "vtx": MFn.kMeshVertComponent,
    "e": MFn.kMeshEdgeComponent,
    "f": MFn.kMeshPolygonComponent,
    "map": MFn.kMeshMapComponent,
    "vtxFace": MFn.kMeshVtxFaceComponent,
    "cv": MFn.kCurveCVComponent,
    "ep": MFn.kCurveEPComponent,
}
_COMPONENT_WORDS = {value: key for key, value in _COMPONENT_NAMES.items()}
_COMPONENT_PATTERN = _re.compile(r"^(.+)\.(vtxFace|vtx|map|cv|ep|e|f)\[([^\]]*)\](?:\[([^\]]*)\])?$")


def _component_object(fn, ids):
    obj = MObject()
    obj._kind = "comp"
    obj._fn = fn
    obj._comp = list(ids)
    return obj


def _parse_ids(text):
    out = []
    for part in str(text).split(","):
        part = part.strip()
        if part == "*":
            return None
        if ":" in part:
            first, last = part.split(":", 1)
            out.extend(range(int(first), int(last) + 1))
        elif part:
            out.append(int(part))
    return out


def _compress_ids(ids):
    values = sorted(set(ids))
    parts = []
    start = 0
    while start < len(values):
        end = start
        while end + 1 < len(values) and values[end + 1] == values[end] + 1:
            end += 1
        parts.append((values[start], values[end]))
        start = end + 1
    return parts


def _component_count(shape, fn):
    if fn in (MFn.kCurveCVComponent, MFn.kCurveEPComponent):
        try:
            data = _api("curve.data", id=shape)
            return data["spans"] + (0 if data["form"] == 2 else data["degree"]) if fn == MFn.kCurveCVComponent else data["spans"] + 1
        except RuntimeError:
            return 0
    try:
        # The reference's polygon counts; the host answers them per component kind.
        kind = {MFn.kMeshVertComponent: "v", MFn.kMeshEdgeComponent: "e", MFn.kMeshPolygonComponent: "f", MFn.kMeshMapComponent: "uv"}.get(fn)
        if kind:
            return int(_cmds.polyEvaluate(_api("node.info", id=shape)["path"], **{kind: True}))
    except RuntimeError:
        pass
    return 0


class _SelectionItem:
    """One entry of a selection list: a node, a plug, or components on a node."""

    __slots__ = ("node", "plug", "comp")

    def __init__(self, node=0, plug=None, comp=None):
        self.node = int(node)
        self.plug = plug
        self.comp = comp

    def same(self, other):
        if self.node != other.node:
            return False
        if self.plug is not None or other.plug is not None:
            return self.plug == other.plug
        if (self.comp is None) != (other.comp is None):
            return False
        return self.comp is None or (self.comp._fn == other.comp._fn and sorted(self.comp._comp) == sorted(other.comp._comp))

    def string(self):
        info = _api("node.info", id=self.node)
        if self.plug is not None:
            return str(self.plug.name())
        if self.comp is None:
            return info["path"]
        owner = info["path"]
        if info.get("parent") and "shape" in info.get("chain", []):
            owner = _api("node.info", id=info["parent"])["path"]
        word = _COMPONENT_WORDS[self.comp._fn]
        if self.comp._fn == MFn.kMeshVtxFaceComponent:
            return ["%s.%s[%d][%d]" % (owner, word, vertex, face) for vertex, face in self.comp._comp]
        return [
            "%s.%s[%s]" % (owner, word, str(first) if first == last else "%d:%d" % (first, last))
            for first, last in _compress_ids(self.comp._comp)
        ]


def _parse_selection_item(text):
    text = str(text)
    match = _COMPONENT_PATTERN.match(text)
    if match:
        node_id = _node_id_named(match.group(1))
        fn = _COMPONENT_NAMES[match.group(2)]
        shape = _shape_below(node_id, "nurbsCurve" if match.group(2) in ("cv", "ep") else "mesh")
        if match.group(4) is not None:
            vertices = _parse_ids(match.group(3)) or []
            faces = _parse_ids(match.group(4)) or []
            return [_SelectionItem(shape, comp=_component_object(fn, [(v, f) for v in vertices for f in faces]))]
        ids = _parse_ids(match.group(3))
        if ids is None:
            ids = list(range(_component_count(shape, fn)))
        return [_SelectionItem(shape, comp=_component_object(fn, ids))]
    if "." in text:
        node, _, attr = text.partition(".")
        node_id = _node_id_named(node)
        if node_id:
            try:
                plug = MPlug._of(node_id, attr)
                plug._info()
                return [_SelectionItem(node_id, plug=plug)]
            except RuntimeError:
                pass
        _fail("(kInvalidParameter): Object does not exist")
    if "*" in text or "?" in text:
        found = _cmds.ls(text) or []
        if not found:
            _fail("(kInvalidParameter): Object does not exist")
        return [_SelectionItem(_node_id_named(name)) for name in found]
    node_id = _node_id_named(text)
    if not node_id:
        _fail("(kInvalidParameter): Object does not exist")
    return [_SelectionItem(node_id)]


class MSelectionList:
    """The ordered list of objects, plugs and components a script selects and passes around."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    kMergeNormal = 0
    kXORWithList = 1
    kRemoveFromList = 2

    def __init__(self, source=None):
        self._items = list(source._items) if source is not None and hasattr(source, "_items") else []

    def _at(self, index):
        if not 0 <= int(index) < len(self._items):
            raise IndexError("MSelectionList index out of range")
        return self._items[int(index)]

    def _add_item(self, item, merge):
        for held in self._items:
            if held.same(item):
                return
            if merge and held.comp is not None and item.comp is not None and held.node == item.node and held.comp._fn == item.comp._fn:
                held.comp._comp = sorted(set(held.comp._comp) | set(item.comp._comp))
                return
        self._items.append(item)

    def _items_of(self, item):
        if isinstance(item, str):
            return _parse_selection_item(item)
        if isinstance(item, MObject):
            if item._kind == "comp":
                return [_SelectionItem(item._id, comp=_component_object(item._fn, item._comp))]
            return [_SelectionItem(_check_node(item))]
        if isinstance(item, MDagPath):
            return [_SelectionItem(item._leaf())]
        if isinstance(item, MPlug):
            return [_SelectionItem(item._node, plug=MPlug(item))]
        if isinstance(item, (tuple, list)) and len(item) == 2:
            path, component = item
            if isinstance(path, str):
                leaf = _node_id_named(path)
            else:
                leaf = path._leaf() if isinstance(path, MDagPath) else _check_node(path)
            if component is None or component.isNull():
                return [_SelectionItem(leaf)]
            return [_SelectionItem(_shape_below(leaf), comp=_component_object(component._fn, component._comp))]
        _fail()

    def add(self, item, *rest):
        if rest and isinstance(rest[0], MObject):
            # add(path, component, mergeWithExisting)
            component = rest[0]
            merge = bool(rest[1]) if len(rest) > 1 else True
            for entry in self._items_of((item, component)):
                self._add_item(entry, merge)
            return self
        merge = bool(rest[0]) if rest else True
        for entry in self._items_of(item):
            self._add_item(entry, merge)
        return self

    def length(self, status=None):
        _st(status)
        return len(self._items)

    def isEmpty(self, status=None):
        _st(status)
        return not self._items

    def clear(self, status=None):
        self._items = []
        _st(status)
        return None

    def copy(self, source):
        self._items = list(source._items)
        return self

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def merge(self, *args):
        strategy = self.kMergeNormal
        if isinstance(args[0], MSelectionList):
            items = list(args[0]._items)
            if len(args) > 1:
                strategy = int(args[1])
        else:
            items = self._items_of((args[0], args[1] if len(args) > 1 else None))
            if len(args) > 2:
                strategy = int(args[2])
        for entry in items:
            found = [held for held in self._items if held.same(entry)]
            if strategy == self.kRemoveFromList or (strategy == self.kXORWithList and found):
                self._items = [held for held in self._items if not held.same(entry)]
            elif not found:
                self._add_item(_SelectionItem(entry.node, entry.plug, entry.comp), True)
        return self

    def remove(self, index, status=None):
        self._at(index)
        del self._items[int(index)]
        _st(status)
        return None

    def replace(self, index, item, component=None, status=None):
        self._at(index)
        if component is not None:
            entries = self._items_of((item, component))
        else:
            entries = self._items_of(item)
        self._items[int(index)] = entries[0]
        _st(status)
        return None

    def toggle(self, path, component=None, status=None):
        self.merge(path, component, self.kXORWithList)
        _st(status)
        return None

    def intersect(self, other, expandToLeaves=False, status=None):
        kept = []
        for item in self._items:
            if any(held.same(item) for held in other._items):
                kept.append(_SelectionItem(item.node, item.plug, item.comp))
                continue
            if item.comp is None:
                continue
            for held in other._items:
                if held.node != item.node or held.comp is None or held.comp._fn != item.comp._fn:
                    continue
                common = sorted(set(item.comp._comp) & set(held.comp._comp))
                if common:
                    kept.append(_SelectionItem(item.node, comp=_component_object(item.comp._fn, common)))
                break
        self._items = kept
        _st(status)
        return self

    def hasItem(self, item, *rest):
        try:
            wanted = self._items_of(item) if not rest else self._items_of((item, rest[0]))
        except RuntimeError:
            return False
        return all(any(held.same(entry) for held in self._items) for entry in wanted)

    def hasItemPartly(self, path, component, status=None):
        try:
            wanted = self._items_of((path, component))
        except RuntimeError:
            _st(status)
            return False
        for entry in wanted:
            for held in self._items:
                if held.node == entry.node and held.comp is not None and held.comp._fn == entry.comp._fn and set(held.comp._comp) & set(entry.comp._comp):
                    _st(status)
                    return True
        _st(status)
        return False

    def getDagPath(self, index, path=None, component=None, status=None):
        item = self._at(index)
        if not _api("node.info", id=item.node).get("dag"):
            _st(status, MStatus.kInvalidParameter)
            _fail()
        made = MDagPath._of(item.node)
        _st(status)
        if path is not None:
            path._nodes = list(made._nodes)
            if component is not None:
                comp = _component_object(item.comp._fn, item.comp._comp) if item.comp is not None else MObject()
                component._kind, component._id, component._comp, component._fn = comp._kind, comp._id, comp._comp, comp._fn
            return None
        if component is not None and item.comp is not None:
            component._kind, component._id, component._comp, component._fn = "comp", item.node, list(item.comp._comp), item.comp._fn
        return made

    def getDependNode(self, index, obj=None, status=None):
        made = _node_object(self._at(index).node)
        _st(status)
        if obj is not None:
            obj._kind, obj._id, obj._attr, obj._comp, obj._data, obj._fn = made._kind, made._id, made._attr, made._comp, made._data, made._fn
            return None
        return made

    def getPlug(self, index, plug=None, status=None):
        item = self._at(index)
        if item.plug is None:
            _st(status, MStatus.kInvalidParameter)
            _fail()
        made = MPlug(item.plug)
        _st(status)
        if plug is not None:
            plug._node, plug._attr = made._node, made._attr
            return None
        return made

    def getComponent(self, index, status=None):
        item = self._at(index)
        if not _api("node.info", id=item.node).get("dag"):
            _st(status, MStatus.kInvalidParameter)
            _fail()
        _st(status)
        path = MDagPath._of(item.node)
        return (path, _component_object(item.comp._fn, item.comp._comp) if item.comp is not None else MObject())

    def getSelectionStrings(self, *args):
        index = None
        target = None
        for arg in args:
            if isinstance(arg, int):
                index = arg
            elif isinstance(arg, MStringArray) or (isinstance(arg, list) and not isinstance(arg, tuple)):
                target = arg
        items = self._items if index is None else [self._at(index)]
        strings = []
        for item in items:
            text = item.string()
            strings.extend(text if isinstance(text, list) else [text])
        if target is not None:
            target[:] = [MString(text) for text in strings]
            return None
        return [MString(text) for text in strings]

    @staticmethod
    def className():
        return "MSelectionList"

    def __repr__(self):
        return "aztek.OpenAztek.MSelectionList(%r)" % (self.getSelectionStrings(),)


# ---------------------------------------------------------------------------------------------------------------------
# Evaluation contexts


_CONTEXT_STATE = {"current": None}


class MDGContext:
    """The time a graph evaluation happens at, or the normal (now) context."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, when=None):
        self._normal = True
        self._time = None
        if isinstance(when, MDGContext):
            self._normal, self._time = when._normal, (MTime(when._time) if when._time is not None else None)
        elif when is not None:
            self._normal = False
            self._time = MTime(when)

    @staticmethod
    def current():
        held = _CONTEXT_STATE["current"]
        return MDGContext(held) if held is not None else MDGContext()

    def _is_normal(self):
        if hasattr(self, "_normal"):
            return self._normal
        return getattr(self, "_time", None) is None

    def isNormal(self, status=None):
        _st(status)
        return self._is_normal()

    def getTime(self, out=None, status=None):
        _st(status)
        held_time = getattr(self, "_time", None)
        made = MTime(held_time) if held_time is not None else MTime(0.0)
        if out is not None:
            if isinstance(out, MTime):
                out._value = made._value
                out._unit = made._unit
            elif isinstance(out, list):
                if out:
                    out[0] = made
                else:
                    out.append(made)
            return None
        return made

    def isCurrent(self, status=None):
        held = _CONTEXT_STATE["current"]
        _st(status)
        if self._is_normal():
            return held is None
        mine = getattr(self, "_time", None)
        theirs = getattr(held, "_time", None) if held is not None else None
        return held is not None and not held._is_normal() and (theirs is None or mine is None or theirs._value == mine._value)

    def makeCurrent(self, status=None):
        previous = MDGContext.current()
        _CONTEXT_STATE["current"] = None if self._is_normal() else MDGContext(self)
        _st(status)
        return previous

    @staticmethod
    def className():
        return "MDGContext"

    def __repr__(self):
        return "aztek.OpenAztek.MDGContext(normal)" if self._is_normal() else "aztek.OpenAztek.MDGContext(%r)" % (getattr(self, "_time", None),)


class MDGContextGuard:
    """Makes a context current for its lifetime and puts the old one back."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, tempContext):
        self._previous = MDGContext.current()
        self._context = MDGContext(tempContext)
        self._context.makeCurrent()

    def release(self):
        if self._previous is not None:
            self._previous.makeCurrent()
            self._previous = None

    @staticmethod
    def className():
        return "MDGContextGuard"

    def __del__(self):
        try:
            self.release()
        except Exception:
            pass


# ---------------------------------------------------------------------------------------------------------------------
# Modifiers

_TYPE_NAME_BY_ID = {}
_TYPE_NAME_BY_ID_REVERSE = {}


def _extension_flags(type_name, spec):
    """The addExtension flags for an attribute spec, the reading addAttr uses."""
    kind = spec.get("type", "float")
    flags = {"nt": type_name, "ln": spec["name"]}
    if spec.get("short"):
        flags["sn"] = spec["short"]
    if kind in ("float", "double"):
        flags["at"] = "double"
    elif kind in ("int", "long"):
        flags["at"] = "long"
    elif kind in ("bool", "enum", "vec3", "matrix"):
        flags["at"] = {"bool": "bool", "enum": "enum", "vec3": "double3", "matrix": "matrix"}[kind]
    elif kind in ("string", "mesh"):
        flags["dt"] = kind
    for key, flag in (("keyable", "k"), ("hidden", "h"), ("array", "m"), ("color", "usedAsColor")):
        if spec.get(key):
            flags[flag] = True
    if spec.get("nice"):
        flags["niceName"] = spec["nice"]
    if spec.get("categories"):
        flags["category"] = list(spec["categories"])
    if spec.get("default") is not None and kind in ("float", "int", "bool", "enum"):
        flags["dv"] = spec["default"]
    for key, flag in (("min", "minValue"), ("max", "maxValue"), ("softMin", "softMinValue"), ("softMax", "softMaxValue")):
        if spec.get(key) is not None:
            flags[flag] = spec[key]
    if kind == "enum" and spec.get("enum"):
        flags["enumName"] = ":".join(spec["enum"])
    return flags


def _type_name_of(value):
    if hasattr(value, "_id"):
        name = _TYPE_NAME_BY_ID.get(value._id)
        if not name:
            _fail("(kInvalidParameter): Unknown node type id")
        return name
    return str(value)


def _name_of_node(value):
    if isinstance(value, MObject):
        if value.isNull() or value._kind == "world":
            return None
        return _api("node.info", id=_check_node(value))["path"]
    return str(value)


class MDGModifier:
    """Edits queued until doIt; undoIt walks them back. Nodes are created at once, as the reference does."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self):
        self._ops = []
        self._done = 0

    def _queue(self, do, undo):
        self._ops.append((do, undo))

    def doIt(self, status=None):
        for do, _undo in self._ops[self._done :]:
            do()
        self._done = len(self._ops)
        _st(status)
        return self

    def undoIt(self, status=None):
        for _do, undo in reversed(self._ops[: self._done]):
            undo()
        self._done = 0
        _st(status)
        return self

    def _create(self, type_name, parent=None):
        type_name = _type_name_of(type_name)
        flags = {"skipSelect": True}
        if parent:
            flags["parent"] = _api("node.info", id=parent)["path"]
        made = _cmds.createNode(type_name, **flags)
        obj = _node_object(_node_id_named(made))
        state = {"exists": True}

        def again():
            if not state["exists"]:
                obj._id = _node_id_named(_cmds.createNode(type_name, **flags))
                state["exists"] = True

        def gone():
            if state["exists"]:
                _cmds.delete(_api("node.info", id=obj._id)["path"])
                state["exists"] = False

        self._queue(again, gone)
        return obj

    def createNode(self, type_name, status=None):
        made = self._create(type_name)
        _st(status)
        return made

    def deleteNode(self, node, includeParents=False, status=None):
        node_id = _check_node(node)
        info = _api("node.info", id=node_id)
        name, kind, parent = info["path"], info["type"], info["parent"]
        held = MObject(node)

        def do():
            _cmds.delete(_api("node.info", id=held._id)["path"] if held._id else name)

        def undo():
            flags = {"skipSelect": True, "name": info["name"]}
            if parent:
                flags["parent"] = _api("node.info", id=parent)["path"]
            held._id = _node_id_named(_cmds.createNode(kind, **flags))

        self._queue(do, undo)
        _st(status)
        return self

    def renameNode(self, node, new_name, status=None):
        node_id = _check_node(node)
        old_name = _api("node.info", id=node_id)["name"]
        held = MObject(node)
        self._queue(lambda: _cmds.rename(_api("node.info", id=held._id)["path"], str(new_name)), lambda: _cmds.rename(_api("node.info", id=held._id)["path"], old_name))
        _st(status)
        return self

    def setNodeLockState(self, node, new_state, status=None):
        node_id = _check_node(node)
        was = bool(_api("node.info", id=node_id)["locked"])

        def lock(state):
            _api("node.setLocked", id=node_id, locked=bool(state))

        self._queue(lambda: lock(new_state), lambda: lock(was))
        _st(status)
        return self

    def _plugs(self, args):
        if len(args) == 2:
            return args[0], args[1]
        if len(args) == 4:
            return MPlug(args[0], args[1]), MPlug(args[2], args[3])
        _fail()

    def connect(self, *args):
        source, dest = self._plugs(args)
        src_name, dst_name = source._hostname(), dest._hostname()
        self._queue(lambda: _cmds.connectAttr(src_name, dst_name), lambda: _cmds.disconnectAttr(src_name, dst_name))
        return self

    def disconnect(self, *args):
        source, dest = self._plugs(args)
        src_name, dst_name = source._hostname(), dest._hostname()
        self._queue(lambda: _cmds.disconnectAttr(src_name, dst_name), lambda: _cmds.connectAttr(src_name, dst_name))
        return self

    def renameAttribute(self, node, attribute, short_name, long_name, status=None):
        node_id = _check_node(node)
        old_name = _attr_name(attribute)
        if old_name is None:
            _st(status, MStatus.kInvalidParameter)
            _fail()
        info = _api("plug.info", name="%s.%s" % (_api("node.info", id=node_id)["path"], old_name))
        state = {"long": info["long"], "short": info["short"]}

        def rename(short, long):
            _api("attr.rename", id=node_id, attr=state["long"], short=short, long=long)
            state["long"], state["short"] = long, short

        self._queue(lambda: rename(short_name, long_name), lambda: rename(info["short"], info["long"]))
        _st(status)
        return self

    def addAttribute(self, node, attribute, *rest):
        def add():
            MFnDependencyNode(node).addAttribute(attribute)

        def remove():
            try:
                MFnDependencyNode(node).removeAttribute(attribute)
            except RuntimeError:
                pass

        self._queue(add, remove)
        return self

    def removeAttribute(self, node, attribute, *rest):
        def remove():
            MFnDependencyNode(node).removeAttribute(attribute)

        self._queue(remove, lambda: MFnDependencyNode(node).addAttribute(attribute))
        return self

    def _extension_parts(self, node_class, attribute):
        type_name = node_class.typeName() if isinstance(node_class, MNodeClass) else str(node_class)
        spec = attribute._attr if isinstance(attribute, MObject) and isinstance(attribute._attr, dict) else None
        if not type_name or not isinstance(spec, dict):
            _fail("(kInvalidParameter): An extension attribute needs a node class and an attribute")
        return type_name, spec

    def addExtensionAttribute(self, node_class, attribute, status=None):
        type_name, spec = self._extension_parts(node_class, attribute)
        flags = _extension_flags(type_name, spec)

        def add():
            _cmds.addExtension(**flags)

        def remove():
            _cmds.deleteExtension(nt=type_name, at=spec["name"], fd=True)

        self._queue(add, remove)
        _st(status)
        return self

    def removeExtensionAttribute(self, node_class, attribute, status=None):
        type_name, spec = self._extension_parts(node_class, attribute)
        flags = _extension_flags(type_name, spec)

        def remove():
            _cmds.deleteExtension(nt=type_name, at=spec["name"], fd=True)

        def add():
            _cmds.addExtension(**flags)

        self._queue(remove, add)
        _st(status)
        return self

    def removeExtensionAttributeIfUnset(self, node_class, attribute, status=None):
        type_name, spec = self._extension_parts(node_class, attribute)
        flags = _extension_flags(type_name, spec)

        def remove():
            _cmds.deleteExtension(nt=type_name, at=spec["name"], fd=False)

        def add():
            if not _cmds.addExtension(nt=type_name, ln=spec["name"], q=True, exists=True):
                _cmds.addExtension(**flags)

        self._queue(remove, add)
        _st(status)
        return self

    def linkExtensionAttributeToPlugin(self, plugin, attribute, status=None):
        _st(status)
        return self

    def unlinkExtensionAttributeFromPlugin(self, plugin, attribute, status=None):
        _st(status)
        return self

    def commandToExecute(self, command, status=None):
        text = str(command)
        self._queue(lambda: MGlobal.executeCommand(text), lambda: None)
        _st(status)
        return self

    def pythonCommandToExecute(self, command, status=None):
        text = str(command)
        self._queue(lambda: MGlobal.executePythonCommand(text), lambda: None)
        _st(status)
        return self

    def _plug_value(self, plug, value):
        held = MPlug(plug)
        old = held._value()
        self._queue(lambda: held._set(value), lambda: held._set(old))
        return self

    def newPlugValue(self, plug, value, status=None):
        data = value._data if isinstance(value, MObject) else value
        self._plug_value(plug, data)
        _st(status)
        return self

    def newPlugValueBool(self, plug, value, status=None):
        self._plug_value(plug, bool(value))
        _st(status)
        return self

    def newPlugValueChar(self, plug, value, status=None):
        self._plug_value(plug, int(value))
        _st(status)
        return self

    def newPlugValueDouble(self, plug, value, status=None):
        self._plug_value(plug, float(value))
        _st(status)
        return self

    newPlugValueFloat = newPlugValueDouble

    def newPlugValueInt(self, plug, value, status=None):
        self._plug_value(plug, int(value))
        _st(status)
        return self

    newPlugValueShort = newPlugValueInt
    newPlugValueInt64 = newPlugValueInt

    def newPlugValueString(self, plug, value, status=None):
        self._plug_value(plug, str(value))
        _st(status)
        return self

    def newPlugValueMAngle(self, plug, value, status=None):
        self._plug_value(plug, value.asRadians())
        _st(status)
        return self

    def newPlugValueMDistance(self, plug, value, status=None):
        self._plug_value(plug, value.asCentimeters())
        _st(status)
        return self

    def newPlugValueMTime(self, plug, value, status=None):
        self._plug_value(plug, value.asUnits(MTime.uiUnit()))
        _st(status)
        return self

    def removeMultiInstance(self, plug, break_connections, status=None):
        held = MPlug(plug)
        if not held.isElement():
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): Plug is not an array element")
        path = held._hostname()
        old = held._value()
        self._queue(lambda: _cmds.removeMultiInstance(path, b=bool(break_connections)), lambda: _cmds.setAttr(path, old))
        _st(status)
        return self

    def setMetadata(self, node, metadata, status=None):
        _check_node(node)
        _st(status, MStatus.kNotImplemented)
        _fail("(kNotImplemented): Metadata associations are not available to this host")

    def deleteMetadata(self, node, status=None):
        _check_node(node)
        _st(status)
        return self

    @staticmethod
    def className():
        return "MDGModifier"


def _attribute_flags(attribute):
    name = _attr_name(attribute)
    if name is None:
        _fail("(kInvalidParameter): An attribute is needed")
    spec = attribute._attr if isinstance(attribute, MObject) and isinstance(attribute._attr, dict) else {}
    kind = spec.get("type", "double")
    flags = {"longName": name}
    if spec.get("short"):
        flags["shortName"] = spec["short"]
    kinds = {"double": "double", "float": "double", "long": "long", "int": "long", "bool": "bool", "string": "string", "matrix": "matrix", "enum": "enum"}
    if kind in kinds:
        flags["attributeType"] = kinds[kind]
    elif kind in ("mesh", "nurbsCurve", "nurbsSurface"):
        flags["dataType"] = kind
    if spec.get("keyable"):
        flags["keyable"] = True
    if spec.get("hidden"):
        flags["hidden"] = True
    if spec.get("array"):
        flags["multi"] = True
    if spec.get("default") is not None:
        flags["defaultValue"] = spec["default"]
    return flags


class MDagModifier(MDGModifier):
    """A graph modifier that also creates nodes below a parent and reparents DAG nodes."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def createNode(self, type_name, parent=None, status=None):
        parent_id = None
        if parent is not None and not parent.isNull() and parent._kind != "world":
            parent_id = _check_node(parent)
        made = self._create(type_name, parent_id)
        _st(status)
        return made

    def reparentNode(self, node, new_parent=None, status=None):
        node_id = _check_node(node)
        was = _api("node.info", id=node_id)["parent"]

        def move(target):
            path = _api("node.info", id=node._id)["path"]
            if target:
                _cmds.parent(path, _api("node.info", id=target)["path"])
            else:
                _cmds.parent(path, world=True)

        target = None
        if new_parent is not None and not new_parent.isNull() and new_parent._kind != "world":
            target = _check_node(new_parent)
        self._queue(lambda: move(target), lambda: move(was))
        _st(status)
        return self

    @staticmethod
    def className():
        return "MDagModifier"


# ---------------------------------------------------------------------------------------------------------------------
# MURI


class MURI:
    """A URI split into scheme, authority, path, query items and fragment."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, source=None):
        self.clear()
        if isinstance(source, MURI):
            self.copy(source)
        elif source is not None:
            self.setURI(source)

    _ALIASES = {
        "_has_authority": "_hasAuthority", "_has_query": "_hasQuery", "_has_fragment": "_hasFragment",
        "_has_password": "_hasPassword", "_authority_ok": "_authorityOk", "_value_sep": "_valueSep",
        "_pair_sep": "_pairSep",
    }

    def __getattr__(self, name):
        alias = MURI._ALIASES.get(name)
        if alias is not None and alias in self.__dict__:
            return self.__dict__[alias]
        raise AttributeError(name)

    def clear(self):
        self._scheme = ""
        self._user = ""
        self._password = ""
        self._host = ""
        self._port = -1
        self._path = ""
        self._query = []
        self._fragment = ""
        self._has_authority = False
        self._has_query = False
        self._has_fragment = False
        self._has_password = False
        self._authority_ok = True
        self._value_sep = "="
        self._pair_sep = "&"
        return None

    def copy(self, other):
        if not isinstance(other, MURI):
            _fail("(kInvalidParameter): copy needs an MURI")
        self.clear()
        self._scheme = other._scheme
        self._user = other._user
        self._password = other._password
        self._host = other._host
        self._port = other._port
        self._path = other._path
        self._query = [list(item) for item in other._query]
        self._fragment = other._fragment
        self._has_authority = other._has_authority
        self._has_query = other._has_query
        self._has_fragment = other._has_fragment
        self._has_password = other._has_password
        self._authority_ok = other._authority_ok
        self._value_sep = other._value_sep
        self._pair_sep = other._pair_sep
        return None

    def assign(self, other):
        return self.copy(other)

    @staticmethod
    def _valid_scheme(text):
        return bool(text) and text[0].isalpha() and all(c.isalnum() or c in "+-." for c in text[1:])

    @staticmethod
    def _valid_port(text):
        if text == "":
            return -1
        if not text.isdigit():
            return None
        value = int(text)
        return value if value <= 65535 else None

    def _read_authority(self, text):
        self._user = self._password = self._host = ""
        self._port = -1
        self._has_password = False
        rest = text
        if "@" in rest:
            userinfo, rest = rest.rsplit("@", 1)
            if ":" in userinfo:
                self._user, self._password = userinfo.split(":", 1)
                self._has_password = True
            else:
                self._user = userinfo
        if rest.startswith("["):
            close = rest.find("]")
            if close < 0:
                self._host = rest
                return False
            self._host = rest[: close + 1]
            tail = rest[close + 1 :]
            if not tail:
                return True
            if not tail.startswith(":"):
                self._host = rest
                return False
            port = self._valid_port(tail[1:])
            if port is None:
                self._host = rest
                return False
            self._port = port
            return True
        if ":" not in rest:
            self._host = rest
            return True
        head, tail = rest.rsplit(":", 1)
        if ":" in tail:
            self._host = rest
            return True
        port = self._valid_port(tail)
        if port is None:
            self._host = rest
            return False
        self._host = head
        self._port = port
        return True

    def setURI(self, uri):
        text = str(uri)
        self.clear()
        if "#" in text:
            self._has_fragment = True
            text, self._fragment = text.split("#", 1)
        if "?" in text:
            self._has_query = True
            text, query = text.split("?", 1)
            if query:
                for pair in query.split(self._pair_sep):
                    if self._value_sep in pair:
                        key, value = pair.split(self._value_sep, 1)
                        self._query.append([key, value, True])
                    else:
                        self._query.append([pair, "", False])
                if query.endswith(self._pair_sep):
                    self._query.append(["", "", False])
        cut = len(text)
        for index, char in enumerate(text):
            if char == ":":
                cut = index
                break
            if char == "/":
                cut = len(text)
                break
        if 0 < cut < len(text) and self._valid_scheme(text[:cut]):
            self._scheme = text[:cut]
            text = text[cut + 1 :]
        if text.startswith("//"):
            self._has_authority = True
            rest = text[2:]
            if "/" in rest:
                authority, tail = rest.split("/", 1)
                self._path = "/" + tail
            else:
                authority = rest
            self._authority_ok = self._read_authority(authority)
        else:
            self._path = text
        return None

    def setScheme(self, scheme):
        text = str(scheme)
        if not self._valid_scheme(text):
            _fail("(kInvalidParameter): %r is not a scheme" % (text,))
        self._scheme = text
        return None

    def setPath(self, path):
        text = str(path)
        if self._has_authority and text and not text.startswith("/"):
            text = "/" + text
        self._path = text
        return None

    def setFragment(self, fragment):
        self._fragment = str(fragment)
        self._has_fragment = True
        return None

    def setFileName(self, fileName):
        cut = self._path.rfind("/")
        head = self._path[: cut + 1] if cut >= 0 else ""
        self._path = head + str(fileName)
        return None

    def setDirectory(self, directory):
        text = str(directory)
        if text and not text.endswith("/"):
            text += "/"
        self._path = text + str(self.getFileName(True))
        return None

    def setAuthority(self, authority):
        self._authority_ok = self._read_authority(str(authority))
        self._has_authority = True
        if not self._authority_ok:
            _fail("(kInvalidParameter): %r is not an authority" % (authority,))
        return None

    def setUserInfo(self, userInfo):
        text = str(userInfo)
        self._user = ""
        self._password = ""
        self._has_password = False
        if ":" in text:
            self._user, self._password = text.split(":", 1)
            self._has_password = True
        else:
            self._user = text
        self._has_authority = True
        self._authority_ok = True
        return None

    def setUserName(self, userName):
        self._user = str(userName)
        self._has_authority = True
        self._authority_ok = True
        return None

    def setPassword(self, password):
        self._password = str(password)
        self._has_password = True
        self._has_authority = True
        self._authority_ok = True
        return None

    def setHost(self, host):
        self._host = str(host)
        self._has_authority = True
        self._authority_ok = True
        return None

    def setPort(self, port):
        value = int(port)
        if value < -1 or value > 65535:
            _fail("(kInvalidParameter): %d is not a port" % value)
        self._port = value
        if value >= 0:
            self._has_authority = True
        self._authority_ok = True
        return None

    def addQueryItem(self, key, value):
        self._query.append([str(key), str(value), True])
        self._has_query = True
        return None

    def setQueryDelimiters(self, valueDelimiter, pairDelimiter):
        value, pair = str(valueDelimiter), str(pairDelimiter)
        if len(value) != 1 or len(pair) != 1 or value == "\0" or pair == "\0" or value == pair:
            _fail("(kInvalidParameter): the query delimiters must be two different characters")
        self._value_sep, self._pair_sep = value, pair
        return None

    def asString(self):
        out = ""
        if self._scheme:
            out += self._scheme + ":"
        authority = self.getAuthority()
        if self._has_authority:
            out += "//" + authority
        out += self._path
        if self._query:
            pairs = []
            for key, value, has_value in self._query:
                pairs.append(key + (self._value_sep + value if has_value else ""))
            out += "?" + self._pair_sep.join(pairs)
        if self._has_fragment:
            out += "#" + self._fragment
        return out

    def getScheme(self):
        return self._scheme

    def getPath(self):
        return self._path

    def getFragment(self):
        return self._fragment

    def getFileName(self, includeExtension=True):
        name = self._path.rsplit("/", 1)[-1]
        if includeExtension:
            return name
        cut = name.rfind(".")
        return name[:cut] if cut > 0 else name

    def getDirectory(self):
        cut = self._path.rfind("/")
        return self._path[: cut + 1] if cut >= 0 else ""

    def getAuthority(self):
        out = ""
        if self._user or self._password:
            out += self._user
            if self._has_password:
                out += ":" + self._password
            out += "@"
        out += self._host
        if self._port >= 0:
            out += ":" + str(self._port)
        return out

    def getUserInfo(self):
        if not self._user and not self._password:
            return ""
        return self._user + (":" + self._password if self._has_password else "")

    def getUserName(self):
        return self._user

    def getPassword(self):
        return self._password

    def getHost(self):
        return self._host

    def getPort(self):
        return self._port

    def getAllQueryItemKeys(self):
        return MStringArray([item[0] for item in self._query])

    def getQueryItemValue(self, key):
        key = str(key)
        for item_key, value, _has_value in self._query:
            if item_key == key:
                return value
        return ""

    def getAllQueryItemValues(self, key):
        key = str(key)
        return MStringArray([value for item_key, value, _has_value in self._query if item_key == key])

    def getQueryValueDelimiter(self):
        return self._value_sep

    def getQueryPairDelimiter(self):
        return self._pair_sep

    def removeQueryItem(self, key):
        key = str(key)
        for index, item in enumerate(self._query):
            if item[0] == key:
                del self._query[index]
                break
        return None

    def removeAllQueryItems(self, key):
        key = str(key)
        self._query = [item for item in self._query if item[0] != key]
        return None

    def isEmpty(self):
        return not self.asString()

    def isValid(self):
        if not self._scheme and not self._has_authority:
            return False
        if self._scheme and not self._valid_scheme(self._scheme):
            return False
        if "\\" in self._path or "\\" in self._host:
            return False
        return self._authority_ok

    def __eq__(self, other):
        return isinstance(other, MURI) and self.asString() == other.asString()

    def __ne__(self, other):
        return not self == other

    def __hash__(self):
        return hash(self.asString())

    def __repr__(self):
        return "aztek.OpenAztek.MURI(%r)" % self.asString()

    @staticmethod
    def isValidURI(uri):
        made = MURI(uri)
        text = str(uri)
        if not made.isValid():
            return False
        # A bare path or a drive path is not a URI; the reference wants a scheme or an authority.
        return bool(made._scheme or made._has_authority or text[:2] in ("//",))

    @staticmethod
    def className():
        return "MURI"


# ---------------------------------------------------------------------------------------------------------------------
# MNamespace


def _namespace_absolute(name):
    """An absolute namespace path from the root, as the namespace command takes one."""
    text = str(name)
    if not text or text == ":":
        return ":"
    return ":" + text.lstrip(":")


class MNamespace:
    """The scene's namespaces, through the host's namespace commands."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    @staticmethod
    def className():
        return "MNamespace"

    @staticmethod
    def addNamespace(name, parent=None):
        if parent:
            _cmds.namespace(addNamespace=str(name).lstrip(":"), parent=_namespace_absolute(parent))
        else:
            _cmds.namespace(addNamespace=_namespace_absolute(name))
        return None

    @staticmethod
    def validateName(name, status=None):
        value = MString(_cmds.namespace(validateName=str(name)))
        _st(status)
        return value

    @staticmethod
    def currentNamespace(status=None):
        value = _cmds.namespace(query=True)
        _st(status)
        return MString(str(value) if value else ":")

    @staticmethod
    def setCurrentNamespace(name, status=None):
        _cmds.namespace(setNamespace=_namespace_absolute(name))
        _st(status)
        return None

    @staticmethod
    def getNamespaces(parentNamespace=None, recurse=False, status=None):
        if isinstance(parentNamespace, bool) and recurse is False:
            recurse, parentNamespace = parentNamespace, None
        if parentNamespace is None or parentNamespace is False:
            names = _cmds.namespaceInfo(listOnlyNamespaces=True, recurse=bool(recurse))
        else:
            names = _cmds.namespaceInfo(_namespace_absolute(parentNamespace), listOnlyNamespaces=True, recurse=bool(recurse))
        _st(status)
        return MStringArray(names or [])

    @staticmethod
    def namespaceExists(name, status=None):
        _st(status)
        return bool(_cmds.namespace(exists=_namespace_absolute(name)))

    @staticmethod
    def parentNamespace(status=None):
        value = _cmds.namespaceInfo(parent=True)
        _st(status)
        return MString(_namespace_absolute(value or ":"))

    @staticmethod
    def removeNamespace(name, removeContents=False, status=None):
        _cmds.namespace(removeNamespace=_namespace_absolute(name), deleteNamespaceContent=bool(removeContents))
        _st(status)
        return None

    @staticmethod
    def renameNamespace(oldName, newName, parent=None, status=None):
        target = _namespace_absolute("%s:%s" % (parent, newName)) if parent else _namespace_absolute(newName)
        _cmds.namespace(rename=(_namespace_absolute(oldName), target))
        _st(status)
        return None

    @staticmethod
    def getNamespaceObjects(parentNamespace, recurse=False, status=None):
        names = _cmds.namespaceInfo(_namespace_absolute(parentNamespace), listOnlyDependencyNodes=True, recurse=bool(recurse))
        out = MObjectArray()
        for name in names or []:
            try:
                out.append(_node_object(_node_id_named(name)))
            except RuntimeError:
                pass
        _st(status)
        return out

    @staticmethod
    def moveNamespace(src, dst, force=False, status=None):
        _cmds.namespace(moveNamespace=(_namespace_absolute(src), _namespace_absolute(dst)), force=bool(force))
        if str(dst) not in ("", ":") and not MNamespace.namespaceExists(dst):
            _cmds.namespace(addNamespace=str(dst).lstrip(":"))
        if str(src) not in ("", ":") and MNamespace.namespaceExists(src):
            try:
                _cmds.namespace(removeNamespace=_namespace_absolute(src))
            except RuntimeError:
                pass
        _st(status)
        return None

    @staticmethod
    def rootNamespace(status=None):
        _st(status)
        return MString(":")

    @staticmethod
    def relativeNames(status=None):
        _st(status)
        return False

    @staticmethod
    def setRelativeNames(newState, status=None):
        if newState:
            _st(status, MStatus.kNotImplemented)
            _fail("(kNotImplemented): Relative namespace names are not supported")
        _st(status)
        return None

    @staticmethod
    def getNamespaceFromName(fullName, status=None):
        text = str(fullName)
        _st(status)
        return MString(text.rpartition(":")[0] if ":" in text else "")

    @staticmethod
    def stripNamespaceFromName(fullName, status=None):
        _st(status)
        return MString(str(fullName).rpartition(":")[2])

    @staticmethod
    def makeNamepathAbsolute(name, status=None):
        text = str(name)
        _st(status)
        if text.startswith(":"):
            return MString(text)
        here = str(MNamespace.currentNamespace()).lstrip(":")
        return MString(":" + (here + ":" if here and here != ":" else "") + text)


# ---------------------------------------------------------------------------------------------------------------------
# MNodeClass


class MNodeClass:
    """A node type: its id and name, classification, plug-in and extension attributes."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    def __init__(self, nodeClass):
        self._name = _node_class_type_name(nodeClass)
        info = _node_class_info(self._name)
        if not info:
            _fail("(kInvalidParameter): Unknown node type")

    def typeId(self, status=None):
        # Built-in node types have no numeric id here (the reference reports 0 for them); a plug-in id registered
        # through the modifier's table is handed back as it was recorded.
        _st(status)
        made = MTypeId(_TYPE_NAME_BY_ID_REVERSE.get(self._name, 0))
        _TYPE_NAME_BY_ID[made._id] = self._name
        return made

    def typeName(self, status=None):
        _st(status)
        return MString(self._name)

    def classification(self, status=None):
        _st(status)
        return MString(_NODE_CLASS_CLASSIFICATIONS.get(self._name, ""))

    def addToClassification(self, text, status=None):
        parts = [part for part in _NODE_CLASS_CLASSIFICATIONS.get(self._name, "").split(":") if part]
        for token in str(text).split(":"):
            if token and token not in parts:
                parts.append(token)
        _NODE_CLASS_CLASSIFICATIONS[self._name] = ":".join(parts)
        _st(status)
        return None

    def removeFromClassification(self, text, status=None):
        gone = {part for part in str(text).split(":") if part}
        parts = [part for part in _NODE_CLASS_CLASSIFICATIONS.get(self._name, "").split(":") if part and part not in gone]
        _NODE_CLASS_CLASSIFICATIONS[self._name] = ":".join(parts)
        _st(status)
        return None

    def pluginName(self, status=None):
        _st(status)
        return MString(_node_class_info(self._name)["owner"])

    def addExtensionAttribute(self, attribute, status=None):
        spec = attribute._attr if isinstance(attribute, MObject) and attribute._kind == "attr" else None
        if not isinstance(spec, dict):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): An attribute is needed")
        _cmds.addExtension(**_extension_flags(self._name, spec))
        _st(status)
        return None

    def removeExtensionAttribute(self, attribute, status=None):
        spec = attribute._attr if isinstance(attribute, MObject) and attribute._kind == "attr" else None
        if not isinstance(spec, dict):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): An attribute is needed")
        _cmds.deleteExtension(nt=self._name, at=spec["name"], fd=True)
        _st(status)
        return None

    def removeExtensionAttributeIfUnset(self, attribute, status=None):
        spec = attribute._attr if isinstance(attribute, MObject) and attribute._kind == "attr" else None
        if not isinstance(spec, dict):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): An attribute is needed")
        if not _cmds.addExtension(nt=self._name, ln=spec["name"], q=True, exists=True):
            _st(status, MStatus.kInvalidParameter)
            _fail("(kInvalidParameter): That is not an extension attribute of this node type")
        _cmds.deleteExtension(nt=self._name, at=spec["name"], fd=False)
        if _cmds.addExtension(nt=self._name, ln=spec["name"], q=True, exists=True):
            _st(status, MStatus.kFailure)
            _fail("(kFailure): The attribute is in use, so it was kept")
        _st(status)
        return None

    def getAttributes(self, attributes, status=None):
        attributes[:] = [_node_class_attr(spec) for spec in _node_class_info(self._name)["attrs"]]
        _st(status)
        return None

    def attributeCount(self, status=None):
        _st(status)
        return len(_node_class_info(self._name)["attrs"])

    def attribute(self, which, status=None):
        attributes = _node_class_info(self._name)["attrs"]
        if isinstance(which, int):
            if not 0 <= which < len(attributes):
                _st(status, MStatus.kInvalidParameter)
                _fail("(kInvalidParameter): The attribute index is out of range")
            _st(status)
            return _node_class_attr(attributes[which])
        for spec in attributes:
            if which in (spec["long"], spec["short"]):
                _st(status)
                return _node_class_attr(spec)
            child = _node_class_child(spec, str(which))
            if child is not None:
                _st(status)
                return _node_class_attr(spec, child[0], child[1], "float")
        _st(status, MStatus.kInvalidParameter)
        _fail("(kInvalidParameter): Cannot find attribute named %r" % (which,))

    def hasAttribute(self, name, status=None):
        _st(status)
        for spec in _node_class_info(self._name)["attrs"]:
            if str(name) in (spec["long"], spec["short"]) or _node_class_child(spec, str(name)) is not None:
                return True
        return False

    @staticmethod
    def className():
        return "MNodeClass"





# ---------------------------------------------------------------------------------------------------------------------
# MGlobal


def _mask_with(names):
    mask = MSelectionMask()
    mask._names = set(names)
    return mask


def _point3(point):
    return (float(point[0]), float(point[1]), float(point[2]))


_GLOBAL_STATE = {
    "preselect": [],
    "rich": None,
    "display_cv": False,
    "stow": False,
    "error_on": False,
    "error_path": "OpenMayaErrorLog",
    "error_default": "OpenMayaErrorLog",
    "error_file": None,
    "tool_context": None,
}

_OBJECT_MASK_NAMES = [
    "camera", "cluster", "curve", "dimension", "emitter", "field", "fluid", "hairSystem", "handle", "ikHandle",
    "implicitGeometry", "joint", "lattice", "light", "locator", "nurbsCurve", "nurbsSurface", "particleShape",
    "plane", "polymesh", "rigidBody", "subdiv", "texture",
]
_COMPONENT_MASK_NAMES = [
    "controlVertex", "edge", "facet", "polymeshUV", "polymeshVertex", "polymeshVtxFace", "polymeshEdge",
    "polymeshFace", "vertex", "surfaceUV", "surfaceFace", "curveParameterPoint", "editPoint", "hull",
    "latticePoint", "particle",
]


def _read_mask(names):
    found = []
    for name in names:
        try:
            if _cmds.selectType(q=True, **{name: True}):
                found.append(name)
        except RuntimeError:
            pass
    return _mask_with(found)


def _write_mask(names, mask):
    if isinstance(mask, int) and not isinstance(mask, bool):
        wanted = set(names)
    elif isinstance(mask, MSelectionMask):
        wanted = set(mask._names)
    else:
        wanted = set(mask)
    known = {name for name in names if name in wanted}
    if known:
        _cmds.selectType(**{name: True for name in known})


class MGlobal:
    """The application-wide calls: selection, masks, option variables, scripts and the error log."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    kReplaceList = 0
    kXORWithList = 1
    kAddToList = 2
    kRemoveFromList = 3
    kAddToHeadOfList = 4

    kInteractive = 0
    kBatch = 1
    kLibraryApp = 2
    kBaseUIMode = 3

    kSelectObjectMode = 0
    kSelectComponentMode = 1
    kSelectRootMode = 2
    kSelectLeafMode = 3
    kSelectTemplateMode = 4

    kSurfaceSelectMethod = 0
    kWireframeSelectMethod = 1

    kHighIdlePriority = 0
    kLowIdlePriority = 1
    kVeryLowIdlePriority = 2

    @staticmethod
    def mayaVersion():
        return MString("2024")

    @staticmethod
    def apiVersion():
        return 20240000

    @staticmethod
    def mayaState(status=None):
        _st(status)
        return MGlobal.kInteractive

    @staticmethod
    def isCustomVersion():
        return False

    @staticmethod
    def customVersionString():
        return MString("")

    @staticmethod
    def customVersionMajor():
        return 0

    @staticmethod
    def customVersionMinor():
        return 0

    @staticmethod
    def customVersionClient():
        return MString("")

    @staticmethod
    def customVersion():
        return 0

    @staticmethod
    def getAbsolutePathToResources():
        try:
            path = _cmds.internalVar(installFolder=True)
        except RuntimeError:
            path = ""
        return MString(path or ".")

    @staticmethod
    def isDefaultLanguage():
        return True

    @staticmethod
    def getUILanguage():
        return MString("en")

    # Selection

    @staticmethod
    def _selected_names():
        return _cmds.ls(sl=True) or []

    @staticmethod
    def _adjust(names, adjustment):
        if adjustment == MGlobal.kReplaceList:
            if not any(_COMPONENT_PATTERN.match(name) for name in names):
                _cmds.selectMode("object")
            if names:
                _cmds.select(names)
            else:
                _cmds.select(clear=True)
        elif names:
            if adjustment == MGlobal.kXORWithList:
                _cmds.select(names, toggle=True)
            elif adjustment == MGlobal.kRemoveFromList:
                _cmds.select(names, deselect=True)
            elif adjustment == MGlobal.kAddToHeadOfList:
                _cmds.select(names, add=True, addFirst=True)
            else:
                _cmds.select(names, add=True)

    @staticmethod
    def getActiveSelectionList(dest=None, orderedSelectionIfAvailable=False, status=None):
        made = MSelectionList()
        for name in MGlobal._selected_names():
            made.add(name)
        _st(status)
        if dest is not None:
            dest.copy(made)
            return None
        return made

    @staticmethod
    def setActiveSelectionList(src, listAdjustment=kReplaceList):
        MGlobal._adjust([str(name) for name in src.getSelectionStrings()], int(listAdjustment))
        return None

    @staticmethod
    def selectCommand(src, listAdjustment=kReplaceList):
        names = src.getSelectionStrings() if isinstance(src, MSelectionList) else list(src)
        MGlobal._adjust([str(name) for name in names], int(listAdjustment))
        return None

    @staticmethod
    def selectByName(name, listAdjustment=kAddToList):
        found = _cmds.ls(str(name)) or []
        if not found:
            _fail("(kInvalidParameter): Object does not exist")
        MGlobal._adjust(found, int(listAdjustment))
        return None

    @staticmethod
    def select(obj, component=None, listAdjustment=kAddToList):
        made = obj if isinstance(obj, MSelectionList) else MSelectionList()
        if not isinstance(obj, MSelectionList):
            if component is not None and not component.isNull():
                made.add((obj, component))
            else:
                made.add(obj)
        MGlobal._adjust([str(name) for name in made.getSelectionStrings()], int(listAdjustment))
        return None

    @staticmethod
    def unselect(obj, component=None):
        if isinstance(obj, MSelectionList):
            names = [str(name) for name in obj.getSelectionStrings()]
        elif isinstance(obj, MDagPath):
            names = [str(obj.fullPathName())]
        elif isinstance(obj, MObject):
            names = [_api("node.info", id=_check_node(obj))["path"]]
        else:
            names = [str(obj)]
        if names:
            _cmds.select(names, deselect=True)
        return None

    @staticmethod
    def unselectByName(name):
        _cmds.select(str(name), deselect=True)
        return None

    @staticmethod
    def clearSelectionList():
        _cmds.select(clear=True)
        return None

    @staticmethod
    def getSelectionListByName(name, dest=None):
        made = MSelectionList()
        made.add(str(name))
        if dest is not None:
            dest.copy(made)
            return None
        return made

    @staticmethod
    def isSelected(obj, status=None):
        try:
            selected = set(_cmds.ls(sl=True, long=True) or [])
        except RuntimeError:
            selected = set()
        if isinstance(obj, str):
            name = obj
        elif isinstance(obj, MDagPath):
            name = str(obj.fullPathName())
        elif isinstance(obj, MObject):
            try:
                name = _api("node.info", id=_check_node(obj))["path"]
            except RuntimeError:
                _st(status)
                return False
        else:
            _st(status)
            return False
        _st(status)
        short = {value.lstrip("|") for value in selected}
        return name in selected or name.lstrip("|") in short

    @staticmethod
    def selectFromScreen(*args):
        return False

    @staticmethod
    def getLiveList(dest=None):
        made = MSelectionList()
        if dest is not None:
            dest.copy(made)
            return None
        return made

    @staticmethod
    def getHiliteList(dest=None):
        made = MSelectionList()
        for name in MGlobal._selected_names():
            try:
                made.add(name)
            except RuntimeError:
                pass
        if dest is not None:
            dest.merge(made)
            return None
        return made

    @staticmethod
    def setHiliteList(src):
        names = [str(name) for name in src.getSelectionStrings()]
        _cmds.select(names, replace=True) if names else _cmds.select(clear=True)
        return None

    @staticmethod
    def getPreselectionHiliteList(dest=None):
        made = MSelectionList()
        for name in _GLOBAL_STATE["preselect"]:
            try:
                made.add(name)
            except RuntimeError:
                pass
        if dest is not None:
            dest.copy(made)
            return None
        return made

    @staticmethod
    def setPreselectionHiliteList(src):
        _GLOBAL_STATE["preselect"] = [str(name) for name in src.getSelectionStrings()]
        return None

    @staticmethod
    def getRichSelection(dest=None, defaultToActiveSelection=True):
        rich = _GLOBAL_STATE["rich"]
        if rich is None:
            rich = MRichSelection()
            rich.setSelection(MGlobal.getActiveSelectionList())
        if dest is not None:
            dest.copy(rich)
            return None
        return MRichSelection(rich)

    @staticmethod
    def setRichSelection(src):
        _GLOBAL_STATE["rich"] = MRichSelection(src)
        MGlobal.setActiveSelectionList(src._selection)
        return None

    @staticmethod
    def setDisplayCVs(src, state):
        _GLOBAL_STATE["display_cv"] = bool(state)
        return None

    @staticmethod
    def getAssociatedSets(src, dest=None):
        made = MObjectArray()
        names = src.getSelectionStrings() if isinstance(src, MSelectionList) else [str(src)]
        seen = set()
        for name in names:
            base = str(name).split(".")[0]
            for set_name in _cmds.listSets(object=base) or []:
                if set_name not in seen:
                    seen.add(set_name)
                    try:
                        made.append(_node_object(_node_id_named(set_name)))
                    except RuntimeError:
                        pass
        if dest is not None:
            dest[:] = list(made)
            return None
        return made

    @staticmethod
    def getFunctionSetList(obj, dest=None):
        names = [str(value) for value in obj._fns()]
        if dest is not None:
            dest[:] = names
            return None
        return MStringArray(names)

    # Modes and masks

    @staticmethod
    def selectionMode(status=None):
        try:
            mode = _cmds.selectMode(q=True)
        except RuntimeError:
            mode = "object"
        _st(status)
        return MGlobal.kSelectObjectMode if mode == "object" else MGlobal.kSelectComponentMode

    @staticmethod
    def setSelectionMode(mode):
        if int(mode) == MGlobal.kSelectObjectMode:
            _cmds.selectMode("object")
        elif int(mode) == MGlobal.kSelectComponentMode:
            _cmds.selectMode("vertex")
        else:
            return False
        return True

    @staticmethod
    def selectionMethod(status=None):
        _st(status)
        return MGlobal.kWireframeSelectMethod

    @staticmethod
    def objectSelectionMask(status=None):
        _st(status)
        return _read_mask(_OBJECT_MASK_NAMES)

    @staticmethod
    def setObjectSelectionMask(mask):
        _write_mask(_OBJECT_MASK_NAMES, mask)
        return None

    @staticmethod
    def componentSelectionMask(status=None):
        _st(status)
        return _read_mask(_COMPONENT_MASK_NAMES)

    @staticmethod
    def setComponentSelectionMask(mask):
        _write_mask(_COMPONENT_MASK_NAMES, mask)
        return None

    @staticmethod
    def animSelectionMask(status=None):
        _st(status)
        return _read_mask(["animCurve", "animKeyframe"])

    @staticmethod
    def setAnimSelectionMask(mask):
        _write_mask(["animCurve", "animKeyframe"], mask)
        return None

    @staticmethod
    def miscSelectionMask(status=None):
        _st(status)
        return _read_mask(["imagePlane", "springComponent"])

    @staticmethod
    def setMiscSelectionMask(mask):
        _write_mask(["imagePlane", "springComponent"], mask)
        return None

    @staticmethod
    def trackSelectionOrderEnabled(status=None):
        try:
            value = bool(_cmds.selectPref(q=True, trackSelectionOrder=True))
        except RuntimeError:
            value = False
        _st(status)
        return value

    @staticmethod
    def setTrackSelectionOrderEnabled(enable):
        _cmds.selectPref(trackSelectionOrder=bool(enable))
        return None

    # Option variables

    @staticmethod
    def optionVarExists(name):
        try:
            return bool(_cmds.optionVar(exists=str(name)))
        except RuntimeError:
            return False

    @staticmethod
    def optionVarIntValue(name, exists=None):
        try:
            value = _cmds.optionVar(q=str(name))
        except RuntimeError:
            value = None
        _put(exists, value is not None) if exists is not None else None
        return int(value) if isinstance(value, (int, float)) and not isinstance(value, bool) else 0

    @staticmethod
    def optionVarDoubleValue(name, exists=None):
        try:
            value = _cmds.optionVar(q=str(name))
        except RuntimeError:
            value = None
        _put(exists, value is not None) if exists is not None else None
        return float(value) if isinstance(value, (int, float)) and not isinstance(value, bool) else 0.0

    @staticmethod
    def optionVarStringValue(name, exists=None):
        try:
            value = _cmds.optionVar(q=str(name))
        except RuntimeError:
            value = None
        _put(exists, value is not None) if exists is not None else None
        return MString("" if value is None else value)

    @staticmethod
    def setOptionVarValue(name, value):
        if isinstance(value, bool):
            _cmds.optionVar(iv=(str(name), int(value)))
        elif isinstance(value, int):
            _cmds.optionVar(iv=(str(name), value))
        elif isinstance(value, float):
            _cmds.optionVar(fv=(str(name), value))
        else:
            _cmds.optionVar(sv=(str(name), str(value)))
        return True

    @staticmethod
    def getOptionVarValue(name, out):
        if not MGlobal.optionVarExists(name):
            return False
        value = _cmds.optionVar(q=str(name))
        if isinstance(out, list):
            out[:] = [value]
        else:
            _put(out, value)
        return True

    @staticmethod
    def removeOptionVar(name):
        _cmds.optionVar(rm=str(name))
        return None

    # Scripts and idle work

    @staticmethod
    def _mel(command):
        import json

        value = json.loads(_az.mel(str(command)))
        if isinstance(value, dict) and "__error__" in value:
            raise RuntimeError(value["__error__"])
        return value

    @staticmethod
    def executeCommand(command, *args):
        out = None
        rest = args
        if args and not isinstance(args[0], bool):
            out, rest = args[0], args[1:]
        if out is None:
            MGlobal._mel(command)
            return None
        value = MGlobal._mel(command)
        if isinstance(out, MCommandResult):
            out._v = value
        elif isinstance(out, list):
            out[:] = value if isinstance(value, list) else ([] if value is None else [value])
        else:
            _put(out, value[0] if isinstance(value, list) and value else value)
        return None

    @staticmethod
    def executeCommandStringResult(command, displayEnabled=False, undoEnabled=False, status=None):
        value = MGlobal._mel(command)
        _st(status)
        if isinstance(value, list):
            return MStringArray([str(item) for item in value])
        return MString("" if value is None else str(value))

    @staticmethod
    def executeCommandOnIdle(command, displayEnabled=False):
        _az.mel(str(command))
        return None

    @staticmethod
    def executePythonCommand(command, *args):
        import __main__

        out = None
        if args and not isinstance(args[0], bool):
            out, args = args[0], args[1:]
        globals_ = __main__.__dict__
        try:
            code = compile(str(command), "<executePythonCommand>", "eval")
        except SyntaxError:
            exec(compile(str(command), "<executePythonCommand>", "exec"), globals_)
            value = None
        else:
            value = eval(code, globals_)
        if out is None:
            return value
        if isinstance(out, list):
            out[:] = value if isinstance(value, list) else ([] if value is None else [value])
        elif out is not None:
            _put(out, value)
        return None

    @staticmethod
    def executePythonCommandStringResult(command, displayEnabled=False, undoEnabled=False, status=None):
        value = MGlobal.executePythonCommand(command)
        _st(status)
        if isinstance(value, list):
            return MStringArray([str(item) for item in value])
        return MString("" if value is None else str(value))

    @staticmethod
    def executePythonCommandOnIdle(command, displayEnabled=False):
        MGlobal.executePythonCommand(command)
        return None

    @staticmethod
    def executeTaskOnIdle(task, clientData=None, priority=kLowIdlePriority):
        if not callable(task):
            return False
        try:
            _cmds.evalDeferred(lambda: task() if clientData is None else task(clientData))
        except RuntimeError:
            return False
        return True

    @staticmethod
    def callPythonFunction(func, args):
        if args is None:
            return func()
        if isinstance(args, (tuple, list)):
            return func(*args)
        return func(args)

    @staticmethod
    def catchAndReportPythonException():
        import traceback

        MGlobal.displayError(traceback.format_exc().rstrip())
        return None

    @staticmethod
    def formatPythonError(exception, format, args=None):
        text = "" if exception is None else str(exception)
        try:
            if args is None:
                return MString(str(format) % (text,))
            if isinstance(args, (tuple, list)):
                return MString(str(format) % tuple(args))
            return MString(str(format) % (args,))
        except (TypeError, ValueError):
            return MString("%s: %s" % (format, text))

    @staticmethod
    def displayInfo(message):
        _az.write(str(message), 3)
        return None

    @staticmethod
    def displayWarning(message):
        _az.write("# Warning: %s #" % (message,), 4)
        return None

    @staticmethod
    def displayError(message):
        _az.write("# Error: %s #" % (message,), 2)
        return None

    @staticmethod
    def isUndoing():
        return False

    @staticmethod
    def isRedoing():
        return False

    # Model

    @staticmethod
    def addToModel(obj, parent=None):
        try:
            name = obj if isinstance(obj, str) else _api("node.info", id=_check_node(obj))["path"]
            if parent is not None and not parent.isNull() and parent._kind != "world":
                _cmds.parent(name, _api("node.info", id=_check_node(parent))["path"])
            else:
                _cmds.parent(name, world=True)
        except RuntimeError:
            return False
        return True

    @staticmethod
    def addToModelAt(obj, point, scale=None, rotation=None, order=0):
        if not MGlobal.addToModel(obj):
            return False
        try:
            name = obj if isinstance(obj, str) else _api("node.info", id=_check_node(obj))["path"]
            _cmds.xform(name, ws=True, t=list(_point3(point)))
            if scale is not None:
                _cmds.xform(name, ws=True, s=list(scale))
            if rotation is not None:
                _cmds.xform(name, ws=True, ro=list(rotation))
        except RuntimeError:
            return False
        return True

    @staticmethod
    def removeFromModel(obj):
        return False

    @staticmethod
    def deleteNode(obj):
        try:
            name = obj if isinstance(obj, str) else _api("node.info", id=_check_node(obj))["path"]
            _cmds.delete(name)
        except RuntimeError:
            return False
        return True

    @staticmethod
    def currentToolContext():
        return _GLOBAL_STATE["tool_context"] or MObject()

    @staticmethod
    def viewFrame(time):
        try:
            _cmds.currentTime(float(time))
        except RuntimeError:
            return False
        return True

    @staticmethod
    def sourceFile(fileName):
        try:
            MGlobal._mel('source "%s"' % (str(fileName),))
        except RuntimeError:
            return False
        return True

    # Axes

    @staticmethod
    def isYAxisUp(status=None):
        value = _cmds.upAxis(q=True, axis=True) == "y"
        _st(status)
        return value

    @staticmethod
    def isZAxisUp(status=None):
        value = _cmds.upAxis(q=True, axis=True) == "z"
        _st(status)
        return value

    @staticmethod
    def upAxis():
        return MVector(0, 0, 1) if MGlobal.isZAxisUp() else MVector(0, 1, 0)

    @staticmethod
    def setYAxisUp(rotateView=False):
        _cmds.upAxis(axis="y", rotateView=bool(rotateView))
        return None

    @staticmethod
    def setZAxisUp(rotateView=False):
        _cmds.upAxis(axis="z", rotateView=bool(rotateView))
        return None

    # The stow state and the error log

    @staticmethod
    def setDisableStow(state):
        _GLOBAL_STATE["stow"] = bool(state)
        return None

    @staticmethod
    def disableStow():
        return _GLOBAL_STATE["stow"]

    @staticmethod
    def defaultErrorLogPathName():
        return MString(_GLOBAL_STATE["error_default"])

    @staticmethod
    def resetToDefaultErrorLogPathName():
        _GLOBAL_STATE["error_path"] = _GLOBAL_STATE["error_default"]
        return True

    @staticmethod
    def setErrorLogPathName(path):
        _GLOBAL_STATE["error_path"] = str(path)
        return True

    @staticmethod
    def errorLogPathName():
        return MString(_GLOBAL_STATE["error_path"])

    @staticmethod
    def _open_error_log():
        handle = _GLOBAL_STATE["error_file"]
        if handle is None or handle.closed:
            _GLOBAL_STATE["error_file"] = open(_GLOBAL_STATE["error_path"], "a", encoding="utf-8")

    @staticmethod
    def startErrorLogging(logPathName=None):
        if logPathName is not None:
            _GLOBAL_STATE["error_path"] = str(logPathName)
        MGlobal._open_error_log()
        _GLOBAL_STATE["error_on"] = True
        return True

    @staticmethod
    def stopErrorLogging():
        _GLOBAL_STATE["error_on"] = False
        return True

    @staticmethod
    def closeErrorLog():
        handle = _GLOBAL_STATE["error_file"]
        if handle is not None:
            try:
                handle.close()
            except OSError:
                pass
        _GLOBAL_STATE["error_file"] = None
        _GLOBAL_STATE["error_on"] = False
        return True

    @staticmethod
    def errorLoggingIsOn():
        return _GLOBAL_STATE["error_on"]

    @staticmethod
    def doErrorLogEntry(entry):
        if not _GLOBAL_STATE["error_on"] and _GLOBAL_STATE["error_file"] is None:
            return False
        try:
            MGlobal._open_error_log()
            _GLOBAL_STATE["error_file"].write(str(entry) + "\n")
            _GLOBAL_STATE["error_file"].flush()
        except OSError:
            return False
        return True

    @staticmethod
    def className():
        return "MGlobal"


# ---------------------------------------------------------------------------------------------------------------------
# MFileIO


_FILE_STATE = {
    "stage": None,
    "opened": "",
    "imported": "",
    "saved": "",
    "exported": "",
    "referenced": "",
    "rename": "",
    "export_kind": 0,
    "error": False,
    "metadata": None,
}


def _file_one(value):
    if isinstance(value, (list, tuple)):
        return value[0] if value else ""
    return value


def _file_call(stage, *args, **kwargs):
    was = _FILE_STATE["stage"]
    _FILE_STATE["stage"] = stage
    try:
        return _cmds.file(*args, **kwargs)
    finally:
        _FILE_STATE["stage"] = was


def _file_fill(target, values):
    target[:] = [str(value) for value in (values or [])]
    return None


def _node_name(value):
    if isinstance(value, str):
        return value
    return _api("node.info", id=_check_node(value))["path"]


def _quoted_words(text):
    out = []
    for piece in _re.findall(r'"((?:[^"\\]|\\.)*)"', str(text)):
        out.append(_re.sub(r"\\(.)", r"\1", piece))
    return out


def _broken_plugs(lines):
    sources, dests = MPlugArray(), MPlugArray()
    for line in lines:
        names = _quoted_words(line)
        if len(names) < 2:
            continue
        found = []
        for name in names[:2]:
            selection = MSelectionList()
            try:
                selection.add(name)
                found.append(selection.getPlug(0))
            except RuntimeError:
                break
        if len(found) == 2:
            sources.append(found[0])
            dests.append(found[1])
    return sources, dests


class MFileIO:
    """The scene file: reading and writing it, its references, and the state around an operation."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))

    kLoadDefault = 0
    kLoadAllReferences = 1
    kLoadNoReferences = 2

    kRemoveNamespaceIfEmpty = 0
    kMergeNamespaceWithRootNamespace = 1
    kMergeNamespaceWithParentNamespace = 2
    kForceDeleteNamespaceContent = 3

    kExportTypeAll = 0
    kExportTypeSelected = 1
    kExportTypeAnim = 2
    kExportTypeAnimFromReference = 3
    kExportTypeAsReference = 4
    kExportTypeEdits = 5
    kExportTypePrefObjects = 6

    kVersion4_0 = 0
    kVersion4_5 = 1
    kVersion5_0 = 2
    kVersion6_0 = 3
    kVersion6_5 = 4
    kVersion7_0 = 5
    kVersion8_0 = 6
    kVersion8_5 = 7
    kVersion2008 = 8
    kVersion2009 = 9
    kVersion2010 = 10
    kVersion2011 = 11
    kVersion2012 = 12
    kVersion2013 = 13
    kVersion2014 = 14
    kVersion2015 = 15
    kVersion2016 = 16
    kVersion2016R2 = 17
    kVersion2017 = 18
    kVersion2017Update3 = 19
    kVersion2017Update4 = 20
    kVersion2018 = 21
    kVersion2018Update2 = 22
    kVersion2018Update3 = 23
    kVersion2018Update4 = 24
    kVersion2019 = 25
    kVersion2020 = 26
    kVersion2022 = 27
    kVersion2023 = 28
    kVersion2024 = 29
    kVersion2025 = 30
    kVersion2026 = 31

    def __init__(self, fileName=None):
        if fileName is not None:
            MFileIO.setCurrentFile(fileName)

    @staticmethod
    def className():
        return "MFileIO"

    @staticmethod
    def currentFile():
        name = _file_one(_cmds.file(q=True, sceneName=True))
        if name:
            return MString(name)
        root = _file_one(_cmds.workspace(q=True, rootDirectory=True))
        return MString(str(root) + "untitled")

    @staticmethod
    def setCurrentFile(fileName):
        _cmds.file(rename=str(fileName))
        return None

    @staticmethod
    def fileType():
        return MString(_file_one(_cmds.file(q=True, type=True)))

    @staticmethod
    def getFileTypes(types=None, status=None):
        found = _cmds.translator(q=True, list=True) or []
        _st(status)
        if types is None:
            return MStringArray(found)
        return _file_fill(types, found)

    @staticmethod
    def newFile(force=False):
        _file_call("new", new=True, force=bool(force))
        return None

    @staticmethod
    def open(fileName, fileType=None, force=False, refMode=kLoadDefault, ignoreVersion=False):
        _FILE_STATE["opened"] = str(fileName)
        flags = {"open": True, "force": bool(force)}
        if fileType:
            flags["type"] = fileType
        if ignoreVersion:
            flags["ignoreVersion"] = True
        if int(refMode) == MFileIO.kLoadAllReferences:
            flags["loadAllReferences"] = True
        elif int(refMode) == MFileIO.kLoadNoReferences:
            flags["loadNoReferences"] = True
        elif int(refMode) != MFileIO.kLoadDefault:
            _fail("(kInvalidParameter): unknown reference mode %r" % (refMode,))
        _file_call("open", fileName, **flags)
        return None

    @staticmethod
    def save(force=False):
        _FILE_STATE["saved"] = str(MFileIO.currentFile())
        _file_call("save", save=True, force=bool(force))
        return None

    @staticmethod
    def saveAs(fileName, fileType=None, force=False):
        if not fileName:
            _fail("(kInvalidParameter): saveAs needs a file name")
        _FILE_STATE["saved"] = str(fileName)
        _file_call("save", fileName, save=True, type=fileType or "mayaAscii", force=bool(force))
        return None

    @staticmethod
    def importFile(fileName, fileType=None, preserveReferences=False, nameSpace=None, ignoreVersion=False):
        _FILE_STATE["imported"] = str(fileName)
        flags = {"import": True}
        if fileType:
            flags["type"] = fileType
        if preserveReferences:
            flags["preserveReferences"] = True
        if nameSpace:
            flags["namespace"] = nameSpace
        if ignoreVersion:
            flags["ignoreVersion"] = True
        _file_call("import", fileName, **flags)
        return None

    @staticmethod
    def _export(fileName, flag, fileType, preserveReferences, kind, referenceNode=None):
        _FILE_STATE["exported"] = str(fileName)
        _FILE_STATE["export_kind"] = int(kind)
        flags = {flag: True, "type": fileType or "mayaAscii"}
        if preserveReferences:
            flags["preserveReferences"] = True
        if referenceNode:
            flags["referenceNode"] = referenceNode
        _file_call(flag, fileName, **flags)
        return None

    @staticmethod
    def exportSelected(fileName, fileType=None, preserveReferences=False):
        return MFileIO._export(fileName, "exportSelected", fileType, preserveReferences, MFileIO.kExportTypeSelected)

    @staticmethod
    def exportAll(fileName, fileType=None, preserveReferences=False):
        return MFileIO._export(fileName, "exportAll", fileType, preserveReferences, MFileIO.kExportTypeAll)

    @staticmethod
    def exportAnimFromReference(fileName, referenceNodeName=None, fileType=None):
        return MFileIO._export(fileName, "exportAnimFromReference", fileType, False, MFileIO.kExportTypeAnimFromReference, referenceNodeName)

    @staticmethod
    def exportSelectedAnimFromReference(fileName, referenceNodeName=None, fileType=None):
        return MFileIO._export(fileName, "exportSelectedAnimFromReference", fileType, False, MFileIO.kExportTypeAnimFromReference, referenceNodeName)

    @staticmethod
    def exportAnim(fileName, fileType=None):
        return MFileIO._export(fileName, "exportAnim", fileType, False, MFileIO.kExportTypeAnim)

    @staticmethod
    def exportSelectedAnim(fileName, fileType=None):
        return MFileIO._export(fileName, "exportSelectedAnim", fileType, False, MFileIO.kExportTypeAnim)

    @staticmethod
    def exportAsReference(fileName, fileType=None):
        return MFileIO._export(fileName, "exportAsReference", fileType, False, MFileIO.kExportTypeAsReference)

    @staticmethod
    def getReferences(references=None, wantUnresolvedNames=False, status=None):
        flags = {"query": True, "reference": True}
        if wantUnresolvedNames:
            flags["unresolvedName"] = True
        found = _cmds.file(**flags) or []
        _st(status)
        if references is None:
            return MStringArray(found)
        return _file_fill(references, found)

    @staticmethod
    def getFiles(files=None, wantUnresolvedNames=False, wantReferencesOnly=False, status=None):
        flags = {"query": True, "list": True}
        if wantUnresolvedNames:
            flags["unresolvedName"] = True
        found = list(_cmds.file(**flags) or [])
        if wantReferencesOnly:
            refs = set(MFileIO.getReferences())
            found = [name for name in found if name in refs]
        _st(status)
        if files is None:
            return MStringArray(found)
        return _file_fill(files, found)

    @staticmethod
    def getReferenceNodes(fileName, nodes=None, dagPath=False, status=None):
        found = _cmds.referenceQuery(fileName, nodes=True, **({"dagPath": True} if dagPath else {})) or []
        _st(status)
        if isinstance(nodes, MSelectionList):
            for name in found:
                nodes.add(name)
            return None
        if nodes is None:
            return MStringArray(found)
        return _file_fill(nodes, found)

    @staticmethod
    def _connection_edits(target, failed):
        flags = {"editStrings": True}
        flags["failedEdits" if failed else "successfulEdits"] = True
        return _cmds.referenceQuery(target, **flags) or []

    @staticmethod
    def getReferenceConnectionsMade(fileName, connections=None, status=None):
        found = MFileIO._connection_edits(fileName, False)
        _st(status)
        if connections is None:
            return MStringArray(found)
        return _file_fill(connections, found)

    @staticmethod
    def getReferenceConnectionsBroken(target, connections=None, destPlugs=None, append=False, removeDuplicates=True, status=None):
        name = _node_name(target) if isinstance(target, MObject) else target
        found = MFileIO._connection_edits(name, True)
        if isinstance(connections, MPlugArray) and isinstance(destPlugs, MPlugArray):
            sources, dests = _broken_plugs(found)
            if not append:
                connections[:] = []
                destPlugs[:] = []
            for source, dest in zip(sources, dests):
                if removeDuplicates and any(connections[i] == source and destPlugs[i] == dest for i in range(len(connections))):
                    continue
                connections.append(source)
                destPlugs.append(dest)
            _st(status)
            return None
        if connections is None:
            return MStringArray(found)
        kept = [] if not append else list(connections)
        for line in found:
            if removeDuplicates and line in kept:
                continue
            kept.append(line)
        return _file_fill(connections, kept)

    @staticmethod
    def reference(fileName, deferReference=False, lockReference=False, nameSpace=""):
        _FILE_STATE["referenced"] = str(fileName)
        flags = {"reference": True}
        if deferReference:
            flags["deferReference"] = True
        if lockReference:
            flags["lockReference"] = True
        if nameSpace:
            flags["namespace"] = nameSpace
        _file_call("reference", fileName, **flags)
        return None

    @staticmethod
    def removeReference(fileName, namespaceMergeMethod=kRemoveNamespaceIfEmpty):
        flags = {"removeReference": True}
        method = int(namespaceMergeMethod)
        if method == MFileIO.kMergeNamespaceWithRootNamespace:
            flags["mergeNamespaceWithRoot"] = True
        elif method == MFileIO.kMergeNamespaceWithParentNamespace:
            flags["mergeNamespaceWithParent"] = True
        elif method == MFileIO.kForceDeleteNamespaceContent:
            _fail("(kNotImplemented): force-deleting a namespace's content is not supported")
        elif method != MFileIO.kRemoveNamespaceIfEmpty:
            _fail("(kInvalidParameter): unknown namespace merge method %r" % (namespaceMergeMethod,))
        _file_call("removeReference", fileName, **flags)
        return None

    @staticmethod
    def isReadingFile():
        return _FILE_STATE["stage"] in ("open", "import", "reference", "loadReference")

    @staticmethod
    def isWritingFile():
        stage = _FILE_STATE["stage"]
        return bool(stage) and (stage.startswith("export") or stage in ("save", "saveReference"))

    @staticmethod
    def isOpeningFile():
        return _FILE_STATE["stage"] == "open"

    @staticmethod
    def isNewingFile():
        return _FILE_STATE["stage"] == "new"

    @staticmethod
    def isSavingReference():
        return _FILE_STATE["stage"] == "saveReference"

    @staticmethod
    def isImportingFile():
        return _FILE_STATE["stage"] == "import"

    @staticmethod
    def isReferencingFile():
        return _FILE_STATE["stage"] in ("reference", "loadReference")

    @staticmethod
    def mustRenameToSave(status=None):
        value = bool(_cmds.file(q=True, renameToSave=True))
        _st(status)
        return value

    @staticmethod
    def setMustRenameToSave(state):
        _cmds.file(renameToSave=bool(state))
        return None

    @staticmethod
    def mustRenameToSaveMsg(status=None):
        _st(status)
        return MString(_FILE_STATE["rename"])

    @staticmethod
    def setMustRenameToSaveMsg(message):
        _FILE_STATE["rename"] = str(message)
        return None

    @staticmethod
    def beforeOpenFilename(status=None):
        _st(status)
        return MString(_FILE_STATE["opened"])

    @staticmethod
    def beforeImportFilename(status=None):
        _st(status)
        return MString(_FILE_STATE["imported"])

    @staticmethod
    def beforeSaveFilename(status=None):
        _st(status)
        return MString(_FILE_STATE["saved"])

    @staticmethod
    def beforeExportFilename(status=None):
        _st(status)
        return MString(_FILE_STATE["exported"])

    @staticmethod
    def beforeReferenceFilename(status=None):
        _st(status)
        return MString(_FILE_STATE["referenced"])

    @staticmethod
    def beforeOpenUserFileTranslator(status=None):
        _st(status)
        return None

    beforeImportUserFileTranslator = beforeOpenUserFileTranslator
    beforeSaveUserFileTranslator = beforeOpenUserFileTranslator
    beforeExportUserFileTranslator = beforeOpenUserFileTranslator
    beforeReferenceUserFileTranslator = beforeOpenUserFileTranslator

    @staticmethod
    def exportType(status=None):
        _st(status)
        return _FILE_STATE["export_kind"]

    @staticmethod
    def getLastTempFile(status=None):
        _st(status)
        return MString(_file_one(_cmds.file(q=True, lastTempFile=True)))

    @staticmethod
    def getErrorStatus(status=None):
        _st(status)
        return bool(_FILE_STATE["error"] or _cmds.file(q=True, errorStatus=True))

    @staticmethod
    def resetError():
        _FILE_STATE["error"] = False
        _cmds.file(resetError=True)
        return None

    @staticmethod
    def setError():
        _FILE_STATE["error"] = True
        return None

    @staticmethod
    def loadReference(fileName, returnStatus=None):
        _FILE_STATE["referenced"] = str(fileName)
        try:
            _file_call("loadReference", fileName, loadReference=True)
        except RuntimeError:
            _st(returnStatus, MStatus.kFailure)
            return MString("")
        _st(returnStatus)
        return MString(str(fileName))

    @staticmethod
    def loadReferenceByNode(referenceNodeName, returnStatus=None):
        name = _node_name(referenceNodeName)
        _file_call("loadReference", loadReference=True, referenceNode=name)
        _st(returnStatus)
        return MString(name)

    @staticmethod
    def unloadReference(fileName, returnStatus=None):
        try:
            _file_call("unloadReference", fileName, unloadReference=True)
        except RuntimeError:
            _st(returnStatus, MStatus.kFailure)
            return MString("")
        _st(returnStatus)
        return MString(str(fileName))

    @staticmethod
    def unloadReferenceByNode(referenceNodeName, returnStatus=None):
        name = _node_name(referenceNodeName)
        _file_call("unloadReference", unloadReference=True, referenceNode=name)
        _st(returnStatus)
        return MString(name)

    @staticmethod
    def getReferenceFileByNode(referenceNode, returnStatus=None):
        value = _cmds.referenceQuery(_node_name(referenceNode), filename=True)
        _st(returnStatus)
        return MString(value)

    @staticmethod
    def cleanReference(referenceNodeName, editCommand=None, returnStatus=None):
        flags = {"cleanReference": True, "referenceNode": referenceNodeName}
        if editCommand:
            flags["editCommand"] = editCommand
        _file_call("cleanReference", **flags)
        _st(returnStatus)
        return None

    @staticmethod
    def saveReference(referenceNodeName, returnStatus=None):
        _file_call("saveReference", saveReference=True, referenceNode=referenceNodeName)
        _st(returnStatus)
        return None

    @staticmethod
    def fileCurrentlyLoading():
        if not MFileIO.isReadingFile():
            return MString("")
        return MString(_FILE_STATE["opened"])

    @staticmethod
    def isImportingFileNow():
        return MFileIO.isImportingFile()

    @staticmethod
    def currentlyReadingFileVersion():
        return 2026 if MFileIO.fileCurrentlyLoading() else 0

    @staticmethod
    def latestMayaFileVersion():
        return 2026

    @staticmethod
    def metadata(status=None):
        _st(status)
        return _FILE_STATE["metadata"]

    @staticmethod
    def setMetadata(associations):
        _FILE_STATE["metadata"] = associations
        return None

    @staticmethod
    def deleteMetadata():
        _FILE_STATE["metadata"] = None
        return None


setattr(MFileIO, "import", staticmethod(MFileIO.importFile))


# ---------------------------------------------------------------------------------------------------------------------
# MStringArray


class MStringArray(_Array):
    """An array of strings, walked by position."""

    __module__ = "aztek.OpenAztek"

    @property
    def __class__(self):
        return _TWO_CLASSES.get(type(self).__name__, type(self))
    _item = staticmethod(lambda x: MString(x))
    _blank = staticmethod(MString)

    def indexOf(self, value):
        try:
            return self.index(value)
        except ValueError:
            return -1

    def isSizeIncrement(self):
        return False

    def setSizeIncrement(self, value):
        return None

    def sizeIncrement(self):
        return 0

    def __str__(self):
        return "[%s]" % ", ".join(str(value) for value in self)

    def __repr__(self):
        return self.__str__()

    @staticmethod
    def className():
        return "MStringArray"


# ---------------------------------------------------------------------------------------------------------------------
# Registration: the names scripts import are these classes, and a value a 2.0 call returns becomes this class.

_MY_TYPES = {
    cls.__name__: cls
    for cls in (
        MStatus, MCommonSystemUtils, MStringResourceId, MStringResource, MTypeId, MString, MObject, MObjectHandle,
        MObjectArray, MDagPath, MDagPathArray, MPlug, MPlugArray, MSelectionList, MDGContext, MDGContextGuard,
        MDGModifier, MDagModifier, MURI, MNamespace, MNodeClass, MGlobal, MFileIO, MStringArray,
    )
}

for _base in list(_V1.keys()):
    _TWO_CLASSES.setdefault(_base.__name__, _base)

for _name, _mine in _MY_TYPES.items():
    _base = _TWO_CLASSES.get(_name)
    if _base is not None:
        _V1[_base] = _mine

del _base, _name, _mine
