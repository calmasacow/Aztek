// MItDependencyGraph: direction, traversal, level, filter and relationship state.

#include <maya/MItDependencyGraph.h>
#include <cassert>
#include <cstring>

int main() {
    assert(std::strcmp(MItDependencyGraph::className(), "MItDependencyGraph") == 0);

    MObject none;
    MStatus status = MS::kSuccess;
    MItDependencyGraph graph(none, MFn::kInvalid, MItDependencyGraph::kDownstream, MItDependencyGraph::kDepthFirst,
                             MItDependencyGraph::kNodeLevel, &status);
    assert(status == MS::kInvalidParameter);
    assert(graph.isDone(&status));
    assert(status == MS::kSuccess);

    assert(graph.currentFilter(&status) == MFn::kInvalid);
    assert(graph.atNodeLevel(&status));
    assert(graph.currentLevel(&status) == MItDependencyGraph::kNodeLevel);
    assert(graph.currentTraversal(&status) == MItDependencyGraph::kDepthFirst);
    assert(graph.isTraversalDepthFirst(&status));

    assert(graph.currentRelationship(&status) == MItDependencyGraph::kDependsOn);
    assert(graph.setCurrentRelationship(MItDependencyGraph::kConnectedTo) == MS::kSuccess);
    assert(graph.currentRelationship(&status) == MItDependencyGraph::kConnectedTo);
    assert(graph.setCurrentRelationship(MItDependencyGraph::kEvaluationGraph) == MS::kSuccess);
    assert(graph.currentRelationship(&status) == MItDependencyGraph::kEvaluationGraph);

    assert(graph.isDirectionDownStream(&status));
    assert(graph.toggleDirection() == MS::kSuccess);
    assert(!graph.isDirectionDownStream(&status));
    assert(graph.currentDirection(&status) == MItDependencyGraph::kUpstream);
    assert(graph.toggleDirection() == MS::kSuccess);
    assert(graph.currentDirection(&status) == MItDependencyGraph::kDownstream);

    assert(graph.toggleTraversal() == MS::kSuccess);
    assert(graph.currentTraversal(&status) == MItDependencyGraph::kBreadthFirst);
    assert(!graph.isTraversalDepthFirst(&status));
    assert(graph.toggleTraversal() == MS::kSuccess);
    assert(graph.isTraversalDepthFirst(&status));

    assert(!graph.isPruningOnFilter(&status));
    assert(graph.enablePruningOnFilter() == MS::kSuccess);
    assert(graph.isPruningOnFilter(&status));
    assert(graph.disablePruningOnFilter() == MS::kSuccess);
    assert(!graph.isPruningOnFilter(&status));

    assert(!graph.isTraversingOverWorldSpaceDependents(&status));
    assert(graph.setTraversalOverWorldSpaceDependents(true) == MS::kSuccess);
    assert(graph.isTraversingOverWorldSpaceDependents(&status));
    assert(graph.setTraversalOverWorldSpaceDependents(false) == MS::kSuccess);
    assert(!graph.isTraversingOverWorldSpaceDependents(&status));

    assert(graph.toggleLevel() == MS::kSuccess);
    assert(graph.currentLevel(&status) == MItDependencyGraph::kPlugLevel);
    assert(!graph.atNodeLevel(&status));
    assert(graph.toggleLevel() == MS::kSuccess);
    assert(graph.atNodeLevel(&status));

    assert(!graph.thisNodeHasUnknownType(&status));
    assert(status == MS::kSuccess);

    assert(graph.resetFilter() == MS::kSuccess);
    assert(graph.setCurrentFilter(MFn::kTransform) == MS::kSuccess);
    assert(graph.currentFilter(&status) == MFn::kTransform);

    MObjectArray nodes;
    nodes.append(none);
    assert(graph.getNodesVisited(nodes) == MS::kSuccess);
    assert(nodes.length() == 0);
    MPlugArray plugs;
    assert(graph.getPlugsVisited(plugs) == MS::kSuccess);
    assert(plugs.length() == 0);
    MObjectArray nodePath;
    assert(graph.getNodePath(nodePath) == MS::kSuccess);
    assert(nodePath.length() == 0);
    MPlugArray plugPath;
    assert(graph.getPlugPath(plugPath) == MS::kSuccess);
    assert(plugPath.length() == 0);

    status = MS::kSuccess;
    assert(graph.rootPlug(&status).isNull());
    assert(status == MS::kFailure);
    status = MS::kSuccess;
    assert(graph.thisPlug(&status).isNull());
    assert(status == MS::kFailure);
    status = MS::kSuccess;
    assert(graph.previousPlug(&status).isNull());
    assert(status == MS::kFailure);

    status = MS::kSuccess;
    assert(graph.resetTo(none) == MS::kInvalidParameter);
    assert(graph.isDone(&status));
    return 0;
}
