// MTopologyClusterNode: the topology cluster handle and its task allocation.

#include "internal.h"

namespace {

struct TopologyClusterImpl {
    MPxTopologyEvaluator evaluator;
    MEvaluationGraph graph;
    MObject object;
};

} // namespace

void* MTopologyClusterNode::Evaluation_task::allocate(size_t size) { return ::operator new(size); }
void MTopologyClusterNode::Evaluation_task::deallocate(void* memory, size_t) { ::operator delete(memory); }

MTopologyClusterNode::MTopologyClusterNode() : impl_(new TopologyClusterImpl) {}
MTopologyClusterNode::~MTopologyClusterNode() { delete static_cast<TopologyClusterImpl*>(impl_); }

MPxTopologyEvaluator MTopologyClusterNode::evaluator(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<TopologyClusterImpl*>(impl_)->evaluator;
}

MEvaluationGraph MTopologyClusterNode::ownerGraph(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<TopologyClusterImpl*>(impl_)->graph;
}

MEvaluationNode MTopologyClusterNode::createNode(const char*, const MEvaluationNode& node,
                                                 MPxNode::SchedulingType) {
    return node;
}

MEvaluationNode MTopologyClusterNode::connectionPort(const MEvaluationNode&, const MEvaluationNode& insideNode) const {
    return insideNode;
}

MEvaluationNode MTopologyClusterNode::createNode_Imp(const char*, Evaluation_task* task, MPxNode::SchedulingType,
                                                     const MEvaluationNode* associateWith, bool) {
    if (task) {
        task->execute();
        task->destroy();
    }
    return associateWith ? *associateWith : MEvaluationNode();
}

MObject MTopologyClusterNode::asMObject(MStatus* ReturnStatus) const {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return static_cast<TopologyClusterImpl*>(impl_)->object;
}

const char* MTopologyClusterNode::className() { return "MTopologyClusterNode"; }

void MTopologyClusterNode::setOwnerGraph(const MEvaluationGraph& graph) {
    static_cast<TopologyClusterImpl*>(impl_)->graph = graph;
}

void MTopologyClusterNode::setMObject(const MObject& object) {
    static_cast<TopologyClusterImpl*>(impl_)->object = object;
}
