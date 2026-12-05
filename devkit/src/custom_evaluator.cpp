// MCustomEvaluatorClusterNode and MPxCustomEvaluator: the custom evaluation handles. MEvaluationGraph lives in
// evaluation_graph.cpp.

#include "internal.h"

namespace {

struct ClusterImpl {
    MPxCustomEvaluator evaluator;
    MEvaluationGraph graph;
    MCustomEvaluatorClusterNode::SchedulingType scheduling = MCustomEvaluatorClusterNode::kParallel;
    MObject object;
};

} // namespace

MCustomEvaluatorClusterNode::MCustomEvaluatorClusterNode() : impl_(new ClusterImpl) {}
MCustomEvaluatorClusterNode::~MCustomEvaluatorClusterNode() { delete static_cast<ClusterImpl*>(impl_); }

MPxCustomEvaluator MCustomEvaluatorClusterNode::evaluator(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<ClusterImpl*>(impl_)->evaluator;
}

MEvaluationGraph MCustomEvaluatorClusterNode::ownerGraph(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<ClusterImpl*>(impl_)->graph;
}

MCustomEvaluatorClusterNode::SchedulingType MCustomEvaluatorClusterNode::schedulingType(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<ClusterImpl*>(impl_)->scheduling;
}

void MCustomEvaluatorClusterNode::evaluate(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}

void MCustomEvaluatorClusterNode::evaluateNode(const MEvaluationNode&, MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}

MObject MCustomEvaluatorClusterNode::asMObject(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<ClusterImpl*>(impl_)->object;
}

const char* MCustomEvaluatorClusterNode::className() { return "MCustomEvaluatorClusterNode"; }

void MCustomEvaluatorClusterNode::setSchedulingType(SchedulingType schedulingType) {
    static_cast<ClusterImpl*>(impl_)->scheduling = schedulingType;
}

void MCustomEvaluatorClusterNode::setOwnerGraph(const MEvaluationGraph& graph) {
    static_cast<ClusterImpl*>(impl_)->graph = graph;
}

void MCustomEvaluatorClusterNode::setMObject(const MObject& object) {
    static_cast<ClusterImpl*>(impl_)->object = object;
}

// ---------------------------------------------------------------------------------------------------------------------
// MPxCustomEvaluator

MPxCustomEvaluator::MPxCustomEvaluator() : active_(false), ready_(false), consolidation_(kConsolidateNone) {}
MPxCustomEvaluator::~MPxCustomEvaluator() {}

bool MPxCustomEvaluator::active(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return active_;
}
void MPxCustomEvaluator::setActive(bool isNowActive, MStatus* ReturnStatus) {
    active_ = isNowActive;
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}
bool MPxCustomEvaluator::ready(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return ready_;
}
void MPxCustomEvaluator::setReady(bool isNowReady, MStatus* ReturnStatus) {
    ready_ = isNowReady;
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}
MPxCustomEvaluator::ConsolidationType MPxCustomEvaluator::consolidation(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return consolidation_;
}
void MPxCustomEvaluator::setConsolidation(ConsolidationType newType, MStatus* ReturnStatus) {
    consolidation_ = newType;
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}
bool MPxCustomEvaluator::markIfSupported(const MEvaluationNode*) { return false; }
MCustomEvaluatorClusterNode::SchedulingType MPxCustomEvaluator::schedulingType(
    const MCustomEvaluatorClusterNode* cluster) {
    return cluster ? cluster->schedulingType(0) : MCustomEvaluatorClusterNode::kParallel;
}
void MPxCustomEvaluator::preEvaluate(const MEvaluationGraph*) {}
void MPxCustomEvaluator::postEvaluate(const MEvaluationGraph*) {}
bool MPxCustomEvaluator::clusterInitialize(const MCustomEvaluatorClusterNode*) { return true; }
bool MPxCustomEvaluator::clusterReady(const MCustomEvaluatorClusterNode*) { return true; }
void MPxCustomEvaluator::clusterTerminate(const MCustomEvaluatorClusterNode*) {}
void MPxCustomEvaluator::clusterEvaluate(const MCustomEvaluatorClusterNode*) {}
bool MPxCustomEvaluator::wantPruneExecution() const { return false; }
bool MPxCustomEvaluator::pruneExecution(const MCustomEvaluatorClusterNode*) { return false; }
const char* MPxCustomEvaluator::className() { return "MPxCustomEvaluator"; }

// ---------------------------------------------------------------------------------------------------------------------
// MPxTopologyEvaluator

MPxTopologyEvaluator::MPxTopologyEvaluator() : active_(false) {}
MPxTopologyEvaluator::~MPxTopologyEvaluator() {}
bool MPxTopologyEvaluator::active(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return active_;
}
void MPxTopologyEvaluator::setActive(bool isNowActive, MStatus* ReturnStatus) {
    active_ = isNowActive;
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
}
bool MPxTopologyEvaluator::markIfSupported(const MEvaluationNode*) { return false; }
void MPxTopologyEvaluator::preMakeTopology(const MEvaluationGraph*) {}
bool MPxTopologyEvaluator::makeTopology(MTopologyClusterNode*) { return true; }
void MPxTopologyEvaluator::postMakeTopology(const MEvaluationGraph*) {}
const char* MPxTopologyEvaluator::className() { return "MPxTopologyEvaluator"; }
