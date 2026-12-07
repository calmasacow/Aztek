// Aztek plug-in kit: attribute and data function sets.
#include "internal.h"

#include <algorithm>
#include <cmath>
#include <ostream>

using namespace az;

// ---------------------------------------------------------------------------------------------------------------------
// MFnBase

MFn::MFn() {}
MFnBase::MFnBase() {}
MFnBase::~MFnBase() {}
MFn::Type MFnBase::type() const { return MFn::kBase; }
bool MFnBase::hasObj(MFn::Type t) const { return obj_.hasFn(t); }
bool MFnBase::hasObj(const MObject& o) const { return !o.isNull(); }
MObject MFnBase::object(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kFailure) : MStatus(MS::kSuccess);
    return obj_;
}
const char* MFnBase::typeString(MFn::Type t) {
    switch (t) {
    case MFn::kInvalid: return "invalid";
    case MFn::kBase: return "base";
    case MFn::kNamedObject: return "namedObject";
    case MFn::kDependencyNode: return "dependencyNode";
    case MFn::kDagNode: return "dagNode";
    case MFn::kTransform: return "transform";
    case MFn::kJoint: return "joint";
    case MFn::kMesh: return "mesh";
    case MFn::kNurbsCurve: return "nurbsCurve";
    case MFn::kNurbsSurface: return "nurbsSurface";
    case MFn::kShape: return "shape";
    case MFn::kPlugin: return "plugin";
    default: return "unknown";
    }
}
bool MFnBase::isValid(MFn::Type t) { return t != MFn::kInvalid; }
MStatus MFnBase::setObject(const MObject& o) {
    obj_ = o;
    return MS::kSuccess;
}

// ---------------------------------------------------------------------------------------------------------------------
// Data

static MObject newData(MFn::Type t) {
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = t;
    return MObject(d);
}

static ObjectData* dataOf(const MObject& o, MFn::Type t) {
    const std::shared_ptr<ObjectData>& d = o.azData();
    return d && d->type == t ? d.get() : 0;
}

MFnNumericData::MFnNumericData() {}
MFnNumericData::MFnNumericData(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = dataOf(o, MFn::kNumericData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFn::Type MFnNumericData::type() const { return MFn::kNumericData; }
MObject MFnNumericData::create(Type t, MStatus* st) {
    obj_ = newData(MFn::kNumericData);
    ObjectData* d = obj_.azData().get();
    d->numericType = t;
    d->nums.assign(t == k4Double ? 4 : (t == k2Short || t == k2Long || t == k2Float || t == k2Double) ? 2 : (t == k3Short || t == k3Long || t == k3Float || t == k3Double) ? 3 : 1, 0.0);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MFnNumericData::Type MFnNumericData::numericType(MStatus* st) {
    ObjectData* d = dataOf(obj_, MFn::kNumericData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (Type)d->numericType : kInvalid;
}

template <typename T>
static MStatus getN(const MObject& o, T* out[], int n) {
    ObjectData* d = dataOf(o, MFn::kNumericData);
    if (!d) return MS::kInvalidParameter;
    for (int i = 0; i < n; ++i) *out[i] = (T)(i < (int)d->nums.size() ? d->nums[i] : 0.0);
    return MS::kSuccess;
}
static MStatus setN(const MObject& o, const double* v, int n) {
    ObjectData* d = dataOf(o, MFn::kNumericData);
    if (!d) return MS::kInvalidParameter;
    d->nums.assign(v, v + n);
    return MS::kSuccess;
}

MStatus MFnNumericData::getData(int& a, int& b) { int* o[] = {&a, &b}; return getN(obj_, o, 2); }
MStatus MFnNumericData::getData(int& a, int& b, int& c) { int* o[] = {&a, &b, &c}; return getN(obj_, o, 3); }
MStatus MFnNumericData::getData(float& a, float& b) { float* o[] = {&a, &b}; return getN(obj_, o, 2); }
MStatus MFnNumericData::getData(float& a, float& b, float& c) { float* o[] = {&a, &b, &c}; return getN(obj_, o, 3); }
MStatus MFnNumericData::getData(double& a, double& b) { double* o[] = {&a, &b}; return getN(obj_, o, 2); }
MStatus MFnNumericData::getData(double& a, double& b, double& c) { double* o[] = {&a, &b, &c}; return getN(obj_, o, 3); }
MStatus MFnNumericData::getData(double& a, double& b, double& c, double& e) { double* o[] = {&a, &b, &c, &e}; return getN(obj_, o, 4); }
MStatus MFnNumericData::setData(int a, int b) { double v[] = {(double)a, (double)b}; return setN(obj_, v, 2); }
MStatus MFnNumericData::setData(int a, int b, int c) { double v[] = {(double)a, (double)b, (double)c}; return setN(obj_, v, 3); }
MStatus MFnNumericData::setData(float a, float b) { double v[] = {a, b}; return setN(obj_, v, 2); }
MStatus MFnNumericData::setData(float a, float b, float c) { double v[] = {a, b, c}; return setN(obj_, v, 3); }
MStatus MFnNumericData::setData(double a, double b) { double v[] = {a, b}; return setN(obj_, v, 2); }
MStatus MFnNumericData::setData(double a, double b, double c) { double v[] = {a, b, c}; return setN(obj_, v, 3); }
MStatus MFnNumericData::setData(double a, double b, double c, double e) { double v[] = {a, b, c, e}; return setN(obj_, v, 4); }
MStatus MFnNumericData::getData2Short(short& a, short& b) { short* o[] = {&a, &b}; return getN(obj_, o, 2); }
MStatus MFnNumericData::getData2Int(int& a, int& b) { return getData(a, b); }
MStatus MFnNumericData::getData2Float(float& a, float& b) { return getData(a, b); }
MStatus MFnNumericData::getData2Double(double& a, double& b) { return getData(a, b); }
MStatus MFnNumericData::getData3Short(short& a, short& b, short& c) { short* o[] = {&a, &b, &c}; return getN(obj_, o, 3); }
MStatus MFnNumericData::getData3Int(int& a, int& b, int& c) { return getData(a, b, c); }
MStatus MFnNumericData::getData3Float(float& a, float& b, float& c) { return getData(a, b, c); }
MStatus MFnNumericData::getData3Double(double& a, double& b, double& c) { return getData(a, b, c); }
MStatus MFnNumericData::getData4Double(double& a, double& b, double& c, double& d) { return getData(a, b, c, d); }
MStatus MFnNumericData::setData2Short(short a, short b) { double v[] = {(double)a, (double)b}; return setN(obj_, v, 2); }
MStatus MFnNumericData::setData2Int(int a, int b) { return setData(a, b); }
MStatus MFnNumericData::setData2Float(float a, float b) { return setData(a, b); }
MStatus MFnNumericData::setData2Double(double a, double b) { return setData(a, b); }
MStatus MFnNumericData::setData3Short(short a, short b, short c) { double v[] = {(double)a, (double)b, (double)c}; return setN(obj_, v, 3); }
MStatus MFnNumericData::setData3Int(int a, int b, int c) { return setData(a, b, c); }
MStatus MFnNumericData::setData3Float(float a, float b, float c) { return setData(a, b, c); }
MStatus MFnNumericData::setData3Double(double a, double b, double c) { return setData(a, b, c); }
MStatus MFnNumericData::setData4Double(double a, double b, double c, double d) { return setData(a, b, c, d); }

MFnMatrixData::MFnMatrixData() {}
MFnMatrixData::~MFnMatrixData() {}
MObject MFnMatrixData::create(const MTransformationMatrix& m, MStatus* st) {
    MObject object = create(m.asMatrix(), st);
    if (ObjectData* d = obj_.azData().get()) d->numericType = 1;
    return object;
}
MStatus MFnMatrixData::set(const MTransformationMatrix& m) { return set(m.asMatrix()); }
MFnMatrixData::MFnMatrixData(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = dataOf(o, MFn::kMatrixData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFn::Type MFnMatrixData::type() const { return MFn::kMatrixData; }
MObject MFnMatrixData::create(const MMatrix& m, MStatus* st) {
    obj_ = newData(MFn::kMatrixData);
    set(m);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnMatrixData::create(MStatus* st) { return create(MMatrix(), st); }
const MMatrix& MFnMatrixData::matrix(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kMatrixData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    cache_.setToIdentity();
    if (d && d->nums.size() == 16)
        for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) cache_.matrix[r][c] = d->nums[r * 4 + c];
    return cache_;
}
MStatus MFnMatrixData::set(const MMatrix& m) {
    ObjectData* d = dataOf(obj_, MFn::kMatrixData);
    if (!d) return MS::kInvalidParameter;
    d->nums.resize(16);
    for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) d->nums[r * 4 + c] = m[r][c];
    return MS::kSuccess;
}
bool MFnMatrixData::isTransformation(MStatus* st) const { ObjectData* d = dataOf(obj_, MFn::kMatrixData); if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter); return d && d->numericType != 0; }
MTransformationMatrix MFnMatrixData::transformation(MStatus* st) const { return MTransformationMatrix(matrix(st)); }

MFnStringData::MFnStringData() {}
MFnStringData::MFnStringData(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = dataOf(o, MFn::kStringData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFn::Type MFnStringData::type() const { return MFn::kStringData; }
MObject MFnStringData::create(const MString& s, MStatus* st) {
    obj_ = newData(MFn::kStringData);
    obj_.azData()->str = s.asChar();
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnStringData::create(MStatus* st) { return create(MString(), st); }
MString MFnStringData::string(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kStringData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? MString(d->str) : MString();
}
MStatus MFnStringData::set(const MString& s) {
    ObjectData* d = dataOf(obj_, MFn::kStringData);
    if (!d) return MS::kInvalidParameter;
    d->str = s.asChar();
    return MS::kSuccess;
}

// Array data: numbers in nums (a point's four, a vector's three), strings in strs.

#define AZ_ARRAY_DATA_COMMON(Fn, Kind)                                                                                   \
    Fn::Fn() {}                                                                                                          \
    Fn::Fn(const MObject& o, MStatus* st) {                                                                              \
        obj_ = o;                                                                                                        \
        if (st) *st = dataOf(o, Kind) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);                          \
    }                                                                                                                    \
    MFn::Type Fn::type() const { return Kind; }

AZ_ARRAY_DATA_COMMON(MFnDoubleArrayData, MFn::kDoubleArrayData)
MFnDoubleArrayData::~MFnDoubleArrayData() {}
MStatus MFnDoubleArrayData::set(double element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kDoubleArrayData);
    if (!d || index >= d->nums.size()) return MS::kFailure;
    d->nums[index] = element;
    return MS::kSuccess;
}
double& MFnDoubleArrayData::operator[](unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kDoubleArrayData);
    proxy_ = (d && index < d->nums.size()) ? d->nums[index] : 0.0;
    return proxy_;
}
MObject MFnDoubleArrayData::create(const MDoubleArray& v, MStatus* st) {
    obj_ = newData(MFn::kDoubleArrayData);
    set(v);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnDoubleArrayData::create(MStatus* st) { return create(MDoubleArray(), st); }
MDoubleArray MFnDoubleArrayData::array(MStatus* st) {
    MDoubleArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kDoubleArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
unsigned int MFnDoubleArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kDoubleArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->nums.size() : 0;
}
double MFnDoubleArrayData::operator[](unsigned int i) const {
    ObjectData* d = dataOf(obj_, MFn::kDoubleArrayData);
    return d && i < d->nums.size() ? d->nums[i] : 0.0;
}
MStatus MFnDoubleArrayData::set(const MDoubleArray& v) {
    ObjectData* d = dataOf(obj_, MFn::kDoubleArrayData);
    if (!d) return MS::kInvalidParameter;
    d->nums.clear();
    for (unsigned int i = 0; i < v.length(); ++i) d->nums.push_back(v[i]);
    return MS::kSuccess;
}
MStatus MFnDoubleArrayData::copyTo(MDoubleArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kDoubleArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->nums.size(); ++i) out.append(d->nums[i]);
    return MS::kSuccess;
}

AZ_ARRAY_DATA_COMMON(MFnFloatArrayData, MFn::kFloatArrayData)
MObject MFnFloatArrayData::create(const MFloatArray& v, MStatus* st) {
    obj_ = newData(MFn::kFloatArrayData);
    set(v);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnFloatArrayData::create(MStatus* st) { return create(MFloatArray(), st); }
MFloatArray MFnFloatArrayData::array(MStatus* st) {
    MFloatArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kFloatArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
unsigned int MFnFloatArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kFloatArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->nums.size() : 0;
}
float MFnFloatArrayData::operator[](unsigned int i) const {
    ObjectData* d = dataOf(obj_, MFn::kFloatArrayData);
    return d && i < d->nums.size() ? (float)d->nums[i] : 0.0f;
}
float& MFnFloatArrayData::operator[](unsigned int i) {
    azValue_ = (*static_cast<const MFnFloatArrayData*>(this))[i];
    return azValue_;
}
const char* MFnFloatArrayData::className() { return "MFnFloatArrayData"; }
MStatus MFnFloatArrayData::set(float element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kFloatArrayData);
    if (!d || index >= d->nums.size()) return MS::kInvalidParameter;
    d->nums[index] = element;
    return MS::kSuccess;
}
MStatus MFnFloatArrayData::set(const MFloatArray& v) {
    ObjectData* d = dataOf(obj_, MFn::kFloatArrayData);
    if (!d) return MS::kInvalidParameter;
    d->nums.clear();
    for (unsigned int i = 0; i < v.length(); ++i) d->nums.push_back(v[i]);
    return MS::kSuccess;
}
MStatus MFnFloatArrayData::copyTo(MFloatArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kFloatArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->nums.size(); ++i) out.append((float)d->nums[i]);
    return MS::kSuccess;
}

AZ_ARRAY_DATA_COMMON(MFnIntArrayData, MFn::kIntArrayData)
MObject MFnIntArrayData::create(const MIntArray& v, MStatus* st) {
    obj_ = newData(MFn::kIntArrayData);
    set(v);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnIntArrayData::create(MStatus* st) { return create(MIntArray(), st); }
MIntArray MFnIntArrayData::array(MStatus* st) {
    MIntArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kIntArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
unsigned int MFnIntArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kIntArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->nums.size() : 0;
}
int MFnIntArrayData::operator[](unsigned int i) const {
    ObjectData* d = dataOf(obj_, MFn::kIntArrayData);
    return d && i < d->nums.size() ? (int)d->nums[i] : 0;
}
int& MFnIntArrayData::operator[](unsigned int i) {
    azValue_ = (*static_cast<const MFnIntArrayData*>(this))[i];
    return azValue_;
}
const char* MFnIntArrayData::className() { return "MFnIntArrayData"; }
MStatus MFnIntArrayData::set(const MIntArray& v) {
    ObjectData* d = dataOf(obj_, MFn::kIntArrayData);
    if (!d) return MS::kInvalidParameter;
    d->nums.clear();
    for (unsigned int i = 0; i < v.length(); ++i) d->nums.push_back(v[i]);
    return MS::kSuccess;
}
MStatus MFnIntArrayData::copyTo(MIntArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kIntArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->nums.size(); ++i) out.append((int)d->nums[i]);
    return MS::kSuccess;
}

AZ_ARRAY_DATA_COMMON(MFnStringArrayData, MFn::kStringArrayData)
MObject MFnStringArrayData::create(const MStringArray& v, MStatus* st) {
    obj_ = newData(MFn::kStringArrayData);
    set(v);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnStringArrayData::create(MStatus* st) { return create(MStringArray(), st); }
MStringArray MFnStringArrayData::array(MStatus* st) {
    MStringArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kStringArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
unsigned int MFnStringArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kStringArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->strs.size() : 0;
}
MStatus MFnStringArrayData::set(const MStringArray& v) {
    ObjectData* d = dataOf(obj_, MFn::kStringArrayData);
    if (!d) return MS::kInvalidParameter;
    d->strs.clear();
    for (unsigned int i = 0; i < v.length(); ++i) d->strs.push_back(v[i].asChar());
    return MS::kSuccess;
}
MStatus MFnStringArrayData::set(const MString& element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kStringArrayData);
    if (!d || index >= d->strs.size()) return MS::kInvalidParameter;
    d->strs[index] = element.asChar();
    return MS::kSuccess;
}
MString& MFnStringArrayData::operator[](unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kStringArrayData);
    azCache_ = (d && index < d->strs.size()) ? MString(d->strs[index]) : MString();
    return azCache_;
}
const MString& MFnStringArrayData::operator[](unsigned int index) const {
    ObjectData* d = dataOf(obj_, MFn::kStringArrayData);
    azCache_ = (d && index < d->strs.size()) ? MString(d->strs[index]) : MString();
    return azCache_;
}
MStatus MFnStringArrayData::copyTo(MStringArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kStringArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->strs.size(); ++i) out.append(MString(d->strs[i]));
    return MS::kSuccess;
}

AZ_ARRAY_DATA_COMMON(MFnPointArrayData, MFn::kPointArrayData)
MObject MFnPointArrayData::create(const MPointArray& v, MStatus* st) {
    obj_ = newData(MFn::kPointArrayData);
    set(v);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnPointArrayData::create(MStatus* st) { return create(MPointArray(), st); }
MPointArray MFnPointArrayData::array(MStatus* st) {
    MPointArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kPointArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
unsigned int MFnPointArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kPointArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)(d->nums.size() / 4) : 0;
}
MStatus MFnPointArrayData::set(const MPointArray& v) {
    ObjectData* d = dataOf(obj_, MFn::kPointArrayData);
    if (!d) return MS::kInvalidParameter;
    d->nums.clear();
    for (unsigned int i = 0; i < v.length(); ++i) {
        d->nums.push_back(v[i].x);
        d->nums.push_back(v[i].y);
        d->nums.push_back(v[i].z);
        d->nums.push_back(v[i].w);
    }
    return MS::kSuccess;
}
MFnPointArrayData::~MFnPointArrayData() {}
MStatus MFnPointArrayData::set(MPoint& element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kPointArrayData);
    if (!d || index * 4 + 3 >= d->nums.size()) return MS::kInvalidParameter;
    d->nums[index * 4] = element.x;
    d->nums[index * 4 + 1] = element.y;
    d->nums[index * 4 + 2] = element.z;
    d->nums[index * 4 + 3] = element.w;
    return MS::kSuccess;
}
MPoint& MFnPointArrayData::operator[](unsigned int index) {
    static thread_local MPoint value;
    ObjectData* d = dataOf(obj_, MFn::kPointArrayData);
    if (d && index * 4 + 3 < d->nums.size())
        value = MPoint(d->nums[index * 4], d->nums[index * 4 + 1], d->nums[index * 4 + 2], d->nums[index * 4 + 3]);
    else
        value = MPoint();
    return value;
}
const MPoint& MFnPointArrayData::operator[](unsigned int index) const {
    return const_cast<MFnPointArrayData*>(this)->operator[](index);
}
MStatus MFnPointArrayData::copyTo(MPointArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kPointArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i + 3 < d->nums.size(); i += 4) out.append(MPoint(d->nums[i], d->nums[i + 1], d->nums[i + 2], d->nums[i + 3]));
    return MS::kSuccess;
}

AZ_ARRAY_DATA_COMMON(MFnVectorArrayData, MFn::kVectorArrayData)
MFnVectorArrayData::~MFnVectorArrayData() {}
MStatus MFnVectorArrayData::set(const MVector& element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kVectorArrayData);
    if (!d || index * 3 + 2 >= d->nums.size()) return MS::kFailure;
    d->nums[index * 3] = element.x;
    d->nums[index * 3 + 1] = element.y;
    d->nums[index * 3 + 2] = element.z;
    return MS::kSuccess;
}
const MVector& MFnVectorArrayData::operator[](unsigned int index) const {
    ObjectData* d = dataOf(obj_, MFn::kVectorArrayData);
    proxy_ = (d && index * 3 + 2 < d->nums.size())
        ? MVector(d->nums[index * 3], d->nums[index * 3 + 1], d->nums[index * 3 + 2]) : MVector();
    return proxy_;
}
MVector& MFnVectorArrayData::operator[](unsigned int index) {
    return const_cast<MVector&>(static_cast<const MFnVectorArrayData&>(*this)[index]);
}
MObject MFnVectorArrayData::create(const MVectorArray& v, MStatus* st) {
    obj_ = newData(MFn::kVectorArrayData);
    set(v);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnVectorArrayData::create(MStatus* st) { return create(MVectorArray(), st); }
MVectorArray MFnVectorArrayData::array(MStatus* st) {
    MVectorArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kVectorArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
unsigned int MFnVectorArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kVectorArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)(d->nums.size() / 3) : 0;
}
MStatus MFnVectorArrayData::set(const MVectorArray& v) {
    ObjectData* d = dataOf(obj_, MFn::kVectorArrayData);
    if (!d) return MS::kInvalidParameter;
    d->nums.clear();
    for (unsigned int i = 0; i < v.length(); ++i) {
        d->nums.push_back(v[i].x);
        d->nums.push_back(v[i].y);
        d->nums.push_back(v[i].z);
    }
    return MS::kSuccess;
}
MStatus MFnVectorArrayData::copyTo(MVectorArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kVectorArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i + 2 < d->nums.size(); i += 3) out.append(MVector(d->nums[i], d->nums[i + 1], d->nums[i + 2]));
    return MS::kSuccess;
}

// Unsigned integer, 64-bit integer, matrix and float-vector arrays. Each keeps its own typed vector so no value loses
// bits on the way in or out.

#define AZ_SIMPLE_ARRAY_CTORS(Fn, Kind)                                                                                  \
    Fn::Fn() : proxy_() {}                                                                                               \
    Fn::Fn(MObject& o, MStatus* st) : Fn(static_cast<const MObject&>(o), st) {}                                          \
    Fn::Fn(const MObject& o, MStatus* st) {                                                                              \
        obj_ = o;                                                                                                        \
        if (st) *st = dataOf(o, Kind) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);                          \
    }                                                                                                                    \
    Fn::~Fn() {}                                                                                                         \
    MFn::Type Fn::type() const { return Kind; }

AZ_SIMPLE_ARRAY_CTORS(MFnUintArrayData, MFn::kUintArrayData)
unsigned int MFnUintArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kUintArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->uints.size() : 0;
}
unsigned int MFnUintArrayData::operator[](unsigned int i) const {
    ObjectData* d = dataOf(obj_, MFn::kUintArrayData);
    return d && i < d->uints.size() ? d->uints[i] : 0;
}
unsigned int& MFnUintArrayData::operator[](unsigned int i) {
    static unsigned int fallback = 0;
    ObjectData* d = dataOf(obj_, MFn::kUintArrayData);
    if (!d || i >= d->uints.size()) {
        fallback = 0;
        return fallback;
    }
    return d->uints[i];
}
MStatus MFnUintArrayData::set(unsigned int element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kUintArrayData);
    if (!d || index >= d->uints.size()) return MS::kInvalidParameter;
    d->uints[index] = element;
    return MS::kSuccess;
}
MStatus MFnUintArrayData::copyTo(MUintArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kUintArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->uints.size(); ++i) out.append(d->uints[i]);
    return MS::kSuccess;
}
MStatus MFnUintArrayData::set(const MUintArray& values) {
    ObjectData* d = dataOf(obj_, MFn::kUintArrayData);
    if (!d) return MS::kInvalidParameter;
    d->uints.clear();
    for (unsigned int i = 0; i < values.length(); ++i) d->uints.push_back(values[i]);
    return MS::kSuccess;
}
MUintArray MFnUintArrayData::array(MStatus* st) {
    MUintArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kUintArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
MObject MFnUintArrayData::create(const MUintArray& values, MStatus* st) {
    obj_ = newData(MFn::kUintArrayData);
    set(values);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnUintArrayData::create(MStatus* st) { return create(MUintArray(), st); }

AZ_SIMPLE_ARRAY_CTORS(MFnUInt64ArrayData, MFn::kUInt64ArrayData)
unsigned int MFnUInt64ArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kUInt64ArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->uints64.size() : 0;
}
MUint64 MFnUInt64ArrayData::operator[](unsigned int i) const {
    ObjectData* d = dataOf(obj_, MFn::kUInt64ArrayData);
    return d && i < d->uints64.size() ? d->uints64[i] : 0;
}
MUint64& MFnUInt64ArrayData::operator[](unsigned int i) {
    static MUint64 fallback = 0;
    ObjectData* d = dataOf(obj_, MFn::kUInt64ArrayData);
    if (!d || i >= d->uints64.size()) {
        fallback = 0;
        return fallback;
    }
    return d->uints64[i];
}
MStatus MFnUInt64ArrayData::set(MUint64 element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kUInt64ArrayData);
    if (!d || index >= d->uints64.size()) return MS::kInvalidParameter;
    d->uints64[index] = element;
    return MS::kSuccess;
}
MStatus MFnUInt64ArrayData::copyTo(MUint64Array& out) const {
    ObjectData* d = dataOf(obj_, MFn::kUInt64ArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->uints64.size(); ++i) out.append(d->uints64[i]);
    return MS::kSuccess;
}
MStatus MFnUInt64ArrayData::set(const MUint64Array& values) {
    ObjectData* d = dataOf(obj_, MFn::kUInt64ArrayData);
    if (!d) return MS::kInvalidParameter;
    d->uints64.clear();
    for (unsigned int i = 0; i < values.length(); ++i) d->uints64.push_back(values[i]);
    return MS::kSuccess;
}
MUint64Array MFnUInt64ArrayData::array(MStatus* st) {
    MUint64Array out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kUInt64ArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
MObject MFnUInt64ArrayData::create(const MUint64Array& values, MStatus* st) {
    obj_ = newData(MFn::kUInt64ArrayData);
    set(values);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnUInt64ArrayData::create(MStatus* st) { return create(MUint64Array(), st); }

AZ_SIMPLE_ARRAY_CTORS(MFnMatrixArrayData, MFn::kMatrixArrayData)
unsigned int MFnMatrixArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kMatrixArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->matrices.size() : 0;
}
const MMatrix& MFnMatrixArrayData::operator[](unsigned int i) const {
    static MMatrix fallback;
    ObjectData* d = dataOf(obj_, MFn::kMatrixArrayData);
    if (!d || i >= d->matrices.size()) {
        fallback.setToIdentity();
        return fallback;
    }
    return d->matrices[i];
}
MMatrix& MFnMatrixArrayData::operator[](unsigned int i) {
    static MMatrix fallback;
    ObjectData* d = dataOf(obj_, MFn::kMatrixArrayData);
    if (!d || i >= d->matrices.size()) {
        fallback.setToIdentity();
        return fallback;
    }
    return d->matrices[i];
}
MStatus MFnMatrixArrayData::set(MMatrix& element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kMatrixArrayData);
    if (!d || index >= d->matrices.size()) return MS::kInvalidParameter;
    d->matrices[index] = element;
    return MS::kSuccess;
}
MStatus MFnMatrixArrayData::copyTo(MMatrixArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kMatrixArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->matrices.size(); ++i) out.append(d->matrices[i]);
    return MS::kSuccess;
}
MStatus MFnMatrixArrayData::set(const MMatrixArray& values) {
    ObjectData* d = dataOf(obj_, MFn::kMatrixArrayData);
    if (!d) return MS::kInvalidParameter;
    d->matrices.clear();
    for (unsigned int i = 0; i < values.length(); ++i) d->matrices.push_back(values[i]);
    return MS::kSuccess;
}
MMatrixArray MFnMatrixArrayData::array(MStatus* st) {
    MMatrixArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kMatrixArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
MObject MFnMatrixArrayData::create(const MMatrixArray& values, MStatus* st) {
    obj_ = newData(MFn::kMatrixArrayData);
    set(values);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnMatrixArrayData::create(MStatus* st) { return create(MMatrixArray(), st); }

AZ_SIMPLE_ARRAY_CTORS(MFnFloatVectorArrayData, MFn::kFloatVectorArrayData)
unsigned int MFnFloatVectorArrayData::length(MStatus* st) const {
    ObjectData* d = dataOf(obj_, MFn::kFloatVectorArrayData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d ? (unsigned int)d->fvectors.size() : 0;
}
const MFloatVector& MFnFloatVectorArrayData::operator[](unsigned int i) const {
    static MFloatVector fallback;
    ObjectData* d = dataOf(obj_, MFn::kFloatVectorArrayData);
    if (!d || i >= d->fvectors.size()) {
        fallback = MFloatVector();
        return fallback;
    }
    return d->fvectors[i];
}
MFloatVector& MFnFloatVectorArrayData::operator[](unsigned int i) {
    static MFloatVector fallback;
    ObjectData* d = dataOf(obj_, MFn::kFloatVectorArrayData);
    if (!d || i >= d->fvectors.size()) {
        fallback = MFloatVector();
        return fallback;
    }
    return d->fvectors[i];
}
MStatus MFnFloatVectorArrayData::set(MFloatVector& element, unsigned int index) {
    ObjectData* d = dataOf(obj_, MFn::kFloatVectorArrayData);
    if (!d || index >= d->fvectors.size()) return MS::kInvalidParameter;
    d->fvectors[index] = element;
    return MS::kSuccess;
}
MStatus MFnFloatVectorArrayData::copyTo(MFloatVectorArray& out) const {
    ObjectData* d = dataOf(obj_, MFn::kFloatVectorArrayData);
    out.clear();
    if (!d) return MS::kInvalidParameter;
    for (size_t i = 0; i < d->fvectors.size(); ++i) out.append(d->fvectors[i]);
    return MS::kSuccess;
}
MStatus MFnFloatVectorArrayData::set(const MFloatVectorArray& values) {
    ObjectData* d = dataOf(obj_, MFn::kFloatVectorArrayData);
    if (!d) return MS::kInvalidParameter;
    d->fvectors.clear();
    for (unsigned int i = 0; i < values.length(); ++i) d->fvectors.push_back(values[i]);
    return MS::kSuccess;
}
MFloatVectorArray MFnFloatVectorArrayData::array(MStatus* st) {
    MFloatVectorArray out;
    copyTo(out);
    if (st) *st = dataOf(obj_, MFn::kFloatVectorArrayData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return out;
}
MObject MFnFloatVectorArrayData::create(const MFloatVectorArray& values, MStatus* st) {
    obj_ = newData(MFn::kFloatVectorArrayData);
    set(values);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnFloatVectorArrayData::create(MStatus* st) { return create(MFloatVectorArray(), st); }
// ---------------------------------------------------------------------------------------------------------------------
// Array attribute and component list data

static ObjectData* dynArrayData(const MObject& o, MStatus* st) {
    ObjectData* d = dataOf(o, MFn::kDynArrayAttrsData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d;
}

static ObjectData* componentListData(const MObject& o, MStatus* st) {
    ObjectData* d = dataOf(o, MFn::kComponentListData);
    if (st) *st = d ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return d;
}

MFnArrayAttrsData::MFnArrayAttrsData() {}
MFnArrayAttrsData::MFnArrayAttrsData(MObject& o, MStatus* st) { obj_ = o; dynArrayData(o, st); }
MFnArrayAttrsData::MFnArrayAttrsData(const MObject& o, MStatus* st) { obj_ = o; dynArrayData(o, st); }
MFnArrayAttrsData::~MFnArrayAttrsData() {}
MFn::Type MFnArrayAttrsData::type() const { return MFn::kDynArrayAttrsData; }
bool MFnArrayAttrsData::azAttached(MStatus* st) const { return dynArrayData(obj_, st) != 0; }
MStatus MFnArrayAttrsData::clear() {
    if (!azAttached(0)) return MS::kFailure;
    obj_.azData()->arrayAttrs.clear();
    return MS::kSuccess;
}
unsigned int MFnArrayAttrsData::count() const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    return d && d->type == MFn::kDynArrayAttrsData ? (unsigned int)d->arrayAttrs.size() : 0;
}
MStringArray MFnArrayAttrsData::list(MStatus* st) const {
    MStringArray out;
    if (!azAttached(st)) return out;
    const std::map<std::string, ArrayAttrValue>& values = obj_.azData()->arrayAttrs;
    for (std::map<std::string, ArrayAttrValue>::const_iterator it = values.begin(); it != values.end(); ++it)
        out.append(MString(it->first));
    return out;
}
bool MFnArrayAttrsData::checkArrayExist(const MString attrName, MFnArrayAttrsData::Type& arrayType, MStatus* st) {
    if (!azAttached(st)) {
        arrayType = kInvalid;
        return false;
    }
    const std::map<std::string, ArrayAttrValue>& values = obj_.azData()->arrayAttrs;
    std::map<std::string, ArrayAttrValue>::const_iterator it = values.find(attrName.str());
    if (it == values.end()) {
        arrayType = kInvalid;
        return false;
    }
    arrayType = (MFnArrayAttrsData::Type)it->second.kind;
    return true;
}
MVectorArray MFnArrayAttrsData::vectorArray(const MString attrName, MStatus* st) {
    MVectorArray out;
    if (!azAttached(st)) return out;
    ArrayAttrValue& value = obj_.azData()->arrayAttrs[attrName.str()];
    if (value.kind == 0) value.kind = kVectorArray;
    if (value.kind != kVectorArray) return out;
    for (size_t i = 0; i < value.vectors.size(); ++i) out.append(value.vectors[i]);
    return out;
}
MDoubleArray MFnArrayAttrsData::doubleArray(const MString attrName, MStatus* st) {
    MDoubleArray out;
    if (!azAttached(st)) return out;
    ArrayAttrValue& value = obj_.azData()->arrayAttrs[attrName.str()];
    if (value.kind == 0) value.kind = kDoubleArray;
    if (value.kind != kDoubleArray) return out;
    for (size_t i = 0; i < value.doubles.size(); ++i) out.append(value.doubles[i]);
    return out;
}
MIntArray MFnArrayAttrsData::intArray(const MString attrName, MStatus* st) {
    MIntArray out;
    if (!azAttached(st)) return out;
    ArrayAttrValue& value = obj_.azData()->arrayAttrs[attrName.str()];
    if (value.kind == 0) value.kind = kIntArray;
    if (value.kind != kIntArray) return out;
    for (size_t i = 0; i < value.ints.size(); ++i) out.append(value.ints[i]);
    return out;
}
MStringArray MFnArrayAttrsData::stringArray(const MString attrName, MStatus* st) {
    MStringArray out;
    if (!azAttached(st)) return out;
    ArrayAttrValue& value = obj_.azData()->arrayAttrs[attrName.str()];
    if (value.kind == 0) value.kind = kStringArray;
    if (value.kind != kStringArray) return out;
    for (size_t i = 0; i < value.strings.size(); ++i) out.append(MString(value.strings[i]));
    return out;
}
MObject MFnArrayAttrsData::create(MStatus* st) {
    obj_ = newData(MFn::kDynArrayAttrsData);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MVectorArray MFnArrayAttrsData::getVectorData(const MString attrName, MStatus* st) { return vectorArray(attrName, st); }
MDoubleArray MFnArrayAttrsData::getDoubleData(const MString attrName, MStatus* st) { return doubleArray(attrName, st); }
MIntArray MFnArrayAttrsData::getIntData(const MString attrName, MStatus* st) { return intArray(attrName, st); }
MStringArray MFnArrayAttrsData::getStringData(const MString attrName, MStatus* st) { return stringArray(attrName, st); }
const char* MFnArrayAttrsData::className() { return "MFnArrayAttrsData"; }

MFnComponentListData::MFnComponentListData() {}
MFnComponentListData::MFnComponentListData(MObject& o, MStatus* st) { obj_ = o; componentListData(o, st); }
MFnComponentListData::MFnComponentListData(const MObject& o, MStatus* st) { obj_ = o; componentListData(o, st); }
MFnComponentListData::~MFnComponentListData() {}
MFn::Type MFnComponentListData::type() const { return MFn::kComponentListData; }
bool MFnComponentListData::azAttached(MStatus* st) const { return componentListData(obj_, st) != 0; }
unsigned int MFnComponentListData::length(MStatus* st) const {
    if (!azAttached(st)) return 0;
    return (unsigned int)obj_.azData()->components.size();
}
bool MFnComponentListData::has(const MObject& o, MStatus* st) const {
    if (!azAttached(st)) return false;
    const std::vector<MObject>& items = obj_.azData()->components;
    for (size_t i = 0; i < items.size(); ++i)
        if (items[i] == o) return true;
    return false;
}
MObject MFnComponentListData::operator[](unsigned int index) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d || d->type != MFn::kComponentListData || index >= d->components.size()) return MObject();
    return d->components[index];
}
MStatus MFnComponentListData::add(MObject& o) {
    if (!azAttached(0) || o.isNull() || !o.hasFn(MFn::kComponent)) return MS::kFailure;
    obj_.azData()->components.push_back(o);
    return MS::kSuccess;
}
MStatus MFnComponentListData::remove(const MObject& o) {
    if (!azAttached(0)) return MS::kFailure;
    std::vector<MObject>& items = obj_.azData()->components;
    for (std::vector<MObject>::iterator it = items.begin(); it != items.end(); ++it) {
        if (*it == o) {
            items.erase(it);
            return MS::kSuccess;
        }
    }
    return MS::kFailure;
}
MStatus MFnComponentListData::remove(unsigned int index) {
    if (!azAttached(0)) return MS::kFailure;
    std::vector<MObject>& items = obj_.azData()->components;
    if (index >= items.size()) return MS::kFailure;
    items.erase(items.begin() + index);
    return MS::kSuccess;
}
MStatus MFnComponentListData::clear() {
    if (!azAttached(0)) return MS::kFailure;
    obj_.azData()->components.clear();
    return MS::kSuccess;
}
MObject MFnComponentListData::create(MStatus* st) {
    obj_ = newData(MFn::kComponentListData);
    if (st) *st = MS::kSuccess;
    return obj_;
}
const char* MFnComponentListData::className() { return "MFnComponentListData"; }

MFnData::MFnData() {}
MFnData::MFnData(MObject& object, MStatus* status) : MFnBase() {
    obj_ = object;
    if (status) *status = object.isNull() ? MS::kInvalidParameter : MS::kSuccess;
}
MFnData::MFnData(const MObject& object, MStatus* status) : MFnBase() {
    obj_ = object;
    if (status) *status = object.isNull() ? MS::kInvalidParameter : MS::kSuccess;
}
MFnData::~MFnData() {}
MFn::Type MFnData::type() const { return MFn::kData; }

MFnGeometryData::MFnGeometryData() {}
MFnGeometryData::MFnGeometryData(MObject& o, MStatus* st) { obj_ = o; if (st) *st = o.hasFn(MFn::kGeometryData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter); }
MFnGeometryData::MFnGeometryData(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = o.hasFn(MFn::kGeometryData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}

namespace {

std::shared_ptr<ObjectData> geomDataOf(const MObject& o) {
    return o.azData();
}

int subsetOf(const MObject& component) {
    const std::shared_ptr<ObjectData>& d = component.azData();
    if (!d) return MFnGeometryData::kInvalidGroup;
    if (d->complete) return MFnGeometryData::kCompleteGroup;
    if (d->ids.empty() && d->ids2.empty() && d->str.empty()) return MFnGeometryData::kEmptyGroup;
    return MFnGeometryData::kPartialGroup;
}

int categoryOf(MFn::Type type) {
    switch (type) {
    case MFn::kMeshVertComponent: return MFnGeometryData::kVerts;
    case MFn::kMeshEdgeComponent: return MFnGeometryData::kEdges;
    case MFn::kMeshPolygonComponent: return MFnGeometryData::kFaces;
    default: return MFnGeometryData::kAuto;
    }
}

}  // namespace

MMatrix MFnGeometryData::matrix(MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return MMatrix(); }
    if (st) *st = MS::kSuccess;
    if (!d->hasGeomMatrix) return MMatrix();
    MMatrix m;
    for (int r = 0; r < 4; ++r)
        for (int c = 0; c < 4; ++c) m[r][c] = d->geomMatrix[(size_t)(r * 4 + c)];
    return m;
}
MStatus MFnGeometryData::setMatrix(const MMatrix& m) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    d->geomMatrix.resize(16);
    for (int r = 0; r < 4; ++r)
        for (int c = 0; c < 4; ++c) d->geomMatrix[(size_t)(r * 4 + c)] = m[r][c];
    d->hasGeomMatrix = true;
    return MS::kSuccess;
}
MStatus MFnGeometryData::getMatrix(MMatrix& m) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    m = matrix();
    return MS::kSuccess;
}
bool MFnGeometryData::isIdentity(MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return false; }
    if (st) *st = MS::kSuccess;
    if (!d->hasGeomMatrix) return true;
    return matrix().isEquivalent(MMatrix::identity, 1e-12);
}
bool MFnGeometryData::matrixIsIdentity(MStatus* st) const { return isIdentity(st); }
bool MFnGeometryData::matrixIsNotIdentity(MStatus* st) const {
    const bool identity = isIdentity(st);
    return st && !*st ? false : !identity;
}

bool MFnGeometryData::hasObjectGroup(unsigned int id, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return false; }
    if (st) *st = MS::kSuccess;
    return d->objectGroups.count(id) != 0;
}
MStatus MFnGeometryData::addObjectGroup(unsigned int id) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    if (d->objectGroups.count(id)) return MS::kFailure;
    d->objectGroups[id] = GeomObjectGroup();
    return MS::kSuccess;
}
MStatus MFnGeometryData::removeObjectGroup(unsigned int id) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    return d->objectGroups.erase(id) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MFnGeometryData::changeObjectGroupId(unsigned int oldId, unsigned int newId) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    std::map<unsigned int, GeomObjectGroup>::iterator it = d->objectGroups.find(oldId);
    if (it == d->objectGroups.end() || d->objectGroups.count(newId)) return MS::kFailure;
    GeomObjectGroup group = it->second;
    d->objectGroups.erase(it);
    d->objectGroups[newId] = group;
    return MS::kSuccess;
}
unsigned int MFnGeometryData::objectGroupCount(MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return 0; }
    if (st) *st = MS::kSuccess;
    return (unsigned int)d->objectGroups.size();
}
unsigned int MFnGeometryData::objectGroup(unsigned int index, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return 0; }
    unsigned int i = 0;
    for (std::map<unsigned int, GeomObjectGroup>::const_iterator it = d->objectGroups.begin(); it != d->objectGroups.end(); ++it, ++i)
        if (i == index) { if (st) *st = MS::kSuccess; return it->first; }
    if (st) *st = MS::kInvalidParameter;
    return 0;
}
MFn::Type MFnGeometryData::objectGroupType(unsigned int id, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return MFn::kInvalid; }
    std::map<unsigned int, GeomObjectGroup>::const_iterator it = d->objectGroups.find(id);
    if (it == d->objectGroups.end()) { if (st) *st = MS::kInvalidParameter; return MFn::kInvalid; }
    if (st) *st = MS::kSuccess;
    return it->second.type;
}
MObject MFnGeometryData::objectGroupComponent(unsigned int id, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return MObject(); }
    std::map<unsigned int, GeomObjectGroup>::const_iterator it = d->objectGroups.find(id);
    if (it == d->objectGroups.end()) { if (st) *st = MS::kInvalidParameter; return MObject(); }
    if (st) *st = MS::kSuccess;
    return it->second.component;
}
MStatus MFnGeometryData::setObjectGroupComponent(unsigned int id, MObject& component) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    std::map<unsigned int, GeomObjectGroup>::iterator it = d->objectGroups.find(id);
    if (it == d->objectGroups.end()) return MS::kFailure;
    it->second.component = component;
    it->second.type = component.isNull() ? MFn::kInvalid : component.apiType();
    it->second.subsetState = subsetOf(component);
    return MS::kSuccess;
}
MStatus MFnGeometryData::addObjectGroupComponent(unsigned int id, MObject& component) {
    return setObjectGroupComponent(id, component);
}
MStatus MFnGeometryData::removeObjectGroupComponent(unsigned int id, MObject& component) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    std::map<unsigned int, GeomObjectGroup>::iterator it = d->objectGroups.find(id);
    if (it == d->objectGroups.end()) return MS::kFailure;
    it->second.component = MObject();
    it->second.type = MFn::kInvalid;
    it->second.subsetState = kEmptyGroup;
    component = MObject();
    return MS::kSuccess;
}
MFnGeometryData::SubsetState MFnGeometryData::objectGroupSubsetState(unsigned int id, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return kInvalidGroup; }
    std::map<unsigned int, GeomObjectGroup>::const_iterator it = d->objectGroups.find(id);
    if (it == d->objectGroups.end()) { if (st) *st = MS::kInvalidParameter; return kInvalidGroup; }
    if (st) *st = MS::kSuccess;
    return (SubsetState)it->second.subsetState;
}
MStatus MFnGeometryData::copyObjectGroups(MObject& inGeom) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    const std::shared_ptr<ObjectData>& other = inGeom.azData();
    if (!d || !other) return MS::kInvalidParameter;
    d->objectGroups = other->objectGroups;
    return MS::kSuccess;
}

MStatus MFnGeometryData::componentTags(MStringArray& keys) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    for (std::map<std::string, GeomComponentTag>::const_iterator it = d->componentTags.begin(); it != d->componentTags.end(); ++it)
        keys.append(MString(it->first.c_str()));
    return MS::kSuccess;
}
bool MFnGeometryData::hasComponentTag(const MString& key, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return false; }
    if (st) *st = MS::kSuccess;
    return d->componentTags.count(key.asChar()) != 0;
}
MStatus MFnGeometryData::addComponentTag(const MString& key) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    if (key.length() == 0) return MS::kInvalidParameter;
    d->componentTags[key.asChar()] = GeomComponentTag();
    return MS::kSuccess;
}
MStatus MFnGeometryData::removeComponentTag(const MString& key) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    return d->componentTags.erase(key.asChar()) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MFnGeometryData::renameComponentTag(const MString& key, const MString& newKey) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    std::map<std::string, GeomComponentTag>::iterator it = d->componentTags.find(key.asChar());
    if (it == d->componentTags.end() || d->componentTags.count(newKey.asChar())) return MS::kFailure;
    GeomComponentTag tag = it->second;
    d->componentTags.erase(it);
    d->componentTags[newKey.asChar()] = tag;
    return MS::kSuccess;
}
MObject MFnGeometryData::componentTagContents(const MString& key, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return MObject(); }
    std::map<std::string, GeomComponentTag>::const_iterator it = d->componentTags.find(key.asChar());
    if (it == d->componentTags.end()) { if (st) *st = MS::kInvalidParameter; return MObject(); }
    if (st) *st = MS::kSuccess;
    return it->second.contents;
}
MStatus MFnGeometryData::setComponentTagContents(const MString& key, MObject& contents) {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) return MS::kInvalidParameter;
    std::map<std::string, GeomComponentTag>::iterator it = d->componentTags.find(key.asChar());
    if (it == d->componentTags.end()) return MS::kFailure;
    it->second.contents = contents;
    it->second.type = contents.isNull() ? MFn::kInvalid : contents.apiType();
    it->second.category = categoryOf(it->second.type);
    it->second.subsetState = subsetOf(contents);
    return MS::kSuccess;
}
MFn::Type MFnGeometryData::componentTagType(const MString& key, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return MFn::kInvalid; }
    std::map<std::string, GeomComponentTag>::const_iterator it = d->componentTags.find(key.asChar());
    if (it == d->componentTags.end()) { if (st) *st = MS::kInvalidParameter; return MFn::kInvalid; }
    if (st) *st = MS::kSuccess;
    return it->second.type;
}
MFnGeometryData::ComponentTagCategory MFnGeometryData::componentTagCategory(const MString& key, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return kUnsupported; }
    std::map<std::string, GeomComponentTag>::const_iterator it = d->componentTags.find(key.asChar());
    if (it == d->componentTags.end()) { if (st) *st = MS::kInvalidParameter; return kUnsupported; }
    if (st) *st = MS::kSuccess;
    return (ComponentTagCategory)it->second.category;
}
MFnGeometryData::SubsetState MFnGeometryData::componentTagExpressionSubsetState(const MString& expression, ComponentTagCategory category,
                                                                               MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return kInvalidGroup; }
    const std::string text = expression.asChar();
    if (text.empty()) { if (st) *st = MS::kSuccess; return kEmptyGroup; }
    if (category == kNull) { if (st) *st = MS::kSuccess; return kEmptyGroup; }
    std::map<std::string, GeomComponentTag>::const_iterator it = d->componentTags.find(text);
    if (it != d->componentTags.end()) {
        if (st) *st = MS::kSuccess;
        return (SubsetState)it->second.subsetState;
    }
    if (st) *st = MS::kSuccess;
    return kPartialGroup;
}
MObject MFnGeometryData::resolveComponentTagExpression(const MString& expression, ComponentTagCategory category, MStatus* st) const {
    const std::shared_ptr<ObjectData>& d = obj_.azData();
    if (!d) { if (st) *st = MS::kInvalidParameter; return MObject(); }
    if (expression.length() == 0) { if (st) *st = MS::kInvalidParameter; return MObject(); }
    (void)category;
    std::map<std::string, GeomComponentTag>::const_iterator it = d->componentTags.find(expression.asChar());
    if (st) *st = MS::kSuccess;
    return it == d->componentTags.end() ? MObject() : it->second.contents;
}

MFnMeshData::MFnMeshData() {}
MFnMeshData::MFnMeshData(const MObject& o, MStatus* st) : MFnGeometryData(o, st) {}
MFn::Type MFnMeshData::type() const { return MFn::kMeshData; }
MObject MFnMeshData::create(MStatus* st) {
    obj_ = newData(MFn::kMeshData);
    obj_.azData()->mesh = std::make_shared<MeshData>();
    if (st) *st = MS::kSuccess;
    return obj_;
}

MFnLatticeData::MFnLatticeData() {}
MFnLatticeData::MFnLatticeData(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = o.hasFn(MFn::kLatticeData) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnLatticeData::~MFnLatticeData() {}
MFn::Type MFnLatticeData::type() const { return MFn::kLatticeData; }
MObject MFnLatticeData::create(MStatus* st) {
    obj_ = newData(MFn::kLatticeData);
    if (st) *st = MS::kSuccess;
    return obj_;
}
MObject MFnLatticeData::lattice(MStatus* st) {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kFailure);
    return MObject();
}

struct MAttributePatternData {
    MString name;
    MString expression;
    std::vector<MObject> roots;
};

namespace {

struct AttributePatternTable {
    std::mutex lock;
    std::vector<MAttributePattern*> patterns;
};

AttributePatternTable& attributePatterns() {
    static AttributePatternTable table;
    return table;
}

}  // namespace

MAttributePattern::MAttributePattern() : registered_(false) {}
MAttributePattern::MAttributePattern(const MString& name) : registered_(false) {
    data_ = std::make_shared<MAttributePatternData>();
    data_->name = name;
    azRegister();
}
MAttributePattern::MAttributePattern(const MString& name, const MString& expression) : registered_(false) {
    data_ = std::make_shared<MAttributePatternData>();
    data_->name = name;
    data_->expression = expression;
    azRegister();
}
MAttributePattern::MAttributePattern(const MAttributePattern& rhs) : data_(rhs.data_), registered_(false) {}
MAttributePattern::~MAttributePattern() { azUnregister(); }
MAttributePattern& MAttributePattern::operator=(const MAttributePattern& rhs) {
    if (this == &rhs) return *this;
    azUnregister();
    data_ = rhs.data_;
    return *this;
}
void MAttributePattern::azRegister() {
    if (!data_ || data_->name.length() == 0) return;
    AttributePatternTable& table = attributePatterns();
    std::lock_guard<std::mutex> guard(table.lock);
    table.patterns.push_back(this);
    registered_ = true;
}
void MAttributePattern::azUnregister() {
    if (!registered_) return;
    AttributePatternTable& table = attributePatterns();
    std::lock_guard<std::mutex> guard(table.lock);
    for (std::vector<MAttributePattern*>::iterator it = table.patterns.begin(); it != table.patterns.end(); ++it) {
        if (*it == this) {
            table.patterns.erase(it);
            break;
        }
    }
    registered_ = false;
}
bool MAttributePattern::operator==(const MAttributePattern& rhs) const { return data_ == rhs.data_; }
MString MAttributePattern::name(MStatus* status) const {
    if (!data_ || data_->name.length() == 0) {
        if (status) *status = MS::kFailure;
        return MString();
    }
    if (status) *status = MS::kSuccess;
    return data_->name;
}
unsigned int MAttributePattern::rootAttrCount(MStatus* status) const {
    if (!data_) {
        if (status) *status = MS::kFailure;
        return 0;
    }
    if (status) *status = MS::kSuccess;
    return (unsigned int)data_->roots.size();
}
MObject MAttributePattern::rootAttr(unsigned int idx, MStatus* status) const {
    if (!data_) {
        if (status) *status = MS::kFailure;
        return MObject();
    }
    if (idx >= data_->roots.size()) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    if (status) *status = MS::kSuccess;
    return data_->roots[idx];
}
MStatus MAttributePattern::removeRootAttr(unsigned int idx) {
    if (!data_) return MS::kFailure;
    if (idx >= data_->roots.size()) return MS::kInvalidParameter;
    data_->roots.erase(data_->roots.begin() + idx);
    return MS::kSuccess;
}
MStatus MAttributePattern::removeRootAttr(const MObject& attr) {
    if (!data_) return MS::kFailure;
    for (std::vector<MObject>::iterator it = data_->roots.begin(); it != data_->roots.end(); ++it) {
        if (*it == attr) {
            data_->roots.erase(it);
            return MS::kSuccess;
        }
    }
    return MS::kInvalidParameter;
}
MStatus MAttributePattern::addRootAttr(const MObject& attr) {
    if (!data_) return MS::kFailure;
    if (attr.isNull()) return MS::kInvalidParameter;
    const std::shared_ptr<az::ObjectData>& d = attr.azData();
    if (!d || !d->attr || d->attr->parent) return MS::kInvalidParameter;
    for (size_t i = 0; i < data_->roots.size(); ++i)
        if (data_->roots[i] == attr) return MS::kInvalidParameter;
    data_->roots.push_back(attr);
    return MS::kSuccess;
}
MAttributePattern* MAttributePattern::findPattern(const MString& name) {
    AttributePatternTable& table = attributePatterns();
    std::lock_guard<std::mutex> guard(table.lock);
    for (size_t i = 0; i < table.patterns.size(); ++i) {
        MAttributePattern* pattern = table.patterns[i];
        MStatus status;
        if (pattern && pattern->name(&status) == name && status) return pattern;
    }
    return 0;
}
unsigned int MAttributePattern::attrPatternCount() {
    AttributePatternTable& table = attributePatterns();
    std::lock_guard<std::mutex> guard(table.lock);
    return (unsigned int)table.patterns.size();
}
MAttributePattern* MAttributePattern::attrPattern(unsigned int n) {
    AttributePatternTable& table = attributePatterns();
    std::lock_guard<std::mutex> guard(table.lock);
    return n < table.patterns.size() ? table.patterns[n] : 0;
}
MString MAttributePattern::expression() const { return data_ ? data_->expression : MString(); }
const char* MAttributePattern::className() { return "MAttributePattern"; }

MAttributePatternArray::MAttributePatternArray() : increment_(8) {}
MAttributePatternArray::MAttributePatternArray(const MAttributePatternArray& other) : values_(other.values_), increment_(other.increment_) {}
MAttributePatternArray::MAttributePatternArray(unsigned int size, const MAttributePattern& initial) : values_(size, initial), increment_(8) {}
MAttributePatternArray::~MAttributePatternArray() {}
const MAttributePattern& MAttributePatternArray::operator[](unsigned int index) const { return values_[index]; }
MAttributePattern& MAttributePatternArray::operator[](unsigned int index) { return values_[index]; }
MAttributePatternArray& MAttributePatternArray::operator=(const MAttributePatternArray& rhs) {
    values_ = rhs.values_;
    increment_ = rhs.increment_;
    return *this;
}
MStatus MAttributePatternArray::set(const MAttributePattern& element, unsigned int index) {
    if (index >= values_.size()) return MS::kFailure;
    values_[index] = element;
    return MS::kSuccess;
}
MStatus MAttributePatternArray::setLength(unsigned int length) { values_.resize(length); return MS::kSuccess; }
unsigned int MAttributePatternArray::length() const { return (unsigned int)values_.size(); }
MStatus MAttributePatternArray::remove(unsigned int index) {
    if (index >= values_.size()) return MS::kFailure;
    values_.erase(values_.begin() + index);
    return MS::kSuccess;
}
MStatus MAttributePatternArray::insert(const MAttributePattern& element, unsigned int index) {
    if (index > values_.size()) return MS::kFailure;
    values_.insert(values_.begin() + index, element);
    return MS::kSuccess;
}
MStatus MAttributePatternArray::append(const MAttributePattern& element) { values_.push_back(element); return MS::kSuccess; }
MStatus MAttributePatternArray::copy(const MAttributePatternArray& source) { values_ = source.values_; return MS::kSuccess; }
MStatus MAttributePatternArray::clear() { values_.clear(); return MS::kSuccess; }
void MAttributePatternArray::setSizeIncrement(unsigned int increment) { increment_ = increment; }
unsigned int MAttributePatternArray::sizeIncrement() const { return increment_; }
const char* MAttributePatternArray::className() { return "MAttributePatternArray"; }

std::ostream& operator<<(std::ostream& os, const MAttributePatternArray& array) {
    os << "[";
    for (unsigned int i = 0; i < array.length(); ++i) os << (i ? ", " : "") << array[i].name().asChar();
    return os << "]";
}

MAttributeIndex::MAttributeIndex()
    : type_(kInteger), hasValue_(false), hasLower_(false), hasUpper_(false), value_(0), lower_(0), upper_(0) {}
MAttributeIndex::MAttributeIndex(const MAttributeIndex& other)
    : type_(other.type_), hasValue_(other.hasValue_), hasLower_(other.hasLower_), hasUpper_(other.hasUpper_),
      value_(other.value_), lower_(other.lower_), upper_(other.upper_) {}
MAttributeIndex::MAttributeIndex(int value)
    : type_(kInteger), hasValue_(true), hasLower_(false), hasUpper_(false), value_(value), lower_(0), upper_(0) {}
MAttributeIndex::MAttributeIndex(double value)
    : type_(kFloat), hasValue_(true), hasLower_(false), hasUpper_(false), value_(value), lower_(0), upper_(0) {}
MAttributeIndex::~MAttributeIndex() {}
MAttributeIndex::MIndexType MAttributeIndex::type() const { return type_; }
bool MAttributeIndex::hasRange() const { return hasLower_ || hasUpper_; }
bool MAttributeIndex::hasValidRange() const { return hasLower_ && hasUpper_ && lower_ <= upper_; }
bool MAttributeIndex::hasLowerBound() const { return hasLower_; }
bool MAttributeIndex::hasUpperBound() const { return hasUpper_; }
MStatus MAttributeIndex::getLower(int& value) const {
    if (!hasLower_ || hasValue_ || (double)(int)lower_ != lower_) return MS::kFailure;
    value = (int)lower_;
    return MS::kSuccess;
}
MStatus MAttributeIndex::getLower(double& value) const {
    if (type_ != kFloat || !hasLower_ || hasValue_) return MS::kFailure;
    value = lower_;
    return MS::kSuccess;
}
MStatus MAttributeIndex::getUpper(int& value) const {
    if (!hasUpper_ || hasValue_ || (double)(int)upper_ != upper_) return MS::kFailure;
    value = (int)upper_;
    return MS::kSuccess;
}
MStatus MAttributeIndex::getUpper(double& value) const {
    if (type_ != kFloat || !hasUpper_ || hasValue_) return MS::kFailure;
    value = upper_;
    return MS::kSuccess;
}
bool MAttributeIndex::isBounded() const { return hasLower_ && hasUpper_; }
MStatus MAttributeIndex::getValue(int& value) const {
    if (type_ != kInteger || !hasValue_ || hasRange()) return MS::kFailure;
    value = (int)value_;
    return MS::kSuccess;
}
MStatus MAttributeIndex::getValue(double& value) const {
    if (type_ != kFloat || !hasValue_ || hasRange()) return MS::kFailure;
    value = value_;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setType(MIndexType type) {
    if (type != kInteger && type != kFloat) return MS::kInvalidParameter;
    type_ = type;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setValue(int value) {
    type_ = kInteger;
    hasValue_ = true;
    hasLower_ = hasUpper_ = false;
    value_ = value;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setValue(double value) {
    type_ = kFloat;
    hasValue_ = true;
    hasLower_ = hasUpper_ = false;
    value_ = value;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setLower(int value) {
    hasValue_ = false;
    hasLower_ = true;
    lower_ = value;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setLower(double value) {
    hasValue_ = false;
    hasLower_ = true;
    lower_ = value;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setUpper(int value) {
    hasValue_ = false;
    hasUpper_ = true;
    upper_ = value;
    return MS::kSuccess;
}
MStatus MAttributeIndex::setUpper(double value) {
    hasValue_ = false;
    hasUpper_ = true;
    upper_ = value;
    return MS::kSuccess;
}
MAttributeIndex& MAttributeIndex::operator=(const MAttributeIndex& other) {
    type_ = other.type_;
    hasValue_ = other.hasValue_;
    hasLower_ = other.hasLower_;
    hasUpper_ = other.hasUpper_;
    value_ = other.value_;
    lower_ = other.lower_;
    upper_ = other.upper_;
    return *this;
}
bool MAttributeIndex::operator==(const MAttributeIndex& other) const {
    return type_ == other.type_ && hasValue_ == other.hasValue_ && hasLower_ == other.hasLower_ &&
           hasUpper_ == other.hasUpper_ && value_ == other.value_ && lower_ == other.lower_ && upper_ == other.upper_;
}
bool MAttributeIndex::operator!=(const MAttributeIndex& other) const { return !(*this == other); }
const char* MAttributeIndex::className() { return "MAttributeIndex"; }

MAttributeSpec::MAttributeSpec() {}
MAttributeSpec::MAttributeSpec(const char* name) : name_(name ? name : "") {}
MAttributeSpec::MAttributeSpec(const MString& name) : name_(name) {}
MAttributeSpec::MAttributeSpec(const MAttributeSpec& other) : name_(other.name_), indices_(other.indices_) {}
MAttributeSpec::~MAttributeSpec() {}
const MString MAttributeSpec::name() const { return name_; }
int MAttributeSpec::dimensions() const { return (int)indices_.size(); }
void MAttributeSpec::setName(const MString& name) { name_ = name; }
void MAttributeSpec::setDimensions(int value) { if (value >= 0) indices_.resize((size_t)value); }
MAttributeSpec& MAttributeSpec::operator=(const MAttributeSpec& rhs) {
    name_ = rhs.name_;
    indices_ = rhs.indices_;
    return *this;
}
const MAttributeIndex MAttributeSpec::operator[](int index) const {
    if (index < 0 || index >= (int)indices_.size()) return MAttributeIndex();
    return indices_[(size_t)index];
}
MAttributeIndex MAttributeSpec::operator[](int index) {
    if (index < 0) index = 0;
    if (index >= (int)indices_.size()) indices_.resize((size_t)index + 1);
    return indices_[(size_t)index];
}
bool MAttributeSpec::operator==(const MAttributeSpec& other) const {
    return name_ == other.name_ && indices_ == other.indices_;
}
const char* MAttributeSpec::className() { return "MAttributeSpec"; }

MAttributeSpecArray::MAttributeSpecArray() : increment_(8) {}
MAttributeSpecArray::MAttributeSpecArray(const MAttributeSpecArray& other) : values_(other.values_), increment_(other.increment_) {}
MAttributeSpecArray::MAttributeSpecArray(unsigned int size, const MAttributeSpec& initial) : values_(size, initial), increment_(8) {}
MAttributeSpecArray::~MAttributeSpecArray() {}
MAttributeSpec MAttributeSpecArray::operator[](unsigned int index) const {
    return index < values_.size() ? values_[index] : MAttributeSpec();
}
MAttributeSpecArray& MAttributeSpecArray::operator=(const MAttributeSpecArray& other) {
    values_ = other.values_;
    increment_ = other.increment_;
    return *this;
}
MStatus MAttributeSpecArray::set(const MAttributeSpec& element, unsigned int index) {
    if (index >= values_.size()) return MS::kFailure;
    values_[index] = element;
    return MS::kSuccess;
}
MStatus MAttributeSpecArray::setLength(unsigned int length) { values_.resize(length); return MS::kSuccess; }
unsigned int MAttributeSpecArray::length() const { return (unsigned int)values_.size(); }
MStatus MAttributeSpecArray::remove(unsigned int index) {
    if (index >= values_.size()) return MS::kFailure;
    values_.erase(values_.begin() + index);
    return MS::kSuccess;
}
MStatus MAttributeSpecArray::insert(const MAttributeSpec& element, unsigned int index) {
    if (index > values_.size()) return MS::kFailure;
    values_.insert(values_.begin() + index, element);
    return MS::kSuccess;
}
MStatus MAttributeSpecArray::append(const MAttributeSpec& element) { values_.push_back(element); return MS::kSuccess; }
MStatus MAttributeSpecArray::copy(const MAttributeSpecArray& source) { values_ = source.values_; return MS::kSuccess; }
MStatus MAttributeSpecArray::clear() { values_.clear(); return MS::kSuccess; }
void MAttributeSpecArray::setSizeIncrement(unsigned int increment) { increment_ = increment; }
unsigned int MAttributeSpecArray::sizeIncrement() const { return increment_; }
const char* MAttributeSpecArray::className() { return "MAttributeSpecArray"; }

MPxAttributePatternFactory::MPxAttributePatternFactory() {}
MPxAttributePatternFactory::~MPxAttributePatternFactory() {}
const char* MPxAttributePatternFactory::className() { return "MPxAttributePatternFactory"; }

// ---------------------------------------------------------------------------------------------------------------------
// Attributes

MFnAttribute::MFnAttribute() {}
MFnAttribute::MFnAttribute(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = o.azData() && o.azData()->attr ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFn::Type MFnAttribute::type() const { return MFn::kAttribute; }

AttrSpec* MFnAttribute::azSpec(MStatus* st) const {
    AttrSpec* s = obj_.azData() ? obj_.azData()->attr.get() : 0;
    if (st) *st = s ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return s;
}

MObject MFnAttribute::azNew(MFn::Type fn, const MString& longName, const MString& shortName, const char* type, MStatus* st) {
    std::shared_ptr<AttrSpec> s = std::make_shared<AttrSpec>();
    s->fn = fn;
    s->name = longName.asChar();
    s->shortName = shortName.length() ? shortName.asChar() : longName.asChar();
    s->type = type;
    obj_ = attrObject(s);
    if (st) *st = s->name.empty() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return obj_;
}

#define AZ_GET(method, field)                                                                                          \
    bool MFnAttribute::method(MStatus* st) const {                                                                     \
        AttrSpec* s = azSpec(st);                                                                                      \
        return s ? s->field : false;                                                                                   \
    }
#define AZ_SET(method, field)                                                                                          \
    MStatus MFnAttribute::method(bool on) {                                                                            \
        MStatus st;                                                                                                    \
        AttrSpec* s = azSpec(&st);                                                                                     \
        if (s) s->field = on;                                                                                          \
        return st;                                                                                                     \
    }
AZ_GET(isReadable, readable)
AZ_GET(isWritable, writable)
AZ_GET(isConnectable, connectable)
AZ_GET(isStorable, storable)
AZ_GET(isCached, cached)
AZ_GET(isArray, array)
AZ_GET(isKeyable, keyable)
AZ_GET(isHidden, hidden)
AZ_GET(isChannelBoxFlagSet, channelBox)
AZ_GET(isUsedAsColor, color)
AZ_GET(usesArrayDataBuilder, builder)
AZ_GET(indexMatters, indexMattered)
AZ_GET(isIndeterminant, indeterminant)
AZ_GET(isRenderSource, renderSource)
AZ_GET(isExtension, extension)
AZ_GET(isWorldSpace, worldSpace)
AZ_GET(isAffectsWorldSpace, affectsWorldSpace)
AZ_GET(isUsedAsFilename, usedAsFilename)
AZ_GET(affectsAppearance, affectsAppearance)
AZ_GET(isProxyAttribute, proxy)
AZ_GET(isEnforcingUniqueName, enforcingUniqueName)
bool MFnAttribute::internal(MStatus* st) const {
    AttrSpec* s = azSpec(st);
    return s ? s->governing : false;
}
MFnAttribute::DisconnectBehavior MFnAttribute::disconnectBehavior(MStatus* st) const {
    AttrSpec* s = azSpec(st);
    return s ? (DisconnectBehavior)s->disconnectBehavior : kNothing;
}
AZ_SET(setReadable, readable)
AZ_SET(setWritable, writable)
AZ_SET(setConnectable, connectable)
AZ_SET(setStorable, storable)
AZ_SET(setCached, cached)
AZ_SET(setArray, array)
AZ_SET(setKeyable, keyable)
AZ_SET(setHidden, hidden)
AZ_SET(setChannelBox, channelBox)
AZ_SET(setUsedAsColor, color)
AZ_SET(setUsesArrayDataBuilder, builder)

bool MFnAttribute::isDynamic(MStatus* st) const { if (st) *st = MS::kSuccess; return false; }
MString MFnAttribute::name(MStatus* st) const { AttrSpec* s = azSpec(st); return s ? MString(s->name) : MString(); }
MString MFnAttribute::shortName(MStatus* st) const { AttrSpec* s = azSpec(st); return s ? MString(s->shortName) : MString(); }
MString MFnAttribute::niceNameOverride(MStatus* st) const { AttrSpec* s = azSpec(st); return s ? MString(s->nice) : MString(); }
MObject MFnAttribute::parent(MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (!s || !s->parent) return MObject();
    // The parent holds its children; find the shared pointer to it through a child's grandparent or the classes.
    for (size_t k = 0; k < nodeClasses().size(); ++k) {
        NodeClass* c = nodeClasses()[k];
        for (size_t i = 0; i < c->attrs.size(); ++i)
            if (c->attrs[i].get() == s->parent) return attrObject(c->attrs[i]);
    }
    return MObject();
}
MStatus MFnAttribute::setUsedAsFilename(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->usedAsFilename = on; return st; }
MStatus MFnAttribute::setIndexMatters(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->indexMattered = on; return st; }
MStatus MFnAttribute::setDisconnectBehavior(DisconnectBehavior b) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->disconnectBehavior = (int)b; return st; }
MStatus MFnAttribute::setAffectsAppearance(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->affectsAppearance = on; return st; }
MStatus MFnAttribute::setAffectsWorldSpace(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->affectsWorldSpace = on; return st; }
MStatus MFnAttribute::setWorldSpace(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->worldSpace = on; return st; }
MStatus MFnAttribute::setInternal(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->governing = on; return st; }
MStatus MFnAttribute::setRenderSource(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->renderSource = on; return st; }
MStatus MFnAttribute::setIndeterminant(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->indeterminant = on; return st; }
MStatus MFnAttribute::setProxyAttribute(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->proxy = on; return st; }
MStatus MFnAttribute::setEnforcingUniqueName(bool on) { MStatus st; AttrSpec* s = azSpec(&st); if (s) s->enforcingUniqueName = on; return st; }
MStatus MFnAttribute::setReadOnly(bool on) { return setWritable(!on); }
MStatus MFnAttribute::setNiceNameOverride(const MString& n) {
    MStatus st;
    AttrSpec* s = azSpec(&st);
    if (s) s->nice = n.asChar();
    return st;
}
MStatus MFnAttribute::addToCategory(const MString& category) {
    MStatus st;
    AttrSpec* s = azSpec(&st);
    if (!s) return st;
    const std::string name = category.asChar();
    if (std::find(s->categories.begin(), s->categories.end(), name) == s->categories.end()) s->categories.push_back(name);
    return MS::kSuccess;
}
MStatus MFnAttribute::removeFromCategory(const MString& category) {
    MStatus st;
    AttrSpec* s = azSpec(&st);
    if (!s) return st;
    const std::string name = category.asChar();
    std::vector<std::string>::iterator it = std::find(s->categories.begin(), s->categories.end(), name);
    if (it == s->categories.end()) return MS::kFailure;
    s->categories.erase(it);
    return MS::kSuccess;
}
bool MFnAttribute::hasCategory(const MString& category) const {
    AttrSpec* s = azSpec();
    if (!s) return false;
    const std::string name = category.asChar();
    return std::find(s->categories.begin(), s->categories.end(), name) != s->categories.end();
}
MStatus MFnAttribute::getCategories(MStringArray& out) const {
    out.clear();
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    for (size_t i = 0; i < s->categories.size(); ++i) out.append(MString(s->categories[i]));
    return MS::kSuccess;
}
MString MFnAttribute::pathName(bool useLongName, bool, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (!s) return MString();
    std::vector<std::string> parts;
    for (const AttrSpec* at = s; at; at = at->parent) parts.push_back(useLongName ? at->name : at->shortName);
    std::string out;
    for (size_t i = parts.size(); i > 0; --i) {
        if (!out.empty()) out += ".";
        out += parts[i - 1];
    }
    return MString(out);
}
MString MFnAttribute::getAddAttrCmd(bool useLongName, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (!s) return MString();
    const char* type = s->unit == "angle" ? "doubleAngle" : s->unit == "distance" ? "doubleLinear"
                     : s->unit == "time" ? "time" : s->type == "float" ? "double" : s->type.c_str();
    std::string cmd = "addAttr -ln \"" + s->name + "\" -sn \"" + s->shortName + "\"";
    if (useLongName) cmd += " -longName";
    if (s->array) cmd += " -multi";
    if (std::string(type) == "string" || std::string(type) == "mesh" || std::string(type) == "matrix" ||
        std::string(type) == "doubleArray" || std::string(type) == "floatArray" || std::string(type) == "intArray" ||
        std::string(type) == "pointArray" || std::string(type) == "vectorArray" || std::string(type) == "stringArray")
        cmd += std::string(" -dt \"") + type + "\"";
    else
        cmd += std::string(" -at \"") + type + "\"";
    return MString(cmd);
}
bool MFnAttribute::acceptsAttribute(const MFnAttribute& attr, MStatus* st) const {
    const AttrSpec* mine = azSpec(st);
    const AttrSpec* theirs = attr.obj_.azData() ? attr.obj_.azData()->attr.get() : 0;
    if (!mine || !theirs) return false;
    if (mine->dataType && mine->dataType == theirs->dataType) return true;
    if (mine->pluginType.size() && mine->pluginType == theirs->pluginType) return true;
    return mine->type == theirs->type && mine->numeric == theirs->numeric;
}
bool MFnAttribute::accepts(MFnData::Type type, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    return s && s->dataType == type;
}
bool MFnAttribute::accepts(const MTypeId& id, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (!s || s->pluginType.empty()) return false;
    PluginDataType* t = pluginDataTypeOfId(id);
    return t && t->name == s->pluginType;
}
MStatus MFnAttribute::setMin(double v) { MStatus st; AttrSpec* s = azSpec(&st); if (s) { s->hasMin = true; s->min = v; } return st; }
MStatus MFnAttribute::setMax(double v) { MStatus st; AttrSpec* s = azSpec(&st); if (s) { s->hasMax = true; s->max = v; } return st; }
MStatus MFnAttribute::setSoftMin(double v) { MStatus st; AttrSpec* s = azSpec(&st); if (s) { s->hasSoftMin = true; s->softMin = v; } return st; }
MStatus MFnAttribute::setSoftMax(double v) { MStatus st; AttrSpec* s = azSpec(&st); if (s) { s->hasSoftMax = true; s->softMax = v; } return st; }

// Numeric

MFnNumericAttribute::MFnNumericAttribute() {}
MFnNumericAttribute::MFnNumericAttribute(MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFnNumericAttribute::MFnNumericAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnNumericAttribute::type() const { return MFn::kNumericAttribute; }

static int componentsOf(MFnNumericData::Type t) {
    switch (t) {
    case MFnNumericData::k2Short:
    case MFnNumericData::k2Long:
    case MFnNumericData::k2Float:
    case MFnNumericData::k2Double: return 2;
    case MFnNumericData::k3Short:
    case MFnNumericData::k3Long:
    case MFnNumericData::k3Float:
    case MFnNumericData::k3Double: return 3;
    case MFnNumericData::k4Double: return 4;
    default: return 1;
    }
}

static const char* hostTypeOf(MFnNumericData::Type t) {
    switch (t) {
    case MFnNumericData::kBoolean: return "bool";
    case MFnNumericData::kByte:
    case MFnNumericData::kChar:
    case MFnNumericData::kShort:
    case MFnNumericData::kLong:
    case MFnNumericData::kInt64:
    case MFnNumericData::kAddr: return "int";
    case MFnNumericData::kFloat:
    case MFnNumericData::kDouble: return "float";
    default: return "vec3";
    }
}

MObject MFnNumericAttribute::create(const MString& ln, const MString& sn, MFnNumericData::Type t, double def, MStatus* st) {
    if (t == MFnNumericData::kInvalid || t == MFnNumericData::kLast || t == MFnNumericData::k4Double) {
        if (st) *st = fail(MStatus::kNotImplemented, std::string("numeric attribute ") + ln.asChar() + ": that type isn't available");
        obj_ = MObject();
        return obj_;
    }
    azNew(MFn::kNumericAttribute, ln, sn, hostTypeOf(t), st);
    AttrSpec* s = azSpec();
    s->numeric = t;
    s->components = componentsOf(t);
    s->def.assign(s->components, def);
    if (t == MFnNumericData::kAddr) s->hidden = true, s->storable = false;
    return obj_;
}

MObject MFnNumericAttribute::create(const MString& ln, const MString& sn, const MObject& c1, const MObject& c2, const MObject& c3, MStatus* st) {
    const MObject* kids[3] = {&c1, &c2, &c3};
    azNew(MFn::kNumericAttribute, ln, sn, "vec3", st);
    std::shared_ptr<AttrSpec> self = obj_.azData()->attr;
    self->components = c3.isNull() ? 2 : 3;
    self->numeric = self->components == 2 ? MFnNumericData::k2Double : MFnNumericData::k3Double;
    self->def.clear();
    for (int i = 0; i < self->components; ++i) {
        const std::shared_ptr<ObjectData>& d = kids[i]->azData();
        if (!d || !d->attr) {
            if (st) *st = fail(MStatus::kInvalidParameter, std::string(ln.asChar()) + ": a child is not an attribute");
            return obj_;
        }
        d->attr->parent = self.get();
        self->children.push_back(d->attr);
        self->def.push_back(d->attr->def.empty() ? 0.0 : d->attr->def[0]);
        if (!d->attr->unit.empty()) self->unit = d->attr->unit;
    }
    return obj_;
}

MObject MFnNumericAttribute::create(const MString& ln, const MString& sn, const MObject& c1, const MObject& c2, const MObject& c3,
                                    const MObject& c4, MStatus* st) {
    const MObject* kids[4] = {&c1, &c2, &c3, &c4};
    azNew(MFn::kNumericAttribute, ln, sn, "vec3", st);
    std::shared_ptr<AttrSpec> self = obj_.azData() ? obj_.azData()->attr : std::shared_ptr<AttrSpec>();
    if (!self) return obj_;
    self->components = 4;
    self->numeric = MFnNumericData::k4Double;
    self->def.clear();
    for (int i = 0; i < 4; ++i) {
        const std::shared_ptr<ObjectData>& d = kids[i]->azData();
        if (!d || !d->attr) {
            if (st) *st = fail(MStatus::kInvalidParameter, std::string(ln.asChar()) + ": a child is not an attribute");
            return obj_;
        }
        d->attr->parent = self.get();
        self->children.push_back(d->attr);
        self->def.push_back(d->attr->def.empty() ? 0.0 : d->attr->def[0]);
        if (!d->attr->unit.empty()) self->unit = d->attr->unit;
    }
    return obj_;
}

MObject MFnNumericAttribute::createPoint(const MString& ln, const MString& sn, MStatus* st) {
    create(ln, sn, MFnNumericData::k3Float, 0.0, st);
    azSpec()->point = true;
    return obj_;
}
MObject MFnNumericAttribute::child(unsigned int i, MStatus* st) const {
    std::shared_ptr<AttrSpec> self = obj_.azData() ? obj_.azData()->attr : std::shared_ptr<AttrSpec>();
    if (!self || self->components < 2 || (int)i >= self->components) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    if (self->children.empty()) {
        // Named as the reference names them: X Y Z for a point, R G B for a colour, 0 1 2 otherwise.
        const char* point[3] = {"X", "Y", "Z"};
        const char* color[3] = {"R", "G", "B"};
        const char* plain[3] = {"0", "1", "2"};
        const char** suffix = self->color ? color : self->point ? point : plain;
        for (int k = 0; k < self->components; ++k) {
            std::shared_ptr<AttrSpec> c = std::make_shared<AttrSpec>();
            c->fn = MFn::kNumericAttribute;
            c->name = self->name + suffix[k];
            c->shortName = self->shortName + suffix[k];
            c->type = "float";
            c->numeric = self->numeric == MFnNumericData::k3Float || self->numeric == MFnNumericData::k2Float ? MFnNumericData::kFloat : MFnNumericData::kDouble;
            c->def.assign(1, (size_t)k < self->def.size() ? self->def[k] : 0.0);
            c->parent = self.get();
            self->children.push_back(c);
        }
    }
    if (st) *st = MS::kSuccess;
    return attrObject(self->children[i]);
}
MObject MFnNumericAttribute::createColor(const MString& ln, const MString& sn, MStatus* st) {
    create(ln, sn, MFnNumericData::k3Float, 0.0, st);
    azSpec()->color = true;
    return obj_;
}
MObject MFnNumericAttribute::createAddr(const MString& ln, const MString& sn, void* defaultValue, MStatus* st) {
    MObject made = create(ln, sn, MFnNumericData::kAddr, 0.0, st);
    if (azSpec()) azSpec()->blind = defaultValue;
    return made;
}
MFnNumericData::Type MFnNumericAttribute::unitType(MStatus* st) const { AttrSpec* s = azSpec(st); return s ? (MFnNumericData::Type)s->numeric : MFnNumericData::kInvalid; }
MFnNumericData::Type MFnNumericAttribute::numericType(MStatus* st) const { return unitType(st); }

static MStatus setDef(AttrSpec* s, double a, double b, double c, int n) {
    if (!s) return MS::kInvalidParameter;
    double v[3] = {a, b, c};
    s->def.assign(v, v + (n > 3 ? 3 : n));
    if (n == 1 && s->components > 1) s->def.assign(s->components, a);
    return MS::kSuccess;
}
static double defOf(const AttrSpec* s, unsigned int i) { return s && i < s->def.size() ? s->def[i] : 0.0; }

MStatus MFnNumericAttribute::setDefault(bool v) { return setDef(azSpec(), v ? 1 : 0, 0, 0, 1); }
MStatus MFnNumericAttribute::setDefault(char v) { return setDef(azSpec(), v, 0, 0, 1); }
MStatus MFnNumericAttribute::setDefault(int v) { return setDef(azSpec(), v, 0, 0, 1); }
MStatus MFnNumericAttribute::setDefault(MInt64 v) { return setDef(azSpec(), (double)v, 0, 0, 1); }
MStatus MFnNumericAttribute::setDefault(float v) { return setDef(azSpec(), v, 0, 0, 1); }
MStatus MFnNumericAttribute::setDefault(double v) { return setDef(azSpec(), v, 0, 0, 1); }
MStatus MFnNumericAttribute::setDefault(void* v) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    s->blind = v;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::setDefault(int a, int b) { return setDef(azSpec(), a, b, 0, 2); }
MStatus MFnNumericAttribute::setDefault(int a, int b, int c) { return setDef(azSpec(), a, b, c, 3); }
MStatus MFnNumericAttribute::setDefault(float a, float b) { return setDef(azSpec(), a, b, 0, 2); }
MStatus MFnNumericAttribute::setDefault(float a, float b, float c) { return setDef(azSpec(), a, b, c, 3); }
MStatus MFnNumericAttribute::setDefault(double a, double b) { return setDef(azSpec(), a, b, 0, 2); }
MStatus MFnNumericAttribute::setDefault(double a, double b, double c) { return setDef(azSpec(), a, b, c, 3); }
MStatus MFnNumericAttribute::setDefault(double a, double b, double c, double d) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    double v[4] = {a, b, c, d};
    s->def.assign(v, v + 4);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(bool& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = defOf(s, 0) != 0; return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(char& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = (char)defOf(s, 0); return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(int& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = (int)defOf(s, 0); return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(MInt64& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = (MInt64)defOf(s, 0); return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(float& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = (float)defOf(s, 0); return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(double& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = defOf(s, 0); return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(void*& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = s->blind; return MS::kSuccess; }
MStatus MFnNumericAttribute::getDefault(int& a, int& b) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = (int)defOf(s, 0);
    b = (int)defOf(s, 1);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(int& a, int& b, int& c) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = (int)defOf(s, 0);
    b = (int)defOf(s, 1);
    c = (int)defOf(s, 2);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(float& a, float& b) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = (float)defOf(s, 0);
    b = (float)defOf(s, 1);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(float& a, float& b, float& c) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = (float)defOf(s, 0);
    b = (float)defOf(s, 1);
    c = (float)defOf(s, 2);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(double& a, double& b) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = defOf(s, 0);
    b = defOf(s, 1);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(double& a, double& b, double& c) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = defOf(s, 0);
    b = defOf(s, 1);
    c = defOf(s, 2);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getDefault(double& a, double& b, double& c, double& d) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    a = defOf(s, 0);
    b = defOf(s, 1);
    c = defOf(s, 2);
    d = defOf(s, 3);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::setMin(int v) { return MFnAttribute::setMin(v); }
MStatus MFnNumericAttribute::setMin(float v) { return MFnAttribute::setMin(v); }
MStatus MFnNumericAttribute::setMin(double v) { return MFnAttribute::setMin(v); }
static MStatus setMinParts(AttrSpec* s, const double* v, int n) {
    if (!s) return MS::kInvalidParameter;
    s->hasMin = true;
    s->min = v[0];
    s->mins.assign(v, v + n);
    return MS::kSuccess;
}
static MStatus setMaxParts(AttrSpec* s, const double* v, int n) {
    if (!s) return MS::kInvalidParameter;
    s->hasMax = true;
    s->max = v[0];
    s->maxs.assign(v, v + n);
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::setMin(double a, double b) { double v[2] = {a, b}; return setMinParts(azSpec(), v, 2); }
MStatus MFnNumericAttribute::setMin(double a, double b, double c) { double v[3] = {a, b, c}; return setMinParts(azSpec(), v, 3); }
MStatus MFnNumericAttribute::setMin(double a, double b, double c, double d) { double v[4] = {a, b, c, d}; return setMinParts(azSpec(), v, 4); }
MStatus MFnNumericAttribute::setMax(double a, double b) { double v[2] = {a, b}; return setMaxParts(azSpec(), v, 2); }
MStatus MFnNumericAttribute::setMax(double a, double b, double c) { double v[3] = {a, b, c}; return setMaxParts(azSpec(), v, 3); }
MStatus MFnNumericAttribute::setMax(double a, double b, double c, double d) { double v[4] = {a, b, c, d}; return setMaxParts(azSpec(), v, 4); }
MStatus MFnNumericAttribute::setMax(int v) { return MFnAttribute::setMax(v); }
MStatus MFnNumericAttribute::setMax(float v) { return MFnAttribute::setMax(v); }
MStatus MFnNumericAttribute::setMax(double v) { return MFnAttribute::setMax(v); }
MStatus MFnNumericAttribute::setSoftMin(double v) { return MFnAttribute::setSoftMin(v); }
MStatus MFnNumericAttribute::setSoftMax(double v) { return MFnAttribute::setSoftMax(v); }
bool MFnNumericAttribute::hasMin(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasMin; }
bool MFnNumericAttribute::hasMax(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasMax; }
bool MFnNumericAttribute::hasSoftMin(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasSoftMin; }
bool MFnNumericAttribute::hasSoftMax(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasSoftMax; }
MStatus MFnNumericAttribute::getMin(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasMin) return MS::kFailure; v = s->min; return MS::kSuccess; }
MStatus MFnNumericAttribute::getMin(double& a, double& b) const {
    AttrSpec* s = azSpec();
    if (!s || !s->hasMin) return MS::kFailure;
    a = s->mins.size() > 0 ? s->mins[0] : s->min;
    b = s->mins.size() > 1 ? s->mins[1] : s->min;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getMin(double& a, double& b, double& c) const {
    AttrSpec* s = azSpec();
    if (!s || !s->hasMin) return MS::kFailure;
    a = s->mins.size() > 0 ? s->mins[0] : s->min;
    b = s->mins.size() > 1 ? s->mins[1] : s->min;
    c = s->mins.size() > 2 ? s->mins[2] : s->min;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getMin(double& a, double& b, double& c, double& d) const {
    AttrSpec* s = azSpec();
    if (!s || !s->hasMin) return MS::kFailure;
    a = s->mins.size() > 0 ? s->mins[0] : s->min;
    b = s->mins.size() > 1 ? s->mins[1] : s->min;
    c = s->mins.size() > 2 ? s->mins[2] : s->min;
    d = s->mins.size() > 3 ? s->mins[3] : s->min;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getMax(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasMax) return MS::kFailure; v = s->max; return MS::kSuccess; }
MStatus MFnNumericAttribute::getMax(double& a, double& b) const {
    AttrSpec* s = azSpec();
    if (!s || !s->hasMax) return MS::kFailure;
    a = s->maxs.size() > 0 ? s->maxs[0] : s->max;
    b = s->maxs.size() > 1 ? s->maxs[1] : s->max;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getMax(double& a, double& b, double& c) const {
    AttrSpec* s = azSpec();
    if (!s || !s->hasMax) return MS::kFailure;
    a = s->maxs.size() > 0 ? s->maxs[0] : s->max;
    b = s->maxs.size() > 1 ? s->maxs[1] : s->max;
    c = s->maxs.size() > 2 ? s->maxs[2] : s->max;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getMax(double& a, double& b, double& c, double& d) const {
    AttrSpec* s = azSpec();
    if (!s || !s->hasMax) return MS::kFailure;
    a = s->maxs.size() > 0 ? s->maxs[0] : s->max;
    b = s->maxs.size() > 1 ? s->maxs[1] : s->max;
    c = s->maxs.size() > 2 ? s->maxs[2] : s->max;
    d = s->maxs.size() > 3 ? s->maxs[3] : s->max;
    return MS::kSuccess;
}
MStatus MFnNumericAttribute::getSoftMin(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasSoftMin) return MS::kFailure; v = s->softMin; return MS::kSuccess; }
MStatus MFnNumericAttribute::getSoftMax(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasSoftMax) return MS::kFailure; v = s->softMax; return MS::kSuccess; }

// Units. The host holds angles in radians, as the reference does inside, distances in centimetres and times in frames
// of the scene's rate. A data block reads and writes them as they are held.

MFnUnitAttribute::MFnUnitAttribute() {}
MFnUnitAttribute::MFnUnitAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnUnitAttribute::type() const { return MFn::kUnitAttribute; }
MObject MFnUnitAttribute::create(const MString& ln, const MString& sn, Type t, double def, MStatus* st) {
    azNew(t == kAngle ? MFn::kDoubleAngleAttribute : t == kDistance ? MFn::kDoubleLinearAttribute : MFn::kTimeAttribute, ln, sn, "float", st);
    AttrSpec* s = azSpec();
    s->unit = t == kAngle ? "angle" : t == kDistance ? "distance" : "time";
    s->numeric = MFnNumericData::kDouble;
    s->def.assign(1, def);
    return obj_;
}
MObject MFnUnitAttribute::create(const MString& ln, const MString& sn, const MAngle& d, MStatus* st) { return create(ln, sn, kAngle, d.asRadians(), st); }
MObject MFnUnitAttribute::create(const MString& ln, const MString& sn, const MDistance& d, MStatus* st) { return create(ln, sn, kDistance, d.asCentimeters(), st); }
MObject MFnUnitAttribute::create(const MString& ln, const MString& sn, const MTime& d, MStatus* st) { return create(ln, sn, kTime, d.as(MTime::uiUnit()), st); }
MFnUnitAttribute::Type MFnUnitAttribute::unitType(MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (!s) return kInvalid;
    return s->unit == "angle" ? kAngle : s->unit == "distance" ? kDistance : s->unit == "time" ? kTime : kInvalid;
}
MStatus MFnUnitAttribute::setDefault(double v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; s->def.assign(1, v); return MS::kSuccess; }
MStatus MFnUnitAttribute::setDefault(const MAngle& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; s->def.assign(1, v.asRadians()); return MS::kSuccess; }
MStatus MFnUnitAttribute::setDefault(const MDistance& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; s->def.assign(1, v.asCentimeters()); return MS::kSuccess; }
MStatus MFnUnitAttribute::setDefault(const MTime& v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; s->def.assign(1, v.as(MTime::uiUnit())); return MS::kSuccess; }
MStatus MFnUnitAttribute::getDefault(double& v) {
    AttrSpec* s = azSpec();
    if (!s || s->def.empty()) return MS::kFailure;
    v = s->def[0];
    return MS::kSuccess;
}
MStatus MFnUnitAttribute::getDefault(MAngle& v) {
    double x = 0;
    MStatus st = getDefault(x);
    if (st) v = MAngle(x, MAngle::kRadians);
    return st;
}
MStatus MFnUnitAttribute::getDefault(MDistance& v) {
    double x = 0;
    MStatus st = getDefault(x);
    if (st) v = MDistance(x, MDistance::kCentimeters);
    return st;
}
MStatus MFnUnitAttribute::getDefault(MTime& v) {
    double x = 0;
    MStatus st = getDefault(x);
    if (st) v = MTime(x, MTime::uiUnit());
    return st;
}
static double inHost(AttrSpec*, double v) { return v; }
MStatus MFnUnitAttribute::setMin(double v) { return MFnAttribute::setMin(inHost(azSpec(), v)); }
MStatus MFnUnitAttribute::setMin(const MTime& v) { return setMin(v.as(MTime::uiUnit())); }
MStatus MFnUnitAttribute::setMin(const MAngle& v) { return setMin(v.asRadians()); }
MStatus MFnUnitAttribute::setMin(const MDistance& v) { return setMin(v.asCentimeters()); }
MStatus MFnUnitAttribute::setMax(double v) { return MFnAttribute::setMax(inHost(azSpec(), v)); }
MStatus MFnUnitAttribute::setMax(const MTime& v) { return setMax(v.as(MTime::uiUnit())); }
MStatus MFnUnitAttribute::setMax(const MAngle& v) { return setMax(v.asRadians()); }
MStatus MFnUnitAttribute::setMax(const MDistance& v) { return setMax(v.asCentimeters()); }
MStatus MFnUnitAttribute::setSoftMin(double v) { return MFnAttribute::setSoftMin(inHost(azSpec(), v)); }
MStatus MFnUnitAttribute::setSoftMin(const MTime& v) { return setSoftMin(v.as(MTime::uiUnit())); }
MStatus MFnUnitAttribute::setSoftMin(const MAngle& v) { return setSoftMin(v.asRadians()); }
MStatus MFnUnitAttribute::setSoftMin(const MDistance& v) { return setSoftMin(v.asCentimeters()); }
MStatus MFnUnitAttribute::setSoftMax(double v) { return MFnAttribute::setSoftMax(inHost(azSpec(), v)); }
MStatus MFnUnitAttribute::setSoftMax(const MTime& v) { return setSoftMax(v.as(MTime::uiUnit())); }
MStatus MFnUnitAttribute::setSoftMax(const MAngle& v) { return setSoftMax(v.asRadians()); }
MStatus MFnUnitAttribute::setSoftMax(const MDistance& v) { return setSoftMax(v.asCentimeters()); }
bool MFnUnitAttribute::hasMin(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasMin; }
bool MFnUnitAttribute::hasMax(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasMax; }
bool MFnUnitAttribute::hasSoftMin(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasSoftMin; }
bool MFnUnitAttribute::hasSoftMax(MStatus* st) const { AttrSpec* s = azSpec(st); return s && s->hasSoftMax; }
MStatus MFnUnitAttribute::getMin(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasMin) return MS::kFailure; v = s->min; return MS::kSuccess; }
MStatus MFnUnitAttribute::getMin(MTime& v) const { double x = 0; MStatus st = getMin(x); if (st) v = MTime(x, MTime::uiUnit()); return st; }
MStatus MFnUnitAttribute::getMin(MAngle& v) const { double x = 0; MStatus st = getMin(x); if (st) v = MAngle(x, MAngle::kRadians); return st; }
MStatus MFnUnitAttribute::getMin(MDistance& v) const { double x = 0; MStatus st = getMin(x); if (st) v = MDistance(x, MDistance::kCentimeters); return st; }
MStatus MFnUnitAttribute::getMax(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasMax) return MS::kFailure; v = s->max; return MS::kSuccess; }
MStatus MFnUnitAttribute::getMax(MTime& v) const { double x = 0; MStatus st = getMax(x); if (st) v = MTime(x, MTime::uiUnit()); return st; }
MStatus MFnUnitAttribute::getMax(MAngle& v) const { double x = 0; MStatus st = getMax(x); if (st) v = MAngle(x, MAngle::kRadians); return st; }
MStatus MFnUnitAttribute::getMax(MDistance& v) const { double x = 0; MStatus st = getMax(x); if (st) v = MDistance(x, MDistance::kCentimeters); return st; }
MStatus MFnUnitAttribute::getSoftMin(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasSoftMin) return MS::kFailure; v = s->softMin; return MS::kSuccess; }
MStatus MFnUnitAttribute::getSoftMin(MTime& v) const { double x = 0; MStatus st = getSoftMin(x); if (st) v = MTime(x, MTime::uiUnit()); return st; }
MStatus MFnUnitAttribute::getSoftMin(MAngle& v) const { double x = 0; MStatus st = getSoftMin(x); if (st) v = MAngle(x, MAngle::kRadians); return st; }
MStatus MFnUnitAttribute::getSoftMin(MDistance& v) const { double x = 0; MStatus st = getSoftMin(x); if (st) v = MDistance(x, MDistance::kCentimeters); return st; }
MStatus MFnUnitAttribute::getSoftMax(double& v) const { AttrSpec* s = azSpec(); if (!s || !s->hasSoftMax) return MS::kFailure; v = s->softMax; return MS::kSuccess; }
MStatus MFnUnitAttribute::getSoftMax(MTime& v) const { double x = 0; MStatus st = getSoftMax(x); if (st) v = MTime(x, MTime::uiUnit()); return st; }
MStatus MFnUnitAttribute::getSoftMax(MAngle& v) const { double x = 0; MStatus st = getSoftMax(x); if (st) v = MAngle(x, MAngle::kRadians); return st; }
MStatus MFnUnitAttribute::getSoftMax(MDistance& v) const { double x = 0; MStatus st = getSoftMax(x); if (st) v = MDistance(x, MDistance::kCentimeters); return st; }

// Typed

MFnTypedAttribute::MFnTypedAttribute() {}
MFnTypedAttribute::MFnTypedAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnTypedAttribute::type() const { return MFn::kTypedAttribute; }
MObject MFnTypedAttribute::create(const MString& ln, const MString& sn, MFnData::Type t, const MObject& def, MStatus* st) {
    const char* host = t == MFnData::kString ? "string" : t == MFnData::kMatrix ? "matrix" : t == MFnData::kMesh ? "mesh" : t == MFnData::kNurbsCurve ? "curve"
                     : t == MFnData::kDoubleArray ? "doubleArray" : t == MFnData::kFloatArray ? "floatArray" : t == MFnData::kIntArray ? "intArray"
                     : t == MFnData::kStringArray ? "stringArray" : t == MFnData::kPointArray ? "pointArray" : t == MFnData::kVectorArray ? "vectorArray" : "float";
    azNew(MFn::kTypedAttribute, ln, sn, host, st);
    AttrSpec* s = azSpec();
    s->dataType = t;
    if (std::string(host) == "float") {
        // Kept so the plug-in loads; it holds nothing.
        s->hidden = true;
        s->storable = false;
        az::log(std::string("// Warning: typed attribute ") + ln.asChar() + ": data of that kind isn't available yet; it holds nothing //", 4);
    }
    if (std::string(host) != "float") s->def.clear();
    if (t == MFnData::kString && def.azData() && def.azData()->type == MFn::kStringData) s->defString = def.azData()->str;
    if (std::string(host) == "mesh" || std::string(host) == "curve") s->storable = false;
    return obj_;
}
MObject MFnTypedAttribute::create(const MString& ln, const MString& sn, MFnData::Type t, MStatus* st) { return create(ln, sn, t, MObject::kNullObj, st); }
MObject MFnTypedAttribute::create(const MString& ln, const MString& sn, const MTypeId& id, const MObject& def, MStatus* st) {
    // A plug-in data type registered before: its values flow through the attribute.
    PluginDataType* t = pluginDataTypeOfId(id);
    if (!t) return create(ln, sn, MFnData::kPlugin, def, st);
    azNew(MFn::kTypedAttribute, ln, sn, "data", st);
    AttrSpec* s = azSpec();
    s->dataType = t->type == MPxData::kGeometryData ? MFnData::kPluginGeometry : MFnData::kPlugin;
    s->pluginType = t->name;
    s->def.clear();
    return obj_;
}
MFnData::Type MFnTypedAttribute::attrType(MStatus* st) const { AttrSpec* s = azSpec(st); return s ? (MFnData::Type)s->dataType : MFnData::kInvalid; }
MStatus MFnTypedAttribute::setDefault(const MObject& data) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    if (data.azData() && data.azData()->type == MFn::kStringData) s->defString = data.azData()->str;
    return MS::kSuccess;
}
MStatus MFnTypedAttribute::getDefault(MObject& data) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    if (s->type == "string") {
        MFnStringData f;
        data = f.create(MString(s->defString));
    } else {
        data = MObject();
    }
    return MS::kSuccess;
}

// Enum

MFnEnumAttribute::MFnEnumAttribute() {}
MFnEnumAttribute::MFnEnumAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnEnumAttribute::type() const { return MFn::kEnumAttribute; }
MObject MFnEnumAttribute::create(const MString& ln, const MString& sn, short def, MStatus* st) {
    azNew(MFn::kEnumAttribute, ln, sn, "enum", st);
    azSpec()->def.assign(1, def);
    return obj_;
}
MStatus MFnEnumAttribute::addField(const MString& name, short value) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    for (size_t i = 0; i < s->fields.size(); ++i)
        if (s->fields[i].first == name.asChar() || s->fields[i].second == value) return MS::kInvalidParameter;
    s->fields.push_back(std::make_pair(std::string(name.asChar()), (int)value));
    return MS::kSuccess;
}
MString MFnEnumAttribute::fieldName(short value, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (s) for (size_t i = 0; i < s->fields.size(); ++i) if (s->fields[i].second == value) return MString(s->fields[i].first);
    if (st) *st = MS::kInvalidParameter;
    return MString();
}
short MFnEnumAttribute::fieldIndex(const MString& name, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (s) for (size_t i = 0; i < s->fields.size(); ++i) if (s->fields[i].first == name.asChar()) return (short)s->fields[i].second;
    if (st) *st = MS::kInvalidParameter;
    return 0;
}
MStatus MFnEnumAttribute::getMin(short& v) const {
    AttrSpec* s = azSpec();
    if (!s || s->fields.empty()) return MS::kFailure;
    v = (short)s->fields[0].second;
    for (size_t i = 0; i < s->fields.size(); ++i) if (s->fields[i].second < v) v = (short)s->fields[i].second;
    return MS::kSuccess;
}
MStatus MFnEnumAttribute::getMax(short& v) const {
    AttrSpec* s = azSpec();
    if (!s || s->fields.empty()) return MS::kFailure;
    v = (short)s->fields[0].second;
    for (size_t i = 0; i < s->fields.size(); ++i) if (s->fields[i].second > v) v = (short)s->fields[i].second;
    return MS::kSuccess;
}
MStatus MFnEnumAttribute::setDefault(short v) { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; s->def.assign(1, v); return MS::kSuccess; }
MStatus MFnEnumAttribute::setDefault(const MString& name) {
    MStatus st;
    short v = fieldIndex(name, &st);
    return st ? setDefault(v) : st;
}
MStatus MFnEnumAttribute::getDefault(short& v) const { AttrSpec* s = azSpec(); if (!s) return MS::kInvalidParameter; v = (short)s->def[0]; return MS::kSuccess; }
MString MFnEnumAttribute::defaultValue(MStatus* st) const { short v = 0; getDefault(v); return fieldName(v, st); }

// Compound

MFnCompoundAttribute::MFnCompoundAttribute() {}
MFnCompoundAttribute::MFnCompoundAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnCompoundAttribute::type() const { return MFn::kCompoundAttribute; }
MObject MFnCompoundAttribute::create(const MString& ln, const MString& sn, MStatus* st) {
    azNew(MFn::kCompoundAttribute, ln, sn, "compound", st);
    azSpec()->def.clear();
    return obj_;
}
MStatus MFnCompoundAttribute::addChild(const MObject& child) {
    AttrSpec* s = azSpec();
    const std::shared_ptr<ObjectData>& d = child.azData();
    if (!s || !d || !d->attr) return MS::kInvalidParameter;
    d->attr->parent = s;
    s->children.push_back(d->attr);
    return MS::kSuccess;
}
MStatus MFnCompoundAttribute::removeChild(const MObject& child) {
    AttrSpec* s = azSpec();
    const std::shared_ptr<ObjectData>& d = child.azData();
    if (!s || !d || !d->attr) return MS::kInvalidParameter;
    for (size_t i = 0; i < s->children.size(); ++i)
        if (s->children[i] == d->attr) {
            s->children.erase(s->children.begin() + i);
            d->attr->parent = 0;
            return MS::kSuccess;
        }
    return MS::kFailure;
}
unsigned int MFnCompoundAttribute::numChildren(MStatus* st) const { AttrSpec* s = azSpec(st); return s ? (unsigned int)s->children.size() : 0; }
MStatus MFnCompoundAttribute::getAddAttrCmds(MStringArray& cmds, bool useLongNames) const {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    const MString name = useLongNames ? MString(s->name.c_str()) : MString(s->shortName.c_str());
    MString command("addAttr -longName \""); command += name; command += "\"";
    if (!useLongNames && !s->shortName.empty()) { command += " -shortName \""; command += s->shortName.c_str(); command += "\""; }
    command += " -compound true";
    cmds.append(command);
    for (size_t i = 0; i < s->children.size(); ++i) {
        const AttrSpec* c = s->children[i].get();
        MString child("addAttr -longName \""); child += (useLongNames ? c->name.c_str() : c->shortName.c_str()); child += "\"";
        child += " -parent \""; child += name; child += "\"";
        cmds.append(child);
    }
    return MS::kSuccess;
}

MObject MFnCompoundAttribute::child(unsigned int i, MStatus* st) const {
    AttrSpec* s = azSpec(st);
    if (!s || i >= s->children.size()) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    return attrObject(s->children[i]);
}

// Light data

MFnLightDataAttribute::MFnLightDataAttribute() {}
MFnLightDataAttribute::MFnLightDataAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFnLightDataAttribute::~MFnLightDataAttribute() {}
MFn::Type MFnLightDataAttribute::type() const { return MFn::kLightDataAttribute; }
MObject MFnLightDataAttribute::create(const MString& ln, const MString& sn, const MObject& direction, const MObject& intensity,
                                     const MObject& ambient, const MObject& diffuse, const MObject& specular, const MObject& shadowFraction,
                                     const MObject& preShadowIntensity, const MObject& blindData, MStatus* st) {
    azNew(MFn::kLightDataAttribute, ln, sn, "lightData", st);
    AttrSpec* s = azSpec();
    if (!s) return obj_;
    s->def.assign(12, 0.0);
    const MObject* children[] = { &direction, &intensity, &ambient, &diffuse, &specular, &shadowFraction, &preShadowIntensity, &blindData };
    for (size_t i = 0; i < sizeof(children) / sizeof(children[0]); ++i) {
        if (children[i]->isNull()) continue;
        const std::shared_ptr<ObjectData>& d = children[i]->azData();
        if (!d || !d->attr) continue;
        d->attr->parent = s;
        s->children.push_back(d->attr);
    }
    return obj_;
}
MStatus MFnLightDataAttribute::getDefault(float& dx, float& dy, float& dz, float& ir, float& ig, float& ib, bool& ambient,
                                          bool& diffuse, bool& specular, float& shadowFraction, float& preShadowIntensity,
                                          void*& blindData) {
    AttrSpec* s = azSpec();
    if (!s || s->def.size() < 12) return MS::kInvalidParameter;
    dx = (float)s->def[0];
    dy = (float)s->def[1];
    dz = (float)s->def[2];
    ir = (float)s->def[3];
    ig = (float)s->def[4];
    ib = (float)s->def[5];
    ambient = s->def[6] != 0.0;
    diffuse = s->def[7] != 0.0;
    specular = s->def[8] != 0.0;
    shadowFraction = (float)s->def[9];
    preShadowIntensity = (float)s->def[10];
    blindData = s->blind;
    return MS::kSuccess;
}
MStatus MFnLightDataAttribute::setDefault(float dx, float dy, float dz, float ir, float ig, float ib, bool ambient,
                                          bool diffuse, bool specular, float shadowFraction, float preShadowIntensity,
                                          void* blindData) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    s->def.assign(12, 0.0);
    s->def[0] = dx;
    s->def[1] = dy;
    s->def[2] = dz;
    s->def[3] = ir;
    s->def[4] = ig;
    s->def[5] = ib;
    s->def[6] = ambient ? 1.0 : 0.0;
    s->def[7] = diffuse ? 1.0 : 0.0;
    s->def[8] = specular ? 1.0 : 0.0;
    s->def[9] = shadowFraction;
    s->def[10] = preShadowIntensity;
    s->def[11] = 0.0;
    s->blind = blindData;
    return MS::kSuccess;
}
MObject MFnLightDataAttribute::child(unsigned int index, MStatus* st) {
    AttrSpec* s = azSpec(st);
    if (!s || index >= s->children.size()) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    return attrObject(s->children[index]);
}

// Matrix, message, generic

MFnMatrixAttribute::MFnMatrixAttribute() {}
MFnMatrixAttribute::MFnMatrixAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnMatrixAttribute::type() const { return MFn::kMatrixAttribute; }
MObject MFnMatrixAttribute::create(const MString& ln, const MString& sn, Type, MStatus* st) {
    azNew(MFn::kMatrixAttribute, ln, sn, "matrix", st);
    MMatrix id;
    setDefault(id);
    return obj_;
}
MStatus MFnMatrixAttribute::setDefault(const MMatrix& m) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    s->def.resize(16);
    for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) s->def[r * 4 + c] = m[r][c];
    return MS::kSuccess;
}
MStatus MFnMatrixAttribute::setDefault(const MFloatMatrix& m) { return setDefault(MMatrix(m)); }
MStatus MFnMatrixAttribute::getDefault(MMatrix& m) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    if (s->def.size() < 16) { m.setToIdentity(); return MS::kSuccess; }
    for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) m[r][c] = s->def[r * 4 + c];
    return MS::kSuccess;
}
MStatus MFnMatrixAttribute::getDefault(MFloatMatrix& m) {
    MMatrix d; MStatus st = getDefault(d);
    m = MFloatMatrix(d);
    return st;
}

MFnMessageAttribute::MFnMessageAttribute() {}
MFnMessageAttribute::MFnMessageAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnMessageAttribute::type() const { return MFn::kMessageAttribute; }
MObject MFnMessageAttribute::create(const MString& ln, const MString& sn, MStatus* st) {
    azNew(MFn::kMessageAttribute, ln, sn, "message", st);
    AttrSpec* s = azSpec();
    s->storable = false;
    s->hidden = true;
    return obj_;
}

MFnGenericAttribute::MFnGenericAttribute() {}
MFnGenericAttribute::MFnGenericAttribute(MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFnGenericAttribute::MFnGenericAttribute(const MObject& o, MStatus* st) : MFnAttribute(o, st) {}
MFn::Type MFnGenericAttribute::type() const { return MFn::kGenericAttribute; }
MObject MFnGenericAttribute::create(const MString& ln, const MString& sn, MStatus* st) { return azNew(MFn::kGenericAttribute, ln, sn, "float", st); }
MStatus MFnGenericAttribute::addNumericDataAccept(MFnNumericData::Type t) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    if (std::find(s->numericAccepts.begin(), s->numericAccepts.end(), (int)t) == s->numericAccepts.end())
        s->numericAccepts.push_back((int)t);
    return MS::kSuccess;
}
MStatus MFnGenericAttribute::removeNumericDataAccept(MFnNumericData::Type t) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    std::vector<int>::iterator found = std::find(s->numericAccepts.begin(), s->numericAccepts.end(), (int)t);
    if (found == s->numericAccepts.end()) return MS::kFailure;
    s->numericAccepts.erase(found);
    return MS::kSuccess;
}
MStatus MFnGenericAttribute::addDataAccept(MFnData::Type t) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    if (std::find(s->dataAccepts.begin(), s->dataAccepts.end(), (int)t) == s->dataAccepts.end())
        s->dataAccepts.push_back((int)t);
    if (t == MFnData::kMesh) s->type = "mesh";
    if (t == MFnData::kString && s->type == "float") s->type = "string";
    if (t == MFnData::kMatrix && s->type == "float") s->type = "matrix";
    return MS::kSuccess;
}
MStatus MFnGenericAttribute::removeDataAccept(MFnData::Type t) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    std::vector<int>::iterator found = std::find(s->dataAccepts.begin(), s->dataAccepts.end(), (int)t);
    if (found == s->dataAccepts.end()) return MS::kFailure;
    s->dataAccepts.erase(found);
    if (t == MFnData::kMesh && s->type == "mesh") s->type = "float";
    if (t == MFnData::kString && s->type == "string") s->type = "float";
    if (t == MFnData::kMatrix && s->type == "matrix") s->type = "float";
    return MS::kSuccess;
}
MStatus MFnGenericAttribute::addAccept(const MTypeId& id) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    if (std::find(s->pluginAccepts.begin(), s->pluginAccepts.end(), id) == s->pluginAccepts.end())
        s->pluginAccepts.push_back(id);
    return MS::kSuccess;
}
MStatus MFnGenericAttribute::removeAccept(const MTypeId& id) {
    AttrSpec* s = azSpec();
    if (!s) return MS::kInvalidParameter;
    std::vector<MTypeId>::iterator found = std::find(s->pluginAccepts.begin(), s->pluginAccepts.end(), id);
    if (found == s->pluginAccepts.end()) return MS::kFailure;
    s->pluginAccepts.erase(found);
    return MS::kSuccess;
}
MStatus MFnGenericAttribute::addAccept(MFnNumericData::Type t) { return addNumericDataAccept(t); }
MStatus MFnGenericAttribute::removeAccept(MFnNumericData::Type t) { return removeNumericDataAccept(t); }
MStatus MFnGenericAttribute::addAccept(MFnData::Type t) { return addDataAccept(t); }
MStatus MFnGenericAttribute::removeAccept(MFnData::Type t) { return removeDataAccept(t); }
