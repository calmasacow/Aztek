// MFnFalloffData and the buffers, context and return value a falloff function works with.

#include "internal.h"

#include <map>
#include <utility>
#include <vector>

MIndexMapper::Index MIndexMapper::InvalidIndex = 0xffffffffu;

MIndexMapper::MIndexMapper() : fullCount_(0) {}
MIndexMapper::~MIndexMapper() {}
MIndexMapper::MIndexMapper(const MIndexMapper& other) : affect_(other.affect_), fullCount_(other.fullCount_) {}
MIndexMapper::MIndexMapper(MIndexMapper&& other) : affect_(std::move(other.affect_)), fullCount_(other.fullCount_) {
    other.fullCount_ = 0;
    other.affect_.clear();
}
MIndexMapper& MIndexMapper::operator=(const MIndexMapper& other) {
    affect_ = other.affect_;
    fullCount_ = other.fullCount_;
    return *this;
}
MIndexMapper& MIndexMapper::operator=(MIndexMapper&& other) {
    affect_ = std::move(other.affect_);
    fullCount_ = other.fullCount_;
    other.fullCount_ = 0;
    other.affect_.clear();
    return *this;
}
MIndexMapper::MIndexMapper(const MUintArray& affectMap, Index fullCount) : fullCount_(fullCount) {
    for (unsigned int i = 0; i < affectMap.length(); ++i) affect_.push_back(affectMap[i]);
}
MIndexMapper::Index MIndexMapper::fullCount() const { return fullCount_; }
MIndexMapper::Index MIndexMapper::affectCount() const { return static_cast<Index>(affect_.size()); }
MIndexMapper::Index MIndexMapper::affectToFull(Index affectIndex) const {
    if (affect_.empty()) return affectIndex;
    return affectIndex < affect_.size() ? affect_[affectIndex] : InvalidIndex;
}
MIndexMapper::Index MIndexMapper::fullToAffect(Index fullIndex) const {
    if (affect_.empty()) return fullIndex;
    for (size_t i = 0; i < affect_.size(); ++i)
        if (affect_[i] == fullIndex) return static_cast<Index>(i);
    return InvalidIndex;
}
bool MIndexMapper::isIdentityMap() const {
    if (affect_.empty()) return true;
    if (affect_.size() != fullCount_) return false;
    for (size_t i = 0; i < affect_.size(); ++i)
        if (affect_[i] != i) return false;
    return true;
}
MUintArray MIndexMapper::affectMap() const {
    MUintArray out;
    for (size_t i = 0; i < affect_.size(); ++i) out.append(affect_[i]);
    return out;
}

// ---------------------------------------------------------------------------------------------------------------------
// Buffers

MBufferIdentifier::MBufferIdentifier() : source_(0), layerId_(0) {}
MBufferIdentifier::MBufferIdentifier(MPxNode* source, unsigned int layerId) : source_(source), layerId_(layerId) {}
MBufferIdentifier::MBufferIdentifier(const MBufferIdentifier& other) : source_(other.source_), layerId_(other.layerId_) {}
MBufferIdentifier::MBufferIdentifier(MBufferIdentifier&& other) : source_(other.source_), layerId_(other.layerId_) {
    other.source_ = 0;
    other.layerId_ = 0;
}
MBufferIdentifier::~MBufferIdentifier() {}
MBufferIdentifier& MBufferIdentifier::operator=(const MBufferIdentifier& other) {
    source_ = other.source_;
    layerId_ = other.layerId_;
    return *this;
}
MBufferIdentifier& MBufferIdentifier::operator=(MBufferIdentifier&& other) {
    source_ = other.source_;
    layerId_ = other.layerId_;
    other.source_ = 0;
    other.layerId_ = 0;
    return *this;
}

// ---------------------------------------------------------------------------------------------------------------------
// Context

namespace {

typedef std::pair<MPxNode*, unsigned int> BufferKey;

struct FalloffContextImpl {
    std::map<BufferKey, std::vector<float> > values;
    std::map<BufferKey, int> syncIds;
    bool topologyDirty = false;
    MObject geometry;
    MIndexMapper mapper;
};

BufferKey keyOf(const MBufferIdentifier& id) { return BufferKey(id.azSource(), id.azLayer()); }

} // namespace

MFalloffContext::MFalloffContext() : impl_(new FalloffContextImpl) {}
MFalloffContext::~MFalloffContext() { delete static_cast<FalloffContextImpl*>(impl_); }

MFloatArray MFalloffContext::getValues(const MBufferIdentifier& bufferId) const {
    MFloatArray out;
    FalloffContextImpl* impl = static_cast<FalloffContextImpl*>(impl_);
    std::map<BufferKey, std::vector<float> >::const_iterator found = impl->values.find(keyOf(bufferId));
    if (found == impl->values.end()) return out;
    for (size_t i = 0; i < found->second.size(); ++i) out.append(found->second[i]);
    return out;
}

void MFalloffContext::setValue(const MFloatArray& array, const MBufferIdentifier& bufferId) {
    FalloffContextImpl* impl = static_cast<FalloffContextImpl*>(impl_);
    std::vector<float>& values = impl->values[keyOf(bufferId)];
    values.clear();
    for (unsigned int i = 0; i < array.length(); ++i) values.push_back(array[i]);
}

bool MFalloffContext::isTopologyDirty() const {
    return static_cast<FalloffContextImpl*>(impl_)->topologyDirty;
}

bool MFalloffContext::isSync(int syncId, const MBufferIdentifier& bufferId) const {
    FalloffContextImpl* impl = static_cast<FalloffContextImpl*>(impl_);
    std::map<BufferKey, int>::const_iterator found = impl->syncIds.find(keyOf(bufferId));
    return found != impl->syncIds.end() && found->second == syncId;
}

void MFalloffContext::sync(int syncId, const MBufferIdentifier& bufferId) {
    static_cast<FalloffContextImpl*>(impl_)->syncIds[keyOf(bufferId)] = syncId;
}

MObject MFalloffContext::getGeometry(bool) { return static_cast<FalloffContextImpl*>(impl_)->geometry; }

MIndexMapper MFalloffContext::getIndexMapper() const { return static_cast<FalloffContextImpl*>(impl_)->mapper; }

void MFalloffContext::setTopologyDirty(bool dirty) {
    static_cast<FalloffContextImpl*>(impl_)->topologyDirty = dirty;
}

void MFalloffContext::setGeometry(const MObject& geometry) {
    static_cast<FalloffContextImpl*>(impl_)->geometry = geometry;
}

void MFalloffContext::setIndexMapper(const MIndexMapper& mapper) {
    static_cast<FalloffContextImpl*>(impl_)->mapper = mapper;
}

// ---------------------------------------------------------------------------------------------------------------------
// Function return value

MFalloffFunction::~MFalloffFunction() {}

MFalloffFunction::ReturnValue::ReturnValue() : requirement_(None), cached_(NotCached) {}
MFalloffFunction::ReturnValue::ReturnValue(const MBufferIdentifier& bufferId, Requirement requirement,
                                           CachedIndicator cached)
    : bufferId_(bufferId), requirement_(requirement), cached_(cached) {}
MFalloffFunction::ReturnValue::ReturnValue(ReturnValue&& other)
    : bufferId_(other.bufferId_), requirement_(other.requirement_), cached_(other.cached_) {}
MFalloffFunction::ReturnValue::~ReturnValue() {}
MBufferIdentifier MFalloffFunction::ReturnValue::getBufferId() const { return bufferId_; }
MFalloffFunction::ReturnValue::Requirement MFalloffFunction::ReturnValue::getRequirement() const {
    return requirement_;
}
MFalloffFunction::ReturnValue::CachedIndicator MFalloffFunction::ReturnValue::getCachedIndicator() const {
    return cached_;
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnFalloffData

MFnFalloffData::MFnFalloffData() {}
MFnFalloffData::MFnFalloffData(MObject& object, MStatus* ReturnStatus) : MFnData() {
    obj_ = object;
    if (ReturnStatus) *ReturnStatus =
        object.azData() && object.azData()->type == MFn::kWeightFunctionData ? MStatus(MS::kSuccess)
                                                                            : MStatus(MS::kInvalidParameter);
}
MFnFalloffData::MFnFalloffData(const MObject& object, MStatus* ReturnStatus) : MFnData() {
    obj_ = object;
    if (ReturnStatus) *ReturnStatus =
        object.azData() && object.azData()->type == MFn::kWeightFunctionData ? MStatus(MS::kSuccess)
                                                                            : MStatus(MS::kInvalidParameter);
}
MFnFalloffData::~MFnFalloffData() {}
MFn::Type MFnFalloffData::type() const { return MFn::kWeightFunctionData; }
MFalloffFunction::ReturnValue MFnFalloffData::call(MFalloffContext& accessor) {
    std::shared_ptr<MFalloffFunction> function = obj_.azData() ? obj_.azData()->falloff : std::shared_ptr<MFalloffFunction>();
    if (!function) return MFalloffFunction::ReturnValue();
    return (*function)(accessor);
}
MObject MFnFalloffData::create(MSharedPtr<MFalloffFunction> function, MStatus* ReturnStatus) {
    std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
    data->type = MFn::kWeightFunctionData;
    data->falloff = function;
    obj_ = MObject(data);
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return obj_;
}
const char* MFnFalloffData::className() { return "MFnFalloffData"; }
