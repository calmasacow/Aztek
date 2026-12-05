// MEdit and the edit classes it describes.

#include "internal.h"

#include <string>

namespace az {

struct EditState {
    MEdit::EditType type = MEdit::kNullEdit;
    std::string text;
    bool applied = false;
    bool failed = false;
    bool topLevel = true;
    const MPxEditData* editData = 0;
};

} // namespace

namespace {

az::EditState* stateOf(const void* state) { return static_cast<az::EditState*>(const_cast<void*>(state)); }

} // namespace

MPxEditData::MPxEditData() : _dataValue(0), _dataStringValue(0) {}
MPxEditData::~MPxEditData() { delete[] _dataStringValue; }
bool MPxEditData::isEqual(const MPxEditData* other) const { return other && performIsEqual(other); }
bool MPxEditData::isLessThan(const MPxEditData* other) const { return other && performIsLessThan(other); }
const char* MPxEditData::className() { return "MPxEditData"; }

MEdit::MEdit(const void* edit, int editType) : state_(new az::EditState) {
    stateOf(state_)->type = static_cast<EditType>(editType);
}

MEdit::MEdit(EditType type) : state_(new az::EditState) { stateOf(state_)->type = type; }

MEdit::~MEdit() { delete stateOf(state_); }

MEdit::EditType MEdit::editType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return state_ ? stateOf(state_)->type : kNullEdit;
}

MString MEdit::getString(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return state_ ? MString(stateOf(state_)->text.c_str()) : MString();
}

bool MEdit::isApplied(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return state_ && stateOf(state_)->applied;
}

bool MEdit::isFailed(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return state_ && stateOf(state_)->failed;
}

bool MEdit::isTopLevel(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return !state_ || stateOf(state_)->topLevel;
}

MStatus MEdit::setApplied(bool isApplied) {
    if (state_) stateOf(state_)->applied = isApplied;
    return MS::kSuccess;
}

MStatus MEdit::setFailed(bool failed) {
    if (state_) stateOf(state_)->failed = failed;
    return MS::kSuccess;
}

bool MEdit::hasEditData() const { return state_ && stateOf(state_)->editData != 0; }

bool MEdit::matches(const MPxEditData* editData) const {
    return state_ && stateOf(state_)->editData && stateOf(state_)->editData == editData;
}

const char* MEdit::className() { return "MEdit"; }

void MEdit::azSetString(const MString& text) {
    if (state_) stateOf(state_)->text = text.asChar();
}

void MEdit::azSetTopLevel(bool topLevel) {
    if (state_) stateOf(state_)->topLevel = topLevel;
}

void MEdit::azSetEditData(const MPxEditData* editData) {
    if (state_) stateOf(state_)->editData = editData;
}

// ---------------------------------------------------------------------------------------------------------------------
// MAddRemoveAttrEdit

MParentingEdit::MParentingEdit(const void* edit, int editType) : MEdit(edit, editType) {}
MParentingEdit::MParentingEdit(const MObject& child, const MObject& parent, const MString& childName, const MString& parentName)
    : MEdit(kParentEdit), child_(child), parent_(parent), childName_(childName), parentName_(parentName) {
    azSetString(childName + " -> " + parentName);
}
MParentingEdit::~MParentingEdit() {}
MObject MParentingEdit::parentedObject(MStatus* st) const {
    if (st) *st = child_.isNull() ? MStatus(MS::kFailure) : MStatus(MS::kSuccess);
    return child_;
}
MObject MParentingEdit::parent(MStatus* st) const {
    if (st) *st = parent_.isNull() ? MStatus(MS::kFailure) : MStatus(MS::kSuccess);
    return parent_;
}
MString MParentingEdit::parentedObjectName(MStatus* st) const { if (st) *st = MS::kSuccess; return childName_; }
MString MParentingEdit::parentName(MStatus* st) const { if (st) *st = MS::kSuccess; return parentName_; }
MEdit::EditType MParentingEdit::editType(MStatus* st) const { if (st) *st = MS::kSuccess; return kParentEdit; }
const char* MParentingEdit::className() { return "MParentingEdit"; }

MAddRemoveAttrEdit::MAddRemoveAttrEdit(const void* edit, int editType, bool isAdd)
    : MEdit(edit, editType), added_(isAdd) {}

MAddRemoveAttrEdit::MAddRemoveAttrEdit(const MObject& node, const MString& attributeName, bool isAttributeAdded)
    : MEdit(kAddRemoveAttrEdit), node_(node), attributeName_(attributeName), added_(isAttributeAdded) {}

MAddRemoveAttrEdit::~MAddRemoveAttrEdit() {}

MObject MAddRemoveAttrEdit::node(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return node_;
}

MString MAddRemoveAttrEdit::attributeName(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return attributeName_;
}

MString MAddRemoveAttrEdit::nodeName(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    if (node_.isNull()) return MString();
    return MFnDependencyNode(node_).name();
}

bool MAddRemoveAttrEdit::isAttributeAdded() const { return added_; }

MEdit::EditType MAddRemoveAttrEdit::editType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return kAddRemoveAttrEdit;
}

const char* MAddRemoveAttrEdit::className() { return "MAddRemoveAttrEdit"; }

// ---------------------------------------------------------------------------------------------------------------------
// MConnectDisconnectAttrEdit

MConnectDisconnectAttrEdit::MConnectDisconnectAttrEdit(const void* edit, int editType, bool isConnect)
    : MEdit(edit, editType), connection_(isConnect) {}

MConnectDisconnectAttrEdit::MConnectDisconnectAttrEdit(const MPlug& srcPlug, const MPlug& dstPlug, bool isConnection)
    : MEdit(kConnectDisconnectEdit), srcPlug_(srcPlug), dstPlug_(dstPlug), connection_(isConnection) {}

MConnectDisconnectAttrEdit::~MConnectDisconnectAttrEdit() {}

MPlug MConnectDisconnectAttrEdit::srcPlug(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return srcPlug_;
}

MPlug MConnectDisconnectAttrEdit::dstPlug(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return dstPlug_;
}

MString MConnectDisconnectAttrEdit::srcPlugName(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return srcPlug_.name();
}

MString MConnectDisconnectAttrEdit::dstPlugName(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return dstPlug_.name();
}

bool MConnectDisconnectAttrEdit::isConnection() const { return connection_; }

MEdit::EditType MConnectDisconnectAttrEdit::editType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return kConnectDisconnectEdit;
}

const char* MConnectDisconnectAttrEdit::className() { return "MConnectDisconnectAttrEdit"; }

// ---------------------------------------------------------------------------------------------------------------------
// MSetAttrEdit

MSetAttrEdit::MSetAttrEdit(const void* edit, int editType) : MEdit(edit, editType) {}
MSetAttrEdit::MSetAttrEdit(const MPlug& plug) : MEdit(kSetAttrEdit), plug_(plug) {}
MSetAttrEdit::~MSetAttrEdit() {}

MPlug MSetAttrEdit::plug(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return plug_;
}

MString MSetAttrEdit::plugName(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return plug_.name();
}

MEdit::EditType MSetAttrEdit::editType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return kSetAttrEdit;
}

const char* MSetAttrEdit::className() { return "MSetAttrEdit"; }
// MFcurveEdit

MFcurveEdit::MFcurveEdit(const void* edit, bool) : MEdit(edit, kFcurveEdit) {}
MFcurveEdit::MFcurveEdit(const MObject& fcurve) : MEdit(kFcurveEdit), fcurve_(fcurve) {}

MObject MFcurveEdit::fcurve(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return fcurve_;
}

MString MFcurveEdit::fcurveName(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    if (fcurve_.isNull()) return MString();
    return MFnDependencyNode(fcurve_).name();
}

MEdit::EditType MFcurveEdit::editType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return kFcurveEdit;
}

const char* MFcurveEdit::className() { return "MFcurveEdit"; }
