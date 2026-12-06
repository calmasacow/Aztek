// Aztek plug-in kit: volume lights and the values and ramps that shape them.
#include "internal.h"

#include <map>

using namespace az;

namespace {
struct VolumeValues {
    std::map<std::string, float> numbers;
};

std::map<const void*, VolumeValues>& values() {
    static std::map<const void*, VolumeValues> kept;
    return kept;
}

const void* valueKey(const MObject& object) { return object.azData().get(); }

float numberValue(const MObject& object, const char* name, float fallback) {
    if (nodeOf(object) >= 0) {
        MFnDependencyNode node(object);
        MPlug plug = node.findPlug(name);
        MStatus status;
        float value = plug.asFloat(&status);
        if (status) return value;
        return fallback;
    }
    std::map<const void*, VolumeValues>::const_iterator it = values().find(valueKey(object));
    if (it == values().end()) return fallback;
    std::map<std::string, float>::const_iterator found = it->second.numbers.find(name);
    return found == it->second.numbers.end() ? fallback : found->second;
}

MStatus setNumberValue(const MObject& object, const char* name, float value) {
    if (nodeOf(object) >= 0) {
        MFnDependencyNode node(object);
        MPlug plug = node.findPlug(name);
        return plug.setFloat(value);
    }
    if (!object.azData()) return MS::kInvalidParameter;
    values()[valueKey(object)].numbers[std::string(name)] = value;
    return MS::kSuccess;
}

std::map<std::pair<const void*, std::string>, MObject>& rampAttrs() {
    static std::map<std::pair<const void*, std::string>, MObject> kept;
    return kept;
}

MObject rampAttr(const MObject& object, const char* name, const char* shortName, bool color) {
    std::pair<const void*, std::string> key(valueKey(object), std::string(name));
    std::map<std::pair<const void*, std::string>, MObject>::iterator it = rampAttrs().find(key);
    if (it != rampAttrs().end()) return it->second;
    MStatus status;
    MObject made = color ? MRampAttribute::createColorRamp(name, shortName, &status)
                         : MRampAttribute::createCurveRamp(name, shortName, &status);
    if (!made.isNull() && !object.isNull() && nodeOf(object) >= 0) {
        MFnDependencyNode node(object);
        node.addAttribute(made);
    }
    rampAttrs()[key] = made;
    return made;
}
}  // namespace

MFnVolumeLight::MFnVolumeLight() {}
MFnVolumeLight::MFnVolumeLight(MObject& object, MStatus* status) : MFnPointLight(object, status) {
    if (status && *status && !object.hasFn(MFn::kVolumeLight)) *status = MS::kInvalidParameter;
}
MFnVolumeLight::MFnVolumeLight(const MObject& object, MStatus* status) : MFnPointLight(object, status) {
    if (status && *status && !object.hasFn(MFn::kVolumeLight)) *status = MS::kInvalidParameter;
}
MFnVolumeLight::MFnVolumeLight(const MDagPath& object, MStatus* status) : MFnPointLight(object, status) {
    if (status && *status && !object.hasFn(MFn::kVolumeLight)) *status = MS::kInvalidParameter;
}
MFnVolumeLight::~MFnVolumeLight() {}
MFn::Type MFnVolumeLight::type() const { return MFn::kVolumeLight; }

MObject MFnVolumeLight::create(bool, MStatus* status) {
    MObject object;
    if (host) object = MFnDagNode::create(MString("volumeLight"), MObject::kNullObj, 0);
    if (object.isNull()) {
        std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
        data->type = MFn::kVolumeLight;
        object = MObject(data);
    }
    obj_ = object;
    if (status) *status = MS::kSuccess;
    return object;
}

MObject MFnVolumeLight::create(const MObject& parent, bool, bool, MStatus* status) {
    MObject object;
    if (host) object = MFnDagNode::create(MString("volumeLight"), parent, 0);
    if (object.isNull()) {
        std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
        data->type = MFn::kVolumeLight;
        object = MObject(data);
    }
    obj_ = object;
    if (status) *status = MS::kSuccess;
    return object;
}

MObject MFnVolumeLight::create(const MObject& parent, bool visible, MStatus* status) {
    return create(parent, visible, false, status);
}

MFnVolumeLight::MLightShape MFnVolumeLight::lightShape(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return static_cast<MLightShape>((int)numberValue(obj_, "lightShape", kSphereVolume));
}

MStatus MFnVolumeLight::setLightShape(const MLightShape& shape) {
    if (shape < kBoxVolume || shape > kConeVolume) return MS::kInvalidParameter;
    return setNumberValue(obj_, "lightShape", (float)shape);
}

MFnVolumeLight::MLightDirection MFnVolumeLight::volumeLightDirection(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return static_cast<MLightDirection>((int)numberValue(obj_, "volumeLightDir", kOutward));
}

MStatus MFnVolumeLight::setVolumeLightDirection(const MLightDirection& direction) {
    if (direction < kOutward || direction > kDownAxis) return MS::kInvalidParameter;
    return setNumberValue(obj_, "volumeLightDir", (float)direction);
}

MStatus MFnVolumeLight::setFaceAxis(const Axis axis) {
    if (axis < kXaxis || axis > kZaxis) return MS::kInvalidParameter;
    return setNumberValue(obj_, "faceAxis", (float)axis);
}

float MFnVolumeLight::arc(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return numberValue(obj_, "arc", 360.0f);
}

MStatus MFnVolumeLight::setArc(const float& arc) { return setNumberValue(obj_, "arc", arc); }

float MFnVolumeLight::coneEndRadius(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return numberValue(obj_, "coneEndRadius", 0.0f);
}

MStatus MFnVolumeLight::setConeEndRadius(const float& radius) { return setNumberValue(obj_, "coneEndRadius", radius); }

bool MFnVolumeLight::emitAmbient(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return numberValue(obj_, "emitAmbient", 0.0f) != 0.0f;
}

MStatus MFnVolumeLight::setEmitAmbient(const bool& emit) { return setNumberValue(obj_, "emitAmbient", emit ? 1.0f : 0.0f); }

MRampAttribute MFnVolumeLight::colorRamp(MStatus* status) const {
    if (obj_.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return MRampAttribute();
    }
    MObject attr = rampAttr(obj_, "colorRamp", "cr", true);
    MRampAttribute ramp(obj_, attr, status);
    return ramp;
}

MRampAttribute MFnVolumeLight::penumbraRamp(MStatus* status) const {
    if (obj_.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return MRampAttribute();
    }
    MObject attr = rampAttr(obj_, "penumbraRamp", "pr", false);
    MRampAttribute ramp(obj_, attr, status);
    return ramp;
}

float MFnVolumeLight::shadowAngle(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return numberValue(obj_, "shadowAngle", 0.0f);
}

MStatus MFnVolumeLight::setShadowAngle(const float& angle) { return setNumberValue(obj_, "shadowAngle", angle); }

const char* MFnVolumeLight::className() { return "MFnVolumeLight"; }
