// MCustomEvaluatorClusterNode: scheduling, evaluator and graph handles, evaluation and object identity.

#include <maya/MCustomEvaluatorClusterNode.h>
#include <maya/MEvaluationGraph.h>
#include <maya/MEvaluationNode.h>
#include <maya/MPxCustomEvaluator.h>
#include <maya/MDGContext.h>
#include <maya/MObject.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MCustomEvaluatorClusterNode::className()) == "MCustomEvaluatorClusterNode");
    CHECK(std::string(MPxCustomEvaluator::className()) == "MPxCustomEvaluator");

    MCustomEvaluatorClusterNode cluster;
    MStatus status = MS::kFailure;
    CHECK(cluster.schedulingType(&status) == MCustomEvaluatorClusterNode::kParallel);
    CHECK(status == MS::kSuccess);
    cluster.setSchedulingType(MCustomEvaluatorClusterNode::kGloballySerial);
    CHECK(cluster.schedulingType() == MCustomEvaluatorClusterNode::kGloballySerial);

    MPxCustomEvaluator evaluator = cluster.evaluator(&status);
    CHECK(status == MS::kSuccess);
    CHECK(!evaluator.active(&status));
    CHECK(status == MS::kSuccess);
    CHECK(!evaluator.ready(&status));
    CHECK(status == MS::kSuccess);
    CHECK(evaluator.consolidation(&status) == MPxCustomEvaluator::kConsolidateNone);
    CHECK(status == MS::kSuccess);
    evaluator.setActive(true, &status);
    CHECK(status == MS::kSuccess);
    CHECK(evaluator.active());
    evaluator.setReady(true, &status);
    CHECK(evaluator.ready());
    evaluator.setConsolidation(MPxCustomEvaluator::kConsolidateFlood, &status);
    CHECK(evaluator.consolidation() == MPxCustomEvaluator::kConsolidateFlood);
    CHECK(evaluator.schedulingType(&cluster) == MCustomEvaluatorClusterNode::kGloballySerial);
    CHECK(evaluator.clusterInitialize(&cluster));
    CHECK(evaluator.clusterReady(&cluster));
    CHECK(!evaluator.wantPruneExecution());
    CHECK(!evaluator.pruneExecution(&cluster));
    evaluator.preEvaluate(0);
    evaluator.postEvaluate(0);
    evaluator.clusterTerminate(&cluster);
    evaluator.clusterEvaluate(&cluster);

    MEvaluationGraph graph;
    MTime when(2.0, MTime::kSeconds);
    MDGContext timed(when);
    graph.setContext(timed);
    cluster.setOwnerGraph(graph);
    MEvaluationGraph owner = cluster.ownerGraph(&status);
    CHECK(status == MS::kSuccess);
    CHECK(!owner.context(&status).isNormal());
    CHECK(status == MS::kSuccess);

    MObject object;
    cluster.setMObject(object);
    CHECK(cluster.asMObject(&status).isNull());
    CHECK(status == MS::kSuccess);
    cluster.evaluate(&status);
    CHECK(status == MS::kSuccess);
    MEvaluationNode node;
    cluster.evaluateNode(node, &status);
    CHECK(status == MS::kSuccess);
    return 0;
}
