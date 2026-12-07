// Aztek plug-in kit: attributes, data, commands and their arguments, data blocks, nodes, deformers, MFnPlugin.
#ifndef AZTEK_KIT_PLUGIN_H
#define AZTEK_KIT_PLUGIN_H

#include "scene.h"
#include "external_content.h"
#include <iosfwd>

namespace az {
struct BlockImpl;
struct NodeClass;
struct CommandClass;
}

class MDataBlock;
class MArrayDataHandle;
class MPxData;
class MItGeometry;
class MPxCacheConfigRuleFilter;
class MEvaluationNode;
class MNodeCacheDisablingInfo;
class MNodeCacheSetupInfo;
class MCacheSchema;

typedef MPxCacheConfigRuleFilter* (*MCreateCacheConfigRuleFilterFunction)(const MString& param);

// ---------------------------------------------------------------------------------------------------------------------
// Data

class MFnData : public MFnBase {
public:
    enum Type {
        kInvalid,
        kNumeric,
        kPlugin,
        kPluginGeometry,
        kString,
        kMatrix,
        kStringArray,
        kDoubleArray,
        kFloatArray,
        kIntArray,
        kPointArray,
        kVectorArray,
        kMatrixArray,
        kComponentList,
        kMesh,
        kLattice,
        kNurbsCurve,
        kNurbsSurface,
        kSphere,
        kDynArrayAttrs,
        kDynSweptGeometry,
        kSubdSurface,
        kNObject,
        kNId,
        kAny,
        kFalloffFunction,
        kLast
    };
    MFnData();
    MFnData(MObject& object, MStatus* ReturnStatus = 0);
    MFnData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnData();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnData"; }
};

class MFnNumericData : public MFnData {
public:
    enum Type {
        kInvalid,
        kBoolean,
        kByte,
        kChar,
        kShort,
        k2Short,
        k3Short,
        kLong,
        kInt = kLong,
        k2Long,
        k2Int = k2Long,
        k3Long,
        k3Int = k3Long,
        kInt64,
        kFloat,
        k2Float,
        k3Float,
        kDouble,
        k2Double,
        k3Double,
        k4Double,
        kAddr,
        kLast
    };
    MFnNumericData();
    MFnNumericData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(Type t, MStatus* status = 0);
    Type numericType(MStatus* status = 0);
    MStatus getData(int& a, int& b);
    MStatus getData(int& a, int& b, int& c);
    MStatus getData(float& a, float& b);
    MStatus getData(float& a, float& b, float& c);
    MStatus getData(double& a, double& b);
    MStatus getData(double& a, double& b, double& c);
    MStatus getData(double& a, double& b, double& c, double& d);
    MStatus setData(int a, int b);
    MStatus setData(int a, int b, int c);
    MStatus setData(float a, float b);
    MStatus setData(float a, float b, float c);
    MStatus setData(double a, double b);
    MStatus setData(double a, double b, double c);
    MStatus setData(double a, double b, double c, double d);
    // The named forms the reference's API also has.
    MStatus getData2Short(short& a, short& b);
    MStatus getData2Int(int& a, int& b);
    MStatus getData2Float(float& a, float& b);
    MStatus getData2Double(double& a, double& b);
    MStatus getData3Short(short& a, short& b, short& c);
    MStatus getData3Int(int& a, int& b, int& c);
    MStatus getData3Float(float& a, float& b, float& c);
    MStatus getData3Double(double& a, double& b, double& c);
    MStatus getData4Double(double& a, double& b, double& c, double& d);
    MStatus setData2Short(short a, short b);
    MStatus setData2Int(int a, int b);
    MStatus setData2Float(float a, float b);
    MStatus setData2Double(double a, double b);
    MStatus setData3Short(short a, short b, short c);
    MStatus setData3Int(int a, int b, int c);
    MStatus setData3Float(float a, float b, float c);
    MStatus setData3Double(double a, double b, double c);
    MStatus setData4Double(double a, double b, double c, double d);
};

class MFnMatrixData : public MFnData {
public:
    MFnMatrixData();
    MFnMatrixData(const MObject& o, MStatus* status = 0);
    virtual ~MFnMatrixData();
    virtual MFn::Type type() const;
    MObject create(const MMatrix& m, MStatus* status = 0);
    MObject create(const MTransformationMatrix& m, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    const MMatrix& matrix(MStatus* status = 0) const;
    MStatus set(const MMatrix& m);
    MStatus set(const MTransformationMatrix& m);
    bool isTransformation(MStatus* status = 0) const;
    MTransformationMatrix transformation(MStatus* status = 0) const;
    static const char* className() { return "MFnMatrixData"; }

private:
    mutable MMatrix cache_;
};

class MFnStringData : public MFnData {
public:
    MFnStringData();
    MFnStringData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& s, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MString string(MStatus* status = 0) const;
    MStatus set(const MString& s);
};

// Array data: what a typed attribute of kDoubleArray, kIntArray and the like holds.
class MFnDoubleArrayData : public MFnData {
public:
    MFnDoubleArrayData();
    MFnDoubleArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnDoubleArrayData();
    virtual MFn::Type type() const;
    MObject create(const MDoubleArray& values, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MDoubleArray array(MStatus* status = 0);
    unsigned int length(MStatus* status = 0) const;
    double operator[](unsigned int i) const;
    double& operator[](unsigned int i);
    MStatus set(double element, unsigned int index);
    MStatus set(const MDoubleArray& values);
    MStatus copyTo(MDoubleArray& out) const;
    static const char* className() { return "MFnDoubleArrayData"; }

private:
    mutable double proxy_;
};

class MFnFloatArrayData : public MFnData {
public:
    MFnFloatArrayData();
    MFnFloatArrayData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MFloatArray& values, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MFloatArray array(MStatus* status = 0);
    unsigned int length(MStatus* status = 0) const;
    float operator[](unsigned int i) const;
    float& operator[](unsigned int i);
    MStatus set(const MFloatArray& values);
    MStatus set(float element, unsigned int index);
    MStatus copyTo(MFloatArray& out) const;
    static const char* className();

private:
    float azValue_ = 0;
};

class MFnIntArrayData : public MFnData {
public:
    MFnIntArrayData();
    MFnIntArrayData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MIntArray& values, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MIntArray array(MStatus* status = 0);
    unsigned int length(MStatus* status = 0) const;
    int operator[](unsigned int i) const;
    int& operator[](unsigned int i);
    MStatus set(const MIntArray& values);
    MStatus copyTo(MIntArray& out) const;
    static const char* className();

private:
    int azValue_ = 0;
};

class MFnStringArrayData : public MFnData {
public:
    MFnStringArrayData();
    MFnStringArrayData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MStringArray& values, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MStringArray array(MStatus* status = 0);
    unsigned int length(MStatus* status = 0) const;
    MStatus set(const MStringArray& values);
    MStatus set(const MString& element, unsigned int index);
    MStatus copyTo(MStringArray& out) const;
    MString& operator[](unsigned int index);
    const MString& operator[](unsigned int index) const;
private:
    mutable MString azCache_;
};

class MFnPointArrayData : public MFnData {
public:
    MFnPointArrayData();
    MFnPointArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnPointArrayData();
    virtual MFn::Type type() const;
    MObject create(const MPointArray& values, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MPointArray array(MStatus* status = 0);
    unsigned int length(MStatus* status = 0) const;
    MStatus set(const MPointArray& values);
    MStatus set(MPoint& element, unsigned int index);
    MStatus copyTo(MPointArray& out) const;
    MPoint& operator[](unsigned int index);
    const MPoint& operator[](unsigned int index) const;
    static const char* className() { return "MFnPointArrayData"; }
};

class MFnVectorArrayData : public MFnData {
public:
    MFnVectorArrayData();
    MFnVectorArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnVectorArrayData();
    virtual MFn::Type type() const;
    MStatus set(const MVector& element, unsigned int index);
    const MVector& operator[](unsigned int index) const;
    MVector& operator[](unsigned int index);
    static const char* className() { return "MFnVectorArrayData"; }
    MObject create(const MVectorArray& values, MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MVectorArray array(MStatus* status = 0);
    unsigned int length(MStatus* status = 0) const;
    MStatus set(const MVectorArray& values);
    MStatus copyTo(MVectorArray& out) const;

private:
    mutable MVector proxy_;
};

// An unsigned integer array, the data behind a kUintArray attribute.
class MFnUintArrayData : public MFnData {
public:
    MFnUintArrayData();
    MFnUintArrayData(MObject& o, MStatus* status = 0);
    MFnUintArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnUintArrayData();
    virtual MFn::Type type() const;
    unsigned int length(MStatus* status = 0) const;
    unsigned int operator[](unsigned int index) const;
    MStatus set(unsigned int element, unsigned int index);
    MStatus copyTo(MUintArray& out) const;
    MStatus set(const MUintArray& values);
    MUintArray array(MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MObject create(const MUintArray& values, MStatus* status = 0);
    unsigned int& operator[](unsigned int index);
    static const char* className() { return "MFnUintArrayData"; }

private:
    mutable unsigned int proxy_;
};

// A 64-bit unsigned integer array, the data behind a kUInt64Array attribute.
class MFnUInt64ArrayData : public MFnData {
public:
    MFnUInt64ArrayData();
    MFnUInt64ArrayData(MObject& o, MStatus* status = 0);
    MFnUInt64ArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnUInt64ArrayData();
    virtual MFn::Type type() const;
    unsigned int length(MStatus* status = 0) const;
    MStatus set(MUint64 element, unsigned int index);
    MStatus copyTo(MUint64Array& out) const;
    MStatus set(const MUint64Array& values);
    MUint64Array array(MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MObject create(const MUint64Array& values, MStatus* status = 0);
    MUint64 operator[](unsigned int index) const;
    MUint64& operator[](unsigned int index);
    static const char* className() { return "MFnUInt64ArrayData"; }

private:
    mutable MUint64 proxy_;
};

// A matrix array, the data behind a kMatrixArray attribute; one matrix follows another in the value.
class MFnMatrixArrayData : public MFnData {
public:
    MFnMatrixArrayData();
    MFnMatrixArrayData(MObject& o, MStatus* status = 0);
    MFnMatrixArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnMatrixArrayData();
    virtual MFn::Type type() const;
    unsigned int length(MStatus* status = 0) const;
    MStatus set(MMatrix& element, unsigned int index);
    MStatus copyTo(MMatrixArray& out) const;
    MStatus set(const MMatrixArray& values);
    MMatrixArray array(MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MObject create(const MMatrixArray& values, MStatus* status = 0);
    MMatrix& operator[](unsigned int index);
    const MMatrix& operator[](unsigned int index) const;
    static const char* className() { return "MFnMatrixArrayData"; }

private:
    mutable MMatrix proxy_;
};

// A float vector array, the data behind a kFloatVectorArray attribute.
class MFnFloatVectorArrayData : public MFnData {
public:
    MFnFloatVectorArrayData();
    MFnFloatVectorArrayData(MObject& o, MStatus* status = 0);
    MFnFloatVectorArrayData(const MObject& o, MStatus* status = 0);
    virtual ~MFnFloatVectorArrayData();
    virtual MFn::Type type() const;
    unsigned int length(MStatus* status = 0) const;
    MStatus set(MFloatVector& element, unsigned int index);
    MStatus copyTo(MFloatVectorArray& out) const;
    MStatus set(const MFloatVectorArray& values);
    MFloatVectorArray array(MStatus* status = 0);
    MObject create(MStatus* status = 0);
    MObject create(const MFloatVectorArray& values, MStatus* status = 0);
    const MFloatVector& operator[](unsigned int index) const;
    MFloatVector& operator[](unsigned int index);
    static const char* className() { return "MFnFloatVectorArrayData"; }

private:
    mutable MFloatVector proxy_;
};

// A data object holding several named arrays over one connection. The kit's arrays are value types, so the accessors
// return a copy; a copy taken here does not write back through this function set.
class MFnArrayAttrsData : public MFnData {
public:
    enum Type { kInvalid, kVectorArray, kDoubleArray, kIntArray, kStringArray };
    MFnArrayAttrsData();
    MFnArrayAttrsData(MObject& object, MStatus* ReturnStatus = 0);
    MFnArrayAttrsData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnArrayAttrsData();
    virtual MFn::Type type() const;
    MStatus clear();
    unsigned int count() const;
    MStringArray list(MStatus* ReturnStatus = 0) const;
    bool checkArrayExist(const MString attrName, MFnArrayAttrsData::Type& arrayType, MStatus* ReturnStatus = 0);
    MVectorArray vectorArray(const MString attrName, MStatus* ReturnStatus = 0);
    MDoubleArray doubleArray(const MString attrName, MStatus* ReturnStatus = 0);
    MIntArray intArray(const MString attrName, MStatus* ReturnStatus = 0);
    MStringArray stringArray(const MString attrName, MStatus* ReturnStatus = 0);
    MObject create(MStatus* ReturnStatus = 0);
    MVectorArray getVectorData(const MString attrName, MStatus* ReturnStatus = 0);
    MDoubleArray getDoubleData(const MString attrName, MStatus* ReturnStatus = 0);
    MIntArray getIntData(const MString attrName, MStatus* ReturnStatus = 0);
    MStringArray getStringData(const MString attrName, MStatus* ReturnStatus = 0);
    static const char* className();

private:
    bool azAttached(MStatus* status) const;
};

// A data object holding a list of component objects.
class MFnComponentListData : public MFnData {
public:
    MFnComponentListData();
    MFnComponentListData(MObject& object, MStatus* ReturnStatus = 0);
    MFnComponentListData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnComponentListData();
    virtual MFn::Type type() const;
    unsigned int length(MStatus* ReturnStatus = 0) const;
    bool has(const MObject& obj, MStatus* ReturnStatus = 0) const;
    MObject operator[](unsigned int index) const;
    MStatus add(MObject& obj);
    MStatus remove(const MObject& obj);
    MStatus remove(unsigned int index);
    MStatus clear();
    MObject create(MStatus* ReturnStatus = 0);
    static const char* className();

private:
    bool azAttached(MStatus* status) const;
};

class MFnGeometryData : public MFnData {
public:
    enum ComponentTagCategory { kAuto, kNull, kVerts, kEdges, kFaces, kUnsupported };
    enum SubsetState { kInvalidGroup, kEmptyGroup, kCompleteGroup, kPartialGroup };
    MFnGeometryData();
    MFnGeometryData(MObject& o, MStatus* status = 0);
    MFnGeometryData(const MObject& o, MStatus* status = 0);
    MMatrix matrix(MStatus* status = 0) const;
    MStatus setMatrix(const MMatrix& m);
    MStatus getMatrix(MMatrix& m) const;
    bool isIdentity(MStatus* status = 0) const;
    bool matrixIsIdentity(MStatus* status = 0) const;
    bool matrixIsNotIdentity(MStatus* status = 0) const;
    // Object groups: a named component set inside one geometry data object.
    bool hasObjectGroup(unsigned int id, MStatus* status = 0) const;
    MStatus addObjectGroup(unsigned int id);
    MStatus removeObjectGroup(unsigned int id);
    MStatus changeObjectGroupId(unsigned int oldId, unsigned int newId);
    unsigned int objectGroupCount(MStatus* status = 0) const;
    unsigned int objectGroup(unsigned int index, MStatus* status = 0) const;
    MFn::Type objectGroupType(unsigned int id, MStatus* status = 0) const;
    MObject objectGroupComponent(unsigned int id, MStatus* status = 0) const;
    MStatus setObjectGroupComponent(unsigned int id, MObject& component);
    MStatus addObjectGroupComponent(unsigned int id, MObject& component);
    MStatus removeObjectGroupComponent(unsigned int id, MObject& component);
    SubsetState objectGroupSubsetState(unsigned int id, MStatus* status = 0) const;
    MStatus copyObjectGroups(MObject& inGeom);
    // Named component tags and the expressions that resolve to them.
    MStatus componentTags(MStringArray& keys) const;
    bool hasComponentTag(const MString& key, MStatus* status = 0) const;
    MStatus addComponentTag(const MString& key);
    MStatus removeComponentTag(const MString& key);
    MStatus renameComponentTag(const MString& key, const MString& newKey);
    MObject componentTagContents(const MString& key, MStatus* status = 0) const;
    MStatus setComponentTagContents(const MString& key, MObject& contents);
    MFn::Type componentTagType(const MString& key, MStatus* status = 0) const;
    ComponentTagCategory componentTagCategory(const MString& key, MStatus* status = 0) const;
    SubsetState componentTagExpressionSubsetState(const MString& expression,
                                                  ComponentTagCategory category = MFnGeometryData::kAuto,
                                                  MStatus* status = 0) const;
    MObject resolveComponentTagExpression(const MString& expression, ComponentTagCategory category = MFnGeometryData::kAuto,
                                          MStatus* status = 0) const;
    static const char* className() { return "MFnGeometryData"; }
};

class MFnMeshData : public MFnGeometryData {
public:
    MFnMeshData();
    MFnMeshData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(MStatus* status = 0);
};

class MFnLatticeData : public MFnGeometryData {
public:
    MFnLatticeData();
    MFnLatticeData(const MObject& o, MStatus* status = 0);
    virtual ~MFnLatticeData();
    virtual MFn::Type type() const;
    MObject create(MStatus* status = 0);
    // The lattice geometry a data object holds. The kit's data object holds none, so this reports that.
    MObject lattice(MStatus* status = 0);
    static const char* className() { return "MFnLatticeData"; }
};

// ---------------------------------------------------------------------------------------------------------------------
// Attributes

class MFnAttribute : public MFnBase {
public:
    enum DisconnectBehavior { kDelete, kReset, kNothing };
    MFnAttribute();
    MFnAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    static const char* className() { return "MFnAttribute"; }
    MString name(MStatus* status = 0) const;
    MString shortName(MStatus* status = 0) const;
    MString niceNameOverride(MStatus* status = 0) const;
    MObject parent(MStatus* status = 0) const;
    bool isReadable(MStatus* status = 0) const;
    bool isWritable(MStatus* status = 0) const;
    bool isConnectable(MStatus* status = 0) const;
    bool isStorable(MStatus* status = 0) const;
    bool isCached(MStatus* status = 0) const;
    bool isArray(MStatus* status = 0) const;
    bool indexMatters(MStatus* status = 0) const;
    bool isKeyable(MStatus* status = 0) const;
    bool isHidden(MStatus* status = 0) const;
    bool isChannelBoxFlagSet(MStatus* status = 0) const;
    bool isUsedAsColor(MStatus* status = 0) const;
    bool isIndeterminant(MStatus* status = 0) const;
    bool isRenderSource(MStatus* status = 0) const;
    bool isDynamic(MStatus* status = 0) const;
    bool isExtension(MStatus* status = 0) const;
    bool isWorldSpace(MStatus* status = 0) const;
    bool isAffectsWorldSpace(MStatus* status = 0) const;
    bool isUsedAsFilename(MStatus* status = 0) const;
    bool affectsAppearance(MStatus* status = 0) const;
    bool isProxyAttribute(MStatus* status = 0) const;
    bool isEnforcingUniqueName(MStatus* status = 0) const;
    DisconnectBehavior disconnectBehavior(MStatus* status = 0) const;
    bool usesArrayDataBuilder(MStatus* status = 0) const;
    bool internal(MStatus* status = 0) const;
    MStatus setReadable(bool on);
    MStatus setWritable(bool on);
    MStatus setConnectable(bool on);
    MStatus setStorable(bool on);
    MStatus setCached(bool on);
    MStatus setArray(bool on);
    MStatus setIndexMatters(bool on);
    MStatus setKeyable(bool on);
    MStatus setHidden(bool on);
    MStatus setChannelBox(bool on);
    MStatus setUsedAsColor(bool on);
    MStatus setIndeterminant(bool on);
    MStatus setRenderSource(bool on);
    MStatus setWorldSpace(bool on);
    MStatus setAffectsWorldSpace(bool on);
    MStatus setUsedAsFilename(bool on);
    MStatus setAffectsAppearance(bool on);
    MStatus setProxyAttribute(bool on);
    MStatus setEnforcingUniqueName(bool on);
    MStatus setDisconnectBehavior(DisconnectBehavior b);
    MStatus setUsesArrayDataBuilder(bool on);
    MStatus setInternal(bool on);
    MStatus setReadOnly(bool on);
    MStatus setNiceNameOverride(const MString& name);
    MStatus setMin(double v);
    MStatus setMax(double v);
    MStatus setSoftMin(double v);
    MStatus setSoftMax(double v);
    MStatus addToCategory(const MString& category);
    MStatus removeFromCategory(const MString& category);
    bool hasCategory(const MString& category) const;
    MStatus getCategories(MStringArray& out) const;
    MString pathName(bool useLongName = true, bool useCompression = true, MStatus* status = 0) const;
    MString getAddAttrCmd(bool useLongName = false, MStatus* status = 0) const;
    bool acceptsAttribute(const MFnAttribute& attr, MStatus* status = 0) const;
    bool accepts(MFnData::Type type, MStatus* status = 0) const;
    bool accepts(const MTypeId& id, MStatus* status = 0) const;

protected:
    az::AttrSpec* azSpec(MStatus* status = 0) const;
    MObject azNew(MFn::Type fn, const MString& longName, const MString& shortName, const char* type, MStatus* status);
};

class MFnNumericAttribute : public MFnAttribute {
public:
    MFnNumericAttribute();
    MFnNumericAttribute(MObject& o, MStatus* status = 0);
    MFnNumericAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    static const char* className() { return "MFnNumericAttribute"; }
    MObject create(const MString& longName, const MString& shortName, MFnNumericData::Type t, double defaultValue = 0.0, MStatus* status = 0);
    MObject create(const MString& longName, const MString& shortName, const MObject& child1, const MObject& child2,
                   const MObject& child3 = MObject::kNullObj, MStatus* status = 0);
    // Four children make a four-part numeric attribute.
    MObject create(const MString& longName, const MString& shortName, const MObject& child1, const MObject& child2,
                   const MObject& child3, const MObject& child4, MStatus* status = 0);
    MObject createPoint(const MString& longName, const MString& shortName, MStatus* status = 0);
    MObject createColor(const MString& longName, const MString& shortName, MStatus* status = 0);
    MObject createAddr(const MString& longName, const MString& shortName, void* defaultValue = 0, MStatus* status = 0);
    // One of the two or three numbers of an attribute made as a pair, a triple, a point or a colour.
    MObject child(unsigned int index, MStatus* status = 0) const;
    MFnNumericData::Type unitType(MStatus* status = 0) const;
    MFnNumericData::Type numericType(MStatus* status = 0) const;
    MStatus setDefault(bool v);
    MStatus setDefault(char v);
    MStatus setDefault(int v);
    MStatus setDefault(MInt64 v);
    MStatus setDefault(float v);
    MStatus setDefault(double v);
    MStatus setDefault(void* v);
    MStatus setDefault(int a, int b);
    MStatus setDefault(int a, int b, int c);
    MStatus setDefault(float a, float b);
    MStatus setDefault(float a, float b, float c);
    MStatus setDefault(double a, double b);
    MStatus setDefault(double a, double b, double c);
    MStatus setDefault(double a, double b, double c, double d);
    MStatus getDefault(bool& v);
    MStatus getDefault(char& v);
    MStatus getDefault(int& v);
    MStatus getDefault(int& a, int& b);
    MStatus getDefault(int& a, int& b, int& c);
    MStatus getDefault(MInt64& v);
    MStatus getDefault(float& v);
    MStatus getDefault(float& a, float& b);
    MStatus getDefault(float& a, float& b, float& c);
    MStatus getDefault(double& v);
    MStatus getDefault(double& a, double& b);
    MStatus getDefault(double& a, double& b, double& c);
    MStatus getDefault(double& a, double& b, double& c, double& d);
    MStatus getDefault(void*& v);
    MStatus setMin(int v);
    MStatus setMin(float v);
    MStatus setMin(double v);
    MStatus setMin(double a, double b);
    MStatus setMin(double a, double b, double c);
    MStatus setMin(double a, double b, double c, double d);
    MStatus setMax(int v);
    MStatus setMax(float v);
    MStatus setMax(double v);
    MStatus setMax(double a, double b);
    MStatus setMax(double a, double b, double c);
    MStatus setMax(double a, double b, double c, double d);
    MStatus setSoftMin(double v);
    MStatus setSoftMax(double v);
    bool hasMin(MStatus* status = 0) const;
    bool hasMax(MStatus* status = 0) const;
    bool hasSoftMin(MStatus* status = 0) const;
    bool hasSoftMax(MStatus* status = 0) const;
    MStatus getMin(double& v) const;
    MStatus getMin(double& a, double& b) const;
    MStatus getMin(double& a, double& b, double& c) const;
    MStatus getMin(double& a, double& b, double& c, double& d) const;
    MStatus getMax(double& v) const;
    MStatus getMax(double& a, double& b) const;
    MStatus getMax(double& a, double& b, double& c) const;
    MStatus getMax(double& a, double& b, double& c, double& d) const;
    MStatus getSoftMin(double& v) const;
    MStatus getSoftMax(double& v) const;
};

class MFnUnitAttribute : public MFnAttribute {
public:
    enum Type { kInvalid, kAngle, kDistance, kTime, kLast };
    MFnUnitAttribute();
    MFnUnitAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& longName, const MString& shortName, Type t, double defaultValue = 0.0, MStatus* status = 0);
    MObject create(const MString& longName, const MString& shortName, const MAngle& defaultValue, MStatus* status = 0);
    MObject create(const MString& longName, const MString& shortName, const MDistance& defaultValue, MStatus* status = 0);
    MObject create(const MString& longName, const MString& shortName, const MTime& defaultValue, MStatus* status = 0);
    Type unitType(MStatus* status = 0) const;
    MStatus setDefault(double v);
    MStatus setDefault(const MAngle& v);
    MStatus setDefault(const MDistance& v);
    MStatus setDefault(const MTime& v);
    MStatus getDefault(double& v);
    MStatus getDefault(MAngle& v);
    MStatus getDefault(MDistance& v);
    MStatus getDefault(MTime& v);
    MStatus setMin(double v);
    MStatus setMin(const MTime& v);
    MStatus setMin(const MAngle& v);
    MStatus setMin(const MDistance& v);
    MStatus setMax(double v);
    MStatus setMax(const MTime& v);
    MStatus setMax(const MAngle& v);
    MStatus setMax(const MDistance& v);
    MStatus setSoftMin(double v);
    MStatus setSoftMin(const MTime& v);
    MStatus setSoftMin(const MAngle& v);
    MStatus setSoftMin(const MDistance& v);
    MStatus setSoftMax(double v);
    MStatus setSoftMax(const MTime& v);
    MStatus setSoftMax(const MAngle& v);
    MStatus setSoftMax(const MDistance& v);
    bool hasMin(MStatus* status = 0) const;
    bool hasMax(MStatus* status = 0) const;
    bool hasSoftMin(MStatus* status = 0) const;
    bool hasSoftMax(MStatus* status = 0) const;
    MStatus getMin(double& v) const;
    MStatus getMin(MTime& v) const;
    MStatus getMin(MAngle& v) const;
    MStatus getMin(MDistance& v) const;
    MStatus getMax(double& v) const;
    MStatus getMax(MTime& v) const;
    MStatus getMax(MAngle& v) const;
    MStatus getMax(MDistance& v) const;
    MStatus getSoftMin(double& v) const;
    MStatus getSoftMin(MTime& v) const;
    MStatus getSoftMin(MAngle& v) const;
    MStatus getSoftMin(MDistance& v) const;
    MStatus getSoftMax(double& v) const;
    MStatus getSoftMax(MTime& v) const;
    MStatus getSoftMax(MAngle& v) const;
    MStatus getSoftMax(MDistance& v) const;
};

class MFnTypedAttribute : public MFnAttribute {
public:
    MFnTypedAttribute();
    MFnTypedAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& longName, const MString& shortName, MFnData::Type t, const MObject& defaultData = MObject::kNullObj, MStatus* status = 0);
    MObject create(const MString& longName, const MString& shortName, MFnData::Type t, MStatus* status);
    MObject create(const MString& longName, const MString& shortName, const MTypeId& id, const MObject& defaultData = MObject::kNullObj, MStatus* status = 0);
    MFnData::Type attrType(MStatus* status = 0) const;
    MStatus setDefault(const MObject& data);
    MStatus getDefault(MObject& data);
};

class MFnEnumAttribute : public MFnAttribute {
public:
    MFnEnumAttribute();
    MFnEnumAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& longName, const MString& shortName, short defaultValue = 0, MStatus* status = 0);
    MStatus addField(const MString& name, short value);
    MString fieldName(short value, MStatus* status = 0) const;
    short fieldIndex(const MString& name, MStatus* status = 0) const;
    MStatus getMin(short& v) const;
    MStatus getMax(short& v) const;
    MStatus setDefault(short v);
    MStatus setDefault(const MString& name);
    MStatus getDefault(short& v) const;
    MString defaultValue(MStatus* status = 0) const;
};

class MFnCompoundAttribute : public MFnAttribute {
public:
    MFnCompoundAttribute();
    MFnCompoundAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& longName, const MString& shortName, MStatus* status = 0);
    MStatus addChild(const MObject& child);
    MStatus removeChild(const MObject& child);
    unsigned int numChildren(MStatus* status = 0) const;
    MObject child(unsigned int i, MStatus* status = 0) const;
    MStatus getAddAttrCmds(MStringArray& cmds, bool useLongNames = false) const;
};

// A compound attribute describing one light source: direction, intensity, the three contributions, shadow values and
// blind data. The kit keeps its default values and children with the attribute.
class MFnLightDataAttribute : public MFnAttribute {
public:
    MFnLightDataAttribute();
    MFnLightDataAttribute(const MObject& o, MStatus* status = 0);
    virtual ~MFnLightDataAttribute();
    virtual MFn::Type type() const;
    MObject create(const MString& fullName, const MString& briefName, const MObject& direction, const MObject& intensity,
                   const MObject& ambient, const MObject& diffuse, const MObject& specular, const MObject& shadowFraciton,
                   const MObject& preShadowIntensity, const MObject& blindData, MStatus* status = 0);
    MStatus getDefault(float& defDirectionX, float& defDirectionY, float& defDirectionZ, float& defIntensityR,
                       float& defIntensityG, float& defIntensityB, bool& defAmbient, bool& defDiffuse, bool& defSpecular,
                       float& defShadowFraction, float& defPreShadowIntensity, void*& defBlindData);
    MStatus setDefault(float defDirectionX, float defDirectionY, float defDirectionZ, float defIntensityR,
                       float defIntensityG, float defIntensityB, bool defAmbient, bool defDiffuse, bool defSpecular,
                       float defShadowFraction, float defPreShadowIntensity, void* defBlindData);
    MObject child(unsigned int index, MStatus* returnStatus = 0);
};

class MFnMatrixAttribute : public MFnAttribute {
public:
    enum Type { kFloat, kDouble };
    MFnMatrixAttribute();
    MFnMatrixAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& longName, const MString& shortName, Type t = kDouble, MStatus* status = 0);
    MStatus setDefault(const MMatrix& m);
    MStatus setDefault(const MFloatMatrix& m);
    MStatus getDefault(MMatrix& m);
    MStatus getDefault(MFloatMatrix& m);
};

class MFnMessageAttribute : public MFnAttribute {
public:
    MFnMessageAttribute();
    MFnMessageAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MObject create(const MString& longName, const MString& shortName, MStatus* status = 0);
};

class MFnGenericAttribute : public MFnAttribute {
public:
    MFnGenericAttribute();
    MFnGenericAttribute(MObject& o, MStatus* status = 0);
    MFnGenericAttribute(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    static const char* className() { return "MFnGenericAttribute"; }
    MObject create(const MString& longName, const MString& shortName, MStatus* status = 0);
    MStatus addNumericDataAccept(MFnNumericData::Type t);
    MStatus removeNumericDataAccept(MFnNumericData::Type t);
    MStatus addDataAccept(MFnData::Type t);
    MStatus removeDataAccept(MFnData::Type t);
    MStatus addAccept(const MTypeId& id);
    MStatus removeAccept(const MTypeId& id);
    MStatus addAccept(MFnNumericData::Type t);
    MStatus removeAccept(MFnNumericData::Type t);
    MStatus addAccept(MFnData::Type t);
    MStatus removeAccept(MFnData::Type t);
};

// ---------------------------------------------------------------------------------------------------------------------
// Commands

class MArgList {
public:
    MArgList();
    MArgList(const MArgList& other);
    ~MArgList();
    MArgList& operator=(const MArgList& other);
    unsigned int length(MStatus* status = 0) const;
    bool asBool(unsigned int i, MStatus* status = 0) const;
    int asInt(unsigned int i, MStatus* status = 0) const;
    unsigned int asUnsigned(unsigned int i, MStatus* status = 0) const;
    double asDouble(unsigned int i, MStatus* status = 0) const;
    MString asString(unsigned int i, MStatus* status = 0) const;
    MAngle asAngle(unsigned int i, MStatus* status = 0) const;
    MDistance asDistance(unsigned int i, MStatus* status = 0) const;
    MTime asTime(unsigned int i, MStatus* status = 0) const;
    MVector asVector(unsigned int& i, unsigned int numElements = 3, MStatus* status = 0) const;
    MPoint asPoint(unsigned int& i, unsigned int numElements = 3, MStatus* status = 0) const;
    MMatrix asMatrix(unsigned int& i, MStatus* status = 0) const;
    MStringArray asStringArray(unsigned int& i, MStatus* status = 0) const;
    MIntArray asIntArray(unsigned int& i, MStatus* status = 0) const;
    MDoubleArray asDoubleArray(unsigned int& i, MStatus* status = 0) const;
    unsigned int flagIndex(const char* shortFlag, const char* longFlag = 0) const;
    MArgList& addArg(bool v);
    MArgList& addArg(int v);
    MArgList& addArg(double v);
    MArgList& addArg(const MString& v);
    MArgList& addArg(const MVector& v);
    MArgList& addArg(const MPoint& v);
    MArgList& addArg(const MAngle& v);
    MArgList& addArg(const MDistance& v);
    MArgList& addArg(const MTime& v);
    MStatus get(unsigned int index, bool& ret) const;
    MStatus get(unsigned int index, int& ret) const;
    MStatus get(unsigned int index, double& ret) const;
    MStatus get(unsigned int index, MString& ret) const;
    MStatus get(unsigned int index, MDistance& ret) const;
    MStatus get(unsigned int index, MAngle& ret) const;
    MStatus get(unsigned int index, MTime& ret) const;
    MStatus get(unsigned int& index, MVector& ret, unsigned int numElements = 3) const;
    MStatus get(unsigned int& index, MPoint& ret, unsigned int numElements = 3) const;
    MStatus get(unsigned int& index, MMatrix& ret) const;
    MStatus get(unsigned int& index, MIntArray& ret) const;
    MStatus get(unsigned int& index, MDoubleArray& ret) const;
    MStatus get(unsigned int& index, MStringArray& ret) const;
    static const unsigned int kInvalidArgIndex;

    // The kit's own: each item as text, and whether it was a number.
    struct Item {
        std::string text;
        bool number;
        double value;
    };
    const std::vector<Item>& azItems() const { return items_; }
    void azAdd(const Item& it) { items_.push_back(it); }

private:
    std::vector<Item> items_;
};

class MSyntax {
public:
    enum MArgType { kInvalidArgType, kNoArg, kBoolean, kLong, kDouble, kString, kUnsigned, kDistance, kAngle, kTime, kSelectionItem, kLastArgType };
    enum MObjectFormat { kInvalidObjectFormat, kNone, kStringObjects, kSelectionList, kLastObjectFormat };
    MSyntax();
    MSyntax(const MSyntax& other);
    ~MSyntax();
    MSyntax& operator=(const MSyntax& other);
    MStatus addFlag(const char* shortName, const char* longName, MArgType a1 = kNoArg, MArgType a2 = kNoArg, MArgType a3 = kNoArg,
                    MArgType a4 = kNoArg, MArgType a5 = kNoArg, MArgType a6 = kNoArg);
    MStatus makeFlagMultiUse(const char* name);
    MStatus makeFlagQueryWithFullArgs(const char* name, bool argsOptional);
    MStatus addArg(MArgType t);
    void setObjectType(MObjectFormat format, unsigned int minimum = 0);
    void setObjectType(MObjectFormat format, unsigned int minimum, unsigned int maximum);
    void setMinObjects(unsigned int n);
    void setMaxObjects(unsigned int n);
    unsigned int minObjects() const;
    unsigned int maxObjects() const;
    void useSelectionAsDefault(bool on);
    void enableQuery(bool on = true);
    void enableEdit(bool on = true);
    bool canQuery() const;
    bool canEdit() const;
    static const char* className() { return "MSyntax"; }

    // The kit's own.
    struct Flag {
        std::string shortName, longName;
        std::vector<MArgType> args;
        bool multi;
    };
    const Flag* azFlag(const std::string& name) const;
    const std::vector<Flag>& azFlags() const { return flags_; }
    const std::vector<MArgType>& azArgs() const { return args_; }
    MObjectFormat azObjectFormat() const { return format_; }
    bool azSelectionDefault() const { return selectionDefault_; }
    std::string azHostFlags() const;

private:
    std::vector<Flag> flags_;
    std::vector<MArgType> args_;
    MObjectFormat format_;
    unsigned int min_, max_;
    bool selectionDefault_, query_, edit_;
};

class MArgParser {
public:
    MArgParser();
    MArgParser(const MArgParser& rhs);
    MArgParser(const MSyntax& syntax, const MArgList& args, MStatus* status = 0);
    virtual ~MArgParser();
    MArgParser& operator=(const MArgParser& rhs);
    bool isFlagSet(const char* flag, MStatus* status = 0) const;
    bool isEdit(MStatus* status = 0) const;
    bool isQuery(MStatus* status = 0) const;
    unsigned int numberOfFlagsUsed() const;
    unsigned int numberOfFlagUses(const char* flag) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, bool& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, int& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, unsigned int& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, double& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, MString& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, MDistance& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, MAngle& v) const;
    MStatus getFlagArgument(const char* flag, unsigned int i, MTime& v) const;
    bool flagArgumentBool(const char* flag, unsigned int i, MStatus* status = 0) const;
    int flagArgumentInt(const char* flag, unsigned int i, MStatus* status = 0) const;
    double flagArgumentDouble(const char* flag, unsigned int i, MStatus* status = 0) const;
    MString flagArgumentString(const char* flag, unsigned int i, MStatus* status = 0) const;
    MDistance flagArgumentMDistance(const char* flag, unsigned int i, MStatus* status = 0) const;
    MAngle flagArgumentMAngle(const char* flag, unsigned int i, MStatus* status = 0) const;
    MTime flagArgumentMTime(const char* flag, unsigned int i, MStatus* status = 0) const;
    MStatus getFlagArgumentPosition(const char* flag, unsigned int use, unsigned int& position) const;
    MStatus getFlagArgumentList(const char* flag, unsigned int use, MArgList& out) const;
    MStatus getCommandArgument(unsigned int i, bool& v) const;
    MStatus getCommandArgument(unsigned int i, int& v) const;
    MStatus getCommandArgument(unsigned int i, double& v) const;
    MStatus getCommandArgument(unsigned int i, MString& v) const;
    MStatus getCommandArgument(unsigned int i, MDistance& v) const;
    MStatus getCommandArgument(unsigned int i, MAngle& v) const;
    MStatus getCommandArgument(unsigned int i, MTime& v) const;
    bool commandArgumentBool(unsigned int i, MStatus* status = 0) const;
    int commandArgumentInt(unsigned int i, MStatus* status = 0) const;
    double commandArgumentDouble(unsigned int i, MStatus* status = 0) const;
    MString commandArgumentString(unsigned int i, MStatus* status = 0) const;
    // The reference's named forms: the command argument as a distance, angle or time in the UI unit.
    MDistance commandArgumentMDistance(unsigned int i, MStatus* status = 0) const;
    MAngle commandArgumentMAngle(unsigned int i, MStatus* status = 0) const;
    MTime commandArgumentMTime(unsigned int i, MStatus* status = 0) const;
    MStatus getObjects(MStringArray& out) const;
    static const char* className() { return "MArgParser"; }

protected:
    struct Use {
        // A copy: the syntax a parser is made from is often a temporary (MPxCommand::syntax() returns one).
        MSyntax::Flag flag;
        std::vector<MArgList::Item> values;
        unsigned int position;
    };
    const Use* azUse(const char* flag, unsigned int use) const;
    const MArgList::Item* azFlagItem(const char* flag, unsigned int i, MStatus* status) const;
    std::vector<Use> uses_;
    std::vector<MArgList::Item> args_;
    std::vector<MArgList::Item> objects_;
    bool query_, edit_;
    bool selectionDefault_;
};

class MArgDatabase : public MArgParser {
public:
    MArgDatabase();
    MArgDatabase(const MSyntax& syntax, const MArgList& args, MStatus* status = 0);
    virtual ~MArgDatabase();
    using MArgParser::getFlagArgument;
    using MArgParser::getCommandArgument;
    using MArgParser::getObjects;
    MStatus getFlagArgument(const char* flag, unsigned int i, MSelectionList& v) const;
    MStatus getCommandArgument(unsigned int i, MSelectionList& v) const;
    MStatus getObjects(MSelectionList& out) const;
    static const char* className() { return "MArgDatabase"; }
};

class MPxCommand {
public:
    enum MResultType { kLong, kDouble, kString, kNoArg };
    MPxCommand();
    virtual ~MPxCommand();
    virtual MStatus doIt(const MArgList& args);
    virtual MStatus undoIt();
    virtual MStatus redoIt();
    virtual bool isUndoable() const;
    virtual bool hasSyntax() const;
    MSyntax syntax() const;
    bool isHistoryOn() const;
    MString commandString() const;
    MStatus setHistoryOn(bool on);
    MStatus setCommandString(const MString& s);
    static void displayInfo(const MString& text);
    static void displayWarning(const MString& text, bool showLineNumber = false);
    static void displayError(const MString& text, bool showLineNumber = false);
    static void clearResult();
    static void setResult(unsigned int v);
    static void setResult(int v);
    static void setResult(float v);
    static void setResult(double v);
    static void setResult(bool v);
    static void setResult(const char* v);
    static void setResult(const MString& v);
    static void setResult(const MDoubleArray& v);
    static void setResult(const MIntArray& v);
    static void setResult(const MStringArray& v);
    static void appendToResult(int v);
    static void appendToResult(double v);
    static void appendToResult(bool v);
    static void appendToResult(const char* v);
    static void appendToResult(const MString& v);
    static void appendToResult(const MStringArray& v);
    static bool isCurrentResultArray();
    static MResultType currentResultType();
    static int currentIntResult(MStatus* status = 0);
    static double currentDoubleResult(MStatus* status = 0);
    static MString currentStringResult(MStatus* status = 0);
    MStatus setUndoable(bool state);
    static MStatus getCurrentResult(int& val);
    static MStatus getCurrentResult(double& val);
    static MStatus getCurrentResult(MString& val);
    static MStatus getCurrentResult(MIntArray& val);
    static MStatus getCurrentResult(MDoubleArray& val);
    static MStatus getCurrentResult(MStringArray& val);

    // The kit's own.
    MSyntax azSyntax_;
    MString azCommandString_;
};

// ---------------------------------------------------------------------------------------------------------------------
// Data blocks

class MDGContext {
public:
    MDGContext();
    MDGContext(const MTime& t);
    MDGContext& operator=(const MDGContext& other);
    bool isNormal(MStatus* status = 0) const;
    bool isCurrent(MStatus* status = 0) const;
    MStatus getTime(MTime& t) const;
    MTime getTime(MStatus* status = 0) const;
    static const MDGContext current();
    const MDGContext makeCurrent(MStatus* status = 0) const;
    static const char* className();
    static MDGContext fsNormal;

private:
    bool normal_;
    MTime time_;
};

class MDataHandle {
public:
    MDataHandle();
    MDataHandle(const MDataHandle& other);
    MDataHandle& operator=(const MDataHandle& other);
    bool isNumeric() const;
    bool isGeneric(bool& isNumeric, bool& isNull) const;
    MFnNumericData::Type numericType() const;
    MFnData::Type type() const;
    MTypeId typeId() const;
    MObject attribute() const;
    MStatus acceptedTypeIds(MUintArray& out) const;
    bool& asBool() const;
    char& asChar() const;
    unsigned char& asUChar() const;
    short& asShort() const;
    int& asInt() const;
    int& asLong() const;
    int64_t& asInt64() const;
    void*& asAddr() const;
    float& asFloat() const;
    double& asDouble() const;
    MDistance asDistance() const;
    MAngle asAngle() const;
    MTime asTime() const;
    short2& asShort2() const;
    int2& asInt2() const;
    int2& asLong2() const;
    float2& asFloat2() const;
    double2& asDouble2() const;
    short3& asShort3() const;
    int3& asInt3() const;
    int3& asLong3() const;
    float3& asFloat3() const;
    double3& asDouble3() const;
    double4& asDouble4() const;
    MVector& asVector() const;
    MFloatVector& asFloatVector() const;
    MMatrix& asMatrix() const;
    MFloatMatrix& asFloatMatrix() const;
    MString& asString() const;
    MObject asMesh() const;
    MObject asMeshTransformed() const;
    MObject asNurbsCurve() const;
    MObject asNurbsCurveTransformed() const;
    MObject asNurbsSurface() const;
    MObject asNurbsSurfaceTransformed() const;
    MObject asSubdSurface() const;
    MObject asSubdSurfaceTransformed() const;
    MObject asFalloffFunction() const;
    MObject data() const;
    MStatus setData(const MObject& data);
    double asGenericDouble() const;
    bool asGenericBool() const;
    unsigned char asGenericChar() const;
    float asGenericFloat() const;
    short asGenericShort() const;
    int asGenericInt() const;
    int64_t asGenericInt64() const;
    MMatrix geometryTransformMatrix() const;
    MDataHandle child(const MPlug& plug);
    MDataHandle child(const MObject& attr);
    MDataBlock datablock(MStatus* status = 0) const;
    void set(bool v);
    void set(char v);
    void set(short v);
    void set(int v);
    void set(int64_t v);
    void set(float v);
    void set(double v);
    void set(const MMatrix& v);
    void set(const MFloatMatrix& v);
    void set(const MVector& v);
    void set(const MFloatVector& v);
    void set(const MDistance& v);
    void set(const MAngle& v);
    void set(const MTime& v);
    void set(short a, short b);
    void set(int a, int b);
    void set(float a, float b);
    void set(double a, double b);
    void set(short a, short b, short c);
    void set(int a, int b, int c);
    void set(float a, float b, float c);
    void set(double a, double b, double c);
    void set4Double(double a, double b, double c, double d);
    void set(const MString& v);
    MStatus set(const MObject& data);
    // A plug-in data value: the one held (never change it), or one given to the host, which frees it.
    MPxData* asPluginData() const;
    MStatus set(MPxData* data);
    void setBool(bool v);
    void setChar(char v);
    void setShort(short v);
    void setInt(int v);
    void setInt64(int64_t v);
    void setFloat(float v);
    void setDouble(double v);
    void setMMatrix(const MMatrix& v);
    void setMFloatMatrix(const MFloatMatrix& v);
    void setMVector(const MVector& v);
    void setMFloatVector(const MFloatVector& v);
    void setMDistance(const MDistance& v);
    void setMAngle(const MAngle& v);
    void setMTime(const MTime& v);
    void set2Short(short a, short b);
    void set2Int(int a, int b);
    void set2Float(float a, float b);
    void set2Double(double a, double b);
    void set3Short(short a, short b, short c);
    void set3Int(int a, int b, int c);
    void set3Float(float a, float b, float c);
    void set3Double(double a, double b, double c);
    void setString(const MString& v);
    MStatus setMObject(const MObject& data);
    MStatus setMPxData(MPxData* data);
    void setGenericBool(bool value, bool force);
    void setGenericChar(unsigned char value, bool force);
    void setGenericDouble(double value, bool force);
    void setGenericFloat(float value, bool force);
    void setGenericShort(short value, bool force);
    void setGenericInt(int value, bool force);
    void setGenericInt64(int64_t value, bool force);
    MStatus copy(const MDataHandle& src);
    MStatus copyWritable(const MDataHandle& src);
    void setClean();
    static const char* className() { return "MDataHandle"; }

    // The kit's own: where the handle reads and writes.
    az::BlockImpl* azBlock;
    std::shared_ptr<az::AttrSpec> azSpec;
    int azElement;               // the attribute's own element when it is an array, else -1
    std::vector<int> azOuter;    // the elements of the array compounds it is inside, outermost first
    std::vector<double> azLoose; // numbers read outside a compute (MPlug::asMDataHandle), when there is no block

private:
    int index(int* component) const;
    double number(int component = -1) const;
    void setNumber(double v, int component = -1);
    void setVec(double a, double b, double c);
};

class MArrayDataBuilder {
public:
    MArrayDataBuilder();
    MArrayDataBuilder(const MObject& attr, unsigned int growSize, MStatus* status = 0);
    MArrayDataBuilder(MDataBlock* block, const MObject& attr, unsigned int growSize, MStatus* status = 0);
    MArrayDataBuilder(const MArrayDataBuilder& other);
    MArrayDataBuilder& operator=(const MArrayDataBuilder& other);
    MDataHandle addElement(unsigned int index, MStatus* status = 0);
    MDataHandle addLast(MStatus* status = 0);
    MArrayDataHandle addLastArray(MStatus* status = 0);
    MArrayDataHandle addElementArray(unsigned int index, MStatus* status = 0);
    MStatus removeElement(unsigned int index);
    unsigned int elementCount(MStatus* status = 0) const;
    MStatus growArray(unsigned int amount);
    MStatus setGrowSize(unsigned int size);

    az::BlockImpl* azBlock;
    std::shared_ptr<az::AttrSpec> azSpec;
    std::vector<int> azAdded;
    std::vector<int> azOuter;
};

class MArrayDataHandle {
public:
    MArrayDataHandle(const MDataHandle& in, MStatus* status = 0);
    MArrayDataHandle(const MArrayDataHandle& other);
    MArrayDataHandle& operator=(const MArrayDataHandle& other);
    MDataHandle inputValue(MStatus* status = 0);
    MDataHandle outputValue(MStatus* status = 0);
    MArrayDataHandle inputArrayValue(MStatus* status = 0);
    MArrayDataHandle outputArrayValue(MStatus* status = 0);
    MStatus next();
    unsigned int elementCount(MStatus* status = 0);
    unsigned int elementIndex(MStatus* status = 0);
    MStatus jumpToElement(unsigned int index);
    MStatus jumpToArrayElement(unsigned int position);
    MStatus jumpToLogicalElement(unsigned int index);
    MStatus jumpToPhysicalElement(unsigned int position);
    MStatus setClean();
    MStatus setAllClean();
    MArrayDataBuilder builder(MStatus* status = 0);
    MStatus set(MArrayDataBuilder& builder);
    MStatus set(const MArrayDataBuilder& builder);
    static const char* className();

    // The kit's own.
    MArrayDataHandle();
    az::BlockImpl* azBlock;
    std::shared_ptr<az::AttrSpec> azSpec;
    std::vector<int> azIds;
    size_t azAt;
    std::vector<int> azOuter;
};

class MDataBlock {
public:
    MDataBlock(const MDataBlock& other) : b_(other.b_) {}
    virtual ~MDataBlock() {}
    MDataHandle inputValue(const MPlug& plug, MStatus* status = 0);
    MDataHandle inputValue(const MObject& attr, MStatus* status = 0);
    MDataHandle outputValue(const MPlug& plug, MStatus* status = 0);
    MDataHandle outputValue(const MObject& attr, MStatus* status = 0);
    MArrayDataHandle inputArrayValue(const MPlug& plug, MStatus* status = 0);
    MArrayDataHandle inputArrayValue(const MObject& attr, MStatus* status = 0);
    MArrayDataHandle outputArrayValue(const MPlug& plug, MStatus* status = 0);
    MArrayDataHandle outputArrayValue(const MObject& attr, MStatus* status = 0);
    MStatus setClean(const MPlug& plug);
    MStatus setClean(const MObject& attr);
    bool isClean(const MPlug& plug);
    bool isClean(const MObject& attr, MStatus* status = 0);
    MDGContext context(MStatus* status = 0);
    MStatus setContext(const MDGContext& ctx);
    static const char* className() { return "MDataBlock"; }

    // The kit's own: made only by the kit for a compute.
    explicit MDataBlock(az::BlockImpl* b) : b_(b) {}
    az::BlockImpl* azBlock() const { return b_; }

private:
    az::BlockImpl* b_;
};

// ---------------------------------------------------------------------------------------------------------------------
// Nodes

// One attribute pattern: a named tree of root attributes. Copies share the same pattern, as the reference's do.
class MAttributePattern {
public:
    MAttributePattern();
    MAttributePattern(const MString& name);
    MAttributePattern(const MString& name, const MString& expression);
    MAttributePattern(const MAttributePattern& rhs);
    ~MAttributePattern();
    MAttributePattern& operator=(const MAttributePattern& rhs);
    bool operator==(const MAttributePattern& rhs) const;
    MString name(MStatus* ReturnStatus = 0) const;
    unsigned int rootAttrCount(MStatus* ReturnStatus = 0) const;
    MObject rootAttr(unsigned int idx, MStatus* ReturnStatus = 0) const;
    MStatus removeRootAttr(unsigned int idx);
    MStatus removeRootAttr(const MObject& attr);
    MStatus addRootAttr(const MObject& attr);
    static MAttributePattern* findPattern(const MString& name);
    static unsigned int attrPatternCount();
    static MAttributePattern* attrPattern(unsigned int n);
    static const char* className();

    // The kit's own: the expression text a factory registered with the pattern.
    MString expression() const;

private:
    void azRegister();
    void azUnregister();
    std::shared_ptr<struct MAttributePatternData> data_;
    bool registered_;
};

class MAttributePatternArray {
public:
    MAttributePatternArray();
    MAttributePatternArray(const MAttributePatternArray& other);
    MAttributePatternArray(unsigned int initializeSize, const MAttributePattern& initialValue);
    ~MAttributePatternArray();
    const MAttributePattern& operator[](unsigned int index) const;
    MAttributePattern& operator[](unsigned int index);
    MAttributePatternArray& operator=(const MAttributePatternArray& rhs);
    MStatus set(const MAttributePattern& element, unsigned int index);
    MStatus setLength(unsigned int length);
    unsigned int length() const;
    MStatus remove(unsigned int index);
    MStatus insert(const MAttributePattern& element, unsigned int index);
    MStatus append(const MAttributePattern& element);
    MStatus copy(const MAttributePatternArray& source);
    MStatus clear();
    void setSizeIncrement(unsigned int newIncrement);
    unsigned int sizeIncrement() const;
    typedef std::vector<MAttributePattern>::iterator iterator;
    typedef std::vector<MAttributePattern>::const_iterator const_iterator;
    typedef iterator Iterator;
    typedef const_iterator ConstIterator;
    iterator begin() { return values_.begin(); }
    iterator end() { return values_.end(); }
    const_iterator begin() const { return values_.begin(); }
    const_iterator end() const { return values_.end(); }
    const_iterator cbegin() const { return values_.cbegin(); }
    const_iterator cend() const { return values_.cend(); }
    static const char* className();
    friend std::ostream& operator<<(std::ostream& os, const MAttributePatternArray& array);

private:
    std::vector<MAttributePattern> values_;
    unsigned int increment_;
};

std::ostream& operator<<(std::ostream& os, const MAttributePatternArray& array);

// One index of an attribute specification: an integer or float value, optionally bounded by a range.
class MAttributeIndex {
public:
    enum MIndexType { kInteger, kFloat };
    MAttributeIndex();
    ~MAttributeIndex();
    MAttributeIndex(const MAttributeIndex& other);
    MAttributeIndex(int value);
    MAttributeIndex(double value);
    MIndexType type() const;
    bool hasRange() const;
    bool hasValidRange() const;
    bool hasLowerBound() const;
    bool hasUpperBound() const;
    MStatus getLower(int& value) const;
    MStatus getLower(double& value) const;
    MStatus getUpper(int& value) const;
    MStatus getUpper(double& value) const;
    bool isBounded() const;
    MStatus getValue(int& value) const;
    MStatus getValue(double& value) const;
    MStatus setType(MIndexType type);
    MStatus setValue(int value);
    MStatus setValue(double value);
    MStatus setLower(int value);
    MStatus setLower(double value);
    MStatus setUpper(int value);
    MStatus setUpper(double value);
    MAttributeIndex& operator=(const MAttributeIndex& other);
    bool operator==(const MAttributeIndex& other) const;
    bool operator!=(const MAttributeIndex& other) const;
    static const char* className();

private:
    MIndexType type_;
    bool hasValue_, hasLower_, hasUpper_;
    double value_, lower_, upper_;
};

// A name and the indices that follow it in an attribute path, as ".foo.bar[3].x" has.
class MAttributeSpec {
public:
    MAttributeSpec();
    MAttributeSpec(const char* name);
    MAttributeSpec(const MString& name);
    MAttributeSpec(const MAttributeSpec& other);
    ~MAttributeSpec();
    const MString name() const;
    int dimensions() const;
    void setName(const MString& name);
    void setDimensions(int value);
    MAttributeSpec& operator=(const MAttributeSpec& rhs);
    const MAttributeIndex operator[](int index) const;
    bool operator==(const MAttributeSpec& other) const;
    MAttributeIndex operator[](int index);
    static const char* className();

private:
    MString name_;
    std::vector<MAttributeIndex> indices_;
};

// A list of attribute specifications, one for each dotted step of a component path.
class MAttributeSpecArray {
public:
    MAttributeSpecArray();
    MAttributeSpecArray(const MAttributeSpecArray& other);
    MAttributeSpecArray(unsigned int initializeSize, const MAttributeSpec& initialValue);
    ~MAttributeSpecArray();
    MAttributeSpec operator[](unsigned int index) const;
    MAttributeSpecArray& operator=(const MAttributeSpecArray& other);
    MStatus set(const MAttributeSpec& element, unsigned int index);
    MStatus setLength(unsigned int length);
    unsigned int length() const;
    MStatus remove(unsigned int index);
    MStatus insert(const MAttributeSpec& element, unsigned int index);
    MStatus append(const MAttributeSpec& element);
    MStatus copy(const MAttributeSpecArray& source);
    MStatus clear();
    void setSizeIncrement(unsigned int newIncrement);
    unsigned int sizeIncrement() const;
    typedef std::vector<MAttributeSpec>::iterator iterator;
    typedef std::vector<MAttributeSpec>::const_iterator const_iterator;
    typedef iterator Iterator;
    typedef const_iterator ConstIterator;
    iterator begin() { return values_.begin(); }
    iterator end() { return values_.end(); }
    const_iterator begin() const { return values_.begin(); }
    const_iterator end() const { return values_.end(); }
    const_iterator cbegin() const { return values_.cbegin(); }
    const_iterator cend() const { return values_.cend(); }
    static const char* className();

private:
    std::vector<MAttributeSpec> values_;
    unsigned int increment_;
};

// A time span: the endpoints an invalidation range passes through.
class MTimeRange {
public:
    MTimeRange();
    MTimeRange(const MTime& start, const MTime& end);
    MTime start() const;
    MTime end() const;
    MStatus get(MTime& start, MTime& end) const;
    MStatus set(const MTime& start, const MTime& end);
    bool isEmpty() const;

private:
    MTime start_, end_;
};

// Cache information a node may fill while the evaluator sets a cache up.
class MNodeCacheDisablingInfo {
public:
    MNodeCacheDisablingInfo();
    ~MNodeCacheDisablingInfo();
    bool isCacheDisabled() const;
    void setCacheDisabled(bool disabled);

private:
    bool disabled_;
};

class MNodeCacheSetupInfo {
public:
    MNodeCacheSetupInfo();
    ~MNodeCacheSetupInfo();
    bool isCacheRequested() const;
    void setCacheRequested(bool requested);

private:
    bool requested_;
};

class MCacheSchema {
public:
    MCacheSchema();
    ~MCacheSchema();
    unsigned int length() const;
    void add(const MObject& attribute);

private:
    std::vector<MObject> attributes_;
};

class MPxNode {
public:
    enum Type {
        kDependNode,
        kLocatorNode,
        kDeformerNode,
        kManipContainer,
        kSurfaceShape,
        kFieldNode,
        kEmitterNode,
        kSpringNode,
        kIkSolverNode,
        kHardwareShader,
        kHwShaderNode,
        kTransformNode,
        kObjectSet,
        kFluidEmitterNode,
        kImagePlaneNode,
        kParticleAttributeMapperNode,
        kCameraSetNode,
        kConstraintNode,
        kManipulatorNode,
        kMotionPathNode,
        kClientDeviceNode,
        kThreadedDeviceNode,
        kAssembly,
        kSkinCluster,
        kGeometryFilter,
        kBlendShape,
        kLast
    };
    enum SchedulingType { kParallel, kSerial, kGloballySerial, kUntrusted, kDefaultScheduling = kUntrusted };
    MPxNode();
    virtual ~MPxNode();
    virtual void postConstructor();
    virtual MStatus compute(const MPlug& plug, MDataBlock& data);
    virtual bool getInternalValue(const MPlug& plug, MDataHandle& handle);
    virtual bool setInternalValue(const MPlug& plug, const MDataHandle& handle);
    virtual int internalArrayCount(const MPlug& plug) const;
    virtual void copyInternalData(MPxNode* other);
    virtual MStatus legalConnection(const MPlug& plug, const MPlug& other, bool asSrc, bool& isLegal) const;
    virtual MStatus legalDisconnection(const MPlug& plug, const MPlug& other, bool asSrc, bool& isLegal) const;
    enum PostEvaluationEnum {
        kEvaluatedIndirectly,
        kEvaluatedDirectly,
        kLeaveDirty,
        kPostEvaluationTypeLast
    };
    typedef unsigned int PostEvaluationType;
    virtual MStatus preEvaluation(const MDGContext& context, const MEvaluationNode& evaluationNode);
    virtual MStatus postEvaluation(const MDGContext& context, const MEvaluationNode& evaluationNode,
                                   PostEvaluationType evalType);
    virtual void getCacheSetup(const MEvaluationNode& evaluationNode, MNodeCacheDisablingInfo& disablingInfo,
                               MNodeCacheSetupInfo& setupInfo, MObjectArray& attributes) const;
    virtual void configCache(const MEvaluationNode& evaluationNode, MCacheSchema& schema) const;
    virtual MTimeRange transformInvalidationRange(const MPlug& source, const MTimeRange& input) const;
    bool hasInvalidationRangeTransformation() const;
    virtual MStatus dependsOn(const MPlug& plug, const MPlug& other, bool& depends) const;
    virtual MStatus shouldSave(const MPlug& plug, bool& isSaving);
    virtual MPlug passThroughToOne(const MPlug& plug) const;
    virtual bool passThroughToMany(const MPlug& plug, MPlugArray& plugs) const;
    virtual bool isTrackingTopology() const;
    virtual MStringArray getFilesToArchive(bool shortName = false, bool unresolvedName = false,
                                           bool markCouldBeImageSequence = false) const;
    virtual void getExternalContent(MExternalContentInfoTable& table) const;
    virtual void setExternalContent(const MExternalContentLocationTable& table);
    bool addExternalContentForFileAttr(MExternalContentInfoTable& table, const MObject& attr) const;
    bool setExternalContentForFileAttr(const MObject& attr, const MExternalContentLocationTable& table);
    void _setMPSafe(bool isMPSafe);
    MDataBlock _forceCache();
    MDataBlock _forceCache(const MDGContext& context);
    virtual bool getInternalValueInContext(const MPlug& plug, MDataHandle& handle, MDGContext& context);
    virtual bool setInternalValueInContext(const MPlug& plug, const MDataHandle& handle, MDGContext& context);
    virtual int internalArrayCount(const MPlug& plug, const MDGContext& context) const;
    static const char* className() { return "MPxNode"; }
    virtual SchedulingType schedulingType() const;
    virtual bool isAbstractClass() const;
    virtual bool isPassiveOutput(const MPlug& plug) const;
    virtual MStatus setDependentsDirty(const MPlug& plug, MPlugArray& affected);
    virtual MStatus connectionMade(const MPlug& plug, const MPlug& other, bool asSrc);
    virtual MStatus connectionBroken(const MPlug& plug, const MPlug& other, bool asSrc);
    virtual Type type() const;
    virtual MObject thisMObject() const;
    virtual MString name() const;
    virtual MTypeId typeId() const;
    virtual MString typeName() const;
    virtual MStatus setExistWithoutInConnections(bool on);
    virtual bool existWithoutInConnections(MStatus* status = 0) const;
    virtual MStatus setExistWithoutOutConnections(bool on);
    virtual bool existWithoutOutConnections(MStatus* status = 0) const;
    static MStatus addAttribute(const MObject& attr);
    static MStatus attributeAffects(const MObject& whenChanges, const MObject& isAffected);
    static MStatus attributeAffects(const MObject& whenChanges, const MObject& isAffected, bool affectsTopology);
    static MStatus inheritAttributesFrom(const MString& parentClassName);

    static MObject message;
    static MObject isHistoricallyInteresting;
    static MObject caching;
    static MObject state;
    static MObject frozen;

    // The kit's own.
    int64_t azNodeId_;
    az::NodeClass* azClass_;
};

class MPxGeometryFilter : public MPxNode {
public:
    MPxGeometryFilter();
    virtual ~MPxGeometryFilter();
    virtual Type type() const;
    virtual MStatus compute(const MPlug& plug, MDataBlock& data);
    virtual MStatus deform(MDataBlock& block, MItGeometry& iter, const MMatrix& localToWorld, unsigned int multiIndex);
    virtual MObject& accessoryAttribute() const;
    virtual MStatus accessoryNodeSetup(MDagModifier& modifier);
    MObject getInputGeom(unsigned int index, MStatus* status = 0);

    static MObject input;
    static MObject inputGeom;
    static MObject groupId;
    static MObject outputGeom;
    static MObject originalGeometry;
    static MObject envelope;
};

// A ramp attribute: an array compound of positions, values and interpolations (blendCurve[0].blendCurve_Position).
class MRampAttribute {
public:
    enum MInterpolation { kNone = 0, kLinear = 1, kSmooth = 2, kSpline = 3 };
    MRampAttribute();
    MRampAttribute(const MPlug& plug, MStatus* status = 0);
    MRampAttribute(const MObject& node, const MObject& attr, MStatus* status = 0);
    MRampAttribute(const MRampAttribute& other);
    MRampAttribute& operator=(const MRampAttribute& other);
    ~MRampAttribute();
    unsigned int getNumEntries(MStatus* status = 0);
    void getEntries(MIntArray& indexes, MFloatArray& positions, MFloatArray& values, MIntArray& interps, MStatus* status = 0);
    void getEntries(MIntArray& indexes, MFloatArray& positions, MColorArray& colors, MIntArray& interps, MStatus* status = 0);
    void addEntries(MFloatArray& positions, MFloatArray& values, MIntArray& interps, MStatus* status = 0);
    void addEntries(MFloatArray& positions, MColorArray& values, MIntArray& interps, MStatus* status = 0);
    void deleteEntries(MIntArray& indexes, MStatus* status = 0);
    // Set one existing entry's value, position or interpolation; an index the ramp does not have is refused.
    void setColorAtIndex(MColor& color, unsigned int index, MStatus* status = 0);
    void setValueAtIndex(float value, unsigned int index, MStatus* status = 0);
    void setPositionAtIndex(float position, unsigned int index, MStatus* status = 0);
    void setInterpolationAtIndex(MInterpolation interp, unsigned int index, MStatus* status = 0);
    void getValueAtPosition(float position, float& value, MStatus* status = 0);
    void getColorAtPosition(float position, MColor& color, MStatus* status = 0);
    // Evenly spaced samples of the ramp between its ends, endpoints included.
    void sampleValueRamp(unsigned int numberOfSamples, MFloatArray& values, MStatus* status = 0);
    void sampleColorRamp(unsigned int numberOfSamples, MColorArray& colors, MStatus* status = 0);
    bool hasIndex(unsigned int index, MStatus* status = 0) const;
    bool isCurveRamp(MStatus* status = 0) const;
    bool isColorRamp(MStatus* status = 0) const;
    // Order the entries by position, and move them to consecutive indices, starting at zero.
    MStatus sort(bool ascending = true);
    MStatus pack();
    // Replace every entry with a single one, or with the given entries.
    MStatus setRamp(float value, float position = 1.0f, MInterpolation interp = kLinear);
    MStatus setRamp(const MColor& color, float position = 1.0f, MInterpolation interp = kLinear);
    MStatus setRamp(const MFloatArray& values, const MFloatArray& positions, const MIntArray& interps);
    MStatus setRamp(const MColorArray& values, const MFloatArray& positions, const MIntArray& interps);
    static MObject createCurveRamp(const MString& longName, const MString& shortName, MStatus* status = 0);
    static MObject createColorRamp(const MString& longName, const MString& shortName, MStatus* status = 0);
    // Create the ramp and add it to the node, starting with the given entries.
    static MObject createRamp(const MString& longName, const MString& shortName, const MObject& node, float value,
                              float position = 1.0f, MInterpolation interp = kLinear, MStatus* status = 0);
    static MObject createRamp(const MString& longName, const MString& shortName, const MObject& node, const MColor& color,
                              float position = 1.0f, MInterpolation interp = kLinear, MStatus* status = 0);
    static MObject createRamp(const MString& longName, const MString& shortName, const MObject& node,
                              const MFloatArray& values, const MFloatArray& positions, const MIntArray& interps,
                              MStatus* status = 0);
    static MObject createRamp(const MString& longName, const MString& shortName, const MObject& node,
                              const MColorArray& colors, const MFloatArray& positions, const MIntArray& interps,
                              MStatus* status = 0);
    // The kit's own: an unattached curve ramp, as createCurveRamp makes.
    static MObject createRamp(const MString& longName, const MString& shortName, const MObject& parent, MStatus* status = 0);

private:
    MPlug plug_;
};

// A curve attribute's entries: positions from 0 to 1 and the values they map to. The kit keeps them on the curve ramp
// the attribute was made from.
class MCurveAttribute {
public:
    MCurveAttribute();
    MCurveAttribute(const MCurveAttribute& other);
    MCurveAttribute(const MPlug& obj, MStatus* status = 0);
    MCurveAttribute(const MObject& node, const MObject& attr, MStatus* status = 0);
    MCurveAttribute& operator=(const MCurveAttribute& other);
    ~MCurveAttribute();
    unsigned int getNumEntries(MStatus* status = 0);
    void getEntries(MIntArray& indexes, MFloatArray& positions, MFloatArray& values, MStatus* status = 0);
    void addEntries(MFloatArray& positions, MFloatArray& values, MStatus* status = 0);
    void deleteEntries(MIntArray& indexes, MStatus* status = 0);
    void setValueAtIndex(float value, unsigned int index, MStatus* status = 0);
    void setPositionAtIndex(float position, unsigned int index, MStatus* status = 0);
    void getValuesAtPositions(const MFloatArray& positions, MFloatArray& values, MStatus* status = 0);
    void getValueAtPosition(float position, float& value, MStatus* status = 0);
    void sampleValueCurve(unsigned int numberOfSamples, MFloatArray& values, MStatus* status = 0);
    bool hasIndex(unsigned int index, MStatus* status = 0) const;
    MStatus sort(bool ascending = true);
    MStatus pack();
    MStatus setCurve(const MFloatArray& values, const MFloatArray& positions);
    static MObject createCurveAttr(const MString& longName, const MString& shortName, MStatus* status = 0);
    static MObject createCurve(const MString& longName, const MString& shortName, const MObject& node,
                               const MFloatArray& values, const MFloatArray& positions, MStatus* status = 0);
    static const char* className();

private:
    MRampAttribute ramp_;
};

class MPxDeformerNode : public MPxGeometryFilter {
public:
    MPxDeformerNode();
    virtual ~MPxDeformerNode();
    virtual Type type() const;
    float weightValue(MDataBlock& block, unsigned int multiIndex, unsigned int pointIndex);
    static MObject weightList;
    static MObject weights;
};

// The points a deformer moves: those of its mesh, with their weights.
class MItGeometry {
public:
    MItGeometry();
    MItGeometry(const MDagPath& path, MStatus* status = 0);
    MItGeometry(const MDagPath& path, MObject& component, MStatus* status = 0);
    MItGeometry(const MObject& dagObject, MStatus* status = 0);
    MItGeometry(MDataHandle& handle, unsigned int groupId, bool readOnly = true, MStatus* status = 0);
    MItGeometry(MDataHandle& handle, bool readOnly = true, MStatus* status = 0);
    // The component narrows the walk to its points; a tag expression is not evaluated here, so its walk covers all points.
    MItGeometry(MDataHandle& handle, MObject& component, bool readOnly = true, MStatus* status = 0);
    MItGeometry(MDataHandle& handle, const MString& componentTagExpression, bool readOnly = true, MStatus* status = 0);
    ~MItGeometry();
    bool isDone(MStatus* status = 0);
    MStatus next();
    MStatus reset();
    MPoint position(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MStatus setPosition(const MPoint& p, MSpace::Space space = MSpace::kObject);
    MVector normal(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MObject currentItem(MStatus* status = 0);
    MObject component(MStatus* status = 0) const;
    MStatus component(MObject& out);
    int index(MStatus* status = 0) const;
    // The point's own index in the mesh; with no component it matches index().
    int positionIndex(MStatus* status = 0) const;
    int count(MStatus* status = 0) const;
    int exactCount(MStatus* status = 0) const;
    float weight(MStatus* status = 0) const;
    MStatus allPositions(MPointArray& out, MSpace::Space space = MSpace::kObject) const;
    MStatus setAllPositions(const MPointArray& pts, MSpace::Space space = MSpace::kObject);

    // The kit's own.
    MItGeometry(const std::shared_ptr<az::MeshData>& mesh, const MMatrix& world);
    std::shared_ptr<az::MeshData> azMesh() const { return mesh_; }

private:
    void azSkip();
    std::shared_ptr<az::MeshData> mesh_;
    int64_t node_;
    MMatrix world_;
    int at_;
    std::vector<int> order_;
};

// ---------------------------------------------------------------------------------------------------------------------

typedef void* (*MCreatorFunction)();
typedef MSyntax (*MCreateSyntaxFunction)();
typedef MStatus (*MInitializeFunction)();

struct _object;
typedef struct _object PyObject;

class MRenderPassDef;
class MPluginCallableInfo;
class MPxCustomEvaluator;
class MPxTopologyEvaluator;
class MPxMaterialInformation;
class MPxBakeEngine;

typedef MPxCustomEvaluator* (*MCustomEvaluatorCreatorFunction)();
typedef MPxTopologyEvaluator* (*MTopologyEvaluatorCreatorFunction)();
typedef MPxMaterialInformation* (*MMaterialInfoFactoryFnPtr)(MObject& object);
typedef MPxBakeEngine* (*MBakeEngineCreatorFnPtr)();

// A plug-in's own data type: its values flow through typed attributes made with its id. The host keeps each value it is
// given and never changes it; writeASCII and readASCII carry it in a scene file.
class MPxData {
public:
    enum Type { kData, kGeometryData, kLast };
    MPxData();
    virtual ~MPxData();
    virtual MStatus readASCII(const MArgList& argList, unsigned int& endOfTheLastParsedElement);
    virtual MStatus readBinary(std::istream& in, unsigned int length);
    virtual MStatus writeASCII(std::ostream& out);
    virtual MStatus writeBinary(std::ostream& out);
    virtual void copy(const MPxData& src) = 0;
    virtual MTypeId typeId() const = 0;
    virtual MString name() const = 0;
    static const char* className() { return "MPxData"; }
};

// A plug-in geometry data value: what a plug-in stores in a geometry attribute. The iterator and group hooks are for the
// component tools; a type that has none says so, and the transformation matrix is kept with the value.
class MPxGeometryIterator;
class MPxGeometryData : public MPxData {
public:
    MPxGeometryData();
    ~MPxGeometryData() override;
    virtual MPxGeometryIterator* iterator(MObjectArray& componentList, MObject& component, bool useComponents);
    virtual MPxGeometryIterator* iterator(MObjectArray& componentList, MObject& component, bool useComponents, bool world) const;
    virtual bool updateCompleteVertexGroup(MObject& component) const;
    virtual bool deleteComponent(const MObjectArray& compList);
    virtual bool deleteComponentsFromGroups(const MObjectArray& compList, MIntArray& groupIdArray,
                                            MObjectArray& groupComponentArray);
    virtual bool smartCopy(const MPxGeometryData* srcGeom);
    void copy(const MPxData& src) override = 0;
    MTypeId typeId() const override = 0;
    MString name() const override = 0;
    void setMatrix(const MMatrix& matrix);
    const MMatrix& matrix() const;
    bool matrix(MMatrix& matrix) const;
    static const char* className() { return "MPxGeometryData"; }

private:
    MMatrix matrix_;
    bool hasMatrix_;
};

class MPxTransformationMatrix;
typedef MPxTransformationMatrix* (*MCreateXformMatrixFunction)();

class MFnPlugin : public MFnBase {
public:
    // Where an image reader sits among the others; the default matches the reference's default.
    enum ImageFilePriority {
        kImageFilePriorityHighest = 0,
        kImageFilePriorityHigh = 10,
        kImageFilePriorityLow = 20,
        kImageFilePriorityLowest = 30,
        kImageFilePriorityDefault = kImageFilePriorityHigh
    };
    static const MString kDefaultDataLocation;

    MFnPlugin();
    MFnPlugin(MObject& obj, const char* vendor = "Unknown", const char* version = "Unknown", const char* requiredApiVersion = "Any",
              MStatus* status = 0);
    virtual ~MFnPlugin();
    virtual MFn::Type type() const;
    MString vendor(MStatus* status = 0) const;
    MString version(MStatus* status = 0) const;
    MString apiVersion(MStatus* status = 0) const;
    MString name(MStatus* status = 0) const;
    MString loadPath(MStatus* status = 0) const;
    MStatus setName(const MString& name, bool allowRename = true);
    MStatus setVersion(const MString& version);
    MStatus registerCommand(const MString& name, MCreatorFunction creator, MCreateSyntaxFunction syntax = 0);
    MStatus deregisterCommand(const MString& name);
    MStatus registerControlCommand(const MString& name, MCreatorFunction creator);
    MStatus deregisterControlCommand(const MString& name);
    MStatus registerModelEditorCommand(const MString& name, MCreatorFunction creator, MCreatorFunction paneCreator);
    MStatus deregisterModelEditorCommand(const MString& name);
    MStatus registerContextCommand(const MString& name, MCreatorFunction creator);
    // The context and a tool command that goes with it; both are registered as commands.
    MStatus registerContextCommand(const MString& name, MCreatorFunction creator, const MString& toolName, MCreatorFunction toolCreator,
                                   MCreateSyntaxFunction toolSyntax = 0);
    MStatus deregisterContextCommand(const MString& name);
    MStatus deregisterContextCommand(const MString& name, const MString& toolName);
    MStatus registerNode(const MString& name, const MTypeId& id, MCreatorFunction creator, MInitializeFunction init,
                         MPxNode::Type type = MPxNode::kDependNode, const MString* classification = 0);
    MStatus deregisterNode(const MTypeId& id);
    // A transform and the transformation matrix its createTransformationMatrix makes by default.
    MStatus registerTransform(const MString& typeName, const MTypeId& typeId, MCreatorFunction creatorFunction, MInitializeFunction initFunction,
                              MCreateXformMatrixFunction xformCreatorFunction, const MTypeId& xformId, const MString* classification = 0);
    // Deprecated in the reference since 2019: the matrix creator as a plain creator.
    MStatus registerTransform(const MString& typeName, const MTypeId& typeId, MCreatorFunction creatorFunction, MInitializeFunction initFunction,
                              MCreatorFunction xformCreatorFunction, const MTypeId& xformId, const MString* classification = 0);
    MTypeId matrixTypeIdFromXformId(const MTypeId& xformTypeId, MStatus* ReturnStatus = 0);
    MStatus registerShape(const MString& typeName, const MTypeId& typeId, MCreatorFunction creatorFunction, MInitializeFunction initFunction,
                          const MString* classification = 0);
    // A shape and the object that would draw it in the reference's legacy viewport, which is kept and never called.
    // The reference is retiring this overload for the one above.
    MStatus registerShape(const MString& name, const MTypeId& id, MCreatorFunction creator, MInitializeFunction init, MCreatorFunction uiCreator,
                          const MString* classification = 0);
    // Obsolete in the reference: an IK solver is registered as a node (MPxNode::kIkSolverNode). These fail.
    MStatus registerIkSolver(const MString& ikSolverName, MCreatorFunction creatorFunction);
    MStatus deregisterIkSolver(const MString& ikSolverName);
    MStatus registerData(const MString& name, const MTypeId& id, MCreatorFunction creator, MPxData::Type type = MPxData::kData);
    MStatus deregisterData(const MTypeId& id);
    MStatus registerConstraintCommand(const MString& name, MCreatorFunction creator);
    MStatus deregisterConstraintCommand(const MString& name);
    // Evaluator kinds the host does not run: the kit records the registration so a plug-in's startup code is the same.
    MStatus registerEvaluator(const MString& name, unsigned int priority, MCustomEvaluatorCreatorFunction creator);
    MStatus registerEvaluator(const MString& name, unsigned int priority, MCreatorFunction creator);
    MStatus deregisterEvaluator(const MString& name);
    MStatus registerTopologyEvaluator(const MString& name, unsigned int priority, MTopologyEvaluatorCreatorFunction creator);
    MStatus registerTopologyEvaluator(const MString& name, unsigned int priority, MCreatorFunction creator);
    MStatus deregisterTopologyEvaluator(const MString& name);
    MStatus registerDevice(const MString& name, MCreatorFunction creator);
    MStatus deregisterDevice(const MString& name);
    MStatus registerFileTranslator(const MString& name, const char* pixmap, MCreatorFunction creator, const char* optionsScript = 0,
                                   const char* defaultOptions = 0, bool requiresFullMel = false,
                                   MString dataStorageLocation = MFnPlugin::kDefaultDataLocation);
    MStatus deregisterFileTranslator(const MString& name);
    MStatus registerURIFileResolver(const MString& name, const MString& scheme, MCreatorFunction creator);
    MStatus deregisterURIFileResolver(const MString& name);
    MStatus registerCacheFormat(const MString& name, MCreatorFunction creator);
    MStatus deregisterCacheFormat(const MString& name);
    MStatus registerDragAndDropBehavior(const MString& name, MCreatorFunction creator);
    MStatus deregisterDragAndDropBehavior(const MString& name);
    MStatus registerImageFile(const MString& name, MCreatorFunction creator, const MStringArray& extensions,
                              ImageFilePriority priority = kImageFilePriorityDefault);
    MStatus deregisterImageFile(const MString& name);
    // A pass definition is kept for the plug-in; the host owns the actual render passes.
    MStatus registerRenderPassImpl(const MString& id, MRenderPassDef* passDef, MCreatorFunction creator, bool overload = false);
    MStatus deregisterRenderPassImpl(const MString& id);
    MStatus registerAttributePatternFactory(const MString& type, MCreatorFunction creator);
    MStatus deregisterAttributePatternFactory(const MString& type);
    MStatus registerAnimCurveInterpolator(const MString& type, int typeId, MCreatorFunction creator, int flags = 0);
    MStatus deregisterAnimCurveInterpolator(const MString& type);
    MStatus registerDisplayFilter(const MString& name, const MString& label, const MString& classification);
    MStatus deregisterDisplayFilter(const MString& name);
    MStatus registerRenderer(const MString& name, MCreatorFunction creator);
    MStatus deregisterRenderer(const MString& name);
    MStringArray addMenuItem(const MString& item, const MString& parent, const MString& command, const MString& params,
                             bool needOptionBox = false, const MString* optBoxFunction = 0, MStatus* status = 0,
                             const MString* extraParams = 0);
    MStringArray addMenuItem(const MString& item, const MString& label, const MString& parent, const MString& command,
                             const MString& params, bool needOptionBox = false, const MString* optBoxFunction = 0,
                             MStatus* status = 0, const MString* extraParams = 0);
    MStatus removeMenuItem(MStringArray& names);
    MStatus registerMaterialInfo(const MString& type, MMaterialInfoFactoryFnPtr factory);
    MStatus unregisterMaterialInfo(const MString& type);
    MStatus registerBakeEngine(const MString& type, MBakeEngineCreatorFnPtr factory);
    MStatus unregisterBakeEngine(const MString& type);
    // The callable information a plug-in's scripted registration carries; it is held, not interpreted.
    void setCallableInfo(MPluginCallableInfo* info);
    MPluginCallableInfo* getCallableInfo();
    static void setRegisteringCallableScript();
    static bool registeringCallableScript();
    MStatus registerUI(const MString& createProc, const MString& deleteProc, const MString& createBatchProc = "",
                       const MString& deleteBatchProc = "");
    MStatus registerUI(PyObject* createProc, PyObject* deleteProc, PyObject* createBatchProc = 0, PyObject* deleteBatchProc = 0);
    MStatus registerUIStrings(MInitializeFunction proc, const MString& stringResourceFile);
    static MObject findPlugin(const MString& name);
    static bool isNodeRegistered(const MString& type);
    static const char* className() { return "MFnPlugin"; }
};

// A command built from an action class, a fixed command name and a syntax class. The action class gives doIt; the syntax
// class gives a static newSyntax().
template <class ActionClass, const char* CommandName, class CommandSyntax>
class MTemplateAction : public MPxCommand {
public:
    MTemplateAction() {}
    MStatus doIt(const MArgList& args) override {
        ActionClass action;
        return action.doIt(args);
    }
    static void* creator() { return new MTemplateAction<ActionClass, CommandName, CommandSyntax>(); }
    static MStatus registerCommand(MObject obj) {
        MFnPlugin plugin(obj);
        return plugin.registerCommand(MString(CommandName), creator, &CommandSyntax::newSyntax);
    }
    static MStatus deregisterCommand(MObject obj) {
        MFnPlugin plugin(obj);
        return plugin.deregisterCommand(MString(CommandName));
    }
};

// The same command, marked undoable so the host keeps its undo and redo steps.
template <class CommandClass, const char* CommandName, class CommandSyntax>
class MTemplateCommand : public MTemplateAction<CommandClass, CommandName, CommandSyntax> {
public:
    bool isUndoable() const override { return true; }
};

// The syntax a create-node template command registers: an optional node name and the usual edit/query switches.
class MTemplateCreateNodeCommand_newSyntax {
public:
    static MSyntax newSyntax() {
        MSyntax syntax;
        syntax.addFlag("-n", "-name", MSyntax::kString);
        syntax.setObjectType(MSyntax::kStringObjects, 0);
        syntax.enableQuery(true);
        syntax.enableEdit(true);
        return syntax;
    }
};

// A command that makes one node of NodeName, removes it on undo and makes it again on redo.
template <class CommandClass, const char* CommandName, class NodeName>
class MTemplateCreateNodeCommand
    : public MTemplateCommand<CommandClass, CommandName, MTemplateCreateNodeCommand_newSyntax> {
public:
    MStatus doIt(const MArgList& args) override {
        MStatus status;
        name_ = args.length() > 0 ? args.asString(0, &status) : MString();
        if (!status) name_ = MString();
        return create();
    }
    MStatus redoIt() override { return create(); }
    MStatus undoIt() override {
        if (node_.isNull()) return MS::kFailure;
        MDGModifier modifier;
        MStatus status = modifier.deleteNode(node_);
        if (status) node_ = MObject();
        return status;
    }

private:
    MStatus create() {
        MDGModifier modifier;
        MStatus status;
        MObject made = modifier.createNode(MString(NodeName::className()), &status);
        if (!status) return status;
        if (name_.length() > 0 && !(status = modifier.renameNode(made, name_))) return status;
        node_ = made;
        return MS::kSuccess;
    }
    MObject node_;
    MString name_;
};

#endif
