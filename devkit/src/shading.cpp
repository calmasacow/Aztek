// MFnStandardSurfaceShader: the standard-surface material's function set. The values live on the host's standardSurface
// node in camelCase attributes; with no host, the kit keeps the same attributes itself so a plug-in can be exercised.

#include "internal.h"

#include <map>

namespace {

// The reference software's defaults for the standard-surface channels. They are also what the host's node holds.
struct Default {
    const char* name;
    float value;
    bool colour;
};

const Default kDefaults[] = {
    {"base", 1.0f, false},
    {"baseColor", 0.8f, true},
    {"diffuseRoughness", 0.0f, false},
    {"metalness", 0.0f, false},
    {"specular", 1.0f, false},
    {"specularColor", 1.0f, true},
    {"specularRoughness", 0.2f, false},
    {"specularIOR", 1.5f, false},
    {"specularAnisotropy", 0.0f, false},
    {"specularRotation", 0.0f, false},
    {"transmission", 0.0f, false},
    {"transmissionColor", 1.0f, true},
    {"transmissionDepth", 0.0f, false},
    {"transmissionScatter", 0.0f, true},
    {"transmissionScatterAnisotropy", 0.0f, false},
    {"transmissionDispersion", 0.0f, false},
    {"transmissionExtraRoughness", 0.0f, false},
    {"subsurface", 0.0f, false},
    {"subsurfaceColor", 1.0f, true},
    {"subsurfaceRadius", 1.0f, true},
    {"subsurfaceScale", 1.0f, false},
    {"subsurfaceAnisotropy", 0.0f, false},
    {"coat", 0.0f, false},
    {"coatColor", 1.0f, true},
    {"coatRoughness", 0.1f, false},
    {"coatIOR", 1.5f, false},
    {"coatAnisotropy", 0.0f, false},
    {"coatRotation", 0.0f, false},
    {"coatAffectColor", 0.0f, false},
    {"coatAffectRoughness", 0.0f, false},
    {"sheen", 0.0f, false},
    {"sheenColor", 1.0f, true},
    {"sheenRoughness", 0.3f, false},
    {"emission", 0.0f, false},
    {"emissionColor", 1.0f, true},
    {"thinFilmThickness", 0.0f, false},
    {"thinFilmIOR", 1.5f, false},
    {"opacity", 1.0f, true},
};

struct Store {
    std::map<std::string, float> floats;
    std::map<std::string, MColor> colours;
    std::map<std::string, bool> bools;
};

std::map<std::string, Store>& registry() {
    static std::map<std::string, Store> data;
    return data;
}

std::map<std::string, MObject>& objects() {
    static std::map<std::string, MObject> found;
    return found;
}

std::string objectKey(const MObject& object) {
    std::shared_ptr<az::ObjectData> data = object.azData();
    if (!data) return "";
    if (data->node >= 0) return "n" + std::to_string(data->node);
    return "o" + std::to_string(reinterpret_cast<std::uintptr_t>(data.get()));
}

bool isLocalShader(const MObject& object) {
    return !object.isNull() && az::nodeOf(object) < 0 && object.apiType() == MFn::kStandardSurface;
}

Store& storeFor(const MObject& object) {
    std::string key = objectKey(object);
    Store& store = registry()[key];
    if (store.floats.empty()) {
        for (const Default& d : kDefaults) {
            if (d.colour)
                store.colours[d.name] = MColor(d.value, d.value, d.value);
            else
                store.floats[d.name] = d.value;
        }
        store.bools["thinWalled"] = false;
    }
    objects()[key] = object;
    return store;
}

void ok(MStatus* status) {
    if (status) *status = MS::kSuccess;
}

void bad(MStatus* status) {
    if (status) *status = MS::kFailure;
}

// The host attribute behind a channel, or a null plug when the object is not a host node.
MPlug hostPlug(const MObject& object, const char* name, MStatus* status) {
    MFnDependencyNode fn(object);
    MStatus s;
    MPlug plug = fn.findPlug(MString(name), false, &s);
    if (s != MS::kSuccess || plug.isNull()) {
        bad(status);
        return MPlug();
    }
    ok(status);
    return plug;
}

} // namespace

MFnStandardSurfaceShader::MFnStandardSurfaceShader() : MFnDependencyNode() {}

MFnStandardSurfaceShader::MFnStandardSurfaceShader(MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status && *status != MS::kSuccess && isLocalShader(object)) {
        obj_ = object;
        *status = MS::kSuccess;
    }
    if (isLocalShader(object)) storeFor(object);
}

MFnStandardSurfaceShader::MFnStandardSurfaceShader(const MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status && *status != MS::kSuccess && isLocalShader(object)) {
        obj_ = object;
        *status = MS::kSuccess;
    }
    if (isLocalShader(object)) storeFor(object);
}

MFnStandardSurfaceShader::~MFnStandardSurfaceShader() {}

MFn::Type MFnStandardSurfaceShader::type() const { return MFn::kStandardSurface; }

MObject MFnStandardSurfaceShader::create(bool UIvisible, MStatus* status) {
    (void)UIvisible;
    MObject object;
    if (az::host) {
        object = MFnDependencyNode::create(MString("standardSurface"), status);
        if (!object.isNull()) {
            obj_ = object;
            return object;
        }
    }
    // No host (or no standardSurface in it): the kit-owned node keeps the channels itself.
    static unsigned int serial = 0;
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kStandardSurface;
    data->str = "standardSurface" + std::to_string(++serial);
    object = MObject(data);
    obj_ = object;
    storeFor(object);
    ok(status);
    return object;
}

MPlug MFnStandardSurfaceShader::attributePlug(const char* name, MStatus* status) const {
    if (isLocalShader(obj_)) {
        bad(status);
        return MPlug();
    }
    return hostPlug(obj_, name, status);
}

float MFnStandardSurfaceShader::getFloat(const char* name, MStatus* status) const {
    if (isLocalShader(obj_)) {
        ok(status);
        return storeFor(obj_).floats[name];
    }
    MStatus s;
    MPlug plug = attributePlug(name, &s);
    if (s != MS::kSuccess) return 0.0f;
    float value = plug.asFloat(&s);
    if (s != MS::kSuccess) {
        bad(status);
        return 0.0f;
    }
    ok(status);
    return value;
}

MStatus MFnStandardSurfaceShader::setFloat(const char* name, float value) {
    if (isLocalShader(obj_)) {
        storeFor(obj_).floats[name] = value;
        return MStatus(MS::kSuccess);
    }
    MStatus s;
    MPlug plug = attributePlug(name, &s);
    if (s != MS::kSuccess) return s;
    return plug.setFloat(value);
}

MColor MFnStandardSurfaceShader::getColor(const char* name, MStatus* status) const {
    if (isLocalShader(obj_)) {
        ok(status);
        return storeFor(obj_).colours[name];
    }
    MStatus s;
    MPlug plug = attributePlug(name, &s);
    if (s != MS::kSuccess) return MColor();
    MColor colour;
    for (unsigned int i = 0; i < 3; ++i) {
        MPlug child = plug.child(i);
        if (child.isNull()) {
            bad(status);
            return MColor();
        }
        colour[i] = child.asFloat(&s);
        if (s != MS::kSuccess) {
            bad(status);
            return MColor();
        }
    }
    ok(status);
    return colour;
}

MStatus MFnStandardSurfaceShader::setColor(const char* name, const MColor& value) {
    if (isLocalShader(obj_)) {
        storeFor(obj_).colours[name] = value;
        return MStatus(MS::kSuccess);
    }
    MStatus s;
    MPlug plug = attributePlug(name, &s);
    if (s != MS::kSuccess) return s;
    for (unsigned int i = 0; i < 3; ++i) {
        MPlug child = plug.child(i);
        if (child.isNull()) return MStatus(MS::kFailure);
        MStatus childStatus = child.setFloat(value[i]);
        if (childStatus != MS::kSuccess) return childStatus;
    }
    return MStatus(MS::kSuccess);
}

bool MFnStandardSurfaceShader::getBool(const char* name, MStatus* status) const {
    if (isLocalShader(obj_)) {
        ok(status);
        return storeFor(obj_).bools[name];
    }
    MStatus s;
    MPlug plug = attributePlug(name, &s);
    if (s != MS::kSuccess) return false;
    bool value = plug.asBool(&s);
    if (s != MS::kSuccess) {
        bad(status);
        return false;
    }
    ok(status);
    return value;
}

MStatus MFnStandardSurfaceShader::setBool(const char* name, bool value) {
    if (isLocalShader(obj_)) {
        storeFor(obj_).bools[name] = value;
        return MStatus(MS::kSuccess);
    }
    MStatus s;
    MPlug plug = attributePlug(name, &s);
    if (s != MS::kSuccess) return s;
    return plug.setBool(value);
}

#define AZ_SS_FLOAT(Getter, Setter, Attr) \
    float MFnStandardSurfaceShader::Getter(MStatus* st) const { return getFloat(Attr, st); } \
    MStatus MFnStandardSurfaceShader::Setter(const float& v) { return setFloat(Attr, v); }
#define AZ_SS_COLOR(Getter, Setter, Attr) \
    MColor MFnStandardSurfaceShader::Getter(MStatus* st) const { return getColor(Attr, st); } \
    MStatus MFnStandardSurfaceShader::Setter(const MColor& v) { return setColor(Attr, v); }

AZ_SS_FLOAT(base, setBase, "base")
AZ_SS_COLOR(baseColor, setBaseColor, "baseColor")
AZ_SS_FLOAT(diffuseRoughness, setDiffuseRoughness, "diffuseRoughness")
AZ_SS_FLOAT(metalness, setMetalness, "metalness")
AZ_SS_FLOAT(specular, setSpecular, "specular")
AZ_SS_COLOR(specularColor, setSpecularColor, "specularColor")
AZ_SS_FLOAT(specularRoughness, setSpecularRoughness, "specularRoughness")
AZ_SS_FLOAT(specularIOR, setSpecularIOR, "specularIOR")
AZ_SS_FLOAT(specularAnisotropy, setSpecularAnisotropy, "specularAnisotropy")
AZ_SS_FLOAT(specularRotation, setSpecularRotation, "specularRotation")
AZ_SS_FLOAT(transmission, setTransmission, "transmission")
AZ_SS_COLOR(transmissionColor, setTransmissionColor, "transmissionColor")
AZ_SS_FLOAT(transmissionDepth, setTransmissionDepth, "transmissionDepth")
AZ_SS_COLOR(transmissionScatter, setTransmissionScatter, "transmissionScatter")
AZ_SS_FLOAT(transmissionScatterAnisotropy, setTransmissionScatterAnisotropy, "transmissionScatterAnisotropy")
AZ_SS_FLOAT(transmissionDispersion, setTransmissionDispersion, "transmissionDispersion")
AZ_SS_FLOAT(transmissionExtraRoughness, setTransmissionExtraRoughness, "transmissionExtraRoughness")
AZ_SS_FLOAT(subsurface, setSubsurface, "subsurface")
AZ_SS_COLOR(subsurfaceColor, setSubsurfaceColor, "subsurfaceColor")
AZ_SS_COLOR(subsurfaceRadius, setSubsurfaceRadius, "subsurfaceRadius")
AZ_SS_FLOAT(subsurfaceScale, setSubsurfaceScale, "subsurfaceScale")
AZ_SS_FLOAT(subsurfaceAnisotropy, setSubsurfaceAnisotropy, "subsurfaceAnisotropy")
AZ_SS_FLOAT(coat, setCoat, "coat")
AZ_SS_COLOR(coatColor, setCoatColor, "coatColor")
AZ_SS_FLOAT(coatRoughness, setCoatRoughness, "coatRoughness")
AZ_SS_FLOAT(coatIOR, setCoatIOR, "coatIOR")
AZ_SS_FLOAT(coatAnisotropy, setCoatAnisotropy, "coatAnisotropy")
AZ_SS_FLOAT(coatRotation, setCoatRotation, "coatRotation")
AZ_SS_FLOAT(coatAffectColor, setCoatAffectColor, "coatAffectColor")
AZ_SS_FLOAT(coatAffectRoughness, setCoatAffectRoughness, "coatAffectRoughness")
AZ_SS_FLOAT(sheen, setSheen, "sheen")
AZ_SS_COLOR(sheenColor, setSheenColor, "sheenColor")
AZ_SS_FLOAT(sheenRoughness, setSheenRoughness, "sheenRoughness")
AZ_SS_FLOAT(emission, setEmission, "emission")
AZ_SS_COLOR(emissionColor, setEmissionColor, "emissionColor")
AZ_SS_FLOAT(thinFilmThickness, setThinFilmThickness, "thinFilmThickness")
AZ_SS_FLOAT(thinFilmIOR, setThinFilmIOR, "thinFilmIOR")
AZ_SS_COLOR(opacity, setOpacity, "opacity")

bool MFnStandardSurfaceShader::thinWalled(MStatus* st) const { return getBool("thinWalled", st); }
MStatus MFnStandardSurfaceShader::setThinWalled(const bool& v) { return setBool("thinWalled", v); }

#undef AZ_SS_FLOAT
#undef AZ_SS_COLOR
