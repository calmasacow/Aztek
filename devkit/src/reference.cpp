// MFnReference: the file names, namespace, parent and nodes of a reference or reference-edits file.

#include "internal.h"

#include <map>
#include <string>

namespace {

struct ReferenceState {
    std::string fileName;
    std::string nameSpace;
    MObject parent;
    MObjectArray nodes;
    bool loaded = true;
    bool locked = false;
    bool exportEdits = false;
};

std::map<const void*, ReferenceState>& states() {
    static std::map<const void*, ReferenceState> kept;
    return kept;
}

const void* keyOf(const MObject& object) { return object.azData().get(); }

ReferenceState* stateOf(const MObject& object) {
    if (object.isNull()) return 0;
    std::map<const void*, ReferenceState>::iterator it = states().find(keyOf(object));
    return it == states().end() ? 0 : &it->second;
}

MStatus setStatus(MStatus* status, bool good) { return status ? (*status = good ? MStatus(MS::kSuccess) : MStatus(MS::kFailure)) : (good ? MS::kSuccess : MS::kFailure); }

std::string baseName(const std::string& path) {
    size_t slash = path.find_last_of("/\\");
    return slash == std::string::npos ? path : path.substr(slash + 1);
}

bool gIgnoreReferenceEdits = false;

} // namespace

MFnReference::MFnReference() : MFnDependencyNode() {}
MFnReference::MFnReference(MObject& object, MStatus* status) : MFnDependencyNode(object, 0) {
    obj_ = object;
    if (status) *status = object.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MFnReference::MFnReference(const MObject& object, MStatus* status) : MFnDependencyNode(object, 0) {
    obj_ = object;
    if (status) *status = object.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MFnReference::~MFnReference() {}
MFn::Type MFnReference::type() const { return MFn::kReference; }
const char* MFnReference::className() { return "MFnReference"; }

MObject MFnReference::create(const MString& fileName, const MString& nameSpace, MStatus* status) {
    static unsigned int serial = 0;
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kReference;
    data->str = std::string(fileName.asChar()) + ":" + std::to_string(++serial);
    MObject object(data);
    ReferenceState& state = states()[data.get()];
    state.fileName = fileName.asChar();
    state.nameSpace = nameSpace.asChar();
    obj_ = object;
    setStatus(status, true);
    return object;
}

void MFnReference::azSetParent(const MObject& parent) {
    ReferenceState* state = stateOf(obj_);
    if (state) state->parent = parent;
}

void MFnReference::azAddNode(const MObject& node) {
    ReferenceState* state = stateOf(obj_);
    if (state && !node.isNull()) state->nodes.append(node);
}

bool MFnReference::isValidReference(MStatus* status) const {
    bool valid = !obj_.isNull();
    setStatus(status, valid);
    return valid;
}

MString MFnReference::fileName(bool, bool includePath, bool, MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    if (!state) {
        setStatus(status, false);
        return MString();
    }
    setStatus(status, true);
    return MString(includePath ? state->fileName.c_str() : baseName(state->fileName).c_str());
}

MString MFnReference::associatedNamespace(bool shortName, MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    if (!state) {
        setStatus(status, false);
        return MString();
    }
    setStatus(status, true);
    if (!shortName) return MString(state->nameSpace.c_str());
    std::string name = state->nameSpace;
    size_t colon = name.find_last_of(':');
    if (colon != std::string::npos) name = name.substr(colon + 1);
    return MString(name.c_str());
}

MString MFnReference::parentFileName(bool, bool includePath, bool, MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    if (!state || state->parent.isNull()) {
        setStatus(status, false);
        return MString();
    }
    ReferenceState* parent = stateOf(state->parent);
    if (!parent) {
        setStatus(status, false);
        return MString();
    }
    setStatus(status, true);
    return MString(includePath ? parent->fileName.c_str() : baseName(parent->fileName).c_str());
}

MObject MFnReference::parentReference(MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    setStatus(status, state && !state->parent.isNull());
    return state ? state->parent : MObject();
}

MObject MFnReference::parentAssembly(MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    MObject parent = state ? state->parent : MObject();
    bool assembly = !parent.isNull() && parent.apiType() == MFn::kAssembly;
    setStatus(status, assembly);
    return assembly ? parent : MObject();
}

bool MFnReference::containsNode(const MObject& node, MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    if (!state || node.isNull()) {
        setStatus(status, false);
        return false;
    }
    for (unsigned int i = 0; i < state->nodes.length(); ++i) {
        if (state->nodes[i] == node) {
            setStatus(status, true);
            return true;
        }
    }
    setStatus(status, true);
    MFnDagNode dag(node, 0);
    for (unsigned int i = 0; i < state->nodes.length(); ++i)
        if (dag.isChildOf(state->nodes[i])) return true;
    return false;
}

bool MFnReference::containsNodeExactly(const MObject& node, MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    bool found = false;
    if (state) {
        for (unsigned int i = 0; i < state->nodes.length() && !found; ++i) found = state->nodes[i] == node;
    }
    setStatus(status, state != 0);
    return found;
}

void MFnReference::nodes(MObjectArray& out, MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    out.clear();
    if (!state) {
        setStatus(status, false);
        return;
    }
    for (unsigned int i = 0; i < state->nodes.length(); ++i) out.append(state->nodes[i]);
    setStatus(status, true);
}

bool MFnReference::isLoaded(MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    setStatus(status, state != 0);
    return state && state->loaded;
}

bool MFnReference::isLocked(MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    setStatus(status, state != 0);
    return state && state->locked;
}

bool MFnReference::isExportEditsFile(MStatus* status) const {
    ReferenceState* state = stateOf(obj_);
    setStatus(status, state != 0);
    return state && state->exportEdits;
}

bool MFnReference::ignoreReferenceEdits() { return gIgnoreReferenceEdits; }
void MFnReference::setIgnoreReferenceEdits(bool ignoreEdits) { gIgnoreReferenceEdits = ignoreEdits; }
