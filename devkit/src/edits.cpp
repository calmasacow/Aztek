// MEdit and the edit classes it describes.

#include "internal.h"

#include <algorithm>
#include <string>
#include <vector>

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

// ---------------------------------------------------------------------------------------------------------------------
// MItEdits

namespace {

struct EditRecord {
    MObject owner;
    MObject first;
    MObject second;
    MPlug firstPlug;
    MPlug secondPlug;
    MString firstName;
    MString secondName;
    std::string text;
    MEdit::EditType type;
    bool flag;
    bool applied;
    bool failed;
    bool topLevel;
    EditRecord()
        : text(), type(MEdit::kNullEdit), flag(false), applied(false), failed(false), topLevel(true) {}
};

std::vector<EditRecord>& editRecords() {
    static std::vector<EditRecord> records;
    return records;
}

bool recordTouches(const EditRecord& record, const MObject& target) {
    if (target.isNull()) return true;
    if (record.first == target || record.second == target) return true;
    if (!record.firstPlug.isNull() && record.firstPlug.node() == target) return true;
    if (!record.secondPlug.isNull() && record.secondPlug.node() == target) return true;
    return false;
}

bool recordNames(const EditRecord& record, const MString& target) {
    if (target.length() == 0) return true;
    return record.firstName == target || record.secondName == target;
}

MString textOf(const EditRecord& record) { return MString(record.text.c_str()); }

} // namespace

MEdit::MEdit(const MEdit& other) : state_(0) {
    if (other.state_) state_ = new az::EditState(*stateOf(other.state_));
}

MEdit& MEdit::operator=(const MEdit& other) {
    if (this == &other) return *this;
    delete stateOf(state_);
    state_ = other.state_ ? new az::EditState(*stateOf(other.state_)) : 0;
    return *this;
}

MStatus MItEdits::azAddEdit(const MObject& owner, const MEdit& edit) {
    EditRecord record;
    record.owner = owner;
    record.type = edit.editType();
    record.applied = edit.isApplied();
    record.failed = edit.isFailed();
    record.topLevel = edit.isTopLevel();
    record.text = edit.getString().asChar();

    if (const MAddRemoveAttrEdit* add = dynamic_cast<const MAddRemoveAttrEdit*>(&edit)) {
        record.first = add->node();
        record.firstName = add->attributeName();
        record.flag = add->isAttributeAdded();
        if (record.text.empty()) record.text = record.firstName.asChar();
    } else if (const MSetAttrEdit* set = dynamic_cast<const MSetAttrEdit*>(&edit)) {
        record.firstPlug = set->plug();
        record.firstName = set->plugName();
        if (record.text.empty()) record.text = record.firstName.asChar();
    } else if (const MParentingEdit* parent = dynamic_cast<const MParentingEdit*>(&edit)) {
        record.first = parent->parentedObject();
        record.second = parent->parent();
        record.firstName = parent->parentedObjectName();
        record.secondName = parent->parentName();
        if (record.text.empty()) record.text = record.firstName.asChar() + std::string(" -> ") + record.secondName.asChar();
    } else if (const MFcurveEdit* fcurve = dynamic_cast<const MFcurveEdit*>(&edit)) {
        record.first = fcurve->fcurve();
        record.firstName = fcurve->fcurveName();
        if (record.text.empty()) record.text = record.firstName.asChar();
    } else if (const MConnectDisconnectAttrEdit* connect = dynamic_cast<const MConnectDisconnectAttrEdit*>(&edit)) {
        record.firstPlug = connect->srcPlug();
        record.secondPlug = connect->dstPlug();
        record.firstName = connect->srcPlugName();
        record.secondName = connect->dstPlugName();
        record.flag = connect->isConnection();
        if (record.text.empty()) record.text = record.firstName.asChar();
    }
    editRecords().push_back(record);
    return MS::kSuccess;
}

MStatus MItEdits::azClearEdits(const MObject& owner) {
    std::vector<EditRecord>& records = editRecords();
    for (size_t i = 0; i < records.size();) {
        if (records[i].owner == owner) records.erase(records.begin() + static_cast<long>(i));
        else ++i;
    }
    return MS::kSuccess;
}

MItEdits::MItEdits(MObject& editsOwner, const MObject& targetNode, EditStatus editStatus, Direction direction,
                   MStatus* status)
    : owner_(editsOwner), target_(targetNode), editStatus_(editStatus), direction_(direction), at_(0), valid_(false) {
    azBuild();
    if (status) *status = valid_ ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}

MItEdits::MItEdits(MObject& editsOwner, const MString& targetNodeName, EditStatus editStatus, Direction direction,
                   MStatus* status)
    : owner_(editsOwner), targetName_(targetNodeName), editStatus_(editStatus), direction_(direction), at_(0),
      valid_(false) {
    azBuild();
    if (status) *status = valid_ ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}

MItEdits::~MItEdits() {}

void MItEdits::azBuild() {
    order_.clear();
    at_ = 0;
    valid_ = !owner_.isNull();
    if (!valid_) return;
    const std::vector<EditRecord>& records = editRecords();
    for (size_t i = 0; i < records.size(); ++i) {
        const EditRecord& record = records[i];
        if (!(record.owner == owner_)) continue;
        if (!recordTouches(record, target_)) continue;
        if (!recordNames(record, targetName_)) continue;
        if (editStatus_ == SUCCESSFUL_EDITS && record.failed) continue;
        order_.push_back(i);
    }
    if (direction_ == kReverse) std::reverse(order_.begin(), order_.end());
}

int MItEdits::azCurrent() const {
    if (!valid_ || at_ >= order_.size()) return -1;
    size_t index = order_[at_];
    return index < editRecords().size() ? static_cast<int>(index) : -1;
}

MStatus MItEdits::reset() {
    if (!valid_) return MS::kFailure;
    azBuild();
    return MS::kSuccess;
}

MStatus MItEdits::next() {
    if (!valid_) return MS::kFailure;
    if (at_ < order_.size()) ++at_;
    return MS::kSuccess;
}

bool MItEdits::isDone(MStatus* status) {
    if (status) *status = valid_ ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return !valid_ || at_ >= order_.size();
}

bool MItEdits::isReverse(MStatus* status) const {
    if (status) *status = valid_ ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
    return direction_ == kReverse;
}

MString MItEdits::currentEditString(MStatus* status) const {
    int index = azCurrent();
    if (index < 0) {
        if (status) *status = MS::kFailure;
        return MString();
    }
    if (status) *status = MS::kSuccess;
    return textOf(editRecords()[static_cast<size_t>(index)]);
}

MEdit::EditType MItEdits::currentEditType(MStatus* status) const {
    int index = azCurrent();
    if (index < 0) {
        if (status) *status = MS::kFailure;
        return MEdit::kNullEdit;
    }
    if (status) *status = MS::kSuccess;
    return editRecords()[static_cast<size_t>(index)].type;
}

bool MItEdits::removeCurrentEdit(MStatus* status) {
    int index = azCurrent();
    if (index < 0) {
        if (status) *status = MS::kFailure;
        return false;
    }
    editRecords().erase(editRecords().begin() + index);
    order_.erase(order_.begin() + static_cast<long>(at_));
    for (size_t i = 0; i < order_.size(); ++i)
        if (order_[i] > static_cast<size_t>(index)) --order_[i];
    if (status) *status = MS::kSuccess;
    return true;
}

MEdit MItEdits::edit(MStatus* status) const {
    int index = azCurrent();
    if (index < 0) {
        if (status) *status = MS::kFailure;
        return MEdit(MEdit::kNullEdit);
    }
    const EditRecord& record = editRecords()[static_cast<size_t>(index)];
    MEdit value(record.type);
    switch (record.type) {
        case MEdit::kAddRemoveAttrEdit: {
            MAddRemoveAttrEdit specific(record.first, record.firstName, record.flag);
            specific.setApplied(record.applied);
            specific.setFailed(record.failed);
            value = specific;
            break;
        }
        case MEdit::kSetAttrEdit: {
            MSetAttrEdit specific(record.firstPlug);
            specific.setApplied(record.applied);
            specific.setFailed(record.failed);
            value = specific;
            break;
        }
        case MEdit::kParentEdit: {
            MParentingEdit specific(record.first, record.second, record.firstName, record.secondName);
            specific.setApplied(record.applied);
            specific.setFailed(record.failed);
            value = specific;
            break;
        }
        case MEdit::kFcurveEdit: {
            MFcurveEdit specific(record.first);
            specific.setApplied(record.applied);
            specific.setFailed(record.failed);
            value = specific;
            break;
        }
        case MEdit::kConnectDisconnectEdit: {
            MConnectDisconnectAttrEdit specific(record.firstPlug, record.secondPlug, record.flag);
            specific.setApplied(record.applied);
            specific.setFailed(record.failed);
            value = specific;
            break;
        }
        default:
            value.azSetString(textOf(record));
            value.setApplied(record.applied);
            value.setFailed(record.failed);
            break;
    }
    if (status) *status = MS::kSuccess;
    return value;
}

MAddRemoveAttrEdit MItEdits::addRemoveAttrEdit(MStatus* status) const {
    int index = azCurrent();
    if (index < 0 || editRecords()[static_cast<size_t>(index)].type != MEdit::kAddRemoveAttrEdit) {
        if (status) *status = MS::kFailure;
        return MAddRemoveAttrEdit(MObject(), MString(), false);
    }
    const EditRecord& record = editRecords()[static_cast<size_t>(index)];
    if (status) *status = MS::kSuccess;
    return MAddRemoveAttrEdit(record.first, record.firstName, record.flag);
}

MSetAttrEdit MItEdits::setAttrEdit(MStatus* status) const {
    int index = azCurrent();
    if (index < 0 || editRecords()[static_cast<size_t>(index)].type != MEdit::kSetAttrEdit) {
        if (status) *status = MS::kFailure;
        return MSetAttrEdit(MPlug());
    }
    if (status) *status = MS::kSuccess;
    return MSetAttrEdit(editRecords()[static_cast<size_t>(index)].firstPlug);
}

MParentingEdit MItEdits::parentingEdit(MStatus* status) const {
    int index = azCurrent();
    if (index < 0 || editRecords()[static_cast<size_t>(index)].type != MEdit::kParentEdit) {
        if (status) *status = MS::kFailure;
        return MParentingEdit(MObject(), MObject(), MString(), MString());
    }
    const EditRecord& record = editRecords()[static_cast<size_t>(index)];
    if (status) *status = MS::kSuccess;
    return MParentingEdit(record.first, record.second, record.firstName, record.secondName);
}

MFcurveEdit MItEdits::fcurveEdit(MStatus* status) const {
    int index = azCurrent();
    if (index < 0 || editRecords()[static_cast<size_t>(index)].type != MEdit::kFcurveEdit) {
        if (status) *status = MS::kFailure;
        return MFcurveEdit(MObject());
    }
    if (status) *status = MS::kSuccess;
    return MFcurveEdit(editRecords()[static_cast<size_t>(index)].first);
}

MConnectDisconnectAttrEdit MItEdits::connectDisconnectEdit(MStatus* status) const {
    int index = azCurrent();
    if (index < 0 || editRecords()[static_cast<size_t>(index)].type != MEdit::kConnectDisconnectEdit) {
        if (status) *status = MS::kFailure;
        return MConnectDisconnectAttrEdit(MPlug(), MPlug(), false);
    }
    const EditRecord& record = editRecords()[static_cast<size_t>(index)];
    if (status) *status = MS::kSuccess;
    return MConnectDisconnectAttrEdit(record.firstPlug, record.secondPlug, record.flag);
}
