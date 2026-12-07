// MFnLambertShader, MFnReflectShader and MFnPhongShader over kit-owned material objects.

#include "internal.h"

#include <map>
#include <string>

namespace {

struct LegacyStore {
    std::map<std::string, float> floats;
    std::map<std::string, MColor> colours;
    std::map<std::string, bool> bools;
};

std::map<std::string, LegacyStore>& registry() {
    static std::map<std::string, LegacyStore> data;
    return data;
}

std::string objectKey(const MObject& object) {
    std::shared_ptr<az::ObjectData> data = object.azData();
    if (!data) return "";
    if (data->node >= 0) return "n" + std::to_string(data->node);
    return "o" + std::to_string(reinterpret_cast<std::uintptr_t>(data.get()));
}

LegacyStore& storeFor(const MObject& object) { return registry()[objectKey(object)]; }

void statusOk(MStatus* status) {
    if (status) *status = MS::kSuccess;
}
void statusBad(MStatus* status) {
    if (status) *status = MS::kFailure;
}

float getFloat(const MObject& object, const char* key, float fallback, MStatus* status) {
    LegacyStore& store = storeFor(object);
    std::map<std::string, float>::iterator found = store.floats.find(key);
    if (found == store.floats.end()) found = store.floats.insert(std::make_pair(std::string(key), fallback)).first;
    statusOk(status);
    return found->second;
}

MStatus setFloat(const MObject& object, const char* key, float value) {
    storeFor(object).floats[key] = value;
    return MS::kSuccess;
}

bool getBool(const MObject& object, const char* key, bool fallback, MStatus* status) {
    LegacyStore& store = storeFor(object);
    std::map<std::string, bool>::iterator found = store.bools.find(key);
    if (found == store.bools.end()) found = store.bools.insert(std::make_pair(std::string(key), fallback)).first;
    statusOk(status);
    return found->second;
}

MStatus setBool(const MObject& object, const char* key, bool value) {
    storeFor(object).bools[key] = value;
    return MS::kSuccess;
}

MColor getColor(const MObject& object, const char* key, const MColor& fallback, MStatus* status) {
    LegacyStore& store = storeFor(object);
    std::map<std::string, MColor>::iterator found = store.colours.find(key);
    if (found == store.colours.end()) found = store.colours.insert(std::make_pair(std::string(key), fallback)).first;
    statusOk(status);
    return found->second;
}

MStatus storeSetColor(const MObject& object, const char* key, const MColor& value) {
    storeFor(object).colours[key] = value;
    return MS::kSuccess;
}

MObject makeShader(MFn::Type type, const char* typeName, MObject& owner, MStatus* status) {
    static unsigned int serial = 0;
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = type;
    data->str = std::string(typeName) + std::to_string(++serial);
    owner = MObject(data);
    storeFor(owner);
    statusOk(status);
    return owner;
}

bool shaderTypeMatches(const MObject& object, MFn::Type first, MFn::Type second = MFn::kInvalid) {
    MFn::Type type = object.apiType();
    return type == first || (second != MFn::kInvalid && type == second);
}

} // namespace

// ---------------------------------------------------------------------------------------------------------------------
// MFnLambertShader

MFnLambertShader::MFnLambertShader() : MFnDependencyNode() {}
MFnLambertShader::MFnLambertShader(MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kLambert) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnLambertShader::MFnLambertShader(const MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kLambert) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnLambertShader::~MFnLambertShader() {}
MFn::Type MFnLambertShader::type() const { return MFn::kLambert; }
const char* MFnLambertShader::className() { return "MFnLambertShader"; }

MObject MFnLambertShader::create(bool, MStatus* status) {
    MObject object;
    makeShader(MFn::kLambert, "lambert", object, status);
    obj_ = object;
    return object;
}

short MFnLambertShader::refractedRayDepthLimit(MStatus* status) const {
    return static_cast<short>(getFloat(obj_, "refractedRayDepthLimit", 0.0f, status));
}
MStatus MFnLambertShader::setRefractedRayDepthLimit(const short& value) {
    return setFloat(obj_, "refractedRayDepthLimit", value);
}
float MFnLambertShader::refractiveIndex(MStatus* status) const {
    return getFloat(obj_, "refractiveIndex", 1.0f, status);
}
MStatus MFnLambertShader::setRefractiveIndex(const float& value) {
    return setFloat(obj_, "refractiveIndex", value);
}
bool MFnLambertShader::rtRefractedColor(MStatus* status) const {
    return getBool(obj_, "rtRefractedColor", false, status);
}
MStatus MFnLambertShader::setRtRefractedColor(const bool& value) {
    return setBool(obj_, "rtRefractedColor", value);
}
float MFnLambertShader::diffuseCoeff(MStatus* status) const {
    return getFloat(obj_, "diffuseCoeff", 0.8f, status);
}
MStatus MFnLambertShader::setDiffuseCoeff(const float& value) { return setFloat(obj_, "diffuseCoeff", value); }
MColor MFnLambertShader::color(MStatus* status) const {
    return getColor(obj_, "color", MColor(0.5f, 0.5f, 0.5f), status);
}
MStatus MFnLambertShader::setColor(const MColor& value) { return storeSetColor(obj_, "color", value); }
MColor MFnLambertShader::transparency(MStatus* status) const {
    return getColor(obj_, "transparency", MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnLambertShader::setTransparency(const MColor& value) { return storeSetColor(obj_, "transparency", value); }
MColor MFnLambertShader::ambientColor(MStatus* status) const {
    return getColor(obj_, "ambientColor", MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnLambertShader::setAmbientColor(const MColor& value) { return storeSetColor(obj_, "ambientColor", value); }
MColor MFnLambertShader::incandescence(MStatus* status) const {
    return getColor(obj_, "incandescence", MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnLambertShader::setIncandescence(const MColor& value) { return storeSetColor(obj_, "incandescence", value); }
float MFnLambertShader::translucenceCoeff(MStatus* status) const {
    return getFloat(obj_, "translucenceCoeff", 0.0f, status);
}
MStatus MFnLambertShader::setTranslucenceCoeff(const float& value) {
    return setFloat(obj_, "translucenceCoeff", value);
}
float MFnLambertShader::glowIntensity(MStatus* status) const {
    return getFloat(obj_, "glowIntensity", 0.0f, status);
}
MStatus MFnLambertShader::setGlowIntensity(const float& value) { return setFloat(obj_, "glowIntensity", value); }
bool MFnLambertShader::hideSource(MStatus* status) const {
    return getBool(obj_, "hideSource", false, status);
}
MStatus MFnLambertShader::setHideSource(const bool& value) { return setBool(obj_, "hideSource", value); }

// ---------------------------------------------------------------------------------------------------------------------
// MFnReflectShader

MFnReflectShader::MFnReflectShader() : MFnLambertShader() {}
MFnReflectShader::MFnReflectShader(MObject& object, MStatus* status) : MFnLambertShader(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kReflect, MFn::kPhong) ? MStatus(MS::kSuccess)
                                                                                : MStatus(MS::kInvalidParameter);
}
MFnReflectShader::MFnReflectShader(const MObject& object, MStatus* status) : MFnLambertShader(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kReflect, MFn::kPhong) ? MStatus(MS::kSuccess)
                                                                                : MStatus(MS::kInvalidParameter);
}
MFnReflectShader::~MFnReflectShader() {}
MFn::Type MFnReflectShader::type() const { return MFn::kReflect; }
const char* MFnReflectShader::className() { return "MFnReflectShader"; }

short MFnReflectShader::reflectedRayDepthLimit(MStatus* status) const {
    return static_cast<short>(getFloat(obj_, "reflectedRayDepthLimit", 0.0f, status));
}
MStatus MFnReflectShader::setReflectedRayDepthLimit(const short& value) {
    return setFloat(obj_, "reflectedRayDepthLimit", value);
}
MColor MFnReflectShader::specularColor(MStatus* status) const {
    return getColor(obj_, "specularColor", MColor(0.5f, 0.5f, 0.5f), status);
}
MStatus MFnReflectShader::setSpecularColor(const MColor& value) { return storeSetColor(obj_, "specularColor", value); }
float MFnReflectShader::reflectivity(MStatus* status) const {
    return getFloat(obj_, "reflectivity", 0.5f, status);
}
MStatus MFnReflectShader::setReflectivity(const float& value) { return setFloat(obj_, "reflectivity", value); }
MColor MFnReflectShader::reflectedColor(MStatus* status) const {
    return getColor(obj_, "reflectedColor", MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnReflectShader::setReflectedColor(const MColor& value) { return storeSetColor(obj_, "reflectedColor", value); }

// ---------------------------------------------------------------------------------------------------------------------
// MFnPhongShader

MFnPhongShader::MFnPhongShader() : MFnReflectShader() {}
MFnPhongShader::MFnPhongShader(MObject& object, MStatus* status) : MFnReflectShader(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kPhong) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnPhongShader::MFnPhongShader(const MObject& object, MStatus* status) : MFnReflectShader(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kPhong) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnPhongShader::~MFnPhongShader() {}
MFn::Type MFnPhongShader::type() const { return MFn::kPhong; }
const char* MFnPhongShader::className() { return "MFnPhongShader"; }

MObject MFnPhongShader::create(bool, MStatus* status) {
    MObject object;
    makeShader(MFn::kPhong, "phong", object, status);
    obj_ = object;
    return object;
}
float MFnPhongShader::cosPower(MStatus* status) const { return getFloat(obj_, "cosPower", 20.0f, status); }
MStatus MFnPhongShader::setCosPower(const float& value) { return setFloat(obj_, "cosPower", value); }

// ---------------------------------------------------------------------------------------------------------------------
// MFnAnisotropyShader

MFnAnisotropyShader::MFnAnisotropyShader() : MFnDependencyNode() {}
MFnAnisotropyShader::MFnAnisotropyShader(MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kAnisotropy) ? MStatus(MS::kSuccess)
                                                                     : MStatus(MS::kInvalidParameter);
}
MFnAnisotropyShader::MFnAnisotropyShader(const MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kAnisotropy) ? MStatus(MS::kSuccess)
                                                                     : MStatus(MS::kInvalidParameter);
}
MFnAnisotropyShader::~MFnAnisotropyShader() {}
MFn::Type MFnAnisotropyShader::type() const { return MFn::kAnisotropy; }

MObject MFnAnisotropyShader::create(bool, MStatus* status) {
    MObject object;
    makeShader(MFn::kAnisotropy, "anisotropy", object, status);
    obj_ = object;
    return object;
}

MColor MFnAnisotropyShader::tangentUCamera(MStatus* status) const {
    return getColor(obj_, "tangentUCamera", MColor(1.0f, 1.0f, 1.0f), status);
}
MStatus MFnAnisotropyShader::setTangentUCamera(const MColor& value) {
    return storeSetColor(obj_, "tangentUCamera", value);
}
MColor MFnAnisotropyShader::tangentVCamera(MStatus* status) const {
    return getColor(obj_, "tangentVCamera", MColor(1.0f, 1.0f, 1.0f), status);
}
MStatus MFnAnisotropyShader::setTangentVCamera(const MColor& value) {
    return storeSetColor(obj_, "tangentVCamera", value);
}
float MFnAnisotropyShader::correlationX(MStatus* status) const {
    return getFloat(obj_, "correlationX", 0.0f, status);
}
MStatus MFnAnisotropyShader::setCorrelationX(const float& value) { return setFloat(obj_, "correlationX", value); }
float MFnAnisotropyShader::correlationY(MStatus* status) const {
    return getFloat(obj_, "correlationY", 0.0f, status);
}
MStatus MFnAnisotropyShader::setCorrelationY(const float& value) { return setFloat(obj_, "correlationY", value); }
float MFnAnisotropyShader::roughness(MStatus* status) const { return getFloat(obj_, "roughness", 0.5f, status); }
MStatus MFnAnisotropyShader::setRoughness(const float& value) { return setFloat(obj_, "roughness", value); }
float MFnAnisotropyShader::rotateAngle(MStatus* status) const {
    return getFloat(obj_, "rotateAngle", 0.0f, status);
}
MStatus MFnAnisotropyShader::setRotateAngle(const float& value) { return setFloat(obj_, "rotateAngle", value); }
float MFnAnisotropyShader::refractiveIndex(MStatus* status) const {
    return getFloat(obj_, "refractiveIndex", 1.0f, status);
}
MStatus MFnAnisotropyShader::setRefractiveIndex(const float& value) { return setFloat(obj_, "refractiveIndex", value); }
bool MFnAnisotropyShader::anisotropicReflectivity(MStatus* status) const {
    return getBool(obj_, "anisotropicReflectivity", false, status);
}
MStatus MFnAnisotropyShader::setAnisotropicReflectivity(const bool& value) {
    return setBool(obj_, "anisotropicReflectivity", value);
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnBlinnShader

MFnBlinnShader::MFnBlinnShader() : MFnReflectShader() {}
MFnBlinnShader::MFnBlinnShader(MObject& object, MStatus* status) : MFnReflectShader(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kBlinn) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnBlinnShader::MFnBlinnShader(const MObject& object, MStatus* status) : MFnReflectShader(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kBlinn) ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnBlinnShader::~MFnBlinnShader() {}
MFn::Type MFnBlinnShader::type() const { return MFn::kBlinn; }
const char* MFnBlinnShader::className() { return "MFnBlinnShader"; }

MObject MFnBlinnShader::create(bool, MStatus* status) {
    MObject object;
    makeShader(MFn::kBlinn, "blinn", object, status);
    obj_ = object;
    return object;
}
float MFnBlinnShader::eccentricity(MStatus* status) const {
    return getFloat(obj_, "eccentricity", 0.3f, status);
}
MStatus MFnBlinnShader::setEccentricity(const float& value) { return setFloat(obj_, "eccentricity", value); }
float MFnBlinnShader::specularRollOff(MStatus* status) const {
    return getFloat(obj_, "specularRollOff", 0.7f, status);
}
MStatus MFnBlinnShader::setSpecularRollOff(const float& value) { return setFloat(obj_, "specularRollOff", value); }

// ---------------------------------------------------------------------------------------------------------------------
// MFnPhongEShader

MFnPhongEShader::MFnPhongEShader() : MFnDependencyNode() {}
MFnPhongEShader::MFnPhongEShader(MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kPhongExplorer) ? MStatus(MS::kSuccess)
                                                                        : MStatus(MS::kInvalidParameter);
}
MFnPhongEShader::MFnPhongEShader(const MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kPhongExplorer) ? MStatus(MS::kSuccess)
                                                                        : MStatus(MS::kInvalidParameter);
}
MFnPhongEShader::~MFnPhongEShader() {}
MFn::Type MFnPhongEShader::type() const { return MFn::kPhongExplorer; }
const char* MFnPhongEShader::className() { return "MFnPhongEShader"; }

MObject MFnPhongEShader::create(bool, MStatus* status) {
    MObject object;
    makeShader(MFn::kPhongExplorer, "phongE", object, status);
    obj_ = object;
    return object;
}
float MFnPhongEShader::roughness(MStatus* status) const { return getFloat(obj_, "roughness", 0.5f, status); }
MStatus MFnPhongEShader::setRoughness(const float& value) { return setFloat(obj_, "roughness", value); }
float MFnPhongEShader::highlightSize(MStatus* status) const {
    return getFloat(obj_, "highlightSize", 0.5f, status);
}
MStatus MFnPhongEShader::setHighlightSize(const float& value) { return setFloat(obj_, "highlightSize", value); }
MColor MFnPhongEShader::whiteness(MStatus* status) const {
    return getColor(obj_, "whiteness", MColor(1.0f, 1.0f, 1.0f), status);
}
MStatus MFnPhongEShader::setWhiteness(const MColor& value) { return storeSetColor(obj_, "whiteness", value); }

// ---------------------------------------------------------------------------------------------------------------------
// MFnLayeredShader

MFnLayeredShader::MFnLayeredShader() : MFnDependencyNode() {}
MFnLayeredShader::MFnLayeredShader(MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kLayeredShader) ? MStatus(MS::kSuccess)
                                                                        : MStatus(MS::kInvalidParameter);
}
MFnLayeredShader::MFnLayeredShader(const MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status) *status = shaderTypeMatches(object, MFn::kLayeredShader) ? MStatus(MS::kSuccess)
                                                                        : MStatus(MS::kInvalidParameter);
}
MFnLayeredShader::~MFnLayeredShader() {}
MFn::Type MFnLayeredShader::type() const { return MFn::kLayeredShader; }
const char* MFnLayeredShader::className() { return "MFnLayeredShader"; }

MObject MFnLayeredShader::create(bool, MStatus* status) {
    MObject object;
    makeShader(MFn::kLayeredShader, "layeredShader", object, status);
    obj_ = object;
    return object;
}
short MFnLayeredShader::compositingFlag(MStatus* status) const {
    return static_cast<short>(getFloat(obj_, "compositingFlag", 0.0f, status));
}
MStatus MFnLayeredShader::setCompositingFlag(const short& value) { return setFloat(obj_, "compositingFlag", value); }

namespace {
std::string layerKey(const char* prefix, unsigned int index) {
    return std::string(prefix) + std::to_string(index);
}
} // namespace

MColor MFnLayeredShader::color(unsigned int index, MStatus* status) const {
    return getColor(obj_, layerKey("color", index).c_str(), MColor(0.5f, 0.5f, 0.5f), status);
}
MStatus MFnLayeredShader::setColor(const MColor& value, unsigned int index) {
    return storeSetColor(obj_, layerKey("color", index).c_str(), value);
}
MColor MFnLayeredShader::transparency(unsigned int index, MStatus* status) const {
    return getColor(obj_, layerKey("transparency", index).c_str(), MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnLayeredShader::setTransparency(const MColor& value, unsigned int index) {
    return storeSetColor(obj_, layerKey("transparency", index).c_str(), value);
}
MColor MFnLayeredShader::glowColor(unsigned int index, MStatus* status) const {
    return getColor(obj_, layerKey("glowColor", index).c_str(), MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnLayeredShader::setGlowColor(const MColor& value, unsigned int index) {
    return storeSetColor(obj_, layerKey("glowColor", index).c_str(), value);
}
MColor MFnLayeredShader::hardwareColor(MStatus* status) const {
    return getColor(obj_, "hardwareColor", MColor(0.5f, 0.5f, 0.5f), status);
}
MStatus MFnLayeredShader::setHardwareColor(const MColor& value) {
    return storeSetColor(obj_, "hardwareColor", value);
}
MColor MFnLayeredShader::hardwareShader(MStatus* status) const {
    return getColor(obj_, "hardwareShader", MColor(0.0f, 0.0f, 0.0f), status);
}
MStatus MFnLayeredShader::setHardwareShader(const MColor& value) {
    return storeSetColor(obj_, "hardwareShader", value);
}
