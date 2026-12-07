// MFnContainerNode: published names and plugs, members, subcontainers, parent, root and the current container.

#include <maya/MFnContainerNode.h>
#include <maya/MObjectArray.h>
#include <maya/MPlugArray.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnContainerNode::className()) == "MFnContainerNode");
    MFnContainerNode empty;
    CHECK(empty.type() == MFn::kContainer);
    MStatus status = MS::kFailure;
    MStringArray names;
    CHECK(empty.getPublishedNames(names, false) == MS::kFailure);

    MFnContainerNode maker;
    MObject object = maker.create("asset", &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kContainer);

    MFnContainerNode container(object, &status);
    CHECK(status == MS::kSuccess);
    container.azPublishName("width", MPlug());
    container.azPublishName("height", MPlug());

    MStringArray publishedNames;
    MPlugArray publishedPlugs;
    CHECK(container.getPublishedPlugs(publishedPlugs, publishedNames) == MS::kSuccess);
    CHECK(publishedNames.length() == 2 && publishedPlugs.length() == 2);
    CHECK(std::string(publishedNames[0].asChar()) == "width");
    CHECK(container.getPublishedNames(publishedNames, true) == MS::kSuccess);
    CHECK(publishedNames.length() == 2);
    CHECK(container.getPublishedNames(publishedNames, false) == MS::kSuccess);
    CHECK(publishedNames.length() == 2);

    MFnContainerNode childMaker;
    MObject child = childMaker.create("child", &status);
    MFnContainerNode childContainer(child, &status);
    container.azAddMember(child);
    container.azAddMember(object);
    MObjectArray members;
    CHECK(container.getMembers(members) == MS::kSuccess);
    CHECK(members.length() == 2);
    MObjectArray subcontainers;
    CHECK(container.getSubcontainers(subcontainers) == MS::kSuccess);
    CHECK(subcontainers.length() == 2);

    MObject root;
    CHECK(container.getRootTransform(root) == MS::kFailure);
    container.azSetRootTransform(child);
    CHECK(container.getRootTransform(root) == MS::kSuccess && root == child);
    MObject parent;
    CHECK(container.getParentContainer(parent) == MS::kFailure);
    container.azSetParentContainer(object);
    CHECK(container.getParentContainer(parent) == MS::kSuccess && parent == object);

    MStringArray nodeNames;
    MObjectArray nodes;
    CHECK(container.getPublishedNodes(MFnContainerNode::kParentAnchor, nodeNames, nodes) == MS::kSuccess);
    CHECK(nodes.length() == 1 && nodes[0] == object);
    CHECK(container.getPublishedNodes(MFnContainerNode::kChildAnchor, nodeNames, nodes) == MS::kSuccess);
    CHECK(nodes.length() == 2);
    CHECK(container.getPublishedNodes(MFnContainerNode::kGeneric, nodeNames, nodes) == MS::kSuccess);
    CHECK(nodeNames.length() == 2);

    CHECK(!container.isCurrent(&status) && status == MS::kSuccess);
    CHECK(container.makeCurrent() == MS::kSuccess);
    CHECK(container.isCurrent(&status) && status == MS::kSuccess);
    CHECK(MFnContainerNode::getCurrentAsMObject() == object);
    CHECK(container.makeCurrent(false) == MS::kSuccess);
    CHECK(MFnContainerNode::getCurrentAsMObject().isNull());

    CHECK(container.clear() == MS::kSuccess);
    CHECK(container.getMembers(members) == MS::kSuccess && members.length() == 0);
    CHECK(container.getPublishedNames(publishedNames, false) == MS::kSuccess);
    CHECK(publishedNames.length() == 0);

    const MObject constObject = object;
    MFnContainerNode constContainer(constObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(constContainer.getMembers(members) == MS::kSuccess);
    return 0;
}
