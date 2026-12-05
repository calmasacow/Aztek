// Aztek plug-in kit: the fine-grained topology cluster handed to a topology evaluator.
#pragma once
#include "custom_evaluator.h"
#include <cstddef>
#include <new>

class MTopologyClusterNode {
public:
    virtual ~MTopologyClusterNode();

    MPxTopologyEvaluator evaluator(MStatus* ReturnStatus) const;
    MEvaluationGraph ownerGraph(MStatus* ReturnStatus) const;

    class Evaluation_task {
    public:
        virtual ~Evaluation_task() {}
        virtual void execute() = 0;
        virtual void destroy() = 0;
        static void* allocate(size_t size);
        static void deallocate(void* memory, size_t size);
    };

    template <typename Body>
    class Evaluation_task_body : public Evaluation_task {
    public:
        void execute() override { body_(); }
        void destroy() override {
            this->~Evaluation_task_body();
            Evaluation_task::deallocate(this, sizeof(Evaluation_task_body<Body>));
        }
        static Evaluation_task_body<Body>* construct(const Body& body) {
            void* memory = Evaluation_task::allocate(sizeof(Evaluation_task_body<Body>));
            return new (memory) Evaluation_task_body(body);
        }

    private:
        explicit Evaluation_task_body(const Body& body) : body_(body) {}
        ~Evaluation_task_body() override {}
        Body body_;
    };

    template <typename Task>
    MEvaluationNode createNode(const char* nodeName, const Task& body, MPxNode::SchedulingType schedulingType,
                               const MEvaluationNode* associateWith, bool associateForEvaluation) {
        Evaluation_task* task = Evaluation_task_body<Task>::construct(body);
        return createNode_Imp(nodeName, task, schedulingType, associateWith, associateForEvaluation);
    }

    MEvaluationNode createNode(const char* nodeName, const MEvaluationNode& node,
                               MPxNode::SchedulingType schedulingType);
    MEvaluationNode connectionPort(const MEvaluationNode& outsideNode, const MEvaluationNode& insideNode) const;
    MObject asMObject(MStatus* ReturnStatus = 0) const;
    static const char* className();

    // The kit's own: makes a cluster for the queries above.
    MTopologyClusterNode();
    void setOwnerGraph(const MEvaluationGraph& graph);
    void setMObject(const MObject& object);

private:
    MEvaluationNode createNode_Imp(const char* nodeName, Evaluation_task* task,
                                   MPxNode::SchedulingType schedulingType, const MEvaluationNode* associateWith,
                                   bool associateForEvaluation);
    void* impl_;
};
