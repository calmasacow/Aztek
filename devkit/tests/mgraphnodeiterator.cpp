#include <maya/MGraphNodeIterator.h>
#include <maya/MCustomEvaluatorClusterNode.h>
#include <maya/MTopologyClusterNode.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MGraphNodeIterator::className()) == "MGraphNodeIterator");
    MStatus status;
    MGraphNodeIterator custom(static_cast<MCustomEvaluatorClusterNode*>(0), &status);
    CHECK(status == MS::kSuccess);
    CHECK(custom.isDone(&status));
    CHECK(status == MS::kSuccess);
    CHECK(custom.currentEvaluationNode(&status).dependencyNode(&status).isNull());
    custom.next(&status);
    CHECK(status == MS::kSuccess);
    custom.reset(&status);
    CHECK(status == MS::kSuccess);

    MGraphNodeIterator topology(static_cast<MTopologyClusterNode*>(0), &status);
    CHECK(status == MS::kSuccess);
    CHECK(topology.isDone());
    MGraphNodeIterator copy(topology, &status);
    CHECK(status == MS::kSuccess);
    CHECK(copy.isDone());
    MGraphNodeIterator assigned(custom);
    assigned = copy;
    CHECK(assigned.isDone());
    return 0;
}
