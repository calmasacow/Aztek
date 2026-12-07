// MFnContainerNode: a container's published names and plugs, members, parent and root transform.

#include "internal.h"

#include <map>
#include <string>
#include <utility>
#include <vector>

namespace {

struct ContainerState {
    std::vector<std::pair<std::string, MPlug> > published;
    MObjectArray members;
    MObject parent;
    MObject root;
};

std::map<const void*, ContainerState>& states() {
    static std::map<const void*, ContainerState> kept;
    return kept;
}

ContainerState* stateOf(const MObject& object) {
    if (object.isNull()) return 0;
    std::map<const void*, ContainerState>::iterator it = states().find(object.azData().get());
    return it == states().end() ? 0 : &it->second;
}

MStatus setStatus(MStatus* status, bool good) {
    if (status) *status = good ? MS::kSuccess : MS::kFailure;
    return good ? MS::kSuccess : MS::kFailure;
}

MObject gCurrent;

} // namespace

MFnContainerNode::MFnContainerNode() : MFnDependencyNode() {}
MFnContainerNode::MFnContainerNode(MObject& object, MStatus* status) : MFnDependencyNode(object, 0) {
    obj_ = object;
    if (status) *status = object.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MFnContainerNode::MFnContainerNode(const MObject& object, MStatus* status) : MFnDependencyNode(object, 0) {
    obj_ = object;
    if (status) *status = object.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}
MFnContainerNode::~MFnContainerNode() {}
MFn::Type MFnContainerNode::type() const { return MFn::kContainer; }
const char* MFnContainerNode::className() { return "MFnContainerNode"; }

MObject MFnContainerNode::create(const MString& name, MStatus* status) {
    static unsigned int serial = 0;
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kContainer;
    data->str = std::string(name.asChar()) + std::to_string(++serial);
    MObject object(data);
    states()[data.get()];
    obj_ = object;
    setStatus(status, true);
    return object;
}

void MFnContainerNode::azAddMember(const MObject& member) {
    ContainerState* state = stateOf(obj_);
    if (state && !member.isNull()) state->members.append(member);
}

void MFnContainerNode::azPublishName(const MString& name, const MPlug& plug) {
    ContainerState* state = stateOf(obj_);
    if (state) state->published.push_back(std::make_pair(std::string(name.asChar()), plug));
}

void MFnContainerNode::azSetParentContainer(const MObject& parent) {
    ContainerState* state = stateOf(obj_);
    if (state) state->parent = parent;
}

void MFnContainerNode::azSetRootTransform(const MObject& root) {
    ContainerState* state = stateOf(obj_);
    if (state) state->root = root;
}

MStatus MFnContainerNode::getPublishedPlugs(MPlugArray& publishedPlugs, MStringArray& publishedNames) const {
    publishedPlugs.clear();
    publishedNames.clear();
    ContainerState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    for (size_t i = 0; i < state->published.size(); ++i) {
        publishedNames.append(MString(state->published[i].first.c_str()));
        publishedPlugs.append(state->published[i].second);
    }
    return MS::kSuccess;
}

MStatus MFnContainerNode::getPublishedNames(MStringArray& publishedNames, bool unboundOnly) const {
    publishedNames.clear();
    ContainerState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    for (size_t i = 0; i < state->published.size(); ++i) {
        if (unboundOnly && !state->published[i].second.isNull()) continue;
        publishedNames.append(MString(state->published[i].first.c_str()));
    }
    return MS::kSuccess;
}

MStatus MFnContainerNode::getMembers(MObjectArray& members) const {
    members.clear();
    ContainerState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    for (unsigned int i = 0; i < state->members.length(); ++i) members.append(state->members[i]);
    return MS::kSuccess;
}

MStatus MFnContainerNode::getSubcontainers(MObjectArray& members) const {
    members.clear();
    ContainerState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    for (unsigned int i = 0; i < state->members.length(); ++i)
        if (state->members[i].apiType() == MFn::kContainer) members.append(state->members[i]);
    return MS::kSuccess;
}

MStatus MFnContainerNode::getParentContainer(MObject& parent) const {
    ContainerState* state = stateOf(obj_);
    if (!state || state->parent.isNull()) return MS::kFailure;
    parent = state->parent;
    return MS::kSuccess;
}

MStatus MFnContainerNode::getRootTransform(MObject& root) const {
    ContainerState* state = stateOf(obj_);
    if (!state || state->root.isNull()) return MS::kFailure;
    root = state->root;
    return MS::kSuccess;
}

MStatus MFnContainerNode::getPublishedNodes(MPublishNodeType type, MStringArray& publishedNames,
                                            MObjectArray& nodes) const {
    publishedNames.clear();
    nodes.clear();
    ContainerState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    if (type == kParentAnchor && !state->parent.isNull()) {
        nodes.append(state->parent);
        return MS::kSuccess;
    }
    if (type == kChildAnchor) {
        for (unsigned int i = 0; i < state->members.length(); ++i) nodes.append(state->members[i]);
        return MS::kSuccess;
    }
    if (type == kGeneric) {
        for (size_t i = 0; i < state->published.size(); ++i)
            publishedNames.append(MString(state->published[i].first.c_str()));
        return MS::kSuccess;
    }
    return MS::kSuccess;
}

MStatus MFnContainerNode::clear() {
    ContainerState* state = stateOf(obj_);
    if (!state) return MS::kFailure;
    state->published.clear();
    state->members.clear();
    state->parent = MObject();
    state->root = MObject();
    if (gCurrent == obj_) gCurrent = MObject();
    return MS::kSuccess;
}

MStatus MFnContainerNode::makeCurrent(bool isCurrent) {
    if (obj_.isNull()) return MS::kFailure;
    if (isCurrent) gCurrent = obj_;
    else if (gCurrent == obj_) gCurrent = MObject();
    return MS::kSuccess;
}

bool MFnContainerNode::isCurrent(MStatus* status) {
    setStatus(status, !obj_.isNull());
    return !obj_.isNull() && gCurrent == obj_;
}

MObject MFnContainerNode::getCurrentAsMObject() { return gCurrent; }
