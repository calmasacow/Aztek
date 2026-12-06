// MFnDependencyNode: identity, aliases, flags, metadata and graph-timing state.

#include <maya/MDoubleArray.h>
#include <maya/MExternalContentInfoTable.h>
#include <maya/MExternalContentLocationTable.h>
#include <maya/MFnDependencyNode.h>
#include <maya/MObjectArray.h>
#include <maya/MStringArray.h>
#include <maya/MUuid.h>
#include <maya/adskDataAssociations.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnDependencyNode::className()) == "MFnDependencyNode");
    CHECK(MFnDependencyNode::kNormalAttr == MFnDependencyNode::MAttrClass(2));
    CHECK(MFnDependencyNode::kLocalDynamicAttr < MFnDependencyNode::kNormalAttr);
    CHECK(MFnDependencyNode::kTimerOff == MFnDependencyNode::MdgTimerState(0));
    CHECK(MFnDependencyNode::kTimerMetric_compute < MFnDependencyNode::kTimerMetrics);
    CHECK(MFnDependencyNode::kTimerType_inclusive < MFnDependencyNode::kTimerTypes);

    MFnDependencyNode maker;
    CHECK(maker.type() == MFn::kDependencyNode);

    MStatus status = MS::kSuccess;
    MFnDependencyNode node(MObject(), &status);
    CHECK(status == MStatus::kInvalidParameter);

    MStringArray aliases;
    MExternalContentInfoTable info;
    MExternalContentLocationTable locations;
    MObjectArray affected;
    MCallbackIdArray callbackIds;
    MDoubleArray values;
    MObject attribute;

    status = MS::kSuccess;
    CHECK(node.uniqueName(&status).length() == 0 && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.uuid(&status).valid() && status == MStatus::kInvalidParameter);
    node.setUuid(MUuid(), &status);
    CHECK(status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.reorderedAttribute(0, &status).isNull() && status == MStatus::kInvalidParameter);
    CHECK(node.getAffectedAttributes(MObject(), affected) == MStatus::kInvalidParameter);
    CHECK(node.getAffectedByAttributes(MObject(), affected) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.isTrackingEdits(&status) && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.hasUniqueName(&status) && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.parentNamespace(&status).length() == 0 && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.isNewAttribute(MObject(), &status) && status == MStatus::kInvalidParameter);
    CHECK(node.setFlag(1, true) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.isFlagSet(1, &status) && status == MStatus::kInvalidParameter);
    CHECK(node.setDoNotWrite(true) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.getAliasAttr(false, &status).isNull() && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.setAlias("a", "translate", MPlug(), true, &status) && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.findAlias("a", attribute, &status) && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.getAliasList(aliases, &status) && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.plugsAlias(MPlug(), &status).length() == 0 && status == MStatus::kInvalidParameter);
    MString alias;
    status = MS::kSuccess;
    CHECK(!node.getPlugsAlias(MPlug(), alias, &status) && status == MStatus::kInvalidParameter);
    CHECK(node.setIcon("az.png") == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.icon(&status).length() == 0 && status == MStatus::kInvalidParameter);
    CHECK(node.getExternalContent(info) == MStatus::kInvalidParameter);
    CHECK(node.addExternalContentForFileAttr(info, MObject()) == MStatus::kInvalidParameter);
    CHECK(node.setExternalContentForFileAttr(MObject(), locations) == MStatus::kInvalidParameter);
    CHECK(node.setExternalContent(locations) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.affectsAnimation(&status) && status == MStatus::kInvalidParameter);
    CHECK(node.setAffectsAnimation() == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.metadata(&status) == 0 && status == MStatus::kInvalidParameter);
    adsk::Data::Associations associations;
    CHECK(node.setMetadata(associations) == MStatus::kInvalidParameter);
    CHECK(node.deleteMetadata() == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.validateMetadata(alias) == MStatus::kInvalidParameter);
    CHECK(node.dgTimerOn() == MStatus::kInvalidParameter);
    CHECK(node.dgTimerOff() == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.dgTimerQueryState(&status) == MFnDependencyNode::kTimerInvalidState && status == MStatus::kInvalidParameter);
    CHECK(node.dgTimerReset() == MStatus::kInvalidParameter);
    CHECK(node.dgTimer(MFnDependencyNode::kTimerMetric_compute, MFnDependencyNode::kTimerType_self, &status) == 0.0);
    CHECK(node.dgCallbacks(MFnDependencyNode::kTimerType_self, aliases, values) == MStatus::kInvalidParameter);
    CHECK(node.dgCallbackIds(MFnDependencyNode::kTimerType_self, "compute", callbackIds, values) == MStatus::kInvalidParameter);
    CHECK(node.addAttribute(MObject(), MFnDependencyNode::kNormalAttr) == MStatus::kInvalidParameter);
    CHECK(node.removeAttribute(MObject(), MFnDependencyNode::kNormalAttr) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.setName("azNode", &status).length() == 0 && status == MStatus::kInvalidParameter);

    // Flags are handed out per plug-in and can be given back.
    status = MS::kFailure;
    unsigned int first = MFnDependencyNode::allocateFlag("azPlugin", &status);
    CHECK(status == MS::kSuccess && first != 0);
    unsigned int second = MFnDependencyNode::allocateFlag("azPlugin", 0);
    CHECK(second != 0 && second != first);
    CHECK(MFnDependencyNode::deallocateFlag("azPlugin", first) == MS::kSuccess);
    CHECK(MFnDependencyNode::deallocateFlag("azPlugin", first) == MStatus::kInvalidParameter);
    CHECK(MFnDependencyNode::deallocateAllFlags("azPlugin") == MS::kSuccess);
    MFnDependencyNode::enableDGTiming(true);
    MFnDependencyNode::enableDGTiming(false);

    CHECK(MFnDependencyNode::classification("azMissingType").length() == 0);
    return 0;
}
