# maya.OpenMayaMPx: the classes a 1.0 plug-in derives from, and the function set that registers them. Transforms,
# constraints and IK solvers are 1.0 only in the reference: its 2.0 API has no MPxTransform, MPxConstraint or
# MPxIkSolverNode.

import math as _math

import aztek.api.OpenAztek as _om2
import aztek.api.OpenAztekUI as _omui2
import aztek.OpenAztek as _om1
import aztek.OpenAztekAnim as _oma1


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


MPxNode = _om2.MPxNode
MPxData = _om2.MPxData
MPxSurfaceShape = _om2.MPxSurfaceShape
MPxLocatorNode = _omui2.MPxLocatorNode
MPxSurfaceShapeUI = _omui2.MPxSurfaceShapeUI
MPxFileTranslator = _om2.MPxFileTranslator
MPxGeometryFilter = _om2._MPxGeometryFilter
MPxDeformerNode = _om2._MPxDeformerNode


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


def _block_value(block, name, default):
    v = block._values.get(name)
    return default if v is None else v


class MPxTransform(MPxNode):
    """A transform of a plug-in's own: its local matrix is what its transformation matrix's asMatrix gives."""

    def __init__(self, *args):
        MPxNode.__init__(self)
        self._xform = None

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
            return self._value(n, attr)
        if name == "setAttr":
            node, _, attr = str(args[0]).partition(".")
            n = self.named(node)
            v = [float(x) for x in args[1:]]
            comp = {"rotateX": 0, "rx": 0, "rotateY": 1, "ry": 1, "rotateZ": 2, "rz": 2}.get(attr, -1)
            if n is None or n.type != "joint" or (attr not in ("rotate", "r") and comp < 0) or not v:
                raise RuntimeError("(kInvalidParameter): a solver sets only its joints' rotations")
            if comp >= 0:
                n.r[comp] = v[0]
            else:
                n.r = list(v[:3])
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
