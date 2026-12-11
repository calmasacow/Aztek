# maya.OpenMayaMPx: the classes a 1.0 plug-in derives from, and the function set that registers them. Transforms,
# constraints and IK solvers are 1.0 only in the reference: its 2.0 API has no MPxTransform, MPxConstraint or
# MPxIkSolverNode.

import math as _math
import struct as _struct

import aztek.api.OpenAztek as _om2
import aztek.api.OpenAztekUI as _omui2
import aztek.OpenAztek as _om1
import aztek.OpenAztekAnim as _oma1
import os as _os
import re as _re


def _result_array_kind(items):
    """The element kind of a stored result list, or None when the list is empty."""
    if not items:
        return None
    kinds = set()
    for value in items:
        if isinstance(value, bool) or isinstance(value, int):
            kinds.add("int")
        elif isinstance(value, float):
            kinds.add("double")
        elif isinstance(value, str):
            kinds.add("string")
        else:
            return "other"
    return kinds.pop() if len(kinds) == 1 else "mixed"


class MPxCommand(_om2.MPxCommand):
    """1.0 MPxCommand: the untyped stored result with the typed result calls on top."""

    def __init__(self):
        _om2.MPxCommand.__init__(self)
        # The 2.0 base keeps the command string as a plain attribute; 1.0 reads it through commandString().
        self._command_string = str(getattr(self, "commandString", ""))
        try:
            del self.commandString
        except AttributeError:
            pass
        self._history_on = False
        self._undoable = False

    def commandString(self):
        return _om1.MString(self._command_string)

    def setCommandString(self, command):
        self._command_string = str(command)
        return None

    def isHistoryOn(self):
        return bool(self._history_on)

    def setHistoryOn(self, state):
        self._history_on = bool(state)
        return None

    def isUndoable(self):
        return bool(self._undoable)

    def setUndoable(self, state):
        self._undoable = bool(state)
        return None

    def syntax(self):
        return _om1._to1(_om2.MPxCommand.syntax(self))

    @classmethod
    def currentIntResult(cls):
        if cls.currentResultType() != cls.kLong:
            raise RuntimeError("(kFailure): The current result is not an int")
        return int(cls.currentResult())

    @classmethod
    def currentDoubleResult(cls):
        if cls.currentResultType() != cls.kDouble:
            raise RuntimeError("(kFailure): The current result is not a double")
        return float(cls.currentResult())

    @classmethod
    def currentStringResult(cls):
        if cls.currentResultType() != cls.kString or cls.isCurrentResultArray():
            raise RuntimeError("(kFailure): The current result is not a string")
        return str(cls.currentResult())

    @classmethod
    def getCurrentResult(cls, result):
        stored = cls.currentResult()
        if not cls.isCurrentResultArray():
            raise RuntimeError("(kFailure): The current result is not an array")
        kind = _result_array_kind(stored)
        if isinstance(result, _om1.MIntArray):
            wanted = "int"
        elif isinstance(result, _om1.MDoubleArray):
            wanted = "double"
        elif isinstance(result, _om1.MStringArray):
            wanted = "string"
        else:
            raise RuntimeError("(kFailure): getCurrentResult needs an MIntArray, MDoubleArray or MStringArray")
        if kind is not None and kind != wanted:
            raise RuntimeError("(kFailure): The current result array does not match the out array")
        try:
            result[:] = list(stored)
            _om1._to1(result)
        except Exception as exc:
            raise RuntimeError("(kFailure): The current result does not fit the out array") from exc


class MPxNode(_om2.MPxNode):
    """1.0 MPxNode: the node base with the evaluation, cache, connection and external-content calls.

    The host evaluates its dependency graph directly and keeps no plug-in node cache, so the calls that would be
    asked by a cached evaluator answer with their documented empty or success form and the internal values a node
    keeps for itself are kept on the instance.
    """

    # SchedulingType: how a custom evaluator may schedule this node.
    kParallel = 0
    kSerial = 1
    kGloballySerial = 2
    kUntrusted = 3
    kDefaultScheduling = kSerial
    kSerialize = kSerial
    kGloballySerialize = kGloballySerial

    def __init__(self):
        _om2.MPxNode.__init__(self)
        self._internal = {}
        self._mp_safe = False
        self._exist_in = True
        self._exist_out = True

    @staticmethod
    def _plug_key(plug):
        for name in ("partialName", "name"):
            try:
                return str(getattr(plug, name)())
            except Exception:
                pass
        return str(plug)

    def getInternalValue(self, plug, handle):
        key = self._plug_key(plug)
        if key not in self._internal:
            return False
        handle.set(self._internal[key])
        return True

    def setInternalValue(self, plug, handle):
        value = getattr(handle, "_v", None)
        if value is None:
            try:
                value = handle.asDouble()
            except Exception:
                value = handle.asString()
        self._internal[self._plug_key(plug)] = value
        return True

    def internalArrayCount(self, plug, context=None):
        value = self._internal.get(self._plug_key(plug))
        return len(value) if isinstance(value, (list, tuple)) else (1 if value is not None else 0)

    def copyInternalData(self, other):
        if isinstance(other, MPxNode):
            self._internal = dict(other._internal)

    def legalConnection(self, plug, otherPlug, asSrc, isLegal):
        _out_value(isLegal, True)
        return None

    def legalDisconnection(self, plug, otherPlug, asSrc, isLegal):
        _out_value(isLegal, True)
        return None

    def setDependentsDirty(self, plug, plugArray):
        return None

    def preEvaluation(self, context, evaluationNode):
        return None

    def postEvaluation(self, context, evaluationNode, evalType):
        return None

    def schedulingType(self):
        return self.kParallel

    def getCacheSetup(self, evaluationNode, disablingInfo, setupInfo, objectArray):
        return None

    def configCache(self, evaluationNode, cacheSchema):
        return None

    def transformInvalidationRange(self, source, input):
        return input

    def hasInvalidationRangeTransformation(self):
        return False

    def connectionMade(self, plug, otherPlug, asSrc):
        return None

    def connectionBroken(self, plug, otherPlug, asSrc):
        return None

    def dependsOn(self, plug, otherPlug, depends):
        _out_value(depends, False)
        return None

    def isPassiveOutput(self, plug):
        return False

    def shouldSave(self, plug, isSaving):
        _out_value(isSaving, True)
        return None

    def passThroughToOne(self, plug):
        return _om1.MPlug()

    def passThroughToMany(self, plug, plugArray):
        return False

    def type(self):
        return self.kDependNode

    def isAbstractClass(self):
        return False

    def isTrackingTopology(self):
        return False

    def getFilesToArchive(self, shortName=False, unresolvedName=False, markCouldBeImageSequence=False):
        return _om1.MStringArray()

    def getExternalContent(self, table):
        return None

    def addExternalContentForFileAttr(self, table, attr):
        return False

    def setExternalContentForFileAttr(self, attr, table):
        return False

    def setExternalContent(self, table):
        return None

    def setExistWithoutInConnections(self, flag):
        self._exist_in = bool(flag)
        return None

    def existWithoutInConnections(self, status=None):
        if status is not None:
            _om1._put(status, 0)
        return bool(self._exist_in)

    def setExistWithoutOutConnections(self, flag):
        self._exist_out = bool(flag)
        return None

    def existWithoutOutConnections(self, status=None):
        if status is not None:
            _om1._put(status, 0)
        return bool(self._exist_out)

    def _setMPSafe(self, isMPSafe):
        self._mp_safe = bool(isMPSafe)
        return None

    def _forceCache(self, context):
        time = context.getTime() if context is not None and hasattr(context, "getTime") else _om1.MTime()
        return _om1.MDataBlock({}, {}, {}, time)

    def getInternalValueInContext(self, plug, handle, context):
        return self.getInternalValue(plug, handle)

    def setInternalValueInContext(self, plug, handle, context):
        return self.setInternalValue(plug, handle)


MPxData = _om2.MPxData
MPxSurfaceShape = _om2.MPxSurfaceShape


class MPxEditData:
    """The data an assembly's edit is compared by: a subclass says when two edits are equal or one is less than the
    other, and isEqual and isLessThan call that answer."""

    def __init__(self):
        pass

    def isEqual(self, other):
        return bool(self.performIsEqual(other))

    def isLessThan(self, other):
        return bool(self.performIsLessThan(other))

    def performIsEqual(self, other):
        _om2._fail(status="kNotImplemented", message="MPxEditData.performIsEqual must be implemented by the edit data")

    def performIsLessThan(self, other):
        _om2._fail(status="kNotImplemented", message="MPxEditData.performIsLessThan must be implemented by the edit data")

    @staticmethod
    def className():
        return "MPxEditData"


class MPxComponentShape(_om2.MPxSurfaceShape):
    """A shape whose geometry is a control-point list: the transform calls move the points, and the full vertex group
    is the component that names all of them."""

    def __init__(self, *args):
        _om2.MPxSurfaceShape.__init__(self)
        self._control_points = _om1.MVectorArray()

    def getControlPoints(self):
        return self._control_points

    def setControlPoints(self, cps):
        self._control_points[:] = [_om1.MVector(v) for v in cps]
        return None

    def _indices(self, componentList):
        """The point indices a component list names; an empty list means every point."""
        if componentList is None or len(componentList) == 0:
            return list(range(len(self._control_points)))
        out = []
        for comp in componentList:
            ids = getattr(comp, "_comp", None)
            if ids is None:
                return list(range(len(self._control_points)))
            out.extend(ids)
        return out

    def transformUsing(self, mat, componentList, cachingMode=None, pointCache=None):
        m = _om1.MMatrix(mat)
        idx = self._indices(componentList)
        if pointCache is not None:
            if cachingMode == self.kRestorePoints:
                for n, i in enumerate(idx):
                    if n < len(pointCache) and 0 <= i < len(self._control_points):
                        self._control_points[i] = _om1.MVector(pointCache[n])
                return None
            if cachingMode == self.kSavePoints:
                pointCache[:] = [_om1.MPoint(self._control_points[i]) for i in idx if 0 <= i < len(self._control_points)]
        for i in idx:
            if 0 <= i < len(self._control_points):
                p = _om1.MPoint(self._control_points[i]) * m
                self._control_points[i] = _om1.MVector(p.x, p.y, p.z)
        if pointCache is not None and cachingMode == self.kUpdatePoints:
            pointCache[:] = [_om1.MPoint(self._control_points[i]) for i in idx if 0 <= i < len(self._control_points)]
        return None

    def componentToPlugs(self, component, selectionList):
        return None

    def match(self, mask, componentList):
        return False

    def createFullVertexGroup(self):
        """A component naming every control point, as the shape's own vertex group."""
        fn = _om2.MFnSingleIndexedComponent()
        comp = fn.create(_om2.MFn.kMeshVertComponent)
        fn.addElements(list(range(len(self._control_points))))
        return _om1._to1(comp)

    def localShapeInAttr(self):
        return _om1._to1(_om2._builtin_attr("mControlPoints"))
MPxLocatorNode = _omui2.MPxLocatorNode
MPxSurfaceShapeUI = _omui2.MPxSurfaceShapeUI
MPxFileTranslator = _om2.MPxFileTranslator
MPxMayaAsciiFilter = _om2.MPxMayaAsciiFilter
MPxGeometryFilter = _om2._MPxGeometryFilter
MPxDeformerNode = _om2._MPxDeformerNode


class MPxRepresentation:
    """One representation of an assembly: its name and type, and how it is switched in and out.

    A plug-in subclasses this and implements activate() and getType(). The base keeps the assembly it belongs to and
    its name; inactivating, applying edits and the external content tables answer with their documented defaults.
    """

    def __init__(self, assembly, name):
        if not isinstance(assembly, MPxAssembly):
            _om1._fail(message="MPxRepresentation needs the MPxAssembly it represents")
        self._assembly = assembly
        self._name = str(name)

    def __del__(self):
        self._assembly = None

    def activate(self):
        _om2._fail(status="kNotImplemented", message="MPxRepresentation.activate must be implemented by the representation")

    def inactivate(self):
        return False

    def getType(self):
        _om2._fail(status="kNotImplemented", message="MPxRepresentation.getType must be implemented by the representation")

    def getName(self):
        return self._name

    def canApplyEdits(self):
        return False

    def getExternalContent(self, table):
        return None

    def setExternalContent(self, table):
        return None

    def getAssembly(self):
        return self._assembly


class MPxAttributePatternFactory:
    """The base of a plug-in's attribute-pattern factory.

    A factory is the plug-in's own: it turns a pattern string or file into the patterns it names. The base reports the
    calls as not implemented until a subclass supplies them; the host records the factory registered through MFnPlugin
    but has no consumer that asks it for patterns.
    """

    def __init__(self):
        pass

    def createPatternsFromString(self, patternString, createdPatterns):
        _om2._fail(status="kNotImplemented", message="MPxAttributePatternFactory.createPatternsFromString must be implemented by the factory")

    def createPatternsFromFile(self, patternFile, createdPatterns):
        _om2._fail(status="kNotImplemented", message="MPxAttributePatternFactory.createPatternsFromFile must be implemented by the factory")

    def name(self):
        _om2._fail(status="kNotImplemented", message="MPxAttributePatternFactory.name must be implemented by the factory")

    @staticmethod
    def className():
        return "MPxAttributePatternFactory"


class MPxMaterialInformation:
    """What a viewport asks a material for: its channels as textures, and whether it changed.

    A plug-in subclasses this and answers materialInfoIsDirty, connectAsTexture, textureDisconnected and
    computeMaterial. The base keeps the material node and its kind. The host has no viewport material-information
    consumer, so those four calls are the plug-in's to supply and report not implemented here.
    """

    kSimpleMaterial = 0
    kTexture = 1
    kOverrideDraw = 2

    def __init__(self, materialNode=None):
        if materialNode is None:
            self.fMaterialNode = _om1.MObject.kNullObj
        elif isinstance(materialNode, _om1.MObject) and not materialNode.isNull():
            self.fMaterialNode = materialNode
        else:
            _om2._fail(message="MPxMaterialInformation needs the material node")
        self.fMaterialType = MPxMaterialInformation.kSimpleMaterial

    def useMaterialAsTexture(self):
        return self.fMaterialType == MPxMaterialInformation.kTexture

    def materialInfoIsDirty(self, plug):
        _om2._fail(status="kNotImplemented", message="MPxMaterialInformation.materialInfoIsDirty must be implemented by the material")

    def connectAsTexture(self, plug):
        _om2._fail(status="kNotImplemented", message="MPxMaterialInformation.connectAsTexture must be implemented by the material")

    def textureDisconnected(self, plug):
        _om2._fail(status="kNotImplemented", message="MPxMaterialInformation.textureDisconnected must be implemented by the material")

    def computeMaterial(self, data):
        _om2._fail(status="kNotImplemented", message="MPxMaterialInformation.computeMaterial must be implemented by the material")

    @staticmethod
    def className():
        return "MPxMaterialInformation"


class MPxMultiPolyTweakUVCommand(MPxCommand):
    """A command that tweaks the UVs of several polygons at once.

    The host runs the command as any other plug-in command; the UV-session hooks are the plug-in's own. The base
    accepts the syntax and the pre-processed UV list and leaves the tweaked arrays as the caller gave them, which is
    its documented no-change result.
    """

    def __init__(self):
        MPxCommand.__init__(self)

    def parseSyntax(self, argData):
        return None

    def preProcessUVs(self, mesh, uvList):
        return None

    def getTweakedUVs(self, mesh, uvList, uPos, vPos):
        return None

    @staticmethod
    def newSyntax():
        return _om1.MSyntax()

    @staticmethod
    def className():
        return "MPxMultiPolyTweakUVCommand"


class MPxObjectSet(MPxNode):
    """The base of an object set of a plug-in's own: its kind and whether it may be deleted."""

    def __init__(self):
        MPxNode.__init__(self)

    def type(self):
        return MPxNode.kObjectSet

    def canBeDeleted(self, isSrcNode):
        return True

    @staticmethod
    def className():
        return "MPxObjectSet"


for _n in (
    "dagSetMembers", "DNSetMembers", "memberWireframeColor", "annotation", "isLayer", "verticesOnlySet",
    "edgesOnlySet", "facetsOnlySet", "editPointsOnlySet", "renderableOnlySet", "partition", "groupNodes",
    "usedByNodes",
):
    setattr(MPxObjectSet, _n, _om2._builtin_attr(_n))
del _n


class MPxAssembly(MPxNode):
    """The base of an assembly node: the representations a scene switches between and the edits kept for them."""

    def __init__(self):
        MPxNode.__init__(self)
        self._type_name = ""
        self._rep_namespace = ""
        self._active_rep = ""
        self._activating = False
        self._exist_in = True
        self._exist_out = True

    @staticmethod
    def className():
        return "MPxAssembly"

    def type(self):
        return MPxNode.kAssembly

    def typeName(self):
        return getattr(self, "_type_name", "")

    def typeId(self):
        return _om1.MTypeId(0) if not getattr(self, "_type_name", "") else MPxNode.typeId(self)

    def name(self):
        return MPxNode.name(self) if getattr(self, "_node_id", 0) else ""

    def thisMObject(self):
        return MPxNode.thisMObject(self) if getattr(self, "_node_id", 0) else _om1.MObject.kNullObj

    # The representations are the plug-in's own: the base reports them as not implemented.

    def createRepresentation(self, input, type, representation, undoRedo=None):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.createRepresentation must be implemented by the node")

    def getActive(self):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.getActive must be implemented by the node")

    def getRepresentations(self):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.getRepresentations must be implemented by the node")

    def getRepType(self, representation):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.getRepType must be implemented by the node")

    def getRepLabel(self, representation):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.getRepLabel must be implemented by the node")

    def repTypes(self):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.repTypes must be implemented by the node")

    def deleteRepresentation(self, representation):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.deleteRepresentation must be implemented by the node")

    def deleteAllRepresentations(self):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.deleteAllRepresentations must be implemented by the node")

    def setRepName(self, representation, newName):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.setRepName must be implemented by the node")

    def setRepLabel(self, representation, label):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.setRepLabel must be implemented by the node")

    def activateRep(self, representation):
        _om2._fail(status="kNotImplemented", message="MPxAssembly.activateRep must be implemented by the node")

    # The activation sequence, shared by every assembly.

    def activate(self, representation):
        return self.performActivate(representation)

    def isActive(self, representation):
        return self._active_rep == str(representation)

    def performActivate(self, representation):
        if self._activating:
            return False
        self._activating = True
        try:
            activated = bool(self.activateRep(representation))
        finally:
            self._activating = False
        if activated:
            self._active_rep = str(representation)
            self.postActivateRep(representation)
        return activated

    def performInactivate(self):
        inactivated = bool(self.inactivateRep())
        if inactivated:
            self._active_rep = ""
        return inactivated

    def inactivateRep(self):
        return True

    def postActivateRep(self, representation):
        return None

    def activating(self):
        return self._activating

    def getRepNamespace(self):
        return self._rep_namespace

    def updateRepNamespace(self, repNamespace):
        self._rep_namespace = str(repNamespace)

    def supportsEdits(self):
        return False

    def supportsMemberChanges(self):
        return False

    def canRepApplyEdits(self, representation):
        return False

    def handlesAddEdits(self):
        return False

    def addEdits(self):
        return None

    def beforeSave(self):
        return None

    def postLoad(self):
        return None

    def memberAdded(self, member):
        return None

    def memberRemoved(self, member):
        return None

    def preApplyEdits(self):
        return None

    def preUnapplyEdits(self):
        return None

    def postApplyEdits(self):
        return None

    def postUnapplyEdits(self):
        return None

    def getInitialRep(self, assembly, hasInitialRep=None, status=None):
        if isinstance(hasInitialRep, list):
            hasInitialRep[:] = [False]
        return ""

    def setExistWithoutInConnections(self, flag):
        self._exist_in = bool(flag)
        return None

    def existWithoutInConnections(self, status=None):
        return self._exist_in

    def setExistWithoutOutConnections(self, flag):
        self._exist_out = bool(flag)
        return None

    def existWithoutOutConnections(self, status=None):
        return self._exist_out

    def _no_edit_store(self):
        _om2._fail(status="kFailure", message="The host keeps no assembly edit store")

    def addSetAttrEdit(self, targetAssembly, plugName, parameters, editData=None):
        return self._no_edit_store()

    def addConnectAttrEdit(self, targetAssembly, srcPlugName, dstPlugName, editData=None):
        return self._no_edit_store()

    def addDisconnectAttrEdit(self, targetAssembly, srcPlugName, dstPlugName, editData=None):
        return self._no_edit_store()

    def addDeleteAttrEdit(self, targetAssembly, nodeName, attributeName, editData=None):
        return self._no_edit_store()

    def addAddAttrEdit(self, targetAssembly, nodeName, longAttributeName, shortAttributeName, parameters, editData=None):
        return self._no_edit_store()

    def addParentEdit(self, targetAssembly, childNodeName, parentNodeName, parameters, editData=None):
        return self._no_edit_store()


def _image_plane_file(name, frame):
    """The file a frame number points at: the <f> token, a run of #s and %d are all filled in."""
    if "<f>" in name:
        return name.replace("<f>", "%d" % int(frame))
    run = _re.search(r"#+", name)
    if run is not None:
        digits = "%0*d" % (len(run.group()), int(frame))
        return name[: run.start()] + digits + name[run.end():]
    if "%d" in name:
        try:
            return name % int(frame)
        except TypeError:
            return name
    return name


class MPxImagePlane(MPxNode):
    """The base of an image plane node: loading its image and resolving its frame-numbered file name.

    An image plane node is not a scene type the host has, so the class carries the documented attributes and the file
    calls; refreshing the picture only marks the base's own state because no node displays it.
    """

    def __init__(self):
        MPxNode.__init__(self)
        self._image_dirty = False
        self._refreshes = 0

    @staticmethod
    def className():
        return "MPxImagePlane"

    def type(self):
        return MPxNode.kImagePlaneNode

    def loadImageMap(self, fileName, frame, image):
        if not isinstance(image, _om1.MImage):
            _om2._fail(status="kInvalidParameter", message="loadImageMap needs an MImage")
        name = _image_plane_file(str(fileName), int(frame))
        if not name or not _os.path.exists(name):
            _om2._fail(status="kFailure", message="The image file does not exist: %s" % (name or fileName,))
        image.readFromFile(name)
        self._image_dirty = False
        return None

    def getExactImageFile(self, refFileName, actualName=None):
        name = self.exactImageFile(refFileName)
        if isinstance(actualName, list):
            actualName[:] = [name]
        return bool(name)

    def exactImageFile(self, refFileName):
        import maya.cmds as cmds

        try:
            frame = int(round(float(cmds.currentTime(query=True))))
        except Exception:
            frame = 0
        name = _image_plane_file(str(refFileName), frame)
        return name if name and _os.path.exists(name) else ""

    def refreshImage(self):
        self._image_dirty = False
        self._refreshes += 1
        return None

    def setImageDirty(self):
        self._image_dirty = True
        return None


_IMAGE_PLANE_ATTRS = (
    "imageType", "imageName", "useFrameExtension", "frameExtension", "coverage", "coverageX", "coverageY",
    "coverageOrigin", "coverageOriginX", "coverageOriginY", "sourceTexture", "fit", "displayMode",
    "displayOnlyIfCurrent", "colorGain", "colorGainR", "colorGainG", "colorGainB", "colorOffset", "colorOffsetR",
    "colorOffsetG", "colorOffsetB", "alphaGain", "shadingSamplesOverride", "shadingSamples", "maxShadingSamples",
    "lockedToCamera", "depth", "squeezeCorrection", "size", "sizeX", "sizeY", "offset", "offsetX", "offsetY",
    "center", "centerX", "centerY", "centerZ", "width", "height", "visibleInReflections", "visibleInRefractions",
    "rotate", "alreadyPremult", "useDepthMap", "composite", "depthOversample", "separateDepth", "depthFile",
    "depthBias", "depthScale",
)
for _n in _IMAGE_PLANE_ATTRS:
    setattr(MPxImagePlane, _n, _om2._builtin_attr(_n))
del _n


class cvar:
    """The 1.0 API's static attributes of its base classes, as SWIG gives them: MPxGeometryFilter_envelope and so on."""

    MPxGeometryFilter_input = _om2._MPxGeometryFilter.input
    MPxGeometryFilter_inputGeom = _om2._MPxGeometryFilter.inputGeom
    MPxGeometryFilter_outputGeom = _om2._MPxGeometryFilter.outputGeom
    MPxGeometryFilter_envelope = _om2._MPxGeometryFilter.envelope
    MPxGeometryFilter_groupId = _om2._MPxGeometryFilter.groupId
    MPxDeformerNode_weightList = _om2._MPxDeformerNode.weightList
    MPxDeformerNode_weights = _om2._MPxDeformerNode.weights
    MPxDeformerNode_input = MPxGeometryFilter_input
    MPxDeformerNode_inputGeom = MPxGeometryFilter_inputGeom
    MPxDeformerNode_outputGeom = MPxGeometryFilter_outputGeom
    MPxDeformerNode_envelope = MPxGeometryFilter_envelope
    MPxDeformerNode_groupId = MPxGeometryFilter_groupId


def asMPxPtr(obj):
    """1.0 creators hand their instance over through this; here the instance is the pointer."""
    return obj


class MPxCustomEvaluator:
    """The base for a custom evaluator.

    Aztek evaluates its graph directly and has no evaluation manager to hand subgraphs to, so an evaluator's state is
    kept here and the graph and cluster calls are answered without a graph to walk: a node is never marked, a cluster
    never initializes and no execution is pruned. A plug-in that derives from this class can override the virtual
    calls; the host does not call them.
    """

    kConsolidateNone = 0
    kConsolidateSubgraph = 1
    kConsolidateFlood = 2

    def __init__(self):
        self._active = False
        self._ready = False
        self._consolidation = MPxCustomEvaluator.kConsolidateNone

    @staticmethod
    def className():
        return "MPxCustomEvaluator"

    def active(self, status=None):
        return self._active

    def setActive(self, isNowActive, status=None):
        self._active = bool(isNowActive)
        return None

    def ready(self, status=None):
        return self._ready

    def setReady(self, isNowReady, status=None):
        self._ready = bool(isNowReady)
        return None

    def consolidation(self, status=None):
        return self._consolidation

    def setConsolidation(self, newType, status=None):
        if newType not in (self.kConsolidateNone, self.kConsolidateSubgraph, self.kConsolidateFlood):
            raise RuntimeError("(kInvalidParameter): Unknown consolidation type")
        self._consolidation = newType
        return None

    def markIfSupported(self, node):
        # Without an evaluation manager no node is scheduled through a custom evaluator.
        return False

    def preEvaluate(self, graph):
        return None

    def postEvaluate(self, graph):
        return None

    def clusterInitialize(self, cluster):
        return False

    def clusterReady(self, cluster):
        return False

    def clusterTerminate(self, cluster):
        return None

    def clusterEvaluate(self, cluster):
        return None

    def wantPruneExecution(self):
        return False

    def pruneExecution(self, cluster):
        return False


# ---------------------------------------------------------------------------------------------------------------------
# Transforms


class MPxTransformationMatrix(_om1.MTransformationMatrix):
    """A transform's local matrix, built from its channels. A plug-in's own adds to asMatrix."""

    baseTransformationMatrixId = _om1.MTypeId(0x80000, 0)

    def __init__(self, *args):
        _om2.MTransformationMatrix.__init__(self, *args)

    @staticmethod
    def creator():
        return MPxTransformationMatrix()

    def typeId(self):
        return MPxTransformationMatrix.baseTransformationMatrixId

    def copyValues(self, other):
        self.__dict__.update(_om2.MTransformationMatrix(other).__dict__)

    def translateTo(self, vector, space=_om1.MSpace.kTransform):
        _om2.MTransformationMatrix.setTranslation(self, vector, space)

    def translateBy(self, vector, space=_om1.MSpace.kTransform):
        _om2.MTransformationMatrix.translateBy(self, vector, space)

    def rotateTo(self, rot, space=_om1.MSpace.kTransform):
        _om2.MTransformationMatrix.setRotation(self, rot)

    def scaleTo(self, v, space=_om1.MSpace.kTransform):
        _om2.MTransformationMatrix.setScale(self, list(v), space)

    def shearTo(self, v, space=_om1.MSpace.kTransform):
        _om2.MTransformationMatrix.setShear(self, list(v), space)

    def setRotateOrientation(self, q, space=_om1.MSpace.kTransform, balance=True):
        _om2.MTransformationMatrix.setRotationOrientation(self, q)

    def rotateOrientation(self, space=_om1.MSpace.kTransform):
        return _om1._to1(_om2.MTransformationMatrix.rotationOrientation(self))

    def decomposeMatrix(self, m):
        _om2.MTransformationMatrix.__init__(self, m)

    def asTransformationMatrix(self):
        return _om1._to1(_om1.MTransformationMatrix(self))

    def asScaleMatrixInverse(self):
        return _om1._to1(_om1.MMatrix(self.asScaleMatrix()).inverse())

    def asRotateMatrixInverse(self):
        return _om1._to1(_om1.MMatrix(self.asRotateMatrix()).inverse())

    def asInterpolationMatrix(self, toM, percent, rot, direction=0):
        """The matrix part of the way from this transform to `toM`: translation and scale blend linearly, and the
        rotation slerps when `rot` is set; `direction` picks the short or long way round."""
        p = float(percent)
        a = _om1.MTransformationMatrix(self)
        b = _om1.MTransformationMatrix(toM)
        ta, tb = a.translation(), b.translation()
        sa, sb = a.scale(), b.scale()
        out = _om1.MTransformationMatrix()
        out.setTranslation(_om1.MVector(ta[0] + (tb[0] - ta[0]) * p, ta[1] + (tb[1] - ta[1]) * p, ta[2] + (tb[2] - ta[2]) * p))
        out.setScale([sa[0] + (sb[0] - sa[0]) * p, sa[1] + (sb[1] - sa[1]) * p, sa[2] + (sb[2] - sa[2]) * p])
        if rot:
            qa = a.rotation()
            qb = b.rotation()
            out.setRotation(_om1.MQuaternion.slerp(qa, qb, p))
        else:
            out.setRotation(a.rotation())
        return _om1._to1(out.asMatrix())

    def eulerRotateOrientation(self, space=_om1.MSpace.kTransform):
        """The rotate orientation as Euler angles in the transform's rotation order."""
        q = _om1.MQuaternion(self.rotationOrientation())
        e = _om1.MEulerRotation(q.asEulerRotation())
        e.x = 0.0 if e.x == 0.0 else e.x
        e.y = 0.0 if e.y == 0.0 else e.y
        e.z = 0.0 if e.z == 0.0 else e.z
        return _om1._to1(e)

    def reverse(self):
        """The transform that undoes this one, taken from the inverse matrix."""
        return MPxTransformationMatrix(self.asMatrixInverse())

    def transformBy(self, m):
        _om2.MTransformationMatrix.__init__(self, _om1.MMatrix(self.asMatrix()) * _om1.MMatrix(m))
        return self

    def setRotationOrder(self, order, preserve=True):
        """Reorders the Euler channels; the orientation itself is kept, so the values follow the new order."""
        _om2.MTransformationMatrix.reorderRotation(self, int(order))
        return None

    def unSquishIt(self):
        """Removes the shear a non-uniform scale left behind, keeping the orientation and translation."""
        _om2.MTransformationMatrix.setShear(self, [0.0, 0.0, 0.0])
        return None

    def unSquishMatrix(self):
        """The base transform is never squished, so the matrix that would remove it is the identity."""
        return _om1._to1(_om1.MMatrix())

    @staticmethod
    def convertTransformationRotationOrder(order, status=None):
        """A transformation matrix rotation order as the matching Euler rotation order."""
        _om1._ns_status(status)
        return max(0, int(order) - 1)

    @staticmethod
    def convertEulerRotationOrder(order, status=None):
        """An Euler rotation order as the matching transformation matrix rotation order."""
        _om1._ns_status(status)
        return min(7, int(order) + 1)

    @staticmethod
    def convertRotationOrder(order, status=None):
        """The transformation-order to Euler-order conversion; convertEulerRotationOrder is the other way round."""
        _om1._ns_status(status)
        return max(0, int(order) - 1)


def _block_value(block, name, default):
    v = block._values.get(name)
    return default if v is None else v


class MPxTransform(MPxNode):
    """A transform of a plug-in's own: its local matrix is what its transformation matrix's asMatrix gives.

    The matrix channel calls (translate, rotate, scale, shear and the pivots) read and write the transformation matrix
    the node computed with. A node that has not computed one yet gets a fresh matrix from createTransformationMatrix,
    so the calls work on the same object the next compute fills. The limit calls are the transform limits MFnTransform
    reads from the node's channels, or a per-instance set of values while the instance has no node.
    """

    _limits = None
    _non_affine = False
    _must_validate = set()

    def __init__(self, *args):
        MPxNode.__init__(self)
        self._xform = None
        self._limit_values = None

    def _matrix(self):
        xf = self._xform
        if xf is None:
            xf = self.createTransformationMatrix()
            self._xform = xf
        return xf

    def _limit_fn(self):
        try:
            obj = self.thisMObject()
        except Exception:
            return None
        if isinstance(obj, _om1.MObject) and not obj.isNull() and obj.hasFn(_om1.MFn.kTransform):
            return _om1.MFnTransform(obj)
        return None

    @staticmethod
    def _limit_slot(kind):
        n = len(_om1.MFnTransform._limit_defaults)
        if not isinstance(kind, int) or isinstance(kind, bool) or not 0 <= kind < n:
            _om1._fail(message="Unknown limit type")
        return kind

    def _limit_state(self):
        fn = self._limit_fn()
        if fn is not None:
            return fn._limit_state(), fn
        if self._limit_values is None:
            self._limit_values = list(_om1.MFnTransform._limit_defaults) + [0.0] * len(_om1.MFnTransform._limit_defaults)
        return self._limit_values, None

    def _store_limit_state(self, state):
        _, fn = self._limit_state()
        if fn is not None:
            fn._store_limit_state(state)
        else:
            self._limit_values = list(state)
        return None

    def type(self):
        return MPxNode.kTransformNode

    def createTransformationMatrix(self):
        e = _om2._node_classes.get(getattr(self, "_type_name", None)) or {}
        make = e.get("matrix_creator")
        return make() if make is not None else MPxTransformationMatrix()

    def computeLocalTransformation(self, xform, block):
        """The channels into the transformation matrix, as the reference's transform has them."""
        T = _om2.MTransformationMatrix
        v = lambda n, d=(0.0, 0.0, 0.0): _block_value(block, n, list(d))
        T.setScalePivot(xform, _om2.MPoint(v("scalePivot")), _om2.MSpace.kTransform, False)
        T.setScalePivotTranslation(xform, _om2.MVector(v("scalePivotTranslate")), _om2.MSpace.kTransform)
        T.setRotatePivot(xform, _om2.MPoint(v("rotatePivot")), _om2.MSpace.kTransform, False)
        T.setRotatePivotTranslation(xform, _om2.MVector(v("rotatePivotTranslate")), _om2.MSpace.kTransform)
        T.setScale(xform, v("scale", (1.0, 1.0, 1.0)), _om2.MSpace.kTransform)
        T.setShear(xform, v("shear"), _om2.MSpace.kTransform)
        ra = v("rotateAxis")
        T.setRotationOrientation(xform, _om2.MEulerRotation(ra[0], ra[1], ra[2]).asQuaternion())
        r = v("rotate")
        T.setRotation(xform, _om2.MEulerRotation(r[0], r[1], r[2], int(_block_value(block, "rotateOrder", 0))))
        T.setTranslation(xform, _om2.MVector(v("translate")), _om2.MSpace.kTransform)
        return None

    def _az_local_matrix(self, block):
        xf = self.createTransformationMatrix()
        self.computeLocalTransformation(xf, block)
        self._xform = xf
        return xf.asMatrix()

    def transformationMatrix(self):
        return _om1._to1(self._xform.asMatrix()) if self._xform is not None else _om1.MMatrix()

    def transformationMatrixPtr(self):
        return self._xform

    def resetTransformation(self, matrix=None):
        pass

    def updateMatrixAttrs(self, *args):
        pass

    def isBounded(self):
        return False

    def boundingBox(self):
        return _om1.MBoundingBox()

    def treatAsTransform(self):
        return True

    # Matrix channels. The space argument picks the space the matrix's own calls use; a DG context is accepted but the
    # host evaluates one context.

    @staticmethod
    def _context_of(*args):
        return next((a for a in args if isinstance(a, _om2.MDGContext)), None)

    def getMatrix(self, *args):
        status = next((a for a in args if not isinstance(a, _om2.MDGContext)), None)
        _om1._ns_status(status)
        return _om1._to1(self._matrix().asMatrix())

    def getMatrixInverse(self, *args):
        status = next((a for a in args if not isinstance(a, _om2.MDGContext)), None)
        _om1._ns_status(status)
        return _om1._to1(self._matrix().asMatrixInverse())

    def getTranslation(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.translation(self._matrix(), space))

    def translateTo(self, vector, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.setTranslation(self._matrix(), vector, space)
        return None

    def translateBy(self, vector, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.translateBy(self._matrix(), vector, space)
        return None

    def getRotation(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.rotation(self._matrix(), True))

    def getEulerRotation(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.rotation(self._matrix(), False))

    def rotateTo(self, rotation, *args):
        _om2.MTransformationMatrix.setRotation(self._matrix(), rotation)
        return None

    def rotateBy(self, rotation, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.rotateBy(self._matrix(), rotation, space)
        return None

    def getScale(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om1.MVector(*_om2.MTransformationMatrix.scale(self._matrix(), space)))

    def scaleTo(self, scale, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.setScale(self._matrix(), list(scale), space)
        return None

    def scaleBy(self, scale, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.scaleBy(self._matrix(), list(scale), space)
        return None

    def getShear(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om1.MVector(*_om2.MTransformationMatrix.shear(self._matrix(), space)))

    def shearTo(self, shear, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.setShear(self._matrix(), list(shear), space)
        return None

    def shearBy(self, shear, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.shearBy(self._matrix(), list(shear), space)
        return None

    def getScalePivot(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.scalePivot(self._matrix(), space))

    def getRotatePivot(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.rotatePivot(self._matrix(), space))

    def getScalePivotTranslation(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.scalePivotTranslation(self._matrix(), space))

    def getRotatePivotTranslation(self, *args):
        space, status = _om1.MSpace.kTransform, None
        for a in args:
            if isinstance(a, int) and not isinstance(a, bool):
                space = a
            elif not isinstance(a, _om2.MDGContext):
                status = a
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.rotatePivotTranslation(self._matrix(), space))

    def setScalePivot(self, point, *args):
        space, balance = _om1.MSpace.kTransform, True
        for a in args:
            if isinstance(a, bool):
                balance = a
            elif isinstance(a, int):
                space = a
        _om2.MTransformationMatrix.setScalePivot(self._matrix(), point, space, balance)
        return None

    def setRotatePivot(self, point, *args):
        space, balance = _om1.MSpace.kTransform, True
        for a in args:
            if isinstance(a, bool):
                balance = a
            elif isinstance(a, int):
                space = a
        _om2.MTransformationMatrix.setRotatePivot(self._matrix(), point, space, balance)
        return None

    def setScalePivotTranslation(self, vector, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.setScalePivotTranslation(self._matrix(), vector, space)
        return None

    def setRotatePivotTranslation(self, vector, *args):
        space = next((a for a in args if isinstance(a, int) and not isinstance(a, bool)), _om1.MSpace.kTransform)
        _om2.MTransformationMatrix.setRotatePivotTranslation(self._matrix(), vector, space)
        return None

    def getRotationOrder(self, *args):
        return _om1._to1(_om2.MTransformationMatrix.rotationOrder(self._matrix()))

    def setRotationOrder(self, order, reorder=True, *args):
        xf = self._matrix()
        if reorder:
            _om2.MTransformationMatrix.reorderRotation(xf, order)
        else:
            xf._order = int(order) - 1
            xf._euler = None
        return None

    def getRotateOrientation(self, *args):
        status = next((a for a in args if not isinstance(a, (int, _om2.MDGContext))), None)
        _om1._ns_status(status)
        return _om1._to1(_om2.MTransformationMatrix.rotationOrientation(self._matrix()))

    def setRotateOrientation(self, q, *args):
        _om2.MTransformationMatrix.setRotationOrientation(self._matrix(), q)
        return None

    # Limits.

    def clearLimits(self):
        n = len(_om1.MFnTransform._limit_defaults)
        self._store_limit_state(list(_om1.MFnTransform._limit_defaults) + [0.0] * n)
        return None

    def isLimited(self, limit_type, status=None):
        _om1._ns_status(status)
        value, fn = self._limit_state()
        slot = MPxTransform._limit_slot(limit_type)
        n = len(_om1.MFnTransform._limit_defaults)
        return value[n + slot] != 0.0

    def limitValue(self, limit_type, status=None):
        _om1._ns_status(status)
        value, fn = self._limit_state()
        slot = MPxTransform._limit_slot(limit_type)
        return value[slot]

    def setLimit(self, limit_type, value):
        state, fn = self._limit_state()
        slot = MPxTransform._limit_slot(limit_type)
        state[slot] = float(value)
        self._store_limit_state(state)
        return None

    def enableLimit(self, limit_type, flag):
        state, fn = self._limit_state()
        slot = MPxTransform._limit_slot(limit_type)
        n = len(_om1.MFnTransform._limit_defaults)
        state[n + slot] = 1.0 if flag else 0.0
        self._store_limit_state(state)
        return None

    # Setting a channel through the plug, and the state the transform writes back to its node.

    def validateAndSetValue(self, plug, handle, *args):
        try:
            _om2.MPlug.setMDataHandle(plug, handle)
        except Exception:
            return 1
        return None

    def updateMatrixAttrs(self, *args):
        attr = next((a for a in args if isinstance(a, _om2.MObject) and a._kind == "attr"), None)
        obj = self.thisMObject()
        if not isinstance(obj, _om1.MObject) or obj.isNull() or not obj.hasFn(_om1.MFn.kTransform):
            return None
        fn = _om1.MFnTransform(obj)
        xf = self._matrix()
        wanted = attr._attr if isinstance(getattr(attr, "_attr", None), dict) else (attr._attr if attr is not None else None)
        wanted = wanted or ""
        if not wanted or wanted == "translate":
            fn.setTranslation(_om1._to1(_om2.MTransformationMatrix.translation(xf)))
        if not wanted or wanted == "rotate":
            fn.setRotation(_om1._to1(_om2.MTransformationMatrix.rotation(xf, False)))
        if not wanted or wanted == "scale":
            fn.setScale(_om1._to1(_om1.MVector(*_om2.MTransformationMatrix.scale(xf))))
        if not wanted or wanted == "shear":
            fn.setShear(_om1._to1(_om1.MVector(*_om2.MTransformationMatrix.shear(xf))))
        if not wanted or wanted == "rotatePivot":
            fn.setRotatePivot(_om1._to1(_om2.MTransformationMatrix.rotatePivot(xf)), _om1.MSpace.kTransform, False)
        if not wanted or wanted == "scalePivot":
            fn.setScalePivot(_om1._to1(_om2.MTransformationMatrix.scalePivot(xf)), _om1.MSpace.kTransform, False)
        if not wanted or wanted == "rotatePivotTranslate":
            fn.setRotatePivotTranslation(_om1._to1(_om2.MTransformationMatrix.rotatePivotTranslation(xf)))
        if not wanted or wanted == "scalePivotTranslate":
            fn.setScalePivotTranslation(_om1._to1(_om2.MTransformationMatrix.scalePivotTranslation(xf)))
        return None

    def copyInternalData(self, other):
        source = getattr(other, "_xform", None)
        if source is None:
            return None
        self._xform = MPxTransformationMatrix(source)
        self._limit_values = list(other._limit_values) if getattr(other, "_limit_values", None) is not None else None
        return None

    @staticmethod
    def mustCallValidateAndSet(attribute):
        name = getattr(getattr(attribute, "_attr", None), "name", None) or str(attribute)
        MPxTransform._must_validate.add(name)
        return None

    @staticmethod
    def setNonAffineMatricesEnabled(enabled):
        MPxTransform._non_affine = bool(enabled)
        return None

    @staticmethod
    def isNonAffineMatricesEnabled(status=None):
        _om1._ns_status(status)
        return MPxTransform._non_affine


for _n in (
    "kAssembly", "kBlendShape", "kCameraSetNode", "kClientDeviceNode", "kConstraintNode", "kDeformerNode",
    "kDependNode", "kEmitterNode", "kFieldNode", "kFluidEmitterNode", "kGeometryFilter", "kHardwareShader",
    "kHwShaderNode", "kIkSolverNode", "kImagePlaneNode", "kLast", "kLocatorNode", "kManipContainer",
    "kManipulatorNode", "kMotionPathNode", "kObjectSet", "kParticleAttributeMapperNode", "kSkinCluster",
    "kSpringNode", "kSurfaceShape", "kThreadedDeviceNode", "kTransformNode",
):
    setattr(MPxTransform, _n, getattr(MPxNode, _n))


_TRANSFORM_ATTRS = (
    "translate", "translateX", "translateY", "translateZ", "rotate", "rotateX", "rotateY", "rotateZ", "rotateOrder",
    "scale", "scaleX", "scaleY", "scaleZ", "shear", "shearXY", "shearXZ", "shearYZ", "rotatePivot", "rotatePivotX",
    "rotatePivotY", "rotatePivotZ", "rotatePivotTranslate", "rotatePivotTranslateX", "rotatePivotTranslateY",
    "rotatePivotTranslateZ", "scalePivot", "scalePivotX", "scalePivotY", "scalePivotZ", "scalePivotTranslate",
    "scalePivotTranslateX", "scalePivotTranslateY", "scalePivotTranslateZ", "rotateAxis", "rotateAxisX",
    "rotateAxisY", "rotateAxisZ", "transMinusRotatePivot", "inheritsTransform", "displayHandle",
    "displayScalePivot", "displayRotatePivot", "displayLocalAxis", "selectHandle", "visibility", "matrix",
    "inverseMatrix", "worldMatrix", "worldInverseMatrix", "parentMatrix", "parentInverseMatrix", "xformMatrix",
    "rotationInterpolation", "dynamics", "showManipDefault", "specifiedManipLocation", "minTransLimit",
    "maxTransLimit", "minRotLimit", "maxRotLimit", "minScaleLimit", "maxScaleLimit", "boundingBox", "center",
    "instObjGroups", "intermediateObject", "isTemplated", "objectColor", "useObjectColor", "objectColorRGB",
)
for _n in _TRANSFORM_ATTRS:
    setattr(MPxTransform, _n, _om2._builtin_attr(_n))
MPxTransform.nodeBoundingBox = _om2._builtin_attr("boundingBox")
del _n


# ---------------------------------------------------------------------------------------------------------------------
# Constraints


class MPxConstraint(MPxNode):
    """A constraint of a plug-in's own: a transform under what it drives, its compute the plug-in's."""

    kObject = 0
    kObjectRotation = 1
    kWorld = 2

    def type(self):
        return MPxNode.kConstraintNode

    def weightAttribute(self):
        return _om1.MObject()

    def targetAttribute(self):
        return _om1.MObject()

    def passiveOutputAttribute(self):
        return _om1.MObject()

    def getOutputAttributes(self, attributeArray):
        pass

    def constraintRotateOrderAttribute(self):
        return _om1.MObject()


MPxConstraint.enableRestPosition = _om2._builtin_attr("enableRestPosition")
MPxConstraint.lockOutput = _om2._builtin_attr("lockOutput")


def _attr_text(attr):
    a = getattr(attr, "_attr", None)
    if isinstance(a, dict):
        return a["name"]
    return a or ""


def _element_plug(attr, index):
    """An attribute's plug for target `index`: its own element, or its element under the array compound it sits in."""
    a = getattr(attr, "_attr", None)
    if isinstance(a, dict):
        parent = a.get("parent")
        if parent:
            spec = next((s for e in _om2._node_classes.values() for s in e["attrs"] if s["name"] == parent), None)
            if spec is not None and spec.get("array"):
                return "%s[%d].%s" % (parent, index, a["name"])
        if a.get("array"):
            return "%s[%d]" % (a["name"], index)
    return _attr_text(attr)


def _null(o):
    return o is None or (hasattr(o, "isNull") and o.isNull())


class MPxConstraintCommand(MPxCommand):
    """The command that makes a plug-in's constraint, as the reference's constraint commands do: the constraint under
    the driven object, its output onto the object, each target connected with its weight at 1."""

    kTransform = 0
    kGeometryShape = 1
    kLast = 2

    def __init__(self):
        MPxCommand.__init__(self)
        self._constraint = None

    def appendSyntax(self):
        pass

    def parseArgs(self, argList):
        pass

    def constraintTypeId(self):
        return _om1.MTypeId()

    def constraintInstancedAttribute(self):
        return _om1.MObject()

    def constraintOutputAttribute(self):
        return _om1.MObject()

    def constraintTargetInstancedAttribute(self):
        return _om1.MObject()

    def constraintTargetAttribute(self):
        return _om1.MObject()

    def constraintTargetWeightAttribute(self):
        return _om1.MObject()

    def objectAttribute(self):
        return _om1.MObject()

    def targetType(self):
        return MPxConstraintCommand.kTransform

    def createdConstraint(self, constraint):
        pass

    def setRestPosition(self, obj):
        pass

    def supportsOffset(self):
        return False

    def hasVectorFlags(self):
        return False

    def hasUpVectorFlags(self):
        return False

    def handleNewTargets(self, obj):
        pass

    def connectObjectAndConstraint(self, modifier):
        pass

    def syntax(self):
        return self._syntax_obj

    def isUndoable(self):
        # Not undoable on its own: the commands it runs are, each in the same undo step.
        return False

    def _node(self):
        return _om2._api("node.info", id=self._constraint)["full"]

    def connectTargetAttribute(self, target, index, targetAttr, constraintAttr, targetIsArray=False):
        src = "%s.%s%s" % (target.fullPathName(), _attr_text(targetAttr), "[0]" if targetIsArray else "")
        _om2._cmds.connectAttr(src, self._node() + "." + _element_plug(constraintAttr, index), force=True)

    def connectObjectAttribute(self, child, objectAttr, constraintAttr, objectIsArray=False):
        obj = "%s.%s%s" % (child.fullPathName(), _attr_text(objectAttr), "[0]" if objectIsArray else "")
        _om2._cmds.connectAttr(obj, self._node() + "." + _attr_text(constraintAttr), force=True)

    def connectTargetMatrixAttribute(self, target, index, constraintAttr):
        self.connectTargetAttribute(target, index, MPxTransform.worldMatrix, constraintAttr, False)

    def connectTarget(self, target, index):
        a, b = self.constraintTargetInstancedAttribute(), self.constraintTargetAttribute()
        if _null(a) or _null(b):
            return
        self.connectTargetAttribute(target, index, a, b, _attr_text(a) in ("worldMatrix", "worldMesh"))

    def doIt(self, args):
        names = _om2.MArgParser(self._syntax_obj or _om2.MSyntax(), args).getObjectStrings()
        if not names:
            names = _om2._cmds.ls(selection=True, long=True) or []
        if len(names) < 2:
            raise RuntimeError("(kInvalidParameter): name the targets, then the object to constrain")
        self.parseArgs(args)
        obj = names[-1]
        targets = names[:-1]
        type_name = _om2._node_type_of_id(_om2.MTypeId(self.constraintTypeId()))
        short = obj.split("|")[-1]
        made = _om2._cmds.createNode(type_name, parent=obj, name="%s_%s1" % (short, type_name))
        made = made[0] if isinstance(made, list) else made
        self._constraint = _om2._node_id_named(made)
        node = self._node()
        obj_path = _om1.MDagPath(_om2.MSelectionList().add(obj).getDagPath(0))
        inst = self.constraintInstancedAttribute()
        if not _null(inst):
            self.connectObjectAttribute(obj_path, MPxTransform.parentInverseMatrix, inst, False)
        out, obj_attr = self.constraintOutputAttribute(), self.objectAttribute()
        if not _null(out) and not _null(obj_attr):
            _om2._cmds.connectAttr(node + "." + _attr_text(out), obj_path.fullPathName() + "." + _attr_text(obj_attr), force=True)
        weight = self.constraintTargetWeightAttribute()
        for i, t in enumerate(targets):
            try:
                tp = _om1.MDagPath(_om2.MSelectionList().add(t).getDagPath(0))
            except Exception:
                continue
            self.connectTarget(tp, i)
            if not _null(weight):
                _om2._cmds.setAttr(node + "." + _element_plug(weight, i), 1.0)
        mod = _om1.MDGModifier()
        self.connectObjectAndConstraint(mod)
        mod.doIt()
        cobj = _om2._node_object(self._constraint)
        self.handleNewTargets(_om1._to1(cobj))
        self.createdConstraint(_om2._node_instances.get(self._constraint))
        MPxCommand.setResult(made)

    def undoIt(self):
        pass

    def redoIt(self):
        pass


def _constraint_syntax(creator):
    """The flags every constraint command has, then the plug-in's own (appendSyntax)."""
    syn = _om2.MSyntax()
    syn.addFlag("-w", "-weight", _om2.MSyntax.kDouble)
    syn.addFlag("-rm", "-remove")
    syn.addFlag("-n", "-name", _om2.MSyntax.kString)
    syn.addFlag("-tl", "-targetList")
    syn.addFlag("-wal", "-weightAliasList")
    syn.addFlag("-lck", "-lock", _om2.MSyntax.kBoolean)
    syn.setObjectType(_om2.MSyntax.kStringObjects, 0)
    syn.enableQuery()
    syn.enableEdit()
    probe = creator()
    if isinstance(probe, MPxConstraintCommand):
        probe._syntax_obj = syn
        probe.appendSyntax()
    return syn


# ---------------------------------------------------------------------------------------------------------------------
# IK solvers


MIkHandleGroup = _oma1.MIkHandleGroup


class MPxIkSolverNode(MPxNode):
    """An IK solver of a plug-in's own. While doSolve runs, its handle, effector and joints answer from the solve:
    their channels, matrices and positions as the solve leaves them; the rotations it sets are the answer. Nothing
    else in the scene can be reached then."""

    def __init__(self):
        MPxNode.__init__(self)
        self._group = None
        self._flags = {"rotatePlane": False, "singleChainOnly": False, "positionOnly": False, "supportJointLimits": False, "uniqueSolution": True}
        self._tolerance = 1e-5
        self._iterations = 100

    def type(self):
        return MPxNode.kIkSolverNode

    def preSolve(self):
        pass

    def doSolve(self):
        pass

    def postSolve(self, status=None):
        pass

    def solverTypeName(self):
        return getattr(self, "_type_name", "")

    def handleGroup(self):
        return self._group

    def setHandleGroup(self, group):
        self._group = group

    def rotatePlane(self):
        return self._flags["rotatePlane"]

    def setRotatePlane(self, on):
        self._flags["rotatePlane"] = bool(on)

    def singleChainOnly(self):
        return self._flags["singleChainOnly"]

    def setSingleChainOnly(self, on):
        self._flags["singleChainOnly"] = bool(on)

    def positionOnly(self):
        return self._flags["positionOnly"]

    def setPositionOnly(self, on):
        self._flags["positionOnly"] = bool(on)

    def supportJointLimits(self):
        return self._flags["supportJointLimits"]

    def setSupportJointLimits(self, on):
        self._flags["supportJointLimits"] = bool(on)

    def uniqueSolution(self):
        return self._flags["uniqueSolution"]

    def setUniqueSolution(self, on):
        self._flags["uniqueSolution"] = bool(on)

    def isSingleChainOnly(self):
        return self.singleChainOnly()

    def isPositionOnly(self):
        return self.positionOnly()

    def hasJointLimitSupport(self):
        return self.supportJointLimits()

    def hasUniqueSolution(self):
        return self.uniqueSolution()

    def groupHandlesByTopology(self):
        return True

    def funcValueTolerance(self):
        return self._tolerance

    def setFuncValueTolerance(self, t):
        self._tolerance = float(t)

    def maxIterations(self):
        return self._iterations

    def setMaxIterations(self, n):
        self._iterations = int(n)

    def toWorldSpace(self):
        return _om1.MMatrix()

    def toSolverSpace(self):
        return _om1.MMatrix()


_VEC_ATTRS = {
    "translate": "t", "rotate": "r", "scale": "s", "jointOrient": "jo", "rotateAxis": "ra", "preferredAngle": "pa",
    "poleVector": "pv",
}


class _IkNode(object):
    def __init__(self, j, type_name):
        self.id = j.get("id", -1)
        self.parent = j.get("parent", 0)
        self.path = j.get("path", "")
        self.full = j.get("full", "")
        self.name = j.get("name", "")
        self.type = type_name
        self.t = [0.0, 0.0, 0.0]
        self.jo = [0.0, 0.0, 0.0]
        self.ra = [0.0, 0.0, 0.0]
        self.s = [1.0, 1.0, 1.0]
        self.is_ = [1.0, 1.0, 1.0]
        self.r = [0.0, 0.0, 0.0]
        self.pa = [0.0, 0.0, 0.0]
        self.ro = 0


class _IkScene(object):
    """The handle, its effector and its chain as the host sent them, answering the queries and commands the API's
    classes make of them while a Python solver solves. Values are in stored units (radians), as the API's commands
    are."""

    def __init__(self, a):
        self.nodes = {}
        self.chain = []
        nodes = a.get("nodes") or {}
        for nj, j in zip(nodes.get("joints") or [], a.get("joints") or []):
            n = _IkNode(nj, "joint")
            n.t, n.jo, n.ra = list(j.get("t", n.t)), list(j.get("jo", n.jo)), list(j.get("ra", n.ra))
            n.s, n.is_, n.pa = list(j.get("s", n.s)), list(j.get("is", n.is_)), list(j.get("pa", n.pa))
            n.r = list(n.pa)
            n.ro = int(j.get("ro", 0))
            self.chain.append(n.id)
            self.nodes[n.id] = n
        end = _IkNode(nodes.get("end") or {}, "joint")
        end.t = list(a.get("end") or [0.0, 0.0, 0.0])
        self.nodes[end.id] = end
        self.effector = None
        if isinstance(nodes.get("effector"), dict):
            eff = _IkNode(nodes["effector"], "ikEffector")
            eff.t = list(end.t)
            self.nodes[eff.id] = eff
            self.effector = eff.id
        h = _IkNode(nodes.get("handle") or {}, "ikHandle")
        self.nodes[h.id] = h
        self.handle = h.id
        self.parent_world = _om2.MMatrix(a["parentMatrix"]) if a.get("parentMatrix") else _om2.MMatrix()
        self.handle_world = _om2.MMatrix(a["handleMatrix"]) if a.get("handleMatrix") else _om2.MMatrix()
        self.pole = list(a.get("poleVector") or [0.0, 0.0, 0.0])
        self.twist = float(a.get("twist") or 0.0)
        self.roll = float(a.get("roll") or 0.0)

    def named(self, name):
        for n in self.nodes.values():
            if name in (n.path, n.full, n.name, "|" + n.path):
                return n
        return None

    @staticmethod
    def _t(v):
        return _om2.MMatrix([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, v[0], v[1], v[2], 1])

    @staticmethod
    def _s(v):
        return _om2.MMatrix([v[0], 0, 0, 0, 0, v[1], 0, 0, 0, 0, v[2], 0, 0, 0, 0, 1])

    def local(self, n):
        if n.type == "ikHandle":
            return self.handle_world * self.parent_of(n).inverse()
        if n.type != "joint":
            return self._t(n.t)
        E = _om2.MEulerRotation
        return (self._s(n.s) * E(n.ra[0], n.ra[1], n.ra[2]).asMatrix() * E(n.r[0], n.r[1], n.r[2], n.ro).asMatrix()
                * E(n.jo[0], n.jo[1], n.jo[2]).asMatrix() * self._s(n.is_) * self._t(n.t))

    def parent_of(self, n):
        p = self.nodes.get(n.parent)
        if p is None:
            return _om2.MMatrix() if n.type == "ikHandle" else self.parent_world
        return self.world(p)

    def world(self, n):
        if n.type == "ikHandle":
            return self.handle_world
        return self.local(n) * self.parent_of(n)

    def _info(self, n):
        return {
            "id": n.id, "name": n.name, "type": n.type, "chain": [n.type, "transform", "dagNode"], "dag": True, "owner": "",
            "path": n.path, "full": n.full, "parent": n.parent, "children": [], "intermediate": False,
        }

    def _value(self, n, attr):
        base, comp = attr, -1
        for l, sh in _VEC_ATTRS.items():
            if attr in (l, sh):
                base = l
            for c, ax in enumerate("XYZ"):
                if attr in (l + ax, sh + ax.lower()):
                    base, comp = l, c
        if base == "rotateOrder" or base == "ro":
            return n.ro
        if n.type == "ikHandle" and attr in ("twist", "twi"):
            return self.twist
        if n.type == "ikHandle" and attr in ("roll", "rol"):
            return self.roll
        v = {
            "translate": n.t, "rotate": n.r, "scale": n.s, "jointOrient": n.jo, "rotateAxis": n.ra, "preferredAngle": n.pa,
            "poleVector": self.pole if n.type == "ikHandle" else None,
        }.get(base)
        if v is None:
            # Pivots and what else the chain doesn't send: at rest.
            if attr.endswith(("Pivot", "PivotTranslate", "rp", "sp", "rpt", "spt")):
                v = [0.0, 0.0, 0.0]
            else:
                raise RuntimeError("(kInvalidParameter): only the handle's and chain's channels answer while a solver solves")
        return v[comp] if comp >= 0 else [tuple(v)]

    def query(self, op, kw):
        if op in ("node.info", "dag.matrices"):
            n = self.nodes.get(kw.get("id"))
            if n is None:
                raise RuntimeError("(kInvalidParameter): only the handle and its chain answer while a solver solves")
            if op == "node.info":
                return self._info(n)
            flat = lambda m: [m[i] for i in range(16)]
            return {"world": flat(self.world(n)), "parent": flat(self.parent_of(n)), "local": flat(self.local(n))}
        if op == "node.find":
            n = self.named(kw.get("name", ""))
            if n is None:
                raise RuntimeError("(kInvalidParameter): No object matches name: %s" % (kw.get("name"),))
            return n.id
        if op == "node.exists":
            return kw.get("id") in self.nodes
        if op == "plug.info":
            node, _, attr = kw.get("name", "").partition(".")
            n = self.named(node)
            if n is None:
                raise RuntimeError("(kInvalidParameter): no such plug while a solver solves")
            v = self._value(n, attr)
            return {
                "long": attr, "short": attr, "type": "vec3" if isinstance(v, list) else "float", "node": n.id, "component": -1,
                "element": -1, "name": kw["name"], "locked": False, "children": [], "childShort": [], "array": False,
                "input": True, "output": False, "keyable": True, "storable": True, "hidden": False, "channelBox": False,
                "user": False, "color": False, "enum": [], "nice": "", "default": None,
            }
        raise RuntimeError("(kFailure): %s can't run while a solver solves" % (op,))

    def command(self, name, args, kwargs):
        if name == "getAttr":
            node, _, attr = str(args[0]).partition(".")
            n = self.named(node)
            if n is None:
                raise RuntimeError("(kInvalidParameter): only the handle's and chain's channels answer while a solver solves")
            v = self._value(n, attr)
            # The commands give rotations in degrees; the scene keeps them in radians.
            if n.type == "joint" and attr in ("rotate", "r", "rotateX", "rx", "rotateY", "ry", "rotateZ", "rz"):
                if isinstance(v, list):
                    return [tuple(_math.degrees(a) for a in v[0])]
                return _math.degrees(v)
            return v
        if name == "setAttr":
            node, _, attr = str(args[0]).partition(".")
            n = self.named(node)
            v = [float(x) for x in args[1:]]
            comp = {"rotateX": 0, "rx": 0, "rotateY": 1, "ry": 1, "rotateZ": 2, "rz": 2}.get(attr, -1)
            if n is None or n.type != "joint" or (attr not in ("rotate", "r") and comp < 0) or not v:
                raise RuntimeError("(kInvalidParameter): a solver sets only its joints' rotations")
            if comp >= 0:
                n.r[comp] = _math.radians(v[0])
            else:
                n.r = [_math.radians(x) for x in v[:3]]
            return None
        if name == "ls" and args and not kwargs.get("selection", kwargs.get("sl")):
            n = self.named(str(args[0]))
            return [n.full] if n else []
        if name == "xform" and (kwargs.get("query") or kwargs.get("q")):
            n = self.named(str(args[0]))
            if n is None:
                raise RuntimeError("(kInvalidParameter): a solver can only ask where its handle and joints are")
            world = kwargs.get("worldSpace", kwargs.get("ws"))
            m = self.world(n) if world else self.local(n)
            return [m[12], m[13], m[14]]
        if name == "ikHandle" and (kwargs.get("query") or kwargs.get("q")):
            if kwargs.get("startJoint", kwargs.get("sj")) and self.chain:
                return self.nodes[self.chain[0]].full
            if kwargs.get("endEffector", kwargs.get("ee")) and self.effector is not None:
                return self.nodes[self.effector].full
        raise RuntimeError("(kFailure): %s can't run while a solver solves" % (name,))


_ik_solvers = {}


def _hook_ik_solve(self, type_name, input):
    """A Python solver's solve: its preSolve, doSolve and postSolve on the chain the host sent; the rotates back."""
    e = _om2._node_classes.get(type_name)
    if e is None:
        return ""
    import json

    sc = _IkScene(json.loads(input))
    inst = _ik_solvers.get(type_name)
    if inst is None:
        inst = e["creator"]()
        inst._node_id = 0
        inst._type_name = type_name
        _ik_solvers[type_name] = inst
    inst.setHandleGroup(MIkHandleGroup([sc.handle]))
    _om2._compute_local.ctx = {"query": sc.query, "command": sc.command}
    try:
        inst.preSolve()
        inst.doSolve()
        inst.postSolve()
    except Exception as ex:
        _om2._show_traceback(ex)
        _om2._az.write("# Error: %s: %s #" % (type(ex).__name__, ex), 2)
        return ""
    finally:
        _om2._compute_local.ctx = None
        inst.setHandleGroup(None)
    return json.dumps({"rotate": [sc.nodes[j].r for j in sc.chain]})


_om2._Hooks.ik_solve = _hook_ik_solve


# ---------------------------------------------------------------------------------------------------------------------
# Registration


class MFnPlugin(_om2.MFnPlugin):
    """MFnPlugin(mobject, vendor, version, requiredApiVersion)."""

    def registerCommand(self, name, creator, syntaxCreator=None):
        _om2.MFnPlugin.registerCommand(self, name, creator, syntaxCreator)

    def deregisterCommand(self, name):
        _om2.MFnPlugin.deregisterCommand(self, name)

    def registerNode(self, name, typeId, creator, initialize=None, nodeType=MPxNode.kDependNode, classification=None):
        _om2.MFnPlugin.registerNode(self, name, typeId, creator, initialize, nodeType, classification)

    def deregisterNode(self, typeId):
        _om2.MFnPlugin.deregisterNode(self, typeId)

    def registerTransform(self, name, typeId, creator, initialize, matrixCreator=None, matrixId=None, classification=None):
        """A transform and the transformation matrix its createTransformationMatrix makes."""
        kind = _om2._HOST_KINDS[MPxNode.kTransformNode]
        extra = {"matrix_creator": matrixCreator, "matrix_id": _om2.MTypeId(matrixId) if matrixId is not None else None}
        _om2.MFnPlugin._register(self, name, typeId, creator, initialize, kind, extra)

    def matrixTypeIdFromXformId(self, xformId):
        tid = _om2.MTypeId(xformId)
        for e in _om2._node_classes.values():
            if e["id"] == tid and e.get("matrix_id") is not None:
                return _om1.MTypeId(e["matrix_id"])
        return _om1.MTypeId(MPxTransformationMatrix.baseTransformationMatrixId)

    def registerShape(self, name, typeId, creator, initialize, uiCreator=None, classification=None):
        _om2.MFnPlugin.registerShape(self, name, typeId, creator, initialize, uiCreator, classification)

    def registerData(self, name, typeId, creator, dataType=0):
        _om2.MFnPlugin.registerData(self, name, typeId, creator, dataType)

    def deregisterData(self, typeId):
        _om2.MFnPlugin.deregisterData(self, typeId)

    def registerConstraintCommand(self, name, creator):
        """The constraint's command: the flags every constraint command has, then the plug-in's own."""
        syn = _constraint_syntax(creator)
        _om2.MFnPlugin.registerCommand(self, name, creator, lambda: syn)

    def deregisterConstraintCommand(self, name):
        _om2.MFnPlugin.deregisterCommand(self, name)

    def registerIkSolver(self, *args):
        raise RuntimeError("(kFailure): registerIkSolver is obsolete in the reference: register the solver as a node, with MPxNode.kIkSolverNode")

    def deregisterIkSolver(self, *args):
        raise RuntimeError("(kFailure): deregisterIkSolver is obsolete in the reference: deregister the solver node")


# ---------------------------------------------------------------------------------------------------------------------
# Motion paths


def _mp_num(long, short, kind, default):
    return _om1._to1(_om2.MFnNumericAttribute().create(long, short, kind, default))


def _mp_unit(long, short, kind, default=0.0):
    return _om1._to1(_om2.MFnUnitAttribute().create(long, short, kind, default))


def _mp_enum(long, short, fields, default=0):
    fn = _om2.MFnEnumAttribute()
    made = fn.create(long, short, default)
    for i, name in enumerate(fields):
        fn.addField(name, i)
    return _om1._to1(made)


def _mp_message(long, short):
    return _om1._to1(_om2.MFnMessageAttribute().create(long, short))


def _mp_matrix(long, short):
    return _om1._to1(_om2.MFnMatrixAttribute().create(long, short))


def _mp_compound(long, short, children):
    fn = _om2.MFnCompoundAttribute()
    made = fn.create(long, short)
    for child in children:
        fn.addChild(child)
    return _om1._to1(made)


def _mp_data_value(data, name, short):
    """A value from a data block (or a plain mapping) under its long or short name."""
    values = getattr(data, "_values", None)
    if values is None and isinstance(data, dict):
        values = data
    if values is None:
        return None
    for key in (name, short):
        if key in values:
            return values[key]
    return None


def _mp_curve(data):
    value = _mp_data_value(data, "pathGeometry", "pg")
    if value is None:
        return None
    for getter in ("asMObject",):
        if hasattr(value, getter):
            try:
                value = getattr(value, getter)()
            except Exception:
                return None
            break
    if isinstance(value, _om1.MDagPath):
        path = _om1.MDagPath(value)
        if path.hasFn(_om1.MFn.kTransform):
            path.extendToShape()
        if not path.hasFn(_om1.MFn.kNurbsCurve):
            return None
        return _om2.MFnNurbsCurve(path)
    if isinstance(value, _om1.MObject) and not value.isNull() and value.hasFn(_om1.MFn.kNurbsCurve):
        return _om2.MFnNurbsCurve(value)
    return None


def _mp_rotate(vector, axis, angle):
    """`vector` turned by `angle` radians about the unit `axis`."""
    if angle == 0.0:
        return _om1.MVector(vector)
    half = 0.5 * angle
    length = axis.length()
    if length == 0.0:
        return _om1.MVector(vector)
    ux, uy, uz = axis[0] / length * _math.sin(half), axis[1] / length * _math.sin(half), axis[2] / length * _math.sin(half)
    w = _math.cos(half)
    vx, vy, vz = vector[0], vector[1], vector[2]
    tx = 2.0 * (uy * vz - uz * vy)
    ty = 2.0 * (uz * vx - ux * vz)
    tz = 2.0 * (ux * vy - uy * vx)
    return _om1.MVector(
        vx + w * tx + (uy * tz - uz * ty),
        vy + w * ty + (uz * tx - ux * tz),
        vz + w * tz + (ux * ty - uy * tx),
    )


class MPxMotionPathNode(MPxNode):
    """A motion path node's path frame.

    The host has motionPath nodes, but a plug-in node registered as a motion path node is not driven by the host's
    path evaluation, so the calls here do the path work themselves from the block's pathGeometry: the curve is sampled
    by arc length and the frame is built from its tangent and the world up. A block without a curve gives the
    identity frame. pathGeometry is a message attribute in this build because the host has no typed NURBS-data
    attribute channel.
    """

    kUpScene = 0
    kUpObject = 1
    kUpObjectRotation = 2
    kUpVector = 3
    kUpNormal = 4

    uValue = _mp_num("uValue", "u", _om2.MFnNumericData.kDouble, 0.0)
    frontTwist = _mp_unit("frontTwist", "ft", _om2.MFnUnitAttribute.kAngle)
    upTwist = _mp_unit("upTwist", "ut", _om2.MFnUnitAttribute.kAngle)
    sideTwist = _mp_unit("sideTwist", "st", _om2.MFnUnitAttribute.kAngle)
    flowNode = _mp_message("flowNode", "fn")
    pathGeometry = _mp_message("pathGeometry", "pg")
    positionMarkerTime = _mp_unit("positionMarkerTime", "pmt", _om2.MFnUnitAttribute.kTime)
    orientationMarkerTime = _mp_unit("orientationMarkerTime", "omt", _om2.MFnUnitAttribute.kTime)
    follow = _mp_num("follow", "fol", _om2.MFnNumericData.kBoolean, True)
    normal = _mp_num("normal", "n", _om2.MFnNumericData.k3Float, [0.0, 1.0, 0.0])
    inverseUp = _mp_num("inverseUp", "iu", _om2.MFnNumericData.kBoolean, False)
    inverseFront = _mp_num("inverseFront", "if", _om2.MFnNumericData.kBoolean, False)
    frontAxis = _mp_enum("frontAxis", "fa", ["x", "y", "z"], 1)
    upAxis = _mp_enum("upAxis", "ua", ["x", "y", "z"], 2)
    worldUpType = _mp_enum("worldUpType", "wut", ["scene", "object", "objectrotation", "vector", "normal"], 0)
    worldUpVector = _mp_num("worldUpVector", "wuv", _om2.MFnNumericData.k3Float, [0.0, 1.0, 0.0])
    worldUpMatrix = _mp_matrix("worldUpMatrix", "wum")
    bank = _mp_num("bank", "b", _om2.MFnNumericData.kBoolean, False)
    bankScale = _mp_num("bankScale", "bs", _om2.MFnNumericData.kDouble, 1.0)
    bankThreshold = _mp_num("bankThreshold", "bt", _om2.MFnNumericData.kDouble, 0.0)
    fractionMode = _mp_num("fractionMode", "fm", _om2.MFnNumericData.kBoolean, False)
    updateOrientationMarkers = _mp_num("updateOrientationMarkers", "uom", _om2.MFnNumericData.kBoolean, True)
    allCoordinates = _om1._to1(_om2.MFnNumericAttribute().createPoint("allCoordinates", "ac"))
    xCoordinate = _mp_num("xCoordinate", "xc", _om2.MFnNumericData.kDouble, 0.0)
    yCoordinate = _mp_num("yCoordinate", "yc", _om2.MFnNumericData.kDouble, 0.0)
    zCoordinate = _mp_num("zCoordinate", "zc", _om2.MFnNumericData.kDouble, 0.0)
    orientMatrix = _mp_matrix("orientMatrix", "om")
    rotateX = _mp_unit("rotateX", "rx", _om2.MFnUnitAttribute.kAngle)
    rotateY = _mp_unit("rotateY", "ry", _om2.MFnUnitAttribute.kAngle)
    rotateZ = _mp_unit("rotateZ", "rz", _om2.MFnUnitAttribute.kAngle)
    rotate = _mp_compound("rotate", "r", (rotateX, rotateY, rotateZ))
    rotateOrder = _mp_enum("rotateOrder", "ro", ["xyz", "yzx", "zxy", "xzy", "yxz", "zyx"], 0)

    def __init__(self):
        MPxNode.__init__(self)

    def type(self):
        return MPxNode.kMotionPathNode

    def _frame(self, data, f, worldUp=None):
        """The point, front, side and up at fraction f: the curve's tangent and a world-up frame."""
        front = _om1.MVector(0.0, 0.0, 1.0)
        side = _om1.MVector(1.0, 0.0, 0.0)
        up = _om1.MVector(0.0, 1.0, 0.0)
        point = _om1.MPoint()
        curve = _mp_curve(data)
        if curve is not None:
            f = float(f)
            f = 0.0 if f < 0.0 else (1.0 if f > 1.0 else f)
            total = float(curve.length())
            param = float(curve.findParamFromLength(f * total))
            point = _om1.MPoint(curve.getPointAtParam(param))
            tangent = _om1.MVector(curve.tangent(param))
            if tangent.length() > 0.0:
                front = tangent.normal()
        world = _om1.MVector(worldUp) if worldUp is not None else _om1.MVector(0.0, 1.0, 0.0)
        if world.length() == 0.0:
            world = _om1.MVector(0.0, 1.0, 0.0)
        up = world - front * (world * front)
        if up.length() < 1e-8:
            up = _om1.MVector(0.0, 0.0, 1.0) - front * (_om1.MVector(0.0, 0.0, 1.0) * front)
        if up.length() < 1e-8:
            up = _om1.MVector(1.0, 0.0, 0.0)
        up = up.normal()
        side = (up ^ front).normal()
        return point, front, side, up

    def position(self, data, f, status=None):
        point, _, _, _ = self._frame(data, f)
        return point

    def getVectors(self, data, f, front, side, up, worldUp=None):
        _, f0, s0, u0 = self._frame(data, f, worldUp)
        _om1._copy(front, f0)
        _om1._copy(side, s0)
        _om1._copy(up, u0)
        return None

    def banking(self, data, f, worldUp, bankScale, bankLimit, status=None):
        _, front, _, up = self._frame(data, f, worldUp)
        w = _om1.MVector(worldUp)
        w = w - front * (w * front)
        if w.length() < 1e-8:
            return _om1.MQuaternion()
        w = w.normal()
        cross = up ^ w
        angle = _math.atan2(cross * front, up * w) * float(bankScale)
        limit = abs(float(bankLimit))
        if limit > 0.0:
            angle = max(-limit, min(limit, angle))
        return _om1.MQuaternion(angle, front)

    def evaluatePath(self, data, u, uRange, wraparound, sideOffset, upOffset, follow, inverseFront, inverseUp,
                     frontAxis, upAxis, frontTwist, upTwist, sideTwist, bank, bankScale, bankLimit,
                     resultPosition, resultOrientation):
        span = float(uRange)
        f = 0.0 if span == 0.0 else float(u) / span
        if wraparound:
            f = self.wraparoundFractionalValue(f)
        point, front, side, up = self._frame(data, f)
        if not follow:
            front, side, up = _om1.MVector(0.0, 0.0, 1.0), _om1.MVector(1.0, 0.0, 0.0), _om1.MVector(0.0, 1.0, 0.0)
        if inverseFront:
            front = -front
        if inverseUp:
            up = -up
        point = point + side * float(sideOffset) + up * float(upOffset)
        if frontTwist:
            side = _mp_rotate(side, front, float(frontTwist))
            up = _mp_rotate(up, front, float(frontTwist))
        if upTwist:
            front = _mp_rotate(front, up, float(upTwist))
            side = _mp_rotate(side, up, float(upTwist))
        if sideTwist:
            front = _mp_rotate(front, side, float(sideTwist))
            up = _mp_rotate(up, side, float(sideTwist))
        if bank:
            q = self.banking(data, f, _om1.MVector(0.0, 1.0, 0.0), bankScale, bankLimit)
            axis = _om1.MVector(q.x, q.y, q.z)
            if axis.length() > 0.0:
                angle = 2.0 * _math.atan2(axis.length(), q.w)
                side = _mp_rotate(side, axis, angle)
                up = _mp_rotate(up, axis, angle)
        _om1._copy(resultPosition, point)
        _om1._copy(resultOrientation, self.matrix(front, side, up, int(frontAxis), int(upAxis)))
        return None

    def parametricToFractional(self, u, status=None):
        # The path parameter and the fraction cover the same 0..1 span here.
        return float(u)

    def fractionalToParametric(self, f, status=None):
        return float(f)

    def wraparoundFractionalValue(self, f, status=None):
        f = float(f)
        if f < 0.0:
            return f - _math.floor(f)
        if f > 1.0:
            return f - _math.floor(f)
        return f

    def matrix(self, front, side, up, frontAxisIdx=1, upAxisIdx=2, status=None):
        if frontAxisIdx == upAxisIdx or not 0 <= frontAxisIdx < 3 or not 0 <= upAxisIdx < 3:
            raise RuntimeError("(kInvalidParameter): The front and up axes must be two different axes")
        rows = [None, None, None]
        f = _om1.MVector(front).normal()
        u = _om1.MVector(up)
        u = (u - f * (u * f))
        if u.length() < 1e-8:
            u = _om1.MVector(1.0, 0.0, 0.0) - f * (_om1.MVector(1.0, 0.0, 0.0) * f)
        if u.length() < 1e-8:
            u = _om1.MVector(0.0, 0.0, 1.0) - f * (_om1.MVector(0.0, 0.0, 1.0) * f)
        u = u.normal()
        rows[int(frontAxisIdx)] = f
        rows[int(upAxisIdx)] = u
        free = 3 - int(frontAxisIdx) - int(upAxisIdx)
        first, second = int(frontAxisIdx), int(upAxisIdx)
        # The remaining axis is the cross that makes the three right handed.
        cross = f ^ u if (first, second, free) in ((1, 2, 0), (2, 0, 1), (0, 1, 2)) else u ^ f
        rows[free] = cross.normal()
        return _om1.MMatrix([
            rows[0][0], rows[0][1], rows[0][2], 0.0,
            rows[1][0], rows[1][1], rows[1][2], 0.0,
            rows[2][0], rows[2][1], rows[2][2], 0.0,
            0.0, 0.0, 0.0, 1.0,
        ])
# Geometry iterators and file resolvers


class MPxGeometryIterator:
    """A geometry iterator as a plug-in shapes it: a component list, a point cursor and its user geometry.

    The base forms are the documented defaults: the cursor walks the component list, point() is the origin and
    setPoint() has nowhere to write. A subclass overrides the geometry calls for the shape it iterates.
    """

    def __init__(self, userGeometry=None, components=None):
        self._geometry = userGeometry
        self._components = _component_list(components)
        self._object = None
        self._current = 0
        self._max = len(self._components)

    @staticmethod
    def className():
        return "MPxGeometryIterator"

    def isDone(self):
        return self._current >= self._max

    def next(self):
        if self._current < self._max:
            self._current += 1
        return _om1.MStatus()

    def reset(self):
        self._current = 0

    def component(self, component):
        if not self._components:
            return None
        at = min(self._current, len(self._components) - 1)
        try:
            _om1._copy(component, self._components[at])
        except Exception:
            pass
        return None

    def hasPoints(self):
        return True

    def iteratorCount(self):
        return self._max

    def point(self):
        return _om1.MPoint(0.0, 0.0, 0.0)

    def setPoint(self, point):
        return None

    def setPointGetNext(self, point):
        at = self._current
        self.setPoint(point)
        self.next()
        return at

    def index(self):
        return self._current

    def hasNormals(self):
        return False

    def indexUnsimplified(self):
        return self._current

    def currentPoint(self):
        return self._current

    def setCurrentPoint(self, point):
        self._current = int(point)
        return None

    def maxPoints(self):
        return self._max

    def setMaxPoints(self, count):
        self._max = int(count)
        return None

    def setObject(self, shape):
        self._object = shape
        return None

    def geometry(self):
        return self._geometry


def _component_list(components):
    """The iterator's components as a plain list, from an MObjectArray, one MObject or any sequence."""
    if components is None:
        return []
    if isinstance(components, _om2.MObject):
        return [components]
    try:
        return list(components)
    except TypeError:
        return [components]


# A resolver instance handed out by name or scheme is kept so that the same registration answers the same object.
_URI_RESOLVER_INSTANCES = {}


def _uri_resolver_registrations():
    """Every registered URI resolver, as (name, scheme, creator), across the plug-ins the host has loaded."""
    found = []
    plugins = getattr(_om2, "_plugins", {}) or {}
    for plugin in plugins.values():
        entries = (plugin.get("registrations") or {}).get("uriResolvers") or {}
        for name, entry in entries.items():
            found.append((str(name), str(entry.get("scheme", "")), entry.get("creator")))
    return found


def _uri_resolver_instance(name, scheme, creator):
    key = (name, scheme)
    held = _URI_RESOLVER_INSTANCES.get(key)
    if isinstance(held, MPxFileResolver):
        return held
    made = None
    if isinstance(creator, MPxFileResolver):
        made = creator
    elif callable(creator):
        try:
            made = creator()
        except Exception:
            made = None
    if not isinstance(made, MPxFileResolver):
        return None
    made._resolver_name = name
    _URI_RESOLVER_INSTANCES[key] = made
    return made


class MPxFileResolver:
    """A URI's file resolver. The host has no URI resolver in its file path, so the base calls answer the empty
    string and the registry only reports what a plug-in registered."""

    kNone = 1 << 0
    kInput = 1 << 1

    def __init__(self):
        self._resolver_name = ""

    @staticmethod
    def className():
        return "MPxFileResolver"

    def resolveURI(self, uriValue, mode=None, status=None):
        if status is not None:
            _om1._st(status)
        return ""

    def resolveURIWithContext(self, uriValue, mode=None, contextNodeFullName="", status=None):
        if status is not None:
            _om1._st(status)
        return ""

    def uriScheme(self):
        return ""

    def resolverName(self):
        return self._resolver_name

    def performAfterSaveURI(self, uriValue, resolvedFullPath):
        return None

    @staticmethod
    def findURIResolverByScheme(uriScheme):
        for name, scheme, creator in _uri_resolver_registrations():
            if scheme == str(uriScheme):
                return _uri_resolver_instance(name, scheme, creator)
        return None

    @staticmethod
    def findURIResolverByName(resolverName):
        for name, scheme, creator in _uri_resolver_registrations():
            if name == str(resolverName):
                return _uri_resolver_instance(name, scheme, creator)
        return None

    @staticmethod
    def getURIResolversByScheme():
        return _om1.MStringArray([scheme for _, scheme, _ in _uri_resolver_registrations() if scheme])

    @staticmethod
    def getURIResolversByName():
        return _om1.MStringArray([name for name, _, _ in _uri_resolver_registrations()])

    @staticmethod
    def numURIResolvers():
        return len(_uri_resolver_registrations())
# ---------------------------------------------------------------------------------------------------------------------
# Cache formats


def _ok():
    return _om1.MStatus(_om1.MStatus.kSuccess)


def _bad(code=None):
    return _om1.MStatus(_om1.MStatus.kFailure if code is None else code)


def _fill_string(out, text):
    if out is None:
        return
    if isinstance(out, list):
        out[:] = [text]
    else:
        _om1._copy(out, _om1.MString(text))


def _out_value(out, value):
    """Writes a value through a 1.0 out argument: a sequence, a pointer, an MStatus or a slot with a v list."""
    if out is None:
        return
    if isinstance(out, list):
        out[:] = [value]
    elif hasattr(out, "v") and isinstance(getattr(out, "v"), list):
        out.v[:] = [value]
    elif hasattr(out, "_code"):
        out._code = value
    elif isinstance(out, _om1.MStatus):
        out._code = value
    else:
        try:
            out[0] = value
        except Exception:
            pass


class MPxCacheFormat:
    """A geometry cache file format: the stream, its header, chunks, times, arrays and channel names.

    The host keeps a real stream in the layout this base class defines, so a script can write a cache file with the
    documented calls and read it back. A format that carries its own layout subclasses this and replaces the calls it
    needs. Description files are not part of a host cache read, so the description calls report failure.
    """

    kRead = 0
    kWrite = 1
    kReadWrite = 2

    _MAGIC = b"AZCACHE1\0"

    def __init__(self):
        self._stream = None
        self._mode = None
        self._name = ""
        self._version = ""
        self._start = 0.0
        self._end = 0.0
        self._last_size = 0

    @staticmethod
    def className():
        return "MPxCacheFormat"

    def open(self, fileName, mode):
        self.close()
        path = str(fileName)
        mode = int(mode)
        try:
            if mode == MPxCacheFormat.kRead:
                stream = open(path, "rb")
            elif mode == MPxCacheFormat.kWrite:
                stream = open(path, "wb")
            elif mode == MPxCacheFormat.kReadWrite:
                import os

                stream = open(path, "r+b") if os.path.exists(path) else open(path, "w+b")
            else:
                return _bad(_om1.MStatus.kInvalidParameter)
        except OSError:
            return _bad()
        self._stream = stream
        self._mode = mode
        self._name = path
        return _ok()

    def close(self):
        if self._stream is not None:
            try:
                self._stream.close()
            except OSError:
                pass
        self._stream = None
        self._mode = None
        return None

    def isValid(self):
        if self._stream is None or self._stream.closed:
            return _bad()
        return _ok()

    def rewind(self):
        if self._stream is None:
            return _bad()
        try:
            self._stream.seek(0)
        except OSError:
            return _bad()
        return _ok()

    def extension(self):
        return ""

    # Stream helpers

    def _write(self, data):
        if self._stream is None:
            return False
        try:
            self._stream.write(data)
            return True
        except OSError:
            return False

    def _read(self, size):
        if self._stream is None:
            return None
        try:
            data = self._stream.read(size)
        except OSError:
            return None
        return data if len(data) == size else None

    def _tag(self):
        return self._read(1)

    def _write_string(self, text):
        raw = str(text).encode("utf-8")
        return self._write(_struct.pack("<I", len(raw)) + raw)

    def _read_string(self):
        head = self._read(4)
        if head is None:
            return None
        size = _struct.unpack("<I", head)[0]
        raw = self._read(size)
        if raw is None:
            return None
        return raw.decode("utf-8")

    def _skip(self, tag):
        if tag in (b"T", b"i"):
            return self._read(8 if tag == b"T" else 4) is not None
        if tag in (b"D", b"F", b"I", b"C"):
            head = self._read(4)
            if head is None:
                return False
            count = _struct.unpack("<I", head)[0]
            size = {b"D": 8, b"F": 4, b"I": 4, b"C": 1}[tag] * count
            return self._read(size) is not None
        if tag in (b"V", b"W"):
            head = self._read(4)
            if head is None:
                return False
            count = _struct.unpack("<I", head)[0]
            return self._read((24 if tag == b"V" else 12) * count) is not None
        return tag in (b"B", b"E")

    # Header and chunks

    def writeHeader(self, version, startTime, endTime):
        self._version = str(version)
        self._start = float(startTime.value if hasattr(startTime, "value") else startTime)
        self._end = float(endTime.value if hasattr(endTime, "value") else endTime)
        if not self._write(MPxCacheFormat._MAGIC):
            return _bad()
        if not self._write_string(self._version):
            return _bad()
        if not self._write(_struct.pack("<dd", self._start, self._end)):
            return _bad()
        return _ok()

    def readHeader(self):
        if self._read(len(MPxCacheFormat._MAGIC)) != MPxCacheFormat._MAGIC:
            return _bad()
        version = self._read_string()
        times = self._read(16)
        if version is None or times is None:
            return _bad()
        self._version = version
        self._start, self._end = _struct.unpack("<dd", times)
        return _ok()

    def beginWriteChunk(self):
        self._write(b"B")
        return None

    def endWriteChunk(self):
        self._write(b"E")
        return None

    def beginReadChunk(self):
        return _ok() if self._tag() == b"B" else _bad(_om1.MStatus.kEndOfFile)

    def endReadChunk(self):
        return _ok() if self._tag() == b"E" else _bad(_om1.MStatus.kEndOfFile)

    # Times

    def writeTime(self, time):
        value = float(time.value if hasattr(time, "value") else time)
        return _ok() if self._write(b"T" + _struct.pack("<d", value)) else _bad()

    def readTime(self, time):
        if self._tag() != b"T":
            return _bad(_om1.MStatus.kEndOfFile)
        raw = self._read(8)
        if raw is None:
            return _bad(_om1.MStatus.kEndOfFile)
        _om1._put_time(time, _struct.unpack("<d", raw)[0])
        return _ok()

    def findTime(self, time, foundTime):
        target = float(time.value if hasattr(time, "value") else time)
        while True:
            at = self._stream.tell() if self._stream is not None else 0
            tag = self._tag()
            if tag is None:
                return _bad(_om1.MStatus.kEndOfFile)
            if tag == b"T":
                raw = self._read(8)
                if raw is None:
                    return _bad(_om1.MStatus.kEndOfFile)
                value = _struct.unpack("<d", raw)[0]
                if value >= target:
                    self._stream.seek(at)
                    _om1._put_time(foundTime, value)
                    return _ok()
            elif not self._skip(tag):
                return _bad(_om1.MStatus.kEndOfFile)

    def readNextTime(self, foundTime):
        while True:
            tag = self._tag()
            if tag is None:
                return _bad(_om1.MStatus.kEndOfFile)
            if tag == b"T":
                raw = self._read(8)
                if raw is None:
                    return _bad(_om1.MStatus.kEndOfFile)
                _om1._put_time(foundTime, _struct.unpack("<d", raw)[0])
                return _ok()
            if not self._skip(tag):
                return _bad(_om1.MStatus.kEndOfFile)

    def readArraySize(self):
        return self._last_size

    # Arrays

    def _write_values(self, tag, values, fmt, each):
        values = list(values)
        self._last_size = len(values)
        if not self._write(tag + _struct.pack("<I", len(values))):
            return _bad()
        if not values:
            return _ok()
        flat = [x for value in values for x in value] if each > 1 else values
        if not self._write(_struct.pack("<%d%s" % (len(flat), fmt), *flat)):
            return _bad()
        return _ok()

    def writeDoubleArray(self, array):
        return self._write_values(b"D", array, "d", 1)

    def writeFloatArray(self, array):
        return self._write_values(b"F", array, "f", 1)

    def writeIntArray(self, array):
        return self._write_values(b"I", array, "i", 1)

    def writeDoubleVectorArray(self, array):
        return self._write_values(b"V", [[v[0], v[1], v[2]] for v in array], "d", 3)

    def writeFloatVectorArray(self, array):
        return self._write_values(b"W", [[v[0], v[1], v[2]] for v in array], "f", 3)

    def writeInt32(self, value):
        return _ok() if self._write(b"i" + _struct.pack("<i", int(value))) else _bad()

    def _read_array(self, tag, fmt, each, size):
        if self._tag() != tag:
            return None
        head = self._read(4)
        if head is None:
            return None
        count = _struct.unpack("<I", head)[0]
        self._last_size = count
        if count != int(size):
            self._read((_struct.calcsize(fmt)) * each * count)
            return None
        raw = self._read(_struct.calcsize(fmt) * each * count)
        if raw is None:
            return None
        values = list(_struct.unpack("<%d%s" % (count * each, fmt), raw))
        if each == 1:
            return values
        return [values[i : i + each] for i in range(0, len(values), each)]

    def readDoubleArray(self, array, size):
        values = self._read_array(b"D", "d", 1, size)
        if values is None:
            return _bad()
        _om1._arr_fill(array, values)
        return _ok()

    def readFloatArray(self, array, size):
        values = self._read_array(b"F", "f", 1, size)
        if values is None:
            return _bad()
        _om1._arr_fill(array, values)
        return _ok()

    def readIntArray(self, array, size):
        values = self._read_array(b"I", "i", 1, size)
        if values is None:
            return _bad()
        _om1._arr_fill(array, values)
        return _ok()

    def readDoubleVectorArray(self, array, arraySize):
        values = self._read_array(b"V", "d", 3, arraySize)
        if values is None:
            return _bad()
        _om1._arr_fill(array, [_om1.MVector(v[0], v[1], v[2]) for v in values])
        return _ok()

    def readFloatVectorArray(self, array, arraySize):
        values = self._read_array(b"W", "f", 3, arraySize)
        if values is None:
            return _bad()
        _om1._arr_fill(array, [_om1.MFloatVector(v[0], v[1], v[2]) for v in values])
        return _ok()

    def readInt32(self):
        if self._tag() != b"i":
            return 0
        raw = self._read(4)
        return 0 if raw is None else _struct.unpack("<i", raw)[0]

    # Channel names

    def writeChannelName(self, name):
        if not self._write(b"C"):
            return _bad()
        return _ok() if self._write_string(name) else _bad()

    def findChannelName(self, name):
        wanted = str(name)
        while True:
            at = self._stream.tell() if self._stream is not None else 0
            tag = self._tag()
            if tag is None:
                return _bad(_om1.MStatus.kNotFound)
            if tag == b"C":
                found = self._read_string()
                if found is None:
                    return _bad(_om1.MStatus.kNotFound)
                if found == wanted:
                    self._stream.seek(at)
                    return _ok()
            elif not self._skip(tag):
                return _bad(_om1.MStatus.kNotFound)

    def readChannelName(self, name):
        if self._tag() != b"C":
            return _bad(_om1.MStatus.kEndOfFile)
        found = self._read_string()
        if found is None:
            return _bad(_om1.MStatus.kEndOfFile)
        _fill_string(name, found)
        return _ok()

    # Descriptions

    def handlesDescription(self):
        return False

    def readDescription(self, description, descriptionFileLocation, baseFileName):
        return _bad(_om1.MStatus.kNotImplemented)

    def writeDescription(self, description, descriptionFileLocation, baseFileName):
        return _bad(_om1.MStatus.kNotImplemented)

# ---------------------------------------------------------------------------------------------------------------------
# Geometry data


class MPxGeometryData(MPxData):
    """A plug-in geometry value: a component iterator and a matrix, over the plug-in data base.

    The host has no geometry iterator to hand out, so the default iterator is empty, as the reference's base class
    is. A subclass that holds real geometry replaces it. copy, typeId and name are pure in the reference, so the base
    raises until a subclass supplies them.
    """

    def __init__(self):
        MPxData.__init__(self)
        self._matrix = _om1.MMatrix()

    def iterator(self, componentList, component, useComponents, world=False):
        return None

    def updateCompleteVertexGroup(self, component):
        return False

    def deleteComponent(self, compList):
        return False

    def deleteComponentsFromGroups(self, compList, groupIdArray, groupComponentArray):
        return False

    def smartCopy(self, srcGeom):
        if isinstance(srcGeom, MPxGeometryData):
            self._matrix = _om1.MMatrix(srcGeom._matrix)
            return True
        return False

    def copy(self, src):
        MPxData.copy(self, src)

    def typeId(self):
        return MPxData.typeId(self)

    def name(self):
        return MPxData.name(self)

    def setMatrix(self, matrix):
        self._matrix = _om1.MMatrix(matrix)
        return None

    def matrix(self, out=None):
        if out is None:
            return _om1.MMatrix(self._matrix)
        _om1._copy(out, self._matrix)
        return True

# ---------------------------------------------------------------------------------------------------------------------
# Topology evaluation


class MPxTopologyEvaluator:
    """A topology evaluator's active flag and its evaluation hooks.

    The host builds no evaluation graph of its own, so the hooks take the graph and cluster the caller passes and do
    nothing; a subclass replaces them with the work it wants done.
    """

    def __init__(self):
        self._active = False

    @staticmethod
    def className():
        return "MPxTopologyEvaluator"

    def active(self, ret=None):
        _om1._put(ret, _om1.MStatus.kSuccess)
        return self._active

    def setActive(self, isNowActive, ret=None):
        self._active = bool(isNowActive)
        _om1._put(ret, _om1.MStatus.kSuccess)
        return None

    def markIfSupported(self, node):
        return node is None or isinstance(node, _om2.MEvaluationNode)

    def preMakeTopology(self, graph):
        return None

    def makeTopology(self, cluster):
        return False

    def postMakeTopology(self, graph):
        return None


class MPxPolyTrg(MPxNode):
    """A node that registers triangulation functions by name for polygon primitives.

    The registry is real: a function is stored under its name and removed by unregisterTrgFunction. The host's
    polygon primitives triangulate through their own tables, so a registered function is not called by a primitive.
    """

    _trg_functions = {}

    def __init__(self):
        MPxNode.__init__(self)

    def postConstructor(self):
        return None

    def compute(self, plug, dataBlock):
        return None

    def isAbstractClass(self):
        return False

    def registerTrgFunction(self, name, f):
        key = str(name)
        if not callable(f):
            _om2._fail(status="kInvalidParameter", message="registerTrgFunction needs a callable")
        if key in MPxPolyTrg._trg_functions:
            _om2._fail(status="kFailure", message="A triangulation function is already registered as %s" % (key,))
        MPxPolyTrg._trg_functions[key] = f
        return None

    def unregisterTrgFunction(self, name):
        key = str(name)
        if key not in MPxPolyTrg._trg_functions:
            _om2._fail(status="kFailure", message="No triangulation function is registered as %s" % (key,))
        del MPxPolyTrg._trg_functions[key]
        return None


def _image_file_frame(path, number):
    """The file a sequence entry names: #### or %d take the frame number, a plain name stays itself."""
    n = int(number)
    if "####" in path:
        return path.replace("####", "%04d" % (n,))
    if "%d" in path:
        try:
            return path % (n,)
        except TypeError:
            return path
    return path


class MPxImageFile:
    """An image file a plug-in reads: opened once, then loaded into an MImage one image at a time."""

    def __init__(self):
        self._path = None
        self._images = 1

    def open(self, pathname, info=None):
        name = str(pathname)
        if not _os.path.isfile(name):
            _om2._fail(status="kFailure", message="The image file does not exist: %s" % (name,))
        image = _om1.MImage()
        try:
            image.readFromFile(name)
        except RuntimeError:
            _om2._fail(status="kFailure", message="The image file could not be read: %s" % (name,))
        if isinstance(info, _om1.MImageFileInfo):
            info.width(image._w)
            info.height(image._h)
            info.channels(image._channels)
            info.pixelType(image.pixelType())
            info.numberOfImages(1)
        self._path = name
        self._images = 1
        return None

    def load(self, image, imageNumber):
        if self._path is None:
            _om2._fail(status="kFailure", message="No image file is open")
        if not isinstance(image, _om1.MImage):
            _om2._fail(status="kInvalidParameter", message="load needs an MImage to fill")
        image.readFromFile(_image_file_frame(self._path, imageNumber))
        return None

    def glLoad(self, info, imageNumber):
        if self._path is None:
            _om2._fail(status="kFailure", message="No image file is open")
        if not isinstance(info, _om1.MImageFileInfo):
            _om2._fail(status="kInvalidParameter", message="glLoad needs an MImageFileInfo")
        image = _om1.MImage()
        image.readFromFile(_image_file_frame(self._path, imageNumber))
        return None

    def close(self):
        self._path = None
        return None


class MPxBakeEngine:
    """The base a texture-baking engine replaces: its UV range and transparency choice."""

    def __init__(self):
        self._need_transparency = False

    def setNeedTransparency(self, t):
        self._need_transparency = bool(t)
        return None

    def getUVRange(self, minUV, maxUV):
        if minUV is not None:
            minUV[:] = [0.0, 0.0]
        if maxUV is not None:
            maxUV[:] = [1.0, 1.0]
        return None

    def bake(self, objectPath, cameraPath, samplePlug, bakeResult):
        _om2._fail(status="kNotImplemented", message="The host has no bake engine; a subclass supplies bake()")


class MPxPolyTweakUVCommand(MPxCommand):
    """The base a poly tweak UV command replaces: its syntax and the UVs it hands back."""

    def __init__(self):
        MPxCommand.__init__(self)

    @staticmethod
    def newSyntax():
        return _om1.MSyntax()

    def parseSyntax(self, argData):
        if not isinstance(argData, _om1.MArgDatabase):
            _om2._fail(status="kInvalidParameter", message="parseSyntax needs an MArgDatabase")
        return None

    def getTweakedUVs(self, mesh, uvList, uPos, vPos):
        _om2._fail(status="kNotImplemented", message="The host has no tweak UV command; a subclass supplies getTweakedUVs()")
class MPxTransformationMatrixPreRotation(MPxTransformationMatrix):
    """A transformation matrix with a pre-rotation: the quaternion applied before the main rotation."""

    def __init__(self, *args):
        MPxTransformationMatrix.__init__(self, *args)

    def preRotation(self):
        return _om1.MQuaternion(self.rotation())

class MPxTransformPreRotation(MPxTransform):
    """A transform whose transformation matrix keeps a pre-rotation, as getPreRotation answers."""

    def __init__(self, *args):
        MPxTransform.__init__(self, *args)

    def createTransformationMatrix(self):
        return MPxTransformationMatrixPreRotation()

    def getPreRotation(self):
        return _om1.MQuaternion(self._matrix().preRotation())

class MPxMayaAsciiFilterOutput:
    """The stream a Maya ASCII filter's write hooks append to: `<<` adds text and `text()` reads it back."""

    def __init__(self):
        self._data = ""

    def __lshift__(self, data):
        self._data += str(data)
        return self

    def text(self):
        return self._data

class MPxCameraSet(MPxNode):
    """A camera set node base: its layer, camera, scene data, active flag and order are the set's attributes."""

    cameraLayer = _om1.MObject(_om2._builtin_attr("cameraLayer"))
    camera = _om1.MObject(_om2._builtin_attr("camera"))
    sceneData = _om1.MObject(_om2._builtin_attr("sceneData"))
    active = _om1.MObject(_om2._builtin_attr("active"))
    order = _om1.MObject(_om2._builtin_attr("order"))

    def __init__(self):
        MPxNode.__init__(self)

    def type(self):
        return MPxNode.kCameraSetNode

    @staticmethod
    def className():
        return "MPxCameraSet"

class MPxCacheConfigRuleFilter:
    """A cache configuration rule filter. The host keeps no cache rule list, so the hooks do nothing and a rule
    matches nothing unless a subclass answers isMatch."""

    def preRulesExecution(self):
        return None

    def postRulesExecution(self):
        return None

    def isMatch(self, evalNode):
        return False

class MPxAnimCurveInterpolator:
    """A custom animation-curve interpolator. `initialize` keeps the curve and key it is asked about; `evaluate` is
    pure in the reference, so the base reports not implemented and a subclass supplies the value."""

    kEvaluateAtKey = 0x001
    kLockType = 0x002

    def __init__(self):
        self._anim_curve = None
        self._key_index = 0

    def initialize(self, animCurve, keyIndex):
        self._anim_curve = animCurve
        self._key_index = int(keyIndex)
        return None

    def evaluate(self, val):
        _om2._fail(status="kNotImplemented", message="A custom interpolator supplies evaluate()")

    def typeId(self):
        return _oma1.MFnAnimCurve.kTangentFixed

    def typeName(self):
        return ""

