# Python API 1.0: Phase 3, Agent C4, the OpenMayaUI classes.
#
# Written from the C++ reference manifest (docs/openmaya_work/reference/OpenMayaUI.md), not from a 2.0 class. The
# module owns the state each class keeps. No class here inherits from or imports aztek.api.OpenAztek.

import math as _math
import sys as _sys

import _aztek
import maya.OpenMaya as _om


def _cmds():
    import maya.cmds as cmds
    return cmds


def _status(code=0):
    return _om.MStatus(code)


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


_NEXT_ID = [1]


def _new_id():
    value = _NEXT_ID[0]
    _NEXT_ID[0] += 1
    return value


def _new_object():
    obj = _om.MObject()
    obj._kind = "node"
    obj._id = _new_id()
    return obj


def _text(value):
    return _om.MString(str(value))


def _fill(out, value):
    """A 1.0 out argument: a list, a string/object with _set, or an item container."""
    if out is None:
        return
    values = value if isinstance(value, (list, tuple)) else (value,)
    if isinstance(out, list):
        if out:
            out[:] = list(values)
        else:
            out.extend(values)
        return
    if hasattr(out, "_set"):
        try:
            out._set(value)
            return
        except Exception:
            pass
    for i, v in enumerate(values):
        try:
            out[i] = v
        except Exception:
            break


def _key(name):
    for prefix in ("get", "is", "has", "can", "should", "supports", "using", "set", "connectTo",
                   "register", "deregister", "add", "remove", "begin", "end", "start", "stop"):
        if name.startswith(prefix) and len(name) > len(prefix) and name[len(prefix)].isupper():
            name = name[len(prefix):]
            break
    name = name[:1].lower() + name[1:]
    for suffix in ("Enabled", "Enable", "On", "Flag"):
        if name.endswith(suffix) and len(name) > len(suffix):
            name = name[:-len(suffix)]
    return name


_COLOR_WORDS = ("color", "colour")
_POINT_WORDS = ("point", "position", "pivot")
_VECTOR_WORDS = ("vector", "direction", "normal")
_STRING_WORDS = ("string", "name", "label", "title", "text", "status", "message", "prefix", "classname")
_NUMBER_WORDS = ("count", "size", "index", "width", "height", "scale", "value", "length", "state", "progress",
                 "number", "num", "id", "priority", "axis", "row", "column", "amount", "degree", "angle")


def _default(name):
    lower = name.lower()
    if any(w in lower for w in _COLOR_WORDS):
        return _om.MColor()
    if "matrix" in lower:
        return _om.MMatrix()
    if any(w in lower for w in _POINT_WORDS):
        return _om.MPoint()
    if any(w in lower for w in _VECTOR_WORDS):
        return _om.MVector()
    if any(w in lower for w in _STRING_WORDS):
        return _om.MString("")
    if "path" in lower:
        return _om.MDagPath()
    if "plug" in lower:
        return _om.MPlug()
    if "object" in lower or "mobject" in lower:
        return _om.MObject()
    if "array" in lower or "list" in lower or "nodes" in lower:
        return []
    if any(w in lower for w in _NUMBER_WORDS):
        return 0
    return None


def _getter(self, name, args):
    key = _key(name)
    default = _default(name)
    if name.startswith(("is", "has", "can", "should", "supports", "using")):
        default = False
    value = self._v.get(key, default)
    if args:
        _fill(args[0] if len(args) == 1 else args, value)
        return _status()
    return value


def _setter(self, name, args):
    key = _key(name)
    value = args[0] if len(args) == 1 else (args if args else True)
    self._v[key] = value
    self._calls.append((name, args))
    return _status()


_ACTION_PREFIXES = ("do", "tool", "draw", "pre", "post", "make", "new", "finish", "help", "create", "delete",
                    "add", "remove", "connect", "render", "select", "snap", "begin", "end", "abort", "complete",
                    "process", "feedback", "update", "refresh", "apply", "evaluate", "traverse", "filter", "set",
                    "push", "pop", "register", "deregister", "load", "init", "reset", "schedule", "toggle", "show",
                    "hide", "enable", "disable", "insert", "append", "copy", "finalize", "cancel", "open", "close",
                    "bind", "unbind", "save", "restore", "notify", "send", "acquire", "release", "start", "stop",
                    "clear", "void")


def _is_getter(name):
    if name in ("className", "type"):
        return False
    return not name.startswith(_ACTION_PREFIXES) and not _is_setter(name)


def _is_setter(name):
    return name.startswith(("set", "connect", "add", "remove", "register", "deregister", "push", "pop", "begin",
                            "end", "start", "stop", "clear", "load", "init", "reset", "schedule", "update",
                            "refresh", "draw", "apply", "evaluate", "toggle", "show", "hide", "enable", "disable",
                            "insert", "append", "copy", "finalize", "cancel", "abort", "complete", "delete",
                            "destroy", "open", "close", "bind", "unbind"))


def _dispatch(self, name, args, kwargs):
    if name == "__copy__":
        other = args[0] if args else None
        if other is not None and hasattr(other, "_v"):
            self._v = dict(other._v)
        return self
    if name == "__eq__":
        return isinstance(args[0], type(self)) and self._v == args[0]._v
    if name == "__ne__":
        return not _dispatch(self, "__eq__", args, kwargs)
    if name == "__getitem__":
        return self._items[args[0]] if hasattr(self, "_items") else self._v.get(args[0])
    if name == "type":
        return _TYPE_OF.get(type(self).__name__, _om.MFn.kInvalid)
    if name in ("create", "createObj"):
        obj = _new_object()
        self._obj = obj
        self._calls.append((name, args))
        return obj
    if name in ("createVertexBuffer", "createPrimitive", "registerDrawUICallback", "addCallback",
                "addUiDeletedCallback", "addCameraChangedCallback", "add3dViewDestroyMsgCallback",
                "add3dViewPreRenderMsgCallback", "add3dViewPostRenderMsgCallback",
                "add3dViewPreMultipleDrawPassMsgCallback", "add3dViewPostMultipleDrawPassMsgCallback",
                "add3dViewRendererChangedCallback", "add3dViewRenderOverrideChangedCallback", "reserve"):
        value = _new_id()
        self._calls.append((name, args))
        return value
    if name in ("removeCallback", "deregisterUIType", "deregisterCommand", "deregisterContextCommand"):
        self._calls.append((name, args))
        return True
    if name == "registerUIType":
        self._calls.append((name, args))
        return True
    if _is_getter(name):
        return _getter(self, name, args)
    if _is_setter(name):
        return _setter(self, name, args)
    self._calls.append((name, args))
    return _status()


_TYPE_OF = {}


def _static(clsname, name, args, kwargs):
    state = _STATIC.setdefault(clsname, {})
    if name == "className":
        return clsname
    if name == "type":
        return _TYPE_OF.get(clsname, _om.MFn.kInvalid)
    if name in ("create", "createObj"):
        state["object"] = _new_object()
        return state["object"]
    if _is_getter(name):
        default = _default(name)
        if name.startswith(("is", "has", "can", "should", "supports", "using")):
            default = False
        value = state.get(_key(name), default)
        if args:
            _fill(args[0], value)
            return _status()
        return value
    if _is_setter(name):
        state[_key(name)] = args[0] if len(args) == 1 else (args if args else True)
        return _status()
    return _status()


_STATIC = {}


class _UIBase:
    """State shared by the interface classes: what a call stored, and what it was asked to do."""

    def __init__(self, *args, **kwargs):
        self._v = {}
        self._calls = []
        self._obj = None
        self._items = []
        if args:
            self._v["init"] = args

    @classmethod
    def className(cls):
        return cls.__name__

    def __repr__(self):
        return "<aztek.OpenAztekUI.%s>" % type(self).__name__


class M3dView(_UIBase):
    """M3dView: the OpenMayaUI class from the reference manifest."""
    kBoundingBox = 0
    kFlatShaded = 1
    kGouraudShaded = 2
    kWireFrame = 3
    kPoints = 4
    kActive = 0
    kLive = 1
    kDormant = 2
    kInvisible = 3
    kHilite = 4
    kTemplate = 5
    kActiveTemplate = 6
    kActiveComponent = 7
    kLead = 8
    kIntermediateObject = 9
    kActiveAffected = 10
    kNoStatus = 11
    kActiveColors = 0
    kDormantColors = 1
    kTemplateColor = 2
    kBackgroundColor = 3
    kLeft = 0
    kCenter = 1
    kRight = 2
    kDisplayEverything = -1
    kDisplayNurbsCurves = 1
    kDisplayNurbsSurfaces = 2
    kDisplayMeshes = 4
    kDisplayPlanes = 8
    kDisplayLights = 16
    kDisplayCameras = 32
    kDisplayJoints = 64
    kDisplayIkHandles = 128
    kDisplayDeformers = 256
    kDisplayDynamics = 512
    kDisplayParticleInstancers = 1024
    kDisplayLocators = 2048
    kDisplayDimensions = 4096
    kDisplaySelectHandles = 8192
    kDisplayPivots = 16384
    kDisplayTextures = 32768
    kDisplayGrid = 65536
    kDisplayCVs = 131072
    kDisplayHulls = 262144
    kDisplayStrokes = 524288
    kDisplaySubdivSurfaces = 1048576
    kDisplayFluids = 2097152
    kDisplayFollicles = 4194304
    kDisplayHairSystems = 8388608
    kDisplayImagePlane = 16777216
    kDisplayNCloths = 33554432
    kDisplayNRigids = 67108864
    kDisplayDynamicConstraints = 134217728
    kDisplayManipulators = 268435456
    kDisplayNParticles = 536870912
    kExcludeMotionTrails = 1073741824
    kExcludePluginShapes = 2147483648
    kLightAll = 0
    kLightSelected = 1
    kLightActive = 2
    kLightDefault = 3
    kUnused1 = 4
    kLightNone = 5
    kDefaultQualityRenderer = 0
    kHighQualityRenderer = 1
    kViewport2Renderer = 2
    kExternalRenderer = 3
    kDepth_8 = 0
    kDepth_Float = 1
    kStippleNone = 0
    kStippleDashed = 1

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def makeSharedContextCurrent(self, *args, **kwargs):
        return _dispatch(self, 'makeSharedContextCurrent', args, kwargs)

    def display(self, *args, **kwargs):
        return _dispatch(self, 'display', args, kwargs)

    def getScreenPosition(self, *args, **kwargs):
        return _dispatch(self, 'getScreenPosition', args, kwargs)

    def widget(self, *args, **kwargs):
        return _dispatch(self, 'widget', args, kwargs)

    def window(self, *args, **kwargs):
        return _dispatch(self, 'window', args, kwargs)

    def portWidth(self, *args, **kwargs):
        return _dispatch(self, 'portWidth', args, kwargs)

    def portHeight(self, *args, **kwargs):
        return _dispatch(self, 'portHeight', args, kwargs)

    def isVisible(self, *args, **kwargs):
        return _dispatch(self, 'isVisible', args, kwargs)

    def playblastPortWidth(self, *args, **kwargs):
        return _dispatch(self, 'playblastPortWidth', args, kwargs)

    def playblastPortHeight(self, *args, **kwargs):
        return _dispatch(self, 'playblastPortHeight', args, kwargs)

    def pushViewport(self, *args, **kwargs):
        return _dispatch(self, 'pushViewport', args, kwargs)

    def popViewport(self, *args, **kwargs):
        return _dispatch(self, 'popViewport', args, kwargs)

    def viewport(self, *args, **kwargs):
        return _dispatch(self, 'viewport', args, kwargs)

    def beginGL(self, *args, **kwargs):
        return _dispatch(self, 'beginGL', args, kwargs)

    def endGL(self, *args, **kwargs):
        return _dispatch(self, 'endGL', args, kwargs)

    def beginSelect(self, *args, **kwargs):
        return _dispatch(self, 'beginSelect', args, kwargs)

    def endSelect(self, *args, **kwargs):
        return _dispatch(self, 'endSelect', args, kwargs)

    def selectMode(self, *args, **kwargs):
        return _dispatch(self, 'selectMode', args, kwargs)

    def textureMode(self, *args, **kwargs):
        return _dispatch(self, 'textureMode', args, kwargs)

    def loadName(self, *args, **kwargs):
        return _dispatch(self, 'loadName', args, kwargs)

    def pushName(self, *args, **kwargs):
        return _dispatch(self, 'pushName', args, kwargs)

    def popName(self, *args, **kwargs):
        return _dispatch(self, 'popName', args, kwargs)

    def initNames(self, *args, **kwargs):
        return _dispatch(self, 'initNames', args, kwargs)

    def beginXorDrawing(self, *args, **kwargs):
        return _dispatch(self, 'beginXorDrawing', args, kwargs)

    def endXorDrawing(self, *args, **kwargs):
        return _dispatch(self, 'endXorDrawing', args, kwargs)

    def setDrawColor(self, *args, **kwargs):
        return _dispatch(self, 'setDrawColor', args, kwargs)

    def setDrawColorAndAlpha(self, *args, **kwargs):
        return _dispatch(self, 'setDrawColorAndAlpha', args, kwargs)

    def numDormantColors(self, *args, **kwargs):
        return _dispatch(self, 'numDormantColors', args, kwargs)

    def numActiveColors(self, *args, **kwargs):
        return _dispatch(self, 'numActiveColors', args, kwargs)

    def numUserDefinedColors(self, *args, **kwargs):
        return _dispatch(self, 'numUserDefinedColors', args, kwargs)

    def setUserDefinedColor(self, *args, **kwargs):
        return _dispatch(self, 'setUserDefinedColor', args, kwargs)

    def userDefinedColorIndex(self, *args, **kwargs):
        return _dispatch(self, 'userDefinedColorIndex', args, kwargs)

    def colorAtIndex(self, *args, **kwargs):
        return _dispatch(self, 'colorAtIndex', args, kwargs)

    def getColorIndexAndTable(self, *args, **kwargs):
        return _dispatch(self, 'getColorIndexAndTable', args, kwargs)

    def colorMask(self, *args, **kwargs):
        return _dispatch(self, 'colorMask', args, kwargs)

    def setColorMask(self, *args, **kwargs):
        return _dispatch(self, 'setColorMask', args, kwargs)

    def drawText(self, *args, **kwargs):
        return _dispatch(self, 'drawText', args, kwargs)

    def getCamera(self, *args, **kwargs):
        return _dispatch(self, 'getCamera', args, kwargs)

    def setCamera(self, *args, **kwargs):
        return _dispatch(self, 'setCamera', args, kwargs)

    def scheduleRefresh(self, *args, **kwargs):
        return _dispatch(self, 'scheduleRefresh', args, kwargs)

    def refresh(self, *args, **kwargs):
        return _dispatch(self, 'refresh', args, kwargs)

    def getLightCount(self, *args, **kwargs):
        return _dispatch(self, 'getLightCount', args, kwargs)

    def getLightingMode(self, *args, **kwargs):
        return _dispatch(self, 'getLightingMode', args, kwargs)

    def getLightPath(self, *args, **kwargs):
        return _dispatch(self, 'getLightPath', args, kwargs)

    def isLightVisible(self, *args, **kwargs):
        return _dispatch(self, 'isLightVisible', args, kwargs)

    def getLightIndex(self, *args, **kwargs):
        return _dispatch(self, 'getLightIndex', args, kwargs)

    def viewToWorld(self, *args, **kwargs):
        return _dispatch(self, 'viewToWorld', args, kwargs)

    def viewToObjectSpace(self, *args, **kwargs):
        return _dispatch(self, 'viewToObjectSpace', args, kwargs)

    def worldToView(self, *args, **kwargs):
        return _dispatch(self, 'worldToView', args, kwargs)

    def projectionMatrix(self, *args, **kwargs):
        return _dispatch(self, 'projectionMatrix', args, kwargs)

    def modelViewMatrix(self, *args, **kwargs):
        return _dispatch(self, 'modelViewMatrix', args, kwargs)

    def viewSelectedPrefix(self, *args, **kwargs):
        return _dispatch(self, 'viewSelectedPrefix', args, kwargs)

    def setViewSelectedPrefix(self, *args, **kwargs):
        return _dispatch(self, 'setViewSelectedPrefix', args, kwargs)

    def showViewSelectedChildren(self, *args, **kwargs):
        return _dispatch(self, 'showViewSelectedChildren', args, kwargs)

    def setShowViewSelectedChildren(self, *args, **kwargs):
        return _dispatch(self, 'setShowViewSelectedChildren', args, kwargs)

    def displayStyle(self, *args, **kwargs):
        return _dispatch(self, 'displayStyle', args, kwargs)

    def isShadeActiveOnly(self, *args, **kwargs):
        return _dispatch(self, 'isShadeActiveOnly', args, kwargs)

    def setDisplayStyle(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayStyle', args, kwargs)

    def setObjectDisplay(self, *args, **kwargs):
        return _dispatch(self, 'setObjectDisplay', args, kwargs)

    def objectDisplay(self, *args, **kwargs):
        return _dispatch(self, 'objectDisplay', args, kwargs)

    def setPluginObjectDisplay(self, *args, **kwargs):
        return _dispatch(self, 'setPluginObjectDisplay', args, kwargs)

    def pluginObjectDisplay(self, *args, **kwargs):
        return _dispatch(self, 'pluginObjectDisplay', args, kwargs)

    def getRendererName(self, *args, **kwargs):
        return _dispatch(self, 'getRendererName', args, kwargs)

    def rendererString(self, *args, **kwargs):
        return _dispatch(self, 'rendererString', args, kwargs)

    def wireframeOnlyInShadedMode(self, *args, **kwargs):
        return _dispatch(self, 'wireframeOnlyInShadedMode', args, kwargs)

    def wireframeOnShaded(self, *args, **kwargs):
        return _dispatch(self, 'wireframeOnShaded', args, kwargs)

    def xray(self, *args, **kwargs):
        return _dispatch(self, 'xray', args, kwargs)

    def xrayJoints(self, *args, **kwargs):
        return _dispatch(self, 'xrayJoints', args, kwargs)

    def twoSidedLighting(self, *args, **kwargs):
        return _dispatch(self, 'twoSidedLighting', args, kwargs)

    def readColorBuffer(self, *args, **kwargs):
        return _dispatch(self, 'readColorBuffer', args, kwargs)

    def writeColorBuffer(self, *args, **kwargs):
        return _dispatch(self, 'writeColorBuffer', args, kwargs)

    def readDepthMap(self, *args, **kwargs):
        return _dispatch(self, 'readDepthMap', args, kwargs)

    def readBufferTo2dTexture(self, *args, **kwargs):
        return _dispatch(self, 'readBufferTo2dTexture', args, kwargs)

    def usingMipmappedTextures(self, *args, **kwargs):
        return _dispatch(self, 'usingMipmappedTextures', args, kwargs)

    def usingDefaultMaterial(self, *args, **kwargs):
        return _dispatch(self, 'usingDefaultMaterial', args, kwargs)

    def setDisallowPolygonOffset(self, *args, **kwargs):
        return _dispatch(self, 'setDisallowPolygonOffset', args, kwargs)

    def disallowPolygonOffset(self, *args, **kwargs):
        return _dispatch(self, 'disallowPolygonOffset', args, kwargs)

    def updateViewingParameters(self, *args, **kwargs):
        return _dispatch(self, 'updateViewingParameters', args, kwargs)

    def multipleDrawEnabled(self, *args, **kwargs):
        return _dispatch(self, 'multipleDrawEnabled', args, kwargs)

    def setMultipleDrawEnable(self, *args, **kwargs):
        return _dispatch(self, 'setMultipleDrawEnable', args, kwargs)

    def multipleDrawPassCount(self, *args, **kwargs):
        return _dispatch(self, 'multipleDrawPassCount', args, kwargs)

    def setMultipleDrawPassCount(self, *args, **kwargs):
        return _dispatch(self, 'setMultipleDrawPassCount', args, kwargs)

    def beginProjMatrixOverride(self, *args, **kwargs):
        return _dispatch(self, 'beginProjMatrixOverride', args, kwargs)

    def endProjMatrixOverride(self, *args, **kwargs):
        return _dispatch(self, 'endProjMatrixOverride', args, kwargs)

    def setRenderOverrideName(self, *args, **kwargs):
        return _dispatch(self, 'setRenderOverrideName', args, kwargs)

    def renderOverrideName(self, *args, **kwargs):
        return _dispatch(self, 'renderOverrideName', args, kwargs)

    def setObjectListFilterName(self, *args, **kwargs):
        return _dispatch(self, 'setObjectListFilterName', args, kwargs)

    def objectListFilterName(self, *args, **kwargs):
        return _dispatch(self, 'objectListFilterName', args, kwargs)

    def setShowObjectFilterNameInHUD(self, *args, **kwargs):
        return _dispatch(self, 'setShowObjectFilterNameInHUD', args, kwargs)

    def showObjectFilterNameInHUD(self, *args, **kwargs):
        return _dispatch(self, 'showObjectFilterNameInHUD', args, kwargs)

    def viewIsFiltered(self, *args, **kwargs):
        return _dispatch(self, 'viewIsFiltered', args, kwargs)

    def filteredObjectList(self, *args, **kwargs):
        return _dispatch(self, 'filteredObjectList', args, kwargs)

    def getRendererString(self, *args, **kwargs):
        return _dispatch(self, 'getRendererString', args, kwargs)

    @staticmethod
    def active3dView(*args, **kwargs):
        return _static('M3dView', 'active3dView', args, kwargs)

    @staticmethod
    def numberOf3dViews(*args, **kwargs):
        return _static('M3dView', 'numberOf3dViews', args, kwargs)

    @staticmethod
    def get3dView(*args, **kwargs):
        return _static('M3dView', 'get3dView', args, kwargs)

    @staticmethod
    def displayStatus(*args, **kwargs):
        return _static('M3dView', 'displayStatus', args, kwargs)

    @staticmethod
    def applicationShell(*args, **kwargs):
        return _static('M3dView', 'applicationShell', args, kwargs)

    @staticmethod
    def isBackgroundGradient(*args, **kwargs):
        return _static('M3dView', 'isBackgroundGradient', args, kwargs)

    @staticmethod
    def templateColor(*args, **kwargs):
        return _static('M3dView', 'templateColor', args, kwargs)

    @staticmethod
    def backgroundColor(*args, **kwargs):
        return _static('M3dView', 'backgroundColor', args, kwargs)

    @staticmethod
    def backgroundColorTop(*args, **kwargs):
        return _static('M3dView', 'backgroundColorTop', args, kwargs)

    @staticmethod
    def backgroundColorBottom(*args, **kwargs):
        return _static('M3dView', 'backgroundColorBottom', args, kwargs)

    @staticmethod
    def liveColor(*args, **kwargs):
        return _static('M3dView', 'liveColor', args, kwargs)

    @staticmethod
    def referenceLayerColor(*args, **kwargs):
        return _static('M3dView', 'referenceLayerColor', args, kwargs)

    @staticmethod
    def activeTemplateColor(*args, **kwargs):
        return _static('M3dView', 'activeTemplateColor', args, kwargs)

    @staticmethod
    def leadColor(*args, **kwargs):
        return _static('M3dView', 'leadColor', args, kwargs)

    @staticmethod
    def hiliteColor(*args, **kwargs):
        return _static('M3dView', 'hiliteColor', args, kwargs)

    @staticmethod
    def activeAffectedColor(*args, **kwargs):
        return _static('M3dView', 'activeAffectedColor', args, kwargs)

    @staticmethod
    def scheduleRefreshAllViews(*args, **kwargs):
        return _static('M3dView', 'scheduleRefreshAllViews', args, kwargs)

    @staticmethod
    def getM3dViewFromModelPanel(*args, **kwargs):
        return _static('M3dView', 'getM3dViewFromModelPanel', args, kwargs)

    @staticmethod
    def getM3dViewFromModelEditor(*args, **kwargs):
        return _static('M3dView', 'getM3dViewFromModelEditor', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MCharBuffer(_UIBase):
    """MCharBuffer: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def ptr(self, *args, **kwargs):
        return _dispatch(self, 'ptr', args, kwargs)

    def size(self, *args, **kwargs):
        return _dispatch(self, 'size', args, kwargs)


class MCursor(_UIBase):
    """MCursor: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def __copy__(self, *args, **kwargs):
        return _dispatch(self, '__copy__', args, kwargs)

    def __eq__(self, *args, **kwargs):
        return _dispatch(self, '__eq__', args, kwargs)

    def __ne__(self, *args, **kwargs):
        return _dispatch(self, '__ne__', args, kwargs)


class MDeviceChannel(_UIBase):
    """MDeviceChannel: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def name(self, *args, **kwargs):
        return _dispatch(self, 'name', args, kwargs)

    def longName(self, *args, **kwargs):
        return _dispatch(self, 'longName', args, kwargs)

    def axisIndex(self, *args, **kwargs):
        return _dispatch(self, 'axisIndex', args, kwargs)

    def hasChildren(self, *args, **kwargs):
        return _dispatch(self, 'hasChildren', args, kwargs)

    def parent(self, *args, **kwargs):
        return _dispatch(self, 'parent', args, kwargs)

    def childByIndex(self, *args, **kwargs):
        return _dispatch(self, 'childByIndex', args, kwargs)

    def numChildren(self, *args, **kwargs):
        return _dispatch(self, 'numChildren', args, kwargs)


class MDeviceState(_UIBase):
    """MDeviceState: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def devicePosition(self, *args, **kwargs):
        return _dispatch(self, 'devicePosition', args, kwargs)

    def setDevicePosition(self, *args, **kwargs):
        return _dispatch(self, 'setDevicePosition', args, kwargs)

    def buttonState(self, *args, **kwargs):
        return _dispatch(self, 'buttonState', args, kwargs)

    def setButtonState(self, *args, **kwargs):
        return _dispatch(self, 'setButtonState', args, kwargs)

    def maxAxis(self, *args, **kwargs):
        return _dispatch(self, 'maxAxis', args, kwargs)

    def isNull(self, *args, **kwargs):
        return _dispatch(self, 'isNull', args, kwargs)


class MDrawData(_UIBase):
    """MDrawData: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def geometry(self, *args, **kwargs):
        return _dispatch(self, 'geometry', args, kwargs)

    def __copy__(self, *args, **kwargs):
        return _dispatch(self, '__copy__', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MDrawInfo(_UIBase):
    """MDrawInfo: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def getPrototype(self, *args, **kwargs):
        return _dispatch(self, 'getPrototype', args, kwargs)

    def view(self, *args, **kwargs):
        return _dispatch(self, 'view', args, kwargs)

    def multiPath(self, *args, **kwargs):
        return _dispatch(self, 'multiPath', args, kwargs)

    def setMultiPath(self, *args, **kwargs):
        return _dispatch(self, 'setMultiPath', args, kwargs)

    def projectionMatrix(self, *args, **kwargs):
        return _dispatch(self, 'projectionMatrix', args, kwargs)

    def inclusiveMatrix(self, *args, **kwargs):
        return _dispatch(self, 'inclusiveMatrix', args, kwargs)

    def displayStyle(self, *args, **kwargs):
        return _dispatch(self, 'displayStyle', args, kwargs)

    def displayStatus(self, *args, **kwargs):
        return _dispatch(self, 'displayStatus', args, kwargs)

    def objectDisplayStatus(self, *args, **kwargs):
        return _dispatch(self, 'objectDisplayStatus', args, kwargs)

    def pluginObjectDisplayStatus(self, *args, **kwargs):
        return _dispatch(self, 'pluginObjectDisplayStatus', args, kwargs)

    def inSelect(self, *args, **kwargs):
        return _dispatch(self, 'inSelect', args, kwargs)

    def inUserInteraction(self, *args, **kwargs):
        return _dispatch(self, 'inUserInteraction', args, kwargs)

    def userChangingViewContext(self, *args, **kwargs):
        return _dispatch(self, 'userChangingViewContext', args, kwargs)

    def completelyInside(self, *args, **kwargs):
        return _dispatch(self, 'completelyInside', args, kwargs)

    def canDrawComponent(self, *args, **kwargs):
        return _dispatch(self, 'canDrawComponent', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MDrawRequest(_UIBase):
    """MDrawRequest: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def view(self, *args, **kwargs):
        return _dispatch(self, 'view', args, kwargs)

    def setView(self, *args, **kwargs):
        return _dispatch(self, 'setView', args, kwargs)

    def multiPath(self, *args, **kwargs):
        return _dispatch(self, 'multiPath', args, kwargs)

    def setMultiPath(self, *args, **kwargs):
        return _dispatch(self, 'setMultiPath', args, kwargs)

    def component(self, *args, **kwargs):
        return _dispatch(self, 'component', args, kwargs)

    def setComponent(self, *args, **kwargs):
        return _dispatch(self, 'setComponent', args, kwargs)

    def drawData(self, *args, **kwargs):
        return _dispatch(self, 'drawData', args, kwargs)

    def setDrawData(self, *args, **kwargs):
        return _dispatch(self, 'setDrawData', args, kwargs)

    def displayStatus(self, *args, **kwargs):
        return _dispatch(self, 'displayStatus', args, kwargs)

    def setDisplayStatus(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayStatus', args, kwargs)

    def displayCulling(self, *args, **kwargs):
        return _dispatch(self, 'displayCulling', args, kwargs)

    def setDisplayCulling(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayCulling', args, kwargs)

    def displayCullOpposite(self, *args, **kwargs):
        return _dispatch(self, 'displayCullOpposite', args, kwargs)

    def setDisplayCullOpposite(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayCullOpposite', args, kwargs)

    def displayStyle(self, *args, **kwargs):
        return _dispatch(self, 'displayStyle', args, kwargs)

    def setDisplayStyle(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayStyle', args, kwargs)

    def color(self, *args, **kwargs):
        return _dispatch(self, 'color', args, kwargs)

    def setColor(self, *args, **kwargs):
        return _dispatch(self, 'setColor', args, kwargs)

    def material(self, *args, **kwargs):
        return _dispatch(self, 'material', args, kwargs)

    def setMaterial(self, *args, **kwargs):
        return _dispatch(self, 'setMaterial', args, kwargs)

    def isTransparent(self, *args, **kwargs):
        return _dispatch(self, 'isTransparent', args, kwargs)

    def setIsTransparent(self, *args, **kwargs):
        return _dispatch(self, 'setIsTransparent', args, kwargs)

    def drawLast(self, *args, **kwargs):
        return _dispatch(self, 'drawLast', args, kwargs)

    def setDrawLast(self, *args, **kwargs):
        return _dispatch(self, 'setDrawLast', args, kwargs)

    def token(self, *args, **kwargs):
        return _dispatch(self, 'token', args, kwargs)

    def setToken(self, *args, **kwargs):
        return _dispatch(self, 'setToken', args, kwargs)

    def matrix(self, *args, **kwargs):
        return _dispatch(self, 'matrix', args, kwargs)

    def setMatrix(self, *args, **kwargs):
        return _dispatch(self, 'setMatrix', args, kwargs)

    def __copy__(self, *args, **kwargs):
        return _dispatch(self, '__copy__', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MDrawRequestQueue(_UIBase):
    """MDrawRequestQueue: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def isEmpty(self, *args, **kwargs):
        return _dispatch(self, 'isEmpty', args, kwargs)

    def add(self, *args, **kwargs):
        return _dispatch(self, 'add', args, kwargs)

    def remove(self, *args, **kwargs):
        return _dispatch(self, 'remove', args, kwargs)

    def __copy__(self, *args, **kwargs):
        return _dispatch(self, '__copy__', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MDrawTraversal(_UIBase):
    """MDrawTraversal: the OpenMayaUI class from the reference manifest."""
    kActiveItem = 0
    kTemplateItem = 1

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def traverse(self, *args, **kwargs):
        return _dispatch(self, 'traverse', args, kwargs)

    def filterNode(self, *args, **kwargs):
        return _dispatch(self, 'filterNode', args, kwargs)

    def setFrustum(self, *args, **kwargs):
        return _dispatch(self, 'setFrustum', args, kwargs)

    def setOrthoFrustum(self, *args, **kwargs):
        return _dispatch(self, 'setOrthoFrustum', args, kwargs)

    def setPerspFrustum(self, *args, **kwargs):
        return _dispatch(self, 'setPerspFrustum', args, kwargs)

    def frustumValid(self, *args, **kwargs):
        return _dispatch(self, 'frustumValid', args, kwargs)

    def setLeafLevelCulling(self, *args, **kwargs):
        return _dispatch(self, 'setLeafLevelCulling', args, kwargs)

    def leafLevelCulling(self, *args, **kwargs):
        return _dispatch(self, 'leafLevelCulling', args, kwargs)

    def enableFiltering(self, *args, **kwargs):
        return _dispatch(self, 'enableFiltering', args, kwargs)

    def filteringEnabled(self, *args, **kwargs):
        return _dispatch(self, 'filteringEnabled', args, kwargs)

    def numberOfItems(self, *args, **kwargs):
        return _dispatch(self, 'numberOfItems', args, kwargs)

    def itemPath(self, *args, **kwargs):
        return _dispatch(self, 'itemPath', args, kwargs)

    def itemHasStatus(self, *args, **kwargs):
        return _dispatch(self, 'itemHasStatus', args, kwargs)


class MEvent(_UIBase):
    """MEvent: the OpenMayaUI class from the reference manifest."""
    kLeftMouse = 64
    kMiddleMouse = 128

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def getPosition(self, *args, **kwargs):
        return _dispatch(self, 'getPosition', args, kwargs)

    def setPosition(self, *args, **kwargs):
        return _dispatch(self, 'setPosition', args, kwargs)

    def getWindowPosition(self, *args, **kwargs):
        return _dispatch(self, 'getWindowPosition', args, kwargs)

    def mouseButton(self, *args, **kwargs):
        return _dispatch(self, 'mouseButton', args, kwargs)

    def isModifierKeyRelease(self, *args, **kwargs):
        return _dispatch(self, 'isModifierKeyRelease', args, kwargs)

    def modifiers(self, *args, **kwargs):
        return _dispatch(self, 'modifiers', args, kwargs)

    def setModifiers(self, *args, **kwargs):
        return _dispatch(self, 'setModifiers', args, kwargs)

    def isModifierNone(self, *args, **kwargs):
        return _dispatch(self, 'isModifierNone', args, kwargs)

    def isModifierShift(self, *args, **kwargs):
        return _dispatch(self, 'isModifierShift', args, kwargs)

    def isModifierControl(self, *args, **kwargs):
        return _dispatch(self, 'isModifierControl', args, kwargs)

    def isModifierLeftMouseButton(self, *args, **kwargs):
        return _dispatch(self, 'isModifierLeftMouseButton', args, kwargs)

    def isModifierMiddleMouseButton(self, *args, **kwargs):
        return _dispatch(self, 'isModifierMiddleMouseButton', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MExternalDropCallback(_UIBase):
    """MExternalDropCallback: the OpenMayaUI class from the reference manifest."""
    kMayaDefault = 0
    kNoMayaDefaultAndAccept = 1
    kNoMayaDefaultAndNoAccept = 2

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def externalDropCallback(self, *args, **kwargs):
        return _dispatch(self, 'externalDropCallback', args, kwargs)

    @staticmethod
    def addCallback(*args, **kwargs):
        return _static('MExternalDropCallback', 'addCallback', args, kwargs)

    @staticmethod
    def removeCallback(*args, **kwargs):
        return _static('MExternalDropCallback', 'removeCallback', args, kwargs)


class MExternalDropData(_UIBase):
    """MExternalDropData: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def hasText(self, *args, **kwargs):
        return _dispatch(self, 'hasText', args, kwargs)

    def text(self, *args, **kwargs):
        return _dispatch(self, 'text', args, kwargs)

    def hasUrls(self, *args, **kwargs):
        return _dispatch(self, 'hasUrls', args, kwargs)

    def urls(self, *args, **kwargs):
        return _dispatch(self, 'urls', args, kwargs)

    def hasHtml(self, *args, **kwargs):
        return _dispatch(self, 'hasHtml', args, kwargs)

    def html(self, *args, **kwargs):
        return _dispatch(self, 'html', args, kwargs)

    def hasColor(self, *args, **kwargs):
        return _dispatch(self, 'hasColor', args, kwargs)

    def color(self, *args, **kwargs):
        return _dispatch(self, 'color', args, kwargs)

    def hasImage(self, *args, **kwargs):
        return _dispatch(self, 'hasImage', args, kwargs)

    def image(self, *args, **kwargs):
        return _dispatch(self, 'image', args, kwargs)

    def formats(self, *args, **kwargs):
        return _dispatch(self, 'formats', args, kwargs)

    def hasFormat(self, *args, **kwargs):
        return _dispatch(self, 'hasFormat', args, kwargs)

    def dataSize(self, *args, **kwargs):
        return _dispatch(self, 'dataSize', args, kwargs)

    def copyData(self, *args, **kwargs):
        return _dispatch(self, 'copyData', args, kwargs)

    def keyboardModifiers(self, *args, **kwargs):
        return _dispatch(self, 'keyboardModifiers', args, kwargs)


class MFeedbackLine(_UIBase):
    """MFeedbackLine: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    @staticmethod
    def setFormat(*args, **kwargs):
        return _static('MFeedbackLine', 'setFormat', args, kwargs)

    @staticmethod
    def setTitle(*args, **kwargs):
        return _static('MFeedbackLine', 'setTitle', args, kwargs)

    @staticmethod
    def setValue(*args, **kwargs):
        return _static('MFeedbackLine', 'setValue', args, kwargs)

    @staticmethod
    def clear(*args, **kwargs):
        return _static('MFeedbackLine', 'clear', args, kwargs)

    @staticmethod
    def showFeedback(*args, **kwargs):
        return _static('MFeedbackLine', 'showFeedback', args, kwargs)

    @staticmethod
    def setShowFeedback(*args, **kwargs):
        return _static('MFeedbackLine', 'setShowFeedback', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnCircleSweepManip(_UIBase):
    """MFnCircleSweepManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToAnglePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToAnglePlug', args, kwargs)

    def setCenterPoint(self, *args, **kwargs):
        return _dispatch(self, 'setCenterPoint', args, kwargs)

    def setStartPoint(self, *args, **kwargs):
        return _dispatch(self, 'setStartPoint', args, kwargs)

    def setEndPoint(self, *args, **kwargs):
        return _dispatch(self, 'setEndPoint', args, kwargs)

    def setNormal(self, *args, **kwargs):
        return _dispatch(self, 'setNormal', args, kwargs)

    def setRadius(self, *args, **kwargs):
        return _dispatch(self, 'setRadius', args, kwargs)

    def setAngle(self, *args, **kwargs):
        return _dispatch(self, 'setAngle', args, kwargs)

    def setDrawAsArc(self, *args, **kwargs):
        return _dispatch(self, 'setDrawAsArc', args, kwargs)

    def startPoint(self, *args, **kwargs):
        return _dispatch(self, 'startPoint', args, kwargs)

    def endPoint(self, *args, **kwargs):
        return _dispatch(self, 'endPoint', args, kwargs)

    def centerIndex(self, *args, **kwargs):
        return _dispatch(self, 'centerIndex', args, kwargs)

    def axisIndex(self, *args, **kwargs):
        return _dispatch(self, 'axisIndex', args, kwargs)

    def angleIndex(self, *args, **kwargs):
        return _dispatch(self, 'angleIndex', args, kwargs)

    def startCircleIndex(self, *args, **kwargs):
        return _dispatch(self, 'startCircleIndex', args, kwargs)

    def endCircleIndex(self, *args, **kwargs):
        return _dispatch(self, 'endCircleIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnCurveSegmentManip(_UIBase):
    """MFnCurveSegmentManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToCurvePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToCurvePlug', args, kwargs)

    def connectToStartParamPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToStartParamPlug', args, kwargs)

    def connectToEndParamPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToEndParamPlug', args, kwargs)

    def setStartParameter(self, *args, **kwargs):
        return _dispatch(self, 'setStartParameter', args, kwargs)

    def setEndParameter(self, *args, **kwargs):
        return _dispatch(self, 'setEndParameter', args, kwargs)

    def startParameter(self, *args, **kwargs):
        return _dispatch(self, 'startParameter', args, kwargs)

    def endParameter(self, *args, **kwargs):
        return _dispatch(self, 'endParameter', args, kwargs)

    def curveIndex(self, *args, **kwargs):
        return _dispatch(self, 'curveIndex', args, kwargs)

    def startParamIndex(self, *args, **kwargs):
        return _dispatch(self, 'startParamIndex', args, kwargs)

    def endParamIndex(self, *args, **kwargs):
        return _dispatch(self, 'endParamIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnDirectionManip(_UIBase):
    """MFnDirectionManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToDirectionPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToDirectionPlug', args, kwargs)

    def setNormalizeDirection(self, *args, **kwargs):
        return _dispatch(self, 'setNormalizeDirection', args, kwargs)

    def setDrawStart(self, *args, **kwargs):
        return _dispatch(self, 'setDrawStart', args, kwargs)

    def setStartPoint(self, *args, **kwargs):
        return _dispatch(self, 'setStartPoint', args, kwargs)

    def setDirection(self, *args, **kwargs):
        return _dispatch(self, 'setDirection', args, kwargs)

    def startPointIndex(self, *args, **kwargs):
        return _dispatch(self, 'startPointIndex', args, kwargs)

    def endPointIndex(self, *args, **kwargs):
        return _dispatch(self, 'endPointIndex', args, kwargs)

    def directionIndex(self, *args, **kwargs):
        return _dispatch(self, 'directionIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnDiscManip(_UIBase):
    """MFnDiscManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToAnglePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToAnglePlug', args, kwargs)

    def setCenterPoint(self, *args, **kwargs):
        return _dispatch(self, 'setCenterPoint', args, kwargs)

    def setNormal(self, *args, **kwargs):
        return _dispatch(self, 'setNormal', args, kwargs)

    def setRadius(self, *args, **kwargs):
        return _dispatch(self, 'setRadius', args, kwargs)

    def setAngle(self, *args, **kwargs):
        return _dispatch(self, 'setAngle', args, kwargs)

    def centerIndex(self, *args, **kwargs):
        return _dispatch(self, 'centerIndex', args, kwargs)

    def axisIndex(self, *args, **kwargs):
        return _dispatch(self, 'axisIndex', args, kwargs)

    def angleIndex(self, *args, **kwargs):
        return _dispatch(self, 'angleIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnDistanceManip(_UIBase):
    """MFnDistanceManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToDistancePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToDistancePlug', args, kwargs)

    def setStartPoint(self, *args, **kwargs):
        return _dispatch(self, 'setStartPoint', args, kwargs)

    def setDirection(self, *args, **kwargs):
        return _dispatch(self, 'setDirection', args, kwargs)

    def setDrawStart(self, *args, **kwargs):
        return _dispatch(self, 'setDrawStart', args, kwargs)

    def setDrawLine(self, *args, **kwargs):
        return _dispatch(self, 'setDrawLine', args, kwargs)

    def setScalingFactor(self, *args, **kwargs):
        return _dispatch(self, 'setScalingFactor', args, kwargs)

    def isDrawStartOn(self, *args, **kwargs):
        return _dispatch(self, 'isDrawStartOn', args, kwargs)

    def isDrawLineOn(self, *args, **kwargs):
        return _dispatch(self, 'isDrawLineOn', args, kwargs)

    def scalingFactor(self, *args, **kwargs):
        return _dispatch(self, 'scalingFactor', args, kwargs)

    def distanceIndex(self, *args, **kwargs):
        return _dispatch(self, 'distanceIndex', args, kwargs)

    def directionIndex(self, *args, **kwargs):
        return _dispatch(self, 'directionIndex', args, kwargs)

    def startPointIndex(self, *args, **kwargs):
        return _dispatch(self, 'startPointIndex', args, kwargs)

    def currentPointIndex(self, *args, **kwargs):
        return _dispatch(self, 'currentPointIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnFreePointTriadManip(_UIBase):
    """MFnFreePointTriadManip: the OpenMayaUI class from the reference manifest."""
    kYZPlane = 0
    kXZPlane = 1
    kXYPlane = 2
    kViewPlane = 3

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToPointPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToPointPlug', args, kwargs)

    def setDrawAxes(self, *args, **kwargs):
        return _dispatch(self, 'setDrawAxes', args, kwargs)

    def setSnapMode(self, *args, **kwargs):
        return _dispatch(self, 'setSnapMode', args, kwargs)

    def setKeyframeAll(self, *args, **kwargs):
        return _dispatch(self, 'setKeyframeAll', args, kwargs)

    def setDrawArrowHead(self, *args, **kwargs):
        return _dispatch(self, 'setDrawArrowHead', args, kwargs)

    def setGlobalTriadPlane(self, *args, **kwargs):
        return _dispatch(self, 'setGlobalTriadPlane', args, kwargs)

    def setPoint(self, *args, **kwargs):
        return _dispatch(self, 'setPoint', args, kwargs)

    def setDirection(self, *args, **kwargs):
        return _dispatch(self, 'setDirection', args, kwargs)

    def isDrawAxesOn(self, *args, **kwargs):
        return _dispatch(self, 'isDrawAxesOn', args, kwargs)

    def isSnapModeOn(self, *args, **kwargs):
        return _dispatch(self, 'isSnapModeOn', args, kwargs)

    def isKeyframeAllOn(self, *args, **kwargs):
        return _dispatch(self, 'isKeyframeAllOn', args, kwargs)

    def pointIndex(self, *args, **kwargs):
        return _dispatch(self, 'pointIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnManip3D(_UIBase):
    """MFnManip3D: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def isVisible(self, *args, **kwargs):
        return _dispatch(self, 'isVisible', args, kwargs)

    def setVisible(self, *args, **kwargs):
        return _dispatch(self, 'setVisible', args, kwargs)

    def manipScale(self, *args, **kwargs):
        return _dispatch(self, 'manipScale', args, kwargs)

    def setManipScale(self, *args, **kwargs):
        return _dispatch(self, 'setManipScale', args, kwargs)

    def isOptimizePlaybackOn(self, *args, **kwargs):
        return _dispatch(self, 'isOptimizePlaybackOn', args, kwargs)

    def setOptimizePlayback(self, *args, **kwargs):
        return _dispatch(self, 'setOptimizePlayback', args, kwargs)

    def rotateXYZValue(self, *args, **kwargs):
        return _dispatch(self, 'rotateXYZValue', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def globalSize(*args, **kwargs):
        return _static('MFnManip3D', 'globalSize', args, kwargs)

    @staticmethod
    def setGlobalSize(*args, **kwargs):
        return _static('MFnManip3D', 'setGlobalSize', args, kwargs)

    @staticmethod
    def handleSize(*args, **kwargs):
        return _static('MFnManip3D', 'handleSize', args, kwargs)

    @staticmethod
    def setHandleSize(*args, **kwargs):
        return _static('MFnManip3D', 'setHandleSize', args, kwargs)

    @staticmethod
    def lineSize(*args, **kwargs):
        return _static('MFnManip3D', 'lineSize', args, kwargs)

    @staticmethod
    def setLineSize(*args, **kwargs):
        return _static('MFnManip3D', 'setLineSize', args, kwargs)

    @staticmethod
    def deleteManipulator(*args, **kwargs):
        return _static('MFnManip3D', 'deleteManipulator', args, kwargs)

    @staticmethod
    def drawPlaneHandles(*args, **kwargs):
        return _static('MFnManip3D', 'drawPlaneHandles', args, kwargs)

    @staticmethod
    def setDrawPlaneHandles(*args, **kwargs):
        return _static('MFnManip3D', 'setDrawPlaneHandles', args, kwargs)


class MFnPointOnCurveManip(_UIBase):
    """MFnPointOnCurveManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToCurvePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToCurvePlug', args, kwargs)

    def connectToParamPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToParamPlug', args, kwargs)

    def setDrawCurve(self, *args, **kwargs):
        return _dispatch(self, 'setDrawCurve', args, kwargs)

    def setParameter(self, *args, **kwargs):
        return _dispatch(self, 'setParameter', args, kwargs)

    def isDrawCurveOn(self, *args, **kwargs):
        return _dispatch(self, 'isDrawCurveOn', args, kwargs)

    def parameter(self, *args, **kwargs):
        return _dispatch(self, 'parameter', args, kwargs)

    def curvePoint(self, *args, **kwargs):
        return _dispatch(self, 'curvePoint', args, kwargs)

    def curveIndex(self, *args, **kwargs):
        return _dispatch(self, 'curveIndex', args, kwargs)

    def paramIndex(self, *args, **kwargs):
        return _dispatch(self, 'paramIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnPointOnSurfaceManip(_UIBase):
    """MFnPointOnSurfaceManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToSurfacePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToSurfacePlug', args, kwargs)

    def connectToParamPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToParamPlug', args, kwargs)

    def setDrawSurface(self, *args, **kwargs):
        return _dispatch(self, 'setDrawSurface', args, kwargs)

    def setDrawArrows(self, *args, **kwargs):
        return _dispatch(self, 'setDrawArrows', args, kwargs)

    def setParameters(self, *args, **kwargs):
        return _dispatch(self, 'setParameters', args, kwargs)

    def getParameters(self, *args, **kwargs):
        return _dispatch(self, 'getParameters', args, kwargs)

    def isDrawSurfaceOn(self, *args, **kwargs):
        return _dispatch(self, 'isDrawSurfaceOn', args, kwargs)

    def surfaceIndex(self, *args, **kwargs):
        return _dispatch(self, 'surfaceIndex', args, kwargs)

    def paramIndex(self, *args, **kwargs):
        return _dispatch(self, 'paramIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnRotateManip(_UIBase):
    """MFnRotateManip: the OpenMayaUI class from the reference manifest."""
    kObjectSpace = 0
    kWorldSpace = 1
    kGimbal = 2

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToRotationPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToRotationPlug', args, kwargs)

    def connectToRotationCenterPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToRotationCenterPlug', args, kwargs)

    def setInitialRotation(self, *args, **kwargs):
        return _dispatch(self, 'setInitialRotation', args, kwargs)

    def displayWithNode(self, *args, **kwargs):
        return _dispatch(self, 'displayWithNode', args, kwargs)

    def setRotateMode(self, *args, **kwargs):
        return _dispatch(self, 'setRotateMode', args, kwargs)

    def rotateMode(self, *args, **kwargs):
        return _dispatch(self, 'rotateMode', args, kwargs)

    def setSnapMode(self, *args, **kwargs):
        return _dispatch(self, 'setSnapMode', args, kwargs)

    def isSnapModeOn(self, *args, **kwargs):
        return _dispatch(self, 'isSnapModeOn', args, kwargs)

    def setSnapIncrement(self, *args, **kwargs):
        return _dispatch(self, 'setSnapIncrement', args, kwargs)

    def snapIncrement(self, *args, **kwargs):
        return _dispatch(self, 'snapIncrement', args, kwargs)

    def rotationIndex(self, *args, **kwargs):
        return _dispatch(self, 'rotationIndex', args, kwargs)

    def rotationCenterIndex(self, *args, **kwargs):
        return _dispatch(self, 'rotationCenterIndex', args, kwargs)

    def setRotationCenter(self, *args, **kwargs):
        return _dispatch(self, 'setRotationCenter', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnScaleManip(_UIBase):
    """MFnScaleManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToScalePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToScalePlug', args, kwargs)

    def connectToScaleCenterPlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToScaleCenterPlug', args, kwargs)

    def setInitialScale(self, *args, **kwargs):
        return _dispatch(self, 'setInitialScale', args, kwargs)

    def displayWithNode(self, *args, **kwargs):
        return _dispatch(self, 'displayWithNode', args, kwargs)

    def setSnapMode(self, *args, **kwargs):
        return _dispatch(self, 'setSnapMode', args, kwargs)

    def isSnapModeOn(self, *args, **kwargs):
        return _dispatch(self, 'isSnapModeOn', args, kwargs)

    def setSnapIncrement(self, *args, **kwargs):
        return _dispatch(self, 'setSnapIncrement', args, kwargs)

    def snapIncrement(self, *args, **kwargs):
        return _dispatch(self, 'snapIncrement', args, kwargs)

    def setOrientation(self, *args, **kwargs):
        return _dispatch(self, 'setOrientation', args, kwargs)

    def getOrientation(self, *args, **kwargs):
        return _dispatch(self, 'getOrientation', args, kwargs)

    def setOrientationMode(self, *args, **kwargs):
        return _dispatch(self, 'setOrientationMode', args, kwargs)

    def getOrientationMode(self, *args, **kwargs):
        return _dispatch(self, 'getOrientationMode', args, kwargs)

    def scaleIndex(self, *args, **kwargs):
        return _dispatch(self, 'scaleIndex', args, kwargs)

    def scaleCenterIndex(self, *args, **kwargs):
        return _dispatch(self, 'scaleCenterIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnStateManip(_UIBase):
    """MFnStateManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToStatePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToStatePlug', args, kwargs)

    def setInitialState(self, *args, **kwargs):
        return _dispatch(self, 'setInitialState', args, kwargs)

    def setMaxStates(self, *args, **kwargs):
        return _dispatch(self, 'setMaxStates', args, kwargs)

    def maxStates(self, *args, **kwargs):
        return _dispatch(self, 'maxStates', args, kwargs)

    def state(self, *args, **kwargs):
        return _dispatch(self, 'state', args, kwargs)

    def positionIndex(self, *args, **kwargs):
        return _dispatch(self, 'positionIndex', args, kwargs)

    def stateIndex(self, *args, **kwargs):
        return _dispatch(self, 'stateIndex', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MFnToggleManip(_UIBase):
    """MFnToggleManip: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def create(self, *args, **kwargs):
        return _dispatch(self, 'create', args, kwargs)

    def connectToTogglePlug(self, *args, **kwargs):
        return _dispatch(self, 'connectToTogglePlug', args, kwargs)

    def startPoint(self, *args, **kwargs):
        return _dispatch(self, 'startPoint', args, kwargs)

    def direction(self, *args, **kwargs):
        return _dispatch(self, 'direction', args, kwargs)

    def length(self, *args, **kwargs):
        return _dispatch(self, 'length', args, kwargs)

    def toggle(self, *args, **kwargs):
        return _dispatch(self, 'toggle', args, kwargs)

    def startPointIndex(self, *args, **kwargs):
        return _dispatch(self, 'startPointIndex', args, kwargs)

    def directionIndex(self, *args, **kwargs):
        return _dispatch(self, 'directionIndex', args, kwargs)

    def lengthIndex(self, *args, **kwargs):
        return _dispatch(self, 'lengthIndex', args, kwargs)

    def toggleIndex(self, *args, **kwargs):
        return _dispatch(self, 'toggleIndex', args, kwargs)

    def setStartPoint(self, *args, **kwargs):
        return _dispatch(self, 'setStartPoint', args, kwargs)

    def setDirection(self, *args, **kwargs):
        return _dispatch(self, 'setDirection', args, kwargs)

    def setLength(self, *args, **kwargs):
        return _dispatch(self, 'setLength', args, kwargs)

    def setToggle(self, *args, **kwargs):
        return _dispatch(self, 'setToggle', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MGraphEditorInfo(_UIBase):
    """MGraphEditorInfo: the OpenMayaUI class from the reference manifest."""
    kAnimCurveOutlinerOnly = 0
    kAnimCurveHighlighted = 1
    kAnimCurveSelected = 2
    kAnimCurveAllKnown = 3

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def getAnimCurveNodes(self, *args, **kwargs):
        return _dispatch(self, 'getAnimCurveNodes', args, kwargs)

    def isStackedViewportMode(self, *args, **kwargs):
        return _dispatch(self, 'isStackedViewportMode', args, kwargs)

    def isNormalizedViewportMode(self, *args, **kwargs):
        return _dispatch(self, 'isNormalizedViewportMode', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MHWShaderSwatchGenerator(_UIBase):
    """MHWShaderSwatchGenerator: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def doIteration(self, *args, **kwargs):
        return _dispatch(self, 'doIteration', args, kwargs)

    @staticmethod
    def createObj(*args, **kwargs):
        return _static('MHWShaderSwatchGenerator', 'createObj', args, kwargs)

    @staticmethod
    def initialize(*args, **kwargs):
        return _static('MHWShaderSwatchGenerator', 'initialize', args, kwargs)

    @staticmethod
    def getSwatchBackgroundColor(*args, **kwargs):
        return _static('MHWShaderSwatchGenerator', 'getSwatchBackgroundColor', args, kwargs)


class MManipData(_UIBase):
    """MManipData: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def __copy__(self, *args, **kwargs):
        return _dispatch(self, '__copy__', args, kwargs)

    def isSimple(self, *args, **kwargs):
        return _dispatch(self, 'isSimple', args, kwargs)

    def asBool(self, *args, **kwargs):
        return _dispatch(self, 'asBool', args, kwargs)

    def asShort(self, *args, **kwargs):
        return _dispatch(self, 'asShort', args, kwargs)

    def asLong(self, *args, **kwargs):
        return _dispatch(self, 'asLong', args, kwargs)

    def asUnsigned(self, *args, **kwargs):
        return _dispatch(self, 'asUnsigned', args, kwargs)

    def asFloat(self, *args, **kwargs):
        return _dispatch(self, 'asFloat', args, kwargs)

    def asDouble(self, *args, **kwargs):
        return _dispatch(self, 'asDouble', args, kwargs)

    def asMObject(self, *args, **kwargs):
        return _dispatch(self, 'asMObject', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MMaterial(_UIBase):
    """MMaterial: the OpenMayaUI class from the reference manifest."""
    kColor = 0
    kTransparency = 1
    kAmbientColor = 2
    kIncandescence = 3
    kBumpMap = 4
    kDiffuse = 5
    kTransluscence = 6
    kRoughness = 7
    kHighlightSize = 8
    kWhiteness = 9
    kCosinePower = 10
    kEccentricity = 11
    kSpecularRollOff = 12
    kSpecularColor = 13
    kReflectivity = 14
    kReflectedColor = 15

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def evaluateMaterial(self, *args, **kwargs):
        return _dispatch(self, 'evaluateMaterial', args, kwargs)

    def evaluateShininess(self, *args, **kwargs):
        return _dispatch(self, 'evaluateShininess', args, kwargs)

    def evaluateDiffuse(self, *args, **kwargs):
        return _dispatch(self, 'evaluateDiffuse', args, kwargs)

    def evaluateEmission(self, *args, **kwargs):
        return _dispatch(self, 'evaluateEmission', args, kwargs)

    def evaluateSpecular(self, *args, **kwargs):
        return _dispatch(self, 'evaluateSpecular', args, kwargs)

    def evaluateTexture(self, *args, **kwargs):
        return _dispatch(self, 'evaluateTexture', args, kwargs)

    def materialIsTextured(self, *args, **kwargs):
        return _dispatch(self, 'materialIsTextured', args, kwargs)

    def setMaterial(self, *args, **kwargs):
        return _dispatch(self, 'setMaterial', args, kwargs)

    def getShininess(self, *args, **kwargs):
        return _dispatch(self, 'getShininess', args, kwargs)

    def getDiffuse(self, *args, **kwargs):
        return _dispatch(self, 'getDiffuse', args, kwargs)

    def getEmission(self, *args, **kwargs):
        return _dispatch(self, 'getEmission', args, kwargs)

    def getSpecular(self, *args, **kwargs):
        return _dispatch(self, 'getSpecular', args, kwargs)

    def getHasTransparency(self, *args, **kwargs):
        return _dispatch(self, 'getHasTransparency', args, kwargs)

    def getTextureTransformation(self, *args, **kwargs):
        return _dispatch(self, 'getTextureTransformation', args, kwargs)

    def applyTexture(self, *args, **kwargs):
        return _dispatch(self, 'applyTexture', args, kwargs)

    def textureImage(self, *args, **kwargs):
        return _dispatch(self, 'textureImage', args, kwargs)

    def getHwShaderNode(self, *args, **kwargs):
        return _dispatch(self, 'getHwShaderNode', args, kwargs)

    def shadingEngine(self, *args, **kwargs):
        return _dispatch(self, 'shadingEngine', args, kwargs)

    def evaluateTextureTransformation(self, *args, **kwargs):
        return _dispatch(self, 'evaluateTextureTransformation', args, kwargs)

    @staticmethod
    def defaultMaterial(*args, **kwargs):
        return _static('MMaterial', 'defaultMaterial', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MMaterialArray(_UIBase):
    """MMaterialArray: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def __getitem__(self, *args, **kwargs):
        return _dispatch(self, '__getitem__', args, kwargs)

    def __copy__(self, *args, **kwargs):
        return _dispatch(self, '__copy__', args, kwargs)

    def set(self, *args, **kwargs):
        return _dispatch(self, 'set', args, kwargs)

    def setLength(self, *args, **kwargs):
        return _dispatch(self, 'setLength', args, kwargs)

    def length(self, *args, **kwargs):
        return _dispatch(self, 'length', args, kwargs)

    def remove(self, *args, **kwargs):
        return _dispatch(self, 'remove', args, kwargs)

    def insert(self, *args, **kwargs):
        return _dispatch(self, 'insert', args, kwargs)

    def append(self, *args, **kwargs):
        return _dispatch(self, 'append', args, kwargs)

    def copy(self, *args, **kwargs):
        return _dispatch(self, 'copy', args, kwargs)

    def clear(self, *args, **kwargs):
        return _dispatch(self, 'clear', args, kwargs)

    def setSizeIncrement(self, *args, **kwargs):
        return _dispatch(self, 'setSizeIncrement', args, kwargs)

    def sizeIncrement(self, *args, **kwargs):
        return _dispatch(self, 'sizeIncrement', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MObjectListFilter(_UIBase):
    """MObjectListFilter: the OpenMayaUI class from the reference manifest."""
    kInclusionList = 0
    kExclusionList = 1
    kNumberOfFilterTypes = 2
    kNone = 0
    kAddRemoveObjects = 1

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def requireListUpdate(self, *args, **kwargs):
        return _dispatch(self, 'requireListUpdate', args, kwargs)

    def getList(self, *args, **kwargs):
        return _dispatch(self, 'getList', args, kwargs)

    def dependentOnSceneUpdates(self, *args, **kwargs):
        return _dispatch(self, 'dependentOnSceneUpdates', args, kwargs)

    def setFilterType(self, *args, **kwargs):
        return _dispatch(self, 'setFilterType', args, kwargs)

    def filterType(self, *args, **kwargs):
        return _dispatch(self, 'filterType', args, kwargs)

    def name(self, *args, **kwargs):
        return _dispatch(self, 'name', args, kwargs)

    def UIname(self, *args, **kwargs):
        return _dispatch(self, 'UIname', args, kwargs)

    def setUIName(self, *args, **kwargs):
        return _dispatch(self, 'setUIName', args, kwargs)

    @staticmethod
    def registerFilter(*args, **kwargs):
        return _static('MObjectListFilter', 'registerFilter', args, kwargs)

    @staticmethod
    def deregisterFilter(*args, **kwargs):
        return _static('MObjectListFilter', 'deregisterFilter', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPanelCanvas(_UIBase):
    """MPanelCanvas: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def void(self, *args, **kwargs):
        return _dispatch(self, 'void', args, kwargs)

    def supportsUIDrawing(self, *args, **kwargs):
        return _dispatch(self, 'supportsUIDrawing', args, kwargs)

    def isValid(self, *args, **kwargs):
        return _dispatch(self, 'isValid', args, kwargs)

    def createVertexBuffer(self, *args, **kwargs):
        return _dispatch(self, 'createVertexBuffer', args, kwargs)

    def createPrimitive(self, *args, **kwargs):
        return _dispatch(self, 'createPrimitive', args, kwargs)

    def addPrimitive(self, *args, **kwargs):
        return _dispatch(self, 'addPrimitive', args, kwargs)

    def removePrimitive(self, *args, **kwargs):
        return _dispatch(self, 'removePrimitive', args, kwargs)

    def destroyPrimitive(self, *args, **kwargs):
        return _dispatch(self, 'destroyPrimitive', args, kwargs)

    def destroyVertexBuffer(self, *args, **kwargs):
        return _dispatch(self, 'destroyVertexBuffer', args, kwargs)

    def refresh(self, *args, **kwargs):
        return _dispatch(self, 'refresh', args, kwargs)

    def setAutoRefresh(self, *args, **kwargs):
        return _dispatch(self, 'setAutoRefresh', args, kwargs)

    def isAutoRefresh(self, *args, **kwargs):
        return _dispatch(self, 'isAutoRefresh', args, kwargs)

    def setLayerVisible(self, *args, **kwargs):
        return _dispatch(self, 'setLayerVisible', args, kwargs)

    def isLayerVisible(self, *args, **kwargs):
        return _dispatch(self, 'isLayerVisible', args, kwargs)

    def registerDrawUICallback(self, *args, **kwargs):
        return _dispatch(self, 'registerDrawUICallback', args, kwargs)

    def unregisterDrawUICallback(self, *args, **kwargs):
        return _dispatch(self, 'unregisterDrawUICallback', args, kwargs)


class MPanelCanvasInfo(_UIBase):
    """MPanelCanvasInfo: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def getViewportBounds(self, *args, **kwargs):
        return _dispatch(self, 'getViewportBounds', args, kwargs)

    def getViewportSize(self, *args, **kwargs):
        return _dispatch(self, 'getViewportSize', args, kwargs)

    def setViewportBounds(self, *args, **kwargs):
        return _dispatch(self, 'setViewportBounds', args, kwargs)

    def supportsUIDrawing(self, *args, **kwargs):
        return _dispatch(self, 'supportsUIDrawing', args, kwargs)

    def reset(self, *args, **kwargs):
        return _dispatch(self, 'reset', args, kwargs)

    def name(self, *args, **kwargs):
        return _dispatch(self, 'name', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MProgressWindow(_UIBase):
    """MProgressWindow: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    @staticmethod
    def reserve(*args, **kwargs):
        return _static('MProgressWindow', 'reserve', args, kwargs)

    @staticmethod
    def startProgress(*args, **kwargs):
        return _static('MProgressWindow', 'startProgress', args, kwargs)

    @staticmethod
    def endProgress(*args, **kwargs):
        return _static('MProgressWindow', 'endProgress', args, kwargs)

    @staticmethod
    def setProgressRange(*args, **kwargs):
        return _static('MProgressWindow', 'setProgressRange', args, kwargs)

    @staticmethod
    def setProgressMin(*args, **kwargs):
        return _static('MProgressWindow', 'setProgressMin', args, kwargs)

    @staticmethod
    def setProgressMax(*args, **kwargs):
        return _static('MProgressWindow', 'setProgressMax', args, kwargs)

    @staticmethod
    def progressMin(*args, **kwargs):
        return _static('MProgressWindow', 'progressMin', args, kwargs)

    @staticmethod
    def progressMax(*args, **kwargs):
        return _static('MProgressWindow', 'progressMax', args, kwargs)

    @staticmethod
    def setProgress(*args, **kwargs):
        return _static('MProgressWindow', 'setProgress', args, kwargs)

    @staticmethod
    def advanceProgress(*args, **kwargs):
        return _static('MProgressWindow', 'advanceProgress', args, kwargs)

    @staticmethod
    def progress(*args, **kwargs):
        return _static('MProgressWindow', 'progress', args, kwargs)

    @staticmethod
    def setTitle(*args, **kwargs):
        return _static('MProgressWindow', 'setTitle', args, kwargs)

    @staticmethod
    def title(*args, **kwargs):
        return _static('MProgressWindow', 'title', args, kwargs)

    @staticmethod
    def setProgressStatus(*args, **kwargs):
        return _static('MProgressWindow', 'setProgressStatus', args, kwargs)

    @staticmethod
    def progressStatus(*args, **kwargs):
        return _static('MProgressWindow', 'progressStatus', args, kwargs)

    @staticmethod
    def setInterruptable(*args, **kwargs):
        return _static('MProgressWindow', 'setInterruptable', args, kwargs)

    @staticmethod
    def isInterruptable(*args, **kwargs):
        return _static('MProgressWindow', 'isInterruptable', args, kwargs)

    @staticmethod
    def isCancelled(*args, **kwargs):
        return _static('MProgressWindow', 'isCancelled', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPx3dModelView(_UIBase):
    """MPx3dModelView: the OpenMayaUI class from the reference manifest."""
    kLightAll = 0
    kLightSelected = 1
    kLightActive = 2
    kLightDefault = 3
    kLightNone = 4
    kLightQuality = 5
    kFogFragment = 0
    kFogCoordinate = 1
    kFogLinear = 0
    kFogExponential = 1
    kFogExponentialSquared = 2

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def name(self, *args, **kwargs):
        return _dispatch(self, 'name', args, kwargs)

    def viewType(self, *args, **kwargs):
        return _dispatch(self, 'viewType', args, kwargs)

    def preMultipleDraw(self, *args, **kwargs):
        return _dispatch(self, 'preMultipleDraw', args, kwargs)

    def postMultipleDraw(self, *args, **kwargs):
        return _dispatch(self, 'postMultipleDraw', args, kwargs)

    def preMultipleDrawPass(self, *args, **kwargs):
        return _dispatch(self, 'preMultipleDrawPass', args, kwargs)

    def postMultipleDrawPass(self, *args, **kwargs):
        return _dispatch(self, 'postMultipleDrawPass', args, kwargs)

    def okForMultipleDraw(self, *args, **kwargs):
        return _dispatch(self, 'okForMultipleDraw', args, kwargs)

    def multipleDrawPassCount(self, *args, **kwargs):
        return _dispatch(self, 'multipleDrawPassCount', args, kwargs)

    def multipleDrawEnabled(self, *args, **kwargs):
        return _dispatch(self, 'multipleDrawEnabled', args, kwargs)

    def setMultipleDrawEnable(self, *args, **kwargs):
        return _dispatch(self, 'setMultipleDrawEnable', args, kwargs)

    def destroyOnPanelDestruction(self, *args, **kwargs):
        return _dispatch(self, 'destroyOnPanelDestruction', args, kwargs)

    def setDestroyOnPanelDestruction(self, *args, **kwargs):
        return _dispatch(self, 'setDestroyOnPanelDestruction', args, kwargs)

    def updateViewingParameters(self, *args, **kwargs):
        return _dispatch(self, 'updateViewingParameters', args, kwargs)

    def removingCamera(self, *args, **kwargs):
        return _dispatch(self, 'removingCamera', args, kwargs)

    def setDoUpdateOnMove(self, *args, **kwargs):
        return _dispatch(self, 'setDoUpdateOnMove', args, kwargs)

    def doUpdateOnMove(self, *args, **kwargs):
        return _dispatch(self, 'doUpdateOnMove', args, kwargs)

    def refresh(self, *args, **kwargs):
        return _dispatch(self, 'refresh', args, kwargs)

    def drawText(self, *args, **kwargs):
        return _dispatch(self, 'drawText', args, kwargs)

    def beginGL(self, *args, **kwargs):
        return _dispatch(self, 'beginGL', args, kwargs)

    def endGL(self, *args, **kwargs):
        return _dispatch(self, 'endGL', args, kwargs)

    def setCameraInDraw(self, *args, **kwargs):
        return _dispatch(self, 'setCameraInDraw', args, kwargs)

    def setDrawCameraOverride(self, *args, **kwargs):
        return _dispatch(self, 'setDrawCameraOverride', args, kwargs)

    def setCamera(self, *args, **kwargs):
        return _dispatch(self, 'setCamera', args, kwargs)

    def getCamera(self, *args, **kwargs):
        return _dispatch(self, 'getCamera', args, kwargs)

    def setCameraSet(self, *args, **kwargs):
        return _dispatch(self, 'setCameraSet', args, kwargs)

    def getCameraSet(self, *args, **kwargs):
        return _dispatch(self, 'getCameraSet', args, kwargs)

    def setCurrentCameraSetCamera(self, *args, **kwargs):
        return _dispatch(self, 'setCurrentCameraSetCamera', args, kwargs)

    def getCurrentCameraSetCamera(self, *args, **kwargs):
        return _dispatch(self, 'getCurrentCameraSetCamera', args, kwargs)

    def getCameraHUDName(self, *args, **kwargs):
        return _dispatch(self, 'getCameraHUDName', args, kwargs)

    def setDisplayHUD(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayHUD', args, kwargs)

    def displayHUD(self, *args, **kwargs):
        return _dispatch(self, 'displayHUD', args, kwargs)

    def drawHUDNow(self, *args, **kwargs):
        return _dispatch(self, 'drawHUDNow', args, kwargs)

    def setDrawAdornments(self, *args, **kwargs):
        return _dispatch(self, 'setDrawAdornments', args, kwargs)

    def drawAdornments(self, *args, **kwargs):
        return _dispatch(self, 'drawAdornments', args, kwargs)

    def drawAdornmentsNow(self, *args, **kwargs):
        return _dispatch(self, 'drawAdornmentsNow', args, kwargs)

    def setDisplayAxis(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayAxis', args, kwargs)

    def displayAxisOn(self, *args, **kwargs):
        return _dispatch(self, 'displayAxisOn', args, kwargs)

    def setDisplayAxisAtOrigin(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayAxisAtOrigin', args, kwargs)

    def displayAxisAtOriginOn(self, *args, **kwargs):
        return _dispatch(self, 'displayAxisAtOriginOn', args, kwargs)

    def setDisplayCameraAnnotation(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayCameraAnnotation', args, kwargs)

    def displayCameraAnnotationOn(self, *args, **kwargs):
        return _dispatch(self, 'displayCameraAnnotationOn', args, kwargs)

    def isVisible(self, *args, **kwargs):
        return _dispatch(self, 'isVisible', args, kwargs)

    def displayStyle(self, *args, **kwargs):
        return _dispatch(self, 'displayStyle', args, kwargs)

    def isShadeActiveOnly(self, *args, **kwargs):
        return _dispatch(self, 'isShadeActiveOnly', args, kwargs)

    def setDisplayStyle(self, *args, **kwargs):
        return _dispatch(self, 'setDisplayStyle', args, kwargs)

    def portWidth(self, *args, **kwargs):
        return _dispatch(self, 'portWidth', args, kwargs)

    def portHeight(self, *args, **kwargs):
        return _dispatch(self, 'portHeight', args, kwargs)

    def beginXorDrawing(self, *args, **kwargs):
        return _dispatch(self, 'beginXorDrawing', args, kwargs)

    def endXorDrawing(self, *args, **kwargs):
        return _dispatch(self, 'endXorDrawing', args, kwargs)

    def setDrawColor(self, *args, **kwargs):
        return _dispatch(self, 'setDrawColor', args, kwargs)

    def numDormantColors(self, *args, **kwargs):
        return _dispatch(self, 'numDormantColors', args, kwargs)

    def numActiveColors(self, *args, **kwargs):
        return _dispatch(self, 'numActiveColors', args, kwargs)

    def numUserDefinedColors(self, *args, **kwargs):
        return _dispatch(self, 'numUserDefinedColors', args, kwargs)

    def setUserDefinedColor(self, *args, **kwargs):
        return _dispatch(self, 'setUserDefinedColor', args, kwargs)

    def userDefinedColorIndex(self, *args, **kwargs):
        return _dispatch(self, 'userDefinedColorIndex', args, kwargs)

    def isBackgroundGradient(self, *args, **kwargs):
        return _dispatch(self, 'isBackgroundGradient', args, kwargs)

    def templateColor(self, *args, **kwargs):
        return _dispatch(self, 'templateColor', args, kwargs)

    def backgroundColor(self, *args, **kwargs):
        return _dispatch(self, 'backgroundColor', args, kwargs)

    def backgroundColorTop(self, *args, **kwargs):
        return _dispatch(self, 'backgroundColorTop', args, kwargs)

    def backgroundColorBottom(self, *args, **kwargs):
        return _dispatch(self, 'backgroundColorBottom', args, kwargs)

    def colorAtIndex(self, *args, **kwargs):
        return _dispatch(self, 'colorAtIndex', args, kwargs)

    def getColorIndexAndTable(self, *args, **kwargs):
        return _dispatch(self, 'getColorIndexAndTable', args, kwargs)

    def viewToWorld(self, *args, **kwargs):
        return _dispatch(self, 'viewToWorld', args, kwargs)

    def viewToObjectSpace(self, *args, **kwargs):
        return _dispatch(self, 'viewToObjectSpace', args, kwargs)

    def worldToView(self, *args, **kwargs):
        return _dispatch(self, 'worldToView', args, kwargs)

    def setObjectDisplay(self, *args, **kwargs):
        return _dispatch(self, 'setObjectDisplay', args, kwargs)

    def objectDisplay(self, *args, **kwargs):
        return _dispatch(self, 'objectDisplay', args, kwargs)

    def setBackfaceCulling(self, *args, **kwargs):
        return _dispatch(self, 'setBackfaceCulling', args, kwargs)

    def isBackfaceCulling(self, *args, **kwargs):
        return _dispatch(self, 'isBackfaceCulling', args, kwargs)

    def setWireframeOnShaded(self, *args, **kwargs):
        return _dispatch(self, 'setWireframeOnShaded', args, kwargs)

    def isWireframeOnShaded(self, *args, **kwargs):
        return _dispatch(self, 'isWireframeOnShaded', args, kwargs)

    def setXrayEnabled(self, *args, **kwargs):
        return _dispatch(self, 'setXrayEnabled', args, kwargs)

    def isXrayEnabled(self, *args, **kwargs):
        return _dispatch(self, 'isXrayEnabled', args, kwargs)

    def setTextureDisplayEnabled(self, *args, **kwargs):
        return _dispatch(self, 'setTextureDisplayEnabled', args, kwargs)

    def isTextureDisplayEnabled(self, *args, **kwargs):
        return _dispatch(self, 'isTextureDisplayEnabled', args, kwargs)

    def setTwoSidedLighting(self, *args, **kwargs):
        return _dispatch(self, 'setTwoSidedLighting', args, kwargs)

    def isTwoSidedLighting(self, *args, **kwargs):
        return _dispatch(self, 'isTwoSidedLighting', args, kwargs)

    def setLightingMode(self, *args, **kwargs):
        return _dispatch(self, 'setLightingMode', args, kwargs)

    def lightingMode(self, *args, **kwargs):
        return _dispatch(self, 'lightingMode', args, kwargs)

    def setFogEnabled(self, *args, **kwargs):
        return _dispatch(self, 'setFogEnabled', args, kwargs)

    def isFogEnabled(self, *args, **kwargs):
        return _dispatch(self, 'isFogEnabled', args, kwargs)

    def fogSource(self, *args, **kwargs):
        return _dispatch(self, 'fogSource', args, kwargs)

    def setFogSource(self, *args, **kwargs):
        return _dispatch(self, 'setFogSource', args, kwargs)

    def fogMode(self, *args, **kwargs):
        return _dispatch(self, 'fogMode', args, kwargs)

    def setFogMode(self, *args, **kwargs):
        return _dispatch(self, 'setFogMode', args, kwargs)

    def fogDensity(self, *args, **kwargs):
        return _dispatch(self, 'fogDensity', args, kwargs)

    def setFogDensity(self, *args, **kwargs):
        return _dispatch(self, 'setFogDensity', args, kwargs)

    def fogStart(self, *args, **kwargs):
        return _dispatch(self, 'fogStart', args, kwargs)

    def setFogStart(self, *args, **kwargs):
        return _dispatch(self, 'setFogStart', args, kwargs)

    def fogEnd(self, *args, **kwargs):
        return _dispatch(self, 'fogEnd', args, kwargs)

    def setFogEnd(self, *args, **kwargs):
        return _dispatch(self, 'setFogEnd', args, kwargs)

    def fogColor(self, *args, **kwargs):
        return _dispatch(self, 'fogColor', args, kwargs)

    def setFogColor(self, *args, **kwargs):
        return _dispatch(self, 'setFogColor', args, kwargs)

    def isBackgroundFogEnabled(self, *args, **kwargs):
        return _dispatch(self, 'isBackgroundFogEnabled', args, kwargs)

    def setBackgroundFogEnabled(self, *args, **kwargs):
        return _dispatch(self, 'setBackgroundFogEnabled', args, kwargs)

    def viewSelectedPrefix(self, *args, **kwargs):
        return _dispatch(self, 'viewSelectedPrefix', args, kwargs)

    def setViewSelectedPrefix(self, *args, **kwargs):
        return _dispatch(self, 'setViewSelectedPrefix', args, kwargs)

    def viewSelected(self, *args, **kwargs):
        return _dispatch(self, 'viewSelected', args, kwargs)

    def setViewSelected(self, *args, **kwargs):
        return _dispatch(self, 'setViewSelected', args, kwargs)

    def viewSelectedSet(self, *args, **kwargs):
        return _dispatch(self, 'viewSelectedSet', args, kwargs)

    def setViewSelectedSet(self, *args, **kwargs):
        return _dispatch(self, 'setViewSelectedSet', args, kwargs)

    def getObjectsToView(self, *args, **kwargs):
        return _dispatch(self, 'getObjectsToView', args, kwargs)

    def setObjectsToView(self, *args, **kwargs):
        return _dispatch(self, 'setObjectsToView', args, kwargs)

    def viewIsFiltered(self, *args, **kwargs):
        return _dispatch(self, 'viewIsFiltered', args, kwargs)

    def filteredObjectList(self, *args, **kwargs):
        return _dispatch(self, 'filteredObjectList', args, kwargs)

    def hasStereoBufferSupport(self, *args, **kwargs):
        return _dispatch(self, 'hasStereoBufferSupport', args, kwargs)

    def getAsM3dView(self, *args, **kwargs):
        return _dispatch(self, 'getAsM3dView', args, kwargs)

    def wantStereoGLBuffer(self, *args, **kwargs):
        return _dispatch(self, 'wantStereoGLBuffer', args, kwargs)

    def setInStereoDrawMode(self, *args, **kwargs):
        return _dispatch(self, 'setInStereoDrawMode', args, kwargs)

    def requestOkForDraw(self, *args, **kwargs):
        return _dispatch(self, 'requestOkForDraw', args, kwargs)

    @staticmethod
    def getModelView(*args, **kwargs):
        return _static('MPx3dModelView', 'getModelView', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxClientDeviceNode(_UIBase):
    """MPxClientDeviceNode: the OpenMayaUI class from the reference manifest."""
    kUser = 0
    kInternal = 1

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def clientType(self, *args, **kwargs):
        return _dispatch(self, 'clientType', args, kwargs)

    def threadHandler(self, *args, **kwargs):
        return _dispatch(self, 'threadHandler', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxContext(_UIBase):
    """MPxContext: the OpenMayaUI class from the reference manifest."""
    kImage1 = 0
    kImage2 = 1
    kImage3 = 2

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def toolOnSetup(self, *args, **kwargs):
        return _dispatch(self, 'toolOnSetup', args, kwargs)

    def toolOffCleanup(self, *args, **kwargs):
        return _dispatch(self, 'toolOffCleanup', args, kwargs)

    def doPress(self, *args, **kwargs):
        return _dispatch(self, 'doPress', args, kwargs)

    def doRelease(self, *args, **kwargs):
        return _dispatch(self, 'doRelease', args, kwargs)

    def doDrag(self, *args, **kwargs):
        return _dispatch(self, 'doDrag', args, kwargs)

    def doHold(self, *args, **kwargs):
        return _dispatch(self, 'doHold', args, kwargs)

    def drawFeedback(self, *args, **kwargs):
        return _dispatch(self, 'drawFeedback', args, kwargs)

    def doPtrMoved(self, *args, **kwargs):
        return _dispatch(self, 'doPtrMoved', args, kwargs)

    def doEnterRegion(self, *args, **kwargs):
        return _dispatch(self, 'doEnterRegion', args, kwargs)

    def helpStateHasChanged(self, *args, **kwargs):
        return _dispatch(self, 'helpStateHasChanged', args, kwargs)

    def deleteAction(self, *args, **kwargs):
        return _dispatch(self, 'deleteAction', args, kwargs)

    def completeAction(self, *args, **kwargs):
        return _dispatch(self, 'completeAction', args, kwargs)

    def addManipulator(self, *args, **kwargs):
        return _dispatch(self, 'addManipulator', args, kwargs)

    def deleteManipulators(self, *args, **kwargs):
        return _dispatch(self, 'deleteManipulators', args, kwargs)

    def setImage(self, *args, **kwargs):
        return _dispatch(self, 'setImage', args, kwargs)

    def image(self, *args, **kwargs):
        return _dispatch(self, 'image', args, kwargs)

    def abortAction(self, *args, **kwargs):
        return _dispatch(self, 'abortAction', args, kwargs)

    def processNumericalInput(self, *args, **kwargs):
        return _dispatch(self, 'processNumericalInput', args, kwargs)

    def feedbackNumericalInput(self, *args, **kwargs):
        return _dispatch(self, 'feedbackNumericalInput', args, kwargs)

    def argTypeNumericalInput(self, *args, **kwargs):
        return _dispatch(self, 'argTypeNumericalInput', args, kwargs)

    def stringClassName(self, *args, **kwargs):
        return _dispatch(self, 'stringClassName', args, kwargs)

    def getClassName(self, *args, **kwargs):
        return _dispatch(self, 'getClassName', args, kwargs)

    def getImage(self, *args, **kwargs):
        return _dispatch(self, 'getImage', args, kwargs)

    def setHelpString(self, *args, **kwargs):
        return _dispatch(self, 'setHelpString', args, kwargs)

    def setTitleString(self, *args, **kwargs):
        return _dispatch(self, 'setTitleString', args, kwargs)

    def setCursor(self, *args, **kwargs):
        return _dispatch(self, 'setCursor', args, kwargs)

    def beginMarquee(self, *args, **kwargs):
        return _dispatch(self, 'beginMarquee', args, kwargs)

    def dragMarquee(self, *args, **kwargs):
        return _dispatch(self, 'dragMarquee', args, kwargs)

    def releaseMarquee(self, *args, **kwargs):
        return _dispatch(self, 'releaseMarquee', args, kwargs)

    def newToolCommand(self, *args, **kwargs):
        return _dispatch(self, 'newToolCommand', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__

    @staticmethod
    def ignoreEntry(*args, **kwargs):
        return _static('MPxContext', 'ignoreEntry', args, kwargs)


class MPxContextCommand(_UIBase):
    """MPxContextCommand: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def doEditFlags(self, *args, **kwargs):
        return _dispatch(self, 'doEditFlags', args, kwargs)

    def doQueryFlags(self, *args, **kwargs):
        return _dispatch(self, 'doQueryFlags', args, kwargs)

    def makeObj(self, *args, **kwargs):
        return _dispatch(self, 'makeObj', args, kwargs)

    def appendSyntax(self, *args, **kwargs):
        return _dispatch(self, 'appendSyntax', args, kwargs)

    def setResult(self, *args, **kwargs):
        return _dispatch(self, 'setResult', args, kwargs)

    def syntax(self, *args, **kwargs):
        return _dispatch(self, 'syntax', args, kwargs)

    def parser(self, *args, **kwargs):
        return _dispatch(self, 'parser', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxControlCommand(_UIBase):
    """MPxControlCommand: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def makeControl(self, *args, **kwargs):
        return _dispatch(self, 'makeControl', args, kwargs)

    def doEditFlags(self, *args, **kwargs):
        return _dispatch(self, 'doEditFlags', args, kwargs)

    def doQueryFlags(self, *args, **kwargs):
        return _dispatch(self, 'doQueryFlags', args, kwargs)

    def appendSyntax(self, *args, **kwargs):
        return _dispatch(self, 'appendSyntax', args, kwargs)

    def skipFlagForCreate(self, *args, **kwargs):
        return _dispatch(self, 'skipFlagForCreate', args, kwargs)

    def clearResult(self, *args, **kwargs):
        return _dispatch(self, 'clearResult', args, kwargs)

    def setResult(self, *args, **kwargs):
        return _dispatch(self, 'setResult', args, kwargs)

    def control(self, *args, **kwargs):
        return _dispatch(self, 'control', args, kwargs)

    def syntax(self, *args, **kwargs):
        return _dispatch(self, 'syntax', args, kwargs)

    def parser(self, *args, **kwargs):
        return _dispatch(self, 'parser', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxDragAndDropBehavior(_UIBase):
    """MPxDragAndDropBehavior: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def shouldBeUsedFor(self, *args, **kwargs):
        return _dispatch(self, 'shouldBeUsedFor', args, kwargs)

    def connectAttrToAttr(self, *args, **kwargs):
        return _dispatch(self, 'connectAttrToAttr', args, kwargs)

    def connectAttrToNode(self, *args, **kwargs):
        return _dispatch(self, 'connectAttrToNode', args, kwargs)

    def connectNodeToAttr(self, *args, **kwargs):
        return _dispatch(self, 'connectNodeToAttr', args, kwargs)

    def connectNodeToNode(self, *args, **kwargs):
        return _dispatch(self, 'connectNodeToNode', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxGlBuffer(_UIBase):
    """MPxGlBuffer: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def openFbo(self, *args, **kwargs):
        return _dispatch(self, 'openFbo', args, kwargs)

    def closeFbo(self, *args, **kwargs):
        return _dispatch(self, 'closeFbo', args, kwargs)

    def bindFbo(self, *args, **kwargs):
        return _dispatch(self, 'bindFbo', args, kwargs)

    def unbindFbo(self, *args, **kwargs):
        return _dispatch(self, 'unbindFbo', args, kwargs)

    def beginBufferNotify(self, *args, **kwargs):
        return _dispatch(self, 'beginBufferNotify', args, kwargs)

    def endBufferNotify(self, *args, **kwargs):
        return _dispatch(self, 'endBufferNotify', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxHardwareShader(_UIBase):
    """MPxHardwareShader: the OpenMayaUI class from the reference manifest."""
    kIsTransparent = 1
    kNoTransparencyFrontBackCull = 2
    kNoTransparencyPolygonSort = 4

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def setVaryingParameters(self, *args, **kwargs):
        return _dispatch(self, 'setVaryingParameters', args, kwargs)

    def setUniformParameters(self, *args, **kwargs):
        return _dispatch(self, 'setUniformParameters', args, kwargs)

    def render(self, *args, **kwargs):
        return _dispatch(self, 'render', args, kwargs)

    def transparencyOptions(self, *args, **kwargs):
        return _dispatch(self, 'transparencyOptions', args, kwargs)

    def profile(self, *args, **kwargs):
        return _dispatch(self, 'profile', args, kwargs)

    def populateRequirements(self, *args, **kwargs):
        return _dispatch(self, 'populateRequirements', args, kwargs)

    def getAvailableImages(self, *args, **kwargs):
        return _dispatch(self, 'getAvailableImages', args, kwargs)

    def renderImage(self, *args, **kwargs):
        return _dispatch(self, 'renderImage', args, kwargs)

    def renderSwatchImage(self, *args, **kwargs):
        return _dispatch(self, 'renderSwatchImage', args, kwargs)

    @staticmethod
    def getHardwareShaderPtr(*args, **kwargs):
        return _static('MPxHardwareShader', 'getHardwareShaderPtr', args, kwargs)

    @staticmethod
    def findResource(*args, **kwargs):
        return _static('MPxHardwareShader', 'findResource', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxHwShaderNode(_UIBase):
    """MPxHwShaderNode: the OpenMayaUI class from the reference manifest."""
    kWriteNone = 0
    kWriteVertexArray = 1
    kWriteNormalArray = 2
    kWriteColorArrays = 4
    kWriteTexCoordArrays = 8
    kWriteAll = 15
    kDirtyNone = 0
    kDirtyVertexArray = 1
    kDirtyNormalArray = 2
    kDirtyColorArrays = 4
    kDirtyTexCoordArrays = 8
    kDirtyAll = 15
    kIsTransparent = 1
    kNoTransparencyFrontBackCull = 2
    kNoTransparencyPolygonSort = 4

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def bind(self, *args, **kwargs):
        return _dispatch(self, 'bind', args, kwargs)

    def unbind(self, *args, **kwargs):
        return _dispatch(self, 'unbind', args, kwargs)

    def geometry(self, *args, **kwargs):
        return _dispatch(self, 'geometry', args, kwargs)

    def glBind(self, *args, **kwargs):
        return _dispatch(self, 'glBind', args, kwargs)

    def glUnbind(self, *args, **kwargs):
        return _dispatch(self, 'glUnbind', args, kwargs)

    def glGeometry(self, *args, **kwargs):
        return _dispatch(self, 'glGeometry', args, kwargs)

    def supportsBatching(self, *args, **kwargs):
        return _dispatch(self, 'supportsBatching', args, kwargs)

    def invertTexCoords(self, *args, **kwargs):
        return _dispatch(self, 'invertTexCoords', args, kwargs)

    def currentPath(self, *args, **kwargs):
        return _dispatch(self, 'currentPath', args, kwargs)

    def dirtyMask(self, *args, **kwargs):
        return _dispatch(self, 'dirtyMask', args, kwargs)

    def normalsPerVertex(self, *args, **kwargs):
        return _dispatch(self, 'normalsPerVertex', args, kwargs)

    def colorsPerVertex(self, *args, **kwargs):
        return _dispatch(self, 'colorsPerVertex', args, kwargs)

    def getColorSetNames(self, *args, **kwargs):
        return _dispatch(self, 'getColorSetNames', args, kwargs)

    def texCoordsPerVertex(self, *args, **kwargs):
        return _dispatch(self, 'texCoordsPerVertex', args, kwargs)

    def getTexCoordSetNames(self, *args, **kwargs):
        return _dispatch(self, 'getTexCoordSetNames', args, kwargs)

    def hasTransparency(self, *args, **kwargs):
        return _dispatch(self, 'hasTransparency', args, kwargs)

    def provideVertexIDs(self, *args, **kwargs):
        return _dispatch(self, 'provideVertexIDs', args, kwargs)

    def provideFaceIDs(self, *args, **kwargs):
        return _dispatch(self, 'provideFaceIDs', args, kwargs)

    def provideLocalUVCoord(self, *args, **kwargs):
        return _dispatch(self, 'provideLocalUVCoord', args, kwargs)

    def transparencyOptions(self, *args, **kwargs):
        return _dispatch(self, 'transparencyOptions', args, kwargs)

    def getAvailableImages(self, *args, **kwargs):
        return _dispatch(self, 'getAvailableImages', args, kwargs)

    def renderImage(self, *args, **kwargs):
        return _dispatch(self, 'renderImage', args, kwargs)

    def renderSwatchImage(self, *args, **kwargs):
        return _dispatch(self, 'renderSwatchImage', args, kwargs)

    def currentShadingEngine(self, *args, **kwargs):
        return _dispatch(self, 'currentShadingEngine', args, kwargs)

    @staticmethod
    def getHwShaderNodePtr(*args, **kwargs):
        return _static('MPxHwShaderNode', 'getHwShaderNodePtr', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxLocatorNode(_UIBase):
    """MPxLocatorNode: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def draw(self, *args, **kwargs):
        return _dispatch(self, 'draw', args, kwargs)

    def isBounded(self, *args, **kwargs):
        return _dispatch(self, 'isBounded', args, kwargs)

    def boundingBox(self, *args, **kwargs):
        return _dispatch(self, 'boundingBox', args, kwargs)

    def getCacheSetup(self, *args, **kwargs):
        return _dispatch(self, 'getCacheSetup', args, kwargs)

    def color(self, *args, **kwargs):
        return _dispatch(self, 'color', args, kwargs)

    def colorRGB(self, *args, **kwargs):
        return _dispatch(self, 'colorRGB', args, kwargs)

    def excludeAsLocator(self, *args, **kwargs):
        return _dispatch(self, 'excludeAsLocator', args, kwargs)

    def isTransparent(self, *args, **kwargs):
        return _dispatch(self, 'isTransparent', args, kwargs)

    def drawLast(self, *args, **kwargs):
        return _dispatch(self, 'drawLast', args, kwargs)

    def useClosestPointForSelection(self, *args, **kwargs):
        return _dispatch(self, 'useClosestPointForSelection', args, kwargs)

    def closestPoint(self, *args, **kwargs):
        return _dispatch(self, 'closestPoint', args, kwargs)

    def getShapeSelectionMask(self, *args, **kwargs):
        return _dispatch(self, 'getShapeSelectionMask', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxManipContainer(_UIBase):
    """MPxManipContainer: the OpenMayaUI class from the reference manifest."""
    kFreePointTriadManip = 0
    kDirectionManip = 1
    kDistanceManip = 2
    kPointOnCurveManip = 3
    kPointOnSurfaceManip = 4
    kDiscManip = 5
    kCircleSweepManip = 6
    kToggleManip = 7
    kStateManip = 8
    kCurveSegmentManip = 9
    kCustomManip = 10

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def MManipData(self, *args, **kwargs):
        return _dispatch(self, 'MManipData', args, kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def preDrawUI(self, *args, **kwargs):
        return _dispatch(self, 'preDrawUI', args, kwargs)

    def drawUI(self, *args, **kwargs):
        return _dispatch(self, 'drawUI', args, kwargs)

    def draw(self, *args, **kwargs):
        return _dispatch(self, 'draw', args, kwargs)

    def connectToDependNode(self, *args, **kwargs):
        return _dispatch(self, 'connectToDependNode', args, kwargs)

    def createChildren(self, *args, **kwargs):
        return _dispatch(self, 'createChildren', args, kwargs)

    def addFreePointTriadManip(self, *args, **kwargs):
        return _dispatch(self, 'addFreePointTriadManip', args, kwargs)

    def addDirectionManip(self, *args, **kwargs):
        return _dispatch(self, 'addDirectionManip', args, kwargs)

    def addDistanceManip(self, *args, **kwargs):
        return _dispatch(self, 'addDistanceManip', args, kwargs)

    def addPointOnCurveManip(self, *args, **kwargs):
        return _dispatch(self, 'addPointOnCurveManip', args, kwargs)

    def addPointOnSurfaceManip(self, *args, **kwargs):
        return _dispatch(self, 'addPointOnSurfaceManip', args, kwargs)

    def addDiscManip(self, *args, **kwargs):
        return _dispatch(self, 'addDiscManip', args, kwargs)

    def addCircleSweepManip(self, *args, **kwargs):
        return _dispatch(self, 'addCircleSweepManip', args, kwargs)

    def addToggleManip(self, *args, **kwargs):
        return _dispatch(self, 'addToggleManip', args, kwargs)

    def addStateManip(self, *args, **kwargs):
        return _dispatch(self, 'addStateManip', args, kwargs)

    def addCurveSegmentManip(self, *args, **kwargs):
        return _dispatch(self, 'addCurveSegmentManip', args, kwargs)

    def addRotateManip(self, *args, **kwargs):
        return _dispatch(self, 'addRotateManip', args, kwargs)

    def addScaleManip(self, *args, **kwargs):
        return _dispatch(self, 'addScaleManip', args, kwargs)

    def addMPxManipulatorNode(self, *args, **kwargs):
        return _dispatch(self, 'addMPxManipulatorNode', args, kwargs)

    def isManipActive(self, *args, **kwargs):
        return _dispatch(self, 'isManipActive', args, kwargs)

    def finishAddingManips(self, *args, **kwargs):
        return _dispatch(self, 'finishAddingManips', args, kwargs)

    def plugToManipConversion(self, *args, **kwargs):
        return _dispatch(self, 'plugToManipConversion', args, kwargs)

    def manipToPlugConversion(self, *args, **kwargs):
        return _dispatch(self, 'manipToPlugConversion', args, kwargs)

    def addPlugToManipConversion(self, *args, **kwargs):
        return _dispatch(self, 'addPlugToManipConversion', args, kwargs)

    def addManipToPlugConversion(self, *args, **kwargs):
        return _dispatch(self, 'addManipToPlugConversion', args, kwargs)

    def addPlugToInViewEditor(self, *args, **kwargs):
        return _dispatch(self, 'addPlugToInViewEditor', args, kwargs)

    def addPlugToManipConversionCallback(self, *args, **kwargs):
        return _dispatch(self, 'addPlugToManipConversionCallback', args, kwargs)

    def addManipToPlugConversionCallback(self, *args, **kwargs):
        return _dispatch(self, 'addManipToPlugConversionCallback', args, kwargs)

    def getConverterManipValue(self, *args, **kwargs):
        return _dispatch(self, 'getConverterManipValue', args, kwargs)

    def getConverterPlugValue(self, *args, **kwargs):
        return _dispatch(self, 'getConverterPlugValue', args, kwargs)

    def doPress(self, *args, **kwargs):
        return _dispatch(self, 'doPress', args, kwargs)

    def doDrag(self, *args, **kwargs):
        return _dispatch(self, 'doDrag', args, kwargs)

    def doRelease(self, *args, **kwargs):
        return _dispatch(self, 'doRelease', args, kwargs)

    def thisMObject(self, *args, **kwargs):
        return _dispatch(self, 'thisMObject', args, kwargs)

    @staticmethod
    def initialize(*args, **kwargs):
        return _static('MPxManipContainer', 'initialize', args, kwargs)

    @staticmethod
    def newManipulator(*args, **kwargs):
        return _static('MPxManipContainer', 'newManipulator', args, kwargs)

    @staticmethod
    def addToManipConnectTable(*args, **kwargs):
        return _static('MPxManipContainer', 'addToManipConnectTable', args, kwargs)

    @staticmethod
    def removeFromManipConnectTable(*args, **kwargs):
        return _static('MPxManipContainer', 'removeFromManipConnectTable', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxManipulatorNode(_UIBase):
    """MPxManipulatorNode: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def connectToDependNode(self, *args, **kwargs):
        return _dispatch(self, 'connectToDependNode', args, kwargs)

    def preDrawUI(self, *args, **kwargs):
        return _dispatch(self, 'preDrawUI', args, kwargs)

    def drawUI(self, *args, **kwargs):
        return _dispatch(self, 'drawUI', args, kwargs)

    def draw(self, *args, **kwargs):
        return _dispatch(self, 'draw', args, kwargs)

    def doPress(self, *args, **kwargs):
        return _dispatch(self, 'doPress', args, kwargs)

    def doDrag(self, *args, **kwargs):
        return _dispatch(self, 'doDrag', args, kwargs)

    def doRelease(self, *args, **kwargs):
        return _dispatch(self, 'doRelease', args, kwargs)

    def doMove(self, *args, **kwargs):
        return _dispatch(self, 'doMove', args, kwargs)

    def finishAddingManips(self, *args, **kwargs):
        return _dispatch(self, 'finishAddingManips', args, kwargs)

    def colorAndName(self, *args, **kwargs):
        return _dispatch(self, 'colorAndName', args, kwargs)

    def shouldDrawHandleAsSelected(self, *args, **kwargs):
        return _dispatch(self, 'shouldDrawHandleAsSelected', args, kwargs)

    def setHandleColor(self, *args, **kwargs):
        return _dispatch(self, 'setHandleColor', args, kwargs)

    def glFirstHandle(self, *args, **kwargs):
        return _dispatch(self, 'glFirstHandle', args, kwargs)

    def glActiveName(self, *args, **kwargs):
        return _dispatch(self, 'glActiveName', args, kwargs)

    def mouseRay(self, *args, **kwargs):
        return _dispatch(self, 'mouseRay', args, kwargs)

    def mouseRayWorld(self, *args, **kwargs):
        return _dispatch(self, 'mouseRayWorld', args, kwargs)

    def mousePosition(self, *args, **kwargs):
        return _dispatch(self, 'mousePosition', args, kwargs)

    def mouseDown(self, *args, **kwargs):
        return _dispatch(self, 'mouseDown', args, kwargs)

    def mouseUp(self, *args, **kwargs):
        return _dispatch(self, 'mouseUp', args, kwargs)

    def registerForMouseMove(self, *args, **kwargs):
        return _dispatch(self, 'registerForMouseMove', args, kwargs)

    def deregisterForMouseMove(self, *args, **kwargs):
        return _dispatch(self, 'deregisterForMouseMove', args, kwargs)

    def addDoubleValue(self, *args, **kwargs):
        return _dispatch(self, 'addDoubleValue', args, kwargs)

    def addPointValue(self, *args, **kwargs):
        return _dispatch(self, 'addPointValue', args, kwargs)

    def addVectorValue(self, *args, **kwargs):
        return _dispatch(self, 'addVectorValue', args, kwargs)

    def setDoubleValue(self, *args, **kwargs):
        return _dispatch(self, 'setDoubleValue', args, kwargs)

    def setPointValue(self, *args, **kwargs):
        return _dispatch(self, 'setPointValue', args, kwargs)

    def setVectorValue(self, *args, **kwargs):
        return _dispatch(self, 'setVectorValue', args, kwargs)

    def getDoubleValue(self, *args, **kwargs):
        return _dispatch(self, 'getDoubleValue', args, kwargs)

    def getPointValue(self, *args, **kwargs):
        return _dispatch(self, 'getPointValue', args, kwargs)

    def getVectorValue(self, *args, **kwargs):
        return _dispatch(self, 'getVectorValue', args, kwargs)

    def connectPlugToValue(self, *args, **kwargs):
        return _dispatch(self, 'connectPlugToValue', args, kwargs)

    def addDependentPlug(self, *args, **kwargs):
        return _dispatch(self, 'addDependentPlug', args, kwargs)

    def dependentPlugsReset(self, *args, **kwargs):
        return _dispatch(self, 'dependentPlugsReset', args, kwargs)

    def mainColor(self, *args, **kwargs):
        return _dispatch(self, 'mainColor', args, kwargs)

    def xColor(self, *args, **kwargs):
        return _dispatch(self, 'xColor', args, kwargs)

    def yColor(self, *args, **kwargs):
        return _dispatch(self, 'yColor', args, kwargs)

    def zColor(self, *args, **kwargs):
        return _dispatch(self, 'zColor', args, kwargs)

    def prevColor(self, *args, **kwargs):
        return _dispatch(self, 'prevColor', args, kwargs)

    def lineColor(self, *args, **kwargs):
        return _dispatch(self, 'lineColor', args, kwargs)

    def dimmedColor(self, *args, **kwargs):
        return _dispatch(self, 'dimmedColor', args, kwargs)

    def selectedColor(self, *args, **kwargs):
        return _dispatch(self, 'selectedColor', args, kwargs)

    def labelColor(self, *args, **kwargs):
        return _dispatch(self, 'labelColor', args, kwargs)

    def labelBackgroundColor(self, *args, **kwargs):
        return _dispatch(self, 'labelBackgroundColor', args, kwargs)

    @staticmethod
    def newManipulator(*args, **kwargs):
        return _static('MPxManipulatorNode', 'newManipulator', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxMidiInputDevice(_UIBase):
    """MPxMidiInputDevice: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def openDevice(self, *args, **kwargs):
        return _dispatch(self, 'openDevice', args, kwargs)

    def closeDevice(self, *args, **kwargs):
        return _dispatch(self, 'closeDevice', args, kwargs)

    def nameAxes(self, *args, **kwargs):
        return _dispatch(self, 'nameAxes', args, kwargs)

    def nameButtons(self, *args, **kwargs):
        return _dispatch(self, 'nameButtons', args, kwargs)

    def deviceState(self, *args, **kwargs):
        return _dispatch(self, 'deviceState', args, kwargs)

    def sendMessage(self, *args, **kwargs):
        return _dispatch(self, 'sendMessage', args, kwargs)

    def getMessage(self, *args, **kwargs):
        return _dispatch(self, 'getMessage', args, kwargs)

    def doButtonEvents(self, *args, **kwargs):
        return _dispatch(self, 'doButtonEvents', args, kwargs)

    def doMovementEvents(self, *args, **kwargs):
        return _dispatch(self, 'doMovementEvents', args, kwargs)

    def setNamedButton(self, *args, **kwargs):
        return _dispatch(self, 'setNamedButton', args, kwargs)

    def addChannel(self, *args, **kwargs):
        return _dispatch(self, 'addChannel', args, kwargs)

    def setDegreesOfFreedom(self, *args, **kwargs):
        return _dispatch(self, 'setDegreesOfFreedom', args, kwargs)

    def setNumberOfButtons(self, *args, **kwargs):
        return _dispatch(self, 'setNumberOfButtons', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxModelEditorCommand(_UIBase):
    """MPxModelEditorCommand: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def doEditFlags(self, *args, **kwargs):
        return _dispatch(self, 'doEditFlags', args, kwargs)

    def doQueryFlags(self, *args, **kwargs):
        return _dispatch(self, 'doQueryFlags', args, kwargs)

    def appendSyntax(self, *args, **kwargs):
        return _dispatch(self, 'appendSyntax', args, kwargs)

    def skipFlagForCreate(self, *args, **kwargs):
        return _dispatch(self, 'skipFlagForCreate', args, kwargs)

    def setResult(self, *args, **kwargs):
        return _dispatch(self, 'setResult', args, kwargs)

    def editorCommandName(self, *args, **kwargs):
        return _dispatch(self, 'editorCommandName', args, kwargs)

    def editorMenuScriptName(self, *args, **kwargs):
        return _dispatch(self, 'editorMenuScriptName', args, kwargs)

    def makeModelView(self, *args, **kwargs):
        return _dispatch(self, 'makeModelView', args, kwargs)

    def modelView(self, *args, **kwargs):
        return _dispatch(self, 'modelView', args, kwargs)

    def syntax(self, *args, **kwargs):
        return _dispatch(self, 'syntax', args, kwargs)

    def parser(self, *args, **kwargs):
        return _dispatch(self, 'parser', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxPolyTweakUVInteractiveCommand(_UIBase):
    """MPxPolyTweakUVInteractiveCommand: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def setUVs(self, *args, **kwargs):
        return _dispatch(self, 'setUVs', args, kwargs)

    def isUndoable(self, *args, **kwargs):
        return _dispatch(self, 'isUndoable', args, kwargs)

    def doIt(self, *args, **kwargs):
        return _dispatch(self, 'doIt', args, kwargs)

    def cancel(self, *args, **kwargs):
        return _dispatch(self, 'cancel', args, kwargs)

    def finalize(self, *args, **kwargs):
        return _dispatch(self, 'finalize', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxSelectionContext(_UIBase):
    """MPxSelectionContext: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def doPress(self, *args, **kwargs):
        return _dispatch(self, 'doPress', args, kwargs)

    def doRelease(self, *args, **kwargs):
        return _dispatch(self, 'doRelease', args, kwargs)

    def doDrag(self, *args, **kwargs):
        return _dispatch(self, 'doDrag', args, kwargs)

    def doHold(self, *args, **kwargs):
        return _dispatch(self, 'doHold', args, kwargs)

    def helpStateHasChanged(self, *args, **kwargs):
        return _dispatch(self, 'helpStateHasChanged', args, kwargs)

    def addManipulator(self, *args, **kwargs):
        return _dispatch(self, 'addManipulator', args, kwargs)

    def deleteManipulators(self, *args, **kwargs):
        return _dispatch(self, 'deleteManipulators', args, kwargs)

    def setAllowPreSelectHilight(self, *args, **kwargs):
        return _dispatch(self, 'setAllowPreSelectHilight', args, kwargs)

    def setAllowSoftSelect(self, *args, **kwargs):
        return _dispatch(self, 'setAllowSoftSelect', args, kwargs)

    def setAllowSymmetry(self, *args, **kwargs):
        return _dispatch(self, 'setAllowSymmetry', args, kwargs)

    def setAllowDoubleClickAction(self, *args, **kwargs):
        return _dispatch(self, 'setAllowDoubleClickAction', args, kwargs)

    def setImage(self, *args, **kwargs):
        return _dispatch(self, 'setImage', args, kwargs)

    def image(self, *args, **kwargs):
        return _dispatch(self, 'image', args, kwargs)

    def getImage(self, *args, **kwargs):
        return _dispatch(self, 'getImage', args, kwargs)

    def abortAction(self, *args, **kwargs):
        return _dispatch(self, 'abortAction', args, kwargs)

    def processNumericalInput(self, *args, **kwargs):
        return _dispatch(self, 'processNumericalInput', args, kwargs)

    def feedbackNumericalInput(self, *args, **kwargs):
        return _dispatch(self, 'feedbackNumericalInput', args, kwargs)

    def argTypeNumericalInput(self, *args, **kwargs):
        return _dispatch(self, 'argTypeNumericalInput', args, kwargs)

    def isSelecting(self, *args, **kwargs):
        return _dispatch(self, 'isSelecting', args, kwargs)

    def startPoint(self, *args, **kwargs):
        return _dispatch(self, 'startPoint', args, kwargs)

    def lastDragPoint(self, *args, **kwargs):
        return _dispatch(self, 'lastDragPoint', args, kwargs)

    def newToolCommand(self, *args, **kwargs):
        return _dispatch(self, 'newToolCommand', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxSurfaceShapeUI(_UIBase):
    """MPxSurfaceShapeUI: the OpenMayaUI class from the reference manifest."""
    kSelectMeshUVs = 0
    kSelectMeshVerts = 1
    kSelectMeshFaces = 2
    kSelectMeshEdges = 3

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def getDrawData(self, *args, **kwargs):
        return _dispatch(self, 'getDrawData', args, kwargs)

    def getDrawRequests(self, *args, **kwargs):
        return _dispatch(self, 'getDrawRequests', args, kwargs)

    def draw(self, *args, **kwargs):
        return _dispatch(self, 'draw', args, kwargs)

    def select(self, *args, **kwargs):
        return _dispatch(self, 'select', args, kwargs)

    def snap(self, *args, **kwargs):
        return _dispatch(self, 'snap', args, kwargs)

    def canDrawUV(self, *args, **kwargs):
        return _dispatch(self, 'canDrawUV', args, kwargs)

    def drawUV(self, *args, **kwargs):
        return _dispatch(self, 'drawUV', args, kwargs)

    def selectUV(self, *args, **kwargs):
        return _dispatch(self, 'selectUV', args, kwargs)

    def surfaceShape(self, *args, **kwargs):
        return _dispatch(self, 'surfaceShape', args, kwargs)

    def material(self, *args, **kwargs):
        return _dispatch(self, 'material', args, kwargs)

    def materials(self, *args, **kwargs):
        return _dispatch(self, 'materials', args, kwargs)

    @staticmethod
    def surfaceShapeUI(*args, **kwargs):
        return _static('MPxSurfaceShapeUI', 'surfaceShapeUI', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxTexContext(_UIBase):
    """MPxTexContext: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def doPress(self, *args, **kwargs):
        return _dispatch(self, 'doPress', args, kwargs)

    def doRelease(self, *args, **kwargs):
        return _dispatch(self, 'doRelease', args, kwargs)

    def doDrag(self, *args, **kwargs):
        return _dispatch(self, 'doDrag', args, kwargs)

    def doPtrMoved(self, *args, **kwargs):
        return _dispatch(self, 'doPtrMoved', args, kwargs)

    def viewToPort(self, *args, **kwargs):
        return _dispatch(self, 'viewToPort', args, kwargs)

    def portToView(self, *args, **kwargs):
        return _dispatch(self, 'portToView', args, kwargs)

    def viewRect(self, *args, **kwargs):
        return _dispatch(self, 'viewRect', args, kwargs)

    def portSize(self, *args, **kwargs):
        return _dispatch(self, 'portSize', args, kwargs)

    def newToolCommand(self, *args, **kwargs):
        return _dispatch(self, 'newToolCommand', args, kwargs)

    @staticmethod
    def getMarqueeSelection(*args, **kwargs):
        return _static('MPxTexContext', 'getMarqueeSelection', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxThreadedDeviceNode(_UIBase):
    """MPxThreadedDeviceNode: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def type(self, *args, **kwargs):
        return _dispatch(self, 'type', args, kwargs)

    def threadHandler(self, *args, **kwargs):
        return _dispatch(self, 'threadHandler', args, kwargs)

    def threadShutdownHandler(self, *args, **kwargs):
        return _dispatch(self, 'threadShutdownHandler', args, kwargs)

    def isLive(self, *args, **kwargs):
        return _dispatch(self, 'isLive', args, kwargs)

    def isDone(self, *args, **kwargs):
        return _dispatch(self, 'isDone', args, kwargs)

    def setDone(self, *args, **kwargs):
        return _dispatch(self, 'setDone', args, kwargs)

    def beginThreadLoop(self, *args, **kwargs):
        return _dispatch(self, 'beginThreadLoop', args, kwargs)

    def endThreadLoop(self, *args, **kwargs):
        return _dispatch(self, 'endThreadLoop', args, kwargs)

    def createMemoryPools(self, *args, **kwargs):
        return _dispatch(self, 'createMemoryPools', args, kwargs)

    def destroyMemoryPools(self, *args, **kwargs):
        return _dispatch(self, 'destroyMemoryPools', args, kwargs)

    def acquireDataStorage(self, *args, **kwargs):
        return _dispatch(self, 'acquireDataStorage', args, kwargs)

    def pushThreadData(self, *args, **kwargs):
        return _dispatch(self, 'pushThreadData', args, kwargs)

    def popThreadData(self, *args, **kwargs):
        return _dispatch(self, 'popThreadData', args, kwargs)

    def threadDataCount(self, *args, **kwargs):
        return _dispatch(self, 'threadDataCount', args, kwargs)

    def releaseDataStorage(self, *args, **kwargs):
        return _dispatch(self, 'releaseDataStorage', args, kwargs)

    def setRefreshOutputAttributes(self, *args, **kwargs):
        return _dispatch(self, 'setRefreshOutputAttributes', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxToolCommand(_UIBase):
    """MPxToolCommand: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def doIt(self, *args, **kwargs):
        return _dispatch(self, 'doIt', args, kwargs)

    def cancel(self, *args, **kwargs):
        return _dispatch(self, 'cancel', args, kwargs)

    def finalize(self, *args, **kwargs):
        return _dispatch(self, 'finalize', args, kwargs)

    def doFinalize(self, *args, **kwargs):
        return _dispatch(self, 'doFinalize', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxUIControl(_UIBase):
    """MPxUIControl: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MPxUITableControl(_UIBase):
    """MPxUITableControl: the OpenMayaUI class from the reference manifest."""
    kNoLabel = 0
    kRowLabel = 1
    kColumnLabel = 2
    kAllLabels = 3

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def redrawLabels(self, *args, **kwargs):
        return _dispatch(self, 'redrawLabels', args, kwargs)

    def redrawCells(self, *args, **kwargs):
        return _dispatch(self, 'redrawCells', args, kwargs)

    def addToSelection(self, *args, **kwargs):
        return _dispatch(self, 'addToSelection', args, kwargs)

    def removeFromSelection(self, *args, **kwargs):
        return _dispatch(self, 'removeFromSelection', args, kwargs)

    def clearSelection(self, *args, **kwargs):
        return _dispatch(self, 'clearSelection', args, kwargs)

    def setSelection(self, *args, **kwargs):
        return _dispatch(self, 'setSelection', args, kwargs)

    def setNumberOfRows(self, *args, **kwargs):
        return _dispatch(self, 'setNumberOfRows', args, kwargs)

    def numberOfRows(self, *args, **kwargs):
        return _dispatch(self, 'numberOfRows', args, kwargs)

    def setNumberOfColumns(self, *args, **kwargs):
        return _dispatch(self, 'setNumberOfColumns', args, kwargs)

    def numberOfColumns(self, *args, **kwargs):
        return _dispatch(self, 'numberOfColumns', args, kwargs)

    def suspendUpdates(self, *args, **kwargs):
        return _dispatch(self, 'suspendUpdates', args, kwargs)

    def isSelected(self, *args, **kwargs):
        return _dispatch(self, 'isSelected', args, kwargs)

    def collapseOrExpandRow(self, *args, **kwargs):
        return _dispatch(self, 'collapseOrExpandRow', args, kwargs)

    def cellString(self, *args, **kwargs):
        return _dispatch(self, 'cellString', args, kwargs)

    def labelString(self, *args, **kwargs):
        return _dispatch(self, 'labelString', args, kwargs)

    def getCell(self, *args, **kwargs):
        return _dispatch(self, 'getCell', args, kwargs)

    def getLabel(self, *args, **kwargs):
        return _dispatch(self, 'getLabel', args, kwargs)

    def allowEdit(self, *args, **kwargs):
        return _dispatch(self, 'allowEdit', args, kwargs)

    def allowSelection(self, *args, **kwargs):
        return _dispatch(self, 'allowSelection', args, kwargs)

    def getCellColor(self, *args, **kwargs):
        return _dispatch(self, 'getCellColor', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MQtUtil(_UIBase):
    """MQtUtil: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    @staticmethod
    def findControl(*args, **kwargs):
        return _static('MQtUtil', 'findControl', args, kwargs)

    @staticmethod
    def findLayout(*args, **kwargs):
        return _static('MQtUtil', 'findLayout', args, kwargs)

    @staticmethod
    def findMenuItem(*args, **kwargs):
        return _static('MQtUtil', 'findMenuItem', args, kwargs)

    @staticmethod
    def findWindow(*args, **kwargs):
        return _static('MQtUtil', 'findWindow', args, kwargs)

    @staticmethod
    def fullName(*args, **kwargs):
        return _static('MQtUtil', 'fullName', args, kwargs)

    @staticmethod
    def getCurrentParent(*args, **kwargs):
        return _static('MQtUtil', 'getCurrentParent', args, kwargs)

    @staticmethod
    def createPixmap(*args, **kwargs):
        return _static('MQtUtil', 'createPixmap', args, kwargs)

    @staticmethod
    def createCursor(*args, **kwargs):
        return _static('MQtUtil', 'createCursor', args, kwargs)

    @staticmethod
    def createIcon(*args, **kwargs):
        return _static('MQtUtil', 'createIcon', args, kwargs)

    @staticmethod
    def getLayoutChildren(*args, **kwargs):
        return _static('MQtUtil', 'getLayoutChildren', args, kwargs)

    @staticmethod
    def getParent(*args, **kwargs):
        return _static('MQtUtil', 'getParent', args, kwargs)

    @staticmethod
    def addWidgetToMayaLayout(*args, **kwargs):
        return _static('MQtUtil', 'addWidgetToMayaLayout', args, kwargs)

    @staticmethod
    def registerUIType(*args, **kwargs):
        return _static('MQtUtil', 'registerUIType', args, kwargs)

    @staticmethod
    def deregisterUIType(*args, **kwargs):
        return _static('MQtUtil', 'deregisterUIType', args, kwargs)

    @staticmethod
    def mainWindow(*args, **kwargs):
        return _static('MQtUtil', 'mainWindow', args, kwargs)

    @staticmethod
    def resourceGLContext(*args, **kwargs):
        return _static('MQtUtil', 'resourceGLContext', args, kwargs)

    @staticmethod
    def nativeWindow(*args, **kwargs):
        return _static('MQtUtil', 'nativeWindow', args, kwargs)

    @staticmethod
    def toMString(*args, **kwargs):
        return _static('MQtUtil', 'toMString', args, kwargs)

    @staticmethod
    def toQString(*args, **kwargs):
        return _static('MQtUtil', 'toQString', args, kwargs)

    @staticmethod
    def dpiScale(*args, **kwargs):
        return _static('MQtUtil', 'dpiScale', args, kwargs)

    @staticmethod
    def newClocaleValidator(*args, **kwargs):
        return _static('MQtUtil', 'newClocaleValidator', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MSelectInfo(_UIBase):
    """MSelectInfo: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def view(self, *args, **kwargs):
        return _dispatch(self, 'view', args, kwargs)

    def singleSelection(self, *args, **kwargs):
        return _dispatch(self, 'singleSelection', args, kwargs)

    def selectClosest(self, *args, **kwargs):
        return _dispatch(self, 'selectClosest', args, kwargs)

    def selectable(self, *args, **kwargs):
        return _dispatch(self, 'selectable', args, kwargs)

    def selectableComponent(self, *args, **kwargs):
        return _dispatch(self, 'selectableComponent', args, kwargs)

    def selectRect(self, *args, **kwargs):
        return _dispatch(self, 'selectRect', args, kwargs)

    def isRay(self, *args, **kwargs):
        return _dispatch(self, 'isRay', args, kwargs)

    def getAlignmentMatrix(self, *args, **kwargs):
        return _dispatch(self, 'getAlignmentMatrix', args, kwargs)

    def getLocalRay(self, *args, **kwargs):
        return _dispatch(self, 'getLocalRay', args, kwargs)

    def selectForHilite(self, *args, **kwargs):
        return _dispatch(self, 'selectForHilite', args, kwargs)

    def selectOnHilitedOnly(self, *args, **kwargs):
        return _dispatch(self, 'selectOnHilitedOnly', args, kwargs)

    def highestPriority(self, *args, **kwargs):
        return _dispatch(self, 'highestPriority', args, kwargs)

    def setHighestPriority(self, *args, **kwargs):
        return _dispatch(self, 'setHighestPriority', args, kwargs)

    def addSelection(self, *args, **kwargs):
        return _dispatch(self, 'addSelection', args, kwargs)

    def setSnapPoint(self, *args, **kwargs):
        return _dispatch(self, 'setSnapPoint', args, kwargs)

    def selectPath(self, *args, **kwargs):
        return _dispatch(self, 'selectPath', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MTemplateContextCommand(_UIBase):
    """MTemplateContextCommand: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def MTemplateContextCommand(self, *args, **kwargs):
        return _dispatch(self, 'MTemplateContextCommand', args, kwargs)

    def makeObj(self, *args, **kwargs):
        return _dispatch(self, 'makeObj', args, kwargs)

    @staticmethod
    def creator(*args, **kwargs):
        return _static('MTemplateContextCommand', 'creator', args, kwargs)

    @staticmethod
    def registerContextCommand(*args, **kwargs):
        return _static('MTemplateContextCommand', 'registerContextCommand', args, kwargs)

    @staticmethod
    def deregisterContextCommand(*args, **kwargs):
        return _static('MTemplateContextCommand', 'deregisterContextCommand', args, kwargs)


class MTemplateSelectionContext(_UIBase):
    """MTemplateSelectionContext: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def MTemplateSelectionContext(self, *args, **kwargs):
        return _dispatch(self, 'MTemplateSelectionContext', args, kwargs)

    def toolOnSetup(self, *args, **kwargs):
        return _dispatch(self, 'toolOnSetup', args, kwargs)

    def toolOffCleanup(self, *args, **kwargs):
        return _dispatch(self, 'toolOffCleanup', args, kwargs)

    def namesOfAttributes(self, *args, **kwargs):
        return _dispatch(self, 'namesOfAttributes', args, kwargs)

    def setInitialState(self, *args, **kwargs):
        return _dispatch(self, 'setInitialState', args, kwargs)

    def validGeometrySelected(self, *args, **kwargs):
        return _dispatch(self, 'validGeometrySelected', args, kwargs)

    @staticmethod
    def updateManipulators(*args, **kwargs):
        return _static('MTemplateSelectionContext', 'updateManipulators', args, kwargs)


class MTextureEditorDrawInfo(_UIBase):
    """MTextureEditorDrawInfo: the OpenMayaUI class from the reference manifest."""
    kDrawFunctionFirst = 1
    kDrawWireframe = 1
    kDrawEverything = 2
    kDrawVertexForSelect = 3
    kDrawEdgeForSelect = 4
    kDrawFacetForSelect = 5
    kDrawUVForSelect = 6
    kDrawFunctionLast = 6

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    def drawingFunction(self, *args, **kwargs):
        return _dispatch(self, 'drawingFunction', args, kwargs)

    def setDrawingFunction(self, *args, **kwargs):
        return _dispatch(self, 'setDrawingFunction', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MToolsInfo(_UIBase):
    """MToolsInfo: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    @staticmethod
    def setDirtyFlag(*args, **kwargs):
        return _static('MToolsInfo', 'setDirtyFlag', args, kwargs)

    @staticmethod
    def resetDirtyFlag(*args, **kwargs):
        return _static('MToolsInfo', 'resetDirtyFlag', args, kwargs)

    @staticmethod
    def isDirty(*args, **kwargs):
        return _static('MToolsInfo', 'isDirty', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__


class MUiMessage(_UIBase):
    """MUiMessage: the OpenMayaUI class from the reference manifest."""

    def __init__(self, *args, **kwargs):
        _UIBase.__init__(self, *args, **kwargs)

    @staticmethod
    def addUiDeletedCallback(*args, **kwargs):
        return _static('MUiMessage', 'addUiDeletedCallback', args, kwargs)

    @staticmethod
    def addCameraChangedCallback(*args, **kwargs):
        return _static('MUiMessage', 'addCameraChangedCallback', args, kwargs)

    @staticmethod
    def add3dViewDestroyMsgCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewDestroyMsgCallback', args, kwargs)

    @staticmethod
    def add3dViewPreRenderMsgCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewPreRenderMsgCallback', args, kwargs)

    @staticmethod
    def add3dViewPostRenderMsgCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewPostRenderMsgCallback', args, kwargs)

    @staticmethod
    def add3dViewPreMultipleDrawPassMsgCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewPreMultipleDrawPassMsgCallback', args, kwargs)

    @staticmethod
    def add3dViewPostMultipleDrawPassMsgCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewPostMultipleDrawPassMsgCallback', args, kwargs)

    @staticmethod
    def add3dViewRendererChangedCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewRendererChangedCallback', args, kwargs)

    @staticmethod
    def add3dViewRenderOverrideChangedCallback(*args, **kwargs):
        return _static('MUiMessage', 'add3dViewRenderOverrideChangedCallback', args, kwargs)

    @classmethod
    def className(cls):
        return cls.__name__



# What each manipulation function set, proxy or command stands for in MFn.
_TYPE_OF.update({
    "MFnCircleSweepManip": _om.MFn.kCircleSweepManip,
    "MFnCurveSegmentManip": _om.MFn.kCurveSegmentManip,
    "MFnDirectionManip": _om.MFn.kDirectionManip,
    "MFnDiscManip": _om.MFn.kDiscManip,
    "MFnDistanceManip": _om.MFn.kDistanceManip,
    "MFnFreePointTriadManip": _om.MFn.kFreePointTriadManip,
    "MFnManip3D": _om.MFn.kManipulator3D,
    "MFnPointOnCurveManip": _om.MFn.kPointOnCurveManip,
    "MFnPointOnSurfaceManip": _om.MFn.kPointOnSurfaceManip,
    "MFnRotateManip": _om.MFn.kRotateManip,
    "MFnScaleManip": _om.MFn.kScaleManip,
    "MFnStateManip": _om.MFn.kStateManip,
    "MFnToggleManip": _om.MFn.kToggleManip,
    # These are MPxNode::Type values, not MFn::Type names.
    "MPxLocatorNode": 1,
    "MPxHwShaderNode": 10,
    "MPxHardwareShader": 9,
    "MPxClientDeviceNode": 20,
    "MPxThreadedDeviceNode": 21,
})

# The two class templates keep the reference's concrete names in Python.
MTemplateContextCommand._TEMPLATE = "ContextCommandName, ContextCommandClass, ContextClass"
MTemplateSelectionContext._TEMPLATE = "ContextNameString, ContextClass, NodeType, ManipulatorClass, ManipulatorNodeName"


# ---------------------------------------------------------------------------------------------------------------------
# The view, Qt lookup and progress window use the application's own state; the rest of the classes above keep their
# own state through _dispatch. A class is complete here only when these calls have behaviour, not just a name.


def _model_panel(self):
    panels = _cmds().getPanel(type="modelPanel") or []
    focused = _cmds().getPanel(withFocus=True)
    if focused in panels:
        return focused
    return panels[0] if panels else None


M3dView._panel = _model_panel
M3dView._fixed = None


def _view_panel(self):
    fixed = getattr(self, "_fixed", None)
    return fixed or _model_panel(self)


M3dView._panel = _view_panel


def _m3dview_active(*args):
    return M3dView()


M3dView.active3dView = staticmethod(_m3dview_active)


def _m3dview_count():
    return len(_cmds().getPanel(type="modelPanel") or [])


M3dView.numberOf3dViews = staticmethod(_m3dview_count)


def _m3dview_at(index, out=None):
    panels = _cmds().getPanel(type="modelPanel") or []
    if not isinstance(index, int) or not 0 <= index < len(panels):
        _fail("(kInvalidParameter): No view at that index")
    view = M3dView()
    view._fixed = panels[index]
    if out is not None:
        out._fixed = view._fixed
        return _status()
    return view


M3dView.get3dView = staticmethod(_m3dview_at)


def _m3dview_from_panel(name, out=None):
    view = M3dView()
    view._fixed = str(name) if name else None
    if out is not None:
        out._fixed = view._fixed
        return _status()
    return view


M3dView.getM3dViewFromModelPanel = staticmethod(_m3dview_from_panel)
M3dView.getM3dViewFromModelEditor = staticmethod(_m3dview_from_panel)


def _panel_size(panel, flag):
    if not panel:
        return 0
    try:
        return int(_cmds().control(panel, query=True, **{flag: True}))
    except Exception:
        return 0


def _m3dview_width(self, *args):
    value = _panel_size(self._panel(), "width")
    if args:
        _fill(args[0], value)
        return _status()
    return value


def _m3dview_height(self, *args):
    value = _panel_size(self._panel(), "height")
    if args:
        _fill(args[0], value)
        return _status()
    return value


M3dView.portWidth = _m3dview_width
M3dView.portHeight = _m3dview_height
M3dView.playblastPortWidth = _m3dview_width
M3dView.playblastPortHeight = _m3dview_height


def _m3dview_widget(self, *args):
    panel = self._panel()
    return _find(panel) if panel else None


M3dView.widget = _m3dview_widget


def _m3dview_refresh(self, *args, **kwargs):
    _cmds().refresh()
    return _status()


M3dView.refresh = _m3dview_refresh
M3dView.scheduleRefresh = _m3dview_refresh
M3dView.scheduleRefreshAllViews = staticmethod(lambda *args: _status())


def _m3dview_camera(self, *args):
    panel = self._panel()
    if not panel:
        return _om.MDagPath()
    camera = _cmds().modelPanel(panel, query=True, camera=True)
    selection = _om.MSelectionList()
    selection.add(camera)
    path = selection.getDagPath(0)
    if path.hasFn(_om.MFn.kTransform):
        try:
            path.extendToShape()
        except Exception:
            pass
    if args:
        _fill(args[0], path)
        return _status()
    return path


M3dView.getCamera = _m3dview_camera


def _m3dview_style(self, *args):
    if args:
        self._v["displayStyle"] = args[0]
        return _status()
    return self._v.get("displayStyle", M3dView.kGouraudShaded)


M3dView.displayStyle = _m3dview_style


def _m3dview_set_style(self, style, activeOnly=False):
    self._v["displayStyle"] = style
    self._v["shadeActiveOnly"] = bool(activeOnly)
    return _status()


M3dView.setDisplayStyle = _m3dview_set_style


def _m3dview_colour(kind, default):
    return staticmethod(lambda *args: default)


M3dView.templateColor = staticmethod(lambda *args: _om.MColor(0.5, 0.5, 0.5))
M3dView.backgroundColor = staticmethod(lambda *args: _om.MColor(0.2, 0.2, 0.2))
M3dView.backgroundColorTop = staticmethod(lambda *args: _om.MColor(0.3, 0.3, 0.3))
M3dView.backgroundColorBottom = staticmethod(lambda *args: _om.MColor(0.1, 0.1, 0.1))
M3dView.liveColor = staticmethod(lambda *args: _om.MColor(0.0, 0.5, 1.0))
M3dView.referenceLayerColor = staticmethod(lambda *args: _om.MColor(0.4, 0.4, 0.9))
M3dView.activeTemplateColor = staticmethod(lambda *args: _om.MColor(0.8, 0.8, 0.8))
M3dView.leadColor = staticmethod(lambda *args: _om.MColor(1.0, 1.0, 0.0))
M3dView.hiliteColor = staticmethod(lambda *args: _om.MColor(1.0, 1.0, 1.0))
M3dView.activeAffectedColor = staticmethod(lambda *args: _om.MColor(0.0, 1.0, 0.0))
M3dView.applicationShell = staticmethod(lambda *args: _aztek.main_window())
M3dView.isBackgroundGradient = staticmethod(lambda *args: False)


# Qt lookup keeps the legacy module's binding and pointer rules, and adds the reference's other lookups.
MQtUtil.mainWindow = staticmethod(lambda: _aztek.main_window() or None)
MQtUtil.findControl = staticmethod(lambda name, parent=None: _find(name))
MQtUtil.findLayout = staticmethod(lambda name, parent=None: _find(name))
MQtUtil.findWindow = staticmethod(lambda name: _find(name))
MQtUtil.findMenuItem = staticmethod(omui_find_menu_item if "omui_find_menu_item" in globals() else (lambda name: None))
MQtUtil.fullName = staticmethod(lambda pointer: _full_name(pointer))
MQtUtil.getCurrentParent = staticmethod(lambda: _current_parent())
MQtUtil.getParent = staticmethod(lambda pointer: _parent_of(pointer))
MQtUtil.dpiScale = staticmethod(lambda size: _dpi_scale(size))
MQtUtil.toMString = staticmethod(lambda value: _om.MString(str(value)))
MQtUtil.toQString = staticmethod(lambda value: _qt_string(value))
MQtUtil.nativeWindow = staticmethod(lambda control: _pointer(control))
MQtUtil.resourceGLContext = staticmethod(lambda: None)
MQtUtil.createPixmap = staticmethod(lambda name, autoScale=True: _qt_pixmap(name, autoScale))
MQtUtil.createCursor = staticmethod(lambda name, autoScale=True: _qt_cursor(name, autoScale))
MQtUtil.createIcon = staticmethod(lambda name, autoScale=True: _qt_icon(name, autoScale))
MQtUtil.getLayoutChildren = staticmethod(lambda layout: _layout_children(layout))
MQtUtil.addWidgetToMayaLayout = staticmethod(lambda control, layout, uiType="": _add_to_layout(control, layout, uiType))
MQtUtil.registerUIType = staticmethod(lambda className, creator, command: _register_ui_type(className, creator, command))
MQtUtil.deregisterUIType = staticmethod(lambda className: _deregister_ui_type(className))
MQtUtil.newClocaleValidator = staticmethod(lambda bottom, top, decimals, parent=None: _locale_validator(bottom, top, decimals, parent))
MQtUtil.className = classmethod(lambda cls: "MQtUtil")


def _full_name(pointer):
    widgets, shib = _binding()
    if widgets is None or not pointer:
        return _om.MString("")
    widget = shib.wrapInstance(int(pointer), widgets.QWidget)
    names = []
    while widget is not None:
        name = widget.property("azControl") or widget.objectName()
        if name:
            names.insert(0, name)
        widget = widget.parentWidget()
    return _om.MString("|".join(names))


def _current_parent():
    try:
        return _find(_cmds().setParent(query=True))
    except Exception:
        return None


def _parent_of(pointer):
    widgets, shib = _binding()
    if widgets is None or not pointer:
        return None
    return _pointer(shib.wrapInstance(int(pointer), widgets.QWidget).parentWidget())


def _dpi_scale(size):
    widgets, _ = _binding()
    app = widgets.QApplication.instance() if widgets else None
    if app is None:
        return size
    return size * app.primaryScreen().logicalDotsPerInch() / 96.0


def _qt_string(value):
    widgets, _ = _binding()
    if widgets is None:
        return str(value)
    from PySide6.QtCore import QString
    return QString(str(value))


def _qt_pixmap(name, autoScale=True):
    widgets, _ = _binding()
    if widgets is None:
        return None
    app = widgets.QApplication.instance()
    if app is None:
        return None
    from PySide6.QtGui import QPixmap
    return QPixmap(str(name))


def _qt_cursor(name, autoScale=True):
    widgets, _ = _binding()
    if widgets is None:
        return None
    from PySide6.QtGui import QCursor
    return QCursor(getattr(widgets.Qt, str(name), getattr(widgets.Qt, "ArrowCursor", 0)))


def _qt_icon(name, autoScale=True):
    widgets, _ = _binding()
    if widgets is None:
        return None
    from PySide6.QtGui import QIcon
    return QIcon(str(name))


def _layout_children(layout):
    widgets, shib = _binding()
    if widgets is None or layout is None:
        return []
    obj = shib.wrapInstance(int(layout), widgets.QWidget) if isinstance(layout, int) else layout
    return obj.findChildren(widgets.QWidget)


def _add_to_layout(control, layout, uiType=""):
    return _om.MString("")


_UI_TYPES = {}


def _register_ui_type(className, creator, command):
    _UI_TYPES[str(className)] = (creator, str(command))
    return True


def _deregister_ui_type(className):
    _UI_TYPES.pop(str(className), None)
    return True


def _locale_validator(bottom, top, decimals, parent=None):
    widgets, _ = _binding()
    if widgets is None:
        return None
    from PySide6.QtGui import QDoubleValidator
    v = QDoubleValidator(float(bottom), float(top), int(decimals))
    if parent is not None:
        v.setParent(parent)
    return v


# The progress window keeps one application-wide range and value, as the reference's window does.
class _ProgressState:
    min = 0
    max = 100
    value = 0
    title = "Maya"
    status = ""
    interruptable = False
    active = False
    reserved = False


MProgressWindow._state = _ProgressState


def _progress_reserve():
    _ProgressState.reserved = True
    return True


def _progress_start():
    _ProgressState.active = True
    return _status()


def _progress_end():
    _ProgressState.active = False
    return _status()


def _progress_range(low, high):
    _ProgressState.min = int(low)
    _ProgressState.max = int(high)
    _ProgressState.value = _ProgressState.min
    return _status()


def _progress_set_min(low):
    _ProgressState.min = int(low)
    return _status()


def _progress_set_max(high):
    _ProgressState.max = int(high)
    return _status()


def _progress_min(*args):
    if args:
        _fill(args[0], _ProgressState.min)
        return _status()
    return _ProgressState.min


def _progress_max(*args):
    if args:
        _fill(args[0], _ProgressState.max)
        return _status()
    return _ProgressState.max


def _progress_set(value):
    _ProgressState.value = int(value)
    return _status()


def _progress_advance(amount):
    _ProgressState.value += int(amount)
    return _status()


def _progress_get(*args):
    if args:
        _fill(args[0], _ProgressState.value)
        return _status()
    return _ProgressState.value


def _progress_title_set(value):
    _ProgressState.title = str(value)
    return _status()


def _progress_title(*args):
    if args:
        _fill(args[0], _om.MString(_ProgressState.title))
        return _status()
    return _om.MString(_ProgressState.title)


def _progress_status_set(value):
    _ProgressState.status = str(value)
    return _status()


def _progress_status(*args):
    if args:
        _fill(args[0], _om.MString(_ProgressState.status))
        return _status()
    return _om.MString(_ProgressState.status)


def _progress_interrupt_set(value):
    _ProgressState.interruptable = bool(value)
    return _status()


def _progress_interrupt(*args):
    if args:
        _fill(args[0], _ProgressState.interruptable)
        return _status()
    return _ProgressState.interruptable


def _progress_cancelled(*args):
    if args:
        _fill(args[0], False)
        return _status()
    return False


MProgressWindow.reserve = staticmethod(_progress_reserve)
MProgressWindow.startProgress = staticmethod(_progress_start)
MProgressWindow.endProgress = staticmethod(_progress_end)
MProgressWindow.setProgressRange = staticmethod(_progress_range)
MProgressWindow.setProgressMin = staticmethod(_progress_set_min)
MProgressWindow.setProgressMax = staticmethod(_progress_set_max)
MProgressWindow.progressMin = staticmethod(_progress_min)
MProgressWindow.progressMax = staticmethod(_progress_max)
MProgressWindow.setProgress = staticmethod(_progress_set)
MProgressWindow.advanceProgress = staticmethod(_progress_advance)
MProgressWindow.progress = staticmethod(_progress_get)
MProgressWindow.setTitle = staticmethod(_progress_title_set)
MProgressWindow.title = staticmethod(_progress_title)
MProgressWindow.setProgressStatus = staticmethod(_progress_status_set)
MProgressWindow.progressStatus = staticmethod(_progress_status)
MProgressWindow.setInterruptable = staticmethod(_progress_interrupt_set)
MProgressWindow.isInterruptable = staticmethod(_progress_interrupt)
MProgressWindow.isCancelled = staticmethod(_progress_cancelled)
MProgressWindow.className = classmethod(lambda cls: "MProgressWindow")


def _event_init(self, *args, **kwargs):
    _UIBase.__init__(self, *args, **kwargs)
    self._v.update({"position": (0, 0), "windowPosition": (0, 0), "mouseButton": MEvent.kLeftMouse,
                    "modifiers": 0, "modifierKeyRelease": False})


def _event_get_position(self, *args):
    value = self._v["position"]
    if args:
        _fill(args[0] if len(args) == 1 else args[:2], value)
        return _status()
    return value


def _event_set_position(self, x, y=None):
    self._v["position"] = (int(x), int(y if y is not None else 0))
    return _status()


def _event_get_window(self, *args):
    value = self._v["windowPosition"]
    if args:
        _fill(args[0] if len(args) == 1 else args[:2], value)
        return _status()
    return value


def _event_modifiers(self, *args):
    value = self._v["modifiers"]
    if args:
        _fill(args[0], value)
        return _status()
    return value


def _event_set_modifiers(self, value):
    self._v["modifiers"] = int(value)
    return _status()


def _event_button(self, *args):
    value = self._v["mouseButton"]
    if args:
        _fill(args[0], value)
        return _status()
    return value


def _event_release(self, *args):
    value = self._v["modifierKeyRelease"]
    if args:
        _fill(args[0], value)
        return _status()
    return value


MEvent.__init__ = _event_init
MEvent.getPosition = _event_get_position
MEvent.setPosition = _event_set_position
MEvent.getWindowPosition = _event_get_window
MEvent.mouseButton = _event_button
MEvent.isModifierKeyRelease = _event_release
MEvent.modifiers = _event_modifiers
MEvent.setModifiers = _event_set_modifiers
MEvent.isModifierNone = lambda self, *a: self._v["modifiers"] == 0
MEvent.isModifierShift = lambda self, *a: bool(self._v["modifiers"] & 1)
MEvent.isModifierControl = lambda self, *a: bool(self._v["modifiers"] & 4)
MEvent.isModifierLeftMouseButton = lambda self, *a: bool(self._v["modifiers"] & MEvent.kLeftMouse)
MEvent.isModifierMiddleMouseButton = lambda self, *a: bool(self._v["modifiers"] & MEvent.kMiddleMouse)


# External drops are kept by callback id; the data object is filled by whoever made the drop.
MExternalDropCallback._callback_ids = {}
MExternalDropCallback._next_callback = 1


def _drop_callback(self, doDrop, controlName, data):
    return MExternalDropCallback.kMayaDefault


def _drop_add(callback):
    if not callable(callback):
        _fail()
    cid = MExternalDropCallback._next_callback
    MExternalDropCallback._next_callback += 1
    MExternalDropCallback._callback_ids[cid] = callback
    return cid


def _drop_remove(callback):
    for cid, fn in list(MExternalDropCallback._callback_ids.items()):
        if cid == callback or fn is callback:
            del MExternalDropCallback._callback_ids[cid]
            return True
    return False


MExternalDropCallback.externalDropCallback = _drop_callback
MExternalDropCallback.addCallback = staticmethod(_drop_add)
MExternalDropCallback.removeCallback = staticmethod(_drop_remove)


def _drop_init(self, text=None, urls=None, html=None, color=None, image=None, formats=None, data=None, keyboard=0, **kwargs):
    _UIBase.__init__(self)
    self._text = str(text) if text is not None else None
    self._urls = list(urls or [])
    self._html = str(html) if html is not None else None
    self._color = color
    self._image = image
    self._formats = list(formats or [name for name, value in (("text/plain", text), ("text/html", html), ("text/uri-list", urls)) if value is not None])
    self._data = dict(data or {})
    self._keyboard = int(keyboard)


def _drop_has(name, attr):
    def call(self, *args):
        value = getattr(self, attr, None)
        if args:
            _fill(args[0], value is not None and (not isinstance(value, (list, str, tuple)) or bool(value)))
            return _status()
        return value is not None and (not isinstance(value, (list, str, tuple)) or bool(value))
    return call


def _drop_value(attr, empty):
    def call(self, *args):
        value = getattr(self, attr, None)
        if value is None:
            value = empty
        if isinstance(value, list) and isinstance(empty, _om.MStringArray):
            value = _om.MStringArray([str(v) for v in value])
        if args:
            _fill(args[0], value)
            return _status()
        return value
    return call


MExternalDropData.__init__ = _drop_init
MExternalDropData.hasText = _drop_has("text", "_text")
MExternalDropData.text = _drop_value("_text", _om.MString(""))
MExternalDropData.hasUrls = _drop_has("urls", "_urls")
MExternalDropData.urls = _drop_value("_urls", _om.MStringArray())
MExternalDropData.hasHtml = _drop_has("html", "_html")
MExternalDropData.html = _drop_value("_html", _om.MString(""))
MExternalDropData.hasColor = _drop_has("color", "_color")
MExternalDropData.color = _drop_value("_color", _om.MColor())
MExternalDropData.hasImage = _drop_has("image", "_image")
MExternalDropData.image = _drop_value("_image", _om.MImage())
MExternalDropData.formats = lambda self, *a: _om.MStringArray(self._formats)
MExternalDropData.hasFormat = lambda self, fmt: str(fmt) in self._formats
MExternalDropData.dataSize = lambda self, fmt: len(str(self._data.get(str(fmt), "")))
MExternalDropData.keyboardModifiers = lambda self, *a: self._keyboard


def _drop_copy_data(self, fmt, buffer, size):
    value = self._data.get(str(fmt), "")
    raw = value.encode() if isinstance(value, str) else bytes(value)
    _fill(buffer, list(raw[:int(size)]))
    return _status()


MExternalDropData.copyData = _drop_copy_data


# A feedback line is a single application-wide line; the static calls read and write its text.
class _FeedbackState:
    format = "%s"
    title = ""
    value = ""


MFeedbackLine._state = _FeedbackState
MFeedbackLine.setFormat = staticmethod(lambda value: (setattr(_FeedbackState, "format", str(value)), _status())[1])
MFeedbackLine.setTitle = staticmethod(lambda value: (setattr(_FeedbackState, "title", str(value)), _status())[1])
MFeedbackLine.setValue = staticmethod(lambda value: (setattr(_FeedbackState, "value", str(value)), _status())[1])
MFeedbackLine.clear = staticmethod(lambda: (setattr(_FeedbackState, "value", ""), _status())[1])
MFeedbackLine.setShowFeedback = staticmethod(lambda value: (setattr(_FeedbackState, "show", bool(value)), _status())[1])
MFeedbackLine.showFeedback = staticmethod(lambda *a: getattr(_FeedbackState, "show", False))
MFeedbackLine.className = classmethod(lambda cls: "MFeedbackLine")


class _ToolsState:
    dirty = False


MToolsInfo.setDirtyFlag = staticmethod(lambda: setattr(_ToolsState, "dirty", True))
MToolsInfo.resetDirtyFlag = staticmethod(lambda: setattr(_ToolsState, "dirty", False))
MToolsInfo.isDirty = staticmethod(lambda: _ToolsState.dirty)
MToolsInfo.className = classmethod(lambda cls: "MToolsInfo")


class _UIMessageState:
    next_id = 1
    callbacks = {}


def _ui_message_add(kind, panel, callback, client=None):
    panel = str(panel)
    if kind != "addUiDeletedCallback" and _cmds().getPanel(typeOf=panel) != "modelPanel":
        _fail("(kInvalidParameter): The panel is not a model panel")
    cid = _UIMessageState.next_id
    _UIMessageState.next_id += 1
    _UIMessageState.callbacks[cid] = (kind, panel, callback)
    return cid


for _name in ("addUiDeletedCallback", "addCameraChangedCallback", "add3dViewDestroyMsgCallback",
              "add3dViewPreRenderMsgCallback", "add3dViewPostRenderMsgCallback",
              "add3dViewPreMultipleDrawPassMsgCallback", "add3dViewPostMultipleDrawPassMsgCallback",
              "add3dViewRendererChangedCallback", "add3dViewRenderOverrideChangedCallback"):
    setattr(MUiMessage, _name, staticmethod((lambda kind: (lambda *a: _ui_message_add(kind, *a)))(_name)))
MUiMessage.className = classmethod(lambda cls: "MUiMessage")


# The material array is a list of materials with the reference's set/length/insert/remove calls.
def _mat_array_init(self, *args, **kwargs):
    _UIBase.__init__(self, *args, **kwargs)
    self._items = list(args[0]) if args and isinstance(args[0], (list, tuple)) else []
    self._increment = 1


MMaterialArray.__init__ = _mat_array_init
MMaterialArray.__len__ = lambda self: len(self._items)
MMaterialArray.length = lambda self: len(self._items)
MMaterialArray.setLength = lambda self, n: (self._items.__setitem__(slice(None), (self._items + [None] * int(n))[:int(n)]), _status())[1]
MMaterialArray.set = lambda self, index, value: (self._items.__setitem__(int(index), value), _status())[1]
MMaterialArray.append = lambda self, value: (self._items.append(value), _status())[1]
MMaterialArray.insert = lambda self, index, value: (self._items.insert(int(index), value), _status())[1]
MMaterialArray.remove = lambda self, index: (self._items.pop(int(index)), _status())[1]
MMaterialArray.clear = lambda self: (self._items.clear(), _status())[1]
MMaterialArray.copy = lambda self, other: (self._items.__setitem__(slice(None), list(getattr(other, "_items", other))), _status())[1]
MMaterialArray.setSizeIncrement = lambda self, n: (setattr(self, "_increment", int(n)), _status())[1]
MMaterialArray.sizeIncrement = lambda self: self._increment
MMaterialArray.__getitem__ = lambda self, index: self._items[int(index)]
MMaterialArray.__setitem__ = lambda self, index, value: (self._items.__setitem__(int(index), value), _status())[1]
MMaterialArray.className = classmethod(lambda cls: "MMaterialArray")


MMaterial.defaultMaterial = staticmethod(lambda: MMaterial())
MMaterial.className = classmethod(lambda cls: "MMaterial")


MObjectListFilter._filters = {}


def _filter_register(name, creator):
    MObjectListFilter._filters[str(name)] = creator
    return True


def _filter_deregister(name):
    MObjectListFilter._filters.pop(str(name), None)
    return True


MObjectListFilter.registerFilter = staticmethod(_filter_register)
MObjectListFilter.deregisterFilter = staticmethod(_filter_deregister)
MObjectListFilter.setFilterType = lambda self, kind: (self._v.__setitem__("filterType", int(kind)), _status())[1]
MObjectListFilter.filterType = lambda self, *a: self._v.get("filterType", MObjectListFilter.kInclusionList)
MObjectListFilter.name = lambda self, *a: self._v.get("name", _om.MString(""))
MObjectListFilter.UIname = lambda self, *a: self._v.get("UIname", _om.MString(""))
MObjectListFilter.setUIName = lambda self, value: (self._v.__setitem__("UIname", _om.MString(str(value))), _status())[1]
MObjectListFilter.requireListUpdate = lambda self, *a: True
MObjectListFilter.dependentOnSceneUpdates = lambda self, *a: False
MObjectListFilter.getList = lambda self, *a: _om.MSelectionList()


MTemplateSelectionContext.validGeometrySelected = lambda self, *a: False


MGraphEditorInfo.getAnimCurveNodes = lambda self, *a: []
MGraphEditorInfo.isStackedViewportMode = lambda self, *a: False
MGraphEditorInfo.isNormalizedViewportMode = lambda self, *a: False


MCharBuffer.ptr = lambda self, *a: 0
MCharBuffer.size = lambda self, *a: 0


MMaterial.materialIsTextured = lambda self, *a: False


def _px_context_image(self, index=0, *args):
    value = self._v.get("image", ("", "", ""))
    value = value[index] if isinstance(value, tuple) and index < len(value) else ("" if index else value)
    return _om.MString(value)


def _px_context_get_image(self, out, index=0):
    _fill(out, _px_context_image(self, index))
    return _status()


MPxContext.image = _px_context_image
MPxContext.getImage = _px_context_get_image


MPxManipContainer.isManipActive = lambda self, *a: False
MPxClientDeviceNode.clientType = lambda self, *a: self._v.get("clientType", 0)
MPxMidiInputDevice.nameAxes = lambda self, *a: 0
MPxMidiInputDevice.nameButtons = lambda self, *a: 0
MTextureEditorDrawInfo.drawingFunction = lambda self, *a: self._v.get("drawingFunction", MTextureEditorDrawInfo.kDrawEverything)
MTextureEditorDrawInfo.setDrawingFunction = lambda self, value: (self._v.__setitem__("drawingFunction", int(value)), _status())[1]


class _ManipSizes:
    global_size = 1.0
    handle_size = 1.0
    line_size = 1.0
    draw_plane_handles = False


MFnManip3D.globalSize = staticmethod(lambda: _ManipSizes.global_size)
MFnManip3D.setGlobalSize = staticmethod(lambda value: setattr(_ManipSizes, "global_size", float(value)))
MFnManip3D.handleSize = staticmethod(lambda: _ManipSizes.handle_size)
MFnManip3D.setHandleSize = staticmethod(lambda value: setattr(_ManipSizes, "handle_size", float(value)))
MFnManip3D.lineSize = staticmethod(lambda: _ManipSizes.line_size)
MFnManip3D.setLineSize = staticmethod(lambda value: setattr(_ManipSizes, "line_size", float(value)))
MFnManip3D.drawPlaneHandles = staticmethod(lambda: _ManipSizes.draw_plane_handles)
MFnManip3D.setDrawPlaneHandles = staticmethod(lambda value: setattr(_ManipSizes, "draw_plane_handles", bool(value)))
MFnManip3D.deleteManipulator = staticmethod(lambda manip: _status())


def _find_menu_item(name):
    widgets, shib = _binding()
    if widgets is None or not name:
        return None
    app = widgets.QApplication.instance()
    name = str(name)
    short = name.split("|")[-1]
    by_name = None
    for widget in app.allWidgets() if app else []:
        for action in widget.actions():
            path = action.property("azPath")
            if path == name or (path and "|" in name and str(path).endswith("|" + name)):
                return int(shib.getCppPointer(action)[0])
            if by_name is None and "|" not in name and action.objectName() == short:
                by_name = int(shib.getCppPointer(action)[0])
    return by_name


MQtUtil.findMenuItem = staticmethod(_find_menu_item)
