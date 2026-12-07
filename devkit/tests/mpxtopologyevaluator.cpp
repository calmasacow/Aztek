// MPxTopologyEvaluator: the active switch, topology hooks and virtual dispatch.

#include <maya/MEvaluationGraph.h>
#include <maya/MEvaluationNode.h>
#include <maya/MPxTopologyEvaluator.h>
#include <maya/MTopologyClusterNode.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

struct Dispatch {
    int marks = 0;
    int pre = 0;
    int make = 0;
    int post = 0;
};

Dispatch dispatch;

class TestEvaluator : public MPxTopologyEvaluator {
public:
    bool markIfSupported(const MEvaluationNode*) override { ++dispatch.marks; return true; }
    void preMakeTopology(const MEvaluationGraph*) override { ++dispatch.pre; }
    bool makeTopology(MTopologyClusterNode*) override { ++dispatch.make; return false; }
    void postMakeTopology(const MEvaluationGraph*) override { ++dispatch.post; }
};

}  // namespace

int main() {
    CHECK(std::string(MPxTopologyEvaluator::className()) == "MPxTopologyEvaluator");
    MPxTopologyEvaluator base;
    MStatus status = MS::kFailure;
    CHECK(!base.active(&status) && status == MS::kSuccess);
    base.setActive(true, &status);
    CHECK(status == MS::kSuccess && base.active());
    base.setActive(false);
    CHECK(!base.active());

    MEvaluationNode node;
    CHECK(!base.markIfSupported(&node));
    base.preMakeTopology(0);
    CHECK(base.makeTopology(0));
    base.postMakeTopology(0);

    TestEvaluator derived;
    MPxTopologyEvaluator* evaluator = &derived;
    CHECK(evaluator->markIfSupported(&node));
    evaluator->preMakeTopology(0);
    CHECK(!evaluator->makeTopology(0));
    evaluator->postMakeTopology(0);
    CHECK(dispatch.marks == 1 && dispatch.pre == 1 && dispatch.make == 1 && dispatch.post == 1);
    return 0;
}
