// MPxNode: the residual cache, evaluation, connection and internal-value surface.

#include <maya/MPxNode.h>
#include <maya/MPlugArray.h>
#include <maya/MTimeRange.h>
#include <maya/MEvaluationNode.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

class KitNode : public MPxNode {
public:
    KitNode() {}
    ~KitNode() override {}
};

int main() {
    CHECK(std::string(MPxNode::className()) == "MPxNode");

    KitNode node;
    MPlug plug, other;
    MDataHandle handle;
    MStatus status = MS::kFailure;
    CHECK(!node.getInternalValue(plug, handle));
    CHECK(!node.setInternalValue(plug, handle));
    CHECK(node.internalArrayCount(plug) == 0);
    node.copyInternalData(&node);

    bool legal = false;
    CHECK(node.legalConnection(plug, other, true, legal) == MS::kSuccess);
    CHECK(legal);
    legal = false;
    CHECK(node.legalDisconnection(plug, other, false, legal) == MS::kSuccess);
    CHECK(legal);

    MDGContext context;
    MEvaluationNode evaluation;
    CHECK(node.preEvaluation(context, evaluation) == MS::kSuccess);
    CHECK(node.postEvaluation(context, evaluation, MPxNode::kEvaluatedDirectly) == MS::kSuccess);

    MNodeCacheDisablingInfo disabling;
    MNodeCacheSetupInfo setup;
    MObjectArray attributes;
    node.getCacheSetup(evaluation, disabling, setup, attributes);
    CHECK(!disabling.isCacheDisabled());
    disabling.setCacheDisabled(true);
    CHECK(disabling.isCacheDisabled());
    CHECK(!setup.isCacheRequested());
    setup.setCacheRequested(true);
    CHECK(setup.isCacheRequested());

    MCacheSchema schema;
    CHECK(schema.length() == 0);
    schema.add(MPxNode::message);
    CHECK(schema.length() == 1);
    node.configCache(evaluation, schema);

    MTimeRange input(MTime(1.0, MTime::kSeconds), MTime(2.0, MTime::kSeconds));
    MTimeRange range = node.transformInvalidationRange(plug, input);
    CHECK(range.start() == input.start() && range.end() == input.end());
    CHECK(!node.hasInvalidationRangeTransformation());

    bool depends = true;
    CHECK(node.dependsOn(plug, other, depends) == MS::kSuccess);
    CHECK(!depends);
    bool saving = false;
    CHECK(node.shouldSave(plug, saving) == MS::kSuccess);
    CHECK(saving);
    CHECK(node.passThroughToOne(plug).isNull());
    MPlugArray many;
    CHECK(!node.passThroughToMany(plug, many));
    CHECK(!node.isTrackingTopology());
    CHECK(node.getFilesToArchive().length() == 0);
    CHECK(node.getFilesToArchive(true, true, true).length() == 0);

    MExternalContentInfoTable info;
    MExternalContentLocationTable locations;
    node.getExternalContent(info);
    node.setExternalContent(locations);
    CHECK(!node.addExternalContentForFileAttr(info, MPxNode::message));
    CHECK(!node.setExternalContentForFileAttr(MPxNode::message, locations));

    node._setMPSafe(true);
    (void)node._forceCache();
    (void)node._forceCache(context);
    CHECK(!node.getInternalValueInContext(plug, handle, context));
    CHECK(!node.setInternalValueInContext(plug, handle, context));
    CHECK(node.internalArrayCount(plug, context) == 0);

    CHECK(node.schedulingType() == MPxNode::kDefaultScheduling);
    CHECK(node.type() == MPxNode::kDependNode);
    (void)status;
    return 0;
}
