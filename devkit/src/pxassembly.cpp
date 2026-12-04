// MPxAssembly: the assembly proxy base, its activation flow, namespace and lifecycle hooks.

#include "internal.h"

#include <string>

namespace {

bool assemblyHasNode(const MPxAssembly& assembly) { return !assembly.thisMObject().isNull(); }

} // namespace

MPxAssembly::MPxAssembly()
    : azRepNamespace_(),
      azRepNamespaceSet_(false),
      azActivating_(false),
      azDoNotWrite_(false),
      azInstancePtr_(0) {}

MPxAssembly::~MPxAssembly() {}

MPxNode::Type MPxAssembly::type() const { return MPxNode::kAssembly; }

bool MPxAssembly::activate(const MString& representation) {
    if (!performInactivate()) return false;
    return performActivate(representation);
}

bool MPxAssembly::isActive(const MString& representation) const {
    return getActive() == representation;
}

MString MPxAssembly::getRepNamespace() const {
    if (azRepNamespaceSet_) return MString(azRepNamespace_.c_str());
    std::string base = name().asChar();
    const std::string::size_type separator = base.find_last_of(":|");
    if (separator != std::string::npos) base = base.substr(separator + 1);
    return MString((base + "_NS").c_str());
}

void MPxAssembly::updateRepNamespace(const MString& repNamespace) {
    azRepNamespace_ = repNamespace.asChar();
    azRepNamespaceSet_ = true;
}

bool MPxAssembly::supportsEdits() const { return false; }

bool MPxAssembly::supportsMemberChanges() const { return false; }

bool MPxAssembly::canRepApplyEdits(const MString&) const { return false; }

bool MPxAssembly::handlesAddEdits() const { return false; }

MStatus MPxAssembly::addEdits() { return MS::kFailure; }

void MPxAssembly::beforeSave() {}

void MPxAssembly::postLoad() {}

void MPxAssembly::memberAdded(MObject&) {}

void MPxAssembly::memberRemoved(MObject&) {}

bool MPxAssembly::performActivate(const MString& representation) {
    azActivating_ = true;
    const bool activated = activateRep(representation);
    azActivating_ = false;
    if (!activated) return false;
    postActivateRep(representation);
    preApplyEdits();
    postApplyEdits();
    return true;
}

bool MPxAssembly::performInactivate() {
    azActivating_ = true;
    preUnapplyEdits();
    postUnapplyEdits();
    const bool inactivated = inactivateRep();
    azActivating_ = false;
    return inactivated;
}

bool MPxAssembly::inactivateRep() { return true; }

void MPxAssembly::postActivateRep(const MString&) {}

void MPxAssembly::preApplyEdits() {}

void MPxAssembly::preUnapplyEdits() {}

void MPxAssembly::postApplyEdits() {}

void MPxAssembly::postUnapplyEdits() {}

MString MPxAssembly::getInitialRep(const MObject&, bool& hasInitialRep, MStatus* ReturnStatus) const {
    hasInitialRep = false;
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString();
}

const char* MPxAssembly::className() { return "MPxAssembly"; }

void* MPxAssembly::getInstancePtr() { return azInstancePtr_; }

void MPxAssembly::setInstancePtr(void* ptr) { azInstancePtr_ = ptr; }

bool MPxAssembly::activating() const { return azActivating_; }

MTypeId MPxAssembly::typeId() const { return MPxNode::typeId(); }

MString MPxAssembly::typeName() const { return MPxNode::typeName(); }

MString MPxAssembly::name() const { return MPxNode::name(); }

MObject MPxAssembly::thisMObject() const { return MPxNode::thisMObject(); }

MStatus MPxAssembly::setExistWithoutInConnections(bool flag) {
    return MPxNode::setExistWithoutInConnections(flag);
}

bool MPxAssembly::existWithoutInConnections(MStatus* ReturnStatus) const {
    return MPxNode::existWithoutInConnections(ReturnStatus);
}

MStatus MPxAssembly::setExistWithoutOutConnections(bool flag) {
    return MPxNode::setExistWithoutOutConnections(flag);
}

bool MPxAssembly::existWithoutOutConnections(MStatus* ReturnStatus) const {
    return MPxNode::existWithoutOutConnections(ReturnStatus);
}

MStatus MPxAssembly::addSetAttrEdit(const MString&, const MString&, const MString&, MPxEditData*) {
    return assemblyHasNode(*this) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MPxAssembly::addConnectAttrEdit(const MString&, const MString&, const MString&, MPxEditData*) {
    return assemblyHasNode(*this) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MPxAssembly::addDisconnectAttrEdit(const MString&, const MString&, const MString&, MPxEditData*) {
    return assemblyHasNode(*this) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MPxAssembly::addDeleteAttrEdit(const MString&, const MString&, const MString&, MPxEditData*) {
    return assemblyHasNode(*this) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MPxAssembly::addAddAttrEdit(const MString&, const MString&, const MString&, const MString&, const MString&,
                                    MPxEditData*) {
    return assemblyHasNode(*this) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MStatus MPxAssembly::addParentEdit(const MString&, const MString&, const MString&, const MString&, MPxEditData*) {
    return assemblyHasNode(*this) ? MStatus(MS::kSuccess) : MStatus(MS::kFailure);
}

MDataBlock MPxAssembly::forceCache() { return MDataBlock(0); }

MStatus MPxAssembly::setDoNotWrite(bool flag) {
    azDoNotWrite_ = flag;
    return MS::kSuccess;
}

bool MPxAssembly::doNotWrite(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return azDoNotWrite_;
}

void MPxAssembly::setMPSafe(bool) {}

MString MPxAssembly::getInitialRep(const MObject&, MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString();
}
