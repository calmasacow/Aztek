// MFnAreaLight: the area-light function set.

#include "internal.h"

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
