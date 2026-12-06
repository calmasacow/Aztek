// Aztek plug-in kit: GPU deformers and the evaluation graph's nodes.
//
// Aztek deforms on the CPU only. A plug-in may register a GPU override for its deformer; the registration is accepted
// and kept, and the deformer's own deform() is what runs. The OpenCL calls such an override makes are declared in
// <clew/clew_cl.h> and do nothing.
#pragma once
#include "plugin.h"
#include <clew/clew_cl.h>

class MCustomEvaluatorClusterNode;
class MTopologyClusterNode;
class MEvaluationNodeIterator;

// A node in the evaluation graph. The kit evaluates through the DG, so the graph links and the dirty and skipped
// attributes a node carries are the ones connect, skipEvaluation and a copy put there; a node made without them
// reports the empty graph.
class MEvaluationNode {
public:
    MEvaluationNode();
    ~MEvaluationNode();
    MEvaluationNode(const MEvaluationNode& evalNode);
    int parentCount() const;
    MEvaluationNode parent(int index) const;
    int childCount() const;
    MEvaluationNode child(int index) const;
    MEvaluationNodeIterator iterator(MStatus* status = 0) const;
    bool dirtyPlugExists(const MObject& attribute, MStatus* status = 0) const;
    MPlug dirtyPlug(const MObject& attribute, MStatus* status = 0) const;
    MObject dependencyNode(MStatus* status = 0) const;
    MDataBlock datablock(MStatus* status = 0) const;
    void connect(MEvaluationNode& child, MStatus* status = 0);
    void skipEvaluation(const MObject& attribute, bool allowSingleDownstreamDependency = false, MStatus* status = 0) const;
    bool skippingEvaluation(const MObject& attribute, MStatus* status = 0) const;

private:
    friend class MEvaluationNodeIterator;
    struct GraphState;
    // The skipped attributes are set from a const evaluation node, as the reference allows.
    mutable std::shared_ptr<GraphState> graph_;
    MObject node_;
};

// Walks the dirty plugs of an evaluation node. The kit's evaluation node holds no dirty plug list, so the traversal is
// empty; the iterator still copies, resets and reports itself done as the reference does.
class MEvaluationNodeIterator {
public:
    ~MEvaluationNodeIterator();
    MEvaluationNodeIterator(const MEvaluationNode& node, MStatus* status = 0);
    MEvaluationNodeIterator(const MEvaluationNodeIterator& it);
    MEvaluationNodeIterator& operator=(MEvaluationNodeIterator& it);
    MPlug plug();
    bool isDone() const;
    void next();
    void reset();
    static const char* className();

private:
    const MEvaluationNode* node_;
    int at_;
    bool done_;
};

// Walks the evaluation nodes of an evaluator or topology cluster. The kit's clusters hold no graph node list, so the
// traversal is empty and reports itself done.
class MGraphNodeIterator {
public:
    ~MGraphNodeIterator();
    MGraphNodeIterator(const MCustomEvaluatorClusterNode* cluster, MStatus* status);
    MGraphNodeIterator(const MTopologyClusterNode* topoCluster, MStatus* status);
    MGraphNodeIterator(const MGraphNodeIterator& iterator, MStatus* status = 0);
    MGraphNodeIterator& operator=(const MGraphNodeIterator& it);
    bool isDone(MStatus* status = 0) const;
    MEvaluationNode currentEvaluationNode(MStatus* status = 0) const;
    void next(MStatus* status = 0) const;
    void reset(MStatus* status = 0);
    static const char* className();

private:
    bool done_;
};

// Holds an OpenCL object; Aztek never makes one, so these are always empty.
// The live graph the evaluation manager walks. Aztek evaluates through the DG, so a graph here is a lightweight
// container for its context, root and mode flags rather than a stored dependency graph.
class MEvaluationGraph {
public:
    virtual ~MEvaluationGraph();

    MDGContext context(MStatus* ReturnStatus) const;
    bool partialEvaluation() const;
    MEvaluationNode rootNode() const;
    bool manipulationActive() const;
    static MEvaluationGraph ownerGraph(const MEvaluationNode& evalNode);
    static MEvaluationGraph contextGraph(const MDGContext& context);
    static const char* className();

    // The kit's own: makes a graph for the queries above.
    MEvaluationGraph();
    void setContext(const MDGContext& context);
    void setPartialEvaluation(bool partial);
    void setRootNode(const MEvaluationNode& node);
    void setManipulationActive(bool active);

private:
    MDGContext context_;
    bool partial_;
    MEvaluationNode root_;
    bool manipulationActive_;
};

// The evaluation manager's process-wide state. Aztek evaluates through the DG, so the manager is never active.
class MEvaluationManager {
public:
    static bool graphConstructionActive();
    static bool evaluationManagerActive(const MDGContext& context);
    static bool evaluationInExecution(const MDGContext& context);
    static const char* className();

private:
    MEvaluationManager();
    ~MEvaluationManager();
};

class MAutoCLMem {
public:
    // The handle is borrowed: the kit has no reference counting to add or drop, and copying an auto pointer copies
    // the borrowed handle itself.
    class NoRef {};
    MAutoCLMem();
    ~MAutoCLMem();
    MAutoCLMem(const MAutoCLMem& other);
    MAutoCLMem& operator=(const MAutoCLMem& other);
    MAutoCLMem(cl_mem value, NoRef dummy);
    void attach(cl_mem m);
    cl_mem detach();
    void reset();
    bool isNull() const;
    const cl_mem* getReadOnlyRef() const;
    cl_mem* getReferenceForAssignment();
    cl_mem get() const;
    bool operator==(const MAutoCLMem& other) const;
    bool operator==(cl_mem other) const;
    bool operator!() const;
    void swap(MAutoCLMem& other);
    bool operator<(const MAutoCLMem& other) const;

private:
    cl_mem mem_;
};

class MAutoCLKernel {
public:
    MAutoCLKernel();
    ~MAutoCLKernel();
    MAutoCLKernel(const MAutoCLKernel& other);
    MAutoCLKernel(MAutoCLKernel&& other);
    MAutoCLKernel& operator=(const MAutoCLKernel& other);
    MAutoCLKernel& operator=(MAutoCLKernel&& other);
    class NoRef {};
    MAutoCLKernel(cl_kernel k, NoRef);
    void attach(cl_kernel k);
    cl_kernel detach();
    void reset();
    bool isNull() const;
    cl_kernel get() const;
    const cl_kernel* getReadOnlyRef() const;
    cl_kernel* getReferenceForAssignment();
    bool operator==(const MAutoCLKernel& other) const;
    bool operator==(cl_kernel other) const;
    bool operator!() const;
    void swap(MAutoCLKernel& other);
    bool operator<(const MAutoCLKernel& other) const;

private:
    cl_kernel kernel_;
};

class MAutoCLEvent {
public:
    MAutoCLEvent();
    MAutoCLEvent(const MAutoCLEvent& other);
    MAutoCLEvent(MAutoCLEvent&& other);
    ~MAutoCLEvent();
    // A raw handle taken over without changing its reference count.
    class NoRef {};
    MAutoCLEvent(cl_event value, NoRef);
    MAutoCLEvent& operator=(const MAutoCLEvent& other);
    MAutoCLEvent& operator=(MAutoCLEvent&& other);
    void attach(cl_event e);
    cl_event detach();
    void reset();
    bool isNull() const;
    cl_event get() const;
    const cl_event* getReadOnlyRef() const;
    cl_event* getReferenceForAssignment();
    bool operator==(const MAutoCLEvent& other) const;
    bool operator==(cl_event other) const;
    bool operator!() const;
    void swap(MAutoCLEvent& other);
    bool operator<(const MAutoCLEvent& other) const;

private:
    cl_event event_;
};

// A GPU buffer with the size the data last needed. Aztek has no OpenCL device, so the calls report that no buffer
// could be made; the object still moves, resets and answers its empty state.
class MOpenCLBuffer {
public:
    MOpenCLBuffer(cl_context gpuContext, cl_mem_flags flags);
    MOpenCLBuffer(cl_context gpuContext, cl_mem_flags flags, size_t size, void* host_ptr, cl_int* err);
    MOpenCLBuffer();
    MOpenCLBuffer(MOpenCLBuffer&& other);
    ~MOpenCLBuffer();
    MOpenCLBuffer& operator=(MOpenCLBuffer&& other);
    void reset();
    cl_int uploadDataToGPU(cl_command_queue gpuQueue, cl_bool blocking_write, size_t offset, size_t size, void* host_ptr,
                           cl_uint numEvents, const cl_event* events);
    cl_int ensureBufferSize(size_t size);
    size_t bufferSize() const;
    MAutoCLMem buffer();
    const MAutoCLMem buffer() const;
    MAutoCLEvent bufferReadyEvent();

private:
    cl_context context_;
    cl_mem_flags flags_;
    size_t size_;
    MAutoCLMem mem_;
    MAutoCLEvent event_;
};

class MGPUDeformerBuffer {
public:
    MGPUDeformerBuffer();
    bool isValid() const;
    const MAutoCLMem& buffer() const;
    const MAutoCLEvent& bufferReadyEvent() const;
    void setBufferReadyEvent(const MAutoCLEvent& e);
    unsigned int elementCount() const;
    unsigned int elementSize() const;
    MString name() const;

private:
    MAutoCLMem mem_;
    MAutoCLEvent event_;
};

class MGPUDeformerData {
public:
    MGPUDeformerData();
    MGPUDeformerBuffer getBuffer(const MString& name) const;
    void setBuffer(const MGPUDeformerBuffer& buffer);
};

class MPxGPUDeformer {
public:
    enum DeformerStatus { kDeformerSuccess = 0, kDeformerFailure, kDeformerRetryMainThread, kDeformerPassThrough };
    MPxGPUDeformer();
    virtual ~MPxGPUDeformer();
    virtual DeformerStatus evaluate(MDataBlock& block, const MEvaluationNode& evaluationNode, const MPlug& plug, const MGPUDeformerData& inputData, MGPUDeformerData& outputData);
    virtual void terminate();
    static MString sPositionsName();
    static MString sNormalsName();
    static MString sGeometryMatrixName();
    static MString sInverseGeometryMatrixName();
    MGPUDeformerBuffer createOutputBuffer(const MGPUDeformerBuffer& inputBuffer);
    bool hasAttributeChanged(const MEvaluationNode& evaluationNode, const MObject& attr) const;
};

class MGPUDeformerRegistrationInfo {
public:
    MGPUDeformerRegistrationInfo();
    virtual ~MGPUDeformerRegistrationInfo();
    virtual MPxGPUDeformer* createGPUDeformer() = 0;
    virtual bool validateNodeInGraph(MDataBlock& block, const MEvaluationNode& evaluationNode, const MPlug& plug, MStringArray* messages);
    virtual bool validateNodeValues(MDataBlock& block, const MEvaluationNode& evaluationNode, const MPlug& plug, MStringArray* messages);
};

class MGPUDeformerRegistry {
public:
    static MStatus registerGPUDeformerCreator(const MString& nodeClassName, const MString& registrantId, MGPUDeformerRegistrationInfo* info);
    static MStatus deregisterGPUDeformerCreator(const MString& nodeClassName, const MString& registrantId);
    static MStatus addConditionalAttribute(const MString& nodeClassName, const MString& registrantId, const MObject& attr);
    static MStatus removeConditionalAttribute(const MString& nodeClassName, const MString& registrantId, const MObject& attr);
};

class MOpenCLInfo {
public:
    static cl_context getOpenCLContext();
    static cl_device_id getOpenCLDeviceId();
    static cl_command_queue getMayaDefaultOpenCLCommandQueue();
    static cl_command_queue getOpenCLCommandQueue();
    static MAutoCLKernel getOpenCLKernel(const MString& fileName, const MString& kernelName);
    static MAutoCLKernel getOpenCLKernelFromString(const MString& source, const MString& uniqueName, const MString& kernelName);
    static bool releaseOpenCLKernel(MAutoCLKernel& kernel);
    static void checkCLErrorStatus(cl_int err);
    static size_t openCLMaxWorkGroupSize();
    static cl_command_queue createOpenCLCommandQueue();
    static void appendMessage(MStringArray* messages, const char* format, ...);
    static void appendMessage(MStringArray* messages, const MStringResourceId* formatResourceId, ...);
    static bool supportsDoublePrecision();
};
