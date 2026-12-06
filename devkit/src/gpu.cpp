// Aztek plug-in kit: GPU deformers, registered and never made. See aztek/kit/gpu.h.
#include "internal.h"
#include <aztek/kit/gpu.h>
#include <map>
#include <cstdarg>
#include <cstdio>

// A node's links and the attributes set on it. Children are held, parents only referred to, so a graph does not keep
// itself alive through its own links.
struct MEvaluationNode::GraphState {
    std::vector<MEvaluationNode> children;
    std::vector<std::weak_ptr<GraphState> > parents;
    std::vector<MPlug> dirty;
    std::vector<MObject> skipped;
    MObject node;
};

MEvaluationNode::MEvaluationNode() {}
MEvaluationNode::~MEvaluationNode() {}
MEvaluationNode::MEvaluationNode(const MEvaluationNode& o) : graph_(o.graph_), node_(o.node_) {}
int MEvaluationNode::parentCount() const { return graph_ ? (int)graph_->parents.size() : 0; }
MEvaluationNode MEvaluationNode::parent(int index) const {
    MEvaluationNode n;
    if (graph_ && index >= 0 && index < (int)graph_->parents.size()) {
        n.graph_ = graph_->parents[(size_t)index].lock();
        if (n.graph_) n.node_ = n.graph_->node;
    }
    return n;
}
int MEvaluationNode::childCount() const { return graph_ ? (int)graph_->children.size() : 0; }
MEvaluationNode MEvaluationNode::child(int index) const {
    if (graph_ && index >= 0 && index < (int)graph_->children.size()) return graph_->children[(size_t)index];
    return MEvaluationNode();
}
MEvaluationNodeIterator MEvaluationNode::iterator(MStatus* st) const { return MEvaluationNodeIterator(*this, st); }
MObject MEvaluationNode::dependencyNode(MStatus* st) const {
    if (!node_.isNull()) {
        if (st) *st = MS::kSuccess;
        return node_;
    }
    if (graph_ && !graph_->node.isNull()) {
        if (st) *st = MS::kSuccess;
        return graph_->node;
    }
    if (st) *st = MS::kFailure;
    return MObject();
}
bool MEvaluationNode::dirtyPlugExists(const MObject& attribute, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    // Without an evaluation graph the kit cannot name a dirty plug, and callers keep the conservative answer.
    if (!graph_) return true;
    for (size_t i = 0; i < graph_->dirty.size(); ++i)
        if (graph_->dirty[i].attribute() == attribute) return true;
    return false;
}
MPlug MEvaluationNode::dirtyPlug(const MObject& attribute, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    if (!graph_) return MPlug();
    for (size_t i = 0; i < graph_->dirty.size(); ++i)
        if (graph_->dirty[i].attribute() == attribute) return graph_->dirty[i];
    return MPlug();
}
MDataBlock MEvaluationNode::datablock(MStatus* st) const {
    if (st) *st = MS::kFailure;
    return MDataBlock(static_cast<az::BlockImpl*>(0));
}
void MEvaluationNode::connect(MEvaluationNode& child, MStatus* st) {
    if (!graph_) graph_ = std::make_shared<GraphState>();
    if (!child.graph_) child.graph_ = std::make_shared<GraphState>();
    for (size_t i = 0; i < graph_->children.size(); ++i)
        if (graph_->children[i].graph_ == child.graph_) {
            if (st) *st = MS::kSuccess;
            return;
        }
    graph_->children.push_back(child);
    child.graph_->parents.push_back(graph_);
    if (st) *st = MS::kSuccess;
}
void MEvaluationNode::skipEvaluation(const MObject& attribute, bool, MStatus* st) const {
    if (!graph_) graph_ = std::make_shared<GraphState>();
    for (size_t i = 0; i < graph_->skipped.size(); ++i)
        if (graph_->skipped[i] == attribute) {
            if (st) *st = MS::kSuccess;
            return;
        }
    graph_->skipped.push_back(attribute);
    if (st) *st = MS::kSuccess;
}
bool MEvaluationNode::skippingEvaluation(const MObject& attribute, MStatus* st) const {
    if (st) *st = MS::kSuccess;
    if (!graph_) return false;
    for (size_t i = 0; i < graph_->skipped.size(); ++i)
        if (graph_->skipped[i] == attribute) return true;
    return false;
}

MEvaluationNodeIterator::~MEvaluationNodeIterator() {}
MEvaluationNodeIterator::MEvaluationNodeIterator(const MEvaluationNode& node, MStatus* st)
    : node_(&node), at_(0), done_(!node.graph_ || node.graph_->dirty.empty()) {
    if (st) *st = MS::kSuccess;
}
MEvaluationNodeIterator::MEvaluationNodeIterator(const MEvaluationNodeIterator& it)
    : node_(it.node_), at_(it.at_), done_(it.done_) {}
MEvaluationNodeIterator& MEvaluationNodeIterator::operator=(MEvaluationNodeIterator& it) {
    node_ = it.node_;
    at_ = it.at_;
    done_ = it.done_;
    return *this;
}
MPlug MEvaluationNodeIterator::plug() {
    if (done_ || !node_ || !node_->graph_ || at_ < 0 || at_ >= (int)node_->graph_->dirty.size()) return MPlug();
    return node_->graph_->dirty[(size_t)at_];
}
bool MEvaluationNodeIterator::isDone() const { return done_; }
void MEvaluationNodeIterator::next() {
    if (done_ || !node_ || !node_->graph_) return;
    if (at_ + 1 >= (int)node_->graph_->dirty.size())
        done_ = true;
    else
        ++at_;
}
void MEvaluationNodeIterator::reset() {
    at_ = 0;
    done_ = !node_ || !node_->graph_ || node_->graph_->dirty.empty();
}
const char* MEvaluationNodeIterator::className() { return "MEvaluationNodeIterator"; }

MGraphNodeIterator::~MGraphNodeIterator() {}
MGraphNodeIterator::MGraphNodeIterator(const MCustomEvaluatorClusterNode*, MStatus* st) : done_(true) { if (st) *st = MS::kSuccess; }
MGraphNodeIterator::MGraphNodeIterator(const MTopologyClusterNode*, MStatus* st) : done_(true) { if (st) *st = MS::kSuccess; }
MGraphNodeIterator::MGraphNodeIterator(const MGraphNodeIterator& it, MStatus* st) : done_(it.done_) { if (st) *st = MS::kSuccess; }
MGraphNodeIterator& MGraphNodeIterator::operator=(const MGraphNodeIterator& it) { done_ = it.done_; return *this; }
bool MGraphNodeIterator::isDone(MStatus* st) const { if (st) *st = MS::kSuccess; return done_; }
MEvaluationNode MGraphNodeIterator::currentEvaluationNode(MStatus* st) const { if (st) *st = done_ ? MS::kFailure : MS::kSuccess; return MEvaluationNode(); }
void MGraphNodeIterator::next(MStatus* st) const { if (st) *st = MS::kSuccess; }
void MGraphNodeIterator::reset(MStatus* st) { done_ = true; if (st) *st = MS::kSuccess; }
const char* MGraphNodeIterator::className() { return "MGraphNodeIterator"; }

MAutoCLMem::MAutoCLMem() : mem_(0) {}
MAutoCLMem::~MAutoCLMem() {}
MAutoCLMem::MAutoCLMem(const MAutoCLMem& other) : mem_(other.mem_) {}
MAutoCLMem& MAutoCLMem::operator=(const MAutoCLMem& other) {
    mem_ = other.mem_;
    return *this;
}
MAutoCLMem::MAutoCLMem(cl_mem value, NoRef) : mem_(value) {}
void MAutoCLMem::attach(cl_mem m) { mem_ = m; }
cl_mem MAutoCLMem::detach() {
    cl_mem m = mem_;
    mem_ = 0;
    return m;
}
void MAutoCLMem::reset() { mem_ = 0; }
bool MAutoCLMem::isNull() const { return mem_ == 0; }
const cl_mem* MAutoCLMem::getReadOnlyRef() const { return &mem_; }
cl_mem* MAutoCLMem::getReferenceForAssignment() { return &mem_; }
cl_mem MAutoCLMem::get() const { return mem_; }
bool MAutoCLMem::operator==(const MAutoCLMem& other) const { return mem_ == other.mem_; }
bool MAutoCLMem::operator==(cl_mem other) const { return mem_ == other; }
bool MAutoCLMem::operator!() const { return mem_ == 0; }
void MAutoCLMem::swap(MAutoCLMem& other) {
    cl_mem m = mem_;
    mem_ = other.mem_;
    other.mem_ = m;
}
bool MAutoCLMem::operator<(const MAutoCLMem& other) const { return mem_ < other.mem_; }

MAutoCLKernel::MAutoCLKernel() : kernel_(0) {}
MAutoCLKernel::MAutoCLKernel(cl_kernel k, NoRef) : kernel_(k) {}
MAutoCLKernel::~MAutoCLKernel() { reset(); }
MAutoCLKernel::MAutoCLKernel(const MAutoCLKernel& other) : kernel_(other.kernel_) {}
MAutoCLKernel::MAutoCLKernel(MAutoCLKernel&& other) : kernel_(other.kernel_) { other.kernel_ = 0; }
MAutoCLKernel& MAutoCLKernel::operator=(const MAutoCLKernel& other) {
    if (this != &other) kernel_ = other.kernel_;
    return *this;
}
MAutoCLKernel& MAutoCLKernel::operator=(MAutoCLKernel&& other) {
    if (this != &other) {
        kernel_ = other.kernel_;
        other.kernel_ = 0;
    }
    return *this;
}
void MAutoCLKernel::attach(cl_kernel k) { kernel_ = k; }
cl_kernel MAutoCLKernel::detach() {
    cl_kernel out = kernel_;
    kernel_ = 0;
    return out;
}
void MAutoCLKernel::reset() { kernel_ = 0; }
bool MAutoCLKernel::isNull() const { return kernel_ == 0; }
cl_kernel MAutoCLKernel::get() const { return kernel_; }
const cl_kernel* MAutoCLKernel::getReadOnlyRef() const { return &kernel_; }
cl_kernel* MAutoCLKernel::getReferenceForAssignment() {
    reset();
    return &kernel_;
}
bool MAutoCLKernel::operator==(const MAutoCLKernel& other) const { return kernel_ == other.kernel_; }
bool MAutoCLKernel::operator==(cl_kernel other) const { return kernel_ == other; }
bool MAutoCLKernel::operator!() const { return kernel_ == 0; }
void MAutoCLKernel::swap(MAutoCLKernel& other) {
    cl_kernel held = kernel_;
    kernel_ = other.kernel_;
    other.kernel_ = held;
}
bool MAutoCLKernel::operator<(const MAutoCLKernel& other) const { return kernel_ < other.kernel_; }

MAutoCLEvent::MAutoCLEvent() : event_(0) {}
MAutoCLEvent::MAutoCLEvent(const MAutoCLEvent& other) : event_(other.event_) {}
MAutoCLEvent::MAutoCLEvent(MAutoCLEvent&& other) : event_(other.event_) { other.event_ = 0; }
MAutoCLEvent::MAutoCLEvent(cl_event value, NoRef) : event_(value) {}
MAutoCLEvent::~MAutoCLEvent() {}
MAutoCLEvent& MAutoCLEvent::operator=(const MAutoCLEvent& other) {
    event_ = other.event_;
    return *this;
}
MAutoCLEvent& MAutoCLEvent::operator=(MAutoCLEvent&& other) {
    if (this != &other) {
        event_ = other.event_;
        other.event_ = 0;
    }
    return *this;
}
void MAutoCLEvent::attach(cl_event e) { event_ = e; }
cl_event MAutoCLEvent::detach() {
    cl_event e = event_;
    event_ = 0;
    return e;
}
void MAutoCLEvent::reset() { event_ = 0; }
bool MAutoCLEvent::isNull() const { return event_ == 0; }
cl_event MAutoCLEvent::get() const { return event_; }
const cl_event* MAutoCLEvent::getReadOnlyRef() const { return &event_; }
cl_event* MAutoCLEvent::getReferenceForAssignment() { return &event_; }
bool MAutoCLEvent::operator==(const MAutoCLEvent& other) const { return event_ == other.event_; }
bool MAutoCLEvent::operator==(cl_event other) const { return event_ == other; }
bool MAutoCLEvent::operator!() const { return event_ == 0; }
void MAutoCLEvent::swap(MAutoCLEvent& other) {
    cl_event e = event_;
    event_ = other.event_;
    other.event_ = e;
}
bool MAutoCLEvent::operator<(const MAutoCLEvent& other) const { return event_ < other.event_; }

MOpenCLBuffer::MOpenCLBuffer() : context_(0), flags_(0), size_(0) {}
MOpenCLBuffer::MOpenCLBuffer(cl_context context, cl_mem_flags flags) : context_(context), flags_(flags), size_(0) {}
MOpenCLBuffer::MOpenCLBuffer(cl_context context, cl_mem_flags flags, size_t size, void* hostPtr, cl_int* err)
    : context_(context), flags_(flags), size_(0) {
    if (size == 0) {
        if (err) *err = CL_SUCCESS;
        return;
    }
    cl_int result = CL_INVALID_VALUE;
    cl_mem_flags use = flags | (hostPtr ? CL_MEM_COPY_HOST_PTR : 0);
    cl_mem made = clCreateBuffer(context, use, size, hostPtr, &result);
    if (err) *err = result;
    if (result == CL_SUCCESS && made) {
        mem_.attach(made);
        size_ = size;
    }
}
MOpenCLBuffer::MOpenCLBuffer(MOpenCLBuffer&& other)
    : context_(other.context_), flags_(other.flags_), size_(other.size_), mem_(other.mem_), event_(other.event_) {
    other.context_ = 0;
    other.flags_ = 0;
    other.size_ = 0;
    other.mem_.reset();
    other.event_.reset();
}
MOpenCLBuffer::~MOpenCLBuffer() { reset(); }
MOpenCLBuffer& MOpenCLBuffer::operator=(MOpenCLBuffer&& other) {
    if (this != &other) {
        reset();
        context_ = other.context_;
        flags_ = other.flags_;
        size_ = other.size_;
        mem_ = other.mem_;
        event_ = other.event_;
        other.context_ = 0;
        other.flags_ = 0;
        other.size_ = 0;
        other.mem_.reset();
        other.event_.reset();
    }
    return *this;
}
void MOpenCLBuffer::reset() {
    if (!mem_.isNull()) clReleaseMemObject(mem_.get());
    mem_.reset();
    event_.reset();
    size_ = 0;
}
cl_int MOpenCLBuffer::uploadDataToGPU(cl_command_queue queue, cl_bool blocking, size_t offset, size_t size, void* hostPtr,
                                     cl_uint numEvents, const cl_event* events) {
    cl_int result = ensureBufferSize(offset + size);
    if (result != CL_SUCCESS) return result;
    cl_event event = 0;
    result = clEnqueueWriteBuffer(queue, mem_.get(), blocking, offset, size, hostPtr, numEvents, events, &event);
    if (result == CL_SUCCESS) event_.attach(event);
    return result;
}
cl_int MOpenCLBuffer::ensureBufferSize(size_t size) {
    if (size <= size_) return CL_SUCCESS;
    if (!context_ || size == 0) return CL_INVALID_VALUE;
    cl_int result = CL_INVALID_VALUE;
    cl_mem made = clCreateBuffer(context_, flags_, size, 0, &result);
    if (result != CL_SUCCESS || !made) return result == CL_SUCCESS ? CL_INVALID_VALUE : result;
    if (!mem_.isNull()) clReleaseMemObject(mem_.get());
    mem_.attach(made);
    size_ = size;
    return CL_SUCCESS;
}
size_t MOpenCLBuffer::bufferSize() const { return size_; }
MAutoCLMem MOpenCLBuffer::buffer() { return mem_; }
const MAutoCLMem MOpenCLBuffer::buffer() const { return mem_; }
MAutoCLEvent MOpenCLBuffer::bufferReadyEvent() { return event_; }

MGPUDeformerBuffer::MGPUDeformerBuffer() {}
bool MGPUDeformerBuffer::isValid() const { return false; }
const MAutoCLMem& MGPUDeformerBuffer::buffer() const { return mem_; }
const MAutoCLEvent& MGPUDeformerBuffer::bufferReadyEvent() const { return event_; }
void MGPUDeformerBuffer::setBufferReadyEvent(const MAutoCLEvent& e) { event_ = e; }
unsigned int MGPUDeformerBuffer::elementCount() const { return 0; }
unsigned int MGPUDeformerBuffer::elementSize() const { return 0; }
MString MGPUDeformerBuffer::name() const { return MString(); }

MGPUDeformerData::MGPUDeformerData() {}
MGPUDeformerBuffer MGPUDeformerData::getBuffer(const MString&) const { return MGPUDeformerBuffer(); }
void MGPUDeformerData::setBuffer(const MGPUDeformerBuffer&) {}

MPxGPUDeformer::MPxGPUDeformer() {}
MPxGPUDeformer::~MPxGPUDeformer() {}
MPxGPUDeformer::DeformerStatus MPxGPUDeformer::evaluate(MDataBlock&, const MEvaluationNode&, const MPlug&, const MGPUDeformerData&, MGPUDeformerData&) { return kDeformerFailure; }
void MPxGPUDeformer::terminate() {}
MString MPxGPUDeformer::sPositionsName() { return MString("positions"); }
MString MPxGPUDeformer::sNormalsName() { return MString("normals"); }
MString MPxGPUDeformer::sGeometryMatrixName() { return MString("geometryMatrix"); }
MString MPxGPUDeformer::sInverseGeometryMatrixName() { return MString("inverseGeometryMatrix"); }
MGPUDeformerBuffer MPxGPUDeformer::createOutputBuffer(const MGPUDeformerBuffer&) { return MGPUDeformerBuffer(); }
bool MPxGPUDeformer::hasAttributeChanged(const MEvaluationNode&, const MObject&) const { return true; }

MGPUDeformerRegistrationInfo::MGPUDeformerRegistrationInfo() {}
MGPUDeformerRegistrationInfo::~MGPUDeformerRegistrationInfo() {}
bool MGPUDeformerRegistrationInfo::validateNodeInGraph(MDataBlock&, const MEvaluationNode&, const MPlug&, MStringArray*) { return false; }
bool MGPUDeformerRegistrationInfo::validateNodeValues(MDataBlock&, const MEvaluationNode&, const MPlug&, MStringArray*) { return false; }

// Kept so that deregistering what was registered succeeds, as it does in the reference.
static std::map<std::string, MGPUDeformerRegistrationInfo*>& registered() {
    static std::map<std::string, MGPUDeformerRegistrationInfo*> r;
    return r;
}
MStatus MGPUDeformerRegistry::registerGPUDeformerCreator(const MString& node, const MString& id, MGPUDeformerRegistrationInfo* info) {
    std::string key = std::string(node.asChar()) + "\n" + id.asChar();
    if (registered().count(key)) return MS::kFailure;
    registered()[key] = info;
    return MS::kSuccess;
}
MStatus MGPUDeformerRegistry::deregisterGPUDeformerCreator(const MString& node, const MString& id) {
    std::string key = std::string(node.asChar()) + "\n" + id.asChar();
    return registered().erase(key) ? MS::kSuccess : MS::kFailure;
}
MStatus MGPUDeformerRegistry::addConditionalAttribute(const MString&, const MString&, const MObject&) { return MS::kSuccess; }
MStatus MGPUDeformerRegistry::removeConditionalAttribute(const MString&, const MString&, const MObject&) { return MS::kSuccess; }

cl_context MOpenCLInfo::getOpenCLContext() { return 0; }
cl_device_id MOpenCLInfo::getOpenCLDeviceId() { return 0; }
cl_command_queue MOpenCLInfo::getMayaDefaultOpenCLCommandQueue() { return 0; }
cl_command_queue MOpenCLInfo::getOpenCLCommandQueue() { return 0; }
MAutoCLKernel MOpenCLInfo::getOpenCLKernel(const MString&, const MString&) { return MAutoCLKernel(); }
MAutoCLKernel MOpenCLInfo::getOpenCLKernelFromString(const MString&, const MString&, const MString&) { return MAutoCLKernel(); }
bool MOpenCLInfo::releaseOpenCLKernel(MAutoCLKernel& k) {
    k.reset();
    return true;
}
void MOpenCLInfo::checkCLErrorStatus(cl_int) {}
size_t MOpenCLInfo::openCLMaxWorkGroupSize() { return 0; }

cl_command_queue MOpenCLInfo::createOpenCLCommandQueue() { return 0; }
void MOpenCLInfo::appendMessage(MStringArray* messages, const char* format, ...) {
    if (!messages || !format) return;
    char buffer[1024];
    va_list args;
    va_start(args, format);
    vsnprintf(buffer, sizeof buffer, format, args);
    va_end(args);
    messages->append(MString(buffer));
}
void MOpenCLInfo::appendMessage(MStringArray* messages, const MStringResourceId*, ...) {
    if (messages) messages->append(MString());
}
bool MOpenCLInfo::supportsDoublePrecision() { return false; }
