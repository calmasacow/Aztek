// MFnLight and the area-light function set.

#include "internal.h"

MFnLight::MFnLight() : MFnDagNode() {}
MFnLight::MFnLight(const MObject& object, MStatus* status) : MFnDagNode(object, status) {
    if (status) {
        MFn::Type type = object.apiType();
        *status = type == MFn::kLight || type == MFn::kNonAmbientLight || type == MFn::kAreaLight ||
                          type == MFn::kNonExtendedLight
                      ? MStatus(MS::kSuccess)
                      : MStatus(MS::kInvalidParameter);
    }
}
MFnLight::MFnLight(const MDagPath& path, MStatus* status) : MFnDagNode(path, status) {
    if (status) {
        MFn::Type type = path.node().apiType();
        *status = type == MFn::kLight || type == MFn::kNonAmbientLight || type == MFn::kAreaLight ||
                          type == MFn::kNonExtendedLight
                      ? MStatus(MS::kSuccess)
                      : MStatus(MS::kInvalidParameter);
    }
}
MFnLight::~MFnLight() {}
MFn::Type MFnLight::type() const { return MFn::kLight; }
const char* MFnLight::className() { return "MFnLight"; }

MFnNonAmbientLight::MFnNonAmbientLight() : MFnLight() {}
MFnNonAmbientLight::MFnNonAmbientLight(const MObject& object, MStatus* status) : MFnLight(object, status) {
    if (status) {
        MFn::Type type = object.apiType();
        *status = type == MFn::kNonAmbientLight || type == MFn::kAreaLight || type == MFn::kNonExtendedLight
                      ? MStatus(MS::kSuccess)
                      : MStatus(MS::kInvalidParameter);
    }
}
MFnNonAmbientLight::MFnNonAmbientLight(const MDagPath& path, MStatus* status) : MFnLight(path, status) {
    if (status) {
        MFn::Type type = path.node().apiType();
        *status = type == MFn::kNonAmbientLight || type == MFn::kAreaLight || type == MFn::kNonExtendedLight
                      ? MStatus(MS::kSuccess)
                      : MStatus(MS::kInvalidParameter);
    }
}
MFnNonAmbientLight::~MFnNonAmbientLight() {}
MFn::Type MFnNonAmbientLight::type() const { return MFn::kNonAmbientLight; }
const char* MFnNonAmbientLight::className() { return "MFnNonAmbientLight"; }

MFnNonExtendedLight::MFnNonExtendedLight() : MFnNonAmbientLight() {}
MFnNonExtendedLight::MFnNonExtendedLight(const MObject& object, MStatus* status)
    : MFnNonAmbientLight(object, status) {
    if (status) {
        MFn::Type type = object.apiType();
        *status = type == MFn::kNonExtendedLight || type == MFn::kAreaLight ? MStatus(MS::kSuccess)
                                                                          : MStatus(MS::kInvalidParameter);
    }
}
MFnNonExtendedLight::MFnNonExtendedLight(const MDagPath& path, MStatus* status) : MFnNonAmbientLight(path, status) {
    if (status) {
        MFn::Type type = path.node().apiType();
        *status = type == MFn::kNonExtendedLight || type == MFn::kAreaLight ? MStatus(MS::kSuccess)
                                                                          : MStatus(MS::kInvalidParameter);
    }
}
MFnNonExtendedLight::~MFnNonExtendedLight() {}
MFn::Type MFnNonExtendedLight::type() const { return MFn::kNonExtendedLight; }
const char* MFnNonExtendedLight::className() { return "MFnNonExtendedLight"; }

namespace {

MObject makeAreaLight(MStatus* status) {
    static unsigned int serial = 0;
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kAreaLight;
    data->str = "areaLight" + std::to_string(++serial);
    if (status) *status = MS::kSuccess;
    return MObject(data);
}

} // namespace

MFnAreaLight::MFnAreaLight() : MFnNonExtendedLight() {}
MFnAreaLight::MFnAreaLight(MObject& object, MStatus* status) : MFnNonExtendedLight(object, status) {
    if (status) *status = object.apiType() == MFn::kAreaLight ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnAreaLight::MFnAreaLight(const MDagPath& object, MStatus* status) : MFnNonExtendedLight(object, status) {
    if (status) *status = object.node().apiType() == MFn::kAreaLight ? MStatus(MS::kSuccess)
                                                                    : MStatus(MS::kInvalidParameter);
}
MFnAreaLight::MFnAreaLight(const MObject& object, MStatus* status) : MFnNonExtendedLight(object, status) {
    if (status) *status = object.apiType() == MFn::kAreaLight ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnAreaLight::~MFnAreaLight() {}
MFn::Type MFnAreaLight::type() const { return MFn::kAreaLight; }
const char* MFnAreaLight::className() { return "MFnAreaLight"; }

MObject MFnAreaLight::create(bool, MStatus* status) {
    MObject object = makeAreaLight(status);
    obj_ = object;
    return object;
}

MObject MFnAreaLight::create(const MObject&, bool, bool, MStatus* status) {
    MObject object = makeAreaLight(status);
    obj_ = object;
    return object;
}

MObject MFnAreaLight::create(const MObject& parent, bool UIvisible, MStatus* status) {
    return create(parent, UIvisible, false, status);
}
