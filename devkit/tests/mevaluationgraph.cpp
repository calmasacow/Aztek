// MEvaluationGraph: context, root, partial and manipulation state, and the static graph queries.

#include <maya/MEvaluationGraph.h>
#include <maya/MEvaluationNode.h>
#include <maya/MDGContext.h>
#include <maya/MTime.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MEvaluationGraph::className()) == "MEvaluationGraph");

    MEvaluationGraph graph;
    MStatus status = MS::kFailure;
    CHECK(graph.context(&status).isNormal());
    CHECK(status == MS::kSuccess);
    CHECK(!graph.partialEvaluation());
    CHECK(!graph.manipulationActive());
    MObject root = graph.rootNode().dependencyNode(&status);
    CHECK(root.isNull());

    graph.setPartialEvaluation(true);
    CHECK(graph.partialEvaluation());
    graph.setManipulationActive(true);
    CHECK(graph.manipulationActive());

    MTime when(4.0, MTime::kSeconds);
    MDGContext timed(when);
    graph.setContext(timed);
    CHECK(!graph.context(&status).isNormal());
    CHECK(status == MS::kSuccess);
    MTime readTime;
    CHECK(graph.context(&status).getTime(readTime) == MS::kSuccess);
    CHECK(readTime == when);

    MEvaluationNode node;
    graph.setRootNode(node);
    CHECK(graph.rootNode().dependencyNode().isNull());

    MEvaluationGraph owner = MEvaluationGraph::ownerGraph(node);
    CHECK(owner.context(0).isNormal());

    MEvaluationGraph fromContext = MEvaluationGraph::contextGraph(timed);
    MTime contextTime;
    CHECK(fromContext.context(0).getTime(contextTime) == MS::kSuccess);
    CHECK(contextTime == when);
    return 0;
}
