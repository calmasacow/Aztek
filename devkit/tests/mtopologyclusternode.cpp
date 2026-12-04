// MTopologyClusterNode: evaluator and graph handles, task creation, ports and object identity.

#include <maya/MTopologyClusterNode.h>
#include <maya/MPxTopologyEvaluator.h>
#include <maya/MEvaluationGraph.h>
#include <maya/MEvaluationNode.h>
#include <maya/MDGContext.h>
#include <maya/MObject.h>
#include <maya/MStatus.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

class TestEvaluator : public MPxTopologyEvaluator {
public:
    bool markIfSupported(const MEvaluationNode*) override { return true; }
    bool makeTopology(MTopologyClusterNode*) override { return true; }
};

int main() {
    CHECK(std::string(MTopologyClusterNode::className()) == "MTopologyClusterNode");
    CHECK(std::string(MPxTopologyEvaluator::className()) == "MPxTopologyEvaluator");

    MTopologyClusterNode cluster;
    MStatus status = MS::kFailure;
    MPxTopologyEvaluator evaluator = cluster.evaluator(&status);
    CHECK(status == MS::kSuccess);
    CHECK(!evaluator.active(&status));
    evaluator.setActive(true, &status);
    CHECK(evaluator.active());

    MEvaluationGraph graph;
    MTime when(3.0, MTime::kSeconds);
    graph.setContext(MDGContext(when));
    cluster.setOwnerGraph(graph);
    MEvaluationGraph owner = cluster.ownerGraph(&status);
    CHECK(status == MS::kSuccess);
    CHECK(owner.context(&status).getTime() == when);

    MObject object;
    cluster.setMObject(object);
    CHECK(cluster.asMObject(&status).isNull());

    int executed = 0;
    MEvaluationNode associate;
    auto body = [&executed]() { ++executed; };
    MEvaluationNode made = cluster.createNode("task", body, MPxNode::kSerial, &associate, true);
    CHECK(executed == 1);
    CHECK(made.dependencyNode().isNull());

    MEvaluationNode inside;
    CHECK(cluster.connectionPort(associate, inside).dependencyNode().isNull());
    MEvaluationNode fromNode = cluster.createNode("copy", inside, MPxNode::kParallel);
    CHECK(fromNode.dependencyNode().isNull());

    TestEvaluator derived;
    MPxTopologyEvaluator* base = &derived;
    MEvaluationNode node;
    CHECK(base->markIfSupported(&node));
    CHECK(base->makeTopology(&cluster));
    base->preMakeTopology(&graph);
    base->postMakeTopology(&graph);
    return 0;
}
