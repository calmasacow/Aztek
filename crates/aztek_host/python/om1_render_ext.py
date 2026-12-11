# Phase 3 module: the 1.0 OpenMayaRender classes, written from scratch from the 2022 reference.
#
# Every class here owns its state and uses the 1.0 OpenMaya types. It does not import the 2.0 render module, inherit
# from it or wrap it. A viewport class keeps the description the reference passes it and answers the reference's
# queries from that state; the host has no GPU context in a batch process, so a call that needs one answers the
# reference's empty-handed success form and records nothing.

import math as _math

import aztek.OpenAztek as _om


def _s(value):
    return _om.MString(str(value))


def _st(status, code=0):
    if status is not None:
        _om._st(status, code)
    return int(code)


def _text_out(dst, value):
    if dst is not None:
        _om._string_out(dst, value)


def _array_out(dst, values):
    if dst is not None:
        _om._arr_fill(dst, list(values))


def _value_out(dst, value):
    if dst is None:
        return
    if isinstance(dst, list):
        if isinstance(value, (list, tuple)):
            dst[:] = list(value)
        elif dst:
            dst[0] = value
        else:
            dst.append(value)
        return
    _om._out(dst, value)


def _pair(value):
    if value is None:
        return [0.0, 0.0]
    try:
        return [float(value[0]), float(value[1])]
    except Exception:
        return [float(value), 0.0]


def _quad(value, fallback=(0.0, 0.0, 0.0, 0.0)):
    if value is None:
        return list(fallback)
    try:
        got = [float(x) for x in value]
    except Exception:
        got = []
    while len(got) < 4:
        got.append(float(fallback[len(got)]))
    return got[:4]


class _RenderClass:
    """The shared, from-scratch base: a class name and nothing from the 2.0 module."""

    @classmethod
    def className(cls):
        return cls.__name__


class _TargetBlendDesc:
    """The per-target blend state a blend-state description holds."""

    def __init__(self, other=None):
        self.setDefaults()
        if other is not None:
            self.blendEnable = bool(other.blendEnable)
            self.sourceBlend = other.sourceBlend
            self.destinationBlend = other.destinationBlend
            self.blendOperation = other.blendOperation
            self.alphaSourceBlend = other.alphaSourceBlend
            self.alphaDestinationBlend = other.alphaDestinationBlend
            self.alphaBlendOperation = other.alphaBlendOperation
            self.targetWriteMask = other.targetWriteMask

    def setDefaults(self):
        self.blendEnable = False
        self.sourceBlend = 2
        self.destinationBlend = 1
        self.blendOperation = 1
        self.alphaSourceBlend = 2
        self.alphaDestinationBlend = 1
        self.alphaBlendOperation = 1
        self.targetWriteMask = 0xF


class _StencilOpDesc:
    """The per-face stencil operations a depth-stencil description holds."""

    def __init__(self, other=None):
        self.setDefaults()
        if other is not None:
            self.stencilPassOp = other.stencilPassOp
            self.stencilFailOp = other.stencilFailOp
            self.stencilDepthFailOp = other.stencilDepthFailOp
            self.stencilFunc = other.stencilFunc

    def setDefaults(self):
        self.stencilPassOp = 1
        self.stencilFailOp = 1
        self.stencilDepthFailOp = 1
        self.stencilFunc = 8


class _RenderList:
    """The small pointer list every render list in the reference uses: length, get, append, remove, clear."""

    def __init__(self, items=None):
        self._items = list(items or [])

    def __len__(self):
        return len(self._items)

    def __getitem__(self, index):
        return self._items[index]

    def __iter__(self):
        return iter(self._items)

    def length(self):
        return len(self._items)

    def append(self, item):
        self._items.append(item)
        return True

    def removeAt(self, index):
        if not 0 <= index < len(self._items):
            return False
        del self._items[index]
        return True

    def clear(self):
        self._items[:] = []
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Attribute parameter mappings


class MAttributeParameterMapping(_RenderClass):
    """A shader parameter and the node attribute connected to it, with the connection and rename permissions."""

    def __init__(self, paramName="", attrName="", allowConnection=False, allowRename=False):
        self._parameter = str(paramName)
        self._attribute = str(attrName)
        self._allow_connection = bool(allowConnection)
        self._allow_rename = bool(allowRename)

    def parameterName(self):
        return _s(self._parameter)

    def resolvedParameterName(self):
        return _s(self._parameter)

    def attributeName(self):
        return _s(self._attribute)

    def allowConnection(self):
        return self._allow_connection

    def allowRename(self):
        return self._allow_rename


class MAttributeParameterMappingList(_RenderClass):
    """The mappings a shading-node override hands the shader, searched by parameter or by attribute."""

    def __init__(self):
        self._items = []

    def length(self):
        return len(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def getMapping(self, index):
        if not 0 <= int(index) < len(self._items):
            return None
        return self._items[int(index)]

    def findByAttributeName(self, attributeName):
        wanted = str(attributeName)
        return next((m for m in self._items if str(m.attributeName()) == wanted), None)

    def findByParameterName(self, parameterName):
        wanted = str(parameterName)
        return next((m for m in self._items if str(m.parameterName()) == wanted), None)

    def append(self, mapping):
        self._items.append(mapping)
        return None

    def clear(self):
        self._items[:] = []
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Blend and rasterizer states


class MBlendStateDesc(_RenderClass):
    """A blend-state description: coverage, independent target blending, the blend factor and eight targets."""

    def __init__(self, other=None):
        self.setDefaults()
        if other is not None:
            self.alphaToCoverageEnable = bool(other.alphaToCoverageEnable)
            self.independentBlendEnable = bool(other.independentBlendEnable)
            self.blendFactor = list(other.blendFactor)
            self.multiSampleMask = other.multiSampleMask
            self.targetBlends = [_TargetBlendDesc(t) for t in other.targetBlends]

    def setDefaults(self):
        self.alphaToCoverageEnable = False
        self.independentBlendEnable = False
        self.blendFactor = [0.0, 0.0, 0.0, 0.0]
        self.multiSampleMask = 0xFFFFFFFF
        self.targetBlends = [_TargetBlendDesc() for _ in range(8)]


class MBlendState(_RenderClass):
    """A blend state acquired from a description; the description is what the state answers."""

    kAdd = 0x1
    kSubtract = 0x2
    kReverseSubtract = 0x3
    kMin = 0x4
    kMax = 0x5

    kZero = 1
    kOne = 2
    kSourceColor = 3
    kInvSourceColor = 4
    kSourceAlpha = 5
    kInvSourceAlpha = 6
    kSourceAlphaSat = 11
    kDestinationColor = 9
    kInvDestinationColor = 10
    kDestinationAlpha = 7
    kInvDestinationAlpha = 8
    kBothSourceAlpha = 12
    kBothInvSourceAlpha = 13
    kBlendFactor = 14
    kInvBlendFactor = 15

    kNoChannels = 0
    kRedChannel = 0x1
    kGreenChannel = 0x2
    kBlueChannel = 0x4
    kAlphaChannel = 0x8
    kRGBChannels = 0x7
    kRGBAChannels = 0xF

    kMaxTargets = 8

    def __init__(self, desc=None):
        self._desc = desc if isinstance(desc, MBlendStateDesc) else MBlendStateDesc()

    def desc(self, status=None):
        _st(status)
        return self._desc

    def resourceHandle(self):
        return None


class MRasterizerStateDesc(_RenderClass):
    """A rasterizer-state description with the reference's default fill and cull modes."""

    def __init__(self, other=None):
        self.setDefaults()
        if other is not None:
            self.fillMode = other.fillMode
            self.cullMode = other.cullMode
            self.frontCounterClockwise = bool(other.frontCounterClockwise)
            self.depthBiasIsFloat = bool(other.depthBiasIsFloat)
            self.depthBias = other.depthBias
            self.depthBiasClamp = other.depthBiasClamp
            self.slopeScaledDepthBias = other.slopeScaledDepthBias
            self.depthClipEnable = bool(other.depthClipEnable)
            self.scissorEnable = bool(other.scissorEnable)
            self.multiSampleEnable = bool(other.multiSampleEnable)
            self.antialiasedLineEnable = bool(other.antialiasedLineEnable)

    def setDefaults(self):
        self.fillMode = 3
        self.cullMode = 3
        self.frontCounterClockwise = False
        self.depthBiasIsFloat = False
        self.depthBias = 0.0
        self.depthBiasClamp = 0.0
        self.slopeScaledDepthBias = 0.0
        self.depthClipEnable = True
        self.scissorEnable = False
        self.multiSampleEnable = True
        self.antialiasedLineEnable = False


class MRasterizerState(_RenderClass):
    """A rasterizer state acquired from a description."""

    kFillSolid = 3
    kFillWireFrame = 2
    kCullNone = 1
    kCullFront = 2
    kCullBack = 3

    def __init__(self, desc=None):
        self._desc = desc if isinstance(desc, MRasterizerStateDesc) else MRasterizerStateDesc()

    def desc(self, status=None):
        _st(status)
        return self._desc

    def resourceHandle(self):
        return None


class MDepthStencilStateDesc(_RenderClass):
    """A depth and stencil description with the reference's defaults and its two face operations."""

    def __init__(self, other=None):
        self.setDefaults()
        if other is not None:
            self.depthEnable = bool(other.depthEnable)
            self.depthWriteEnable = bool(other.depthWriteEnable)
            self.depthFunc = other.depthFunc
            self.stencilEnable = bool(other.stencilEnable)
            self.stencilReadMask = other.stencilReadMask
            self.stencilWriteMask = other.stencilWriteMask
            self.stencilReferenceVal = other.stencilReferenceVal
            self.frontFace = _StencilOpDesc(other.frontFace)
            self.backFace = _StencilOpDesc(other.backFace)

    def setDefaults(self):
        self.depthEnable = True
        self.depthWriteEnable = True
        self.depthFunc = 2
        self.stencilEnable = False
        self.stencilReadMask = 0xFF
        self.stencilWriteMask = 0xFF
        self.stencilReferenceVal = 0
        self.frontFace = _StencilOpDesc()
        self.backFace = _StencilOpDesc()


class MDepthStencilState(_RenderClass):
    """A depth-stencil state acquired from a description."""

    kKeepStencil = 1
    kZeroStencil = 2
    kReplaceStencil = 3
    kIncrementStencilSat = 4
    kDecrementStencilSat = 5
    kInvertStencil = 6
    kIncrementStencil = 7
    kDecrementStencil = 8

    def __init__(self, desc=None):
        self._desc = desc if isinstance(desc, MDepthStencilStateDesc) else MDepthStencilStateDesc()

    def desc(self, status=None):
        _st(status)
        return self._desc

    def resourceHandle(self):
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Component indexing


class MComponentDataIndexing(_RenderClass):
    """The component type and the index array a component data source names."""

    def __init__(self, indices=None, componentType=0):
        self._indices = indices if isinstance(indices, _om.MUintArray) else _om.MUintArray(list(indices or []))
        self._component_type = int(componentType)

    def indices(self):
        return self._indices

    def componentType(self):
        return self._component_type

    def setComponentType(self, type):
        self._component_type = int(type)
        return None


class MComponentDataIndexingList(_RenderClass):
    """A list of component data indexings, by position."""

    def __init__(self):
        self._items = []

    def length(self):
        return len(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def __getitem__(self, index):
        if not 0 <= int(index) < len(self._items):
            return None
        return self._items[int(index)]

    def append(self, desc):
        self._items.append(desc)
        return True

    def removeAt(self, index):
        if not 0 <= int(index) < len(self._items):
            return False
        del self._items[int(index)]
        return True

    def clear(self):
        self._items[:] = []
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Old OpenGL function table


class MGLFunctionTable(_RenderClass):
    """The hardware renderer's OpenGL function table: its version constants and the limits it reports."""

    kMGL_Version11 = 0
    kMGL_Version12 = 1
    kMGL_Version121 = 2
    kMGL_Version13 = 3
    kMGL_Version14 = 4
    kMGL_Version15 = 5
    kMGL_Version20 = 6

    def __init__(self, version=kMGL_Version20):
        self._version = int(version)
        self._extensions = set()

    def extensionExists(self, extension):
        return extension in self._extensions or getattr(extension, "__name__", None) in self._extensions

    def numTexUnits(self):
        return 4

    def numTexInterpolants(self):
        return 4

    def numTexImageUnits(self):
        return 4

    def maxTextureSize(self):
        return 4096

    def maxVertexAttributes(self):
        return 16


# ---------------------------------------------------------------------------------------------------------------------
# Geometry data and primitives


class MGeometryData(_RenderClass):
    """A named geometry array: its element type and size, its count and the data it owns or borrows."""

    kInvalidElementSize = 0
    kOne = 1
    kTwo = 2
    kThree = 3
    kFour = 4

    kInvalidElementType = -1
    kFloat = 0
    kDouble = 1
    kChar = 2
    kUnsignedChar = 3
    kInt16 = 4
    kUnsignedInt16 = 5
    kInt32 = 6
    kUnsignedInt32 = 7

    kInvalidDataType = 0
    kPosition = 1
    kNormal = 2
    kTexCoord = 3
    kColor = 4
    kWeight = 5
    kAPISupported = 6
    kTangent = 7
    kBiNormal = 8
    kVelocity = 9
    kPrimitiveCenter = 10
    kColorMask = 11
    kUserData = 12
    kMaxDataTypeIndex = 13

    _ELEMENT_SIZES = {0: 4, 1: 8, 2: 1, 3: 1, 4: 2, 5: 2, 6: 4, 7: 4}
    _next_id = 1

    def __init__(self, dataName="", dataType=kInvalidDataType, elementType=kFloat, elementSize=kOne,
                 elementCount=0, dataPtr=None, ownsData=True):
        self._name = str(dataName)
        self._data_type = int(dataType)
        self._element_type = int(elementType)
        self._element_size = int(elementSize)
        self._element_count = int(elementCount)
        self._data = dataPtr
        self._owns = bool(ownsData)
        self._collection = 0
        self._id = MGeometryData._next_id
        MGeometryData._next_id += 1

    def __init_copy__(self, other):
        self._name = other._name
        self._data_type = other._data_type
        self._element_type = other._element_type
        self._element_size = other._element_size
        self._element_count = other._element_count
        self._data = other._data
        self._owns = False
        self._collection = other._collection
        self._id = MGeometryData._next_id
        MGeometryData._next_id += 1

    def __copy__(self):
        made = MGeometryData.__new__(MGeometryData)
        made.__init_copy__(self)
        return made

    def objectName(self):
        return self._name

    def uniqueID(self):
        return self._id

    def dataType(self):
        return self._data_type

    def elementType(self):
        return self._element_type

    def elementTypeSize(self):
        return self._ELEMENT_SIZES.get(self._element_type, 0)

    def elementSize(self):
        return self._element_size

    def elementCount(self):
        return self._element_count

    def data(self):
        return self._data

    def setCollectionNumber(self, cn):
        self._collection = int(cn)
        return None

    def collectionNumber(self):
        return self._collection

    def setObjectOwnsData(self, val):
        self._owns = bool(val)
        return None

    def objectOwnsData(self):
        return self._owns


class MGeometryPrimitive(_RenderClass):
    """A primitive description: its kind, element count, element type and the data it wraps."""

    kInvalidIndexType = 0
    kPoints = 1
    kLines = 2
    kLineStrip = 3
    kLineLoop = 4
    kTriangles = 5
    kTriangleStrip = 6
    kTriangleFan = 7
    kQuads = 8
    kQuadStrip = 9
    kPolygon = 10
    kMaxDrawPrimitiveTypeIndex = 11

    _next_id = 1

    def __init__(self, other=None, drawPrimitiveType=kTriangles, elementCount=0, dataType=0, data=None):
        self._id = MGeometryPrimitive._next_id
        MGeometryPrimitive._next_id += 1
        if isinstance(other, MGeometryPrimitive):
            self._kind = other._kind
            self._count = other._count
            self._type = other._type
            self._data = other._data
        else:
            self._kind = int(drawPrimitiveType)
            self._count = int(elementCount)
            self._type = int(dataType)
            self._data = data

    def uniqueID(self):
        return self._id

    def drawPrimitiveType(self):
        return self._kind

    def elementCount(self):
        return self._count

    def dataType(self):
        return self._type

    def data(self):
        return self._data


# ---------------------------------------------------------------------------------------------------------------------
# Index buffers


class MGeometry(_RenderClass):  # the constants are also used by the index descriptor before its own methods.
    kInvalidType = 0
    kFloat = 1
    kDouble = 2
    kChar = 3
    kUnsignedChar = 4
    kInt16 = 5
    kUnsignedInt16 = 6
    kInt32 = 7
    kUnsignedInt32 = 8

    kInvalidSemantic = 0
    kPosition = 1
    kNormal = 2
    kTexture = 3
    kColor = 4
    kTangent = 5
    kBitangent = 6
    kTangentWithSign = 7

    kInvalidPrimitive = 0
    kPoints = 1
    kLines = 2
    kLineStrip = 3
    kTriangles = 4
    kTriangleStrip = 5
    kAdjacentTriangles = 6
    kAdjacentTriangleStrip = 7
    kAdjacentLines = 8
    kAdjacentLineStrip = 9
    kPatch = 10

    kWireframe = 1 << 0
    kShaded = 1 << 1
    kTextured = 1 << 2
    kBoundingBox = 1 << 3
    kSelectionOnly = 1 << 4
    kSelectionHighlighting = 1 << 5
    kAll = kWireframe | kShaded | kTextured | kBoundingBox


class MIndexBuffer(_RenderClass):
    """A typed index buffer with a software staging array and an optional resource handle."""

    def __init__(self, type=0, softwareStaged=True):
        self._type = int(type)
        self._staged = bool(softwareStaged)
        self._data = bytearray()
        self._handle = None
        self._custom = False
        self._mapped = None

    def __copy__(self):
        made = MIndexBuffer(self._type, self._staged)
        made._data = bytearray(self._data)
        made._handle = self._handle
        made._custom = self._custom
        return made

    def dataType(self):
        return self._type

    def size(self):
        return len(self._data)

    def resourceHandle(self):
        return self._handle

    def resourceHandle(self, handle=None, size=0):  # noqa: F811 - the reference overloads the name
        if handle is None:
            return self._handle
        self._handle = handle
        self._custom = True
        if size:
            self._data = bytearray(int(size))
        return None

    def hasCustomResourceHandle(self):
        return self._custom

    def lockResourceHandle(self):
        return None

    def unlockResourceHandle(self):
        return None

    def acquire(self, size, writeOnly=False):
        self._data = bytearray(int(size))
        self._mapped = bytearray(int(size))
        return self._mapped

    def commit(self, buffer):
        if buffer is not None:
            self._data = bytearray(buffer)
            self._mapped = None
        return None

    def map(self):
        self._mapped = bytearray(self._data)
        return self._mapped

    def unmap(self):
        if self._mapped is not None:
            self._data = bytearray(self._mapped)
        self._mapped = None
        return None

    def update(self, buffer, destOffset, numIndices, truncateIfSmaller):
        start = int(destOffset)
        raw = bytes(buffer) if buffer is not None else b""
        need = start + len(raw)
        if truncateIfSmaller and need < len(self._data):
            self._data = self._data[:need]
        while len(self._data) < need:
            self._data.append(0)
        self._data[start:need] = raw
        return None

    def unload(self):
        self._data = bytearray()
        self._handle = None
        return None

    def getIndexBuffer(self):
        return self._handle

    def setIndexBuffer(self, ib):
        self._handle = ib
        self._custom = ib is not None
        return None


class MIndexBufferDescriptor(_RenderClass):
    """How one index buffer is named and interpreted: its primitive, stride, component and element type."""

    kInvalidIndexType = 0
    kPointIndex = 1
    kLineIndex = 2
    kLineStripIndex = 3
    kTriangleIndex = 4
    kTriangleStripIndex = 5
    kAdjacentTriangleIndex = 6
    kAdjacentTriangleStripIndex = 7
    kPatchIndex = 8
    kLastIndexType = 9

    def __init__(self, type=0, name="", primitive=0, primitiveStride=0, component=None, dataType=8):
        self._index_type = int(type)
        self._name = str(name)
        self._primitive = int(primitive)
        self._stride = int(primitiveStride)
        self._component = component
        self._data_type = int(dataType)

    def name(self):
        return _s(self._name)

    def setName(self, val):
        self._name = str(val)
        return None

    def indexType(self):
        return self._index_type

    def setIndexType(self, val):
        self._index_type = int(val)
        return None

    def primitive(self):
        return self._primitive

    def setPrimitive(self, val):
        self._primitive = int(val)
        return None

    def primitiveStride(self):
        return self._stride

    def setPrimitiveStride(self, id):
        self._stride = int(id)
        return None

    def component(self):
        return self._component if self._component is not None else _om.MObject()

    def setComponent(self, component):
        self._component = component
        return None

    def dataType(self):
        return self._data_type

    def dataType(self, dataType=None):  # noqa: F811 - the reference spells the setter with the same name
        if dataType is None:
            return self._data_type
        self._data_type = int(dataType)
        return None


class MIndexBufferDescriptorList(_RenderClass):
    """An ordered list of index-buffer descriptors."""

    def __init__(self):
        self._items = []

    def length(self):
        return len(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def getDescriptor(self, index, desc):
        if not 0 <= int(index) < len(self._items):
            return False
        _om._copy(desc, self._items[int(index)])
        return True

    def append(self, desc):
        self._items.append(desc)
        return True

    def removeAt(self, index):
        if not 0 <= int(index) < len(self._items):
            return False
        del self._items[int(index)]
        return True

    def clear(self):
        self._items[:] = []
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Intersection, render items and operations


class MIntersection(_RenderClass):
    """A hit on a render item: its selection level, index, barycentric coordinates and point."""

    def __init__(self, selectionLevel=0, index=0, a=0.0, b=0.0, edge=0.0, point=None, instanceID=0):
        self._level = int(selectionLevel)
        self._index = int(index)
        self._a = float(a)
        self._b = float(b)
        self._edge = float(edge)
        self._point = point if point is not None else _om.MFloatPoint(0.0, 0.0, 0.0)
        self._instance = int(instanceID)

    def selectionLevel(self, status=None):
        _st(status)
        return self._level

    def index(self, status=None):
        _st(status)
        return self._index

    def barycentricCoordinates(self, a, b):
        _value_out(a, self._a)
        _value_out(b, self._b)
        return None

    def edgeInterpolantValue(self, status=None):
        _st(status)
        return self._edge

    def intersectionPoint(self, status=None):
        _st(status)
        return self._point

    def instanceID(self, status=None):
        _st(status)
        return self._instance


class MRenderItemList(_RenderClass):
    """A list of render items, searchable by name, type, primitive and draw mode."""

    def __init__(self, other=None):
        self._items = list(other._items) if isinstance(other, MRenderItemList) else []

    def length(self):
        return len(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def indexOf(self, name, type=None, primitive=None, mode=None):
        want = str(name)
        for i, item in enumerate(self._items):
            if str(item.name()) != want:
                continue
            if type is not None and item._type != int(type):
                continue
            if primitive is not None and item._primitive != int(primitive):
                continue
            if mode is not None and item._draw_mode != int(mode):
                continue
            return i
        return -1

    def itemAt(self, index):
        if not 0 <= int(index) < len(self._items):
            return None
        return self._items[int(index)]

    def append(self, item):
        self._items.append(item)
        return True

    def removeAt(self, index):
        if not 0 <= int(index) < len(self._items):
            return False
        del self._items[int(index)]
        return True

    def clear(self):
        self._items[:] = []
        return None


class MRenderOperation(_RenderClass):
    """One step of a render override: its name, target lists and the operation kind it reports."""

    kClear = 0
    kSceneRender = 1
    kQuadRender = 2
    kUserDefined = 3
    kHUDRender = 4
    kPresentTarget = 5

    def __init__(self, name="", operationType=kUserDefined):
        self.mName = _s(name)
        self.mOperationType = int(operationType)
        self._inputs = _om.MStringArray()
        self._outputs = _om.MStringArray()

    def enableSRGBWrite(self):
        return False

    def viewportRectangleOverride(self):
        return None

    def name(self):
        return self.mName

    def getInputTargetDescription(self, name, description):
        return False

    def writableTargets(self, count):
        _value_out(count, 0)
        return 0

    def targetOverrideList(self, listSize):
        _value_out(listSize, 0)
        return None

    def inputTargets(self):
        return self._inputs

    def outputTargets(self):
        return self._outputs

    def renameOutputTarget(self, name, newName):
        old, new = str(name), str(newName)
        for i, value in enumerate(list(self._outputs)):
            if str(value) == old:
                self._outputs[i] = new
        return None

    def operationType(self):
        return self.mOperationType

    def getInputTarget(self, name):
        return None


class MRenderOperationList(_RenderClass):
    """An ordered list of render operations addressable by name or position."""

    def __init__(self):
        self._items = []

    def length(self):
        return len(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def __getitem__(self, index):
        if not 0 <= int(index) < len(self._items):
            return None
        return self._items[int(index)]

    def _index_of(self, name):
        want = str(name)
        return next((i for i, op in enumerate(self._items) if str(op.name()) == want), -1)

    def replace(self, name, operation):
        i = self._index_of(name)
        if i < 0:
            return False
        self._items[i] = operation
        return True

    def append(self, operation):
        self._items.append(operation)
        return True

    def insertBefore(self, name, operation):
        i = self._index_of(name)
        if i < 0:
            return False
        self._items.insert(i, operation)
        return True

    def insertAfter(self, name, operation):
        i = self._index_of(name)
        if i < 0:
            return False
        self._items.insert(i + 1, operation)
        return True

    def remove(self, name):
        return self.removeAt(self._index_of(name))

    def removeAt(self, index):
        if not 0 <= int(index) < len(self._items):
            return False
        del self._items[int(index)]
        return True

    def take(self, name):
        i = self._index_of(name)
        return self.takeAt(i)

    def takeAt(self, index):
        if not 0 <= int(index) < len(self._items):
            return None
        return self._items.pop(int(index))

    def indexOf(self, name):
        return self._index_of(name)

    def clear(self):
        self._items[:] = []
        return None


class MRenderProfile(_RenderClass):
    """The renderers a plug-in supports: the three standard ones and named renderers with a version."""

    kMayaSoftware = 0
    kMayaOpenGL = 1
    kMayaD3D = 2

    def __init__(self):
        self._renderers = []

    def numberOfRenderers(self):
        return len(self._renderers)

    def addRenderer(self, renderer, version=None):
        if version is None:
            self._renderers.append(("standard", int(renderer), 0.0))
        else:
            self._renderers.append(("named", str(renderer), float(version)))
        return None

    def hasRenderer(self, renderer, version=None):
        if version is None:
            return any(kind == "standard" and value == int(renderer) for kind, value, _ in self._renderers)
        return any(kind == "named" and value == str(renderer) and ver == float(version)
                   for kind, value, ver in self._renderers)


class MRenderShadowData(_RenderClass):
    """The shadow-map state a shadow callback reads: its light, matrices and depth maps."""

    kInvalid = 0
    kPoint = 1
    kDirectional = 2
    kSpot = 3

    def __init__(self):
        self.perspective = False
        self.useMidDistMap = False
        self.lightType = MRenderShadowData.kInvalid
        self.shadowResX = 0
        self.shadowResY = 0
        self.lightPosition = _om.MFloatPoint(0.0, 0.0, 0.0)
        self.projectionMatrix = _om.MFloatMatrix()
        self.perspectiveMatrix = _om.MFloatMatrix()
        self.depthMaps = None
        self.midDistMaps = None

    def _project(self, point, matrix, inverse=False):
        m = matrix.inverse() if inverse else matrix
        x, y, z = float(point.x), float(point.y), float(point.z)
        w = m[3][0] * x + m[3][1] * y + m[3][2] * z + m[3][3]
        if w == 0.0:
            w = 1.0
        return _om.MFloatPoint(
            (m[0][0] * x + m[0][1] * y + m[0][2] * z + m[0][3]) / w,
            (m[1][0] * x + m[1][1] * y + m[1][2] * z + m[1][3]) / w,
            (m[2][0] * x + m[2][1] * y + m[2][2] * z + m[2][3]) / w,
            1.0,
        )

    def worldToZbuffer(self, worldPoint, screenPoint):
        _value_out(screenPoint, self._project(worldPoint, self.projectionMatrix))
        return None

    def zbufferToWorld(self, screenPoint, worldPoint):
        _value_out(worldPoint, self._project(screenPoint, self.projectionMatrix, True))
        return None


class MRenderTarget(_RenderClass):
    """A render target's description and its host resource handle."""

    def __init__(self, description=None):
        self._description = description

    def updateDescription(self, targetDescription):
        self._description = targetDescription
        return None

    def targetDescription(self, desc):
        if self._description is not None and desc is not None:
            _om._copy(desc, self._description)
        return None

    def resourceHandle(self):
        return None

    def rawData(self, rowPitch, slicePitch):
        _value_out(rowPitch, 0)
        _value_out(slicePitch, 0)
        return None

    @staticmethod
    def freeRawData(data):
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Geometry containers, requirements and utilities


class _VertexBufferDescriptor:
    """The small vertex descriptor a geometry's vertex buffer carries (the full 1.0 class is outside this block)."""

    def __init__(self, name="", semantic=0, dataType=0, dimension=0, semanticName=""):
        self._name = str(name)
        self._semantic = int(semantic)
        self._semantic_name = str(semanticName)
        self._data_type = int(dataType)
        self._dimension = int(dimension)
        self._offset = 0

    def name(self):
        return _s(self._name)

    def semantic(self):
        return self._semantic

    def semanticName(self):
        return _s(self._semantic_name)

    def dataType(self):
        return self._data_type

    def dimension(self):
        return self._dimension

    def dataTypeSize(self):
        return {1: 4, 2: 8, 3: 1, 4: 1, 5: 2, 6: 2, 7: 4, 8: 4}.get(self._data_type, 0)

    def offset(self):
        return self._offset

    def setOffset(self, value):
        self._offset = int(value)
        return None

    def stride(self):
        return self.dataTypeSize() * self._dimension


class _VertexBuffer:
    """The software-side vertex buffer MGeometry creates and hands back."""

    def __init__(self, descriptor, softwareStaged=True):
        self._descriptor = descriptor
        self._data = bytearray()
        self._handle = None

    def descriptor(self):
        return self._descriptor

    def resourceHandle(self):
        return self._handle

    def acquire(self, size, writeOnly=False):
        self._data = bytearray(int(size))
        return self._data

    def commit(self, buffer):
        if buffer is not None:
            self._data = bytearray(buffer)
        return None

    def update(self, buffer, destOffset, numVerts, truncateIfSmaller):
        start, raw = int(destOffset), bytes(buffer or b"")
        need = start + len(raw)
        if truncateIfSmaller and need < len(self._data):
            self._data = self._data[:need]
        while len(self._data) < need:
            self._data.append(0)
        self._data[start:need] = raw
        return None

    def vertexCount(self):
        desc = self._descriptor
        stride = desc.stride() or 1
        return len(self._data) // stride

    def getVertexBuffer(self):
        return self._handle

    def unload(self):
        self._data = bytearray()
        return None


class _VertexBufferDescriptorList(_RenderClass):
    """The vertex descriptors a geometry requirement or render item asks for."""

    def __init__(self):
        self._items = []

    def length(self):
        return len(self._items)

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return iter(self._items)

    def __getitem__(self, index):
        if not 0 <= int(index) < len(self._items):
            return None
        return self._items[int(index)]

    def append(self, descriptor):
        self._items.append(descriptor)
        return True


def _geometry_init(self, other=None):
    self._vertex_buffers = []
    self._index_buffers = []
    if isinstance(other, MGeometry):
        self._vertex_buffers = list(other._vertex_buffers)
        self._index_buffers = list(other._index_buffers)


def _geometry_vertex_count(self):
    return len(self._vertex_buffers)


def _geometry_vertex_buffer(self, index):
    if not 0 <= int(index) < len(self._vertex_buffers):
        return None
    return self._vertex_buffers[int(index)]


def _geometry_create_vertex(self, desc):
    made = _VertexBuffer(desc)
    self._vertex_buffers.append(made)
    return made


def _geometry_add_vertex(self, buffer):
    self._vertex_buffers.append(buffer)
    return True


def _geometry_delete_vertex(self, index):
    if not 0 <= int(index) < len(self._vertex_buffers):
        return False
    del self._vertex_buffers[int(index)]
    return True


def _geometry_index_count(self):
    return len(self._index_buffers)


def _geometry_index_buffer(self, index):
    if not 0 <= int(index) < len(self._index_buffers):
        return None
    return self._index_buffers[int(index)]


def _geometry_create_index(self, type):
    made = MIndexBuffer(type)
    self._index_buffers.append(made)
    return made


def _geometry_add_index(self, buffer):
    self._index_buffers.append(buffer)
    return True


def _geometry_delete_index(self, index):
    if not 0 <= int(index) < len(self._index_buffers):
        return False
    del self._index_buffers[int(index)]
    return True


def _geometry_data_type_string(d):
    return _s({
        MGeometry.kInvalidType: "Invalid", MGeometry.kFloat: "Float", MGeometry.kDouble: "Double",
        MGeometry.kChar: "Char", MGeometry.kUnsignedChar: "UnsignedChar", MGeometry.kInt16: "Int16",
        MGeometry.kUnsignedInt16: "UnsignedInt16", MGeometry.kInt32: "Int32",
        MGeometry.kUnsignedInt32: "UnsignedInt32",
    }.get(int(d), "Invalid"))


def _geometry_semantic_string(s):
    return _s({
        MGeometry.kInvalidSemantic: "Invalid", MGeometry.kPosition: "Position", MGeometry.kNormal: "Normal",
        MGeometry.kTexture: "Texture", MGeometry.kColor: "Color", MGeometry.kTangent: "Tangent",
        MGeometry.kBitangent: "Bitangent", MGeometry.kTangentWithSign: "TangentWithSign",
    }.get(int(s), "Invalid"))


def _geometry_primitive_string(p):
    return _s({
        MGeometry.kInvalidPrimitive: "Invalid", MGeometry.kPoints: "Points", MGeometry.kLines: "Lines",
        MGeometry.kLineStrip: "LineStrip", MGeometry.kTriangles: "Triangles",
        MGeometry.kTriangleStrip: "TriangleStrip", MGeometry.kAdjacentTriangles: "AdjacentTriangles",
        MGeometry.kAdjacentTriangleStrip: "AdjacentTriangleStrip", MGeometry.kAdjacentLines: "AdjacentLines",
        MGeometry.kAdjacentLineStrip: "AdjacentLineStrip", MGeometry.kPatch: "Patch",
    }.get(int(p), "Invalid"))


def _geometry_draw_mode_string(d):
    parts = []
    for bit, text in ((MGeometry.kWireframe, "Wireframe"), (MGeometry.kShaded, "Shaded"),
                      (MGeometry.kTextured, "Textured"), (MGeometry.kBoundingBox, "BoundingBox")):
        if int(d) & bit:
            parts.append(text)
    return _s("|".join(parts) if parts else "None")


for _name, _fn in {
    "__init__": _geometry_init, "vertexBufferCount": _geometry_vertex_count,
    "vertexBuffer": _geometry_vertex_buffer, "createVertexBuffer": _geometry_create_vertex,
    "addVertexBuffer": _geometry_add_vertex, "deleteVertexBuffer": _geometry_delete_vertex,
    "indexBufferCount": _geometry_index_count, "indexBuffer": _geometry_index_buffer,
    "createIndexBuffer": _geometry_create_index, "addIndexBuffer": _geometry_add_index,
    "deleteIndexBuffer": _geometry_delete_index,
    "dataTypeString": staticmethod(_geometry_data_type_string),
    "semanticString": staticmethod(_geometry_semantic_string),
    "primitiveString": staticmethod(_geometry_primitive_string),
    "drawModeString": staticmethod(_geometry_draw_mode_string),
}.items():
    setattr(MGeometry, _name, _fn)
del _name, _fn


class MGeometryRequirements(_RenderClass):
    """The vertex and indexing streams a geometry consumer asks a geometry update to provide."""

    def __init__(self):
        self._vertices = _VertexBufferDescriptorList()
        self._indexing = MIndexBufferDescriptorList()

    def addVertexRequirement(self, descriptor):
        self._vertices.append(descriptor)
        return None

    def addIndexingRequirement(self, descriptor):
        self._indexing.append(descriptor)
        return None

    def vertexRequirements(self):
        return self._vertices

    def indexingRequirements(self):
        return self._indexing


class MGeometryRequirementsLegacy(_RenderClass):
    """The legacy geometry-requirements builder: named position, normal, texture, colour and face streams."""

    def __init__(self):
        self.position = None
        self.componentId = None
        self.normal = None
        self.texCoords = []
        self.tangents = []
        self.binormals = []
        self.colors = []
        self.faceOffsets = None

    def addPosition(self, dimension=3):
        self.position = int(dimension)
        return None

    def addComponentId(self):
        self.componentId = True
        return None

    def addNormal(self, dimension=3):
        self.normal = int(dimension)
        return None

    def addTexCoord(self, uvSetName):
        self.texCoords.append(str(uvSetName))
        return None

    def addTangent(self, uvSetName, dimension=3):
        self.tangents.append((str(uvSetName), int(dimension)))
        return None

    def addBinormal(self, uvSetName, dimension=3):
        self.binormals.append((str(uvSetName), int(dimension)))
        return None

    def addColor(self, colorSetName):
        self.colors.append(str(colorSetName))
        return None

    def addFaceOffsets(self):
        self.faceOffsets = True
        return None


class MGeometryIndexMapping(_RenderClass):
    """One geometry's span in a consolidated render item: its path, component and index/vertex ranges."""

    def __init__(self):
        self._entries = []

    def _add(self, path=None, component=None, indexStart=0, indexLength=0, vertexStart=0, vertexLength=0,
             source=None):
        self._entries.append({
            "path": path, "component": component, "indexStart": int(indexStart),
            "indexLength": int(indexLength), "vertexStart": int(vertexStart),
            "vertexLength": int(vertexLength), "source": source,
        })
        return len(self._entries) - 1

    def geometryCount(self):
        return len(self._entries)

    def _entry(self, index):
        if not 0 <= int(index) < len(self._entries):
            return None
        return self._entries[int(index)]

    def dagPath(self, geometryIdx):
        e = self._entry(geometryIdx)
        return None if e is None else e["path"]

    def component(self, geometryIdx):
        e = self._entry(geometryIdx)
        return None if e is None else e["component"]

    def indexStart(self, geometryIdx):
        e = self._entry(geometryIdx)
        return 0 if e is None else e["indexStart"]

    def indexLength(self, geometryIdx):
        e = self._entry(geometryIdx)
        return 0 if e is None else e["indexLength"]

    def vertexStart(self, geometryIdx):
        e = self._entry(geometryIdx)
        return 0 if e is None else e["vertexStart"]

    def vertexLength(self, geometryIdx):
        e = self._entry(geometryIdx)
        return 0 if e is None else e["vertexLength"]

    def sourceRenderItem(self, geometryIdx):
        e = self._entry(geometryIdx)
        return None if e is None else e["source"]

    def updateSource(self, geometryIdx, indexStart, indexLength, vertexStart, vertexLength):
        e = self._entry(geometryIdx)
        if e is not None:
            e.update(indexStart=int(indexStart), indexLength=int(indexLength), vertexStart=int(vertexStart),
                     vertexLength=int(vertexLength))
        return None


class MGeometryLegacy(_RenderClass):
    """The legacy geometry view: primitives and the named data arrays that back them."""

    def __init__(self, other=None):
        self._primitives = []
        self._data = []
        if isinstance(other, MGeometryLegacy):
            self._primitives = list(other._primitives)
            self._data = list(other._data)

    def primitiveArrayCount(self):
        return len(self._primitives)

    def primitiveArray(self, arrayNumber):
        if not 0 <= int(arrayNumber) < len(self._primitives):
            return MGeometryPrimitive()
        return self._primitives[int(arrayNumber)]

    def _find(self, dataType, name=""):
        for item in self._data:
            if item[0] == int(dataType) and (not name or item[1] == str(name)):
                return item[2]
        return MGeometryData("", int(dataType), MGeometryData.kFloat, MGeometryData.kOne, 0)

    def position(self):
        return self._find(MGeometryData.kPosition)

    def normal(self):
        return self._find(MGeometryData.kNormal)

    def componentId(self):
        return self._find(MGeometryData.kUserData)

    def texCoord(self, name):
        return self._find(MGeometryData.kTexCoord, name)

    def color(self, name):
        return self._find(MGeometryData.kColor, name)

    def tangent(self, name):
        return self._find(MGeometryData.kTangent, name)

    def binormal(self, name):
        return self._find(MGeometryData.kBiNormal, name)

    def data(self, what, name):
        return self._find(int(what), name)


class MGeometryList(_RenderClass):
    """A cursor over the geometries a legacy draw procedure visits."""

    kNone = 0
    kMatrices = 1 << 0
    kFixedFunctionLighting = 1 << 1
    kCulling = 1 << 2
    kAll = -1

    kCullNone = 0
    kCullCW = 1
    kCullCCW = 2

    def __init__(self, info=None, initialCapacity=1):
        self._info = info
        self._capacity = max(1, int(initialCapacity))
        self._items = []
        self._index = 0

    def isDone(self):
        return self._index >= len(self._items)

    def next(self):
        if self._index < len(self._items):
            self._index += 1
        return None

    def reset(self):
        self._index = 0
        return None

    def length(self):
        return len(self._items)

    def setCurrentElement(self, i):
        self._index = max(0, min(int(i), len(self._items)))
        return None

    def geometry(self, setupFlags=kAll):
        if self.isDone():
            return MGeometryLegacy()
        return self._items[self._index][0]

    def objectToWorldMatrix(self):
        if self.isDone():
            return _om.MMatrix()
        return self._items[self._index][1]

    def projectionMatrix(self):
        if self.isDone():
            return _om.MMatrix()
        return self._items[self._index][2]

    def viewMatrix(self):
        if self.isDone():
            return _om.MMatrix()
        return self._items[self._index][3]

    def path(self):
        if self.isDone():
            return _om.MDagPath()
        return self._items[self._index][4]

    def cullMode(self):
        if self.isDone():
            return self.kCullNone
        return self._items[self._index][5]

    def addLast(self, path, components=None):
        if isinstance(path, MGeometryLegacy) and isinstance(components, _om.MMatrix):
            self._items.append((path, components, _om.MMatrix(), _om.MMatrix(), _om.MDagPath(), self.kCullNone))
            return True
        self._items.append((MGeometryLegacy(), _om.MMatrix(), _om.MMatrix(), _om.MMatrix(), path, self.kCullNone))
        return True


class MGeometryManager(_RenderClass):
    """The legacy geometry cache: default sphere, plane and cube geometry for a set of requirements."""

    kDefaultSphere = 0
    kDefaultPlane = 1
    kDefaultCube = 2

    _defaults = {}

    @staticmethod
    def getGeometry(shape, requirements, components=None):
        key = (str(shape), id(requirements), id(components))
        geometry = MGeometryManager._defaults.get(key)
        if geometry is None:
            geometry = MGeometryLegacy()
            MGeometryManager._defaults[key] = geometry
        return geometry

    @staticmethod
    def referenceDefaultGeometry(geomShape, requirements):
        key = (int(geomShape), id(requirements))
        if key not in MGeometryManager._defaults:
            MGeometryManager._defaults[key] = MGeometryList(None, 1)
        return MGeometryManager._defaults[key]

    @staticmethod
    def dereferenceDefaultGeometry(data):
        for key, value in list(MGeometryManager._defaults.items()):
            if value is data:
                del MGeometryManager._defaults[key]
        return None


class MGeometryUtilities(_RenderClass):
    """The viewport's geometry helpers: wire colour, display status and reference geometry."""

    kDefaultSphere = 0
    kDefaultPlane = 1
    kDefaultCube = 2

    _refs = {}

    @staticmethod
    def wireframeColor(path):
        try:
            return _om.MColor(path.inclusiveMatrix())
        except Exception:
            return _om.MColor(0.0, 0.0, 1.0, 1.0)

    @staticmethod
    def displayStatus(path, returnStatus=None):
        _st(returnStatus)
        return 0

    @staticmethod
    def acquireReferenceGeometry(shape, requirements):
        key = (int(shape), id(requirements))
        geometry = MGeometryUtilities._refs.get(key)
        if geometry is None:
            geometry = MGeometry()
            MGeometryUtilities._refs[key] = geometry
        return geometry

    @staticmethod
    def releaseReferenceGeometry(geometry):
        for key, value in list(MGeometryUtilities._refs.items()):
            if value is geometry:
                del MGeometryUtilities._refs[key]
        return None


class MGeometryExtractor(_RenderClass):
    """The geometry extractor: fills caller-provided buffers for the requirements and path it was built with."""

    def __init__(self, requirements=None, path=None, options=None, status=None, sharing=True):
        self._requirements = requirements
        self._path = path
        self._options = options
        self._sharing = bool(sharing)
        self._vertex_count = 0
        self._primitive_count = 0
        _st(status)

    def primitiveCount(self, indexDesc):
        return 0

    def populateIndexBuffer(self, data, primitiveCount, indexDesc):
        return None

    def vertexCount(self):
        return self._vertex_count

    def populateVertexBuffer(self, data, vertexCount, bufferDesc):
        return None

    @staticmethod
    def minimumBufferSize(primitiveCount, primitive, primitiveStride=0):
        count = int(primitiveCount)
        if int(primitive) in (MGeometry.kPoints,):
            return count
        if int(primitive) in (MGeometry.kLines, MGeometry.kAdjacentLines):
            return count * 2
        if int(primitive) in (MGeometry.kLineStrip, MGeometry.kAdjacentLineStrip):
            return count + 1
        if int(primitive) in (MGeometry.kTriangles, MGeometry.kAdjacentTriangles):
            return count * 3
        if int(primitive) in (MGeometry.kTriangleStrip, MGeometry.kAdjacentTriangleStrip):
            return count + 2
        if int(primitive) == MGeometry.kPatch:
            return count * max(1, int(primitiveStride))
        return count


class MHUDRender(MRenderOperation):
    """The HUD render operation: a named operation that offers 2D UI drawables."""

    def __init__(self):
        MRenderOperation.__init__(self, "HUD", MRenderOperation.kHUDRender)

    def name(self):
        return self.mName

    def hasUIDrawables(self):
        return True

    def addUIDrawables(self, drawManager2D, frameContext):
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Render operations and draw procedures


class MClearOperation(MRenderOperation):
    """A render operation that clears the colour, depth and stencil parts of its target."""

    kClearNone = 0
    kClearColor = 1
    kClearDepth = 1 << 1
    kClearStencil = 1 << 2
    kClearAll = ~0

    def __init__(self, name="Clear"):
        MRenderOperation.__init__(self, name, MRenderOperation.kClear)
        self.mClearMask = MClearOperation.kClearAll
        self.mClearColor = [0.0, 0.0, 0.0, 1.0]
        self.mClearColor2 = [0.0, 0.0, 0.0, 1.0]
        self.mClearGradient = False
        self.mClearStencil = 0
        self.mClearDepth = 1.0
        self._overrides_colors = False

    def overridesColors(self):
        return self._overrides_colors

    def mask(self):
        return self.mClearMask

    def clearColor(self):
        return self.mClearColor

    def clearGradient(self):
        return self.mClearGradient

    def clearColor2(self):
        return self.mClearColor2

    def clearStencil(self):
        return self.mClearStencil

    def clearDepth(self):
        return self.mClearDepth

    def setOverridesColors(self, override):
        self._overrides_colors = bool(override)
        return None

    def setMask(self, mask):
        self.mClearMask = int(mask)
        return None

    def setClearColor(self, value):
        self.mClearColor = _quad(value)
        return None

    def setClearGradient(self, value):
        self.mClearGradient = bool(value)
        return None

    def setClearColor2(self, value):
        self.mClearColor2 = _quad(value)
        return None

    def setClearStencil(self, value):
        self.mClearStencil = int(value)
        return None

    def setClearDepth(self, value):
        self.mClearDepth = float(value)
        return None


class MPresentTarget(MRenderOperation):
    """The operation that presents a colour target, optionally with depth and to a stereo buffer."""

    kCenterBuffer = 0
    kLeftBuffer = 1
    kRightBuffer = 2

    def __init__(self, name="PresentTarget"):
        MRenderOperation.__init__(self, name, MRenderOperation.kPresentTarget)
        self.mPresentDepth = False
        self.mTargetBackBuffer = MPresentTarget.kCenterBuffer

    def presentDepth(self):
        return self.mPresentDepth

    def setPresentDepth(self, val):
        self.mPresentDepth = bool(val)
        return None

    def enableSRGBWrite(self):
        return True

    def targetBackBuffer(self):
        return self.mTargetBackBuffer

    def setTargetBackBuffer(self, backBuffer):
        self.mTargetBackBuffer = int(backBuffer)
        return None


class MQuadRender(MRenderOperation):
    """A full-screen quad pass with its shader, clear operation and optional state overrides."""

    def __init__(self, name="QuadRender"):
        MRenderOperation.__init__(self, name, MRenderOperation.kQuadRender)
        self.mClearOperation = MClearOperation(name + "Clear")
        self._shader = None
        self._depth = None
        self._raster = None
        self._blend = None

    def shader(self):
        return self._shader

    def clearOperation(self):
        return self.mClearOperation

    def depthStencilStateOverride(self):
        return self._depth

    def rasterizerStateOverride(self):
        return self._raster

    def blendStateOverride(self):
        return self._blend


class MDrawProcedureBase(_RenderClass):
    """A named draw procedure that a call-location list can enable or disable."""

    def __init__(self, name=""):
        self._name = _s(name)
        self._enabled = True

    def execute(self):
        return False

    def setEnabled(self, value):
        self._enabled = bool(value)
        return None

    def enabled(self):
        return self._enabled

    def setName(self, name):
        self._name = _s(name)
        return None

    def name(self):
        return self._name


class MRenderOverride(_RenderClass):
    """A viewport render override: the operation list an iterator walks and the setup/cleanup hooks."""

    def __init__(self, name=""):
        self._name = _s(name)
        self._operations = []
        self._iterator = -1
        self._frame_context = None

    def supportedDrawAPIs(self):
        return 0

    def startOperationIterator(self):
        self._iterator = -1
        return True

    def renderOperation(self):
        if 0 <= self._iterator < len(self._operations):
            return self._operations[self._iterator]
        return None

    def nextRenderOperation(self):
        self._iterator += 1
        return self._iterator < len(self._operations)

    def name(self):
        return self._name

    def uiName(self):
        return self._name

    def setup(self, destination):
        return None

    def cleanup(self):
        return None

    def select(self, frameContext, selectInfo, useDepth, selectionList, worldSpaceHitPts):
        return False

    def getFrameContext(self):
        return self._frame_context


class MRenderParameters(_RenderClass):
    """A dynamic shader parameter block: typed values, arrays, semantics and typed getters."""

    kInvalid = 0
    kBoolean = 1
    kInteger = 2
    kFloat = 3
    kFloat2 = 4
    kFloat3 = 5
    kFloat4 = 6
    kFloat4x4Row = 7
    kFloat4x4Col = 8
    kTexture1 = 9
    kTexture2 = 10
    kTexture3 = 11
    kTextureCube = 12
    kSampler = 13
    kRenderTarget = 14
    kString = 15

    def __init__(self, other=None):
        self._values = {}
        self._semantics = {}
        if isinstance(other, MRenderParameters):
            self._values = dict(other._values)
            self._semantics = dict(other._semantics)

    def __copy__(self):
        return MRenderParameters(self)

    def parameterList(self, list):
        _array_out(list, self._values.keys())
        return None

    def parameterType(self, parameterName):
        value = self._values.get(str(parameterName))
        if value is None:
            return MRenderParameters.kInvalid
        if isinstance(value, bool):
            return MRenderParameters.kBoolean
        if isinstance(value, int):
            return MRenderParameters.kInteger
        if isinstance(value, str):
            return MRenderParameters.kString
        if isinstance(value, (list, tuple)):
            return MRenderParameters.kFloat4 if len(value) == 4 else MRenderParameters.kFloat3
        return MRenderParameters.kFloat

    def isArrayParameter(self, parameterName):
        value = self._values.get(str(parameterName))
        return isinstance(value, list) and len(value) == 0

    def semantic(self, parameterName):
        return _s(self._semantics.get(str(parameterName), ""))

    def _set(self, name, value, semantic=None):
        key = str(name)
        self._values[key] = value
        if semantic is not None:
            self._semantics[key] = str(semantic)
        return None

    def setParameter(self, parameterName, value):
        return self._set(parameterName, value)

    def setArrayParameter(self, parameterName, values, count):
        seq = list(values)[:int(count)] if values is not None else []
        return self._set(parameterName, seq)

    def getParameter(self, parameterName, value=None):
        key = str(parameterName)
        if key not in self._values:
            return 1
        stored = self._values[key]
        if value is None:
            return stored
        if isinstance(value, list):
            if isinstance(stored, (list, tuple)):
                value[:] = list(stored)
            else:
                value[:] = [stored]
        else:
            try:
                _om._copy(value, stored)
            except Exception:
                return 1
        return None


class MPassContext(_RenderClass):
    """The current pass's identifier, its semantic string list and any shader override instance."""

    kColorPassSemantic = _s("Color")
    kShadowPassSemantic = _s("Shadow")
    kPointLightShadowPassSemantic = _s("PointLightShadow")
    kDepthPassSemantic = _s("Depth")
    kNormalDepthPassSemantic = _s("NormalDepth")
    kOpaqueGeometrySemantic = _s("OpaqueGeometry")
    kPreUIGeometrySemantic = _s("PreUIGeometry")
    kPostUIGeometrySemantic = _s("PostUIGeometry")
    kUIGeometrySemantic = _s("UIGeometry")
    kOpaqueUISemantic = _s("OpaqueUI")
    kTransparentUISemantic = _s("TransparentUI")
    kXrayUISemantic = _s("XrayUI")
    kTransparentGeometrySemantic = _s("TransparentGeometry")
    kCullBackSemantic = _s("CullBack")
    kCullFrontSemantic = _s("CullFront")
    kMaterialOverrideSemantic = _s("MaterialOverride")
    kTransparentPeelSemantic = _s("TransparentPeel")
    kTransparentPeelAndAvgSemantic = _s("TransparentPeelAndAvg")
    kTransparentWeightedAvgSemantic = _s("TransparentWeightedAvg")
    kUserPassSemantic = _s("UserPass")
    kBeginRenderSemantic = _s("BeginRender")
    kBeginSceneRenderSemantic = _s("BeginSceneRender")
    kEndSceneRenderSemantic = _s("EndSceneRender")
    kEndRenderSemantic = _s("EndRender")
    kSelectionPassSemantic = _s("SelectionPass")
    kDOFPassSemantic = _s("DOF")
    kMotionVectorPassSemantic = _s("MotionVector")
    kPEPatternPassSemantic = _s("PEPattern")
    kNonPEPatternPassSemantic = _s("NonPEPattern")

    def __init__(self, passIdentifier="", semantics=None, shaderOverride=None):
        self._identifier = _s(passIdentifier)
        self._semantics = _om.MStringArray(list(semantics or []))
        self._shader_override = shaderOverride

    def passIdentifier(self):
        return self._identifier

    def passSemantics(self):
        return self._semantics

    def hasShaderOverride(self):
        return self._shader_override is not None

    def shaderOverrideInstance(self):
        return self._shader_override


class MRenderCallback(_RenderClass):
    """The legacy render callback: shadow, render, post-process hooks and the registered callback list."""

    _callbacks = []

    def __init__(self):
        self._registered = False

    def shadowCastCallback(self, data):
        return False

    def renderCallback(self, data):
        return False

    def postProcessCallback(self, data):
        return False

    @staticmethod
    def addCallback(callback, priority=0):
        MRenderCallback._callbacks.append((int(priority), callback))
        callback._registered = True
        return None

    @staticmethod
    def removeCallback(callback):
        MRenderCallback._callbacks = [entry for entry in MRenderCallback._callbacks if entry[1] is not callback]
        callback._registered = False
        return None

    @staticmethod
    def addRenderTileCallback(func, returnStatus=None):
        callback_id = getattr(_om.MMessage, "addRenderTileCallback", None)
        _st(returnStatus)
        return callback_id(func, None) if callable(callback_id) else 0


class MRenderData(_RenderClass):
    """The image and camera data a render callback receives, with its screen/world conversions."""

    def __init__(self):
        self.perspective = False
        self.resX = 0
        self.resY = 0
        self.left = 0
        self.bottom = 0
        self.right = 0
        self.top = 0
        self.bytesPerChannel = 1
        self.xsize = 0
        self.ysize = 0
        self.fieldOfView = 0.0
        self.aspectRatio = 1.0
        self.viewDirection = _om.MFloatVector(0.0, 0.0, -1.0)
        self.eyePoint = _om.MFloatPoint(0.0, 0.0, 0.0)
        self.worldToEyeMatrix = _om.MFloatMatrix()
        self.rgbaArr = None
        self.depthArr = None

    def _map(self, point, matrix):
        x, y, z = float(point.x), float(point.y), float(point.z)
        w = matrix[3][0] * x + matrix[3][1] * y + matrix[3][2] * z + matrix[3][3]
        if w == 0.0:
            w = 1.0
        return _om.MFloatPoint(
            (matrix[0][0] * x + matrix[0][1] * y + matrix[0][2] * z + matrix[0][3]) / w,
            (matrix[1][0] * x + matrix[1][1] * y + matrix[1][2] * z + matrix[1][3]) / w,
            (matrix[2][0] * x + matrix[2][1] * y + matrix[2][2] * z + matrix[2][3]) / w,
            1.0,
        )

    def worldToScreen(self, worldPoint, screenPoint):
        _value_out(screenPoint, self._map(worldPoint, self.worldToEyeMatrix))
        return None

    def screenToWorld(self, screenPoint, worldPoint):
        try:
            inverse = self.worldToEyeMatrix.inverse()
        except Exception:
            inverse = _om.MFloatMatrix()
        _value_out(worldPoint, self._map(screenPoint, inverse))
        return None


class MRenderScriptCallback(_RenderClass):
    """A script render callback: a name and an execute hook a subclass supplies."""

    def __init__(self):
        self._name = _s("")

    def name(self):
        return self._name

    def execute(self, params, arg1, arg2, arg3):
        return False


class MRenderSetup(_RenderClass):
    """The selected nodes a render layer enables, as render setup reports them."""

    @staticmethod
    def getEnabledSelectedNodeNames(renderLayerName, status=None):
        _st(status)
        names = _om.MStringArray()
        try:
            selection = _om.MGlobal.getActiveSelectionList()
            for i in range(selection.length()):
                obj = _om.MObject()
                selection.getDependNode(i, obj)
                names.append(_om.MFnDependencyNode(obj).name())
        except Exception:
            pass
        return names


class MRenderPassDef(_RenderClass):
    """A render pass definition: its identity, description, parameters and per-renderer implementation."""

    def __init__(self, passID="", passName="", passGroup="", description="", overload=False):
        self._id = str(passID)
        self._name = str(passName)
        self._group = str(passGroup)
        self._description = str(description)
        self._overload = bool(overload)
        self._parameters = {}
        self._implementation = None

    def getImplementation(self, renderer=None, fbType=None, numChannels=None, returnStatus=None):
        _st(returnStatus)
        return self._implementation

    def getID(self, returnStatus=None):
        _st(returnStatus)
        return _s(self._id)

    def getName(self, returnStatus=None):
        _st(returnStatus)
        return _s(self._name)

    def getGroup(self, returnStatus=None):
        _st(returnStatus)
        return _s(self._group)

    def getDescription(self, returnStatus=None):
        _st(returnStatus)
        return _s(self._description)

    def getAttributeType(self, attributeName, returnStatus=None):
        _st(returnStatus)
        entry = self._parameters.get(str(attributeName))
        return _s("" if entry is None else entry[0])

    def _add(self, kind, longName, shortName, UIName, minValue, maxValue, defaultValue):
        self._parameters[str(longName)] = (kind, str(shortName), str(UIName), minValue, maxValue, defaultValue)
        return None

    def addFloatParameter(self, longName, shortName, UIName, minValue, maxValue, defaultValue):
        return self._add("float", longName, shortName, UIName, minValue, maxValue, defaultValue)

    def addDoubleParameter(self, longName, shortName, UIName, minValue, maxValue, defaultValue):
        return self._add("double", longName, shortName, UIName, minValue, maxValue, defaultValue)

    def addIntParameter(self, longName, shortName, UIName, minValue, maxValue, defaultValue):
        return self._add("int", longName, shortName, UIName, minValue, maxValue, defaultValue)


class MRenderPassRegistry(_RenderClass):
    """The global table of render pass definitions, by pass ID."""

    _passes = {}

    @staticmethod
    def getRenderPassDefinition(passID, returnStatus=None):
        _st(returnStatus)
        return MRenderPassRegistry._passes.get(str(passID))

    @staticmethod
    def registerRenderPassDefinition(passID, passName, passGroup, description, overload=False, returnStatus=None):
        key = str(passID)
        existing = MRenderPassRegistry._passes.get(key)
        if existing is not None and not overload:
            _st(returnStatus, 1)
            return None
        made = MRenderPassDef(key, passName, passGroup, description, overload)
        MRenderPassRegistry._passes[key] = made
        _st(returnStatus)
        return made


class MPxRenderPassImpl(_RenderClass):
    """The plug-in's render-pass implementation: its supported type bits and frame-buffer semantic."""

    kUInt8 = 0x1
    kUInt16 = 0x2
    kUInt32 = 0x4
    kUInt64 = 0x8
    kInt8 = 0x10
    kInt16 = 0x20
    kInt32 = 0x40
    kInt64 = 0x80
    kFloat16 = 0x100
    kFloat32 = 0x200
    kFloat64 = 0x400
    kBit = 0x800
    kOther = 0x1000

    kInvalidSemantic = 0
    kColorSemantic = 1
    kVectorSemantic = 2
    kDirectionVectorSemantic = 3
    kDepthSemantic = 4
    kLabelSemantic = 5
    kMaskSemantic = 6
    kOtherSemantic = 7

    def __init__(self):
        self._renderer = ""

    def isCompatible(self, renderer):
        return not self._renderer or self._renderer == str(renderer)

    def typesSupported(self):
        return self.kFloat32

    def getDefaultType(self):
        return self.kFloat32

    def getNumChannels(self):
        return 4

    def frameBufferSemantic(self):
        return self.kColorSemantic

    def perLightPassContributionSupported(self):
        return False


# ---------------------------------------------------------------------------------------------------------------------
# Frame and draw contexts


class _Params:
    """A small holder for the context parameter structs the reference passes by reference."""

    def __init__(self, **values):
        self.__dict__.update(values)


class _EnvironmentParams(_Params):
    def __init__(self):
        _Params.__init__(self, background=0, environment=0, environmentIntensity=1.0, backgroundIntensity=1.0)


class _BackgroundParams(_Params):
    def __init__(self):
        _Params.__init__(self, color=_om.MColor(0.0, 0.0, 0.0, 1.0), color2=_om.MColor(0.0, 0.0, 0.0, 1.0),
                          gradient=False, texture=None)


class _DOFParams(_Params):
    def __init__(self):
        _Params.__init__(self, focusDistance=0.0, fStop=0.0, focalLength=0.0, enabled=False)


class _HwFogParams(_Params):
    def __init__(self):
        _Params.__init__(self, fogMode=0, fogColor=_om.MColor(0.0, 0.0, 0.0, 1.0), fogDensity=0.0,
                          fogStart=0.0, fogEnd=1.0)


class _RenderOverrideInformation(_Params):
    def __init__(self):
        _Params.__init__(self, name="", destination="", frameContext=None)


def _semantic_key(value):
    text = str(value).strip()
    if text.startswith("k") and len(text) > 1:
        text = text[1:]
    return "".join(ch for ch in text.lower() if ch.isalnum())


class MFrameContext(_RenderClass):
    """The viewport frame state: matrices, tuples, display style, lighting, fog and the exclusion bits."""

    kWorldMtx = 0
    kWorldTransposeMtx = 1
    kWorldInverseMtx = 2
    kWorldTranspInverseMtx = 3
    kViewMtx = 4
    kViewTransposeMtx = 5
    kViewInverseMtx = 6
    kViewTranspInverseMtx = 7
    kProjectionMtx = 8
    kProjectionTranposeMtx = 9
    kProjectionInverseMtx = 10
    kProjectionTranspInverseMtx = 11
    kViewProjMtx = 12
    kViewProjTranposeMtx = 13
    kViewProjInverseMtx = 14
    kViewProjTranspInverseMtx = 15
    kWorldViewMtx = 16
    kWorldViewTransposeMtx = 17
    kWorldViewInverseMtx = 18
    kWorldViewTranspInverseMtx = 19
    kWorldViewProjMtx = 20
    kWorldViewProjTransposeMtx = 21
    kWorldViewProjInverseMtx = 22
    kWorldViewProjTranspInverseMtx = 23

    kViewPosition = 0
    kViewDirection = 1
    kViewUp = 2
    kViewRight = 3
    kViewportPixelSize = 4
    kViewNearClipValue = 5
    kViewFarClipValue = 6
    kViewUnnormlizedNearClipValue = 7
    kViewUnnormalizedFarClipValue = 8

    kGouraudShaded = 0x1
    kWireFrame = 0x1 << 1
    kBoundingBox = 0x1 << 2
    kTextured = 0x1 << 3
    kDefaultMaterial = 0x1 << 4
    kXrayJoint = 0x1 << 5
    kXray = 0x1 << 6
    kTwoSidedLighting = 0x1 << 7
    kFlatShaded = 0x1 << 8
    kShadeActiveOnly = 0x1 << 9
    kXrayActiveComponents = 0x1 << 10
    kBackfaceCulling = 0x1 << 11
    kSmoothWireframe = 0x1 << 12

    kNoLighting = 0
    kAmbientLight = 1
    kLightDefault = 2
    kSelectedLights = 3
    kSceneLights = 4
    kCustomLights = 5

    kAmbientOcclusion = 0
    kMotionBlur = 1
    kGammaCorrection = 2
    kViewColorTransformEnabled = kGammaCorrection
    kDepthOfField = 3
    kAntiAliasing = 4

    kFogLinear = 0
    kFogExp = 1
    kFogExp2 = 2

    kUnsorted = 0
    kObjectSorting = 1
    kWeightedAverage = 2
    kDepthPeeling = 3

    kWireframeOnShadedFull = 0
    kWireFrameOnShadedReduced = 1
    kWireFrameOnShadedNone = 2

    k3dViewport = 0
    k2dViewport = 1
    kImage = 2

    kExcludeNone = 0
    kExcludeNurbsCurves = 1 << 0
    kExcludeNurbsSurfaces = 1 << 1
    kExcludeMeshes = 1 << 2
    kExcludePlanes = 1 << 3
    kExcludeLights = 1 << 4
    kExcludeCameras = 1 << 5
    kExcludeJoints = 1 << 6
    kExcludeIkHandles = 1 << 7
    kExcludeDeformers = 1 << 8
    kExcludeDynamics = 1 << 9
    kExcludeParticleInstancers = 1 << 10
    kExcludeLocators = 1 << 11
    kExcludeDimensions = 1 << 12
    kExcludeSelectHandles = 1 << 13
    kExcludePivots = 1 << 14
    kExcludeTextures = 1 << 15
    kExcludeGrid = 1 << 16
    kExcludeCVs = 1 << 17
    kExcludeHulls = 1 << 18
    kExcludeStrokes = 1 << 19
    kExcludeSubdivSurfaces = 1 << 20
    kExcludeFluids = 1 << 21
    kExcludeFollicles = 1 << 22
    kExcludeHairSystems = 1 << 23
    kExcludeImagePlane = 1 << 24
    kExcludeNCloths = 1 << 25
    kExcludeNRigids = 1 << 26
    kExcludeDynamicConstraints = 1 << 27
    kExcludeManipulators = 1 << 28
    kExcludeNParticles = 1 << 29
    kExcludeMotionTrails = 1 << 30
    kExcludeHoldOuts = 1 << 31
    kExcludePluginShapes = 1 << 32
    kExcludeHUD = 1 << 33
    kExcludeClipGhosts = 1 << 34
    kExcludeGreasePencils = 1 << 35
    kExcludeControllers = 1 << 36
    kExcludeAll = ~0

    _MATRIX_NAMES = {
        kWorldMtx: "world", kWorldTransposeMtx: "worldTranspose", kWorldInverseMtx: "worldInverse",
        kWorldTranspInverseMtx: "worldTransposeInverse", kViewMtx: "view", kViewTransposeMtx: "viewTranspose",
        kViewInverseMtx: "viewInverse", kViewTranspInverseMtx: "viewTransposeInverse",
        kProjectionMtx: "projection", kProjectionTranposeMtx: "projectionTranspose",
        kProjectionInverseMtx: "projectionInverse", kProjectionTranspInverseMtx: "projectionTransposeInverse",
        kViewProjMtx: "viewProjection", kViewProjTranposeMtx: "viewProjectionTranspose",
        kViewProjInverseMtx: "viewProjectionInverse", kViewProjTranspInverseMtx: "viewProjectionTransposeInverse",
        kWorldViewMtx: "worldView", kWorldViewTransposeMtx: "worldViewTranspose",
        kWorldViewInverseMtx: "worldViewInverse", kWorldViewTranspInverseMtx: "worldViewTransposeInverse",
        kWorldViewProjMtx: "worldViewProjection", kWorldViewProjTransposeMtx: "worldViewProjectionTranspose",
        kWorldViewProjInverseMtx: "worldViewProjectionInverse",
        kWorldViewProjTranspInverseMtx: "worldViewProjectionTransposeInverse",
    }
    _TUPLE_NAMES = {
        kViewPosition: "viewPosition", kViewDirection: "viewDirection", kViewUp: "viewUp",
        kViewRight: "viewRight", kViewportPixelSize: "viewportPixelSize", kViewNearClipValue: "viewNearClipValue",
        kViewFarClipValue: "viewFarClipValue", kViewUnnormlizedNearClipValue: "viewUnnormalizedNearClipValue",
        kViewUnnormalizedFarClipValue: "viewUnnormalizedFarClipValue",
    }

    def __init__(self):
        self._matrices = {}
        self._tuples = {}
        self._viewport = (0, 0, 0, 0)
        self._display_style = MFrameContext.kGouraudShaded | MFrameContext.kTextured
        self._lighting_mode = MFrameContext.kLightDefault
        self._light_limit = 8
        self._post_effects = {}
        self._fog = _HwFogParams()
        self._transparency = MFrameContext.kObjectSorting
        self._destination = MFrameContext.k3dViewport
        self._destination_name = _s("")
        self._exclusions = MFrameContext.kExcludeNone
        self._classifications = _om.MStringArray()
        self._background = _BackgroundParams()
        self._dof = _DOFParams()
        self._environment = _EnvironmentParams()
        self._override_info = _RenderOverrideInformation()
        self._camera_path = _om.MDagPath()
        self._selection_info = None
        self._world = _om.MMatrix()
        self._view = _om.MMatrix()
        self._projection = _om.MMatrix()

    def getMatrix(self, mtype, status=None):
        _st(status)
        key = self._MATRIX_NAMES.get(int(mtype))
        if key is None:
            _st(status, 1)
            return _om.MMatrix()
        return self._matrices.get(key, _om.MMatrix())

    def getTuple(self, ttype, status=None):
        _st(status)
        key = self._TUPLE_NAMES.get(int(ttype))
        return _om.MDoubleArray(self._tuples.get(key, []))

    def getViewportDimensions(self, originX, originY, width, height):
        _value_out(originX, self._viewport[0])
        _value_out(originY, self._viewport[1])
        _value_out(width, self._viewport[2])
        _value_out(height, self._viewport[3])
        return None

    def getGlobalLineWidth(self):
        return 1.0

    def getCurrentCameraPath(self, status=None):
        _st(status)
        return self._camera_path

    def getCurrentColorRenderTarget(self):
        return None

    def getCurrentDepthRenderTarget(self):
        return None

    def getDisplayStyle(self):
        return self._display_style

    def getLightingMode(self):
        return self._lighting_mode

    def getLightLimit(self):
        return self._light_limit

    def getEnvironmentParameters(self):
        return self._environment

    def getPostEffectEnabled(self, postEffectType):
        return bool(self._post_effects.get(int(postEffectType), False))

    def getHwFogParameters(self):
        return self._fog

    def getTransparencyAlgorithm(self):
        return self._transparency

    def renderingDestination(self, destinationName):
        _text_out(destinationName, self._destination_name)
        return self._destination

    def objectTypeExclusions(self):
        return self._exclusions

    def classificationExclusions(self, classification):
        _array_out(classification, [str(x) for x in self._classifications])
        return None

    def getBackgroundParameters(self, params):
        if params is not None:
            params.__dict__.update(self._background.__dict__)
        return None

    def getDOFParameters(self, params):
        if params is not None:
            params.__dict__.update(self._dof.__dict__)
        return None

    def getRenderOverrideInformation(self, info):
        if info is not None:
            info.__dict__.update(self._override_info.__dict__)
        return None

    def getSelectionInfo(self):
        return self._selection_info

    def worldToViewport(self, inPoint, xPos, yPos):
        m = self._matrices.get("worldViewProjection", _om.MMatrix())
        x, y, z = float(inPoint.x), float(inPoint.y), float(inPoint.z)
        w = m[3][0] * x + m[3][1] * y + m[3][2] * z + m[3][3] or 1.0
        nx = (m[0][0] * x + m[0][1] * y + m[0][2] * z + m[0][3]) / w
        ny = (m[1][0] * x + m[1][1] * y + m[1][2] * z + m[1][3]) / w
        _value_out(xPos, (nx * 0.5 + 0.5) * self._viewport[2])
        _value_out(yPos, (ny * 0.5 + 0.5) * self._viewport[3])
        return None

    def viewportToWorld(self, xPos, yPos, worldNearPt, worldFarPt):
        width = self._viewport[2] or 1
        height = self._viewport[3] or 1
        nx = (float(xPos) / width) * 2.0 - 1.0
        ny = (float(yPos) / height) * 2.0 - 1.0
        _value_out(worldNearPt, _om.MPoint(nx, ny, 0.0))
        _value_out(worldFarPt, _om.MPoint(nx, ny, 1.0))
        return None

    @staticmethod
    def semanticToMatrixType(value, status=None):
        key = _semantic_key(value)
        for number, name in MFrameContext._MATRIX_NAMES.items():
            if _semantic_key(name) == key:
                _st(status)
                return number
        _st(status, 1)
        return MFrameContext.kWorldMtx

    @staticmethod
    def semanticToTupleType(value, status=None):
        key = _semantic_key(value)
        for number, name in MFrameContext._TUPLE_NAMES.items():
            if _semantic_key(name) == key:
                _st(status)
                return number
        _st(status, 1)
        return MFrameContext.kViewPosition

    @staticmethod
    def inUserInteraction():
        return False

    @staticmethod
    def userChangingViewContext():
        return False

    @staticmethod
    def wireOnShadedMode():
        return MFrameContext.kWireframeOnShadedFull

    @staticmethod
    def shadeTemplates():
        return False


class MDrawContext(MFrameContext):
    """The draw context: a frame context plus its scene, light, target and internal-texture queries."""

    kFilteredToLightLimit = 0
    kFilteredIgnoreLightLimit = 1

    kDepthPeelingTranspDepthTexture = 0
    kDepthPeelingOpaqueDepthTexture = 1
    kIrradianceEnvironment = 2
    kSpecularEnvironment = 3
    kNumberOfInternalTextures = 4

    def __init__(self):
        MFrameContext.__init__(self)
        self._frame_stamp = 0
        self._scene_box = _om.MBoundingBox()
        self._frustum_box = _om.MBoundingBox()
        self._target_size = (0, 0)
        self._depth_range = (0.0, 1.0)
        self._neg_z = True
        self._lights = []
        self._state_manager = None
        self._pass_context = MPassContext()
        self._internal_textures = {}

    def getMatrix(self, mtype, status=None):
        return MFrameContext.getMatrix(self, mtype, status)

    def getTuple(self, ttype, status=None):
        return MFrameContext.getTuple(self, ttype, status)

    def getViewportDimensions(self, originX, originY, width, height):
        return MFrameContext.getViewportDimensions(self, originX, originY, width, height)

    def getFrameStamp(self):
        return self._frame_stamp

    def getSceneBox(self, status=None):
        _st(status)
        return self._scene_box

    def getFrustumBox(self, status=None):
        _st(status)
        return self._frustum_box

    def getRenderTargetSize(self, width, height):
        _value_out(width, self._target_size[0])
        _value_out(height, self._target_size[1])
        return None

    def getDepthRange(self, nearVal, farVal):
        _value_out(nearVal, self._depth_range[0])
        _value_out(farVal, self._depth_range[1])
        return None

    def viewDirectionAlongNegZ(self, status=None):
        _st(status)
        return self._neg_z

    def numberOfActiveLights(self, *args):
        status = args[-1] if args and not isinstance(args[-1], int) else None
        _st(status)
        return len(self._lights)

    def getLightInformation(self, lightNumber, positions, direction, intensity, color, hasDirection, hasPosition,
                            lightFilter=0):
        i = int(lightNumber)
        if not 0 <= i < len(self._lights):
            return 1
        light = self._lights[i]
        _array_out(positions, [light.get("position", _om.MFloatPoint(0.0, 0.0, 0.0))])
        _value_out(direction, light.get("direction", _om.MFloatVector(0.0, 0.0, -1.0)))
        _value_out(intensity, light.get("intensity", 1.0))
        _value_out(color, light.get("color", _om.MColor(1.0, 1.0, 1.0, 1.0)))
        _value_out(hasDirection, light.get("hasDirection", False))
        _value_out(hasPosition, light.get("hasPosition", True))
        return None

    def getLightParameterInformation(self, lightNumber, lightFilter=0):
        i = int(lightNumber)
        if not 0 <= i < len(self._lights):
            return None
        return MLightParameterInformation(params=self._lights[i].get("parameters"))

    def getStateManager(self):
        return self._state_manager

    def getPassContext(self):
        return self._pass_context

    def copyCurrentColorRenderTarget(self, name):
        return None

    def copyCurrentDepthRenderTarget(self, name):
        return None

    def copyCurrentColorRenderTargetToTexture(self):
        return None

    def copyCurrentDepthRenderTargetToTexture(self):
        return None

    def getInternalTexture(self, internalTexture):
        return self._internal_textures.get(int(internalTexture))

    def isMultiDraw(self):
        return False


class MLightParameterInformation(_RenderClass):
    """The parameter set of one active light, addressed by parameter name or stock semantic."""

    kInvalid = 0
    kBoolean = 1
    kInteger = 2
    kFloat = 3
    kFloat2 = 4
    kFloat3 = 5
    kFloat4 = 6
    kFloat4x4Row = 7
    kFloat4x4Col = 8
    kTexture2 = 9
    kSampler = 10
    kTextureCube = 11

    kNoSemantic = 0
    kLightEnabled = 1
    kWorldPosition = 2
    kWorldDirection = 3
    kIntensity = 4
    kColor = 5
    kEmitsDiffuse = 6
    kEmitsSpecular = 7
    kDecayRate = 8
    kDropoff = 9
    kCosConeAngle = 10
    kStartShadowParameters = 11
    kShadowMap = 12
    kShadowSamp = 13
    kShadowBias = 14
    kShadowMapSize = 15
    kShadowViewProj = 16
    kShadowColor = 17
    kGlobalShadowOn = 18
    kShadowOn = 19
    kShadowDirty = 20
    kDepthRange = 21

    def __init__(self, lightType="", path=None, params=None):
        self._type = str(lightType)
        self._path = path if path is not None else _om.MDagPath()
        self._params = dict(params or {})
        self._semantics = {}
        self._arrays = {}

    def parameterList(self, list):
        _array_out(list, self._params.keys())
        return None

    def parameterType(self, parameterName):
        value = self._params.get(str(parameterName))
        if isinstance(value, bool):
            return MLightParameterInformation.kBoolean
        if isinstance(value, int):
            return MLightParameterInformation.kInteger
        if isinstance(value, (list, tuple)):
            return {1: MLightParameterInformation.kFloat, 2: MLightParameterInformation.kFloat2,
                    3: MLightParameterInformation.kFloat3, 4: MLightParameterInformation.kFloat4,
                    16: MLightParameterInformation.kFloat4x4Col}.get(len(value), MLightParameterInformation.kFloat)
        if isinstance(value, str):
            return MLightParameterInformation.kTexture2
        return MLightParameterInformation.kFloat

    def parameterSemantic(self, parameterName):
        return self._semantics.get(str(parameterName), MLightParameterInformation.kNoSemantic)

    def parameterNames(self, semantic, list):
        _array_out(list, [name for name, value in self._semantics.items() if value == int(semantic)])
        return None

    def arrayParameterCount(self, parameterName):
        value = self._params.get(str(parameterName))
        return len(value) if isinstance(value, (list, tuple)) else 1

    def _get(self, key, out):
        key = str(key)
        if key not in self._params:
            return 1
        value = self._params[key]
        if isinstance(out, list):
            out[:] = list(value) if isinstance(value, (list, tuple)) else [value]
        else:
            try:
                _om._copy(out, value)
            except Exception:
                return 1
        return None

    def getParameter(self, parameter, value):
        return self._get(parameter, value)

    def getParameterTextureHandle(self, parameter):
        value = self._params.get(str(parameter))
        return value if not isinstance(value, (list, tuple, int, float, bool)) else None

    def lightType(self):
        return _s(self._type)

    def lightPath(self, status=None):
        _st(status)
        return self._path


# ---------------------------------------------------------------------------------------------------------------------
# Render items


class MRenderItem(_RenderClass):
    """A single drawable: its geometry, shader, transform, selection and consolidation state."""

    MaterialSceneItem = 0
    NonMaterialSceneItem = 1
    DecorationItem = 2
    InternalItem = 3
    InternalMaterialItem = 4
    InternalTexturedMaterialItem = 5
    InternalUnsupportedMaterialItem = 6
    OverrideNonMaterialItem = 7

    IgnoreDefaultMaterialMode = 0
    DrawOnlyWhenDefaultMaterialActive = 1
    SkipWhenDefaultMaterialActive = 2

    sDormantFilledDepthPriority = 0
    sDormantWireDepthPriority = 1
    sHiliteWireDepthPriority = 2
    sActiveWireDepthPriority = 3
    sActiveLineDepthPriority = 4
    sDormantPointDepthPriority = 5
    sActivePointDepthPriority = 6
    sSelectionDepthPriority = 7

    _next_id = 1

    def __init__(self, name="", type=MaterialSceneItem, primitive=0):
        self._name = str(name)
        self._type = int(type)
        self._primitive = int(primitive)
        self._stride = 0
        self._draw_mode = MGeometry.kShaded
        self._matrix = _om.MMatrix()
        self._shader = None
        self._shader_node = None
        self._shader_from_node = False
        self._shader_params = {}
        self._excluded = False
        self._advanced_transparency = False
        self._custom_data = None
        self._viewport_item = None
        self._enabled = True
        self._casts = True
        self._receives = True
        self._priority = 0
        self._path = _om.MDagPath()
        self._component = _om.MObject()
        self._shading_component = _om.MObject()
        self._allow_isolate = False
        self._isolate_copy = False
        self._buffers = _VertexBufferDescriptorList()
        self._geometry = None
        self._bbox = _om.MBoundingBox()
        self._consolidated = False
        self._multi_draw = False
        self._index_mapping = MGeometryIndexMapping()
        self._want_consolidation = False
        self._maya_instancer = False
        self._treat_transparent = False
        self._default_material = MRenderItem.IgnoreDefaultMaterialMode
        self._selection_mask = None
        self._exclusion_flag = 0
        self._subscene_consolidation = False
        self._buffer = None
        self._id = MRenderItem._next_id
        MRenderItem._next_id += 1

    def setDrawMode(self, mode):
        self._draw_mode = int(mode)
        return None

    def setMatrix(self, mat):
        if mat is not None:
            self._matrix = _om.MMatrix(mat)
        return True

    def setShader(self, shader, customStreamName=None):
        self._shader = shader
        self._shader_from_node = False
        return True

    def setShaderFromNode2(self, shaderNode, shapePath, linkLostCb=None, linkLostUserData=None, nonTextured=False):
        self._shader_node = shaderNode
        self._shader_from_node = True
        return None

    def setShaderFromNode(self, shaderNode, shapePath, linkLostCb=None, linkLostUserData=None, nonTextured=False):
        self._shader_node = shaderNode
        self._shader_from_node = True
        return True

    def setExcludedFromPostEffects(self, exclude):
        self._excluded = bool(exclude)
        return None

    def setSupportsAdvancedTransparency(self, support):
        self._advanced_transparency = bool(support)
        return None

    def setCustomData(self, userData, maybe=None):
        self._custom_data = userData if maybe is None else maybe
        return None

    def addViewportComputeItem(self, viewportComputeItem):
        self._viewport_item = viewportComputeItem
        return None

    def enable(self, on):
        self._enabled = bool(on)
        return None

    def castsShadows(self, on=None):
        if on is None:
            return self._casts
        self._casts = bool(on)
        return None

    def receivesShadows(self, on=None):
        if on is None:
            return self._receives
        self._receives = bool(on)
        return None

    def depthPriority(self, val=None):
        if val is None:
            return self._priority
        self._priority = int(val)
        return None

    def InternalObjectId(self):
        return self._id

    def isShaderFromNode(self):
        return self._shader_from_node

    def getShader(self):
        return self._shader

    def associateWithIndexBuffer(self, buffer):
        self._buffer = buffer
        return buffer is None or isinstance(buffer, MIndexBuffer)

    def excludedFromPostEffects(self):
        return self._excluded

    def supportsAdvancedTransparency(self):
        return self._advanced_transparency

    def customData(self):
        return self._custom_data

    def getCustomData(self):
        return self._custom_data

    def viewportComputeItem(self):
        return self._viewport_item

    def isEnabled(self):
        return self._enabled

    def castsShadows(self):
        return self._casts

    def receivesShadows(self):
        return self._receives

    def depthPriority(self):
        return self._priority

    def name(self):
        return _s(self._name)

    def setPrimitive(self, primitive, stride=0):
        self._primitive = int(primitive)
        self._stride = int(stride)
        return None

    def drawMode(self):
        return self._draw_mode

    def sourceDagPath(self):
        return self._path

    def component(self):
        return self._component

    def shadingComponent(self):
        return self._shading_component

    def setAllowIsolateSelectCopy(self, state):
        self._allow_isolate = bool(state)
        return None

    def allowIsolateSelectCopy(self):
        return self._allow_isolate

    def isIsolateSelectCopy(self):
        return self._isolate_copy

    def requiredVertexBuffers(self):
        return self._buffers

    def geometry(self, value=None):
        if value is None:
            return self._geometry
        self._geometry = value
        return None

    def boundingBox(self, space=0, status=None):
        _st(status)
        return self._bbox

    def setBoundingBox(self, bounds):
        self._bbox = bounds
        return None

    def isConsolidated(self):
        return self._consolidated

    def isMultiDraw(self):
        return self._multi_draw

    def sourceIndexMapping(self, geometryIndexMapping):
        if geometryIndexMapping is not None:
            geometryIndexMapping.__dict__.update(self._index_mapping.__dict__)
        return None

    def isSourceIndexMappingValid(self, geometryIndexMapping):
        return isinstance(geometryIndexMapping, MGeometryIndexMapping)

    def setSourceIndexMapping(self, geometryIndexMapping):
        self._index_mapping = geometryIndexMapping
        return None

    def wantConsolidation(self):
        return self._want_consolidation

    def setWantConsolidation(self, state):
        self._want_consolidation = bool(state)
        return None

    def isCompatibleWithMayaInstancer(self):
        return self._maya_instancer

    def setCompatibleWithMayaInstancer(self, state):
        self._maya_instancer = bool(state)
        return None

    def setTreatAsTransparent(self, val):
        self._treat_transparent = bool(val)
        return None

    def getDefaultMaterialHandling(self):
        return self._default_material

    def setDefaultMaterialHandling(self, state):
        self._default_material = int(state)
        return None

    def selectionMask(self):
        if self._selection_mask is None:
            try:
                self._selection_mask = _om.MSelectionMask()
            except Exception:
                self._selection_mask = None
        return self._selection_mask

    def setSelectionMask(self, mask):
        self._selection_mask = mask
        return None

    def objectTypeExclusionFlag(self):
        return self._exclusion_flag

    def setObjectTypeExclusionFlag(self, flag):
        self._exclusion_flag = int(flag)
        return None

    def availableShaderParameters(self, parameterNames, status=None):
        _st(status)
        _array_out(parameterNames, self._shader_params.keys())
        return len(self._shader_params)

    def getShaderBoolParameter(self, parameterName, status=None):
        _st(status)
        return bool(self._shader_params.get(str(parameterName), False))

    def getShaderIntParameter(self, parameterName, status=None):
        _st(status)
        return int(self._shader_params.get(str(parameterName), 0))

    def getShaderFloatParameter(self, parameterName, status=None):
        _st(status)
        return float(self._shader_params.get(str(parameterName), 0.0))

    def getShaderFloatArrayParameter(self, parameterName, size, status=None):
        _st(status)
        value = self._shader_params.get(str(parameterName), [])
        value = list(value) if isinstance(value, (list, tuple)) else [float(value)]
        _value_out(size, len(value))
        return value

    def wantSubSceneConsolidation(self):
        return self._subscene_consolidation

    def setWantSubSceneConsolidation(self, state):
        self._subscene_consolidation = bool(state)
        return None

    def setShaderFromNodePython2(self, shaderNode, shapePath, linkLostCb=None, linkLostUserData=None,
                                 nonTextured=False):
        return self.setShaderFromNode2(shaderNode, shapePath, linkLostCb, linkLostUserData, nonTextured)

    def setShaderFromNodePython(self, shaderNode, shapePath, linkLostCb=None, linkLostUserData=None,
                                nonTextured=False):
        return self.setShaderFromNode(shaderNode, shapePath, linkLostCb, linkLostUserData, nonTextured)

    @staticmethod
    def Create(name, *args, **kwargs):
        if isinstance(name, MRenderItem):
            item = name
            made = MRenderItem(item._name, item._type, item._primitive)
            made.__dict__.update(item.__dict__)
            return made
        if args and isinstance(args[0], int):
            if len(args) >= 2 and isinstance(args[1], int):
                if len(args) >= 3 and isinstance(args[2], int):
                    return MRenderItem(str(name), args[0], args[1])
                return MRenderItem(str(name), args[0], args[1])
        if len(args) >= 2 and isinstance(args[0], int) and isinstance(args[1], int):
            made = MRenderItem(str(name), MRenderItem.MaterialSceneItem, args[0])
            made._draw_mode = args[1]
            return made
        return MRenderItem(str(name), kwargs.get("type", MRenderItem.MaterialSceneItem),
                           kwargs.get("primitive", 0))

    @staticmethod
    def Destroy(item):
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Draw registry


class MDrawRegistry(_RenderClass):
    """The classification-keyed registry of draw-override and generator creators."""

    _registered = {}
    _callable_info = None

    @staticmethod
    def setCallableInfo(info):
        MDrawRegistry._callable_info = info
        return None

    @staticmethod
    def getCallableInfo():
        return MDrawRegistry._callable_info


def _register_kind(kind):
    def register(classification, registrantId, creator=None, *args):
        MDrawRegistry._registered[(kind, str(classification), str(registrantId))] = creator
        return None
    return staticmethod(register)


def _deregister_kind(kind):
    def deregister(classification, registrantId, *args):
        MDrawRegistry._registered.pop((kind, str(classification), str(registrantId)), None)
        return None
    return staticmethod(deregister)


def _register_buffer_kind(kind):
    def register(bufferName, creator=None, *args):
        MDrawRegistry._registered[(kind, str(bufferName), "")] = creator
        return None
    return staticmethod(register)


def _deregister_buffer_kind(kind):
    def deregister(bufferName, *args):
        MDrawRegistry._registered.pop((kind, str(bufferName), ""), None)
        return None
    return staticmethod(deregister)


for _kind, _suffix in (
    ("ShadingNodeOverride", "ShadingNodeOverrideCreator"), ("SurfaceShadingNodeOverride",
    "SurfaceShadingNodeOverrideCreator"), ("ShaderOverride", "ShaderOverrideCreator"),
    ("GeometryOverride", "GeometryOverrideCreator"), ("DrawOverride", "DrawOverrideCreator"),
    ("SubSceneOverride", "SubSceneOverrideCreator"), ("ImagePlaneOverride", "ImagePlaneOverrideCreator"),
):
    setattr(MDrawRegistry, "register" + _suffix, _register_kind(_kind))
    setattr(MDrawRegistry, "deregister" + _suffix, _deregister_kind(_kind))
for _kind, _suffix in (
    ("VertexBufferGenerator", "VertexBufferGenerator"), ("VertexBufferMutator", "VertexBufferMutator"),
    ("PrimitiveGenerator", "PrimitiveGenerator"), ("IndexBufferMutator", "IndexBufferMutator"),
    ("ComponentConverter", "ComponentConverter"),
):
    setattr(MDrawRegistry, "register" + _suffix, _register_buffer_kind(_kind))
    setattr(MDrawRegistry, "deregister" + _suffix, _deregister_buffer_kind(_kind))
del _kind, _suffix


# ---------------------------------------------------------------------------------------------------------------------
# Node function sets


class _FnNodeBase(_RenderClass):
    """The object binding shared by the render node function sets."""

    _fn_type = 0

    def __init__(self, object=None, status=None):
        self._object = object if object is not None else _om.MObject()
        _st(status)

    def setObject(self, object):
        self._object = object
        return self

    def object(self):
        return self._object

    def type(self):
        return self._fn_type

    def name(self):
        if self._object is None or self._object.isNull():
            return _s("")
        return _om.MFnDependencyNode(self._object).name()

    def typeName(self):
        if self._object is None or self._object.isNull():
            return _s("")
        return _om.MFnDependencyNode(self._object).typeName()


class MFnImageSource(_FnNodeBase):
    """The image-source function set: the image name a camera, layer and frame resolve to."""

    def __init__(self, object=None, status=None, *args):
        src = next((a for a in (object,) + args if isinstance(a, _om.MObject)), None)
        _FnNodeBase.__init__(self, src, status)

    def getImageName(self, pathType, frameNumber, sceneName, camera, renderLayer, bufferName=None, status=None):
        _st(status)
        template = str(_om.MFnDependencyNode(self._object).findPlug("imageName", False).asString()) \
            if self._object is not None and not self._object.isNull() else ""
        name = template or (str(sceneName) + ".iff")
        if bufferName is not None:
            _text_out(bufferName, name)
        return _s(name)


class MFnRenderLayer(_FnNodeBase):
    """The render-layer function set: membership, children and the passes that use the layer."""

    def __init__(self, object=None, status=None, *args):
        src = next((a for a in (object,) + args if isinstance(a, _om.MObject)), None)
        _FnNodeBase.__init__(self, src, status)

    def inLayer(self, transform, status=None):
        _st(status)
        return False

    def layerChildren(self, children, recurse=False):
        _array_out(children, [])
        return None

    def inCurrentRenderLayer(self, objectPath, status=None):
        _st(status)
        return False

    def listMembers(self, objectsInLayer):
        _array_out(objectsInLayer, [])
        return None

    def isPlugAdjusted(self, scenePlug, status=None):
        _st(status)
        return False

    def adjustmentPlug(self, scenePlug, status=None):
        _st(status)
        return _om.MPlug()

    def externalRenderPasses(self, renderPassArray):
        _array_out(renderPassArray, [])
        return None

    def passHasObject(self, renderPass, objectPath, status=None):
        _st(status)
        return False

    def passHasLight(self, renderPass, light, status=None):
        _st(status)
        return False

    @staticmethod
    def findLayerByName(renderLayer, status=None):
        _st(status)
        try:
            node = _om.MSelectionList().add(str(renderLayer)).getDependNode(0)
            return node
        except Exception:
            return _om.MObject()

    @staticmethod
    def defaultRenderLayer(status=None):
        _st(status)
        return _om.MObject()

    @staticmethod
    def listAllRenderLayers(rl):
        _array_out(rl, [])
        return None

    @staticmethod
    def currentLayer(status=None):
        _st(status)
        return _om.MObject()


class MFnRenderPass(_FnNodeBase):
    """The render-pass function set: its implementation, frame-buffer type and pass ID."""

    def __init__(self, object=None, status=None, *args):
        src = next((a for a in (object,) + args if isinstance(a, _om.MObject)), None)
        _FnNodeBase.__init__(self, src, status)
        self._impl = None

    def setImplementation(self, renderer, status=None):
        _st(status)
        return self._impl

    def getImplementation(self):
        return self._impl

    def frameBufferType(self, status=None):
        _st(status)
        return 0

    def frameBufferChannels(self, status=None):
        _st(status)
        return 4

    def usesFiltering(self, status=None):
        _st(status)
        return False

    def passID(self, status=None):
        _st(status)
        return _s("")

    def customTokenString(self, status=None):
        _st(status)
        return _s("")


# ---------------------------------------------------------------------------------------------------------------------
# Common render settings, colour management and pickers


class MCommonRenderSettingsData(_RenderClass):
    """The render globals a frame name is built from: range, camera, layer and the token pattern."""

    kRelativePath = 0
    kFullPathImage = 1
    kFullPathTmp = 2

    def __init__(self):
        self.name = _s("")
        self.namingScheme = 0
        self.framePadding = 4
        self.namePattern = _s("")
        self.imageFormat = 0
        self.customImageFormat = _s("")
        self.frameStart = _om.MTime(1.0)
        self.frameEnd = _om.MTime(1.0)
        self.frameBy = 1.0
        self.skipExistingFrames = False
        self.renderAll = False
        self.useCustomExt = False
        self.customExt = _s("")
        self.renumberFrames = False
        self.renumberStart = 1.0
        self.renumberBy = 1.0
        self.width = 1920
        self.height = 1080
        self.deviceAspectRatio = 1.0
        self.pixelAspectRatio = 1.0
        self.dotPerInch = 72.0
        self.enableDefaultLight = True
        self.preMel = _s("")
        self.postMel = _s("")
        self.preRenderLayerMel = _s("")
        self.postRenderLayerMel = _s("")
        self.preRenderMel = _s("")
        self.postRenderMel = _s("")
        self._pass = ""
        self._field = ""

    def isAnimated(self):
        return float(self.frameEnd.value()) > float(self.frameStart.value()) and float(self.frameBy) != 0.0

    def isMovieFormat(self):
        return str(self.customImageFormat).lower() in ("avi", "mov", "mp4", "qt") or bool(self.customExt) and \
            str(self.customExt).lower() in ("avi", "mov", "mp4", "qt")

    def setPassName(self, passName):
        self._pass = str(passName)
        return None

    def setFieldName(self, field):
        self._field = str(field)
        return None

    def _format(self, pathType, frameNumber, sceneName, cameraName, fileFormat, layer, customTokenString=""):
        frame = float(frameNumber)
        if self.renumberFrames:
            frame = float(self.renumberStart) + (frame - float(self.frameStart.value())) * float(self.renumberBy)
        text = str(self.namePattern) or "<Scene>_<Camera>.<Extension>"
        ext = str(fileFormat) or "iff"
        if self.useCustomExt and str(self.customExt):
            ext = str(self.customExt)
        layer_name = ""
        if layer is not None and isinstance(layer, _om.MObject) and not layer.isNull():
            try:
                layer_name = str(_om.MFnDependencyNode(layer).name())
            except Exception:
                layer_name = ""
        tokens = {
            "<Scene>": str(sceneName) or "scene", "<Camera>": str(cameraName) or "camera",
            "<Layer>": layer_name, "<RenderPass>": self._pass, "<Pass>": self._pass, "<Field>": self._field,
            "<Extension>": ext, "<Ext>": ext, "<Format>": ext, "<Version>": "1",
            "<f>": ("%" + "0" + str(int(self.framePadding)) + "d") % int(frame),
            "<Frame>": ("%" + "0" + str(int(self.framePadding)) + "d") % int(frame),
        }
        for key, value in tokens.items():
            text = text.replace(key, value)
        if "<f>" not in str(self.namePattern) and "<Frame>" not in str(self.namePattern):
            padded = ("%" + "0" + str(int(self.framePadding)) + "d") % int(frame)
            base, _, suffix = text.rpartition(".")
            text = (base + "." + padded + "." + suffix) if suffix else (text + "." + padded)
        if customTokenString:
            for pair in str(customTokenString).split(";"):
                if "=" in pair:
                    key, value = pair.split("=", 1)
                    text = text.replace("<" + key + ">", value)
        if int(pathType) == MCommonRenderSettingsData.kRelativePath:
            return text
        return text

    def getImageName(self, pathType, frameNumber, sceneName, cameraName, fileFormat, layer, *args):
        status = args[-1] if args and isinstance(args[-1], _om.MStatus) else None
        _st(status)
        custom = str(args[0]) if args and isinstance(args[0], str) else ""
        return _s(self._format(pathType, frameNumber, sceneName, cameraName, fileFormat, layer, custom))

    def shouldRenderFrameAtTime(self, pathType, frameNumber, sceneName, cameraName, fileFormat, layer,
                                customTokenString=""):
        frame = float(frameNumber)
        return (float(self.frameStart.value()) <= frame <= float(self.frameEnd.value())
                and (float(self.frameBy) == 0.0 or abs((frame - float(self.frameStart.value())) %
                                                      float(self.frameBy)) < 1e-9))

    def getBufferName(self, renderPass, layer, cameraName, customTokenString="", leaveUnmatchedTokens=False,
                      status=None):
        _st(status)
        parts = [str(cameraName)]
        for obj in (renderPass, layer):
            if obj is not None and isinstance(obj, _om.MObject) and not obj.isNull():
                try:
                    parts.append(str(_om.MFnDependencyNode(obj).name()))
                except Exception:
                    pass
        if customTokenString:
            parts.append(str(customTokenString))
        return _s("_".join(p for p in parts if p))

    @staticmethod
    def getPreRenderFrameCmd():
        return _s("")

    @staticmethod
    def getPostRenderFrameCmd():
        return _s("")


class MColorManagementNodes(_RenderClass):
    """Which image nodes are colour-manageable and which the host has already colour-managed."""

    _managed = set()

    @staticmethod
    def isColorManageable(object):
        return isinstance(object, _om.MObject) and not object.isNull()

    @staticmethod
    def isColorManaged(object):
        return id(object) in MColorManagementNodes._managed

    @staticmethod
    def colorManage(object, filename, dgModifier):
        if isinstance(object, _om.MObject) and not object.isNull():
            MColorManagementNodes._managed.add(id(object))
        return None

    @staticmethod
    def colorManageAllNodes(dgModifier):
        return None


class MColorManagementUtilities(_RenderClass):
    """The colour-management state: availability, the color transform cache IDs and node connections."""

    _enabled = True
    _connected = set()

    @staticmethod
    def getColorTransformCacheIdForInputSpace(inputSpaceName, transformId):
        _text_out(transformId, "colorTransform_" + str(inputSpaceName))
        return None

    @staticmethod
    def getColorTransformCacheIdForOutputTransform(transformId):
        _text_out(transformId, "colorTransform_output")
        return None

    @staticmethod
    def isColorManagementEnabled():
        return MColorManagementUtilities._enabled

    @staticmethod
    def isColorManagementAvailable():
        return True

    @staticmethod
    def connectDependencyNodeToColorManagement(object):
        if isinstance(object, _om.MObject) and not object.isNull():
            MColorManagementUtilities._connected.add(id(object))
        return None


class MColorPickerCallback(_RenderClass):
    """The callback a registered colour-picking widget answers with its colour for a point."""

    def __init__(self, key=None):
        self._key = key

    def getColor(self, widget, point, boolArg):
        return _om.MColor(0.0, 0.0, 0.0, 1.0)

    def getKey(self):
        return self._key


class MColorPickerUtilities(_RenderClass):
    """The widget-to-callback registry used by interactive colour picking."""

    _callbacks = {}

    @staticmethod
    def isRegisteredToColorPicking(widget):
        return id(widget) in MColorPickerUtilities._callbacks

    @staticmethod
    def doRegisterToColorPicking(widget, callback):
        MColorPickerUtilities._callbacks[id(widget)] = callback
        return None

    @staticmethod
    def unregisterFromColorPicking(widget):
        MColorPickerUtilities._callbacks.pop(id(widget), None)
        return None


class MD3D9Renderer(_RenderClass):
    """The legacy D3D9 swatch renderer: its context size, background colour and read-back image."""

    _instance = None

    def __init__(self):
        self._width = 0
        self._height = 0
        self._background = _om.MColor(0.0, 0.0, 0.0, 1.0)
        self._pixels = None

    def makeSwatchContextCurrent(self, width, height):
        _value_out(width, self._width)
        _value_out(height, self._height)
        return None

    def setBackgroundColor(self, color):
        self._background = color
        return None

    def readSwatchContextPixels(self, image):
        return None

    @staticmethod
    def theRenderer():
        if MD3D9Renderer._instance is None:
            MD3D9Renderer._instance = MD3D9Renderer()
        return MD3D9Renderer._instance


# ---------------------------------------------------------------------------------------------------------------------
# Fragment, texture, hardware and callback managers


class MFragmentManager(_RenderClass):
    """The shader fragment library: fragment text, fragment graphs and the automatic stage-input map."""

    kVertexShader = 0
    kPixelShader = 1
    kGeometryShader = 2
    kHullShader = 3
    kHullConstantShader = 4
    kDomainShader = 5

    _instance = None

    def __init__(self):
        self._fragments = {}
        self._paths = []
        self._automatic = {}
        self._mappings = {}
        self._effect_dir = _s("")
        self._intermediate_dir = _s("")

    def hasFragment(self, fragmentName):
        return str(fragmentName) in self._fragments

    def fragmentList(self, fragmentNames):
        _array_out(fragmentNames, self._fragments.keys())
        return None

    def getFragmentXML(self, fragmentName, buffer, includeUpstreamNodes=False, objectContext=None):
        key = str(fragmentName)
        if key not in self._fragments:
            return False
        _text_out(buffer, self._fragments[key])
        return True

    def addShadeFragmentFromBuffer(self, buffer, hidden):
        name = "fragment%d" % (len(self._fragments) + 1)
        self._fragments[name] = str(buffer)
        return _s(name)

    def addShadeFragmentFromFile(self, fileName, hidden):
        try:
            with open(str(fileName), "r") as handle:
                text = handle.read()
        except Exception:
            text = ""
        return self.addShadeFragmentFromBuffer(text, hidden)

    def addFragmentGraphFromBuffer(self, buffer):
        return self.addShadeFragmentFromBuffer(buffer, True)

    def addFragmentGraphFromFile(self, fileName):
        return self.addShadeFragmentFromFile(fileName, True)

    def removeFragment(self, fragmentName):
        return self._fragments.pop(str(fragmentName), None) is not None

    def addFragmentPath(self, path):
        self._paths.append(str(path))
        return True

    def addAutomaticShaderStageInput(self, shaderStage, parameterName, semantic, parameterType, isVaryingInput):
        self._automatic[(int(shaderStage), str(parameterName))] = (str(semantic), int(parameterType), bool(isVaryingInput))
        return True

    def removeAutomaticShaderStageInput(self, shaderStage, parameterName):
        return self._automatic.pop((int(shaderStage), str(parameterName)), None) is not None

    def addDomainShaderInputNameMapping(self, realParamName, domainParamName):
        self._mappings[str(realParamName)] = str(domainParamName)
        return True

    def removeDomainShaderInputNameMapping(self, realParamName):
        return self._mappings.pop(str(realParamName), None) is not None

    def findDomainShaderInputName(self, realParamName):
        return _s(self._mappings.get(str(realParamName), ""))

    def setEffectOutputDirectory(self, dir):
        self._effect_dir = _s(dir)
        return None

    def getEffectOutputDirectory(self):
        return self._effect_dir

    def setIntermediateGraphOutputDirectory(self, dir):
        self._intermediate_dir = _s(dir)
        return None

    def getIntermediateGraphOutputDirectory(self):
        return self._intermediate_dir

    @staticmethod
    def theFragmentManager():
        if MFragmentManager._instance is None:
            MFragmentManager._instance = MFragmentManager()
        return MFragmentManager._instance


class MHwTextureManager(_RenderClass):
    """The hardware texture handle registry used by the viewport texture binds."""

    _files = {}
    _next = 1

    @staticmethod
    def glBind(texture, targetType=None, imageType=0):
        _value_out(targetType, 0)
        return None

    @staticmethod
    def registerTextureFile(fileName, hTexture):
        handle = MHwTextureManager._next
        MHwTextureManager._next += 1
        MHwTextureManager._files[handle] = str(fileName)
        _value_out(hTexture, handle)
        return None

    @staticmethod
    def deregisterTextureFile(hTexture):
        return None if MHwTextureManager._files.pop(int(hTexture), None) is None else None

    @staticmethod
    def textureFile(hTexture, fileName):
        _text_out(fileName, MHwTextureManager._files.get(int(hTexture), ""))
        return None


class MHwrCallback(_RenderClass):
    """The device-event callback list a hardware renderer notifies."""

    _callbacks = []

    def __init__(self):
        self._registered = False

    def deviceNew(self):
        return None

    def deviceLost(self):
        return None

    def deviceReset(self):
        return None

    def deviceDeleted(self):
        return None

    @staticmethod
    def addCallback(callback, priority=0):
        MHwrCallback._callbacks.append((int(priority), callback))
        callback._registered = True
        return None

    @staticmethod
    def removeCallback(callback):
        MHwrCallback._callbacks = [entry for entry in MHwrCallback._callbacks if entry[1] is not callback]
        callback._registered = False
        return None


class _DrawProcedureStore:
    def __init__(self):
        self.items = {}


class MHardwareRenderer(_RenderClass):
    """The legacy hardware renderer: draw-procedure lists, swatch buffers and default geometry."""

    kSuccess = 0
    kFailure = 1
    kItemExists = 2
    kItemNotFound = 3
    kLocationNotFound = 4

    kRGBA_Fix8 = 0
    kRGBA_Float16 = 1
    kDepth_Float32 = 2

    kPreRendering = 0
    kPreExposure = 1
    kPostExposure = 2
    kPostRendering = 3

    kDefaultSphere = 0
    kDefaultPlane = 1
    kDefaultCube = 2

    _instance = None

    def __init__(self):
        self._procedures = {}
        self._swatch = (256, 256)
        self._color_fmt = MHardwareRenderer.kRGBA_Fix8
        self._depth_fmt = MHardwareRenderer.kDepth_Float32
        self._exposure = 1
        self._exposures = 1
        self._gl = MGLFunctionTable()
        self._geometry = {}

    def _store(self, backend, location):
        return self._procedures.setdefault((str(backend), int(location)), [])

    def backEndString(self):
        return _s("OpenGL")

    def addDrawProcedure(self, backEndString, drawProcedureptr, location):
        items = self._store(backEndString, location)
        if drawProcedureptr in items:
            return MHardwareRenderer.kItemExists
        items.append(drawProcedureptr)
        return MHardwareRenderer.kSuccess

    def removeDrawProcedure(self, backEndString, drawProcedureptr, location):
        items = self._store(backEndString, location)
        if drawProcedureptr not in items:
            return MHardwareRenderer.kItemNotFound
        items.remove(drawProcedureptr)
        return MHardwareRenderer.kSuccess

    def insertDrawProcedure(self, backEndString, drawProcedurePtr, location, listIndex, moveExistingItem=False):
        items = self._store(backEndString, location)
        if drawProcedurePtr in items:
            if not moveExistingItem:
                return MHardwareRenderer.kItemExists
            items.remove(drawProcedurePtr)
        items.insert(max(0, min(int(listIndex), len(items))), drawProcedurePtr)
        return MHardwareRenderer.kSuccess

    def getDrawProcedureCount(self, backEndString, location, count):
        _value_out(count, len(self._store(backEndString, location)))
        return MHardwareRenderer.kSuccess

    def getDrawProcedureListNames(self, backEndString, location, namesOfProcs):
        _array_out(namesOfProcs, [str(p.name()) for p in self._store(backEndString, location)])
        return MHardwareRenderer.kSuccess

    def findDrawProcedure(self, backEndString, location, procName):
        want = str(procName)
        return next((p for p in self._store(backEndString, location) if str(p.name()) == want), None)

    def makeResourceContextCurrent(self, backEndString):
        return None

    def getBufferSize(self, backEndString, width, height):
        _value_out(width, 256)
        _value_out(height, 256)
        return None

    def getColorBufferPixelFormat(self, backEndString, fmt):
        _value_out(fmt, self._color_fmt)
        return None

    def getDepthBufferPixelFormat(self, backEndString, fmt):
        _value_out(fmt, self._depth_fmt)
        return None

    def getCurrentExposureNumber(self, backEndString, number):
        _value_out(number, self._exposure)
        return None

    def getTotalExposureCount(self, backEndString, number):
        _value_out(number, self._exposures)
        return None

    def restoreCurrent(self, backEndString):
        return None

    def makeSwatchContextCurrent(self, backEndString, width, height):
        _value_out(width, self._swatch[0])
        _value_out(height, self._swatch[1])
        return None

    def readSwatchContextPixels(self, backEndString, image):
        return None

    def referenceDefaultGeometry(self, geomShape, numberOfData, pIndexing, indexLength):
        key = int(geomShape)
        data = self._geometry.setdefault(key, [MGeometryData("default", MGeometryData.kPosition)])
        _value_out(numberOfData, len(data))
        _value_out(pIndexing, None)
        _value_out(indexLength, 0)
        return data[0]

    def dereferenceGeometry(self, pGeomData, numberOfData):
        return None

    def _camera_settings(self, l, r, b, t, n, f):
        for out, value in ((l, -1.0), (r, 1.0), (b, -1.0), (t, 1.0), (n, 0.1), (f, 1000.0)):
            _value_out(out, value)

    def getSwatchOrthoCameraSetting(self, l, r, b, t, n, f):
        return self._camera_settings(l, r, b, t, n, f)

    def getSwatchPerspectiveCameraSetting(self, l, r, b, t, n, f):
        return self._camera_settings(l, r, b, t, n, f)

    def getSwatchPerspectiveCameraTranslation(self, x, y, z, w):
        for out, value in ((x, 0.0), (y, 0.0), (z, 1.0), (w, 1.0)):
            _value_out(out, value)
        return None

    def getSwatchLightDirection(self, x, y, z, w):
        for out, value in ((x, 0.0), (y, 0.0), (z, -1.0), (w, 0.0)):
            _value_out(out, value)
        return None

    def drawSwatchBackGroundQuads(self, quadColor=None, textured=False, numberOfRepeats=8):
        return None

    def glFunctionTable(self):
        return self._gl

    @staticmethod
    def theRenderer():
        if MHardwareRenderer._instance is None:
            MHardwareRenderer._instance = MHardwareRenderer()
        return MHardwareRenderer._instance


class MLightLinks(_RenderClass):
    """The light-link and shadow-link table between objects and lights."""

    def __init__(self):
        self._linked = {}
        self._ignored = {}
        self._shadow_linked = {}
        self._shadow_ignored = {}

    def parseLinks(self, linkNode=None, verbose=False, stream=None, useIgnore=False, componentSupport=True):
        return None

    def _get(self, table, key, out):
        values = table.get(key, [])
        if isinstance(out, list):
            out[:] = list(values)
        return None

    def _key(self, path, component=None):
        try:
            return str(path.fullPathName())
        except Exception:
            return str(path)

    def getLinkedLights(self, path, component, lights):
        _array_out(lights, self._linked.get(self._key(path, component), []))
        return None

    def getLinkedObjects(self, light, objects):
        return None

    def getIgnoredLights(self, path, component, lights):
        _array_out(lights, self._ignored.get(self._key(path, component), []))
        return None

    def getIgnoredObjects(self, light, objects):
        return None

    def getShadowLinkedLights(self, path, component, lights):
        _array_out(lights, self._shadow_linked.get(self._key(path, component), []))
        return None

    def getShadowLinkedObjects(self, light, objects):
        return None

    def getShadowIgnoredLights(self, path, component, lights):
        _array_out(lights, self._shadow_ignored.get(self._key(path, component), []))
        return None

    def getShadowIgnoredObjects(self, light, objects):
        return None


# ---------------------------------------------------------------------------------------------------------------------
# Plug-in override bases


class MPxComponentConverter(_RenderClass):
    """A plug-in's component converter for a render item's selection hits."""

    def __init__(self):
        self._item = None
        self._component = _om.MObject()

    def initialize(self, renderItem):
        self._item = renderItem
        return None

    def addIntersection(self, intersection):
        return None

    def component(self):
        return self._component

    def selectionMask(self):
        try:
            return _om.MSelectionMask()
        except Exception:
            return None


class MPxDrawOverride(_RenderClass):
    """A plug-in draw override: the draw callback and the transform, bounds and selection it supplies."""

    def __init__(self, obj, callback=None, isAlwaysDirty=True):
        self._object = obj
        self._callback = callback
        self._always_dirty = bool(isAlwaysDirty)
        self._geometry = None

    def supportedDrawAPIs(self):
        return 0

    def hasUIDrawables(self):
        return False

    def transform(self, objPath, cameraPath):
        return _om.MMatrix()

    def boundingBox(self, objPath, cameraPath):
        return _om.MBoundingBox()

    def isBounded(self, objPath, cameraPath):
        return False

    def disableInternalBoundingBoxDraw(self):
        return False

    def excludedFromPostEffects(self):
        return False

    def isTransparent(self):
        return False

    def prepareForDraw(self, objPath, cameraPath, frameContext, oldData):
        return oldData

    def addUIDrawables(self, objPath, drawManager, frameContext, data):
        return None

    def refineSelectionPath(self, selectInfo, hitItem, path, geomComponents, objectMask):
        return False

    def updateSelectionGranularity(self, path, selectionContext):
        return None

    def traceCallSequence(self):
        return False

    def handleTraceMessage(self, message):
        return None

    def wantUserSelection(self):
        return False

    def userSelect(self, *args):
        return False

    def setGeometryForRenderItem(self, renderItem, vertexBuffers, indexBuffer, objectBox):
        self._geometry = (vertexBuffers, indexBuffer, objectBox)
        if renderItem is not None:
            renderItem._buffers = getattr(vertexBuffers, "_items", renderItem._buffers)
            renderItem._buffer = indexBuffer
        return None

    def invokeTheCallback(self, drawContext, userData):
        if callable(self._callback):
            self._callback(drawContext, userData)
        return None

    @staticmethod
    def drawRenderItem(context, item):
        return None

    @staticmethod
    def pointSnappingActive():
        return False


class MPxGeometryOverride(_RenderClass):
    """A plug-in geometry override: DG updates, render-item updates and geometry population."""

    def __init__(self, obj):
        self._object = obj
        self._frame_context = None

    def supportedDrawAPIs(self):
        return 0

    def hasUIDrawables(self):
        return False

    def requiresGeometryUpdate(self):
        return False

    def requiresUpdateRenderItems(self, path):
        return False

    def supportsEvaluationManagerParallelUpdate(self):
        return False

    def supportsVP2CustomCaching(self):
        return False

    def configCache(self, evaluationNode, cacheSchema):
        return None

    def updateDG(self):
        return None

    def isIndexingDirty(self, item):
        return False

    def isStreamDirty(self, desc):
        return False

    def updateRenderItems(self, path, list):
        return None

    def addUIDrawables(self, path, drawManager, frameContext):
        return None

    def populateGeometry(self, requirements, renderItems, data):
        return None

    def cleanUp(self):
        return None

    def refineSelectionPath(self, selectInfo, hitItem, multipath, geomComponents, objectMask):
        return False

    def updateSelectionGranularity(self, path, selectionContext):
        return None

    def traceCallSequence(self):
        return False

    def handleTraceMessage(self, message):
        return None

    def getFrameContext(self):
        return self._frame_context

    @staticmethod
    def pointSnappingActive():
        return False


class MPxImagePlaneOverride(_RenderClass):
    """A plug-in image-plane override: its draw API, image file name and texture updates."""

    def __init__(self, obj):
        self._object = obj

    def supportedDrawAPIs(self):
        return 0

    def getFileName(self, useImageSequence):
        try:
            name = _om.MFnDependencyNode(self._object).findPlug("imageName", False).asString()
            return _s(name)
        except Exception:
            return _s("")

    def updateDG(self):
        return None

    def updateColorTexture(self):
        return None


class MPxIndexBufferMutator(_RenderClass):
    """A plug-in index-buffer mutator: turns source indexing into a primitive and an index buffer."""

    def __init__(self):
        pass

    def mutateIndexing(self, sourceIndexBuffers, vertexBuffers, indexBuffer, primitiveStride):
        _value_out(primitiveStride, 0)
        return MGeometry.kInvalidPrimitive


class MPxPrimitiveGenerator(_RenderClass):
    """A plug-in primitive generator: the index count and the indexing it generates."""

    def __init__(self):
        pass

    def computeIndexCount(self, object, component):
        return 0

    def generateIndexing(self, object, component, sourceIndexing, targetIndexing, indexBuffer, primitiveStride):
        _value_out(primitiveStride, 0)
        return MGeometry.kInvalidPrimitive


class MPxRenderer(_RenderClass):
    """A plug-in renderer: the asynchronous job, scene translation and property calls."""

    IBL_ENVIRONMENT = 0
    SWATCH_RENDER_JOB = 0

    def __init__(self):
        self._running = False
        self._resolution = (0, 0)
        self._properties = {}

    def startAsync(self, params):
        self._running = True
        return None

    def stopAsync(self):
        self._running = False
        return None

    def isRunningAsync(self):
        return self._running

    def beginSceneUpdate(self):
        return None

    def translateMesh(self, id, node):
        return None

    def translateLightSource(self, id, node):
        return None

    def translateCamera(self, id, node):
        return None

    def translateEnvironment(self, id, type):
        return None

    def translateTransform(self, id, childId, matrix):
        return None

    def translateShader(self, id, node):
        return None

    def setProperty(self, id, name, value):
        self._properties[(id, str(name))] = value
        return None

    def setShader(self, id, shaderId):
        return None

    def setResolution(self, width, height):
        self._resolution = (int(width), int(height))
        return None

    def endSceneUpdate(self):
        return None

    def destroyScene(self):
        return None

    def isSafeToUnload(self):
        return True

    def refresh(self, params):
        return None

    def progress(self, params):
        return None


class MPxShaderOverride(_RenderClass):
    """A plug-in shader override: initialization, draw and the geometry and signature requirements."""

    def __init__(self, obj):
        self._object = obj
        self._requirements = _VertexBufferDescriptorList()
        self._index_requirements = MIndexBufferDescriptorList()
        self._signature = None

    def initialize(self, *args):
        return _s("")

    def updateDG(self, object=None):
        return None

    def updateDevice(self):
        return None

    def endUpdate(self):
        return None

    def handlesDraw(self, context):
        return False

    def activateKey(self, *args):
        return None

    def draw(self, context, renderItemList):
        return False

    def terminateKey(self, *args):
        return None

    def supportedDrawAPIs(self):
        return 0

    def isTransparent(self):
        return False

    def supportsAdvancedTransparency(self):
        return False

    def overridesDrawState(self):
        return False

    def rebuildAlways(self):
        return False

    def boundingBoxExtraScale(self):
        return 1.0

    def overridesNonMaterialItems(self):
        return False

    def handlesConsolidatedGeometry(self):
        return False

    def requiresUnsharedGeometricStreams(self):
        return False

    def supportsMultiDraw(self):
        return False

    def shaderInstance(self, *args):
        return None

    def nonTexturedShaderInstance(self, monitorNode):
        _value_out(monitorNode, False)
        return None

    def multiDrawNonTexturedShaderInstance(self, monitorNode):
        _value_out(monitorNode, False)
        return None

    def addGeometryRequirement(self, desc):
        self._requirements.append(desc)
        return None

    def addGeometryRequirements(self, list):
        for desc in list:
            self._requirements.append(desc)
        return None

    def setGeometryRequirements(self, shaderInstance):
        return None

    def addShaderSignature(self, signature, signatureSize=None):
        self._signature = signature
        return None

    def addIndexingRequirement(self, desc):
        self._index_requirements.append(desc)
        return None

    def drawGeometry(self, context):
        return None


class MPxShadingNodeOverride(_RenderClass):
    """A plug-in shading-node override: its fragment name, mappings, connections and shader update."""

    def __init__(self, obj):
        self._object = obj

    def supportedDrawAPIs(self):
        return 0

    def allowConnections(self):
        return False

    def fragmentName(self):
        return _s("")

    def getCustomMappings(self, mappings):
        return None

    def outputForConnection(self, sourcePlug, destinationPlug):
        return _s("")

    def valueChangeRequiresFragmentRebuild(self, plug):
        return False

    def updateDG(self):
        return None

    def updateShader(self, shader, mappings):
        return None


class MPxSubSceneOverride(_RenderClass):
    """A plug-in sub-scene override: its render items, instances and per-instance extra data."""

    def __init__(self, obj):
        self._object = obj
        self._instances = {}
        self._extra = {}

    def supportedDrawAPIs(self):
        return 0

    def requiresUpdate(self, container, frameContext):
        return False

    def update(self, container, frameContext):
        return None

    def furtherUpdateRequired(self, frameContext):
        return False

    def areUIDrawablesDirty(self):
        return False

    def hasUIDrawables(self):
        return False

    def addUIDrawables(self, drawManager, frameContext):
        return None

    def enableUpdateForSelection(self):
        return False

    def getSelectionPath(self, renderItem, dagPath):
        return False

    def getInstancedSelectionPath(self, renderItem, intersection, dagPath):
        return False

    def updateSelectionGranularity(self, path, selectionContext):
        return None

    def setGeometryForRenderItem(self, renderItem, vertexBuffers, indexBuffer, objectBox):
        if renderItem is not None:
            renderItem._geometry = vertexBuffers
            renderItem._buffer = indexBuffer
            if objectBox is not None:
                renderItem._bbox = objectBox
        return None

    def addInstanceTransform(self, renderItem, transform):
        key = id(renderItem)
        values = self._instances.setdefault(key, [])
        values.append(_om.MMatrix(transform))
        return len(values) - 1

    def setInstanceTransformArray(self, renderItem, matrixArray):
        self._instances[id(renderItem)] = [_om.MMatrix(m) for m in matrixArray]
        return None

    def updateInstanceTransform(self, renderItem, instanceId, transform):
        values = self._instances.get(id(renderItem), [])
        i = int(instanceId)
        if not 0 <= i < len(values):
            return 1
        values[i] = _om.MMatrix(transform)
        return None

    def removeInstance(self, renderItem, instanceId):
        values = self._instances.get(id(renderItem), [])
        i = int(instanceId)
        if not 0 <= i < len(values):
            return 1
        del values[i]
        return None

    def removeAllInstances(self, renderItem):
        self._instances[id(renderItem)] = []
        return None

    def setExtraInstanceData(self, renderItem, *args):
        if len(args) == 2:
            name, data = args
            self._extra[(id(renderItem), None, str(name))] = list(data)
        else:
            instanceId, name, data = args
            self._extra[(id(renderItem), int(instanceId), str(name))] = list(data)
        return None

    def removeExtraInstanceData(self, renderItem, parameterName):
        self._extra.pop((id(renderItem), None, str(parameterName)), None)
        return None

    def setAllowTransparentInstances(self, renderItem, allow):
        return None

    @staticmethod
    def pointSnappingActive():
        return False


class MPxSurfaceShadingNodeOverride(MPxShadingNodeOverride):
    """A surface shading-node override with its colour, transparency and bump parameter names."""

    def __init__(self, obj):
        MPxShadingNodeOverride.__init__(self, obj)

    def primaryColorParameter(self):
        return _s("")

    def transparencyParameter(self):
        return _s("")

    def bumpAttribute(self):
        return _s("")


class MPxVertexBufferGenerator(_RenderClass):
    """A plug-in vertex-stream generator: the source indexing, streams and the stream it creates."""

    def __init__(self):
        pass

    def getSourceIndexing(self, object, sourceIndexing):
        return False

    def getSourceStreams(self, object, sourceStreams):
        return False

    def createVertexStream(self, object, vertexBuffer, targetIndexing, sharedIndexing, sourceStreams):
        return None


class MPxVertexBufferMutator(_RenderClass):
    """A plug-in vertex-stream mutator: rewrites the stream for the target indexing."""

    def __init__(self):
        pass

    def modifyVertexStream(self, object, vertexBuffer, targetIndexing):
        return None


class MPxViewportComputeItem(_RenderClass):
    """A plug-in viewport compute item: the actions it requires and the item it modifies in execute."""

    kAccessVirtualDevice = 0x1 << 0
    kAccessConsolidation = 0x1 << 1
    kModifyVertexBufferSize = 0x1 << 2
    kModifyMatrix = 0x1 << 3
    kModifyConsolidation = 0x1 << 4
    kModifyBounds = 0x1 << 5
    kAddVertexStream = 0x1 << 6
    kModifyVertexBufferData = 0x1 << 7
    kModifyPrimitive = 0x1 << 8
    kActionFinal = 0x1 << 9

    def __init__(self, hasExternalOwner=False):
        self._external = bool(hasExternalOwner)
        self._actions = 0

    def hasExternalOwner(self):
        return self._external

    def setHasExternalOwner(self, hasExternalOwner):
        self._external = bool(hasExternalOwner)
        return None

    def setRequiredAction(self, action, required):
        if required:
            self._actions |= int(action)
        else:
            self._actions &= ~int(action)
        return None

    def hasRequiredAction(self, action):
        return bool(self._actions & int(action))

    def requiredActions(self):
        return self._actions

    def execute(self, availableActions, renderItem):
        return False
