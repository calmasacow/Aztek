// MPxCustomEvaluator: the evaluator state, consolidation mode, cluster hooks and virtual dispatch.

#include <maya/MCustomEvaluatorClusterNode.h>
#include <maya/MEvaluationGraph.h>
#include <maya/MEvaluationNode.h>
#include <maya/MPxCustomEvaluator.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

struct Dispatch {
    int marks = 0;
    int pre = 0;
    int post = 0;
    int initialize = 0;
    int ready = 0;
    int terminate = 0;
    int evaluate = 0;
    int prune = 0;
    bool wantPrune = false;
};

Dispatch dispatch;

class TestEvaluator : public MPxCustomEvaluator {
public:
    bool markIfSupported(const MEvaluationNode*) override { ++dispatch.marks; return true; }
    void preEvaluate(const MEvaluationGraph*) override { ++dispatch.pre; }
    void postEvaluate(const MEvaluationGraph*) override { ++dispatch.post; }
    bool clusterInitialize(const MCustomEvaluatorClusterNode*) override { ++dispatch.initialize; return false; }
    bool clusterReady(const MCustomEvaluatorClusterNode*) override { ++dispatch.ready; return false; }
    void clusterTerminate(const MCustomEvaluatorClusterNode*) override { ++dispatch.terminate; }
    void clusterEvaluate(const MCustomEvaluatorClusterNode*) override { ++dispatch.evaluate; }
    bool wantPruneExecution() const override { return dispatch.wantPrune; }
    bool pruneExecution(const MCustomEvaluatorClusterNode*) override { ++dispatch.prune; return true; }
};

}  // namespace

int main() {
    CHECK(std::string(MPxCustomEvaluator::className()) == "MPxCustomEvaluator");
    CHECK(MPxCustomEvaluator::kConsolidateNone == 0);
    CHECK(MPxCustomEvaluator::kConsolidateSubgraph == 1);
    CHECK(MPxCustomEvaluator::kConsolidateFlood == 2);

    MPxCustomEvaluator base;
    MStatus status = MS::kFailure;
    CHECK(!base.active(&status) && status == MS::kSuccess);
    base.setActive(true, &status);
    CHECK(status == MS::kSuccess && base.active());
    CHECK(!base.ready(&status) && status == MS::kSuccess);
    base.setReady(true, &status);
    CHECK(status == MS::kSuccess && base.ready());
    CHECK(base.consolidation(&status) == MPxCustomEvaluator::kConsolidateNone && status == MS::kSuccess);
    base.setConsolidation(MPxCustomEvaluator::kConsolidateSubgraph, &status);
    CHECK(status == MS::kSuccess && base.consolidation() == MPxCustomEvaluator::kConsolidateSubgraph);
    base.setConsolidation(MPxCustomEvaluator::kConsolidateFlood);
    CHECK(base.consolidation() == MPxCustomEvaluator::kConsolidateFlood);

    MEvaluationNode node;
    CHECK(!base.markIfSupported(&node));
    base.preEvaluate(0);
    base.postEvaluate(0);
    CHECK(base.clusterInitialize(0));
    CHECK(base.clusterReady(0));
    base.clusterTerminate(0);
    base.clusterEvaluate(0);
    CHECK(!base.wantPruneExecution());
    CHECK(!base.pruneExecution(0));

    TestEvaluator derived;
    MPxCustomEvaluator* evaluator = &derived;
    CHECK(evaluator->markIfSupported(&node));
    evaluator->preEvaluate(0);
    evaluator->postEvaluate(0);
    CHECK(!evaluator->clusterInitialize(0));
    CHECK(!evaluator->clusterReady(0));
    evaluator->clusterTerminate(0);
    evaluator->clusterEvaluate(0);
    CHECK(!evaluator->wantPruneExecution());
    CHECK(evaluator->pruneExecution(0));
    CHECK(dispatch.marks == 1 && dispatch.pre == 1 && dispatch.post == 1);
    CHECK(dispatch.initialize == 1 && dispatch.ready == 1 && dispatch.terminate == 1);
    CHECK(dispatch.evaluate == 1 && dispatch.prune == 1);
    return 0;
}
