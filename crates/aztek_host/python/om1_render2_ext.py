# Phase 3 module: classes are written from scratch here, one complete class at a time.


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


class MSamplerState:
    """A sampler state: the descriptor it was made from and its resource handle.

    The renderer owns the GPU object, so the handle stays null; the descriptor is the complete state the reference
    documents, and the filter and address constants are the values the C++ header assigns."""

    kMinMagMipPoint = 0
    kMinMagPoint_MipLinear = 1
    kMinPoint_MagLinear_MipPoint = 0x4
    kMinPoint_MagMipLinear = 0x5
    kMinLinear_MagMipPoint = 0x10
    kMinLinear_MagPoint_MipLinear = 0x11
    kMinMagLinear_MipPoint = 0x14
    kMinMagMipLinear = 0x15
    kAnisotropic = 0x55

    kTexWrap = 1
    kTexMirror = 2
    kTexClamp = 3
    kTexBorder = 4

    def __init__(self, desc=None):
        self._desc = MSamplerStateDesc(desc) if desc is not None else MSamplerStateDesc()

    @staticmethod
    def className():
        return "MSamplerState"

    def desc(self, status=None):
        return self._desc

    def resourceHandle(self):
        return None


class MSamplerStateDesc:
    """The complete sampler state: filtering, addressing, border and the mip limits."""

    def __init__(self, source=None):
        self.setDefaults()
        if source is not None:
            self._copy(source)

    @staticmethod
    def className():
        return "MSamplerStateDesc"

    def setDefaults(self):
        self.filter = MSamplerState.kMinMagMipPoint
        self.comparisonFn = 8  # MStateManager.kCompareAlways
        self.addressU = MSamplerState.kTexWrap
        self.addressV = MSamplerState.kTexWrap
        self.addressW = MSamplerState.kTexWrap
        self.borderColor = [0.0, 0.0, 0.0, 0.0]
        self.mipLODBias = 0.0
        self.minLOD = 0
        self.maxLOD = 16
        self.maxAnisotropy = 1
        self.coordCount = 2
        self.elementIndex = 0
        return None

    def _copy(self, other):
        self.filter = other.filter
        self.comparisonFn = other.comparisonFn
        self.addressU = other.addressU
        self.addressV = other.addressV
        self.addressW = other.addressW
        self.borderColor = list(other.borderColor)
        self.mipLODBias = other.mipLODBias
        self.minLOD = other.minLOD
        self.maxLOD = other.maxLOD
        self.maxAnisotropy = other.maxAnisotropy
        self.coordCount = other.coordCount
        self.elementIndex = other.elementIndex
        return self


class MStencilOpDesc:
    """One face's stencil operations and comparison function."""

    def __init__(self, source=None):
        self.setDefaults()
        if source is not None:
            self._copy(source)

    @staticmethod
    def className():
        return "MStencilOpDesc"

    def setDefaults(self):
        self.stencilPassOp = 1  # MDepthStencilState.kKeepStencil
        self.stencilFailOp = 1
        self.stencilDepthFailOp = 1
        self.stencilFunc = 8  # MStateManager.kCompareAlways
        return None

    def _copy(self, other):
        self.stencilPassOp = other.stencilPassOp
        self.stencilFailOp = other.stencilFailOp
        self.stencilDepthFailOp = other.stencilDepthFailOp
        self.stencilFunc = other.stencilFunc
        return self


class MTargetBlendDesc:
    """The blend state for a single render target."""

    def __init__(self, source=None):
        self.setDefaults()
        if source is not None:
            self._copy(source)

    @staticmethod
    def className():
        return "MTargetBlendDesc"

    def setDefaults(self):
        self.blendEnable = False
        self.sourceBlend = 2  # MBlendState.kOne
        self.destinationBlend = 1  # MBlendState.kZero
        self.blendOperation = 1  # MBlendState.kAdd
        self.alphaSourceBlend = 2
        self.alphaDestinationBlend = 1
        self.alphaBlendOperation = 1
        self.targetWriteMask = 0xF  # MBlendState.kRGBAChannels
        return None

    def _copy(self, other):
        self.blendEnable = other.blendEnable
        self.sourceBlend = other.sourceBlend
        self.destinationBlend = other.destinationBlend
        self.blendOperation = other.blendOperation
        self.alphaSourceBlend = other.alphaSourceBlend
        self.alphaDestinationBlend = other.alphaDestinationBlend
        self.alphaBlendOperation = other.alphaBlendOperation
        self.targetWriteMask = other.targetWriteMask
        return self


_DATA_TYPE_SIZES = {
    0: 0,   # kInvalidType
    1: 4,   # kFloat
    2: 8,   # kDouble
    3: 1,   # kChar
    4: 1,   # kUnsignedChar
    5: 2,   # kInt16
    6: 2,   # kUnsignedInt16
    7: 4,   # kInt32
    8: 4,   # kUnsignedInt32
}


class MVertexBufferDescriptor:
    """The name, semantic, data type, dimension and offset of one vertex stream."""

    def __init__(self, *args):
        self._name = ""
        self._semantic = 0
        self._semantic_name = ""
        self._data_type = 0
        self._dimension = 0
        self._offset = 0
        if not args:
            return
        if len(args) == 1 and isinstance(args[0], MVertexBufferDescriptor):
            self._copy(args[0])
            return
        if len(args) == 5:
            self._name = str(args[0])
            self._semantic = int(args[1])
            self._semantic_name = str(args[2])
            self._data_type = int(args[3])
            self._dimension = int(args[4])
            return
        if len(args) == 4:
            self._name = str(args[0])
            self._semantic = int(args[1])
            self._data_type = int(args[2])
            self._dimension = int(args[3])
            return
        _fail("(kInvalidParameter): A vertex buffer descriptor needs a name, a semantic, a type and a dimension")

    @staticmethod
    def className():
        return "MVertexBufferDescriptor"

    def _copy(self, other):
        self._name = other._name
        self._semantic = other._semantic
        self._semantic_name = other._semantic_name
        self._data_type = other._data_type
        self._dimension = other._dimension
        self._offset = other._offset
        return self

    def name(self):
        return self._name

    def setName(self, n):
        self._name = str(n)
        return None

    def semantic(self):
        return self._semantic

    def setSemantic(self, s):
        self._semantic = int(s)
        return None

    def semanticName(self):
        return self._semantic_name

    def setSemanticName(self, n):
        self._semantic_name = str(n)
        return None

    def dataType(self):
        return self._data_type

    def setDataType(self, d):
        self._data_type = int(d)
        return None

    def dataTypeSize(self):
        return _DATA_TYPE_SIZES.get(self._data_type, 0)

    def dimension(self):
        return self._dimension

    def setDimension(self, d):
        self._dimension = int(d)
        return None

    def offset(self):
        return self._offset

    def setOffset(self, o):
        self._offset = int(o)
        return None

    def stride(self):
        """The offset, in four-byte words, plus the bytes one element occupies."""
        return self._offset * 4 + self._dimension * self.dataTypeSize()


class MVertexBufferDescriptorList:
    """An ordered list of vertex buffer descriptors."""

    def __init__(self, source=None):
        self._items = []
        if source is not None:
            for value in source:
                self._items.append(MVertexBufferDescriptor(value))

    @staticmethod
    def className():
        return "MVertexBufferDescriptorList"

    def length(self):
        return len(self._items)

    def getDescriptor(self, index, out=None):
        index = int(index)
        if not 0 <= index < len(self._items):
            return False if out is not None else None
        value = self._items[index]
        if out is None:
            return MVertexBufferDescriptor(value)
        out._copy(value)
        return True

    def append(self, desc):
        try:
            self._items.append(MVertexBufferDescriptor(desc))
            return True
        except Exception:
            return False

    def removeAt(self, index):
        index = int(index)
        if not 0 <= index < len(self._items):
            return False
        del self._items[index]
        return True

    def clear(self):
        self._items = []
        return None


class MRenderTargetDescription:
    """The name, size, sample count and format of a hardware render target."""

    def __init__(self, *args):
        self._name = ""
        self._width = 0
        self._height = 0
        self._multi_sample_count = 1
        self._raster_format = 0
        self._array_slice_count = 1
        self._is_cube_map = False
        self._allows_unordered_access = False
        if len(args) == 7:
            self._name = str(args[0])
            self._width = int(args[1])
            self._height = int(args[2])
            self._multi_sample_count = int(args[3])
            self._raster_format = int(args[4])
            self._array_slice_count = int(args[5])
            self._is_cube_map = bool(args[6]) and self._array_slice_count == 6
        elif args:
            _fail("(kInvalidParameter): A render target description takes seven values")

    @staticmethod
    def className():
        return "MRenderTargetDescription"

    def name(self):
        return self._name

    def width(self):
        return self._width

    def height(self):
        return self._height

    def multiSampleCount(self):
        return self._multi_sample_count

    def rasterFormat(self):
        return self._raster_format

    def arraySliceCount(self):
        return self._array_slice_count

    def isCubeMap(self):
        return self._is_cube_map

    def allowsUnorderedAccess(self):
        return self._allows_unordered_access

    def setName(self, name):
        self._name = str(name)
        return None

    def setWidth(self, val):
        self._width = int(val)
        return None

    def setHeight(self, val):
        self._height = int(val)
        return None

    def setMultiSampleCount(self, val):
        self._multi_sample_count = int(val)
        return None

    def setRasterFormat(self, val):
        self._raster_format = int(val)
        return None

    def setArraySliceCount(self, val):
        self._array_slice_count = int(val)
        return None

    def setIsCubeMap(self, val):
        self._is_cube_map = bool(val)
        return None

    def setAllowsUnorderedAccess(self, val):
        self._allows_unordered_access = bool(val)
        return None

    def compatibleWithDescription(self, desc):
        """Targets used together need the same dimensions and multisampling."""
        return (
            self._width == desc.width()
            and self._height == desc.height()
            and self._multi_sample_count == desc.multiSampleCount()
        )


class MSelectionContext:
    """Which kind of component a selection is made against."""

    kNone = 0
    kObject = 1
    kComponent = 2
    kFace = 3
    kEdge = 4
    kVertex = 5

    def __init__(self, level=kNone):
        self._level = int(level)

    @staticmethod
    def className():
        return "MSelectionContext"

    def selectionLevel(self, status=None):
        return self._level

    def setSelectionLevel(self, level):
        self._level = int(level)
        return None


class MUserData:
    """A user data block the caller owns; it says whether the receiver must delete it."""

    def __init__(self, deleteAfterUse=False):
        self._delete = bool(deleteAfterUse)

    @staticmethod
    def className():
        return "MUserData"

    def deleteAfterUse(self):
        return self._delete

    def setDeleteAfterUse(self, shouldDelete):
        self._delete = bool(shouldDelete)
        return None


class MTextureArguments:
    """The arguments a texture is loaded with: its file, mip count, exposure, layer and alpha channel.

    The file path is kept exactly as given, so a Windows drive letter is part of the path and never a path-list
    separator, which is the 1.0 MFileObject rule."""

    def __init__(self, filePath, mipmapLevels=0, useExposureControl=True, layerName="", alphaChannelIdx=-1):
        self._file_path = filePath
        self._mipmap_levels = int(mipmapLevels)
        self._use_exposure_control = bool(useExposureControl)
        self._layer_name = layerName
        self._alpha_channel_idx = int(alphaChannelIdx)
        self._context_node_full_name = ""
        self._file_texture_node = None

    def setContextNodeFullName(self, contextNodeFullName):
        self._context_node_full_name = contextNodeFullName
        return None

    def setFileTextureNode(self, node):
        self._file_texture_node = node
        return None


_swatch_renderers = {}


class MSwatchRenderRegister:
    """The swatch renderers a plug-in adds, by name."""

    @staticmethod
    def registerSwatchRender(swatchGenName, fnPtr):
        name = str(swatchGenName)
        if not callable(fnPtr):
            _fail("(kInvalidParameter): The swatch renderer is not callable")
        _swatch_renderers[name] = fnPtr
        return None

    @staticmethod
    def unregisterSwatchRender(swatchGenName):
        _swatch_renderers.pop(str(swatchGenName), None)
        return None


_VARYING_TYPE_SIZES = {
    -1: 0, 0: 0,
    1: 4,   # kFloat
    2: 8,   # kDouble
    3: 1,   # kChar
    4: 1,   # kUnsignedChar
    5: 2,   # kInt16
    6: 2,   # kUnsignedInt16
    7: 4,   # kInt32
    8: 4,   # kUnsignedInt32
}


class MVaryingParameter:
    """One varying input: its type, semantic, dimension and any child structure elements."""

    kInvalidParameter = -1
    kStructure = 0
    kFloat = 1
    kDouble = 2
    kChar = 3
    kUnsignedChar = 4
    kInt16 = 5
    kUnsignedInt16 = 6
    kInt32 = 7
    kUnsignedInt32 = 8

    kNoSemantic = 0
    kPosition = 1
    kNormal = 2
    kTexCoord = 3
    kColor = 4
    kWeight = 5
    kTangent = 7
    kBinormal = 8

    def __init__(self, *args):
        self._name = ""
        self._type = MVaryingParameter.kFloat
        self._min_dimension = 1
        self._max_dimension = 1
        self._dimension = 1
        self._semantic = MVaryingParameter.kNoSemantic
        self._destination_set = ""
        self._invert_tex_coords = False
        self._semantic_name = ""
        self._source_type = MVaryingParameter.kNoSemantic
        self._source_set = ""
        self._children = []
        self._update_id = 0
        if not args:
            return
        if len(args) == 1 and isinstance(args[0], MVaryingParameter):
            self._copy(args[0])
            return
        if len(args) >= 2:
            self._name = str(args[0])
            self._type = int(args[1])
            if len(args) >= 5:
                self._min_dimension = int(args[2])
                self._max_dimension = int(args[3])
                self._dimension = int(args[4])
            if len(args) >= 6:
                self._semantic = int(args[5])
            if len(args) == 8:
                self._destination_set = str(args[6])
                self._invert_tex_coords = bool(args[7])
            elif len(args) == 9:
                self._destination_set = str(args[6])
                self._invert_tex_coords = bool(args[7])
                self._semantic_name = str(args[8])
            elif len(args) == 7:
                self._invert_tex_coords = bool(args[6])
            return
        _fail("(kInvalidParameter): A varying parameter needs a name and a type")

    @staticmethod
    def className():
        return "MVaryingParameter"

    def _copy(self, other):
        self._name = other._name
        self._type = other._type
        self._min_dimension = other._min_dimension
        self._max_dimension = other._max_dimension
        self._dimension = other._dimension
        self._semantic = other._semantic
        self._destination_set = other._destination_set
        self._invert_tex_coords = other._invert_tex_coords
        self._semantic_name = other._semantic_name
        self._source_type = other._source_type
        self._source_set = other._source_set
        self._children = [MVaryingParameter(c) for c in other._children]
        self._update_id = other._update_id
        return self

    def name(self):
        return self._name

    def type(self):
        return self._type

    def semantic(self):
        return self._semantic

    def semanticName(self):
        return self._semantic_name

    def destinationSet(self):
        return self._destination_set

    def dimension(self):
        return self._dimension

    def getBuffer(self, geometry, data=None, elements=None, count=None):
        """There is no geometry buffer to hand back without a render pass."""
        if elements is not None:
            try:
                elements[0] = 0
            except Exception:
                pass
        if count is not None:
            try:
                count[0] = 0
            except Exception:
                pass
        return None

    def getSourceType(self):
        return self._source_type

    def getSourceSetName(self):
        return self._source_set

    def setSource(self, type, setName):
        self._source_type = int(type)
        self._source_set = str(setName)
        self._update_id += 1
        return None

    def getElementSize(self):
        if self._type == MVaryingParameter.kStructure:
            return sum(child.getElementSize() for child in self._children)
        return _VARYING_TYPE_SIZES.get(self._type, 0)

    def getMaximumStride(self):
        if self._type == MVaryingParameter.kStructure:
            return sum(child.getMaximumStride() for child in self._children)
        return self.getElementSize() * max(1, self._dimension)

    def addElement(self, child):
        if self._type != MVaryingParameter.kStructure:
            _fail("(kInvalidParameter): Only a structure varying parameter has elements")
        self._children.append(MVaryingParameter(child))
        self._update_id += 1
        return None

    def numElements(self):
        return len(self._children)

    def getElement(self, i):
        i = int(i)
        if not 0 <= i < len(self._children):
            _fail("(kInvalidParameter): No such varying parameter element")
        return MVaryingParameter(self._children[i])

    def removeElements(self):
        self._children = []
        self._update_id += 1
        return None

    def getUpdateId(self):
        return self._update_id


class MVaryingParameterList:
    """An ordered list of varying parameters."""

    def __init__(self, source=None):
        self._items = []
        if source is not None:
            for element in source:
                self._items.append(MVaryingParameter(element))

    def _copy(self, other):
        self._items = [MVaryingParameter(p) for p in other._items]
        return self

    def append(self, element):
        self._items.append(MVaryingParameter(element))
        return None

    def length(self):
        return len(self._items)

    def setLength(self, n):
        n = int(n)
        if n < len(self._items):
            del self._items[n:]
        while len(self._items) < n:
            self._items.append(MVaryingParameter())
        return None

    def getElement(self, n):
        n = int(n)
        if not 0 <= n < len(self._items):
            return MVaryingParameter()
        return MVaryingParameter(self._items[n])

    def setElement(self, n, p):
        n = int(n)
        value = MVaryingParameter(p)
        if 0 <= n < len(self._items):
            self._items[n] = value
        else:
            while len(self._items) <= n:
                self._items.append(MVaryingParameter())
            self._items[n] = value
        return None

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return (MVaryingParameter(p) for p in self._items)

    def __getitem__(self, n):
        return self.getElement(n)


class MUniformParameter:
    """A shader uniform: its type and semantic, its value and the UI hints a swatch editor reads."""

    kTypeUnknown = 0
    kTypeBool = 1
    kTypeInt = 2
    kTypeFloat = 3
    kType1DTexture = 4
    kType2DTexture = 5
    kType3DTexture = 6
    kTypeCubeTexture = 7
    kTypeEnvTexture = 8
    kTypeString = 9
    kTypeEnum = 10

    kSemanticUnknown = 0
    kSemanticObjectDir = 1
    kSemanticWorldDir = 2
    kSemanticViewDir = 3
    kSemanticProjectionDir = 4
    kSemanticObjectPos = 5
    kSemanticWorldPos = 6
    kSemanticViewPos = 7
    kSemanticProjectionPos = 8
    kSemanticColor = 9
    kSemanticNormal = 10
    kSemanticBump = 11
    kSemanticEnvironment = 12
    kSemanticWorldMatrix = 13
    kSemanticWorldInverseMatrix = 14
    kSemanticWorldInverseTransposeMatrix = 15
    kSemanticViewMatrix = 16
    kSemanticViewInverseMatrix = 17
    kSemanticViewInverseTransposeMatrix = 18
    kSemanticProjectionMatrix = 19
    kSemanticProjectionInverseMatrix = 20
    kSemanticProjectionInverseTransposeMatrix = 21
    kSemanticWorldViewMatrix = 22
    kSemanticWorldViewInverseMatrix = 23
    kSemanticWorldViewInverseTransposeMatrix = 24
    kSemanticWorldViewProjectionMatrix = 25
    kSemanticWorldViewProjectionInverseMatrix = 26
    kSemanticWorldViewProjectionInverseTransposeMatrix = 27
    kSemanticColorTexture = 28
    kSemanticNormalTexture = 29
    kSemanticBumpTexture = 30
    kSemanticNormalizationTexture = 31
    kSemanticTranspDepthTexture = 32
    kSemanticOpaqueDepthTexture = 33
    kSemanticTime = 34
    kSemanticWorldTransposeMatrix = 35
    kSemanticViewTransposeMatrix = 36
    kSemanticProjectionTransposeMatrix = 37
    kSemanticWorldViewTransposeMatrix = 38
    kSemanticWorldViewProjectionTransposeMatrix = 39
    kSemanticViewProjectionMatrix = 40
    kSemanticViewProjectionInverseMatrix = 41
    kSemanticViewProjectionTransposeMatrix = 42
    kSemanticViewProjectionInverseTransposeMatrix = 43
    kSemanticLocalViewer = 44
    kSemanticViewportPixelSize = 45
    kSemanticBackgroundColor = 46
    kSemanticFrameNumber = 47
    kSemanticNearClipPlane = 48
    kSemanticFarClipPlane = 49
    kSemanticHWSPrimitiveBase = 50
    kSemanticHWSPrimitiveCountPerInstance = 51
    kSemanticHWSObjectLevel = 52
    kSemanticHWSFaceLevel = 53
    kSemanticHWSEdgeLevel = 54
    kSemanticHWSVertexLevel = 55
    kSemanticHWSOccluder = 56
    kSemanticHWSFrontCCW = 57
    kSemanticHWSInstancedDraw = 58
    kSemanticHWSHighlighting = 59

    def __init__(self, *args):
        self._name = ""
        self._type = MUniformParameter.kTypeUnknown
        self._semantic = MUniformParameter.kSemanticUnknown
        self._num_rows = 1
        self._num_columns = 1
        self._user_data = None
        self._range_min = 0.0
        self._range_max = 1.0
        self._soft_range_min = 0.0
        self._soft_range_max = 1.0
        self._ui_hidden = False
        self._enum_field_names = ""
        self._keyable = False
        self._ui_nice_name = ""
        self._float_array = []
        self._string_value = ""
        self._bool_value = False
        self._int_value = 0
        self._dirty = True
        if not args:
            return
        if len(args) == 1 and isinstance(args[0], MUniformParameter):
            self._copy(args[0])
            return
        if len(args) >= 3:
            self._name = str(args[0])
            self._type = int(args[1])
            self._semantic = int(args[2])
            if len(args) >= 4:
                self._num_rows = int(args[3])
            if len(args) >= 5:
                self._num_columns = int(args[4])
            if len(args) >= 6:
                self._user_data = args[5]
            return
        _fail("(kInvalidParameter): A uniform parameter needs a name, a type and a semantic")

    @staticmethod
    def className():
        return "MUniformParameter"

    def _copy(self, other):
        self.__dict__.update(other.__dict__)
        self._float_array = list(other._float_array)
        return self

    def name(self):
        return self._name

    def type(self):
        return self._type

    def semantic(self):
        return self._semantic

    def numRows(self):
        return self._num_rows

    def numColumns(self):
        return self._num_columns

    def numElements(self):
        return self._num_rows * self._num_columns

    def userData(self):
        return self._user_data

    def setRangeMin(self, rangeMin):
        self._range_min = float(rangeMin)
        return None

    def setRangeMax(self, rangeMax):
        self._range_max = float(rangeMax)
        return None

    def setSoftRangeMin(self, softRangeMin):
        self._soft_range_min = float(softRangeMin)
        return None

    def setSoftRangeMax(self, softRangeMax):
        self._soft_range_max = float(softRangeMax)
        return None

    def setUIHidden(self, hiddenState):
        self._ui_hidden = bool(hiddenState)
        return None

    def UIHidden(self):
        return self._ui_hidden

    def setEnumFieldNames(self, fieldNames):
        self._enum_field_names = str(fieldNames)
        return None

    def setKeyable(self, keyable):
        self._keyable = bool(keyable)
        return None

    def keyable(self):
        return self._keyable

    def isATexture(self):
        return MUniformParameter.kType1DTexture <= self._type <= MUniformParameter.kTypeEnvTexture

    def hasChanged(self, iterator):
        changed = self._dirty
        self._dirty = False
        return changed

    def getAsFloatArray(self, iterator):
        if not self._float_array:
            return [0.0] * max(1, self.numElements())
        return list(self._float_array)

    def setAsFloatArray(self, value, maxElements):
        self._float_array = [float(v) for v in list(value)[: int(maxElements)]]
        self._dirty = True
        return None

    def getAsFloat(self, iterator):
        return float(self._float_array[0]) if self._float_array else 0.0

    def setAsFloat(self, value):
        self._float_array = [float(value)]
        self._dirty = True
        return None

    def getAsString(self, iterator):
        return self._string_value

    def setAsString(self, value):
        self._string_value = str(value)
        self._dirty = True
        return None

    def getAsBool(self, iterator):
        return self._bool_value

    def setAsBool(self, value):
        self._bool_value = bool(value)
        self._dirty = True
        return None

    def getAsInt(self, iterator):
        return self._int_value

    def setAsInt(self, value):
        self._int_value = int(value)
        self._dirty = True
        return None

    def setUINiceName(self, name):
        self._ui_nice_name = str(name)
        return None

    def getPlug(self):
        import aztek.OpenAztek as _om1
        return _om1.MPlug()

    def getSource(self):
        import aztek.OpenAztek as _om1
        return _om1.MPlug()

    def setDirty(self):
        self._dirty = True
        return None


class MUniformParameterList:
    """An ordered list of uniform parameters."""

    def __init__(self, source=None):
        self._items = []
        if source is not None:
            for element in source:
                self._items.append(MUniformParameter(element))

    def append(self, element):
        self._items.append(MUniformParameter(element))
        return None

    def length(self):
        return len(self._items)

    def setLength(self, n):
        n = int(n)
        if n < len(self._items):
            del self._items[n:]
        while len(self._items) < n:
            self._items.append(MUniformParameter())
        return None

    def getElement(self, n):
        n = int(n)
        if not 0 <= n < len(self._items):
            return MUniformParameter()
        return MUniformParameter(self._items[n])

    def setElement(self, n, p):
        n = int(n)
        value = MUniformParameter(p)
        if 0 <= n < len(self._items):
            self._items[n] = value
        else:
            while len(self._items) <= n:
                self._items.append(MUniformParameter())
            self._items[n] = value
        return None

    def __len__(self):
        return len(self._items)

    def __iter__(self):
        return (MUniformParameter(p) for p in self._items)

    def __getitem__(self, n):
        return self.getElement(n)


class MVertexBufferArray:
    """Named vertex buffers, as a render item hands them to a draw."""

    def __init__(self):
        self._items = []

    @staticmethod
    def className():
        return "MVertexBufferArray"

    def count(self):
        return len(self._items)

    def getBuffer(self, nameOrIndex):
        if isinstance(nameOrIndex, int):
            return self._items[nameOrIndex][1] if 0 <= nameOrIndex < len(self._items) else None
        for name, buffer in self._items:
            if name == str(nameOrIndex):
                return buffer
        return None

    def getName(self, index):
        index = int(index)
        return self._items[index][0] if 0 <= index < len(self._items) else ""

    def addBuffer(self, name, buffer):
        self._items.append((str(name), buffer))
        return None

    def clear(self):
        self._items = []
        return None


class MRenderView:
    """The render editor's image: its size, region, pixels and current camera.

    Aztek's batch renderer has no interactive editor window, so the calls keep the image state the reference exposes
    and accept the pixels a caller sends; nothing is copied to a screen."""

    _width = 0
    _height = 0
    _region = (0, 0, 0, 0)
    _active = False
    _camera = None
    _updates = 0

    @staticmethod
    def className():
        return "MRenderView"

    @staticmethod
    def doesRenderEditorExist():
        return True

    @staticmethod
    def setCurrentCamera(camera):
        MRenderView._camera = camera
        return None

    @staticmethod
    def getRenderRegion(left=None, right=None, bottom=None, top=None):
        values = MRenderView._region
        outs = (left, right, bottom, top)
        if any(value is not None for value in outs):
            for out, value in zip(outs, values):
                if out is not None:
                    try:
                        out[0] = value
                    except Exception:
                        pass
            return None
        return values

    @staticmethod
    def startRender(width, height, doNotClearBackground=False, immediateFeedback=False):
        MRenderView._width = int(width)
        MRenderView._height = int(height)
        MRenderView._region = (0, int(width), 0, int(height))
        MRenderView._active = True
        MRenderView._updates = 0
        return None

    @staticmethod
    def startRegionRender(imageWidth, imageHeight, regionLeft, regionRight, regionBottom, regionTop, doNotClearBackground=False, immediateFeedback=False):
        MRenderView._width = int(imageWidth)
        MRenderView._height = int(imageHeight)
        MRenderView._region = (int(regionLeft), int(regionRight), int(regionBottom), int(regionTop))
        MRenderView._active = True
        MRenderView._updates = 0
        return None

    @staticmethod
    def updatePixels(left, right, bottom, top, pPixels, isHdr=False, numberOfAOVs=0, pAOVs=None):
        if not MRenderView._active:
            return None
        try:
            len(pPixels)
        except TypeError:
            return None
        MRenderView._updates += 1
        return None

    @staticmethod
    def refresh(left, right, bottom, top):
        return None

    @staticmethod
    def endRender():
        MRenderView._active = False
        return None


def _set_status(status, code=1):
    if status is None:
        return
    try:
        if hasattr(status, "setStatus"):
            status.setStatus(code)
        elif hasattr(status, "statusCode"):
            status._code = code
        elif isinstance(status, list) and status:
            status[0] = code
        elif hasattr(status, "_code"):
            status._code = code
    except Exception:
        pass


def _one_module():
    import aztek.OpenAztek as _om1
    return _om1


class MRenderTargetLegacy:
    """A software stand-in for a render target: its size, and where a caller's image would be written."""

    _current = None

    def __init__(self, width=0, height=0):
        self._width = int(width)
        self._height = int(height)
        self._written = 0

    def width(self):
        return self._width

    def height(self):
        return self._height

    def makeTargetCurrent(self):
        MRenderTargetLegacy._current = self
        return None

    def writeColorBuffer(self, image, x=0, y=0, writeDepth=False):
        if image is None:
            _fail("(kInvalidParameter): An image is needed to write the colour buffer")
        self._written += 1
        return None


class MRenderingInfo:
    """The viewport a renderer draws into: its region, API, camera and matrices."""

    def __init__(self, width=0, height=0):
        self._origin_x = 0
        self._origin_y = 0
        self._width = int(width)
        self._height = int(height)
        self._api = 0
        self._version = 1.0
        self._camera = None
        self._target = None
        self._view = None
        self._projection = None

    def originX(self):
        return self._origin_x

    def originY(self):
        return self._origin_y

    def width(self):
        return self._width

    def height(self):
        return self._height

    def renderingAPI(self):
        return self._api

    def renderingVersion(self):
        return self._version

    def cameraPath(self):
        if self._camera is None:
            self._camera = _one_module().MDagPath()
        return self._camera

    def renderTarget(self):
        if self._target is None:
            self._target = MRenderTargetLegacy(self._width, self._height)
        return self._target

    def viewMatrix(self):
        if self._view is None:
            self._view = _one_module().MMatrix()
        return self._view

    def projectionMatrix(self):
        if self._projection is None:
            self._projection = _one_module().MMatrix()
        return self._projection


class MSelectionInfo:
    """The selection state a viewport reports: whether a click selects one object, the rectangle and the ray."""

    kNone = 0

    def __init__(self):
        self._single = False
        self._closest = False
        self._rect = (0, 0, 0, 0)
        self._cursor = (0, 0)
        self._ray = False
        self._matrix = None
        self._local_point = None
        self._local_vector = None
        self._hilite_only = False
        self._point_snapping = False
        self._snap_active = False

    @staticmethod
    def className():
        return "MSelectionInfo"

    def singleSelection(self, status=None):
        _set_status(status, 0)
        return self._single

    def selectClosest(self, status=None):
        _set_status(status, 0)
        return self._closest

    def selectable(self, mask, status=None):
        _set_status(status, 0)
        try:
            return bool(mask)
        except Exception:
            return True

    def selectableComponent(self, displayed, mask, status=None):
        _set_status(status, 0)
        return bool(displayed)

    def selectRect(self, x=None, y=None, width=None, height=None):
        for out, value in zip((x, y, width, height), self._rect):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def cursorPoint(self, x=None, y=None):
        for out, value in zip((x, y), self._cursor):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def isRay(self, status=None):
        _set_status(status, 0)
        return self._ray

    def getAlignmentMatrix(self, status=None):
        _set_status(status, 0)
        if self._matrix is None:
            self._matrix = _one_module().MMatrix()
        return self._matrix

    def getLocalRay(self, pnt=None, vec=None):
        _om1 = _one_module()
        if pnt is not None and hasattr(pnt, "x"):
            pnt.x, pnt.y, pnt.z, pnt.w = 0.0, 0.0, 0.0, 1.0
        if vec is not None and hasattr(vec, "x"):
            vec.x, vec.y, vec.z = 0.0, 0.0, -1.0
        return None

    def selectForHilite(self, mask, status=None):
        _set_status(status, 0)
        return self._hilite_only

    def selectOnHilitedOnly(self, status=None):
        _set_status(status, 0)
        return self._hilite_only

    def pointSnapping(self, status=None):
        _set_status(status, 0)
        return self._point_snapping

    def snapToActive(self, status=None):
        _set_status(status, 0)
        return self._snap_active


_viewport_renderers = {}


class MViewportRenderer:
    """A viewport renderer a plug-in registers: its name, UI name and drawing override."""

    kOpenGL = 0
    kDirect3D = 1
    kSoftware = 2

    kNoOverride = 0
    kOverrideAllDrawing = 1
    kOverrideThenStandard = 2
    kOverrideThenUI = 3

    def __init__(self, name):
        self._name = str(name)
        self._ui_name = self._name
        self._override = MViewportRenderer.kNoOverride

    def initialize(self):
        raise RuntimeError("(kNotImplemented): The viewport renderer is not initialized")

    def uninitialize(self):
        raise RuntimeError("(kNotImplemented): The viewport renderer is not initialized")

    def render(self, info):
        raise RuntimeError("(kNotImplemented): The viewport renderer does not draw")

    def nativelySupports(self, api, version):
        return False

    def override(self, override):
        return False

    def overrideThenStandardExclusion(self):
        return 0

    def registerRenderer(self):
        _viewport_renderers[self._name] = self
        return None

    def deregisterRenderer(self):
        _viewport_renderers.pop(self._name, None)
        return None

    def name(self):
        return self._name

    def UIname(self):
        return self._ui_name

    def setUIName(self, name):
        self._ui_name = str(name)
        return None

    def renderingOverride(self):
        return self._override

    def setRenderingOverride(self, override):
        self._override = int(override)
        return None


class MUserRenderOperation:
    """A render operation a plug-in adds to an override."""

    def __init__(self, name):
        self._name = str(name)

    def cameraOverride(self):
        return None

    def execute(self, drawContext):
        raise RuntimeError("(kNotImplemented): The user render operation does not draw")

    def hasUIDrawables(self):
        return False

    def addUIDrawables(self, drawManager, frameContext):
        return None

    def requiresLightData(self):
        return False


_swatch_enabled = True
_swatch_cancelled = False


class MSwatchRenderBase:
    """A swatch renderer: the node it renders, its resolution, quality and image."""

    def __init__(self, obj, renderObj, res):
        self._swatch_node = obj
        self._node = renderObj
        self._resolution = int(res)
        self._quality = 0
        self._image = None

    def doIteration(self):
        return False

    def renderParallel(self):
        return False

    def cancelParallelRendering(self):
        global _swatch_cancelled
        _swatch_cancelled = True
        return None

    def swatchNode(self):
        return self._swatch_node

    def node(self):
        return self._node

    def resolution(self):
        return self._resolution

    def image(self):
        if self._image is None:
            self._image = _one_module().MImage()
            self._image.create(self._resolution, self._resolution, 4, 255)
        return self._image

    def setRenderQuality(self, quality):
        self._quality = int(quality)
        return None

    def renderQuality(self):
        return self._quality

    @staticmethod
    def cancelCurrentSwatchRender():
        global _swatch_cancelled
        _swatch_cancelled = True
        return None

    @staticmethod
    def enableSwatchRender(enable):
        global _swatch_enabled
        _swatch_enabled = bool(enable)
        return None

    def finishParallelRender(self):
        return None


_target_manager = {}


class MRenderTargetManager:
    """Acquired render targets, keyed by the description that made them."""

    @staticmethod
    def className():
        return "MRenderTargetManager"

    def acquireRenderTarget(self, targetDescription):
        target = MRenderTargetLegacy(targetDescription.width(), targetDescription.height())
        _target_manager[id(target)] = target
        return target

    def acquireRenderTargetFromScreen(self, targetName):
        target = MRenderTargetLegacy(0, 0)
        _target_manager[id(target)] = target
        return target

    def formatSupportsSRGBWrite(self, format):
        return int(format) != 0

    def releaseRenderTarget(self, target):
        if target is not None:
            _target_manager.pop(id(target), None)
        return None


class MStateManager:
    """The renderer's state cache: sampler states are real; blend, depth and raster states need the GPU objects."""

    kCompareNever = 1
    kCompareLess = 2
    kCompareEqual = 3
    kCompareLessEqual = 4
    kCompareGreater = 5
    kCompareNotEqual = 6
    kCompareGreaterEqual = 7
    kCompareAlways = 8

    kNoShader = 0
    kVertexShader = 1
    kGeometryShader = 2
    kPixelShader = 3
    kHullShader = 4
    kDomainShader = 5

    def __init__(self):
        self._blend = None
        self._rasterizer = None
        self._depth_stencil = None
        self._samplers = {}
        self._clip = None

    @staticmethod
    def className():
        return "MStateManager"

    def setBlendState(self, blendState):
        if blendState is None:
            _set_status(None, 1)
            return None
        self._blend = blendState
        return None

    def getBlendState(self, status=None):
        _set_status(status, 0)
        return self._blend

    def setRasterizerState(self, rasterizerState):
        self._rasterizer = rasterizerState
        return None

    def getRasterizerState(self, status=None):
        _set_status(status, 0)
        return self._rasterizer

    def setDepthStencilState(self, depthStencilState):
        self._depth_stencil = depthStencilState
        return None

    def getDepthStencilState(self, status=None):
        _set_status(status, 0)
        return self._depth_stencil

    def setSamplerState(self, shader, samplerIndex, samplerState):
        self._samplers[(int(shader), int(samplerIndex))] = samplerState
        return None

    def getSamplerState(self, shader, samplerIndex, status=None):
        _set_status(status, 0)
        return self._samplers.get((int(shader), int(samplerIndex)))

    _sampler_states = {}

    @staticmethod
    def acquireBlendState(blendStateDesc, status=None):
        _set_status(status, 1)
        return None

    @staticmethod
    def releaseBlendState(state):
        return None

    @staticmethod
    def acquireRasterizerState(rasterizerStateDesc, status=None):
        _set_status(status, 1)
        return None

    @staticmethod
    def releaseRasterizerState(state):
        return None

    @staticmethod
    def acquireDepthStencilState(desc, status=None):
        _set_status(status, 1)
        return None

    @staticmethod
    def releaseDepthStencilState(state):
        return None

    @staticmethod
    def getMaxSamplerCount():
        return 16

    @staticmethod
    def acquireSamplerState(samplerStateDesc, status=None):
        _set_status(status, 0)
        state = MSamplerState(samplerStateDesc)
        MStateManager._sampler_states[id(state)] = state
        return state

    @staticmethod
    def releaseSamplerState(state):
        if state is not None:
            MStateManager._sampler_states.pop(id(state), None)
        return None


class _ClearOperation:
    """The clear a scene render starts with: the mask, the colours and the depth/stencil values."""

    kClearNone = 0
    kClearColor = 1
    kClearDepth = 2
    kClearStencil = 4
    kClearAll = ~0

    def __init__(self, name="clear"):
        self._name = name
        self._mask = _ClearOperation.kClearColor | _ClearOperation.kClearDepth
        self._color = [0.0, 0.0, 0.0, 1.0]
        self._color2 = [0.0, 0.0, 0.0, 1.0]
        self._gradient = False
        self._depth = 1.0
        self._stencil = 0

    def name(self):
        return self._name

    def mask(self):
        return self._mask

    def clearColor(self):
        return list(self._color)

    def clearColor2(self):
        return list(self._color2)

    def clearGradient(self):
        return self._gradient

    def clearDepth(self):
        return self._depth

    def clearStencil(self):
        return self._stencil

    def setMask(self, mask):
        self._mask = int(mask)
        return None

    def setClearColor(self, value):
        self._color = [float(v) for v in list(value)[:4]]
        return None

    def setClearColor2(self, value):
        self._color2 = [float(v) for v in list(value)[:4]]
        return None

    def setClearGradient(self, value):
        self._gradient = bool(value)
        return None

    def setClearDepth(self, value):
        self._depth = float(value)
        return None

    def setClearStencil(self, value):
        self._stencil = int(value)
        return None


class MSceneRender:
    """A scene draw operation: its filter, display and lighting overrides, and its clear operation."""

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
    kExcludeAll = ~0

    kRenderPreSceneUIItems = 1 << 0
    kRenderOpaqueShadedItems = 1 << 1
    kRenderTransparentShadedItems = 1 << 2
    kRenderShadedItems = (1 << 1) | (1 << 2)
    kRenderPostSceneUIItems = 1 << 3
    kRenderAllItems = ~0

    kNoDisplayModeOverride = 0
    kWireFrame = 1 << 0
    kShaded = 1 << 1
    kFlatShaded = 1 << 2
    kShadeActiveOnly = 1 << 3
    kBoundingBox = 1 << 4
    kDefaultMaterial = 1 << 5
    kTextured = 1 << 6

    kNoLightingModeOverride = 0
    kNoLight = 1
    kAmbientLight = 2
    kLightDefault = 3
    kSelectedLights = 4
    kSceneLights = 5

    kPostEffectDisableNone = 0
    kPostEffectDisableSSAO = 1 << 0
    kPostEffectDisableMotionBlur = 1 << 1
    kPostEffectDisableDOF = 1 << 2
    kPostEffectDisableAll = ~0

    kNoCullingOverride = 0
    kCullNone = 1
    kCullBackFaces = 2
    kCullFrontFaces = 3

    def __init__(self, name, fragmentName=""):
        self._name = str(name)
        self._fragment = str(fragmentName)
        self._clear = _ClearOperation(str(name))
        self.mClearOperation = self._clear

    def preRender(self):
        return None

    def postRender(self):
        return None

    def preSceneRender(self, context):
        return None

    def postSceneRender(self, context):
        return None

    def renderFilterOverride(self):
        return MSceneRender.kRenderAllItems

    def cameraOverride(self):
        return None

    def objectSetOverride(self):
        return None

    def shaderOverride(self):
        return None

    def getObjectTypeExclusions(self):
        return 0

    def displayModeOverride(self):
        return MSceneRender.kNoDisplayModeOverride

    def lightModeOverride(self):
        return MSceneRender.kNoLightingModeOverride

    def shadowEnableOverride(self):
        return None

    def postEffectsOverride(self):
        return MSceneRender.kPostEffectDisableNone

    def cullingOverride(self):
        return MSceneRender.kNoCullingOverride

    def clearOperation(self):
        return self._clear

    def hasUIDrawables(self):
        return False

    def addPreUIDrawables(self, drawManager, frameContext):
        return None

    def addPostUIDrawables(self, drawManager, frameContext):
        return None

    def getParameters(self):
        return None

    def fragmentName(self):
        return self._fragment

    def objectTypeExclusions(self):
        return self.getObjectTypeExclusions()


class _SubSceneIterator:
    def __init__(self, items, const=False):
        self._items = list(items)
        self._at = 0
        self._const = const

    def isDone(self):
        return self._at >= len(self._items)

    def next(self):
        if not self.isDone():
            self._at += 1
        return None

    def reset(self):
        self._at = 0
        return None

    def item(self):
        return None if self.isDone() else self._items[self._at]

    def __iter__(self):
        return iter(self._items)

    def __next__(self):
        if self.isDone():
            raise StopIteration
        value = self._items[self._at]
        self._at += 1
        return value


class MSubSceneContainer:
    """Render items a sub-scene keeps, by name."""

    def __init__(self):
        self._items = []

    @staticmethod
    def className():
        return "MSubSceneContainer"

    @staticmethod
    def _name_of(item):
        name = getattr(item, "name", None)
        if callable(name):
            try:
                return str(name())
            except Exception:
                pass
        return str(getattr(item, "_name", id(item)))

    def add(self, item):
        if item is None:
            return False
        name = MSubSceneContainer._name_of(item)
        self._items = [(n, i) for n, i in self._items if n != name]
        self._items.append((name, item))
        return True

    def remove(self, name):
        name = str(name)
        before = len(self._items)
        self._items = [(n, i) for n, i in self._items if n != name]
        return len(self._items) != before

    def clear(self):
        self._items = []
        return None

    def find(self, name):
        name = str(name)
        for n, item in self._items:
            if n == name:
                return item
        return None

    def count(self):
        return len(self._items)

    def getIterator(self):
        return _SubSceneIterator([item for _n, item in self._items])

    def getConstIterator(self):
        return _SubSceneIterator([item for _n, item in self._items], True)


def _fill_strings(out, values):
    if out is None:
        return
    try:
        if hasattr(out, "clear") and hasattr(out, "append"):
            out.clear()
            for value in values:
                out.append(str(value))
        elif isinstance(out, list):
            out[:] = [str(v) for v in values]
    except Exception:
        pass


class MTexture:
    """A texture the renderer holds: its pixels, size, format and alpha flags."""

    def __init__(self, name="", width=0, height=0, format=0, pixelData=None):
        self._name = str(name)
        self._width = int(width)
        self._height = int(height)
        self._format = int(format)
        self._pixels = None
        self._bytes_per_pixel = 4
        self._has_alpha = False
        self._zero_alpha = False
        self._transparent_alpha = False
        if pixelData is not None:
            self.update(pixelData, False)

    @staticmethod
    def className():
        return "MTexture"

    def resourceHandle(self):
        return None

    def name(self):
        return self._name

    def textureDescription(self, desc):
        for attr, value in (("name", self._name), ("width", self._width), ("height", self._height),
                            ("depth", 1), ("format", self._format), ("mipmaps", 1), ("bytesPerPixel", self._bytes_per_pixel)):
            try:
                setattr(desc, attr, value)
            except Exception:
                pass
        return None

    def hasAlpha(self):
        return self._has_alpha

    def setHasAlpha(self, value):
        self._has_alpha = bool(value)
        return None

    def hasZeroAlpha(self):
        return self._zero_alpha

    def setHasZeroAlpha(self, value):
        self._zero_alpha = bool(value)
        return None

    def hasTransparentAlpha(self):
        return self._transparent_alpha

    def setHasTransparentAlpha(self, value):
        self._transparent_alpha = bool(value)
        return None

    def bytesPerPixel(self):
        return self._bytes_per_pixel

    def rawData(self, rowPitch=None, slicePitch=None):
        if rowPitch is not None:
            try:
                rowPitch[0] = self._width * self._bytes_per_pixel
            except Exception:
                pass
        if slicePitch is not None:
            try:
                slicePitch[0] = self._width * self._height * self._bytes_per_pixel
            except Exception:
                pass
        return self._pixels

    def update(self, pixelData, generateMipMaps=True, rowPitch=0, region=None):
        if hasattr(pixelData, "pixels") and callable(getattr(pixelData, "pixels")):
            size = pixelData.getSize() if hasattr(pixelData, "getSize") else (self._width, self._height)
            self._width, self._height = int(size[0]), int(size[1])
            self._pixels = bytes(pixelData.pixels() or b"")
        elif hasattr(pixelData, "__len__") and not isinstance(pixelData, (str, bytes, bytearray)):
            values = list(pixelData)
            self._pixels = bytes(int(v) & 0xFF for v in values)
        elif isinstance(pixelData, (bytes, bytearray)):
            self._pixels = bytes(pixelData)
        elif getattr(pixelData, "_kind", None) in ("node", "world"):
            try:
                import aztek.OpenAztek as _om1
                plug = _om1.MFnDependencyNode(pixelData).findPlug("fileTextureName", False)
                name = plug.asString()
            except Exception:
                raise RuntimeError("(kNotImplemented): The host cannot read the texture node's image")
            if not name:
                raise RuntimeError("(kFailure): The texture node has no image")
            image = _om1.MImage()
            image.readFromFile(name)
            return self.update(image, generateMipMaps)
        elif pixelData is None:
            self._pixels = None
        else:
            _fail("(kInvalidParameter): The pixel data cannot be read")
        if self._pixels is not None:
            per_row = int(rowPitch) if rowPitch else (self._width * self._bytes_per_pixel)
            if self._height and per_row:
                self._bytes_per_pixel = max(1, per_row // max(1, self._width))
        return None

    @staticmethod
    def freeRawData(data):
        return None


class MTextureManager:
    """The textures a render pass acquires, keyed by name, and the image search paths."""

    def __init__(self):
        self._image_paths = []
        self._textures = {}

    @staticmethod
    def className():
        return "MTextureManager"

    def addImagePath(self, path):
        self._image_paths.append(str(path))
        return None

    def imagePaths(self, paths=None):
        _fill_strings(paths, self._image_paths)
        return None

    def _store(self, texture):
        self._textures[texture.name()] = texture
        return texture

    def acquireTexture(self, *args):
        if not args:
            _fail("(kInvalidParameter): A texture needs a name")
        first = args[0]
        if isinstance(first, MTextureArguments):
            texture = MTexture(first._file_path)
            self._store(texture)
            return texture
        if hasattr(first, "_kind") or hasattr(first, "_id"):
            name = getattr(first, "_id", 0)
            texture = MTexture("textureNode%s" % name)
            self._store(texture)
            return texture
        name = str(first)
        if len(args) >= 5 and isinstance(args[2], int) and isinstance(args[3], int):
            texture = MTexture(str(args[0]), int(args[2]), int(args[3]))
            self._store(texture)
            return texture
        if len(args) >= 3 and hasattr(args[1], "width") and hasattr(args[1], "height"):
            desc = args[1]
            texture = MTexture(str(args[0]), int(desc.width), int(desc.height),
                               int(getattr(desc, "format", 0)))
            if len(args) >= 3 and args[2] is not None:
                texture.update(args[2], False)
            self._store(texture)
            return texture
        texture = MTexture(name)
        self._store(texture)
        return texture

    def acquireTiledTexture(self, textureName, tilePaths, tilePositions, undefinedColor, width, height, failedTilePaths=None, uvScaleOffset=None):
        _fill_strings(failedTilePaths, [])
        if uvScaleOffset is not None:
            try:
                uvScaleOffset[:] = [1.0, 1.0, 0.0, 0.0]
            except Exception:
                pass
        texture = MTexture(str(textureName), int(width), int(height))
        self._store(texture)
        return texture

    def acquireDepthTexture(self, *args):
        if len(args) >= 2 and hasattr(args[1], "getSize"):
            size = args[1].getSize()
            texture = MTexture(str(args[0]), size[0], size[1])
        elif len(args) >= 4:
            texture = MTexture(str(args[0]), int(args[2]), int(args[3]))
            if args[1] is not None:
                texture.update(args[1], False)
        else:
            texture = MTexture(str(args[0]) if args else "")
        self._store(texture)
        return texture

    def releaseTexture(self, texture):
        if texture is not None:
            self._textures.pop(texture.name(), None)
        return None

    def saveTexture(self, texture, filePath):
        if texture is None or texture.rawData() is None:
            _fail("(kFailure): The texture has no pixels to save")
        _om1 = _one_module()
        image = _om1.MImage()
        image.setPixels(texture.rawData(), texture._width, texture._height)
        image.writeToFile(str(filePath), "png")
        return None

    def findTexture(self, textureName):
        return self._textures.get(str(textureName))


class MShaderInstance:
    """A shader's parameter block: values, semantics, fragments and annotations, without a GPU program."""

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

    kPixelShader = 0
    kNormalShader = 1
    kNormalShader2 = 2
    kVertexShader = 3
    kGeometryShader = 4
    kGlossShader = 5
    kGlossShader2 = 6
    kRotationAngleShader = 7
    kRotationAngleShader2 = 8
    kReflectanceShader = 9
    kReflectanceShader2 = 10
    kRoughnessShader = 11
    kRoughnessShader2 = 12
    kAnisotropyShader = 13
    kAnisotropyShader2 = 14
    kDisplacementPosShader = 15

    def __init__(self, name=""):
        self._name = str(name)
        self._params = {}
        self._order = []
        self._fragments = []
        self._annotations = {}
        self._techniques = []
        self._transparent = False
        self._pre = None
        self._post = None

    @staticmethod
    def className():
        return "MShaderInstance"

    def preDrawCallback(self):
        return self._pre

    def postDrawCallback(self):
        return self._post

    def _param(self, name):
        key = str(name)
        if key not in self._params:
            self._params[key] = {"type": MShaderInstance.kInvalid, "value": None, "array": False,
                                 "count": 0, "semantic": "", "varying": False, "default": None,
                                 "resource": "", "widget": "", "ui": ""}
            self._order.append(key)
        return self._params[key]

    def parameterList(self, out=None):
        _fill_strings(out, self._order)
        return None

    def parameterType(self, parameterName):
        return self._params.get(str(parameterName), {}).get("type", MShaderInstance.kInvalid)

    def isArrayParameter(self, parameterName):
        return bool(self._params.get(str(parameterName), {}).get("array", False))

    def getArraySize(self, parameterName):
        return int(self._params.get(str(parameterName), {}).get("count", 0))

    def semantic(self, parameterName):
        return self._params.get(str(parameterName), {}).get("semantic", "")

    def isVaryingParameter(self, parameterName):
        return bool(self._params.get(str(parameterName), {}).get("varying", False))

    def setParameter(self, parameterName, value):
        param = self._param(parameterName)
        if isinstance(value, bool):
            param.update(type=MShaderInstance.kBoolean, value=value)
        elif isinstance(value, int):
            param.update(type=MShaderInstance.kInteger, value=value)
        elif isinstance(value, float):
            param.update(type=MShaderInstance.kFloat, value=value)
        elif hasattr(value, "getElement"):
            param.update(type=MShaderInstance.kFloat4x4Row, value=value)
        elif hasattr(value, "x") and hasattr(value, "y"):
            values = [value.x, value.y, getattr(value, "z", 0.0), getattr(value, "w", 0.0)]
            param.update(type=MShaderInstance.kFloat3, value=values)
        elif isinstance(value, (list, tuple)):
            values = [float(v) for v in value]
            sizes = {2: MShaderInstance.kFloat2, 3: MShaderInstance.kFloat3, 4: MShaderInstance.kFloat4}
            param.update(type=sizes.get(len(values), MShaderInstance.kFloat4), value=values)
        elif hasattr(value, "desc") and not callable(getattr(value, "desc")):
            param.update(type=MShaderInstance.kSampler, value=value)
        elif hasattr(value, "desc") and callable(getattr(value, "desc")):
            param.update(type=MShaderInstance.kSampler, value=value)
        elif hasattr(value, "texture") or type(value).__name__ == "MTextureAssignment":
            param.update(type=MShaderInstance.kTexture2, value=value)
        elif hasattr(value, "renderTarget") or type(value).__name__ == "MRenderTargetAssignment":
            param.update(type=MShaderInstance.kTexture2, value=value)
        else:
            param.update(type=MShaderInstance.kInvalid, value=value)
        param["default"] = param["value"]
        return None

    def setArrayParameter(self, parameterName, values, count):
        param = self._param(parameterName)
        items = list(values)[: int(count)]
        if items and isinstance(items[0], bool):
            kind = MShaderInstance.kBoolean
        elif items and isinstance(items[0], int):
            kind = MShaderInstance.kInteger
        elif items and hasattr(items[0], "getElement"):
            kind = MShaderInstance.kFloat4x4Row
        else:
            kind = MShaderInstance.kFloat
            items = [float(v) for v in items]
        param.update(type=kind, value=items, array=True, count=len(items))
        return None

    def addInputFragment(self, fragmentName, outputName, inputName, promotedInputName=""):
        self._fragments.append(("input", str(fragmentName), str(outputName), str(inputName), str(promotedInputName)))
        return None

    def addInputFragmentForMultiParams(self, fragmentName, uniqueName, outputNames, inputNames, invalidParameterIndices=None, fragmentUsage=0):
        outputs = list(outputNames)
        inputs = list(inputNames)
        for index, (output, input_name) in enumerate(zip(outputs, inputs)):
            self.addInputFragment(fragmentName, output, input_name)
            if invalidParameterIndices is not None and index >= len(outputs):
                try:
                    invalidParameterIndices.append(index)
                except Exception:
                    pass
        return None

    def addOutputFragment(self, fragmentName, inputName):
        self._fragments.append(("output", str(fragmentName), str(inputName)))
        return None

    def renameParameter(self, oldName, newName):
        old, new = str(oldName), str(newName)
        if old in self._params:
            self._params[new] = self._params.pop(old)
            self._order = [new if n == old else n for n in self._order]
        return None

    def setSemantic(self, paramName, semantic):
        self._param(paramName)["semantic"] = str(semantic)
        return None

    def setAsVarying(self, paramName, varying):
        self._param(paramName)["varying"] = bool(varying)
        return None

    def bind(self, context):
        return None

    def getPassCount(self, context, status=None):
        _set_status(status, 0)
        return 1

    def activatePass(self, context, passIndex):
        return None

    def unbind(self, context):
        return None

    def updateParameters(self, context):
        return None

    def isTransparent(self):
        return self._transparent

    def setIsTransparent(self, value):
        self._transparent = bool(value)
        return None

    def clone(self):
        other = MShaderInstance(self._name)
        other._params = {k: dict(v) for k, v in self._params.items()}
        other._order = list(self._order)
        other._fragments = list(self._fragments)
        other._annotations = dict(self._annotations)
        other._techniques = list(self._techniques)
        other._transparent = self._transparent
        other._pre = self._pre
        other._post = self._post
        return other

    def createShaderInstanceWithColorManagementFragment(self, inputColorSpace):
        other = self.clone()
        other.setParameter("inputColorSpace", str(inputColorSpace))
        return other

    def requiredVertexBuffers(self, buffers):
        if buffers is not None:
            try:
                buffers.clear()
            except Exception:
                pass
        return None

    def annotationAsInt(self, parameterName, annotationName, status=None):
        _set_status(status, 1)
        return 0

    def annotationAsFloat(self, parameterName, annotationName, status=None):
        _set_status(status, 1)
        return 0.0

    def annotationAsString(self, parameterName, annotationName, status=None):
        _set_status(status, 1)
        return ""

    def parameterSemantic(self, parameterName, status=None):
        _set_status(status, 0)
        return self.semantic(parameterName)

    def parameterDefaultValue(self, parameterName, status=None):
        _set_status(status, 0)
        return self._params.get(str(parameterName), {}).get("default")

    def resourceName(self, parameterName, status=None):
        _set_status(status, 0)
        return self._params.get(str(parameterName), {}).get("resource", "")

    def uiWidget(self, parameterName, status=None):
        _set_status(status, 0)
        return self._params.get(str(parameterName), {}).get("widget", "")

    def uiName(self, parameterName, status=None):
        _set_status(status, 0)
        return self._params.get(str(parameterName), {}).get("ui", "")

    def techniqueNames(self, out=None):
        _fill_strings(out, self._techniques)
        return None

    def techniqueAnnotationAsInt(self, annotationName, status=None):
        _set_status(status, 1)
        return 0

    def techniqueAnnotationAsFloat(self, annotationName, status=None):
        _set_status(status, 1)
        return 0.0

    def techniqueAnnotationAsString(self, annotationName, status=None):
        _set_status(status, 1)
        return ""

    def passAnnotationAsInt(self, passIndex, annotationName, status=None):
        _set_status(status, 1)
        return 0

    def passAnnotationAsFloat(self, passIndex, annotationName, status=None):
        _set_status(status, 1)
        return 0.0

    def passAnnotationAsString(self, passIndex, annotationName, status=None):
        _set_status(status, 1)
        return ""

    def writeEffectSourceToFile(self, filePath):
        raise RuntimeError("(kNotImplemented): There is no effect source to write")


class MShaderManager:
    """The shader paths and the shader instances a render pass acquires."""

    k3dSolidShader = 0
    k3dBlinnShader = 1
    k3dDefaultMaterialShader = 2
    k3dSolidTextureShader = 3
    k3dCPVFatPointShader = 4
    k3dColorLookupFatPointShader = 5
    k3dOpacityLookupFatPointShader = 6
    k3dColorOpacityLookupFatPointShader = 7
    k3dShadowerShader = 8
    k3dFatPointShader = 9
    k3dThickLineShader = 10
    k3dCPVThickLineShader = 11
    k3dDashLineShader = 12
    k3dCPVDashLineShader = 13
    k3dStippleShader = 14
    k3dThickDashLineShader = 15
    k3dCPVThickDashLineShader = 16
    k3dDepthShader = 17
    k3dCPVSolidShader = 18
    k3dIntegerNumericShader = 19
    k3dFloatNumericShader = 20
    k3dFloat2NumericShader = 21
    k3dFloat3NumericShader = 22
    k3dPointVectorShader = 23
    k3dPointLightShadowerShader = 24
    k3dStandardSurfaceShader = 25

    _last_error = ""

    def __init__(self):
        self._paths = []
        self._include_paths = []
        self._shaders = {}
        self._cache = {}

    @staticmethod
    def className():
        return "MShaderManager"

    def addShaderPath(self, path):
        self._paths.append(str(path))
        return None

    def shaderPaths(self, out=None):
        _fill_strings(out, self._paths)
        return None

    def addShaderIncludePath(self, path):
        self._include_paths.append(str(path))
        return None

    def shaderIncludePaths(self, out=None):
        _fill_strings(out, self._include_paths)
        return None

    def clearEffectCache(self):
        self._cache.clear()
        return None

    def removeEffectFromCache(self, effectsFileName, techniqueName, macros=None, numberOfMacros=0):
        self._cache.pop((str(effectsFileName), str(techniqueName)), None)
        return None

    def getEffectsTechniques(self, effectsFileName, out=None, macros=None, numberOfMacros=0, useEffectCache=True):
        _fill_strings(out, [])
        return None

    def _new(self, name):
        shader = MShaderInstance(name)
        self._shaders[id(shader)] = shader
        return shader

    def getEffectsFileShader(self, effectsFileName, techniqueName, macros=None, numberOfMacros=0, useEffectCache=True, preCb=None, postCb=None):
        shader = self._new("%s:%s" % (effectsFileName, techniqueName))
        shader._techniques = [str(techniqueName)]
        shader._pre, shader._post = preCb, postCb
        return shader

    def getEffectsBufferShader(self, buffer, size, techniqueName, macros=None, numberOfMacros=0, useEffectCache=True, preCb=None, postCb=None):
        shader = self._new(str(techniqueName))
        shader._techniques = [str(techniqueName)]
        shader._pre, shader._post = preCb, postCb
        return shader

    def getFragmentShader(self, fragmentName, structOutputName, decorateFragment=False, preCb=None, postCb=None):
        shader = self._new(str(fragmentName))
        shader._pre, shader._post = preCb, postCb
        return shader

    def getShaderFromNode(self, shaderNode, shapePath=None, linkLostCb=None, linkLostUserData=None, preCb=None, postCb=None, nonTextured=False):
        name = str(getattr(shaderNode, "_id", shaderNode))
        shader = self._new(name)
        shader._pre, shader._post = preCb, postCb
        return shader

    def getStockShader(self, name, preCb=None, postCb=None):
        labels = {value: key for key, value in {
            "k3dSolidShader": 0, "k3dBlinnShader": 1, "k3dStandardSurfaceShader": 25,
        }.items()}
        shader = self._new(labels.get(int(name), "stock%d" % int(name)))
        shader._pre, shader._post = preCb, postCb
        return shader

    def releaseShader(self, shader):
        if shader is not None:
            self._shaders.pop(id(shader), None)
        return None

    @staticmethod
    def isSupportedShaderSemantic(value):
        name = str(value)
        return name.startswith("kSemantic") or name in ("WorldViewProjection", "World", "View", "Projection",
                                                         "WorldInverseTranspose", "Color", "Normal", "Bump",
                                                         "Time", "Position", "TexCoord")

    @staticmethod
    def getLastError():
        return MShaderManager._last_error

    @staticmethod
    def getLastErrorSource(displayLineNumber=False, filterSource=False, numSurroundingLines=2):
        return ""


def _noise_value(index):
    h = (int(index) * 374761393 + 668265263) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / 16777215.0


def _smooth(t):
    return t * t * (3.0 - 2.0 * t)


def _lattice_noise(coords):
    import math as _m
    n = len(coords)
    base = [_m.floor(c) for c in coords]
    talk = [_smooth(c - b) for c, b in zip(coords, base)]
    total = 0.0
    for corner in range(1 << n):
        bits = corner
        index = 0
        weight = 1.0
        for axis in range(n):
            on = (bits >> axis) & 1
            index = (index * 73856093) ^ ((base[axis] + on) * 19349663)
            weight *= talk[axis] if on else (1.0 - talk[axis])
        total += _noise_value(index) * weight
    return total


class MRenderUtil:
    """Render-side helpers: render state, file texture names and the noise table."""

    kNotRendering = 0
    kBatchRender = 1
    kInteractiveRender = 2
    kIprRender = 3
    kHardwareRender = 4

    kAll = 0
    kColorOnly = 1
    kShadowOnly = 2
    kAmbientOnly = 3
    kDiffuseOnly = 4
    kSpecularOnly = 5

    @staticmethod
    def className():
        return "MRenderUtil"

    @staticmethod
    def mayaRenderState():
        return MRenderUtil.kNotRendering

    @staticmethod
    def renderPass():
        return MRenderUtil.kAll

    @staticmethod
    def generatingIprFile():
        return False

    @staticmethod
    def inCurrentRenderLayer(objectPath, status=None):
        _set_status(status, 0)
        return True

    @staticmethod
    def relativeFileName(absFileName, status=None):
        import os as _os
        try:
            # With forward slashes on every system, as the reference gives file names.
            value = _os.path.relpath(str(absFileName)).replace("\\", "/")
            _set_status(status, 0)
            return value
        except Exception:
            _set_status(status, 1)
            return str(absFileName)

    @staticmethod
    def _resolve_texture(baseName, useFrameExt=False, currentFrameExt="", contextNodeFullName=""):
        import glob as _glob
        import os as _os
        name = str(baseName)
        if _os.path.exists(name):
            return name
        if useFrameExt:
            root, ext = _os.path.splitext(name)
            matches = sorted(_glob.glob(root + "*" + ext))
            if matches:
                return matches[0]
            if currentFrameExt:
                candidate = root + "." + str(currentFrameExt) + ext
                if _os.path.exists(candidate):
                    return candidate
        return name

    @staticmethod
    def exactFileTextureName(*args, **kwargs):
        status = kwargs.get("status")
        result = None
        if args and hasattr(args[0], "_kind"):
            node = args[0]
            try:
                import aztek.OpenAztek as _om1
                plug = _om1.MFnDependencyNode(node).findPlug("fileTextureName", False)
                result = MRenderUtil._resolve_texture(plug.asString())
            except Exception:
                result = ""
        elif args:
            base = str(args[0])
            use_frame = bool(args[1]) if len(args) > 1 else False
            frame = str(args[2]) if len(args) > 2 else ""
            context = str(args[3]) if len(args) > 3 else ""
            result = MRenderUtil._resolve_texture(base, use_frame, frame, context)
        _set_status(status, 0 if result else 1)
        for out in args[1:]:
            if isinstance(out, (bool, str, int, float)) or out is None:
                continue
            if hasattr(out, "append"):
                try:
                    out.clear()
                    out.append(result or "")
                    break
                except Exception:
                    try:
                        out[:] = [result or ""]
                        break
                    except Exception:
                        pass
        return result

    @staticmethod
    def exactImagePlaneFileName(*args, **kwargs):
        node = args[0] if args else None
        try:
            import aztek.OpenAztek as _om1
            plug = _om1.MFnDependencyNode(node).findPlug("imageName", False)
            return MRenderUtil._resolve_texture(plug.asString())
        except Exception:
            _set_status(kwargs.get("status"), 1)
            return ""

    @staticmethod
    def exactFileTextureUvTileData(fileNode, tilePaths=None, tilePositions=None, status=None):
        _fill_strings(tilePaths, [])
        if tilePositions is not None:
            try:
                tilePositions.clear()
            except Exception:
                try:
                    del tilePositions[:]
                except Exception:
                    pass
        _set_status(status, 1)
        return False

    @staticmethod
    def convertPsdFile(fileNode, forExport=False, status=None):
        _set_status(status, 1)
        return ""

    @staticmethod
    def raytrace(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no raytracer in the host")

    @staticmethod
    def raytraceFirstGeometryIntersections(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no raytracer in the host")

    @staticmethod
    def sampleShadingNetwork(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no shading network sampler in the host")

    @staticmethod
    def eval2dTexture(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no 2D texture evaluator in the host")

    @staticmethod
    def renderObjectItem(objectId, item):
        return None

    @staticmethod
    def getCommonRenderSettings(rgData):
        return None

    @staticmethod
    def sendRenderProgressInfo(pixFile, percentageDone):
        return None

    @staticmethod
    def mainBeautyPassName():
        return "beauty"

    @staticmethod
    def mainBeautyPassCustomTokenString():
        return "%mainBeautyPass"

    @staticmethod
    def diffuseReflectance(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no light data")

    @staticmethod
    def maximumSpecularReflection(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no light data")

    @staticmethod
    def lightAttenuation(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no light data")

    @staticmethod
    def hemisphereCoverage(*args, **kwargs):
        raise RuntimeError("(kNotImplemented): There is no light data")

    @staticmethod
    def noiseTableSize():
        return 256

    @staticmethod
    def noiseTableCubeSide():
        return 16

    @staticmethod
    def valueInNoiseTable(index):
        return _noise_value(int(index) % 256)

    @staticmethod
    def noise1(x):
        return _lattice_noise([float(x)])

    @staticmethod
    def noise2(x, y):
        return _lattice_noise([float(x), float(y)])

    @staticmethod
    def noise3(x, y, z):
        return _lattice_noise([float(x), float(y), float(z)])

    @staticmethod
    def noise4(x, y, z, t, numTimeSteps=1):
        steps = max(1, int(numTimeSteps))
        return _lattice_noise([float(x), float(y), float(z), float(t) * steps])


class MRenderUtilities:
    """Rendering conveniences a swatch or material viewer uses; the draw calls need the GPU."""

    kPerspectiveCamera = 0
    kOrthogonalCameraWithMargin = 1
    kOrthogonalCameraCloseUp = 2

    kDefaultLights = 0
    kSwatchLight = 1
    kAmbientLight = 2

    @staticmethod
    def className():
        return "MRenderUtilities"

    @staticmethod
    def acquireSwatchDrawContext(colorTarget=None, depthTarget=None):
        return None

    @staticmethod
    def acquireUVTextureDrawContext(colorTarget=None, depthTarget=None):
        return None

    @staticmethod
    def releaseDrawContext(context, releaseTargets=True):
        return None

    @staticmethod
    def swatchBackgroundColor(r=None, g=None, b=None, a=None):
        for out, value in zip((r, g, b, a), (0.2, 0.2, 0.2, 1.0)):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    @staticmethod
    def blitTargetToImage(target, image):
        raise RuntimeError("(kNotImplemented): There is no GPU target to blit")

    @staticmethod
    def blitTargetToGL(target, region, unfiltered):
        raise RuntimeError("(kNotImplemented): There is no GPU target to blit")

    @staticmethod
    def drawSimpleMesh(context, vertexBuffer, indexBuffer, primitiveType, start, count):
        raise RuntimeError("(kNotImplemented): There is no GPU draw context")

    @staticmethod
    def renderMaterialViewerGeometry(shape, shaderNode, image, cameraMode=0, lightRig=0):
        raise RuntimeError("(kNotImplemented): There is no material viewer renderer")


class MRenderer:
    """The viewport renderer: its managers, override names, output size, notifications and GPU limits."""

    kMemTexture = 0
    kMemAll = 1

    _instance = None

    def __init__(self):
        self._shader_manager = MShaderManager()
        self._texture_manager = MTextureManager()
        self._target_manager = MRenderTargetManager()
        self._overrides = {}
        self._active_override = ""
        self._script_callbacks = []
        self._override_size = None
        self._present = True
        self._gradient = False
        self._shadows = {}
        self._notifications = []
        self._held = 0

    @staticmethod
    def theRenderer(initializeRenderer=True):
        if MRenderer._instance is None:
            MRenderer._instance = MRenderer()
        return MRenderer._instance

    def drawAPI(self):
        return 0

    def drawAPIIsOpenGL(self):
        return False

    def drawAPIVersion(self):
        return 1

    def GPUDeviceHandle(self):
        return None

    def GPUmaximumVertexBufferSize(self):
        return 1 << 20

    def GPUmaximumPrimitiveCount(self):
        return 1 << 20

    def GPUmaximumOutputTargetSize(self, w=None, h=None):
        for out, value in ((w, 16384), (h, 16384)):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def GPUtotalMemorySize(self):
        return 0

    def GPUUsedMemorySize(self, type):
        return 0

    def getFragmentManager(self):
        return None

    def getShaderManager(self):
        return self._shader_manager

    def getRenderTargetManager(self):
        return self._target_manager

    def getTextureManager(self):
        return self._texture_manager

    def copyTargetToScreen(self, renderTarget):
        return False

    def render(self, sourceName, targets, count):
        return False

    def registerOverride(self, roverride):
        name = str(getattr(roverride, "name", lambda: id(roverride))())
        self._overrides[name] = roverride
        return None

    def deregisterOverride(self, roverride):
        name = str(getattr(roverride, "name", lambda: id(roverride))())
        self._overrides.pop(name, None)
        if self._active_override == name:
            self._active_override = ""
        return None

    def findRenderOverride(self, name):
        return self._overrides.get(str(name))

    def activeRenderOverride(self):
        return self._active_override

    def renderOverrideCount(self):
        return len(self._overrides)

    def setRenderOverrideName(self, name):
        self._active_override = str(name)
        return None

    def renderOverrideName(self, status=None):
        _set_status(status, 0)
        return self._active_override

    def registerScriptCallback(self, callback):
        self._script_callbacks.append(callback)
        return None

    def deregisterScriptCallback(self, callback):
        try:
            self._script_callbacks.remove(callback)
        except Exception:
            pass
        return None

    def holdGPUMemory(self, sizeInBytes, evictedGPUMemSize=None):
        self._held += int(sizeInBytes)
        if evictedGPUMemSize is not None:
            try:
                evictedGPUMemSize[0] = 0
            except Exception:
                pass
        return None

    def releaseGPUMemory(self, sizeInBytes):
        self._held = max(0, self._held - int(sizeInBytes))
        return None

    def getStandardViewportOperations(self, operations):
        if operations is not None:
            try:
                operations.clear()
            except Exception:
                pass
        return None

    def setOutputTargetOverrideSize(self, w, h):
        self._override_size = (int(w), int(h))
        return None

    def getOutputTargetOverrideSize(self, w=None, h=None):
        values = self._override_size if self._override_size else (0, 0)
        for out, value in zip((w, h), values):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def unsetOutputTargetOverrideSize(self):
        self._override_size = None
        return None

    def outputTargetSize(self, w=None, h=None):
        values = self._override_size if self._override_size else (0, 0)
        for out, value in zip((w, h), values):
            if out is not None:
                try:
                    out[0] = value
                except Exception:
                    pass
        return None

    def setLightRequiresShadows(self, obj, flag):
        key = getattr(obj, "_id", id(obj))
        self._shadows[key] = bool(flag)
        return True

    def addNotification(self, notification, name, semanticLocation, clientData):
        self._notifications.append((str(name), str(semanticLocation), notification, clientData))
        return None

    def removeNotification(self, name, semanticLocation):
        name, location = str(name), str(semanticLocation)
        self._notifications = [n for n in self._notifications if not (n[0] == name and n[1] == location)]
        return None

    def notificationCount(self, semanticLocation):
        location = str(semanticLocation)
        return sum(1 for n in self._notifications if n[1] == location)

    def presentOnScreen(self):
        return self._present

    def setPresentOnScreen(self, val):
        self._present = bool(val)
        return None

    def useGradient(self):
        return self._gradient

    def clearColor(self):
        return _one_module().MColor(0.0, 0.0, 0.0, 1.0)

    def clearColor2(self):
        return _one_module().MColor(0.0, 0.0, 0.0, 1.0)

    @staticmethod
    def disableChangeManagementUntilNextRefresh():
        return None

    @staticmethod
    def setGeometryDrawDirty(obj, topologyChanged=True):
        return None

    @staticmethod
    def needEvaluateAllLights():
        return None

    @staticmethod
    def setLightsAndShadowsDirty():
        return None


class MUIDrawManager:
    """A UI draw list: the calls a viewport override makes, recorded in order."""

    kDefaultFontSize = 12
    kSmallFontSize = 9

    kLeft = 0
    kCenter = 1
    kRight = 2

    kInclineNormal = 0
    kInclineItalic = 1
    kInclineOblique = 2

    kWeightLight = 25
    kWeightNormal = 50
    kWeightDemiBold = 63
    kWeightBold = 75
    kWeightBlack = 87

    kStretchUltraCondensed = 50
    kStretchExtraCondensed = 62
    kStretchCondensed = 75
    kStretchSemiCondensed = 87
    kStretchUnstretched = 100
    kStretchSemiExpanded = 112
    kStretchExpanded = 125
    kStretchExtraExpanded = 150
    kStretchUltraExpanded = 200

    kLineNone = 0
    kLineOverline = 1
    kLineUnderline = 2
    kLineStrikeoutLine = 3

    kSolid = 0
    kShortDotted = 1
    kShortDashed = 2
    kDashed = 3
    kDotted = 4

    kFlat = 0
    kStippled = 1
    kShaded = 2

    kPoints = 0
    kLines = 1
    kLineStrip = 2
    kClosedLine = 3
    kTriangles = 4
    kTriStrip = 5

    kNonSelectable = 0
    kSelectable = 1
    kAutomatic = 2

    def __init__(self):
        self._calls = []
        self._color = None
        self._color_index = None
        self._point_size = 1.0
        self._line_width = 1.0
        self._line_style = (MUIDrawManager.kSolid, None)
        self._paint_style = MUIDrawManager.kFlat
        self._depth_priority = 0
        self._xray = 0
        self._drawable = None
        self._font = {"incline": 0, "weight": 50, "stretch": 100, "line": 0, "size": 12, "name": "sans"}
        self._texture = None
        self._texture_sampler = None
        self._texture_mask = None

    def _record(self, kind, *args):
        self._calls.append((kind,) + args)
        return None

    def beginDrawable(self, selectability=2, selectionName=0):
        self._drawable = (int(selectability), int(selectionName))
        return None

    def endDrawable(self):
        self._drawable = None
        return None

    def beginDrawInXray(self):
        self._xray += 1
        return None

    def endDrawInXray(self):
        self._xray = max(0, self._xray - 1)
        return None

    def setColor(self, color):
        self._color = color
        return None

    def setColorIndex(self, index):
        self._color_index = int(index)
        return None

    def setPointSize(self, value):
        self._point_size = float(value)
        return None

    def setLineWidth(self, value):
        self._line_width = float(value)
        return None

    def setLineStyle(self, style, pattern=None):
        if pattern is None:
            self._line_style = (int(style), None)
        else:
            self._line_style = (int(style), int(pattern))
        return None

    def setPaintStyle(self, style):
        self._paint_style = int(style)
        return None

    def depthPriority(self):
        return self._depth_priority

    def setDepthPriority(self, priority):
        self._depth_priority = int(priority)
        return None

    def line(self, startPoint, endPoint):
        return self._record("line", startPoint, endPoint, False)

    def line2d(self, startPoint, endPoint):
        return self._record("line", startPoint, endPoint, True)

    def lineList(self, points, draw2D):
        self._record("lineList", len(points), bool(draw2D))
        return None

    def lineStrip(self, points, draw2D):
        self._record("lineStrip", len(points), bool(draw2D))
        return None

    def point(self, point):
        return self._record("point", point, False)

    def point2d(self, point):
        return self._record("point", point, True)

    def points(self, points, draw2D):
        self._record("points", len(points), bool(draw2D))
        return None

    def rect(self, center, up, normal, scaleX, scaleY, filled=False):
        return self._record("rect", center, up, normal, float(scaleX), float(scaleY), bool(filled))

    def rect2d(self, center, up, scaleX, scaleY, filled=False):
        return self._record("rect2d", center, up, float(scaleX), float(scaleY), bool(filled))

    def sphere(self, center, radius, *args):
        if len(args) >= 3:
            return self._record("sphere", center, float(radius), int(args[0]), int(args[1]), bool(args[2]))
        filled = bool(args[0]) if args else False
        return self._record("sphere", center, float(radius), 20, 20, filled)

    def circle(self, center, normal, radius, *args):
        if len(args) >= 2:
            return self._record("circle", center, normal, float(radius), int(args[0]), bool(args[1]))
        filled = bool(args[0]) if args else False
        return self._record("circle", center, normal, float(radius), 20, filled)

    def circle2d(self, center, radius, *args):
        if len(args) >= 2:
            return self._record("circle2d", center, float(radius), int(args[0]), bool(args[1]))
        filled = bool(args[0]) if args else False
        return self._record("circle2d", center, float(radius), 20, filled)

    def arc(self, center, start, end, normal, radius, *args):
        if len(args) >= 2:
            return self._record("arc", center, start, end, normal, float(radius), int(args[0]), bool(args[1]))
        filled = bool(args[0]) if args else False
        return self._record("arc", center, start, end, normal, float(radius), 12, filled)

    def arc2d(self, center, start, end, radius, *args):
        if len(args) >= 2:
            return self._record("arc2d", center, start, end, float(radius), int(args[0]), bool(args[1]))
        filled = bool(args[0]) if args else False
        return self._record("arc2d", center, start, end, float(radius), 12, filled)

    def mesh(self, mode, position, normal=None, color=None, index=None, texcoord=None):
        return self._record("mesh", int(mode), len(position), normal is not None, color is not None,
                            len(index) if index is not None else 0, texcoord is not None)

    def mesh2d(self, mode, position, color=None, index=None, texcoord=None):
        return self._record("mesh2d", int(mode), len(position), color is not None,
                            len(index) if index is not None else 0, texcoord is not None)

    def cone(self, base, direction, radius, height, *args):
        if len(args) >= 2:
            return self._record("cone", base, direction, float(radius), float(height), int(args[0]), bool(args[1]))
        filled = bool(args[0]) if args else False
        return self._record("cone", base, direction, float(radius), float(height), 20, filled)

    def cylinder(self, center, up, radius, height, subdivisionsAxis, filled=False):
        return self._record("cylinder", center, up, float(radius), float(height), int(subdivisionsAxis), bool(filled))

    def capsule(self, center, up, radius, height, subdivisionsAxis, subdivisionsHeight, filled=False):
        return self._record("capsule", center, up, float(radius), float(height), int(subdivisionsAxis), int(subdivisionsHeight), bool(filled))

    def box(self, center, up, right, scaleX=1.0, scaleY=1.0, scaleZ=1.0, filled=False):
        return self._record("box", center, up, right, float(scaleX), float(scaleY), float(scaleZ), bool(filled))

    def setFontIncline(self, fontIncline):
        self._font["incline"] = int(fontIncline)
        return None

    def setFontWeight(self, fontWeight):
        self._font["weight"] = int(fontWeight)
        return None

    def setFontStretch(self, fontStretch):
        self._font["stretch"] = int(fontStretch)
        return None

    def setFontLine(self, fontLine):
        self._font["line"] = int(fontLine)
        return None

    def setFontSize(self, fontSize):
        self._font["size"] = int(fontSize)
        return None

    def setFontName(self, faceName):
        self._font["name"] = str(faceName)
        return None

    def text(self, position, text, alignment=0, backgroundSize=None, backgroundColor=None, dynamic=False):
        return self._record("text", position, str(text), int(alignment), backgroundSize is not None,
                            backgroundColor is not None, bool(dynamic), False)

    def text2d(self, position, text, alignment=0, backgroundSize=None, backgroundColor=None, dynamic=False):
        return self._record("text", position, str(text), int(alignment), backgroundSize is not None,
                            backgroundColor is not None, bool(dynamic), True)

    def setTexture(self, texture):
        self._texture = texture
        return None

    def setTextureSampler(self, filter, address):
        self._texture_sampler = (int(filter), int(address))
        return None

    def setTextureMask(self, mask):
        self._texture_mask = int(mask)
        return None

    def icon(self, position, iconName, scale):
        return self._record("icon", position, str(iconName), float(scale))

    @staticmethod
    def getFontList(out=None, usingOGSPainter=True):
        _fill_strings(out, [])
        return 0

    @staticmethod
    def getIconNames(out=None, usingOGSPainter=True):
        _fill_strings(out, [])
        return 0


class MVertexBuffer:
    """A vertex buffer's descriptor and its CPU-side bytes."""

    def __init__(self, descriptor, softwareStaged=True):
        if isinstance(descriptor, MVertexBuffer):
            self._descriptor = MVertexBufferDescriptor(descriptor._descriptor)
            self._buffer = bytes(descriptor._buffer) if descriptor._buffer is not None else None
            self._custom = descriptor._custom
            self._custom_size = descriptor._custom_size
            return
        self._descriptor = MVertexBufferDescriptor(descriptor)
        self._buffer = None
        self._custom = None
        self._custom_size = 0
        self._staged = bool(softwareStaged)
        self._locked = 0

    @staticmethod
    def className():
        return "MVertexBuffer"

    def descriptor(self):
        return self._descriptor

    def resourceHandle(self, handle=None, size=None):
        if handle is None:
            return self._custom
        self._custom = handle
        self._custom_size = int(size or 0)
        return None

    def hasCustomResourceHandle(self):
        return self._custom is not None

    def lockResourceHandle(self):
        self._locked += 1
        return None

    def unlockResourceHandle(self):
        self._locked = max(0, self._locked - 1)
        return None

    def acquire(self, size, writeOnly=False):
        self._buffer = bytearray(int(size))
        return self._buffer

    def commit(self, buffer):
        if buffer is not None:
            self._buffer = bytes(buffer)
        return None

    def map(self):
        return self._buffer

    def unmap(self):
        return None

    def _stride(self):
        return max(1, self._descriptor.stride())

    def update(self, buffer, destOffset, numVerts, truncateIfSmaller):
        offset = int(destOffset) * self._stride()
        data = bytes(buffer)
        current = bytearray(self._buffer or b"")
        if truncateIfSmaller:
            current = current[:offset]
        if len(current) < offset:
            current.extend(b"\0" * (offset - len(current)))
        current[offset:offset + len(data)] = data
        self._buffer = bytes(current)
        return None

    def unload(self):
        self._buffer = None
        return None

    def vertexCount(self):
        return len(self._buffer) // self._stride() if self._buffer else 0

    def getVertexBuffer(self):
        return self._buffer
