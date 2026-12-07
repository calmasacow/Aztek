// MPxGeometryData: the base a plug-in's geometry data value derives from.

#include "internal.h"

MPxGeometryData::MPxGeometryData() : hasMatrix_(false) {
    matrix_.setToIdentity();
}
MPxGeometryData::~MPxGeometryData() {}
MPxGeometryIterator* MPxGeometryData::iterator(MObjectArray&, MObject&, bool) { return 0; }
MPxGeometryIterator* MPxGeometryData::iterator(MObjectArray&, MObject&, bool, bool) const { return 0; }
bool MPxGeometryData::updateCompleteVertexGroup(MObject&) const { return false; }
bool MPxGeometryData::deleteComponent(const MObjectArray&) { return false; }
bool MPxGeometryData::deleteComponentsFromGroups(const MObjectArray&, MIntArray&, MObjectArray&) { return false; }
bool MPxGeometryData::smartCopy(const MPxGeometryData*) { return false; }
void MPxGeometryData::setMatrix(const MMatrix& matrix) {
    matrix_ = matrix;
    hasMatrix_ = true;
}
const MMatrix& MPxGeometryData::matrix() const { return matrix_; }
bool MPxGeometryData::matrix(MMatrix& matrix) const {
    matrix = matrix_;
    return hasMatrix_;
}
