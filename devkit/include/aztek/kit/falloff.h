// Aztek plug-in kit: falloff functions and the data object that carries one.
#pragma once
#include "plugin.h"
#include "shared_ptr.h"
#include "index_mapper.h"

// Identifies one weight buffer in a falloff evaluation.
class MBufferIdentifier {
public:
    MBufferIdentifier();
    MBufferIdentifier(MPxNode* source, unsigned int layerId = 0);
    MBufferIdentifier(const MBufferIdentifier& other);
    MBufferIdentifier(MBufferIdentifier&& other);
    ~MBufferIdentifier();
    MBufferIdentifier& operator=(const MBufferIdentifier& other);
    MBufferIdentifier& operator=(MBufferIdentifier&& other);

    MPxNode* azSource() const { return source_; }
    unsigned int azLayer() const { return layerId_; }

private:
    MPxNode* source_;
    unsigned int layerId_;
};

// The values, geometry and sync state a falloff function reads and writes.
class MFalloffContext {
public:
    MFalloffContext();
    ~MFalloffContext();

    MFloatArray getValues(const MBufferIdentifier& bufferId) const;
    void setValue(const MFloatArray& array, const MBufferIdentifier& bufferId);
    bool isTopologyDirty() const;
    bool isSync(int syncId, const MBufferIdentifier& bufferId) const;
    void sync(int syncId, const MBufferIdentifier& bufferId);
    MObject getGeometry(bool originalGeometry = false);
    MIndexMapper getIndexMapper() const;

    // The kit's own: prepares the context for a call.
    void setTopologyDirty(bool dirty);
    void setGeometry(const MObject& geometry);
    void setIndexMapper(const MIndexMapper& mapper);

private:
    void* impl_;
};

// A plug-in weight falloff.
class MFalloffFunction {
public:
    virtual ~MFalloffFunction();

    struct ReturnValue {
        enum Requirement { None = 0, OriginalGeom = 1, CurrentGeom = 2 };
        enum CachedIndicator { NotCached = 0, Cached = 1 };

        ReturnValue();
        ReturnValue(const MBufferIdentifier& bufferId, Requirement requirement, CachedIndicator cached);
        ReturnValue(ReturnValue&& other);
        ~ReturnValue();

        MBufferIdentifier getBufferId() const;
        Requirement getRequirement() const;
        CachedIndicator getCachedIndicator() const;

    private:
        MBufferIdentifier bufferId_;
        Requirement requirement_;
        CachedIndicator cached_;
    };

    virtual ReturnValue operator()(MFalloffContext& context) = 0;
};

// The data object that holds a falloff function.
class MFnFalloffData : public MFnData {
public:
    MFnFalloffData();
    MFnFalloffData(MObject& object, MStatus* ReturnStatus = 0);
    MFnFalloffData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnFalloffData();
    virtual MFn::Type type() const;
    MFalloffFunction::ReturnValue call(MFalloffContext& accessor);
    MObject create(MSharedPtr<MFalloffFunction> function, MStatus* ReturnStatus = 0);
    static const char* className();
};
