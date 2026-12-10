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
