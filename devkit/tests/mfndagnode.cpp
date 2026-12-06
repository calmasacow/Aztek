// MFnDagNode: display colour, instancing, draw-override queries and the remaining child operations.

#include <maya/MColor.h>
#include <maya/MFnDagNode.h>
#include <maya/MObjectArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnDagNode::className()) == "MFnDagNode");
    CHECK(MFnDagNode::kUseDefaultColor == MFnDagNode::MObjectColorType(0));
    CHECK(MFnDagNode::kUseIndexColor == MFnDagNode::MObjectColorType(1));
    CHECK(MFnDagNode::kUseRGBColor == MFnDagNode::MObjectColorType(2));

    MFnDagNode node;
    CHECK(node.type() == MFn::kDagNode);
    MStatus status = MS::kSuccess;
    CHECK(!node.inModel(&status) && status == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.isInstanceable(&status) && status == MStatus::kInvalidParameter);
    CHECK(node.setInstanceable(true) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.isInstancedAttribute(MObject(), &status) && status == MStatus::kInvalidParameter);
    CHECK(node.removeChildAt(0) == MStatus::kInvalidParameter);

    status = MS::kSuccess;
    CHECK(node.objectColor(&status) == 0 && status == MStatus::kInvalidParameter);
    CHECK(node.setObjectColor(3) == MStatus::kInvalidParameter);
    CHECK(node.setObjectColor(MColor(1, 0, 0)) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.usingObjectColor(&status) && status == MStatus::kInvalidParameter);
    CHECK(node.setUseObjectColor(true) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.objectColorType(&status) == MFnDagNode::kUseDefaultColor && status == MStatus::kInvalidParameter);
    CHECK(node.setObjectColorType(MFnDagNode::kUseRGBColor) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(!node.usingHiliteColor(&status) && status == MStatus::kInvalidParameter);
    CHECK(node.hiliteColor(&status) == MColor() && status == MStatus::kInvalidParameter);
    CHECK(node.dormantColor(&status) == MColor() && status == MStatus::kInvalidParameter);
    CHECK(node.activeColor(&status) == MColor() && status == MStatus::kInvalidParameter);
    CHECK(node.objectColorIndex(&status) == 0 && status == MStatus::kInvalidParameter);
    CHECK(node.objectColorRGB(&status) == MColor() && status == MStatus::kInvalidParameter);

    status = MS::kSuccess;
    CHECK(!node.drawOverrideEnabled(&status) && status == MStatus::kInvalidParameter);
    CHECK(!node.drawOverrideIsReference(&status) && status == MStatus::kInvalidParameter);
    CHECK(!node.drawOverrideIsTemplate(&status) && status == MStatus::kInvalidParameter);
    MColor color;
    CHECK(!node.drawOverrideColor(color, &status) && status == MStatus::kInvalidParameter);

    MObjectArray sets, members;
    CHECK(node.getConnectedSetsAndMembers(0, sets, members, true) == MStatus::kInvalidParameter);
    status = MS::kSuccess;
    CHECK(node.model(&status).isNull() && status == MStatus::kInvalidParameter);

    MObject nothing;
    CHECK(node.setObject(nothing) == MStatus::kInvalidParameter);
    CHECK(node.create(MTypeId(0x7FF00000)) .isNull());
    return 0;
}
