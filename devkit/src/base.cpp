// Aztek plug-in kit: JSON, calls to the host, MStatus, MString, MTypeId, MObject, units.
#include "internal.h"
#include <algorithm>
#include <chrono>

#if defined(_MSC_VER)
#include <intrin.h>
#endif

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <sstream>
#include <stdexcept>

namespace az {

const AzHost* host = 0;
void* pluginToken = 0;
MTime::Unit uiTimeUnit = MTime::k24FPS;

static std::string& lastErrorText() {
    static thread_local std::string e;
    return e;
}

std::string lastError() { return lastErrorText(); }

// ---------------------------------------------------------------------------------------------------------------------
// JSON

static const Json kNullJson;

double Json::num(double fallback) const {
    if (k_ == Number || k_ == Bool) return n_;
    if (k_ == String) {
        char* end = 0;
        double v = strtod(s_.c_str(), &end);
        if (end && end != s_.c_str()) return v;
    }
    return fallback;
}

bool Json::truth() const {
    switch (k_) {
    case Bool:
    case Number: return n_ != 0;
    case String: return !s_.empty() && s_ != "0" && s_ != "false";
    case Array: return !a_.empty();
    case Object: return !o_.empty();
    default: return false;
    }
}

const Json& Json::operator[](size_t i) const { return k_ == Array && i < a_.size() ? a_[i] : kNullJson; }

const Json& Json::operator[](const std::string& key) const {
    if (k_ != Object) return kNullJson;
    std::map<std::string, Json>::const_iterator it = o_.find(key);
    return it == o_.end() ? kNullJson : it->second;
}

std::string Json::text() const { return k_ == String ? s_ : dump(); }

static void dumpString(std::string& out, const std::string& s) {
    out += '"';
    for (size_t i = 0; i < s.size(); ++i) {
        unsigned char c = (unsigned char)s[i];
        switch (c) {
        case '"': out += "\\\""; break;
        case '\\': out += "\\\\"; break;
        case '\n': out += "\\n"; break;
        case '\r': out += "\\r"; break;
        case '\t': out += "\\t"; break;
        default:
            if (c < 0x20) {
                char buf[8];
                snprintf(buf, sizeof buf, "\\u%04x", c);
                out += buf;
            } else {
                out += (char)c;
            }
        }
    }
    out += '"';
}

static void dumpTo(std::string& out, const Json& j) {
    switch (j.kind()) {
    case Json::Null: out += "null"; break;
    case Json::Bool: out += j.truth() ? "true" : "false"; break;
    case Json::Number: {
        double v = j.num();
        if (!std::isfinite(v)) {
            out += "null";
        } else if (v == std::floor(v) && std::fabs(v) < 9e15) {
            char buf[32];
            snprintf(buf, sizeof buf, "%lld", (long long)v);
            out += buf;
        } else {
            char buf[40];
            snprintf(buf, sizeof buf, "%.17g", v);
            out += buf;
        }
        break;
    }
    case Json::String: dumpString(out, j.str()); break;
    case Json::Array: {
        out += '[';
        for (size_t i = 0; i < j.size(); ++i) {
            if (i) out += ',';
            dumpTo(out, j[i]);
        }
        out += ']';
        break;
    }
    case Json::Object: {
        out += '{';
        bool first = true;
        for (std::map<std::string, Json>::const_iterator it = j.fields().begin(); it != j.fields().end(); ++it) {
            if (!first) out += ',';
            first = false;
            dumpString(out, it->first);
            out += ':';
            dumpTo(out, it->second);
        }
        out += '}';
        break;
    }
    }
}

std::string Json::dump() const {
    std::string out;
    dumpTo(out, *this);
    return out;
}

namespace {
struct Parser {
    const char* p;
    const char* end;
    void ws() {
        while (p < end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')) ++p;
    }
    static void utf8(std::string& out, unsigned cp) {
        if (cp < 0x80) {
            out += (char)cp;
        } else if (cp < 0x800) {
            out += (char)(0xC0 | (cp >> 6));
            out += (char)(0x80 | (cp & 0x3F));
        } else if (cp < 0x10000) {
            out += (char)(0xE0 | (cp >> 12));
            out += (char)(0x80 | ((cp >> 6) & 0x3F));
            out += (char)(0x80 | (cp & 0x3F));
        } else {
            out += (char)(0xF0 | (cp >> 18));
            out += (char)(0x80 | ((cp >> 12) & 0x3F));
            out += (char)(0x80 | ((cp >> 6) & 0x3F));
            out += (char)(0x80 | (cp & 0x3F));
        }
    }
    unsigned hex4() {
        unsigned v = 0;
        for (int i = 0; i < 4 && p < end; ++i, ++p) {
            char c = *p;
            v <<= 4;
            if (c >= '0' && c <= '9') v |= c - '0';
            else if (c >= 'a' && c <= 'f') v |= c - 'a' + 10;
            else if (c >= 'A' && c <= 'F') v |= c - 'A' + 10;
        }
        return v;
    }
    std::string str() {
        std::string out;
        ++p;
        while (p < end && *p != '"') {
            if (*p == '\\' && p + 1 < end) {
                ++p;
                char c = *p++;
                switch (c) {
                case 'n': out += '\n'; break;
                case 't': out += '\t'; break;
                case 'r': out += '\r'; break;
                case 'b': out += '\b'; break;
                case 'f': out += '\f'; break;
                case 'u': {
                    unsigned cp = hex4();
                    if (cp >= 0xD800 && cp < 0xDC00 && p + 1 < end && p[0] == '\\' && p[1] == 'u') {
                        p += 2;
                        unsigned lo = hex4();
                        cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                    }
                    utf8(out, cp);
                    break;
                }
                default: out += c;
                }
            } else {
                out += *p++;
            }
        }
        if (p < end) ++p;
        return out;
    }
    Json value() {
        ws();
        if (p >= end) return Json();
        char c = *p;
        if (c == '{') {
            ++p;
            Json o = Json::object();
            ws();
            if (p < end && *p == '}') { ++p; return o; }
            while (p < end) {
                ws();
                if (p >= end || *p != '"') break;
                std::string k = str();
                ws();
                if (p < end && *p == ':') ++p;
                o.set(k, value());
                ws();
                if (p < end && *p == ',') { ++p; continue; }
                if (p < end && *p == '}') { ++p; break; }
                break;
            }
            return o;
        }
        if (c == '[') {
            ++p;
            Json a = Json::array();
            ws();
            if (p < end && *p == ']') { ++p; return a; }
            while (p < end) {
                a.push(value());
                ws();
                if (p < end && *p == ',') { ++p; continue; }
                if (p < end && *p == ']') { ++p; break; }
                break;
            }
            return a;
        }
        if (c == '"') return Json(str());
        if (!strncmp(p, "true", 4)) { p += 4; return Json(true); }
        if (!strncmp(p, "false", 5)) { p += 5; return Json(false); }
        if (!strncmp(p, "null", 4)) { p += 4; return Json(); }
        char* stop = 0;
        double v = strtod(p, &stop);
        if (stop == p) { ++p; return Json(); }
        p = stop;
        return Json(v);
    }
};
}

Json Json::parse(const std::string& text) {
    Parser ps;
    ps.p = text.c_str();
    ps.end = ps.p + text.size();
    return ps.value();
}

// ---------------------------------------------------------------------------------------------------------------------
// Calls

std::string take(char* s) {
    if (!s) return std::string();
    std::string out(s);
    if (host) host->string_free(s);
    return out;
}

MStatus fail(MStatus::MStatusCode code, const std::string& message) {
    lastErrorText() = message;
    MStatus st(code);
    st.setErrorString(MString(message.c_str()));
    return st;
}

static Json answer(char* raw, MStatus* status) {
    Json j = Json::parse(take(raw));
    if (j.has("error")) {
        std::string e = j["error"].text();
        MStatus::MStatusCode code = MStatus::kFailure;
        if (e.find("kInvalidParameter") != std::string::npos) code = MStatus::kInvalidParameter;
        if (e.find("kNotImplemented") != std::string::npos) code = MStatus::kNotImplemented;
        MStatus st = fail(code, e);
        if (status) *status = st;
        return Json();
    }
    if (status) *status = MS::kSuccess;
    return j["ok"];
}

SceneStandIn& sceneStandIn() {
    static thread_local SceneStandIn s = 0;
    return s;
}

Json query(const char* op, const Json& args, MStatus* status) {
    if (SceneStandIn s = sceneStandIn()) {
        Json out;
        if (s(true, op, args, Json(), out, status)) return out;
    }
    if (!host) { if (status) *status = fail(MStatus::kFailure, "not loaded"); return Json(); }
    return answer(host->query(op, args.dump().c_str()), status);
}

Json command(const char* name, const Json& args, const Json& flags, MStatus* status) {
    if (!host) { if (status) *status = fail(MStatus::kFailure, "not loaded"); return Json(); }
    Json a = args.isArray() ? args : Json::array();
    if (!args.isArray() && !args.isNull()) a.push(args);
    if (SceneStandIn s = sceneStandIn()) {
        Json out;
        if (s(false, name, a, flags, out, status)) return out;
    }
    return answer(host->command(name, a.dump().c_str(), flags.isObject() ? flags.dump().c_str() : "{}"), status);
}

Json mel(const std::string& src, MStatus* status, bool undoEnabled) {
    if (!host) { if (status) *status = fail(MStatus::kFailure, "not loaded"); return Json(); }
    return answer(undoEnabled ? host->mel(src.c_str()) : host->script_without_undo(src.c_str(), 0), status);
}

Json python(const std::string& src, MStatus* status, bool undoEnabled) {
    if (!host) { if (status) *status = fail(MStatus::kFailure, "not loaded"); return Json(); }
    return answer(undoEnabled ? host->python(src.c_str()) : host->script_without_undo(src.c_str(), 1), status);
}

void log(const std::string& text, int kind) {
    if (host) host->log(text.c_str(), kind);
    else std::cerr << text << std::endl;
}

std::string quoted(const std::string& s) {
    std::string out = "\"";
    for (size_t i = 0; i < s.size(); ++i) {
        char c = s[i];
        if (c == '"' || c == '\\') out += '\\';
        if (c == '\n') { out += "\\n"; continue; }
        out += c;
    }
    return out + "\"";
}

// ---------------------------------------------------------------------------------------------------------------------
// Nodes as objects

MObject nodeObject(int64_t id) {
    if (id < 0) return MObject();
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = MFn::kDependencyNode;
    d->node = id;
    return MObject(d);
}

MObject attrObject(const std::shared_ptr<AttrSpec>& spec) {
    if (!spec) return MObject();
    std::shared_ptr<ObjectData> d = std::make_shared<ObjectData>();
    d->type = spec->fn;
    d->attr = spec;
    return MObject(d);
}

int64_t nodeOf(const MObject& o) {
    const std::shared_ptr<ObjectData>& d = o.azData();
    return d && d->node >= 0 && !d->attr && d->ids.empty() && !d->complete ? d->node : -1;
}

std::string nodePath(int64_t id) {
    if (id < 0) return std::string();
    Json a = Json::object();
    a.set("id", id);
    Json info = query("node.info", a);
    return info["path"].str();
}

int64_t nodeNamed(const std::string& name) {
    Json a = Json::object();
    a.set("name", name);
    MStatus st;
    Json r = query("node.find", a, &st);
    return r.isNumber() ? r.integer() : -1;
}

struct FnOfType {
    const char* type;
    MFn::Type fn;
};

static const FnOfType kFnOfType[] = {
    {"transform", MFn::kTransform},
    {"joint", MFn::kJoint},
    {"ikHandle", MFn::kIkHandle},
    {"ikEffector", MFn::kIkEffector},
    {"shape", MFn::kShape},
    {"mesh", MFn::kMesh},
    {"nurbsCurve", MFn::kNurbsCurve},
    {"nurbsSurface", MFn::kNurbsSurface},
    {"locator", MFn::kLocator},
    {"camera", MFn::kCamera},
    {"lattice", MFn::kLattice},
    {"geometryFilter", MFn::kGeometryFilt},
    {"skinCluster", MFn::kSkinClusterFilter},
    {"blendShape", MFn::kBlendShape},
    {"cluster", MFn::kCluster},
    {"ffd", MFn::kFFD},
    {"nonLinear", MFn::kNonLinear},
    {"wire", MFn::kWire},
    {"polyTweak", MFn::kPolyTweak},
    {"animCurve", MFn::kAnimCurve},
    {"animCurveTA", MFn::kAnimCurveTimeToAngular},
    {"animCurveTL", MFn::kAnimCurveTimeToDistance},
    {"animCurveTT", MFn::kAnimCurveTimeToTime},
    {"animCurveTU", MFn::kAnimCurveTimeToUnitless},
    {"animCurveUA", MFn::kAnimCurveUnitlessToAngular},
    {"animCurveUL", MFn::kAnimCurveUnitlessToDistance},
    {"animCurveUT", MFn::kAnimCurveUnitlessToTime},
    {"animCurveUU", MFn::kAnimCurveUnitlessToUnitless},
    {"aimConstraint", MFn::kAimConstraint},
    {"orientConstraint", MFn::kOrientConstraint},
    {"parentConstraint", MFn::kParentConstraint},
    {"pointConstraint", MFn::kPointConstraint},
    {"scaleConstraint", MFn::kScaleConstraint},
    {"objectSet", MFn::kSet},
    {"shadingEngine", MFn::kShadingEngine},
    {"lambert", MFn::kLambert},
    {"multiplyDivide", MFn::kMultiplyDivide},
    {"polyCube", MFn::kPolyCube},
    {"polySphere", MFn::kPolySphere},
    {"polyCylinder", MFn::kPolyCylinder},
    {"polyCone", MFn::kPolyCone},
    {"polyPlane", MFn::kPolyMesh},
    {"polyTorus", MFn::kPolyTorus},
    {"displayLayer", MFn::kDisplayLayer},
    {"time", MFn::kTime},
};

static void fnsOfNode(int64_t id, std::vector<MFn::Type>& out) {
    Json a = Json::object();
    a.set("id", id);
    Json info = query("node.info", a);
    if (!info.isObject()) return;
    const Json& chain = info["chain"];
    if (!info["owner"].str().empty()) {
        out.push_back(MFn::kPluginDependNode);
    }
    for (size_t i = 0; i < chain.size(); ++i) {
        const std::string& t = chain[i].str();
        for (size_t k = 0; k < sizeof kFnOfType / sizeof kFnOfType[0]; ++k) {
            if (t == kFnOfType[k].type) out.push_back(kFnOfType[k].fn);
        }
        if (t.compare(0, 4, "poly") == 0 && t != "polyTweak") out.push_back(MFn::kPolyCreator);
        if (t == "geometryFilter" && !info["owner"].str().empty()) out.insert(out.begin(), MFn::kPluginDeformerNode);
        // A plug-in's transform, constraint or shape is what its kind says, before what it is built on.
        if (i == 0 && !info["owner"].str().empty()) {
            std::string base = chain.size() > 1 ? chain[(size_t)1].str() : std::string();
            NodeClass* c = classNamed(t);
            int kind = c ? c->kind : -1;
            if (kind == AZ_NODE_CONSTRAINT) out.insert(out.begin(), MFn::kPluginConstraintNode);
            else if (kind == AZ_NODE_IK_SOLVER) out.insert(out.begin(), MFn::kPluginIkSolver);
            else if (base == "transform") out.insert(out.begin(), MFn::kPluginTransformNode);
            else if (base == "shape") out.insert(out.begin(), MFn::kPluginShape);
        }
        if (t.size() > 10 && t.compare(t.size() - 10, 10, "Constraint") == 0) out.push_back(MFn::kConstraint);
    }
    for (size_t i = 0; i < out.size(); ++i) {
        MFn::Type f = out[i];
        if (f == MFn::kMesh) { out.push_back(MFn::kSurface); out.push_back(MFn::kGeometric); }
        if (f == MFn::kNurbsCurve) { out.push_back(MFn::kCurve); out.push_back(MFn::kGeometric); }
        if (f == MFn::kNurbsSurface) { out.push_back(MFn::kSurface); out.push_back(MFn::kGeometric); }
        if (f >= MFn::kAnimCurveTimeToAngular && f <= MFn::kAnimCurveUnitlessToUnitless) out.push_back(MFn::kAnimCurve);
        if (f == MFn::kPolyCube || f == MFn::kPolySphere || f == MFn::kPolyCylinder || f == MFn::kPolyCone || f == MFn::kPolyMesh || f == MFn::kPolyTorus)
            out.push_back(MFn::kPolyPrimitive);
        if (f == MFn::kSkinClusterFilter || f == MFn::kCluster || f == MFn::kFFD || f == MFn::kWire || f == MFn::kNonLinear) out.push_back(MFn::kWeightGeometryFilt);
        // Every weighted deformer is a geometry filter, a skinCluster too, though Aztek's isn't one underneath.
        if (f == MFn::kWeightGeometryFilt && std::find(out.begin(), out.end(), MFn::kGeometryFilt) == out.end()) out.push_back(MFn::kGeometryFilt);
    }
    if (info["dag"].truth()) out.push_back(MFn::kDagNode);
    out.push_back(MFn::kDependencyNode);
    out.push_back(MFn::kNamedObject);
    out.push_back(MFn::kBase);
}

MFn::Type fnOfNode(int64_t id) {
    std::vector<MFn::Type> fns;
    fnsOfNode(id, fns);
    // The most derived: the first type of the chain found, a plug-in kind first.
    return fns.empty() ? MFn::kInvalid : fns[0];
}

bool nodeHasFn(int64_t id, MFn::Type t) {
    std::vector<MFn::Type> fns;
    fnsOfNode(id, fns);
    for (size_t i = 0; i < fns.size(); ++i)
        if (fns[i] == t) return true;
    return false;
}

#define AZ_FN_NAME(x) case MFn::x: return #x;
const char* fnName(MFn::Type t) {
    switch (t) {
        AZ_FN_NAME(kInvalid) AZ_FN_NAME(kBase) AZ_FN_NAME(kNamedObject) AZ_FN_NAME(kDependencyNode)
        AZ_FN_NAME(kDagNode) AZ_FN_NAME(kTransform) AZ_FN_NAME(kJoint) AZ_FN_NAME(kIkHandle)
        AZ_FN_NAME(kIkEffector) AZ_FN_NAME(kShape) AZ_FN_NAME(kGeometric) AZ_FN_NAME(kSurface) AZ_FN_NAME(kMesh)
        AZ_FN_NAME(kCurve) AZ_FN_NAME(kNurbsCurve) AZ_FN_NAME(kNurbsSurface) AZ_FN_NAME(kLocator) AZ_FN_NAME(kCamera)
        AZ_FN_NAME(kLight) AZ_FN_NAME(kNonAmbientLight) AZ_FN_NAME(kAreaLight) AZ_FN_NAME(kNonExtendedLight)
        AZ_FN_NAME(kLattice) AZ_FN_NAME(kGeometryFilt) AZ_FN_NAME(kWeightGeometryFilt)
        AZ_FN_NAME(kSkinClusterFilter) AZ_FN_NAME(kBlendShape) AZ_FN_NAME(kCluster) AZ_FN_NAME(kFFD)
        AZ_FN_NAME(kNonLinear) AZ_FN_NAME(kWire) AZ_FN_NAME(kTweak) AZ_FN_NAME(kPolyTweak) AZ_FN_NAME(kAnimCurve)
        AZ_FN_NAME(kAnimCurveTimeToAngular) AZ_FN_NAME(kAnimCurveTimeToDistance) AZ_FN_NAME(kAnimCurveTimeToTime)
        AZ_FN_NAME(kAnimCurveTimeToUnitless) AZ_FN_NAME(kAnimCurveUnitlessToAngular)
        AZ_FN_NAME(kAnimCurveUnitlessToDistance) AZ_FN_NAME(kAnimCurveUnitlessToTime)
        AZ_FN_NAME(kAnimCurveUnitlessToUnitless) AZ_FN_NAME(kConstraint) AZ_FN_NAME(kAimConstraint)
        AZ_FN_NAME(kOrientConstraint) AZ_FN_NAME(kParentConstraint) AZ_FN_NAME(kPointConstraint)
        AZ_FN_NAME(kScaleConstraint) AZ_FN_NAME(kSet) AZ_FN_NAME(kShadingEngine) AZ_FN_NAME(kLambert)
        AZ_FN_NAME(kReflect) AZ_FN_NAME(kPhong)
        AZ_FN_NAME(kMultiplyDivide) AZ_FN_NAME(kPolyCreator) AZ_FN_NAME(kPolyPrimitive) AZ_FN_NAME(kPolyCube)
        AZ_FN_NAME(kPolySphere) AZ_FN_NAME(kPolyCylinder) AZ_FN_NAME(kPolyCone) AZ_FN_NAME(kPolyMesh)
        AZ_FN_NAME(kPolyTorus) AZ_FN_NAME(kPluginDependNode) AZ_FN_NAME(kPluginDeformerNode)
        AZ_FN_NAME(kPluginLocatorNode) AZ_FN_NAME(kPluginTransformNode) AZ_FN_NAME(kPluginConstraintNode) AZ_FN_NAME(kPluginShape) AZ_FN_NAME(kPluginIkSolver) AZ_FN_NAME(kPluginData) AZ_FN_NAME(kDisplayLayer) AZ_FN_NAME(kTime) AZ_FN_NAME(kUnknown)
        AZ_FN_NAME(kAttribute) AZ_FN_NAME(kNumericAttribute) AZ_FN_NAME(kUnitAttribute) AZ_FN_NAME(kTypedAttribute)
        AZ_FN_NAME(kEnumAttribute) AZ_FN_NAME(kCompoundAttribute) AZ_FN_NAME(kMatrixAttribute)
        AZ_FN_NAME(kMessageAttribute) AZ_FN_NAME(kGenericAttribute) AZ_FN_NAME(kAttribute3Double)
        AZ_FN_NAME(kAttribute3Float) AZ_FN_NAME(kDoubleLinearAttribute) AZ_FN_NAME(kDoubleAngleAttribute)
        AZ_FN_NAME(kTimeAttribute) AZ_FN_NAME(kData) AZ_FN_NAME(kNumericData) AZ_FN_NAME(kMeshData)
        AZ_FN_NAME(kMatrixData) AZ_FN_NAME(kStringData) AZ_FN_NAME(kGeometryData) AZ_FN_NAME(kNurbsSurfaceData)
        AZ_FN_NAME(kSubdivData) AZ_FN_NAME(kSphereData) AZ_FN_NAME(kWeightFunctionData)
        AZ_FN_NAME(kDoubleArrayData) AZ_FN_NAME(kFloatArrayData) AZ_FN_NAME(kIntArrayData)
        AZ_FN_NAME(kUintArrayData) AZ_FN_NAME(kUInt64ArrayData) AZ_FN_NAME(kMatrixArrayData)
        AZ_FN_NAME(kFloatVectorArrayData) AZ_FN_NAME(kStringArrayData) AZ_FN_NAME(kPointArrayData)
        AZ_FN_NAME(kVectorArrayData) AZ_FN_NAME(kComponentListData) AZ_FN_NAME(kDynArrayAttrsData)
        AZ_FN_NAME(kComponent)
        AZ_FN_NAME(kSingleIndexedComponent) AZ_FN_NAME(kDoubleIndexedComponent) AZ_FN_NAME(kTripleIndexedComponent)
        AZ_FN_NAME(kUint64SingleIndexedComponent) AZ_FN_NAME(kMeshComponent)
        AZ_FN_NAME(kMeshVertComponent) AZ_FN_NAME(kMeshEdgeComponent) AZ_FN_NAME(kMeshPolygonComponent)
        AZ_FN_NAME(kMeshMapComponent) AZ_FN_NAME(kMeshVtxFaceComponent) AZ_FN_NAME(kCurveCVComponent)
        AZ_FN_NAME(kCurveEPComponent) AZ_FN_NAME(kSurfaceCVComponent) AZ_FN_NAME(kSurfaceEPComponent)
        AZ_FN_NAME(kSurfaceKnotComponent) AZ_FN_NAME(kIsoparmComponent) AZ_FN_NAME(kPlugin) AZ_FN_NAME(kWorld)
    }
    return "kInvalid";
}

}  // namespace az

using namespace az;

// ---------------------------------------------------------------------------------------------------------------------
// MStatus

MStatus::MStatus() : code_(MS::kSuccess) {}
MStatus::MStatus(MS::MStatusCode code) : code_(code) {}
MStatus::MStatus(MStatusCode code) : code_((MS::MStatusCode)code) {}
MStatus::MStatus(const MStatus& o) : code_(o.code_), text_(o.text_) {}
MStatus::~MStatus() {}
MStatus& MStatus::operator=(const MStatus& o) {
    code_ = o.code_;
    text_ = o.text_;
    return *this;
}
bool MStatus::operator==(const MStatus& o) const { return code_ == o.code_; }
bool MStatus::operator==(MS::MStatusCode c) const { return code_ == c; }
bool MStatus::operator!=(const MStatus& o) const { return code_ != o.code_; }
bool MStatus::operator!=(MS::MStatusCode c) const { return code_ != c; }
MStatus::operator bool() const { return code_ == MS::kSuccess; }
bool MStatus::error() const { return code_ != MS::kSuccess; }
void MStatus::clear() {
    code_ = MS::kSuccess;
    text_.reset();
}
MS::MStatusCode MStatus::statusCode() const { return code_; }

static const char* codeText(MS::MStatusCode c) {
    switch (c) {
    case MS::kSuccess: return "(kSuccess)";
    case MS::kFailure: return "(kFailure): Unexpected Internal Failure";
    case MS::kInsufficientMemory: return "(kInsufficientMemory): Insufficient Memory";
    case MS::kInvalidParameter: return "(kInvalidParameter): Object is incompatible with this method";
    case MS::kLicenseFailure: return "(kLicenseFailure)";
    case MS::kUnknownParameter: return "(kUnknownParameter)";
    case MS::kNotImplemented: return "(kNotImplemented)";
    case MS::kNotFound: return "(kNotFound)";
    case MS::kEndOfFile: return "(kEndOfFile)";
    }
    return "(kFailure)";
}

MString MStatus::errorString() const {
    if (text_ && !text_->empty()) return MString(text_->c_str());
    return MString(codeText(code_));
}

void MStatus::pAPIerror(const char* file, int line) const {
    (void)file;
    (void)line;
    perror();
}
void MStatus::set(bool status, unsigned char statusCode, unsigned char) {
    code_ = status ? MS::kSuccess : (MS::MStatusCode)statusCode;
    text_.reset();
}
void MStatus::setSuccess() {
    code_ = MS::kSuccess;
    text_.reset();
}
void MStatus::setErrorString(const MString& t) { text_ = std::make_shared<std::string>(t.asChar()); }

void MStatus::perror(const char* t) const {
    std::string s = t && *t ? std::string(t) + ": " : std::string();
    az::log("// Error: " + s + errorString().asChar() + " //", 2);
}
void MStatus::perror(const MString& t) const { perror(t.asChar()); }

std::ostream& operator<<(std::ostream& os, const MStatus& s) { return os << s.errorString().asChar(); }

void azReportStatus(const MStatus& s, const char* expr, const char* file, int line) {
    std::ostringstream o;
    const char* base = strrchr(file, '/');
    if (!base) base = strrchr(file, '\\');
    o << "// Error: " << s.errorString().asChar() << " in " << expr << ", " << (base ? base + 1 : file) << " line " << line << " //";
    az::log(o.str(), 2);
}

// ---------------------------------------------------------------------------------------------------------------------
// MString

MString::MString() {}
MString::MString(const char* t) : s_(t ? t : "") {}
MString::MString(const char* t, int n) : s_(t ? std::string(t, n < 0 ? 0 : n) : std::string()) {}
MString::MString(const wchar_t* t) {
    if (!t) return;
    for (; *t; ++t) {
        unsigned cp = (unsigned)*t;
        if (cp < 0x80) s_ += (char)cp;
        else if (cp < 0x800) { s_ += (char)(0xC0 | (cp >> 6)); s_ += (char)(0x80 | (cp & 0x3F)); }
        else { s_ += (char)(0xE0 | (cp >> 12)); s_ += (char)(0x80 | ((cp >> 6) & 0x3F)); s_ += (char)(0x80 | (cp & 0x3F)); }
    }
}
MString::MString(const MString& o) : s_(o.s_) {}
MString::MString(const std::string& t) : s_(t) {}
MString::~MString() {}
MString& MString::operator=(const MString& o) { s_ = o.s_; return *this; }
MString& MString::operator=(const char* t) { s_ = t ? t : ""; return *this; }
MString& MString::operator=(double v) { return set(v); }
MString& MString::operator+=(const MString& o) { s_ += o.s_; return *this; }
MString& MString::operator+=(const char* t) { if (t) s_ += t; return *this; }

static std::string numText(double v) {
    char buf[40];
    snprintf(buf, sizeof buf, "%g", v);
    return buf;
}

MString& MString::operator+=(double v) { s_ += numText(v); return *this; }
MString& MString::operator+=(float v) { s_ += numText(v); return *this; }
MString& MString::operator+=(int v) { s_ += std::to_string(v); return *this; }
MString& MString::operator+=(unsigned int v) { s_ += std::to_string(v); return *this; }
MString MString::operator+(const MString& o) const { MString r(*this); r += o; return r; }
MString MString::operator+(const char* o) const { MString r(*this); r += o; return r; }
MString MString::operator+(double v) const { MString r(*this); r += v; return r; }
MString MString::operator+(int v) const { MString r(*this); r += v; return r; }
MString MString::operator+(unsigned int v) const { MString r(*this); r += v; return r; }
bool MString::operator==(const MString& o) const { return s_ == o.s_; }
bool MString::operator==(const char* o) const { return s_ == (o ? o : ""); }
bool MString::operator!=(const MString& o) const { return s_ != o.s_; }
bool MString::operator!=(const char* o) const { return !(*this == o); }
bool MString::operator<(const MString& o) const { return s_ < o.s_; }
bool MString::operator>(const MString& o) const { return s_ > o.s_; }
MString& MString::set(const char* t) { s_ = t ? t : ""; return *this; }
MString& MString::set(const char* t, int n) { s_ = t ? std::string(t, n < 0 ? 0 : n) : std::string(); return *this; }
MString& MString::set(double v) { s_ = numText(v); return *this; }
MString& MString::set(double v, int precision) {
    char buf[64];
    snprintf(buf, sizeof buf, "%.*f", precision, v);
    s_ = buf;
    return *this;
}
const char* MString::asChar() const { return s_.c_str(); }
const char* MString::asChar(int& n) const { n = (int)s_.size(); return s_.c_str(); }
const char* MString::asUTF8() const { return s_.c_str(); }
const char* MString::asUTF8(int& n) const { n = (int)s_.size(); return s_.c_str(); }

static std::wstring wide(const std::string& s) {
    std::wstring out;
    for (size_t i = 0; i < s.size();) {
        unsigned char c = (unsigned char)s[i];
        unsigned cp = c;
        int n = 0;
        if (c >= 0xF0) { cp = c & 0x07; n = 3; }
        else if (c >= 0xE0) { cp = c & 0x0F; n = 2; }
        else if (c >= 0xC0) { cp = c & 0x1F; n = 1; }
        ++i;
        for (int k = 0; k < n && i < s.size(); ++k, ++i) cp = (cp << 6) | ((unsigned char)s[i] & 0x3F);
        out += (wchar_t)cp;
    }
    return out;
}

const wchar_t* MString::asWChar() const { w_ = wide(s_); return w_.c_str(); }
static std::string narrow(const wchar_t* text) {
    std::string out;
    if (!text) return out;
    for (const wchar_t* p = text; *p; ++p) out.push_back((*p < 128) ? (char)*p : '?');
    return out;
}
MStatus MString::setUTF8(const char* text) { if (!text) return MS::kInvalidParameter; s_ = text; return MS::kSuccess; }
MStatus MString::setWChar(const wchar_t* text) { if (!text) return MS::kInvalidParameter; s_ = narrow(text); return MS::kSuccess; }
MStatus MString::setWChar(const wchar_t* text, int length) {
    if (!text || length < 0) return MS::kInvalidParameter;
    std::wstring w(text, text + length);
    s_ = narrow(w.c_str());
    return MS::kSuccess;
}
unsigned int MString::length() const { return (unsigned int)s_.size(); }
unsigned int MString::numChars() const { return (unsigned int)wide(s_).size(); }
void MString::clear() { s_.clear(); }
int MString::index(char c) const { size_t p = s_.find(c); return p == std::string::npos ? -1 : (int)p; }
int MString::rindex(char c) const { size_t p = s_.rfind(c); return p == std::string::npos ? -1 : (int)p; }
int MString::indexW(const MString& s) const { size_t p = s_.find(s.s_); return p == std::string::npos ? -1 : (int)p; }
int MString::indexW(char c) const { return index(c); }
int MString::rindexW(const MString& s) const { size_t p = s_.rfind(s.s_); return p == std::string::npos ? -1 : (int)p; }
int MString::rindexW(char c) const { return rindex(c); }

MStatus MString::split(char c, MStringArray& out) const {
    out.clear();
    std::string cur;
    for (size_t i = 0; i < s_.size(); ++i) {
        if (s_[i] == c) {
            if (!cur.empty()) out.append(MString(cur));
            cur.clear();
        } else {
            cur += s_[i];
        }
    }
    if (!cur.empty()) out.append(MString(cur));
    return MS::kSuccess;
}

MString MString::substring(int a, int b) const {
    if (a < 0) a = 0;
    if (b >= (int)s_.size()) b = (int)s_.size() - 1;
    if (b < a) return MString();
    return MString(s_.substr(a, b - a + 1));
}
MString MString::substringW(int a, int b) const { return substring(a, b); }

MString& MString::toUpperCase() {
    for (size_t i = 0; i < s_.size(); ++i) if (s_[i] >= 'a' && s_[i] <= 'z') s_[i] -= 32;
    return *this;
}
MString& MString::toLowerCase() {
    for (size_t i = 0; i < s_.size(); ++i) if (s_[i] >= 'A' && s_[i] <= 'Z') s_[i] += 32;
    return *this;
}
MString MString::toUpperCase() const { MString r(*this); return r.toUpperCase(); }
MString MString::toLowerCase() const { MString r(*this); return r.toLowerCase(); }

static bool wholeNumber(const std::string& s) {
    if (s.empty()) return false;
    char* end = 0;
    strtol(s.c_str(), &end, 10);
    return end && *end == 0;
}
static bool wholeReal(const std::string& s) {
    if (s.empty()) return false;
    char* end = 0;
    strtod(s.c_str(), &end);
    return end && *end == 0;
}

bool MString::isShort() const { return wholeNumber(s_); }
short MString::asShort() const { return (short)atoi(s_.c_str()); }
bool MString::isInt() const { return wholeNumber(s_); }
int MString::asInt() const { return atoi(s_.c_str()); }
bool MString::isUnsigned() const { return wholeNumber(s_) && s_[0] != '-'; }
unsigned int MString::asUnsigned() const { return (unsigned int)strtoul(s_.c_str(), 0, 10); }
bool MString::isFloat() const { return wholeReal(s_); }
float MString::asFloat() const { return (float)atof(s_.c_str()); }
bool MString::isDouble() const { return wholeReal(s_); }
double MString::asDouble() const { return atof(s_.c_str()); }

MString MString::expandEnvironmentVariablesAndTilde(MStatus* st) const {
    std::string out;
    for (size_t i = 0; i < s_.size(); ++i) {
        if (s_[i] == '$') {
            size_t j = i + 1;
            bool brace = j < s_.size() && s_[j] == '{';
            if (brace) ++j;
            size_t k = j;
            while (k < s_.size() && (isalnum((unsigned char)s_[k]) || s_[k] == '_')) ++k;
            const char* v = getenv(s_.substr(j, k - j).c_str());
            if (v) out += v;
            if (brace && k < s_.size() && s_[k] == '}') ++k;
            i = k - 1;
        } else if (s_[i] == '~' && i == 0) {
            const char* h = getenv("HOME");
            if (!h) h = getenv("USERPROFILE");
            out += h ? h : "~";
        } else {
            out += s_[i];
        }
    }
    if (st) *st = MS::kSuccess;
    return MString(out);
}

MString MString::expandFilePath(MStatus* st) const { return expandEnvironmentVariablesAndTilde(st); }

static MString& replaceIn(std::string& s, const std::string& f, const std::string& w, bool all, MString& self) {
    if (f.empty()) return self;
    size_t p = 0;
    while ((p = s.find(f, p)) != std::string::npos) {
        s.replace(p, f.size(), w);
        p += w.size();
        if (!all) break;
    }
    return self;
}

MString& MString::substitute(const MString& f, const MString& w) { return replaceIn(s_, f.s_, w.s_, true, *this); }
MString& MString::substituteFirst(const MString& f, const MString& w) { return replaceIn(s_, f.s_, w.s_, false, *this); }
MString& MString::substituteW(const MString& f, const MString& w) { return substitute(f, w); }
MString& MString::substituteFirstW(const MString& f, const MString& w) { return substituteFirst(f, w); }
bool MString::isEmpty() const { return s_.empty(); }

MStatus MString::format(const MString& fmt, const MString& a1, const MString& a2, const MString& a3, const MString& a4,
                        const MString& a5, const MString& a6, const MString& a7, const MString& a8, const MString& a9,
                        const MString& a10) {
    const MString* args[10] = {&a1, &a2, &a3, &a4, &a5, &a6, &a7, &a8, &a9, &a10};
    std::string out;
    const std::string& f = fmt.s_;
    for (size_t i = 0; i < f.size(); ++i) {
        // ^1s stands for the first argument; ^^ for a caret.
        if (f[i] == '^' && i + 1 < f.size()) {
            if (f[i + 1] == '^') { out += '^'; ++i; continue; }
            size_t j = i + 1;
            int n = 0;
            while (j < f.size() && isdigit((unsigned char)f[j])) n = n * 10 + (f[j++] - '0');
            if (n >= 1 && n <= 10 && j < f.size() && f[j] == 's') {
                out += args[n - 1]->s_;
                i = j;
                continue;
            }
        }
        out += f[i];
    }
    s_ = out;
    return MS::kSuccess;
}

MString operator+(const char* a, const MString& b) { return MString(a) + b; }
std::ostream& operator<<(std::ostream& os, const MString& s) { return os << s.asChar(); }

// ---------------------------------------------------------------------------------------------------------------------
// MStringResourceId

MStringResourceId::MStringResourceId() {}
MStringResourceId::MStringResourceId(const char* pluginId, const char* keyString, const MString& defaultValue)
    : pluginId_(pluginId ? pluginId : ""), keyString_(keyString ? keyString : ""), defaultValue_(defaultValue.asChar()) {}
MStringResourceId::MStringResourceId(const MStringResourceId& other)
    : pluginId_(other.pluginId_), keyString_(other.keyString_), defaultValue_(other.defaultValue_) {}
MStringResourceId::~MStringResourceId() {}
MStringResourceId& MStringResourceId::operator=(const MStringResourceId& other) {
    if (this != &other) {
        pluginId_ = other.pluginId_;
        keyString_ = other.keyString_;
        defaultValue_ = other.defaultValue_;
    }
    return *this;
}
bool MStringResourceId::operator==(const MStringResourceId& other) const {
    return pluginId_ == other.pluginId_ && keyString_ == other.keyString_ && defaultValue_ == other.defaultValue_;
}
bool MStringResourceId::operator!=(const MStringResourceId& other) const { return !(*this == other); }

// ---------------------------------------------------------------------------------------------------------------------
// MStringResource

namespace {

typedef std::map<std::string, std::string> StringResourceTable;

StringResourceTable& stringResources() {
    static StringResourceTable table;
    return table;
}

std::mutex& stringResourceMutex() {
    static std::mutex mutex;
    return mutex;
}

} // namespace

MStringResource::MStringResource() {}
MStringResource::~MStringResource() {}

MStatus MStringResource::registerString(const MStringResourceId& id) {
    const std::string key = id.pluginId_ + '\n' + id.keyString_;
    std::lock_guard<std::mutex> lock(stringResourceMutex());
    stringResources()[key] = id.defaultValue_;
    return MS::kSuccess;
}

const MString MStringResource::getString(const MStringResourceId& id, MStatus& status) {
    const std::string key = id.pluginId_ + '\n' + id.keyString_;
    std::string text;
    {
        std::lock_guard<std::mutex> lock(stringResourceMutex());
        StringResourceTable& table = stringResources();
        StringResourceTable::const_iterator found = table.find(key);
        if (found != table.end()) text = found->second;
    }
    if (text.empty()) {
        status = MS::kFailure;
        status.setErrorString(MString("String resource not found"));
        return MString();
    }
    status = MS::kSuccess;
    return MString(text.c_str());
}

MString MStringArray::operator[](unsigned int index) const {
    return index < length() ? v_[index] : MString();
}
MString& MStringArray::operator[](unsigned int index) {
    static thread_local MString missing;
    return index < length() ? v_[index] : missing;
}
MStatus MStringArray::set(const MString& element, unsigned int index) {
    return index < length() ? ArrayOf::set(element, index) : MStatus(MS::kInvalidParameter);
}
MStatus MStringArray::set(char* element, unsigned int index) {
    return set(MString(element), index);
}
MStatus MStringArray::remove(unsigned int index) {
    return index < length() ? ArrayOf::remove(index) : MStatus(MS::kInvalidParameter);
}
void MStringArray::reserveFor(size_t length) {
    const size_t capacity = v_.capacity();
    if (length <= capacity) return;
    const size_t growth = std::max<size_t>(increment_, capacity / 4);
    v_.reserve(std::max(length, capacity + std::min(growth, v_.max_size() - capacity)));
}
MStatus MStringArray::setLength(unsigned int length) {
    try {
        reserveFor(length);
        return ArrayOf::setLength(length);
    } catch (const std::bad_alloc&) {
        return MS::kFailure;
    } catch (const std::length_error&) {
        return MS::kFailure;
    }
}
MStatus MStringArray::insert(const MString& element, unsigned int index) {
    try {
        if (index <= length() && v_.size() < v_.capacity()) return ArrayOf::insert(element, index);
        // An index past the end grows the array by one empty string.
        // Copy before reserving in case the input is an element of this array.
        const MString value = index <= length() ? element : MString();
        reserveFor(v_.size() + 1);
        return ArrayOf::insert(value, std::min(index, length()));
    } catch (const std::bad_alloc&) {
        return MS::kFailure;
    } catch (const std::length_error&) {
        return MS::kFailure;
    }
}
MStatus MStringArray::get(MString out[]) const {
    return out ? ArrayOf::get(out) : MStatus(MS::kFailure);
}
MStatus MStringArray::get(char* out[]) const {
    if (!out) return MS::kFailure;
    for (size_t i = 0; i < v_.size(); ++i) out[i] = const_cast<char*>(v_[i].asChar());
    return MS::kSuccess;
}
int MStringArray::indexOf(const MString& element) const {
    const auto found = std::find(v_.cbegin(), v_.cend(), element);
    return found == v_.cend() ? -1 : static_cast<int>(found - v_.cbegin());
}

std::ostream& operator<<(std::ostream& os, const MIntArray& a) {
    os << "[";
    for (unsigned i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}
std::ostream& operator<<(std::ostream& os, const MInt64Array& a) {
    os << "[";
    for (unsigned i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}
std::ostream& operator<<(std::ostream& os, const MFloatArray& a) {
    os << "[";
    for (unsigned i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}
std::ostream& operator<<(std::ostream& os, const MDoubleArray& a) {
    os << "[";
    for (unsigned i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}
std::ostream& operator<<(std::ostream& os, const MCallbackIdArray& a) {
    os << "[";
    for (unsigned i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}

// ---------------------------------------------------------------------------------------------------------------------
// MTypeId

MTypeId::MTypeId() : id_(0) {}
MTypeId::MTypeId(unsigned int id) : id_(id) {}
MTypeId::~MTypeId() {}
MTypeId::MTypeId(unsigned int prefix, unsigned int id) : id_((prefix << 8) | (id & 0xFF)) {}
MTypeId::MTypeId(const MTypeId& o) : id_(o.id_) {}
MTypeId& MTypeId::operator=(const MTypeId& o) { id_ = o.id_; return *this; }
bool MTypeId::operator==(const MTypeId& o) const { return id_ == o.id_; }
bool MTypeId::operator!=(const MTypeId& o) const { return id_ != o.id_; }
unsigned int MTypeId::id(MStatus* st) const { if (st) *st = MS::kSuccess; return id_; }

// ---------------------------------------------------------------------------------------------------------------------
// MObject

const MObject MObject::kNullObj;

MObject::MObject() {}
MObject::MObject(const MObject& o) : d_(o.d_) {}
MObject::MObject(const std::shared_ptr<ObjectData>& d) : d_(d) {}
MObject::~MObject() {}
MObject& MObject::operator=(const MObject& o) { d_ = o.d_; return *this; }
bool MObject::isNull() const { return !d_ || d_->type == MFn::kInvalid; }

MFn::Type MObject::apiType() const {
    if (!d_) return MFn::kInvalid;
    if (d_->attr) return d_->attr->fn;
    if (nodeOf(*this) >= 0) return fnOfNode(d_->node);
    return d_->type;
}

bool MObject::hasFn(MFn::Type t) const {
    if (!d_) return t == MFn::kInvalid;
    if (t == MFn::kBase) return true;
    if (d_->attr) return t == MFn::kAttribute || t == d_->attr->fn;
    if (nodeOf(*this) >= 0) return nodeHasFn(d_->node, t);
    MFn::Type mine = d_->type;
    if (t == mine) return true;
    switch (t) {
    case MFn::kData:
        return mine == MFn::kMeshData || mine == MFn::kNumericData || mine == MFn::kMatrixData ||
               mine == MFn::kStringData || mine == MFn::kNurbsSurfaceData || mine == MFn::kNurbsCurveData ||
               mine == MFn::kSubdivData || mine == MFn::kSphereData || mine == MFn::kWeightFunctionData ||
               mine == MFn::kDoubleArrayData || mine == MFn::kFloatArrayData || mine == MFn::kIntArrayData ||
               mine == MFn::kUintArrayData || mine == MFn::kUInt64ArrayData || mine == MFn::kMatrixArrayData ||
               mine == MFn::kFloatVectorArrayData || mine == MFn::kStringArrayData || mine == MFn::kPointArrayData ||
               mine == MFn::kVectorArrayData || mine == MFn::kComponentListData || mine == MFn::kDynArrayAttrsData;
    case MFn::kGeometryData:
        return mine == MFn::kMeshData || mine == MFn::kNurbsSurfaceData || mine == MFn::kNurbsCurveData ||
               mine == MFn::kSubdivData;
    // The reference's numbers aren't in ranges by kind: each kind is named.
    case MFn::kComponent:
        return mine == MFn::kSingleIndexedComponent || mine == MFn::kDoubleIndexedComponent || mine == MFn::kTripleIndexedComponent ||
               mine == MFn::kUint64SingleIndexedComponent || mine == MFn::kMeshComponent || mine == MFn::kMeshVertComponent ||
               mine == MFn::kMeshEdgeComponent || mine == MFn::kMeshPolygonComponent || mine == MFn::kMeshMapComponent || mine == MFn::kMeshVtxFaceComponent ||
               mine == MFn::kCurveCVComponent || mine == MFn::kCurveEPComponent || mine == MFn::kSurfaceCVComponent ||
               mine == MFn::kSurfaceEPComponent || mine == MFn::kSurfaceKnotComponent || mine == MFn::kIsoparmComponent;
    case MFn::kMeshComponent:
        return mine == MFn::kMeshVertComponent || mine == MFn::kMeshEdgeComponent || mine == MFn::kMeshPolygonComponent || mine == MFn::kMeshMapComponent ||
               mine == MFn::kMeshVtxFaceComponent;
    case MFn::kSingleIndexedComponent:
        return mine == MFn::kMeshVertComponent || mine == MFn::kMeshEdgeComponent || mine == MFn::kMeshPolygonComponent || mine == MFn::kMeshMapComponent ||
               mine == MFn::kCurveCVComponent || mine == MFn::kCurveEPComponent || mine == MFn::kSurfaceCVComponent ||
               mine == MFn::kSurfaceEPComponent || mine == MFn::kSurfaceKnotComponent || mine == MFn::kIsoparmComponent;
    case MFn::kDoubleIndexedComponent: return mine == MFn::kMeshVtxFaceComponent;
    default: return false;
    }
}

const char* MObject::apiTypeStr() const { return fnName(apiType()); }

bool MObject::operator==(const MObject& o) const {
    if (d_ == o.d_) return true;
    if (isNull() && o.isNull()) return true;
    if (!d_ || !o.d_) return false;
    if (d_->attr || o.d_->attr) return d_->attr == o.d_->attr;
    if (nodeOf(*this) >= 0 || nodeOf(o) >= 0) return nodeOf(*this) == nodeOf(o);
    return false;
}
bool MObject::operator!=(const MObject& o) const { return !(*this == o); }

MObjectHandle::MObjectHandle() {}
MObjectHandle::MObjectHandle(const MObject& o) : o_(o) {}
MObject MObjectHandle::object() const { return isAlive() ? o_ : MObject(); }
const MObject& MObjectHandle::objectRef() const { return o_; }
bool MObjectHandle::isValid() const { return isAlive(); }
bool MObjectHandle::isAlive() const {
    int64_t n = nodeOf(o_);
    if (n < 0) return !o_.isNull();
    Json a = Json::object();
    a.set("id", n);
    return query("node.exists", a).truth();
}
unsigned int MObjectHandle::hashCode() const {
    int64_t n = nodeOf(o_);
    if (n >= 0) return (unsigned int)n;
    return (unsigned int)(std::uintptr_t)o_.azData().get();
}
MObjectHandle& MObjectHandle::operator=(const MObject& o) { o_ = o; return *this; }
MObjectHandle& MObjectHandle::operator=(const MObjectHandle& o) { o_ = o.o_; return *this; }
unsigned int MObjectHandle::objectHashCode(const MObject& o) {
    if (o.isNull()) return 0;
    return (unsigned int)(std::uintptr_t)o.azData().get();
}
bool MObjectHandle::operator==(const MObjectHandle& o) const { return o_ == o.o_; }
bool MObjectHandle::operator==(const MObject& o) const { return o_ == o; }
bool MObjectHandle::operator!=(const MObjectHandle& o) const { return !(o_ == o.o_); }
bool MObjectHandle::operator!=(const MObject& o) const { return !(o_ == o); }

// ---------------------------------------------------------------------------------------------------------------------
// Units

double MTime::framesPerSecond(Unit u) {
    switch (u) {
    case kHours: return 1.0 / 3600.0;
    case kMinutes: return 1.0 / 60.0;
    case kSeconds: return 1.0;
    case kMilliseconds: return 1000.0;
    case k15FPS: return 15.0;
    case k24FPS: return 24.0;
    case k25FPS: return 25.0;
    case k30FPS: return 30.0;
    case k48FPS: return 48.0;
    case k50FPS: return 50.0;
    case k60FPS: return 60.0;
    case k120FPS: return 120.0;
    default: return 24.0;
    }
}

MTime::MTime() : seconds_(0), unit_(uiUnit()) {}
MTime::MTime(double v, Unit u) : unit_(u == kInvalid ? uiUnit() : u) { seconds_ = v / framesPerSecond(unit_); }
MTime::MTime(const MTime& o) : seconds_(o.seconds_), unit_(o.unit_) {}
MTime& MTime::operator=(const MTime& o) { seconds_ = o.seconds_; unit_ = o.unit_; return *this; }
MTime::Unit MTime::unit() const { return unit_; }
double MTime::value() const { return seconds_ * framesPerSecond(unit_); }
MStatus MTime::setUnit(Unit u) { if (u == kInvalid || u >= kLast) return MS::kInvalidParameter; unit_ = u; return MS::kSuccess; }
MStatus MTime::setValue(double v) { seconds_ = v / framesPerSecond(unit_); return MS::kSuccess; }
double MTime::as(Unit u) const { return seconds_ * framesPerSecond(u); }
double MTime::asUnits(Unit u) const { return as(u); }
MTime::Unit MTime::uiUnit() { return az::uiTimeUnit; }
MStatus MTime::setUIUnit(Unit u) {
    static const char* names[] = {"", "hour", "min", "sec", "millisec", "game", "film", "pal", "ntsc", "show", "palf", "ntscf", "120fps"};
    if (u <= kInvalid || u > k120FPS) return MS::kInvalidParameter;
    MStatus st;
    Json f = Json::object();
    f.set("time", names[u]);
    command("currentUnit", Json::array(), f, &st);
    if (st) az::uiTimeUnit = u;
    return st;
}
MTime MTime::operator+(const MTime& o) const { MTime r(*this); r.seconds_ += o.seconds_; return r; }
MTime MTime::operator-(const MTime& o) const { MTime r(*this); r.seconds_ -= o.seconds_; return r; }
MTime MTime::operator*(double d) const { MTime r(*this); r.seconds_ *= d; return r; }
MTime MTime::operator/(double d) const { MTime r(*this); r.seconds_ /= d; return r; }
MTime& MTime::operator+=(const MTime& o) { seconds_ += o.seconds_; return *this; }
MTime& MTime::operator-=(const MTime& o) { seconds_ -= o.seconds_; return *this; }
MTime& MTime::operator*=(double d) { seconds_ *= d; return *this; }
MTime& MTime::operator/=(double d) { seconds_ /= d; return *this; }
MTime& MTime::operator++() { seconds_ += 1.0 / framesPerSecond(unit_); return *this; }
MTime& MTime::operator++(int) { MTime& result = *this; ++(*this); return result; }
MTime& MTime::operator--() { seconds_ -= 1.0 / framesPerSecond(unit_); return *this; }
MTime& MTime::operator--(int) { MTime& result = *this; --(*this); return result; }
MTime::MTick MTime::ticksPerSecond() { return 141120000; }
bool MTime::operator==(const MTime& o) const { return std::fabs(seconds_ - o.seconds_) < 1e-9; }
bool MTime::operator!=(const MTime& o) const { return !(*this == o); }
bool MTime::operator<(const MTime& o) const { return seconds_ < o.seconds_ && !(*this == o); }
bool MTime::operator>(const MTime& o) const { return seconds_ > o.seconds_ && !(*this == o); }
bool MTime::operator<=(const MTime& o) const { return !(*this > o); }
bool MTime::operator>=(const MTime& o) const { return !(*this < o); }

static const double kPi = 3.14159265358979323846;

static double radiansPer(MAngle::Unit u) {
    switch (u) {
    case MAngle::kDegrees: return kPi / 180.0;
    case MAngle::kAngMinutes: return kPi / 10800.0;
    case MAngle::kAngSeconds: return kPi / 648000.0;
    default: return 1.0;
    }
}

MAngle::MAngle() : radians_(0), unit_(kRadians) {}
MAngle::MAngle(double v, Unit u) : unit_(u == kInvalid ? kRadians : u) { radians_ = v * radiansPer(unit_); }
MAngle::MAngle(const MAngle& o) : radians_(o.radians_), unit_(o.unit_) {}
MAngle& MAngle::operator=(const MAngle& o) { radians_ = o.radians_; unit_ = o.unit_; return *this; }
MAngle::Unit MAngle::unit() const { return unit_; }
double MAngle::value() const { return radians_ / radiansPer(unit_); }
MStatus MAngle::setUnit(Unit u) { if (u == kInvalid || u >= kLast) return MS::kInvalidParameter; unit_ = u; return MS::kSuccess; }
MStatus MAngle::setValue(double v) { radians_ = v * radiansPer(unit_); return MS::kSuccess; }
double MAngle::as(Unit u, MStatus* ReturnStatus) const {
    if (u == kInvalid || u >= kLast) {
        if (ReturnStatus) *ReturnStatus = MS::kInvalidParameter;
        return 0.0;
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return radians_ / radiansPer(u);
}
double MAngle::asUnits(Unit u, MStatus* ReturnStatus) const { return as(u, ReturnStatus); }
double MAngle::asRadians() const { return radians_; }
double MAngle::asDegrees() const { return as(kDegrees); }
double MAngle::asAngMinutes() const { return as(kAngMinutes); }
double MAngle::asAngSeconds() const { return as(kAngSeconds); }
MAngle::Unit MAngle::uiUnit() { return kDegrees; }
MStatus MAngle::setUIUnit(Unit u) { return u == kDegrees ? MStatus(MS::kSuccess) : MStatus(MS::kNotImplemented); }
MAngle::Unit MAngle::internalUnit() { return kRadians; }
double MAngle::internalToUI(double internalValue) { return internalValue / radiansPer(uiUnit()); }
double MAngle::uiToInternal(double uiValue) { return uiValue * radiansPer(uiUnit()); }
MStatus MAngle::setInternalUnit(Unit u) { return u == kRadians ? MStatus(MS::kSuccess) : MStatus(MS::kNotImplemented); }
const char* MAngle::className() { return "MAngle"; }

static double cmPer(MDistance::Unit u) {
    switch (u) {
    case MDistance::kInches: return 2.54;
    case MDistance::kFeet: return 30.48;
    case MDistance::kYards: return 91.44;
    case MDistance::kMiles: return 160934.4;
    case MDistance::kMillimeters: return 0.1;
    case MDistance::kKilometers: return 100000.0;
    case MDistance::kMeters: return 100.0;
    default: return 1.0;
    }
}

MDistance::MDistance() : cm_(0), unit_(kCentimeters) {}
MDistance::MDistance(double v, Unit u) : unit_(u == kInvalid ? kCentimeters : u) { cm_ = v * cmPer(unit_); }
MDistance::MDistance(const MDistance& o) : cm_(o.cm_), unit_(o.unit_) {}
MDistance& MDistance::operator=(const MDistance& o) { cm_ = o.cm_; unit_ = o.unit_; return *this; }
MDistance::Unit MDistance::unit() const { return unit_; }
double MDistance::value() const { return cm_ / cmPer(unit_); }
MStatus MDistance::setUnit(Unit u) { if (u == kInvalid || u >= kLast) return MS::kInvalidParameter; unit_ = u; return MS::kSuccess; }
MStatus MDistance::setValue(double v) { cm_ = v * cmPer(unit_); return MS::kSuccess; }
double MDistance::as(Unit u, MStatus* st) const {
    if (u == kInvalid || u >= kLast) {
        if (st) *st = MS::kInvalidParameter;
        return 0.0;
    }
    if (st) *st = MS::kSuccess;
    return cm_ / cmPer(u);
}
double MDistance::asUnits(Unit u, MStatus* st) const { return as(u, st); }
double MDistance::asCentimeters() const { return cm_; }
double MDistance::asMeters() const { return as(kMeters); }
double MDistance::asMillimeters() const { return as(kMillimeters); }
double MDistance::asInches() const { return as(kInches); }
double MDistance::asFeet() const { return as(kFeet); }
double MDistance::asYards() const { return as(kYards); }
double MDistance::asMiles() const { return as(kMiles); }
double MDistance::asKilometers() const { return as(kKilometers); }
// The kit stores a distance in centimeters; the two units only name the scale a number is given or read in.
static MDistance::Unit& uiDistanceUnit() {
    static MDistance::Unit u = MDistance::kCentimeters;
    return u;
}
static MDistance::Unit& internalDistanceUnit() {
    static MDistance::Unit u = MDistance::kCentimeters;
    return u;
}
static bool validDistanceUnit(MDistance::Unit u) { return u > MDistance::kInvalid && u < MDistance::kLast; }
MDistance::Unit MDistance::uiUnit() { return uiDistanceUnit(); }
MStatus MDistance::setUIUnit(Unit u) {
    if (!validDistanceUnit(u)) return MS::kInvalidParameter;
    uiDistanceUnit() = u;
    return MS::kSuccess;
}
MDistance::Unit MDistance::internalUnit() { return internalDistanceUnit(); }
double MDistance::internalToUI(double internalValue) {
    return internalValue * cmPer(internalDistanceUnit()) / cmPer(uiDistanceUnit());
}
double MDistance::uiToInternal(double uiValue) {
    return uiValue * cmPer(uiDistanceUnit()) / cmPer(internalDistanceUnit());
}
MStatus MDistance::setInternalUnit(Unit u) {
    if (!validDistanceUnit(u)) return MS::kInvalidParameter;
    internalDistanceUnit() = u;
    return MS::kSuccess;
}
const char* MDistance::className() { return "MDistance"; }

// ---------------------------------------------------------------------------------------------------------------------
// Atomic integer operations

int MAtomic::preIncrement(volatile int* variable) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedIncrement(reinterpret_cast<volatile long*>(variable)));
#else
    return __atomic_add_fetch(variable, 1, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::postIncrement(volatile int* variable) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedExchangeAdd(reinterpret_cast<volatile long*>(variable), 1));
#else
    return __atomic_fetch_add(variable, 1, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::increment(volatile int* variable, int incrementValue) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedExchangeAdd(reinterpret_cast<volatile long*>(variable), incrementValue));
#else
    return __atomic_fetch_add(variable, incrementValue, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::preDecrement(volatile int* variable) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedDecrement(reinterpret_cast<volatile long*>(variable)));
#else
    return __atomic_sub_fetch(variable, 1, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::postDecrement(volatile int* variable) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedExchangeAdd(reinterpret_cast<volatile long*>(variable), -1));
#else
    return __atomic_fetch_sub(variable, 1, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::decrement(volatile int* variable, int decrementValue) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedExchangeAdd(reinterpret_cast<volatile long*>(variable), -decrementValue));
#else
    return __atomic_fetch_sub(variable, decrementValue, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::set(volatile int* variable, int newValue) {
#if defined(_MSC_VER)
    return static_cast<int>(_InterlockedExchange(reinterpret_cast<volatile long*>(variable), newValue));
#else
    return __atomic_exchange_n(variable, newValue, __ATOMIC_SEQ_CST);
#endif
}

int MAtomic::compareAndSwap(volatile int* variable, int compareValue, int swapValue) {
#if defined(_MSC_VER)
    return _InterlockedCompareExchange(reinterpret_cast<volatile long*>(variable), swapValue, compareValue) ==
           compareValue;
#else
    return __atomic_compare_exchange_n(variable, &compareValue, swapValue, 0, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST);
#endif
}

// ---------------------------------------------------------------------------------------------------------------------
// Spin lock

MSpinLock::MSpinLock() {}
MSpinLock::~MSpinLock() {}
void MSpinLock::lock() {
    while (flag_.test_and_set(std::memory_order_acquire)) {
    }
}
void MSpinLock::unlock() { flag_.clear(std::memory_order_release); }
bool MSpinLock::tryLock() { return !flag_.test_and_set(std::memory_order_acquire); }

// ---------------------------------------------------------------------------------------------------------------------
// Thread locks

MMutexLock::MMutexLock() {}
MMutexLock::~MMutexLock() {}
void MMutexLock::lock() { mutex_.lock(); }
void MMutexLock::unlock() { mutex_.unlock(); }
bool MMutexLock::tryLock() { return mutex_.try_lock(); }

// ---------------------------------------------------------------------------------------------------------------------
// IFF tags

MIffTag::MIffTag() : value_(0) {}
MIffTag::MIffTag(unsigned char a, unsigned char b, unsigned char c, unsigned char d)
    : value_((static_cast<unsigned int>(a) << 24) | (static_cast<unsigned int>(b) << 16) |
             (static_cast<unsigned int>(c) << 8) | static_cast<unsigned int>(d)) {}
MIffTag::MIffTag(unsigned int tag) : value_(tag) {}
MIffTag::~MIffTag() {}
bool MIffTag::operator==(const MIffTag& tag) const { return value_ == tag.value_; }

const MIffTag MIffTag::kFORM('F', 'O', 'R', 'M');
const MIffTag MIffTag::kCAT('C', 'A', 'T', ' ');
const MIffTag MIffTag::kLIST('L', 'I', 'S', 'T');
const MIffTag MIffTag::kPROP('P', 'R', 'O', 'P');
const MIffTag MIffTag::kFOR4('F', 'O', 'R', '4');
const MIffTag MIffTag::kFOR8('F', 'O', 'R', '8');
const MIffTag MIffTag::kCAT4('C', 'A', 'T', '4');
const MIffTag MIffTag::kCAT8('C', 'A', 'T', '8');
const MIffTag MIffTag::kLIS4('L', 'I', 'S', '4');
const MIffTag MIffTag::kLIS8('L', 'I', 'S', '8');
const MIffTag MIffTag::kPRO4('P', 'R', 'O', '4');
const MIffTag MIffTag::kPRO8('P', 'R', 'O', '8');

std::ostream& operator<<(std::ostream& os, const MUintArray& a) {
    os << "[";
    for (unsigned int i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}

std::ostream& operator<<(std::ostream& os, const MUint64Array& a) {
    os << "[";
    for (unsigned int i = 0; i < a.length(); ++i) os << (i ? ", " : "") << a[i];
    return os << "]";
}

// ---------------------------------------------------------------------------------------------------------------------
// Interned strings, streams and computation state

struct MUniqueString::Entry {
    MString text;
    std::size_t hashValue;
    std::uint64_t id;
};

namespace {

struct UniqueStringTable {
    std::mutex lock;
    std::map<std::string, std::weak_ptr<const MUniqueString::Entry> > entries;
    std::uint64_t nextId = 1;
};

UniqueStringTable& uniqueStrings() {
    static UniqueStringTable table;
    return table;
}

std::shared_ptr<const MUniqueString::Entry> internText(const MString& text) {
    UniqueStringTable& table = uniqueStrings();
    std::lock_guard<std::mutex> guard(table.lock);
    std::map<std::string, std::weak_ptr<const MUniqueString::Entry> >::iterator found =
        table.entries.find(text.str());
    if (found != table.entries.end()) {
        std::shared_ptr<const MUniqueString::Entry> entry = found->second.lock();
        if (entry) return entry;
    }
    std::shared_ptr<MUniqueString::Entry> entry = std::make_shared<MUniqueString::Entry>();
    entry->text = text;
    entry->hashValue = std::hash<std::string>()(text.str());
    entry->id = table.nextId++;
    table.entries[text.str()] = entry;
    return entry;
}

}  // namespace

MUniqueString::MUniqueString() : entry_(internText(MString())) {}
MUniqueString::MUniqueString(const MUniqueString& other) : entry_(other.entry_) {}
MUniqueString::~MUniqueString() {}
MUniqueString::MUniqueString(MUniqueString&& other) : entry_(std::move(other.entry_)) {
    other.entry_ = internText(MString());
}
MUniqueString& MUniqueString::operator=(MUniqueString&& other) {
    if (this != &other) {
        entry_ = std::move(other.entry_);
        other.entry_ = internText(MString());
    }
    return *this;
}
const MString& MUniqueString::string() const { return entry_->text; }
size_t MUniqueString::hash() const { return entry_->hashValue; }
std::size_t MUniqueString::identity() const { return (std::size_t)entry_->id; }
bool MUniqueString::operator==(const MUniqueString& other) const { return entry_.get() == other.entry_.get(); }
bool MUniqueString::operator!=(const MUniqueString& other) const { return !(*this == other); }
bool MUniqueString::operator>(const MUniqueString& other) const { return entry_->id > other.entry_->id; }
bool MUniqueString::operator>=(const MUniqueString& other) const { return entry_->id >= other.entry_->id; }
bool MUniqueString::operator<(const MUniqueString& other) const { return entry_->id < other.entry_->id; }
bool MUniqueString::operator<=(const MUniqueString& other) const { return entry_->id <= other.entry_->id; }
bool MUniqueString::operator==(const MString& other) const { return entry_->text == other; }
bool MUniqueString::operator==(const char* other) const { return other && entry_->text == other; }
bool MUniqueString::operator!=(const MString& other) const { return !(*this == other); }
bool MUniqueString::operator!=(const char* other) const { return !(*this == other); }
MUniqueString MUniqueString::intern(const MString& s) {
    MUniqueString result;
    result.entry_ = internText(s);
    return result;
}

std::ostream& MStreamUtils::stdErrorStream() { return std::cerr; }
std::ostream& MStreamUtils::stdOutStream() { return std::cout; }

MStatus MStreamUtils::writeChar(std::ostream& out, const char value, bool binary) {
    if (binary) out.write(&value, 1);
    else out << value;
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::writeCharBuffer(std::ostream& out, const char* value, bool binary) {
    if (!value) return MS::kFailure;
    if (binary) out.write(value, (std::streamsize)std::strlen(value));
    else out << value;
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::writeInt(std::ostream& out, const int value, bool binary) {
    if (binary) out.write(reinterpret_cast<const char*>(&value), sizeof(value));
    else out << value;
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::writeFloat(std::ostream& out, const float value, bool binary) {
    if (binary) out.write(reinterpret_cast<const char*>(&value), sizeof(value));
    else out << value;
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::writeDouble(std::ostream& out, const double value, bool binary) {
    if (binary) out.write(reinterpret_cast<const char*>(&value), sizeof(value));
    else out << value;
    return out ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::readChar(std::istream& in, char& value, bool binary) {
    if (binary) in.read(&value, 1);
    else in.get(value);
    return in ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::readCharBuffer(std::istream& in, char*& value, unsigned int length, bool binary) {
    (void)binary;
    if (!in) return MS::kFailure;
    value = new char[(size_t)length + 1];
    unsigned int read = 0;
    while (read < length && in.get(value[read])) ++read;
    value[read] = '\0';
    return read == length ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::readInt(std::istream& in, int& value, bool binary) {
    if (binary) in.read(reinterpret_cast<char*>(&value), sizeof(value));
    else in >> value;
    return in ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::readFloat(std::istream& in, float& value, bool binary) {
    if (binary) in.read(reinterpret_cast<char*>(&value), sizeof(value));
    else in >> value;
    return in ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}
MStatus MStreamUtils::readDouble(std::istream& in, double& value, bool binary) {
    if (binary) in.read(reinterpret_cast<char*>(&value), sizeof(value));
    else in >> value;
    return in ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MComputation::MComputation()
    : active_(false), progressBar_(false), min_(0), max_(100), value_(0) {}
MComputation::~MComputation() {}
void MComputation::beginComputation(bool showProgressBar, bool, bool) {
    active_ = true;
    progressBar_ = showProgressBar;
    min_ = 0;
    max_ = 100;
    value_ = 0;
}
bool MComputation::isInterruptRequested() { return false; }
void MComputation::endComputation() {
    active_ = false;
    progressBar_ = false;
}
MStatus MComputation::setProgressRange(const int minValue, const int maxValue) {
    if (maxValue <= minValue) return MS::kInvalidParameter;
    if (!active_ || !progressBar_) return MS::kFailure;
    min_ = minValue;
    max_ = maxValue;
    value_ = minValue;
    return MS::kSuccess;
}
int MComputation::progressMin(MStatus* ReturnStatus) const {
    if (!active_ || !progressBar_) {
        if (ReturnStatus) *ReturnStatus = MS::kFailure;
        return -1;
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return min_;
}
int MComputation::progressMax(MStatus* ReturnStatus) const {
    if (!active_ || !progressBar_) {
        if (ReturnStatus) *ReturnStatus = MS::kFailure;
        return -1;
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return max_;
}
MStatus MComputation::setProgress(const int amount) {
    if (!active_ || !progressBar_) return MS::kFailure;
    value_ = amount;
    return MS::kSuccess;
}
int MComputation::progress(MStatus* ReturnStatus) const {
    if (!active_ || !progressBar_) {
        if (ReturnStatus) *ReturnStatus = MS::kFailure;
        return -1;
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return value_;
}
MStatus MComputation::setProgressStatus(const MString& text) {
    if (!active_ || !progressBar_) return MS::kFailure;
    status_ = text;
    return MS::kSuccess;
}
const char* MComputation::className() { return "MComputation"; }

// ---------------------------------------------------------------------------------------------------------------------
// MTimer

namespace {
double steadySeconds() {
    return std::chrono::duration<double>(std::chrono::steady_clock::now().time_since_epoch()).count();
}
}

MTimer::MTimer() : begin_(0.0), end_(0.0), running_(false) {}
MTimer::MTimer(const MTimer& other) : begin_(other.begin_), end_(other.end_), running_(other.running_) {}
MTimer::~MTimer() {}
void MTimer::beginTimer() {
    begin_ = steadySeconds();
    end_ = 0.0;
    running_ = true;
}
void MTimer::endTimer() {
    if (!running_) return;
    end_ = steadySeconds();
    running_ = false;
}
double MTimer::elapsedTime() {
    double elapsed = running_ ? steadySeconds() - begin_ : (end_ >= begin_ ? end_ - begin_ : 0.0);
    if (elapsed < 0.0) elapsed = 0.0;
    return std::floor(elapsed * 100.0 + 0.5) / 100.0;
}
MTimer& MTimer::operator=(const MTimer& rhs) {
    begin_ = rhs.begin_;
    end_ = rhs.end_;
    running_ = rhs.running_;
    return *this;
}
bool MTimer::operator==(const MTimer& rhs) const { return begin_ == rhs.begin_ && end_ == rhs.end_; }
bool MTimer::operator!=(const MTimer& rhs) const { return !(*this == rhs); }
void MTimer::clear() {
    begin_ = 0.0;
    end_ = 0.0;
    running_ = false;
}
