// MCommandResult: the typed value a MEL command returned.

#include "internal.h"

#include <algorithm>

MCommandResult::MCommandResult(MStatus* ReturnStatus)
    : type_(kInvalid),
      intValue_(0),
      int64Value_(0),
      doubleValue_(0),
      matrixRows_(0),
      matrixColumns_(0) {
    vectorValue_[0] = vectorValue_[1] = vectorValue_[2] = 0.0;
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}

MCommandResult::~MCommandResult() {}

MCommandResult::Type MCommandResult::resultType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return type_;
}

MStatus MCommandResult::getResult(int& result) const {
    if (type_ != kInt) return MS::kFailure;
    result = intValue_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MInt64& result) const {
    if (type_ != kInt64) return MS::kFailure;
    result = int64Value_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MIntArray& result) const {
    if (type_ != kIntArray) return MS::kFailure;
    result = intArray_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MInt64Array& result) const {
    if (type_ != kInt64Array) return MS::kFailure;
    result = int64Array_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(double& result) const {
    if (type_ != kDouble) return MS::kFailure;
    result = doubleValue_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MDoubleArray& result) const {
    if (type_ != kDoubleArray) return MS::kFailure;
    result = doubleArray_;
    return MS::kSuccess;
}

MString MCommandResult::stringResult(MStatus* ReturnResult) const {
    if (type_ != kString) {
        if (ReturnResult) *ReturnResult = MS::kFailure;
        return MString();
    }
    if (ReturnResult) *ReturnResult = MS::kSuccess;
    return stringValue_;
}

MStatus MCommandResult::getResult(MString& result) const {
    if (type_ != kString) return MS::kFailure;
    result = stringValue_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MStringArray& result) const {
    if (type_ != kStringArray) return MS::kFailure;
    result = stringArray_;
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MVector& result) const {
    if (type_ != kVector) return MS::kFailure;
    result = MVector(vectorValue_);
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MVectorArray& result) const {
    if (type_ != kVectorArray) return MS::kFailure;
    result.clear();
    for (size_t i = 0; i + 2 < vectorArrayValues_.size(); i += 3)
        result.append(MVector(vectorArrayValues_[i], vectorArrayValues_[i + 1], vectorArrayValues_[i + 2]));
    return MS::kSuccess;
}

MStatus MCommandResult::getResult(MDoubleArray& result, int& numRows, int& numColumns) const {
    if (type_ != kMatrix && type_ != kMatrixArray) return MS::kFailure;
    result = matrixValues_;
    numRows = matrixRows_;
    numColumns = matrixColumns_;
    return MS::kSuccess;
}

const char* MCommandResult::className() { return "MCommandResult"; }

void MCommandResult::setResult(int value) {
    type_ = kInt;
    intValue_ = value;
}

void MCommandResult::setResult(MInt64 value) {
    type_ = kInt64;
    int64Value_ = value;
}

void MCommandResult::setResult(const MIntArray& value) {
    type_ = kIntArray;
    intArray_ = value;
}

void MCommandResult::setResult(const MInt64Array& value) {
    type_ = kInt64Array;
    int64Array_ = value;
}

void MCommandResult::setResult(double value) {
    type_ = kDouble;
    doubleValue_ = value;
}

void MCommandResult::setResult(const MDoubleArray& value) {
    type_ = kDoubleArray;
    doubleArray_ = value;
}

void MCommandResult::setResult(const MString& value) {
    type_ = kString;
    stringValue_ = value;
}

void MCommandResult::setResult(const MStringArray& value) {
    type_ = kStringArray;
    stringArray_ = value;
}

void MCommandResult::setResult(const MVector& value) {
    type_ = kVector;
    vectorValue_[0] = value.x;
    vectorValue_[1] = value.y;
    vectorValue_[2] = value.z;
}

void MCommandResult::setResult(const MVectorArray& value) {
    type_ = kVectorArray;
    vectorArrayValues_.clear();
    for (unsigned int i = 0; i < value.length(); ++i) {
        vectorArrayValues_.push_back(value[i].x);
        vectorArrayValues_.push_back(value[i].y);
        vectorArrayValues_.push_back(value[i].z);
    }
}

void MCommandResult::setMatrixResult(const MDoubleArray& value, int numRows, int numColumns) {
    type_ = kMatrix;
    matrixValues_ = value;
    matrixRows_ = numRows;
    matrixColumns_ = numColumns;
}
