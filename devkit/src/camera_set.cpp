// MPxCameraSet: the camera set node and its layer attributes.

#include "internal.h"

#include <algorithm>

MObject MPxCameraSet::cameraLayer;
MObject MPxCameraSet::camera;
MObject MPxCameraSet::sceneData;
MObject MPxCameraSet::active;
MObject MPxCameraSet::order;

namespace {

struct CameraSetInit {
    CameraSetInit() {
        MFnCompoundAttribute compound;
        MFnMessageAttribute message;
        MFnNumericAttribute numeric;
        MPxCameraSet::cameraLayer = compound.create(MString("cameraLayer"), MString("cl"));
        MPxCameraSet::camera = message.create(MString("camera"), MString("cam"));
        MPxCameraSet::sceneData = message.create(MString("sceneData"), MString("sd"));
        MPxCameraSet::active = numeric.create(MString("active"), MString("act"), MFnNumericData::kBoolean, 1.0);
        MPxCameraSet::order = numeric.create(MString("order"), MString("ord"), MFnNumericData::kLong, 0.0);
        compound.addChild(MPxCameraSet::camera);
        compound.addChild(MPxCameraSet::sceneData);
        compound.addChild(MPxCameraSet::active);
        compound.addChild(MPxCameraSet::order);
    }
};

CameraSetInit cameraSetInit;

} // namespace

MPxCameraSet::MPxCameraSet() : MPxNode() {}
MPxCameraSet::~MPxCameraSet() {}
MPxNode::Type MPxCameraSet::type() const { return MPxNode::kCameraSetNode; }
const char* MPxCameraSet::className() { return "MPxCameraSet"; }
MObject MPxCameraSet::thisMObject() const { return MPxNode::thisMObject(); }

// ---------------------------------------------------------------------------------------------------------------------
// MFnCameraSet

namespace {
struct CameraLayer {
    MDagPath camera;
    MObject sceneData;
    bool active = true;
    bool clearDepth = false;
    int order = 0;
};

struct CameraSetState {
    std::vector<CameraLayer> layers;
    std::string name;
};

std::map<const void*, CameraSetState>& cameraSets() {
    static std::map<const void*, CameraSetState> states;
    return states;
}

CameraSetState* cameraSetState(const MObject& object) {
    if (object.isNull() || object.apiType() != MFn::kCameraSet) return 0;
    return &cameraSets()[object.azData().get()];
}

MObject newCameraSet(const MString& name, MStatus* status) {
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kCameraSet;
    data->str = name.asChar();
    CameraSetState& state = cameraSets()[data.get()];
    state.name = data->str;
    if (status) *status = MS::kSuccess;
    return MObject(data);
}

void appendCameras(CameraSetState& state, const MDagPathArray& cameras, const MObjectArray* sets) {
    for (unsigned int i = 0; i < cameras.length(); ++i) {
        CameraLayer layer;
        layer.camera = cameras[i];
        if (sets && i < sets->length()) layer.sceneData = (*sets)[i];
        layer.order = (int)state.layers.size();
        state.layers.push_back(layer);
    }
}
}  // namespace

MFnCameraSet::MFnCameraSet() {}
MFnCameraSet::MFnCameraSet(MObject& object, MStatus* st) : MFnDependencyNode(object, st) {
    if (st) *st = object.apiType() == MFn::kCameraSet ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnCameraSet::MFnCameraSet(const MObject& object, MStatus* st) : MFnDependencyNode(object, st) {
    if (st) *st = object.apiType() == MFn::kCameraSet ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnCameraSet::~MFnCameraSet() {}
MFn::Type MFnCameraSet::type() const { return MFn::kCameraSet; }

MObject MFnCameraSet::create(MStatus* st) {
    MObject object = newCameraSet(MString(), st);
    obj_ = object;
    return object;
}

MObject MFnCameraSet::create(const MDagPathArray& cameras, MStatus* st) {
    MObject object = create(st);
    CameraSetState* state = cameraSetState(object);
    if (!state) return object;
    appendCameras(*state, cameras, 0);
    return object;
}

MObject MFnCameraSet::create(const MString& name, MStatus* st) {
    MObject object = newCameraSet(name, st);
    obj_ = object;
    return object;
}

MObject MFnCameraSet::create(const MDagPathArray& cameras, const MObjectArray& sets, MStatus* st) {
    MObject object = create(st);
    CameraSetState* state = cameraSetState(object);
    if (!state) return object;
    appendCameras(*state, cameras, &sets);
    return object;
}

MObject MFnCameraSet::create(const MString& name, const MDagPathArray& cameras, const MObjectArray& sets, MStatus* st) {
    MObject object = create(name, st);
    CameraSetState* state = cameraSetState(object);
    if (!state) return object;
    appendCameras(*state, cameras, &sets);
    return object;
}

MStatus MFnCameraSet::appendLayer(const MDagPath& camera, const MObject& set) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state) return MS::kInvalidParameter;
    CameraLayer layer;
    layer.camera = camera;
    layer.sceneData = set;
    layer.order = (int)state->layers.size();
    state->layers.push_back(layer);
    return MS::kSuccess;
}

MStatus MFnCameraSet::appendLayer(const MDagPath& camera) { return appendLayer(camera, MObject()); }

MStatus MFnCameraSet::insertLayer(unsigned int index, const MDagPath& camera, const MObject& set) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index > state->layers.size()) return MS::kInvalidParameter;
    CameraLayer layer;
    layer.camera = camera;
    layer.sceneData = set;
    layer.order = (int)index;
    for (size_t i = index; i < state->layers.size(); ++i) state->layers[i].order += 1;
    state->layers.insert(state->layers.begin() + index, layer);
    return MS::kSuccess;
}

MStatus MFnCameraSet::insertLayer(unsigned int index, const MDagPath& camera) {
    return insertLayer(index, camera, MObject());
}

MStatus MFnCameraSet::deleteLayer(unsigned int index) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    state->layers.erase(state->layers.begin() + index);
    return MS::kSuccess;
}

MStatus MFnCameraSet::clear() {
    CameraSetState* state = cameraSetState(obj_);
    if (!state) return MS::kInvalidParameter;
    state->layers.clear();
    return MS::kSuccess;
}

unsigned int MFnCameraSet::getNumLayers(MStatus* st) {
    CameraSetState* state = cameraSetState(obj_);
    if (st) *st = state ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return state ? (unsigned int)state->layers.size() : 0;
}

MStatus MFnCameraSet::setLayerCamera(unsigned int index, const MDagPath& camera) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    state->layers[index].camera = camera;
    return MS::kSuccess;
}

MStatus MFnCameraSet::getLayerCamera(unsigned int index, MDagPath& camera) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    camera = state->layers[index].camera;
    return MS::kSuccess;
}

MStatus MFnCameraSet::setLayerSceneData(unsigned int index, const MObject& set) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    state->layers[index].sceneData = set;
    return MS::kSuccess;
}

MStatus MFnCameraSet::getLayerSceneData(unsigned int index, MObject& set) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    set = state->layers[index].sceneData;
    return MS::kSuccess;
}

MStatus MFnCameraSet::setLayerActive(unsigned int index, bool isActive) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    state->layers[index].active = isActive;
    return MS::kSuccess;
}

bool MFnCameraSet::isLayerActive(unsigned int index, MStatus* st) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    if (st) *st = MS::kSuccess;
    return state->layers[index].active;
}

MStatus MFnCameraSet::setLayerOrder(unsigned int index, int order) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    state->layers[index].order = order;
    return MS::kSuccess;
}

MStatus MFnCameraSet::getLayerOrder(unsigned int index, int& order) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    order = state->layers[index].order;
    return MS::kSuccess;
}

MStatus MFnCameraSet::getSortedIndices(MUintArray& sortedIndices) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state) return MS::kInvalidParameter;
    sortedIndices.clear();
    std::vector<unsigned int> indices(state->layers.size());
    for (size_t i = 0; i < indices.size(); ++i) indices[i] = (unsigned int)i;
    for (size_t i = 0; i < indices.size(); ++i) {
        for (size_t j = i + 1; j < indices.size(); ++j) {
            const CameraLayer& a = state->layers[indices[i]];
            const CameraLayer& b = state->layers[indices[j]];
            if (b.order < a.order || (b.order == a.order && indices[j] < indices[i]))
                std::swap(indices[i], indices[j]);
        }
    }
    for (size_t i = 0; i < indices.size(); ++i) sortedIndices.append(indices[i]);
    return MS::kSuccess;
}

MStatus MFnCameraSet::setLayerClearDepthValue(unsigned int index, bool depth) {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    state->layers[index].clearDepth = depth;
    return MS::kSuccess;
}

MStatus MFnCameraSet::getLayerClearDepthValue(unsigned int index, bool& depth) const {
    CameraSetState* state = cameraSetState(obj_);
    if (!state || index >= state->layers.size()) return MS::kInvalidParameter;
    depth = state->layers[index].clearDepth;
    return MS::kSuccess;
}
