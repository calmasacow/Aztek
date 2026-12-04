// MPxAnimCurveInterpolator: the base hooks and registration information of a custom curve interpolator.

#include "internal.h"

MPxAnimCurveInterpolator::~MPxAnimCurveInterpolator() {}
void MPxAnimCurveInterpolator::initialize(const MObject&, unsigned int) {}
MFnAnimCurve::TangentType MPxAnimCurveInterpolator::typeId() const { return typeId_; }
MString MPxAnimCurveInterpolator::typeName() const { return typeName_; }
void MPxAnimCurveInterpolator::setTypeInfo(MFnAnimCurve::TangentType tangentType, const MString& name) {
    typeId_ = tangentType;
    typeName_ = name;
}
