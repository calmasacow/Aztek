// Aztek plug-in kit: the custom evaluation manager's cluster handle and evaluator base.
#pragma once
#include "gpu.h"

class MPxCustomEvaluator;
class MTopologyClusterNode;

// One self-contained cluster of work handed to a custom evaluator.
class MCustomEvaluatorClusterNode {
public:
    enum SchedulingType {
        kParallel,
        kSerial,
        kGloballySerial,
        kUntrusted,
        kLast
    };

    virtual ~MCustomEvaluatorClusterNode();

    MPxCustomEvaluator evaluator(MStatus* ReturnStatus) const;
    MEvaluationGraph ownerGraph(MStatus* ReturnStatus) const;
    MCustomEvaluatorClusterNode::SchedulingType schedulingType(MStatus* ReturnStatus = 0) const;
    void evaluate(MStatus* ReturnStatus = 0) const;
    void evaluateNode(const MEvaluationNode& node, MStatus* ReturnStatus) const;
    MObject asMObject(MStatus* ReturnStatus = 0) const;
    static const char* className();

    // The kit's own: makes a cluster for the queries above.
    MCustomEvaluatorClusterNode();
    void setSchedulingType(SchedulingType schedulingType);
    void setOwnerGraph(const MEvaluationGraph& graph);
    void setMObject(const MObject& object);

private:
    void* impl_;
};

// The plug-in's custom evaluator: its state, consolidation mode and cluster hooks.
class MPxCustomEvaluator {
public:
    MPxCustomEvaluator();
    virtual ~MPxCustomEvaluator();

    bool active(MStatus* ReturnStatus = 0) const;
    void setActive(bool isNowActive, MStatus* ReturnStatus = 0);
    bool ready(MStatus* ReturnStatus = 0) const;
    void setReady(bool isNowReady, MStatus* ReturnStatus = 0);

    enum ConsolidationType { kConsolidateNone, kConsolidateSubgraph, kConsolidateFlood };
    ConsolidationType consolidation(MStatus* ReturnStatus = 0) const;
    void setConsolidation(ConsolidationType newType, MStatus* ReturnStatus = 0);

    virtual bool markIfSupported(const MEvaluationNode* node);
    virtual MCustomEvaluatorClusterNode::SchedulingType schedulingType(const MCustomEvaluatorClusterNode* cluster);
    virtual void preEvaluate(const MEvaluationGraph* graph);
    virtual void postEvaluate(const MEvaluationGraph* graph);
    virtual bool clusterInitialize(const MCustomEvaluatorClusterNode* cluster);
    virtual bool clusterReady(const MCustomEvaluatorClusterNode* cluster);
    virtual void clusterTerminate(const MCustomEvaluatorClusterNode* cluster);
    virtual void clusterEvaluate(const MCustomEvaluatorClusterNode* cluster);
    virtual bool wantPruneExecution() const;
    virtual bool pruneExecution(const MCustomEvaluatorClusterNode* cluster);
    static const char* className();

private:
    bool active_;
    bool ready_;
    ConsolidationType consolidation_;
};

// The topology override evaluator: claims nodes and builds a fine-grained topology.
class MPxTopologyEvaluator {
public:
    MPxTopologyEvaluator();
    virtual ~MPxTopologyEvaluator();

    bool active(MStatus* ReturnStatus = 0) const;
    void setActive(bool isNowActive, MStatus* ReturnStatus = 0);

    virtual bool markIfSupported(const MEvaluationNode* node);
    virtual void preMakeTopology(const MEvaluationGraph* graph);
    virtual bool makeTopology(MTopologyClusterNode* cluster);
    virtual void postMakeTopology(const MEvaluationGraph* graph);
    static const char* className();

private:
    bool active_;
};
