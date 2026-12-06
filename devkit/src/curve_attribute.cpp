// Aztek plug-in kit: curve attributes over the kit's curve ramps.
#include "internal.h"

MCurveAttribute::MCurveAttribute() {}
MCurveAttribute::MCurveAttribute(const MCurveAttribute& other) : ramp_(other.ramp_) {}
MCurveAttribute::MCurveAttribute(const MPlug& obj, MStatus* status) : ramp_(obj, status) {}
MCurveAttribute::MCurveAttribute(const MObject& node, const MObject& attr, MStatus* status) : ramp_(node, attr, status) {}
MCurveAttribute& MCurveAttribute::operator=(const MCurveAttribute& other) {
    ramp_ = other.ramp_;
    return *this;
}
MCurveAttribute::~MCurveAttribute() {}

unsigned int MCurveAttribute::getNumEntries(MStatus* status) { return ramp_.getNumEntries(status); }

void MCurveAttribute::getEntries(MIntArray& indexes, MFloatArray& positions, MFloatArray& values, MStatus* status) {
    MIntArray interps;
    ramp_.getEntries(indexes, positions, values, interps, status);
}

void MCurveAttribute::addEntries(MFloatArray& positions, MFloatArray& values, MStatus* status) {
    MIntArray interps;
    for (unsigned int i = 0; i < positions.length(); ++i) interps.append(MRampAttribute::kLinear);
    ramp_.addEntries(positions, values, interps, status);
}

void MCurveAttribute::deleteEntries(MIntArray& indexes, MStatus* status) { ramp_.deleteEntries(indexes, status); }
void MCurveAttribute::setValueAtIndex(float value, unsigned int index, MStatus* status) { ramp_.setValueAtIndex(value, index, status); }
void MCurveAttribute::setPositionAtIndex(float position, unsigned int index, MStatus* status) {
    ramp_.setPositionAtIndex(position, index, status);
}

void MCurveAttribute::getValuesAtPositions(const MFloatArray& positions, MFloatArray& values, MStatus* status) {
    values.clear();
    for (unsigned int i = 0; i < positions.length(); ++i) {
        float value = 0.0f;
        ramp_.getValueAtPosition(positions[i], value, 0);
        values.append(value);
    }
    if (status) *status = MS::kSuccess;
}

void MCurveAttribute::getValueAtPosition(float position, float& value, MStatus* status) {
    ramp_.getValueAtPosition(position, value, status);
}

void MCurveAttribute::sampleValueCurve(unsigned int numberOfSamples, MFloatArray& values, MStatus* status) {
    ramp_.sampleValueRamp(numberOfSamples, values, status);
}

bool MCurveAttribute::hasIndex(unsigned int index, MStatus* status) const { return ramp_.hasIndex(index, status); }
MStatus MCurveAttribute::sort(bool ascending) { return ramp_.sort(ascending); }
MStatus MCurveAttribute::pack() { return ramp_.pack(); }

MStatus MCurveAttribute::setCurve(const MFloatArray& values, const MFloatArray& positions) {
    MIntArray interps;
    for (unsigned int i = 0; i < values.length(); ++i) interps.append(MRampAttribute::kLinear);
    return ramp_.setRamp(values, positions, interps);
}

MObject MCurveAttribute::createCurveAttr(const MString& longName, const MString& shortName, MStatus* status) {
    return MRampAttribute::createCurveRamp(longName, shortName, status);
}

MObject MCurveAttribute::createCurve(const MString& longName, const MString& shortName, const MObject& node,
                                     const MFloatArray& values, const MFloatArray& positions, MStatus* status) {
    MIntArray interps;
    for (unsigned int i = 0; i < values.length(); ++i) interps.append(MRampAttribute::kLinear);
    return MRampAttribute::createRamp(longName, shortName, node, values, positions, interps, status);
}

const char* MCurveAttribute::className() { return "MCurveAttribute"; }
