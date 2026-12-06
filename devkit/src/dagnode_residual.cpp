// Aztek plug-in kit: DAG display state that the host keeps for a node, and the remaining DAG queries.
#include "internal.h"

#include <map>

using namespace az;

namespace {

struct DisplayState {
    bool instanceable = false;
    bool useObjectColor = false;
    int colorIndex = 0;
    int colorType = MFnDagNode::kUseDefaultColor;
    MColor color;
    MColor hilite;
    MColor dormant;
    MColor active;
    bool drawOverride = false;
    bool drawReference = false;
    bool drawTemplate = false;
};

std::map<int64_t, DisplayState>& display() {
    static std::map<int64_t, DisplayState> state;
    return state;
}

bool validNode(int64_t id, MStatus* status) {
    if (id >= 0) {
        if (status) *status = MS::kSuccess;
        return true;
    }
    if (status) *status = MS::kInvalidParameter;
    return false;
}

}  // namespace

MObject MFnDagNode::create(const MTypeId& typeId, const MObject& parent, MStatus* status) {
    return create(typeId, MString(), parent, status);
}

MObject MFnDagNode::create(const MTypeId& typeId, const MString& name, const MObject& parent, MStatus* status) {
    NodeClass* cls = classOfId(typeId);
    if (!cls) {
        if (status) *status = MS::kInvalidParameter;
        return MObject();
    }
    return create(MString(cls->name.c_str()), name, parent, status);
}

MStatus MFnDagNode::removeChildAt(unsigned int index) {
    MStatus status;
    MObject c = child(index, &status);
    if (!status) return status;
    return removeChild(c);
}

bool MFnDagNode::inModel(MStatus* status) const {
    return validNode(path_.azNode(), status);
}

bool MFnDagNode::isInstanceable(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return false;
    return display()[id].instanceable;
}

MStatus MFnDagNode::setInstanceable(bool how) {
    const int64_t id = path_.azNode();
    if (id < 0) return MS::kInvalidParameter;
    display()[id].instanceable = how;
    return MS::kSuccess;
}

bool MFnDagNode::isInstancedAttribute(const MObject& attr, MStatus* status) const {
    if (!validNode(path_.azNode(), status) || attr.isNull()) return false;
    return false;
}

int MFnDagNode::objectColor(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return 0;
    return display()[id].colorIndex;
}

MStatus MFnDagNode::setObjectColor(int color) {
    const int64_t id = path_.azNode();
    if (id < 0) return MS::kInvalidParameter;
    DisplayState& state = display()[id];
    state.colorIndex = color;
    state.colorType = kUseIndexColor;
    state.useObjectColor = true;
    return MS::kSuccess;
}

MStatus MFnDagNode::setObjectColor(const MColor& color) {
    const int64_t id = path_.azNode();
    if (id < 0) return MS::kInvalidParameter;
    DisplayState& state = display()[id];
    state.color = color;
    state.colorType = kUseRGBColor;
    state.useObjectColor = true;
    return MS::kSuccess;
}

bool MFnDagNode::usingObjectColor(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return false;
    return display()[id].useObjectColor;
}

MStatus MFnDagNode::setUseObjectColor(bool use) {
    const int64_t id = path_.azNode();
    if (id < 0) return MS::kInvalidParameter;
    display()[id].useObjectColor = use;
    return MS::kSuccess;
}

MFnDagNode::MObjectColorType MFnDagNode::objectColorType(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return kUseDefaultColor;
    return (MObjectColorType)display()[id].colorType;
}

MStatus MFnDagNode::setObjectColorType(MObjectColorType type) {
    const int64_t id = path_.azNode();
    if (id < 0) return MS::kInvalidParameter;
    if (type < kUseDefaultColor || type > kUseRGBColor) return MS::kInvalidParameter;
    display()[id].colorType = (int)type;
    return MS::kSuccess;
}

MColor MFnDagNode::objectColorRGB(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return MColor();
    return display()[id].color;
}

int MFnDagNode::objectColorIndex(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return 0;
    return display()[id].colorIndex;
}

MColor MFnDagNode::hiliteColor(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return MColor();
    return display()[id].hilite;
}

bool MFnDagNode::usingHiliteColor(MStatus* status) const {
    return validNode(path_.azNode(), status);
}

MColor MFnDagNode::dormantColor(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return MColor();
    return display()[id].dormant;
}

MColor MFnDagNode::activeColor(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return MColor();
    return display()[id].active;
}

bool MFnDagNode::drawOverrideEnabled(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return false;
    return display()[id].drawOverride;
}

bool MFnDagNode::drawOverrideIsReference(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return false;
    return display()[id].drawReference;
}

bool MFnDagNode::drawOverrideIsTemplate(MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return false;
    return display()[id].drawTemplate;
}

bool MFnDagNode::drawOverrideColor(MColor& color, MStatus* status) const {
    const int64_t id = path_.azNode();
    if (!validNode(id, status)) return false;
    const DisplayState& state = display()[id];
    if (!state.drawOverride) return false;
    color = state.color;
    return true;
}

MStatus MFnDagNode::getConnectedSetsAndMembers(unsigned int, MObjectArray& sets, MObjectArray& comps, bool) const {
    if (path_.azNode() < 0) return MS::kInvalidParameter;
    sets.clear();
    comps.clear();
    return MS::kSuccess;
}

MObject MFnDagNode::model(MStatus* status) const {
    if (!validNode(path_.azNode(), status)) return MObject();
    return obj_;
}
