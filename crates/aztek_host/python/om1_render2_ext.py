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
