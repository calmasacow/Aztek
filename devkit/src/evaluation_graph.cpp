// MEvaluationGraph: the context, root and mode flags of an evaluation graph.

#include "internal.h"

MEvaluationGraph::MEvaluationGraph() : context_(), partial_(false), root_(), manipulationActive_(false) {}

MEvaluationGraph::~MEvaluationGraph() {}

MDGContext MEvaluationGraph::context(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return context_;
}

bool MEvaluationGraph::partialEvaluation() const { return partial_; }

MEvaluationNode MEvaluationGraph::rootNode() const { return root_; }

bool MEvaluationGraph::manipulationActive() const { return manipulationActive_; }

MEvaluationGraph MEvaluationGraph::ownerGraph(const MEvaluationNode&) { return MEvaluationGraph(); }

MEvaluationGraph MEvaluationGraph::contextGraph(const MDGContext& context) {
    MEvaluationGraph graph;
    graph.setContext(context);
    return graph;
}

const char* MEvaluationGraph::className() { return "MEvaluationGraph"; }

void MEvaluationGraph::setContext(const MDGContext& context) { context_ = context; }

void MEvaluationGraph::setPartialEvaluation(bool partial) { partial_ = partial; }

void MEvaluationGraph::setRootNode(const MEvaluationNode& node) { root_ = node; }

void MEvaluationGraph::setManipulationActive(bool active) { manipulationActive_ = active; }

// ---------------------------------------------------------------------------------------------------------------------
// MEvaluationManager

MEvaluationManager::MEvaluationManager() {}
MEvaluationManager::~MEvaluationManager() {}
bool MEvaluationManager::graphConstructionActive() { return false; }
bool MEvaluationManager::evaluationManagerActive(const MDGContext&) { return false; }
bool MEvaluationManager::evaluationInExecution(const MDGContext&) { return false; }
const char* MEvaluationManager::className() { return "MEvaluationManager"; }
