// Aztek plug-in kit: plugs, paths, selections, the global functions, modifiers and the node function sets.
#ifndef AZTEK_KIT_SCENE_H
#define AZTEK_KIT_SCENE_H

#include <functional>
#include <cstdarg>

#include "math.h"

class MPlugArray;
class MDagPath;
class MDagPathArray;
class MSelectionList;
class MSelectionMask;
class MUuid;
#ifndef Py_PYTHON_H
struct _object;
typedef _object PyObject;
#endif
class MFnDagNode;
class MRampAttribute;
class MDataHandle;
class MPxNode;
class MPxData;
class MDataBlock;
class MDGContext;
class MUuid;
class MExternalContentInfoTable;
class MExternalContentLocationTable;
class MPlane;
namespace adsk { namespace Data { class Associations; } }

// Changes the current dependency-graph evaluation context for the lifetime of the guard. Guards nest: each one
// restores the context that was current when it was built.
class MDGContextGuard {
public:
    MDGContextGuard(const MDGContext& tempContext);
    ~MDGContextGuard();

private:
    MDGContextGuard();
    MDGContextGuard(const MDGContextGuard&);
    MDGContextGuard& operator=(const MDGContextGuard&);
    void* saved_;
};

class MFnBase {
public:
    MFnBase();
    virtual ~MFnBase();
    virtual MFn::Type type() const;
    bool hasObj(MFn::Type t) const;
    bool hasObj(const MObject& o) const;
    MObject object(MStatus* status = 0) const;
    virtual MStatus setObject(const MObject& o);
    static const char* className() { return "MFnBase"; }
    static const char* typeString(MFn::Type t);
    static bool isValid(MFn::Type t);

protected:
    MObject obj_;
};

class MPlug {
public:
    enum MValueSelector { kAll, kNonDefault, kChanged, kLastAttrSelector };
    enum FreeToChangeState { kFreeToChange, kNotFreeToChange, kChildrenNotFreeToChange };
    static const char* className() { return "MPlug"; }
    MPlug();
    MPlug(const MObject& node, const MObject& attribute);
    MPlug(const MPlug& other);
    ~MPlug();
    MPlug& operator=(const MPlug& other);
    bool operator==(const MPlug& other) const;
    bool operator==(const MObject& attr) const;
    bool operator!=(const MPlug& other) const;
    bool operator!=(const MObject& attr) const;
    bool isNull(MStatus* status = 0) const;
    MObject attribute(MStatus* status = 0) const;
    MObject node(MStatus* status = 0) const;
    MString name(MStatus* status = 0) const;
    MString partialName(bool includeNodeName = false, bool includeNonMandatoryIndices = false, bool includeInstancedIndices = false,
                        bool useAlias = false, bool useFullAttributePath = false, bool useLongNames = false, MStatus* status = 0) const;
    MString info(MStatus* status = 0) const;
    bool isNetworked(MStatus* status = 0) const;
    bool isArray(MStatus* status = 0) const;
    bool isElement(MStatus* status = 0) const;
    bool isCompound(MStatus* status = 0) const;
    bool isChild(MStatus* status = 0) const;
    bool isDynamic(MStatus* status = 0) const;
    bool isKeyable(MStatus* status = 0) const;
    MStatus setKeyable(bool on);
    bool isChannelBox(MStatus* status = 0) const;
    MStatus setChannelBox(bool on);
    bool isLocked(MStatus* status = 0) const;
    MStatus setLocked(bool on);
    bool isConnected(MStatus* status = 0) const;
    bool isSource(MStatus* status = 0) const;
    bool isDestination(MStatus* status = 0) const;
    FreeToChangeState isFreeToChange(bool checkParents = true, bool checkChildren = true, MStatus* status = 0) const;
    unsigned int logicalIndex(MStatus* status = 0) const;
    MPlug array(MStatus* status = 0) const;
    MPlug parent(MStatus* status = 0) const;
    MPlug child(unsigned int i, MStatus* status = 0) const;
    MPlug child(const MObject& attr, MStatus* status = 0) const;
    unsigned int numChildren(MStatus* status = 0) const;
    unsigned int numConnectedChildren(MStatus* status = 0) const;
    MStatus setAttribute(MObject& attribute);
    MDataHandle asMDataHandle(MStatus* status = 0) const;
    unsigned int numElements(MStatus* status = 0) const;
    unsigned int evaluateNumElements(MStatus* status = 0) const;
    unsigned int numConnectedElements(MStatus* status = 0) const;
    unsigned int getExistingArrayAttributeIndices(MIntArray& indices, MStatus* status = 0) const;
    MPlug elementByLogicalIndex(unsigned int i, MStatus* status = 0) const;
    MPlug elementByPhysicalIndex(unsigned int i, MStatus* status = 0) const;
    MPlug operator[](unsigned int physical) const;
    MPlug operator[](MObject& attr) const { return child(attr); }
    bool connectedTo(MPlugArray& out, bool asDst, bool asSrc, MStatus* status = 0) const;
    MPlug source(MStatus* status = 0) const;
    MPlug sourceWithConversion(MStatus* status = 0) const;
    bool destinations(MPlugArray& out, MStatus* status = 0) const;
    MStatus selectAncestorLogicalIndex(unsigned int index, const MObject& attr = MObject::kNullObj);
    // The value selectors cover arrays and compounds before writing lines; kChanged also keeps leaves this session
    // changed even when they are back at their default.
    MStatus getSetAttrCmds(MStringArray& cmds, MValueSelector valueSelector = kAll, bool useLongNames = false);
    // A plug with no stored value of its own: a computed output.
    bool isProcedural(MStatus* status = 0) const;
    MPlug connectionByPhysicalIndex(unsigned int physicalIndex, MStatus* status = 0) const;
    // Follows the destinations past unitConversion nodes, which only carry their input onwards.
    bool destinationsWithConversions(MPlugArray& destinations, MStatus* status = 0) const;
    bool isChannelBoxFlagSet(MStatus* status = 0) const;
    // Caching is kept with the attribute; a built-in attribute's switch is remembered by the session.
    bool isCachingFlagSet(MStatus* status = 0) const;
    MStatus setCaching(bool caching);
    bool isFromReferencedFile(MStatus* status = 0) const;
    // The host has no shading-connection bypass: a plug counts as ignored when its node is hidden from rendering
    // or is an intermediate object.
    bool isIgnoredWhenRendering(MStatus* status = 0) const;
    bool isDefaultValue(bool forceEval = true, MStatus* status = 0) const;
    // The block's handle for this plug; empty when the block belongs to another node.
    MDataHandle constructHandle(MDataBlock& block) const;
    void destructHandle(MDataHandle& handle) const;
    // Plug-in data lives in a compute block; outside one the call reports that it cannot write there.
    MStatus setMPxData(const MPxData* data);
    MStatus setMDataHandle(const MDataHandle& handle);
    MStatus setNumElements(unsigned int count);
    operator MObject() const { return attribute(); }
    bool operator!() const { return isNull(); }

    bool asBool(MStatus* status = 0) const;
    char asChar(MStatus* status = 0) const;
    short asShort(MStatus* status = 0) const;
    int asInt(MStatus* status = 0) const;
    int64_t asInt64(MStatus* status = 0) const;
    float asFloat(MStatus* status = 0) const;
    double asDouble(MStatus* status = 0) const;
    MString asString(MStatus* status = 0) const;
    MAngle asMAngle(MStatus* status = 0) const;
    MDistance asMDistance(MStatus* status = 0) const;
    MTime asMTime(MStatus* status = 0) const;
    MObject asMObject(MStatus* status = 0) const;
    MObject asMObject(const MDGContext& context, MStatus* status = 0) const;
    MDataHandle asMDataHandle(const MDGContext& context, MStatus* status = 0) const;
    double asDouble(const MDGContext& context, MStatus* status = 0) const;
    float asFloat(const MDGContext& context, MStatus* status = 0) const;
    int64_t asInt64(const MDGContext& context, MStatus* status = 0) const;
    int asInt(const MDGContext& context, MStatus* status = 0) const;
    short asShort(const MDGContext& context, MStatus* status = 0) const;
    bool asBool(const MDGContext& context, MStatus* status = 0) const;
    MDistance asMDistance(const MDGContext& context, MStatus* status = 0) const;
    MAngle asMAngle(const MDGContext& context, MStatus* status = 0) const;
    MTime asMTime(const MDGContext& context, MStatus* status = 0) const;
    char asChar(const MDGContext& context, MStatus* status = 0) const;
    MString asString(const MDGContext& context, MStatus* status = 0) const;
    MStatus getValue(bool& v) const;
    MStatus getValue(int& v) const;
    MStatus getValue(short& v) const;
    MStatus getValue(float& v) const;
    MStatus getValue(double& v) const;
    MStatus getValue(MString& v) const;
    MStatus getValue(MObject& v) const;
    MStatus getValue(MAngle& v) const;
    MStatus getValue(MDistance& v) const;
    MStatus getValue(MTime& v) const;
    MStatus getValue(int64_t& v) const;
    MStatus getValue(char& v) const;
    MStatus getValue(MDataHandle& v) const;
    MStatus getValue(MObject& v, MDGContext& context) const;
    MStatus getValue(MDataHandle& v, MDGContext& context) const;
    MStatus getValue(double& v, MDGContext& context) const;
    MStatus getValue(float& v, MDGContext& context) const;
    MStatus getValue(int64_t& v, MDGContext& context) const;
    MStatus getValue(int& v, MDGContext& context) const;
    MStatus getValue(short& v, MDGContext& context) const;
    MStatus getValue(bool& v, MDGContext& context) const;
    MStatus getValue(MDistance& v, MDGContext& context) const;
    MStatus getValue(MAngle& v, MDGContext& context) const;
    MStatus getValue(MTime& v, MDGContext& context) const;
    MStatus getValue(char& v, MDGContext& context) const;
    MStatus getValue(MString& v, MDGContext& context) const;
    MStatus setValue(bool v);
    MStatus setValue(int v);
    MStatus setValue(short v);
    MStatus setValue(float v);
    MStatus setValue(double v);
    MStatus setValue(int64_t v);
    MStatus setValue(const MString& v);
    MStatus setValue(const char* v);
    MStatus setValue(const MObject& data);
    MStatus setValue(const MAngle& v);
    MStatus setValue(const MDistance& v);
    MStatus setValue(const MTime& v);
    MStatus setValue(const MPxData* data);
    MStatus setValue(const MDataHandle& handle);
    MStatus setValue(char v);
    MStatus setBool(bool v);
    MStatus setChar(char v);
    MStatus setShort(short v);
    MStatus setInt(int v);
    MStatus setInt64(int64_t v);
    MStatus setFloat(float v);
    MStatus setDouble(double v);
    MStatus setString(const MString& v);
    MStatus setMObject(const MObject& v);
    MStatus setMAngle(const MAngle& v);
    MStatus setMDistance(const MDistance& v);
    MStatus setMTime(const MTime& v);

    // The kit's own: the plug's name as the host's commands take it, and what it is made of.
    std::string azPath() const;
    std::string azAttrPath() const;
    int64_t azNode() const { return node_; }
    const std::shared_ptr<az::AttrSpec>& azSpec() const { return spec_; }
    // The plug's own element, and the elements of the array compounds it is inside, outermost first.
    int azOwnElement() const { return element_; }
    const std::vector<int>& azOuter() const { return outer_; }
    static MPlug azMake(int64_t node, const std::string& attr, const std::shared_ptr<az::AttrSpec>& spec, int element, const std::vector<int>& outer = std::vector<int>());

private:
    int64_t node_;
    std::string attr_;  // long name; a vec3 child's own name
    std::shared_ptr<az::AttrSpec> spec_;
    int element_;             // logical index when an element of an array, else -1
    std::vector<int> outer_;  // the elements of the array compounds this is inside, outermost first
};

AZ_ARRAY(MPlugArray, MPlug)

// What a path's draw override asks for. The kit reads it from the object's override attributes and keeps the values.
class MDAGDrawOverrideInfo {
public:
    enum DrawOverrideDisplayType { kDisplayTypeNormal, kDisplayTypeReference, kDisplayTypeTemplate };
    enum DrawOverrideLOD { kLODFull, kLODBoundingBox };
    MDAGDrawOverrideInfo()
        : fOverrideEnabled(false), fDisplayType(kDisplayTypeNormal), fLOD(kLODFull), fEnableShading(true),
          fEnableTexturing(true), fEnableVisible(true), fPlaybackVisible(true) {}
    bool fOverrideEnabled;
    DrawOverrideDisplayType fDisplayType;
    DrawOverrideLOD fLOD;
    bool fEnableShading;
    bool fEnableTexturing;
    bool fEnableVisible;
    bool fPlaybackVisible;
};

class MDagPath {
public:
    MDagPath();
    MDagPath(const MDagPath& other);
    ~MDagPath();
    MDagPath& operator=(const MDagPath& other);
    bool operator==(const MDagPath& other) const;
    bool operator!=(const MDagPath& other) const;
    static MStatus getAPathTo(const MObject& node, MDagPath& path);
    static MStatus getAllPathsTo(const MObject& node, MDagPathArray& paths);
    // The transformation to give the source so that it reaches the target, as a local matrix under the relative path;
    // an empty relative path means the source's current parent. The kit has no offset parent matrix, so the flag keeps
    // only the plain local decomposition.
    static MStatus matchTransform(const MDagPath& source, const MDagPath& target, const MDagPath& relative,
                                  MTransformationMatrix& transformationMatrix, bool preserveOffsetParentMatrix = true,
                                  bool preservePivot = true, bool preservePivotOffset = false);
    // The leaf objects below this path, leaving out the transforms that lead to them.
    MStatus getAllPathsBelow(MDagPathArray& pathArray);
    bool isValid(MStatus* status = 0) const;
    bool hasFn(MFn::Type t, MStatus* status = 0) const;
    MFn::Type apiType(MStatus* status = 0) const;
    MObject node(MStatus* status = 0) const;
    MObject transform(MStatus* status = 0) const;
    unsigned int length(MStatus* status = 0) const;
    MStatus push(const MObject& child);
    MStatus pop(unsigned int levels = 1);
    unsigned int childCount(MStatus* status = 0) const;
    MObject child(unsigned int i, MStatus* status = 0) const;
    MStatus extendToShape();
    MStatus extendToShapeDirectlyBelow(unsigned int i);
    MStatus numberOfShapesDirectlyBelow(unsigned int& count) const;
    unsigned int instanceNumber(MStatus* status = 0) const;
    bool isInstanced(MStatus* status = 0) const;
    MMatrix inclusiveMatrix(MStatus* status = 0) const;
    MMatrix exclusiveMatrix(MStatus* status = 0) const;
    MMatrix inclusiveMatrixInverse(MStatus* status = 0) const;
    MMatrix exclusiveMatrixInverse(MStatus* status = 0) const;
    MString fullPathName(MStatus* status = 0) const;
    MString partialPathName(MStatus* status = 0) const;
    bool isVisible(MStatus* status = 0) const;
    MStatus set(const MDagPath& src);
    // The kit reaches each node by one path, so a path counts as one sub-path.
    unsigned int pathCount(MStatus* status = 0) const;
    MStatus getPath(MDagPath& path, unsigned int i = 0) const;
    bool isTemplated(MStatus* status = 0) const;
    MDAGDrawOverrideInfo getDrawOverrideInfo() const;

    // The kit's own.
    static MDagPath azOf(int64_t node);
    int64_t azNode() const { return node_; }

private:
    int64_t node_;
};

AZ_ARRAY(MDagPathArray, MDagPath)

class MSelectionList {
public:
    enum MergeStrategy { kMergeNormal, kXORWithList, kRemoveFromList };
    MSelectionList();
    MSelectionList(const MSelectionList& other);
    ~MSelectionList();
    MSelectionList& operator=(const MSelectionList& other);
    MStatus clear();
    bool isEmpty(MStatus* status = 0) const;
    unsigned int length(MStatus* status = 0) const;
    MStatus add(const MString& pattern, bool searchChildNamespacesToo = false);
    MStatus add(const MObject& object, bool mergeWithExisting = false);
    MStatus add(const MDagPath& path, const MObject& component = MObject::kNullObj, bool mergeWithExisting = false);
    MStatus add(const MPlug& plug, bool mergeWithExisting = true);
    MStatus add(const MUuid& uuid, bool mergeWithExisting = false);
    MStatus remove(unsigned int i);
    MStatus replace(unsigned int i, const MObject& item);
    MStatus replace(unsigned int i, const MDagPath& item, const MObject& component = MObject::kNullObj);
    MStatus replace(unsigned int i, const MPlug& plug);
    MStatus merge(const MSelectionList& other, MergeStrategy strategy = kMergeNormal);
    MStatus merge(const MDagPath& path, const MObject& component = MObject::kNullObj,
                  MergeStrategy strategy = kMergeNormal);
    MStatus intersect(const MSelectionList& other, bool expandToLeaves = false);
    MStatus toggle(const MDagPath& path, const MObject& component);
    bool hasItem(const MDagPath& path, const MObject& component = MObject::kNullObj, MStatus* status = 0) const;
    bool hasItem(const MObject& object, MStatus* status = 0) const;
    bool hasItem(const MPlug& plug, MStatus* status = 0) const;
    bool hasItemPartly(const MDagPath& path, const MObject& component, MStatus* status = 0) const;
    MStatus getDependNode(unsigned int i, MObject& out) const;
    MStatus getDagPath(unsigned int i, MDagPath& out, MObject& component) const;
    MStatus getDagPath(unsigned int i, MDagPath& out) const;
    MStatus getPlug(unsigned int i, MPlug& out) const;
    MStatus getPlug(unsigned int i, bool convertComponents, MPlug& out) const;
    MStatus getSelectionStrings(MStringArray& out) const;
    MStatus getSelectionStrings(unsigned int i, MStringArray& out) const;
    static const char* className() { return "MSelectionList"; }

    // The kit's own: the items as the host names them, and each one's component (null for none).
    const std::vector<std::string>& azItems() const { return items_; }
    const std::vector<MObject>& azComponents() const { return comps_; }
    void azAdd(const std::string& name, const MObject& component);

private:
    std::vector<std::string> items_;
    std::vector<MObject> comps_;
};

// A selection with a primary item and the symmetry the host reports for it. The selection, symmetry list, matrix and
// plane are all kept here so both halves stay readable without another scene query.
class MRichSelection {
public:
    MRichSelection();
    MRichSelection(const MRichSelection& src);
    virtual ~MRichSelection();
    MRichSelection& operator=(const MRichSelection& src);
    MStatus getSelection(MSelectionList& selection) const;
    MStatus getSymmetry(MSelectionList& symmetry) const;
    MStatus getSymmetryMatrix(MMatrix& symmetryMatrix, MSpace::Space& space) const;
    MStatus getSymmetryMatrix(const MDagPath& path, MSpace::Space space, MMatrix& symmetryMatrix) const;
    MStatus getSymmetryPlane(const MDagPath& path, MSpace::Space space, MPlane& plane) const;
    MStatus clear();
    MStatus setSelection(const MSelectionList& selection);
    static const char* className() { return "MRichSelection"; }

    // The kit's own: the primary list without a copy, and the symmetry the host would have supplied.
    MSelectionList& selection() { return selection_; }
    const MSelectionList& selection() const { return selection_; }
    MStatus azSetSymmetry(const MSelectionList& symmetry);
    MStatus azSetSymmetryMatrix(const MMatrix& matrix, MSpace::Space space);
    MStatus azSetSymmetryPlane(double a, double b, double c, double d);

private:
    MSelectionList selection_;
    MSelectionList symmetry_;
    MMatrix symmetryMatrix_;
    MSpace::Space symmetrySpace_;
    bool hasSymmetryMatrix_;
    double plane_[4];
    bool hasPlane_;
};

namespace adsk {
namespace Data {
class Associations;
}
}

class MPxFileTranslator;

class MFnDependencyNode : public MFnBase {
public:
    enum MAttrClass { kLocalDynamicAttr = 1, kNormalAttr, kExtensionAttr, kInvalidAttr };
    enum MdgTimerState { kTimerOff, kTimerOn, kTimerUninitialized, kTimerInvalidState };
    enum MdgTimerMetric {
        kTimerMetric_callback,
        kTimerMetric_compute,
        kTimerMetric_dirty,
        kTimerMetric_draw,
        kTimerMetric_fetch,
        kTimerMetric_callbackViaAPI,
        kTimerMetric_callbackNotViaAPI,
        kTimerMetric_computeDuringCallback,
        kTimerMetric_computeNotDuringCallback,
        kTimerMetrics
    };
    enum MdgTimerType { kTimerType_self, kTimerType_inclusive, kTimerType_count, kTimerTypes };
    MFnDependencyNode();
    MFnDependencyNode(const MObject& o, MStatus* status = 0);
    virtual ~MFnDependencyNode();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnDependencyNode"; }
    MObject create(const MString& type, MStatus* status = 0);
    MObject create(const MString& type, const MString& name, MStatus* status = 0);
    MObject create(const MTypeId& id, MStatus* status = 0);
    MObject create(const MTypeId& id, const MString& name, MStatus* status = 0);
    MString name(MStatus* status = 0) const;
    MString absoluteName(MStatus* status = 0) const;
    MString setName(const MString& name, bool createNamespace = false, MStatus* status = 0);
    MString setName(const MString& name, MStatus* status);
    MString typeName(MStatus* status = 0) const;
    MTypeId typeId(MStatus* status = 0) const;
    MString pluginName(MStatus* status = 0) const;
    MString uuidString() const;
    MPlug findPlug(const MString& name, bool wantNetworkedPlug, MStatus* status = 0) const;
    MPlug findPlug(const MString& name, MStatus* status = 0) const;
    MPlug findPlug(const MObject& attr, bool wantNetworkedPlug, MStatus* status = 0) const;
    MPlug findPlug(const MObject& attr, MStatus* status = 0) const;
    unsigned int attributeCount(MStatus* status = 0) const;
    MObject attribute(unsigned int i, MStatus* status = 0) const;
    MObject attribute(const MString& name, MStatus* status = 0) const;
    bool hasAttribute(const MString& name, MStatus* status = 0) const;
    MStatus addAttribute(const MObject& attr);
    MStatus addAttribute(const MObject& attr, MAttrClass type);
    MStatus removeAttribute(const MObject& attr);
    MStatus removeAttribute(const MObject& attr, MAttrClass type);
    MAttrClass attributeClass(const MObject& attr, MStatus* status = 0) const;
    MStatus getConnections(MPlugArray& out) const;
    bool isFromReferencedFile(MStatus* status = 0) const;
    bool isShared(MStatus* status = 0) const;
    bool isDefaultNode(MStatus* status = 0) const;
    bool isLocked(MStatus* status = 0) const;
    MStatus setLocked(bool locked);
    bool canBeWritten(MStatus* status = 0) const;
    MPxNode* userNode(MStatus* status = 0) const;
    static MString classification(const MString& type);

    // The node's written name and the name a scene would use when another node already has it.
    MString uniqueName(MStatus* status = 0) const;
    // The node's identity, stable across renames; held by the kit when the host does not supply it.
    MUuid uuid(MStatus* status = 0) const;
    void setUuid(const MUuid& uuid, MStatus* status = 0);
    // Attribute order as a written scene presents it; the kit keeps its insertion order.
    MObject reorderedAttribute(unsigned int index, MStatus* status = 0) const;
    // The attribute graph around one attribute, from what attributeAffects recorded.
    MStatus getAffectedAttributes(const MObject& attr, MObjectArray& affected) const;
    MStatus getAffectedByAttributes(const MObject& attr, MObjectArray& affectedBy) const;
    bool isTrackingEdits(MStatus* status = 0) const;
    bool hasUniqueName(MStatus* status = 0) const;
    MString parentNamespace(MStatus* status = 0) const;
    bool isNewAttribute(const MObject& attr, MStatus* status = 0) const;
    MStatus setFlag(unsigned int flag, bool state);
    bool isFlagSet(unsigned int flag, MStatus* status = 0) const;
    MStatus setDoNotWrite(bool flag);
    // Aliases a node gives its attributes for animation and scene files. They are held per node.
    MObject getAliasAttr(bool force, MStatus* status = 0);
    bool setAlias(const MString& alias, const MString& name, const MPlug& plug, bool add = true, MStatus* status = 0);
    bool findAlias(const MString& alias, MObject& attr, MStatus* status = 0) const;
    bool getAliasList(MStringArray& names, MStatus* status = 0);
    MString plugsAlias(const MPlug& plug, MStatus* status = 0);
    bool getPlugsAlias(const MPlug& plug, MString& aliasName, MStatus* status = 0);
    MStatus setIcon(const MString& filename);
    MString icon(MStatus* status = 0) const;
    // External content the node reports; the kit keeps what a plug-in sets and reports it back.
    MStatus getExternalContent(MExternalContentInfoTable& table) const;
    MStatus addExternalContentForFileAttr(MExternalContentInfoTable& table, const MObject& attr) const;
    MStatus setExternalContentForFileAttr(const MObject& attr, const MExternalContentLocationTable& table);
    MStatus setExternalContent(const MExternalContentLocationTable& table);
    bool affectsAnimation(MStatus* status = 0) const;
    MStatus setAffectsAnimation();
    // The node's structured metadata; the kit keeps a value the host does not read.
    virtual const adsk::Data::Associations* metadata(MStatus* status = 0) const;
    virtual MStatus setMetadata(const adsk::Data::Associations& metadata);
    virtual MStatus deleteMetadata();
    virtual MStatus validateMetadata(MString& errors) const;
    // Dependency-graph timing. The kit tracks the on/off state and reports no samples.
    MStatus dgTimerOn();
    MStatus dgTimerOff();
    MdgTimerState dgTimerQueryState(MStatus* status = 0);
    MStatus dgTimerReset();
    double dgTimer(MdgTimerMetric metric, MdgTimerType type, MStatus* status = 0) const;
    MStatus dgCallbacks(MdgTimerType type, MStringArray& callbackNames, MDoubleArray& values);
    MStatus dgCallbackIds(MdgTimerType type, const MString& callbackName, MCallbackIdArray& ids, MDoubleArray& values);
    static unsigned int allocateFlag(const MString pluginName, MStatus* status = 0);
    static MStatus deallocateFlag(const MString pluginName, unsigned int flag);
    static MStatus deallocateAllFlags(const MString pluginName);
    static void enableDGTiming(bool enable);

protected:
    int64_t azId(MStatus* status) const;
};

// Scene file operations use the host's file commands and registered translators.
class MFileIO {
public:
    enum ReferenceMode { kLoadDefault, kLoadAllReferences, kLoadNoReferences };
    enum NamespaceMergeMethod {
        kRemoveNamespaceIfEmpty, kMergeNamespaceWithRootNamespace,
        kMergeNamespaceWithParentNamespace, kForceDeleteNamespaceContent
    };
    enum ExportType {
        kExportTypeAll, kExportTypeSelected, kExportTypeAnim, kExportTypeAnimFromReference,
        kExportTypeAsReference, kExportTypeEdits, kExportTypePrefObjects
    };

    MFileIO() = default;
    MFileIO(const MString& fileName);
    virtual ~MFileIO() = default;

    static MString currentFile();
    static MStatus setCurrentFile(const MString& fileName);
    static MString fileType();
    static MStatus getFileTypes(MStringArray& types);
    static MStatus newFile(bool force = false);
    static MStatus open(const MString& fileName, const char* type = nullptr, bool force = false,
                        ReferenceMode refMode = kLoadDefault, bool ignoreVersion = false);
    static MStatus save(bool force = false);
    static MStatus saveAs(const MString& fileName, const char* type = nullptr, bool force = false);
    static MStatus importFile(const MString& fileName, const char* type = nullptr, bool preserveReferences = false,
                              const char* nameSpace = nullptr, bool ignoreVersion = false);
    static MStatus exportSelected(const MString& fileName, const char* type = nullptr, bool preserveReferences = false);
    static MStatus exportAll(const MString& fileName, const char* type = nullptr, bool preserveReferences = false);
    static MStatus getReferences(MStringArray& references, bool wantUnresolvedNames = false);
    static MStatus getReferenceNodes(const MString& fileName, MStringArray& nodes);
    static MStatus getReferenceNodes(const MString& fileName, MStringArray& nodes, bool dagPath);
    static MStatus getReferenceNodes(const MString& fileName, MSelectionList& list);
    static MStatus reference(const MString& fileName, bool deferReference = false, bool lockReference = false,
                             const MString& nameSpace = "");
    static MStatus removeReference(const MString& fileName, NamespaceMergeMethod method = kRemoveNamespaceIfEmpty);
    static bool isReadingFile();
    static bool isWritingFile();
    static bool isOpeningFile();
    static bool isNewingFile();
    static bool isSavingReference();
    static bool isImportingFile();
    static bool isReferencingFile();
    static bool mustRenameToSave(MStatus* status = nullptr);
    static MStatus setMustRenameToSave(bool on);
    static MString getLastTempFile(MStatus* status = nullptr);
    static MString mustRenameToSaveMsg(MStatus* status = nullptr);
    static MStatus setMustRenameToSaveMsg(const MString& message);
    static MString beforeOpenFilename(MStatus* status = nullptr);
    static MString beforeImportFilename(MStatus* status = nullptr);
    static MString beforeSaveFilename(MStatus* status = nullptr);
    static MString beforeExportFilename(MStatus* status = nullptr);
    static MString beforeReferenceFilename(MStatus* status = nullptr);
    static MPxFileTranslator* beforeOpenUserFileTranslator(MStatus* status = nullptr);
    static MPxFileTranslator* beforeImportUserFileTranslator(MStatus* status = nullptr);
    static MPxFileTranslator* beforeSaveUserFileTranslator(MStatus* status = nullptr);
    static MPxFileTranslator* beforeExportUserFileTranslator(MStatus* status = nullptr);
    static MPxFileTranslator* beforeReferenceUserFileTranslator(MStatus* status = nullptr);
    static ExportType exportType(MStatus* status = nullptr);
    static MString loadReference(const MString& referenceFileName, MStatus* returnStatus = nullptr);
    static MString loadReferenceByNode(const MString& referenceNodeName, MStatus* returnStatus = nullptr);
    static MString loadReferenceByNode(MObject& referenceNode, MStatus* returnStatus = nullptr);
    static MString unloadReference(const MString& referenceFileName, MStatus* returnStatus = nullptr);
    static MString unloadReferenceByNode(const MString& referenceNodeName, MStatus* returnStatus = nullptr);
    static MString unloadReferenceByNode(MObject& referenceNode, MStatus* returnStatus = nullptr);
    static MString getReferenceFileByNode(MObject& referenceNode, MStatus* returnStatus = nullptr);
    static MStatus cleanReference(const MString& referenceNodeName, const char* editCommand = nullptr,
                                  MStatus* returnStatus = nullptr);
    static MStatus saveReference(const MString& referenceNodeName, MStatus* returnStatus = nullptr);
    static MString fileCurrentlyLoading();
    static int currentlyReadingFileVersion();
    static int latestMayaFileVersion();
    static MStatus import(const MString& fileName, const char* type = nullptr, bool preserveReferences = false,
                          const char* nameSpace = nullptr);
    static const adsk::Data::Associations* metadata(MStatus* returnStatus = nullptr);
    static MStatus setMetadata(const adsk::Data::Associations& associations);
    static MStatus deleteMetadata();
    static MStatus exportAnimFromReference(const MString& fileName, const char* type = nullptr);
    static MStatus exportAnimFromReference(const MString& fileName, const MString& refNodeName,
                                           const char* type = nullptr);
    static MStatus exportSelectedAnimFromReference(const MString& fileName, const char* type = nullptr);
    static MStatus exportSelectedAnimFromReference(const MString& fileName, const MString& refNodeName,
                                                   const char* type = nullptr);
    static MStatus exportAnim(const MString& fileName, const char* type = nullptr);
    static MStatus exportSelectedAnim(const MString& fileName, const char* type = nullptr);
    static MStatus exportAsReference(const MString& fileName, const char* type = nullptr);
    static MStatus getFiles(MStringArray& files, bool wantUnresolvedNames = false,
                            bool wantReferencesOnly = false);
    static MStatus getReferenceConnectionsMade(const MString& fileName, MStringArray& connections);
    static MStatus getReferenceConnectionsBroken(const MString& fileName, MStringArray& connections);
    static MStatus getReferenceConnectionsBroken(const MString& fileName, MPlugArray& srcPlugs,
                                                 MPlugArray& destPlugs);
    static MStatus getReferenceConnectionsBroken(const MObject& node, MStringArray& connections,
                                                 bool append = false, bool removeDuplicates = true);
    static MStatus getReferenceConnectionsBroken(const MObject& node, MPlugArray& srcPlugs, MPlugArray& destPlugs,
                                                 bool append = false, bool removeDuplicates = true);
    static MStatus setError();
    static bool getErrorStatus(MStatus* status = nullptr);
    static MStatus resetError();
    static const char* className() { return "MFileIO"; }
};

class MGlobal {
public:
    enum ListAdjustment { kReplaceList, kXORWithList, kAddToList, kRemoveFromList, kAddToHeadOfList };
    enum MMayaState { kBatch, kInteractive, kBaseUIMode, kLibraryApp };
    enum MSelectionMode { kSelectObjectMode, kSelectComponentMode, kSelectRootMode, kSelectLeafMode, kSelectTemplateMode };
    enum SelectionMethod { kSurfaceSelectMethod, kWireframeSelectMethod };
    enum MIdleTaskPriority { kLowIdlePriority, kHighIdlePriority, kLastIdlePriority };
    typedef void (*MIdleTaskCallback)(void* clientData);
    static bool isCustomVersion();
    static MString customVersionString();
    static int customVersionMajor();
    static int customVersionMinor();
    static MString customVersionClient();
    static int customVersion();
    static bool isInCrashHandler();
    static MStatus getFunctionSetList(MObject forObject, MStringArray& array);
    static MStatus getAssociatedSets(const MSelectionList& list, MObjectArray& setArray);
    static MStatus getRichSelection(MRichSelection& dest, bool defaultToActiveSelection = true);
    static MStatus getHiliteList(MSelectionList& dest);
    static MStatus setHiliteList(MSelectionList& src);
    static MStatus setRichSelection(const MRichSelection& src);
    static MStatus setDisplayCVs(MSelectionList& list, bool display);
    static MStatus selectCommand(const MSelectionList& src, ListAdjustment how = kReplaceList);
    static MStatus unselectByName(const MString& name);
    static MStatus unselect(MObject& object);
    static MStatus unselect(const MDagPath& object, const MObject& component);
    static MStatus selectFromScreen(const short& x_pos, const short& y_pos, ListAdjustment how = kAddToList,
                                    SelectionMethod method = kWireframeSelectMethod);
    static MStatus selectFromScreen(const short& start_x, const short& start_y, const short& end_x,
                                    const short& end_y, ListAdjustment how = kAddToList,
                                    SelectionMethod method = kWireframeSelectMethod);
    static SelectionMethod selectionMethod(MStatus* status = 0);
    static MSelectionMask objectSelectionMask(MStatus* status = 0);
    static MStatus setObjectSelectionMask(const MSelectionMask& mask);
    static MSelectionMask componentSelectionMask(MStatus* status = 0);
    static MStatus setComponentSelectionMask(const MSelectionMask& mask);
    static MSelectionMask animSelectionMask(MStatus* status = 0);
    static MStatus setAnimSelectionMask(const MSelectionMask& mask);
    static MSelectionMask miscSelectionMask(MStatus* status = 0);
    static MStatus setMiscSelectionMask(const MSelectionMask& mask);
    static bool isSelected(MObject& object, MStatus* status = 0);
    static bool trackSelectionOrderEnabled(MStatus* status = 0);
    static MStatus setTrackSelectionOrderEnabled(bool enable);
    static MStatus getPreselectionHiliteList(MSelectionList& list);
    static MStatus setPreselectionHiliteList(const MSelectionList& list);
    static MObject currentToolContext();
    static MStatus executeTaskOnIdle(MIdleTaskCallback task, void* clientData = 0,
                                     MIdleTaskPriority priority = kLowIdlePriority);
    static PyObject* callPythonFunction(PyObject* func, PyObject* args);
    static void catchAndReportPythonException();
    static void formatPythonError(PyObject* exception, const char* format, va_list args);
    static MStatus addToModel(MObject& object, const MObject& parent = MObject::kNullObj);
    static MStatus addToModelAt(MObject& object, const MVector& point, const double scale[3] = 0,
                                const double rotation[3] = 0,
                                MTransformationMatrix::RotationOrder order = MTransformationMatrix::kXYZ);
    static MStatus removeFromModel(MObject& object);
    static MStatus deleteNode(MObject& object);
    static MStatus setYAxisUp(bool rotateView = false);
    static MStatus setZAxisUp(bool rotateView = false);
    static bool isYAxisUp(MStatus* status = 0);
    static bool isZAxisUp(MStatus* status = 0);
    static MVector upAxis(MStatus* status = 0);
    static void setDisableStow(bool state);
    static bool disableStow();
    static bool optionVarExists(const MString& name);
    static MString defaultErrorLogPathName(MStatus* status = 0);
    static MStatus resetToDefaultErrorLogPathName();
    static MStatus setErrorLogPathName(const MString& logPathName);
    static MString errorLogPathName(MStatus* status = 0);
    static MStatus startErrorLogging();
    static MStatus startErrorLogging(const MString& logPathName);
    static bool errorLoggingIsOn(MStatus* status = 0);
    static MStatus stopErrorLogging();
    static MStatus closeErrorLog();
    static MStatus doErrorLogEntry(const MString& errorLogEntry);
    static bool getOptionVarValue(const MString& name, int& value);
    static bool getOptionVarValue(const MString& name, double& value);
    static bool getOptionVarValue(const MString& name, MString& value);
    static bool initOptionVar(const MString& name, int value, const MString& category);
    static bool initOptionVar(const MString& name, double value, const MString& category);
    static bool initOptionVar(const MString& name, MString value, const MString& category);
    static const char* className() { return "MGlobal"; }
    static void removeOptionVar(const MString& name);
    // MEL and Python commands record undo only when undoEnabled is true and the queue is enabled.
    static MStatus executeCommand(const MString& command, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executeCommand(const MString& command, int& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executeCommand(const MString& command, double& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executeCommand(const MString& command, MString& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executeCommand(const MString& command, MIntArray& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executeCommand(const MString& command, MDoubleArray& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executeCommand(const MString& command, MStringArray& result, bool displayEnabled = false, bool undoEnabled = false);
    static MString executeCommandStringResult(const MString& command, bool displayEnabled = false, bool undoEnabled = false, MStatus* status = 0);
    static MStatus executeCommandOnIdle(const MString& command, bool displayEnabled = false);
    static MStatus executePythonCommand(const MString& command, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executePythonCommand(const MString& command, int& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executePythonCommand(const MString& command, double& result, bool displayEnabled = false, bool undoEnabled = false);
    static MStatus executePythonCommand(const MString& command, MString& result, bool displayEnabled = false, bool undoEnabled = false);
    static MString executePythonCommandStringResult(const MString& command, bool displayEnabled = false, bool undoEnabled = false, MStatus* status = 0);
    static MStatus executePythonCommandOnIdle(const MString& command, bool displayEnabled = false);
    static MStatus sourceFile(const MString& file);
    static void displayInfo(const MString& text);
    static void displayWarning(const MString& text);
    static void displayError(const MString& text);
    static MStatus getActiveSelectionList(MSelectionList& out, bool orderedSelectionIfAvailable = false);
    static MStatus setActiveSelectionList(const MSelectionList& list, ListAdjustment how = kReplaceList);
    static MStatus getSelectionListByName(const MString& name, MSelectionList& out);
    static MStatus selectByName(const MString& name, ListAdjustment how = kAddToList);
    static MStatus select(const MObject& object, ListAdjustment how = kAddToList);
    static MStatus select(const MDagPath& path, const MObject& component, ListAdjustment how = kAddToList);
    static MStatus clearSelectionList();
    static MStatus getLiveList(MSelectionList& out);
    static MMayaState mayaState(MStatus* status = 0);
    static int apiVersion();
    static MString mayaVersion();
    static MString getAbsolutePathToResources();
    static bool isDefaultLanguage();
    static MString getUILanguage();
    static MString mayaName();
    static bool optionVarIntValue(const MString& name, bool* exists = 0);
    static double optionVarDoubleValue(const MString& name, bool* exists = 0);
    static MString optionVarStringValue(const MString& name, bool* exists = 0);
    static bool setOptionVarValue(const MString& name, int value);
    static bool setOptionVarValue(const MString& name, double value);
    static bool setOptionVarValue(const MString& name, const MString& value);
    static MStatus viewFrame(const MTime& time);
    static MStatus viewFrame(double frame);
    static bool isUndoing();
    static bool isRedoing();
    static MSelectionMode selectionMode(MStatus* status = 0);
    static MStatus setSelectionMode(MSelectionMode mode);
};

// A node type as a class: its identity, classification, attributes and extension attributes. The kit keeps the class
// information in the same registry that holds plug-in node types; a built-in type has no type id or plug-in owner here.
class MNodeClass {
public:
    MNodeClass();
    MNodeClass(const MString& nodeClassName);
    MNodeClass(const MTypeId& nodeTypeId);
    MTypeId typeId() const;
    MString typeName() const;
    MString classification() const;
    MStatus addToClassification(const MString& str);
    MStatus removeFromClassification(const MString& str);
    MString pluginName(MStatus* ReturnStatus = 0) const;
    MStatus addExtensionAttribute(const MObject& attr) const;
    MStatus removeExtensionAttribute(const MObject& attr) const;
    MStatus removeExtensionAttributeIfUnset(const MObject& attr) const;
    MStatus getAttributes(MObjectArray& attr) const;
    unsigned int attributeCount(MStatus* ReturnStatus = 0) const;
    MObject attribute(unsigned int index, MStatus* ReturnStatus = 0) const;
    MObject attribute(const MString& attrName, MStatus* ReturnStatus = 0) const;
    bool hasAttribute(const MString& attrName, MStatus* ReturnStatus = 0) const;

    // The kit's own: the status-checked spelling the earlier kit used.
    MString typeName(MStatus* status) const;
    bool isValid(MStatus* status = 0) const;
    static const char* className() { return "MNodeClass"; }

private:
    MString typeName_;
};

// Namespace tree operations. The kit keeps its own tree for these queries and edits; scene nodes live in the host, so
// getNamespaceObjects() reports an empty list until a node is placed in a namespace through the kit.
class MNamespace {
public:
    static MStatus addNamespace(const MString& name, const MString* parent = 0);
    static MString validateName(const MString& name, MStatus* ReturnStatus = 0);
    static MString currentNamespace(MStatus* ReturnStatus = 0);
    static MStatus setCurrentNamespace(const MString& name);
    static MStringArray getNamespaces(const bool recurse = false, MStatus* ReturnStatus = 0);
    static MStringArray getNamespaces(const MString& parentNamespace, const bool recurse = false, MStatus* ReturnStatus = 0);
    static bool namespaceExists(const MString& name, MStatus* ReturnStatus = 0);
    static MString parentNamespace(MStatus* ReturnStatus = 0);
    static MStatus removeNamespace(const MString& name, bool removeContents = false);
    static MStatus renameNamespace(const MString& oldName, const MString& newName, const MString* parent = 0);
    static MObjectArray getNamespaceObjects(const MString& parentNamespace, const bool recurse = false, MStatus* ReturnStatus = 0);
    static MStatus moveNamespace(const MString& src, const MString& dst, const bool force = false);
    static MString rootNamespace(MStatus* ReturnStatus = 0);
    static bool relativeNames(MStatus* ReturnStatus = 0);
    static MStatus setRelativeNames(bool newState);
    static MString getNamespaceFromName(const MString& fullName, MStatus* ReturnStatus = 0);
    static MString stripNamespaceFromName(const MString& fullName, MStatus* ReturnStatus = 0);
    static MString makeNamepathAbsolute(const MString& namepath, MStatus* ReturnStatus = 0);
    static const char* className() { return "MNamespace"; }
};

class MDGModifier {
public:
    MDGModifier();
    virtual ~MDGModifier();
    MObject createNode(const MString& type, MStatus* status = 0);
    MObject createNode(const MTypeId& id, MStatus* status = 0);
    MStatus deleteNode(const MObject& node, bool includeParents = false);
    MStatus renameNode(const MObject& node, const MString& name);
    MStatus connect(const MPlug& src, const MPlug& dst);
    MStatus connect(const MObject& srcNode, const MObject& srcAttr, const MObject& dstNode, const MObject& dstAttr);
    MStatus disconnect(const MPlug& src, const MPlug& dst);
    MStatus disconnect(const MObject& srcNode, const MObject& srcAttr, const MObject& dstNode, const MObject& dstAttr);
    MStatus addAttribute(const MObject& node, const MObject& attr);
    MStatus addAttribute(const MObject& node, const MObject& attr, MFnDependencyNode::MAttrClass type);
    MStatus removeAttribute(const MObject& node, const MObject& attr);
    MStatus removeAttribute(const MObject& node, const MObject& attr, MFnDependencyNode::MAttrClass type);
    MStatus renameAttribute(const MObject& node, const MObject& attr, const MString& shortName, const MString& longName);
    // Extension attributes belong to a node type; the kit queues the edit and leaves the type untouched.
    MStatus addExtensionAttribute(const MNodeClass& nodeClass, const MObject& attr);
    MStatus removeExtensionAttribute(const MNodeClass& nodeClass, const MObject& attr);
    MStatus removeExtensionAttributeIfUnset(const MNodeClass& nodeClass, const MObject& attr);
    MStatus linkExtensionAttributeToPlugin(const MObject& plugin, const MObject& attr);
    MStatus unlinkExtensionAttributeFromPlugin(const MObject& plugin, const MObject& attr);
    MStatus newPlugValue(const MPlug& plug, const MObject& data);
    MStatus newPlugValueBool(const MPlug& plug, bool v);
    MStatus newPlugValueChar(const MPlug& plug, char v);
    MStatus newPlugValueShort(const MPlug& plug, short v);
    MStatus newPlugValueInt(const MPlug& plug, int v);
    MStatus newPlugValueInt64(const MPlug& plug, int64_t v);
    MStatus newPlugValueFloat(const MPlug& plug, float v);
    MStatus newPlugValueDouble(const MPlug& plug, double v);
    MStatus newPlugValueString(const MPlug& plug, const MString& v);
    MStatus newPlugValueMAngle(const MPlug& plug, const MAngle& v);
    MStatus newPlugValueMDistance(const MPlug& plug, const MDistance& v);
    MStatus newPlugValueMTime(const MPlug& plug, const MTime& v);
    MStatus removeMultiInstance(const MPlug& plug, bool breakConnections);
    MStatus setMetadata(const MObject& node, const adsk::Data::Associations& metadata);
    MStatus deleteMetadata(const MObject& node);
    MStatus commandToExecute(const MString& command);
    MStatus pythonCommandToExecute(const MString& command);
    MStatus setNodeLockState(const MObject& node, bool locked);
    MStatus doIt();
    MStatus undoIt();
    static const char* className() { return "MDGModifier"; }

    // The kit's own: one queued edit.
    struct Op {
        std::function<MStatus()> do_;
        std::function<MStatus()> undo_;
    };

protected:
    void azQueue(const std::function<MStatus()>& d, const std::function<MStatus()>& u);
    MObject azCreate(const std::string& type, int64_t parent, MStatus* status);
    std::vector<Op> ops_;
    size_t done_;
};

class MDagModifier : public MDGModifier {
public:
    MDagModifier();
    virtual ~MDagModifier();
    MObject createNode(const MString& type, const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    MObject createNode(const MTypeId& id, const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    MStatus reparentNode(const MObject& node, const MObject& newParent = MObject::kNullObj);
    static const char* className() { return "MDagModifier"; }
};

// A tool context: its short name and its displayed title. The kit keeps the node's stored text as both.
class MFnToolContext : public MFnBase {
public:
    MFnToolContext();
    MFnToolContext(const MObject& o, MStatus* status = 0);
    virtual ~MFnToolContext();
    virtual MFn::Type type() const;
    MString name(MStatus* status = 0) const;
    MString title(MStatus* status = 0) const;
    static const char* className() { return "MFnToolContext"; }
};

// A partition: a named list of sets that share no members. Render partitions hold only render sets. The kit keeps the
// membership itself; when the host is there the partition command also sees it.
class MFnPartition : public MFnDependencyNode {
public:
    enum Restriction {
        kNone,
        kVerticesOnly,
        kEdgesOnly,
        kFacetsOnly,
        kEditPointsOnly,
        kRenderableOnly
    };

    MFnPartition();
    MFnPartition(const MObject& o, MStatus* status = 0);
    virtual ~MFnPartition();
    virtual MFn::Type type() const;
    MObject create(bool isRenderPartition = false, MStatus* status = 0);
    bool isRenderPartition(MStatus* status = 0) const;
    MStatus addMember(const MObject& set);
    MStatus removeMember(const MObject& set);
};

// A set: a named list of objects and components. The kit keeps the membership itself; when the host is there the set
// commands also see it.
class MFnSet : public MFnDependencyNode {
public:
    enum Restriction {
        kNone,
        kVerticesOnly,
        kEdgesOnly,
        kFacetsOnly,
        kEditPointsOnly,
        kRenderableOnly
    };

    MFnSet();
    MFnSet(MObject& object, MStatus* status = 0);
    MFnSet(const MObject& object, MStatus* status = 0);
    virtual MFn::Type type() const;
    virtual ~MFnSet();
    MObject create(const MSelectionList& members, Restriction restriction = kNone, MStatus* status = 0);
    MStatus getUnion(const MObject& withSet, MSelectionList& result);
    MStatus getUnion(const MObjectArray& setList, MSelectionList& result);
    MStatus getIntersection(const MObject& withSet, MSelectionList& result);
    MStatus getIntersection(const MObjectArray& setList, MSelectionList& result);
    MStatus clear();
    MStatus getMembers(MSelectionList& members, bool flatten) const;
    MStatus addMember(const MObject& object);
    MStatus addMember(const MDagPath& object, const MObject& component = MObject::kNullObj);
    MStatus addMember(const MPlug& plug);
    MStatus addMembers(const MSelectionList& list);
    MStatus removeMember(const MObject& object);
    MStatus removeMember(const MDagPath& object, const MObject& component);
    MStatus removeMember(const MPlug& plug);
    MStatus removeMembers(const MSelectionList& list);
    bool isMember(const MObject& object, MStatus* status = 0) const;
    bool isMember(const MDagPath& object, const MObject& component = MObject::kNullObj, MStatus* status = 0) const;
    bool isMember(const MPlug& plug, MStatus* status = 0) const;
    bool intersectsWith(const MObject& otherSet, MStatus* status = 0) const;
    bool hasRestrictions(MStatus* status = 0) const;
    Restriction restriction(MStatus* status = 0) const;
    MString annotation(MStatus* status = 0) const;
    MStatus setAnnotation(const MString& annotation);
    static const char* className();
};

// A camera set: an ordered list of camera layers, each with a camera, an optional scene-data set, an active flag,
// a sort order and a clear-depth flag.
class MFnCameraSet : public MFnDependencyNode {
public:
    MFnCameraSet();
    MFnCameraSet(MObject& object, MStatus* status = 0);
    MFnCameraSet(const MObject& object, MStatus* status = 0);
    virtual ~MFnCameraSet();
    virtual MFn::Type type() const;
    MObject create(MStatus* status = 0);
    MObject create(const MDagPathArray& camList, MStatus* status = 0);
    MObject create(const MString& name, MStatus* status = 0);
    MObject create(const MDagPathArray& camList, const MObjectArray& setList, MStatus* status = 0);
    MObject create(const MString& name, const MDagPathArray& camList, const MObjectArray& setList,
                   MStatus* status = 0);
    MStatus appendLayer(const MDagPath& camera, const MObject& set);
    MStatus appendLayer(const MDagPath& camera);
    MStatus insertLayer(unsigned int index, const MDagPath& camera, const MObject& set);
    MStatus insertLayer(unsigned int index, const MDagPath& camera);
    MStatus deleteLayer(unsigned int index);
    MStatus clear();
    unsigned int getNumLayers(MStatus* status = 0);
    MStatus setLayerCamera(unsigned int index, const MDagPath& camera);
    MStatus getLayerCamera(unsigned int index, MDagPath& camera);
    MStatus setLayerSceneData(unsigned int index, const MObject& set);
    MStatus getLayerSceneData(unsigned int index, MObject& set);
    MStatus setLayerActive(unsigned int index, bool isActive);
    bool isLayerActive(unsigned int index, MStatus* status = 0);
    MStatus setLayerOrder(unsigned int index, int order);
    MStatus getLayerOrder(unsigned int index, int& order);
    MStatus getSortedIndices(MUintArray& sortedIndices);
    MStatus setLayerClearDepthValue(unsigned int index, bool depth);
    MStatus getLayerClearDepthValue(unsigned int index, bool& depth) const;
    static const char* className() { return "MFnCameraSet"; }
};

class MFnDagNode : public MFnDependencyNode {
public:
    enum { kNextPos = 0xFFFFFFFF };
    enum MObjectColorType { kUseDefaultColor = 0, kUseIndexColor, kUseRGBColor };
    MFnDagNode();
    MFnDagNode(MObject& o, MStatus* status = 0);
    MFnDagNode(const MObject& o, MStatus* status = 0);
    MFnDagNode(const MDagPath& path, MStatus* status = 0);
    virtual ~MFnDagNode();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnDagNode"; }
    MStatus setObject(const MDagPath& path);
    MStatus setObject(MObject& o) { return setObject(static_cast<const MObject&>(o)); }
    virtual MStatus setObject(const MObject& o);
    MObject create(const MString& type, const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    MObject create(const MString& type, const MString& name, const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    MObject create(const MTypeId& typeId, const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    MObject create(const MTypeId& typeId, const MString& name, const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    unsigned int parentCount(MStatus* status = 0) const;
    MObject parent(unsigned int i, MStatus* status = 0) const;
    unsigned int childCount(MStatus* status = 0) const;
    MObject child(unsigned int i, MStatus* status = 0) const;
    MStatus addChild(MObject& child, unsigned int index = kNextPos, bool keepExistingParents = false);
    MStatus removeChild(MObject& child);
    MStatus removeChildAt(unsigned int index);
    bool hasParent(const MObject& node, MStatus* status = 0) const;
    bool hasChild(const MObject& node, MStatus* status = 0) const;
    bool isChildOf(const MObject& node, MStatus* status = 0) const;
    bool isParentOf(const MObject& node, MStatus* status = 0) const;
    MDagPath dagPath(MStatus* status = 0) const;
    MStatus getPath(MDagPath& path) const;
    MStatus getAllPaths(MDagPathArray& paths) const;
    MString fullPathName(MStatus* status = 0) const;
    MString partialPathName(MStatus* status = 0) const;
    MDagPath dagRoot(MStatus* status = 0);
    bool isIntermediateObject(MStatus* status = 0) const;
    MStatus setIntermediateObject(bool on);
    bool inUnderWorld(MStatus* status = 0) const;
    bool inModel(MStatus* status = 0) const;
    bool isInstanceable(MStatus* status = 0) const;
    MStatus setInstanceable(bool how);
    bool isInstanced(bool indirect = true, MStatus* status = 0) const;
    bool isInstancedAttribute(const MObject& attr, MStatus* status = 0) const;
    unsigned int instanceCount(bool total, MStatus* status = 0) const;
    MBoundingBox boundingBox(MStatus* status = 0) const;
    MMatrix transformationMatrix(MStatus* status = 0) const;
    MObject duplicate(bool instance = false, bool instanceLeaf = false, MStatus* status = 0) const;
    // Object colour: an index or an RGB value, and whether it replaces the default.
    int objectColor(MStatus* status = 0) const;
    MStatus setObjectColor(int color);
    MStatus setObjectColor(const MColor& color);
    bool usingObjectColor(MStatus* status = 0) const;
    MStatus setUseObjectColor(bool use);
    MObjectColorType objectColorType(MStatus* status = 0) const;
    MStatus setObjectColorType(MObjectColorType type);
    MColor objectColorRGB(MStatus* status = 0) const;
    int objectColorIndex(MStatus* status = 0) const;
    MColor hiliteColor(MStatus* status = 0) const;
    bool usingHiliteColor(MStatus* status = 0) const;
    MColor dormantColor(MStatus* status = 0) const;
    MColor activeColor(MStatus* status = 0) const;
    // Draw overrides the host applies to the whole view; these report whether any apply here.
    bool drawOverrideEnabled(MStatus* status = 0) const;
    bool drawOverrideIsReference(MStatus* status = 0) const;
    bool drawOverrideIsTemplate(MStatus* status = 0) const;
    bool drawOverrideColor(MColor& color, MStatus* status = 0) const;
    MStatus getConnectedSetsAndMembers(unsigned int instanceNumber, MObjectArray& sets, MObjectArray& comps, bool renderableSetsOnly) const;
    MObject model(MStatus* status = 0) const;

protected:
    MDagPath path_;
};

class MFnAssembly : public MFnDagNode {
public:
    MFnAssembly();
    MFnAssembly(MObject& object, MStatus* ReturnStatus = 0);
    MFnAssembly(const MObject& object, MStatus* ReturnStatus = 0);
    MFnAssembly(const MDagPath& object, MStatus* ret = 0);
    virtual ~MFnAssembly();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnAssembly"; }

    // The kit's way to make an assembly: a transform node that the assembly function set manages.
    MObject create(const MString& name = MString(), MStatus* status = 0);
    MObject create(const MString& name, const MObject& parent, MStatus* status = 0);

    MString createRepresentation(const MString& input, const MString& type, MDagModifier* undoRedo = 0, MStatus* status = 0);
    MString createRepresentation(const MString& input, const MString& type, const MString& representation,
                                 MDagModifier* undoRedo = 0, MStatus* status = 0);
    MStatus postLoad();
    MStatus activate(const MString& representation);
    MString getActive(MStatus* status = 0) const;
    MStatus activateNonRecursive(const MString& representation);
    bool canActivate(MStatus* status = 0) const;
    bool isActive(const MString& representation, MStatus* status = 0) const;
    MString getInitialRep(MStatus* status = 0) const;
    MString getInitialRep(bool& hasInitialRep, MStatus* status = 0) const;
    MStringArray getRepresentations(MStatus* status = 0) const;
    MString getRepType(const MString& representation, MStatus* status = 0) const;
    MString getRepLabel(const MString& representation, MStatus* status = 0) const;
    MStringArray repTypes(MStatus* status = 0) const;
    MStatus deleteRepresentation(const MString& representation);
    MStatus deleteAllRepresentations();
    MString getRepNamespace(MStatus* status = 0) const;
    MString setRepName(const MString& representation, const MString& newName, MStatus* status = 0);
    MStatus setRepLabel(const MString& representation, const MString& label);
    MStatus importFile(const MString& fileName, const char* type = 0, bool preserveReferences = false,
                       const char* nameSpace = 0, bool ignoreVersion = false);
    MString getAbsoluteRepNamespace(MStatus* status = 0) const;
    bool isTopLevel(MStatus* status = 0) const;
    bool supportsEdits(MStatus* status = 0) const;
    bool supportsMemberChanges(MStatus* status = 0) const;
    bool canRepApplyEdits(const MString& representation, MStatus* status = 0) const;
    bool handlesAddEdits(MStatus* status = 0) const;
    MObject getParentAssembly(MStatus* status = 0) const;
    MObjectArray getSubAssemblies(MStatus* status = 0) const;

    // The issue's convenience spellings: the active representation and the assembly's own node.
    MString getRepresentation(MStatus* status = 0) const;
    MStatus setRepresentation(const MString& representation);
    bool isProxy(MStatus* status = 0) const;
    MObject getAssembly(MStatus* status = 0) const;

    static MObjectArray getTopLevelAssemblies();
};

// A reference or reference-edits file in the scene: its file names, its namespace, the nodes it owns and its parent.
class MFnReference : public MFnDependencyNode {
public:
    MFnReference();
    MFnReference(MObject& object, MStatus* ReturnStatus = 0);
    MFnReference(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnReference();
    virtual MFn::Type type() const;
    static const char* className();

    bool isValidReference(MStatus* ReturnStatus = 0) const;
    MString fileName(bool resolvedName, bool includePath, bool includeCopyNumber, MStatus* ReturnStatus = 0) const;
    MString associatedNamespace(bool shortName, MStatus* ReturnStatus = 0) const;
    MString parentFileName(bool resolvedName, bool includePath, bool includeCopyNumber,
                           MStatus* ReturnStatus = 0) const;
    MObject parentReference(MStatus* ReturnStatus = 0) const;
    MObject parentAssembly(MStatus* ReturnStatus = 0) const;
    bool containsNode(const MObject& node, MStatus* ReturnStatus = 0) const;
    bool containsNodeExactly(const MObject& node, MStatus* ReturnStatus = 0) const;
    void nodes(MObjectArray& nodes, MStatus* ReturnStatus = 0) const;
    bool isLoaded(MStatus* ReturnStatus = 0) const;
    bool isLocked(MStatus* ReturnStatus = 0) const;
    bool isExportEditsFile(MStatus* ReturnStatus = 0) const;
    static bool ignoreReferenceEdits();
    static void setIgnoreReferenceEdits(bool ignoreEdits);

    // The kit's own: makes a reference object the queries above describe.
    MObject create(const MString& fileName, const MString& nameSpace = MString(), MStatus* status = 0);
    void azSetParent(const MObject& parent);
    void azAddNode(const MObject& node);
};

// An expression node: its text, its default object, whether it is animated, its evaluation and unit conversion.
class MFnExpression : public MFnDependencyNode {
public:
    enum UnitConversion { kAll, kNone, kAngularOnly };

    MFnExpression();
    MFnExpression(MObject& object, MStatus* ReturnStatus = 0);
    MFnExpression(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnExpression();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(const MString& expression, const MObject& object = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MString expression(MStatus* ReturnStatus = 0);
    MStatus setExpression(const MString& expression);
    MStatus getDefaultObject(MObject& object);
    MStatus setDefaultObject(MObject& object);
    bool isAnimated(MStatus* ReturnStatus = 0);
    MStatus setAnimated(bool value = false);
    MStatus evaluate(MDoubleArray& result);
    UnitConversion unitConversion(MStatus* ReturnStatus = 0) const;
    MStatus setUnitConversion(UnitConversion conversion);
    MStatus getExpression(MString& expression);
};

// A container node: its published names and plugs, its members and subcontainers, its parent and root transform.
class MFnContainerNode : public MFnDependencyNode {
public:
    enum MPublishNodeType { kParentAnchor, kChildAnchor, kGeneric };

    MFnContainerNode();
    MFnContainerNode(MObject& object, MStatus* ReturnStatus = 0);
    MFnContainerNode(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnContainerNode();
    virtual MFn::Type type() const;
    static const char* className();

    MStatus getPublishedPlugs(MPlugArray& publishedPlugs, MStringArray& publishedNames) const;
    MStatus getPublishedNames(MStringArray& publishedNames, bool unboundOnly) const;
    MStatus getMembers(MObjectArray& members) const;
    MStatus getSubcontainers(MObjectArray& members) const;
    MStatus getParentContainer(MObject& parent) const;
    MStatus getRootTransform(MObject& root) const;
    MStatus getPublishedNodes(MPublishNodeType type, MStringArray& publishedNames, MObjectArray& nodes) const;
    MStatus clear();
    MStatus makeCurrent(bool isCurrent = true);
    bool isCurrent(MStatus* status = 0);
    static MObject getCurrentAsMObject();

    // The kit's own: makes a container and gives it members and published names the queries return.
    MObject create(const MString& name, MStatus* status = 0);
    void azAddMember(const MObject& member);
    void azPublishName(const MString& name, const MPlug& plug = MPlug());
    void azSetParentContainer(const MObject& parent);
    void azSetRootTransform(const MObject& root);
};

// The common light values: colour, intensity, shadows and the three shading contributions.
class MFnLight : public MFnDagNode {
public:
    MFnLight();
    MFnLight(MObject& o, MStatus* status = 0);
    MFnLight(const MObject& o, MStatus* status = 0);
    MFnLight(const MDagPath& path, MStatus* status = 0);
    virtual ~MFnLight();
    virtual MFn::Type type() const;
    MColor color(MStatus* status = 0) const;
    MStatus setColor(const MColor& col);
    float intensity(MStatus* status = 0) const;
    MStatus setIntensity(const float& intensity);
    bool useRayTraceShadows(MStatus* status = 0) const;
    MStatus setUseRayTraceShadows(const bool& use);
    MColor shadowColor(MStatus* status = 0) const;
    MStatus setShadowColor(const MColor& color);
    double centerOfIllumination(MStatus* status = 0) const;
    MStatus setCenterOfIllumination(const double& distance);
    short numShadowSamples(MStatus* status = 0) const;
    MStatus setNumShadowSamples(const short& samples);
    short rayDepthLimit(MStatus* status = 0) const;
    MStatus setRayDepthLimit(const short& limit);
    MColor opticalFXvisibility(MStatus* status = 0) const;
    MStatus setOpticalFXvisibility(const MColor& visibility);
    MColor lightIntensity(MStatus* status = 0) const;
    MFloatVector lightDirection(int instance, MSpace::Space space = MSpace::kWorld, MStatus* status = 0) const;
    MFloatVector lightDirection(MStatus* status = 0) const;
    bool lightAmbient(MStatus* status = 0) const;
    bool lightDiffuse(MStatus* status = 0) const;
    bool lightSpecular(MStatus* status = 0) const;
    static const char* className() { return "MFnLight"; }
};

class MFnNonAmbientLight : public MFnLight {
public:
    MFnNonAmbientLight();
    MFnNonAmbientLight(const MObject& o, MStatus* status = 0);
    MFnNonAmbientLight(const MDagPath& path, MStatus* status = 0);
    virtual ~MFnNonAmbientLight();
    virtual MFn::Type type() const;
    short decayRate(MStatus* status = 0) const;
    MStatus setDecayRate(const short& rate);
    static const char* className() { return "MFnNonAmbientLight"; }
};

class MFnNonExtendedLight : public MFnNonAmbientLight {
public:
    MFnNonExtendedLight();
    MFnNonExtendedLight(MObject& o, MStatus* status = 0);
    MFnNonExtendedLight(const MObject& o, MStatus* status = 0);
    MFnNonExtendedLight(const MDagPath& path, MStatus* status = 0);
    virtual ~MFnNonExtendedLight();
    virtual MFn::Type type() const;
    float shadowRadius(MStatus* status = 0) const;
    MStatus setShadowRadius(const float& radius);
    bool castSoftShadows(MStatus* status = 0) const;
    MStatus setCastSoftShadows(const bool& cast);
    bool useDepthMapShadows(MStatus* status = 0) const;
    MStatus setUseDepthMapShadows(const bool& use);
    short depthMapFilterSize(MStatus* status = 0) const;
    MStatus setDepthMapFilterSize(const short& size);
    short depthMapResolution(MStatus* status = 0) const;
    MStatus setDepthMapResolution(const short& resolution);
    float depthMapBias(MStatus* status = 0) const;
    MStatus setDepthMapBias(const float& bias);
    bool useDepthMapAutoFocus(MStatus* status = 0) const;
    MStatus setUseDepthMapAutoFocus(const bool& use);
    float depthMapWidthFocus(MStatus* status = 0) const;
    MStatus setDepthMapWidthFocus(const float& width);
    float depthMapFocus(MStatus* status = 0) const;
    MStatus setDepthMapFocus(const float& focus);
    static const char* className() { return "MFnNonExtendedLight"; }
};

class MFnPointLight : public MFnNonExtendedLight {
public:
    MFnPointLight();
    MFnPointLight(const MObject& o, MStatus* status = 0);
    MFnPointLight(const MDagPath& path, MStatus* status = 0);
    virtual ~MFnPointLight();
    virtual MFn::Type type() const;
    MObject create(bool UIvisible = true, MStatus* status = 0);
    MObject create(const MObject& parent, bool UIvisible = true, bool wantTransform = false, MStatus* status = 0);
    MObject create(const MObject& parent, bool UIvisible = true, MStatus* status = 0);
    static const char* className() { return "MFnPointLight"; }
};

// A spot light: its cone, penumbra and drop-off, the four barn doors and the three decay regions.
class MFnSpotLight : public MFnNonExtendedLight {
public:
    enum MBarnDoor { kLeft, kRight, kTop, kBottom };
    enum MDecayRegion { kFirst, kSecond, kThird };
    MFnSpotLight();
    MFnSpotLight(MObject& object, MStatus* status = 0);
    MFnSpotLight(const MObject& object, MStatus* status = 0);
    MFnSpotLight(const MDagPath& object, MStatus* status = 0);
    virtual ~MFnSpotLight();
    virtual MFn::Type type() const;
    MObject create(bool UIvisible = true, MStatus* status = 0);
    MObject create(const MObject& parent, bool UIvisible = true, bool wantTransform = false, MStatus* status = 0);
    MObject create(const MObject& parent, bool UIvisible = true, MStatus* status = 0);
    double coneAngle(MStatus* status = 0) const;
    MStatus setConeAngle(const double& angle);
    double penumbraAngle(MStatus* status = 0) const;
    MStatus setPenumbraAngle(const double& angle);
    double dropOff(MStatus* status = 0) const;
    MStatus setDropOff(const double& dropOff);
    bool barnDoors(MStatus* status = 0) const;
    MStatus setBarnDoors(const bool& barnDoors);
    double barnDoorAngle(MBarnDoor whichDoor, MStatus* status = 0) const;
    MStatus setBarnDoorAngle(MBarnDoor whichDoor, const double& angle);
    bool useDecayRegions(MStatus* status = 0) const;
    MStatus setUseDecayRegions(const bool& useDecayRegions);
    float startDistance(MDecayRegion whichRegion, MStatus* status = 0) const;
    MStatus setStartDistance(MDecayRegion whichRegion, const float& distance);
    float endDistance(MDecayRegion whichRegion, MStatus* status = 0) const;
    MStatus setEndDistance(MDecayRegion whichRegion, const float& distance);
    static const char* className() { return "MFnSpotLight"; }
};

// A light inside a box, sphere, cylinder or cone, with the direction its light travels and the ramps that shape it.
class MFnVolumeLight : public MFnPointLight {
public:
    enum Axis { kXaxis, kYaxis, kZaxis };
    enum MLightShape { kBoxVolume, kSphereVolume, kCylinderVolume, kConeVolume };
    enum MLightDirection { kOutward, kInward, kDownAxis };

    MFnVolumeLight();
    MFnVolumeLight(MObject& object, MStatus* status = 0);
    MFnVolumeLight(const MDagPath& object, MStatus* ret = 0);
    MFnVolumeLight(const MObject& object, MStatus* ret = 0);
    virtual ~MFnVolumeLight();
    virtual MFn::Type type() const;
    MObject create(bool UIvisible = true, MStatus* status = 0);
    MObject create(const MObject& parent, bool UIvisible = true, bool wantTransform = false, MStatus* status = 0);
    MObject create(const MObject& parent, bool UIvisible = true, MStatus* status = 0);
    MLightShape lightShape(MStatus* status = 0) const;
    MStatus setLightShape(const MLightShape& lightShape);
    MLightDirection volumeLightDirection(MStatus* status = 0) const;
    MStatus setVolumeLightDirection(const MLightDirection& direction);
    MStatus setFaceAxis(const Axis axis);
    float arc(MStatus* status = 0) const;
    MStatus setArc(const float& arc);
    float coneEndRadius(MStatus* status = 0) const;
    MStatus setConeEndRadius(const float& radius);
    bool emitAmbient(MStatus* status = 0) const;
    MStatus setEmitAmbient(const bool& emit);
    MRampAttribute colorRamp(MStatus* status = 0) const;
    MRampAttribute penumbraRamp(MStatus* status = 0) const;
    float shadowAngle(MStatus* status = 0) const;
    MStatus setShadowAngle(const float& angle);
    static const char* className();
};

class MFnTransform : public MFnDagNode {
public:
    enum LimitType { kScaleMinX, kScaleMaxX, kScaleMinY, kScaleMaxY, kScaleMinZ, kScaleMaxZ, kShearMinXY, kShearMaxXY,
                     kShearMinXZ, kShearMaxXZ, kShearMinYZ, kShearMaxYZ, kRotateMinX, kRotateMaxX, kRotateMinY,
                     kRotateMaxY, kRotateMinZ, kRotateMaxZ, kTranslateMinX, kTranslateMaxX, kTranslateMinY,
                     kTranslateMaxY, kTranslateMinZ, kTranslateMaxZ };
    MFnTransform();
    MFnTransform(const MObject& o, MStatus* status = 0);
    MFnTransform(const MDagPath& path, MStatus* status = 0);
    virtual ~MFnTransform();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnTransform"; }
    MObject create(const MObject& parent = MObject::kNullObj, MStatus* status = 0);
    MTransformationMatrix transformation(MStatus* status = 0) const;
    MStatus set(const MTransformationMatrix& m);
    MVector getTranslation(MSpace::Space space, MStatus* status = 0) const;
    MVector translation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setTranslation(const MVector& v, MSpace::Space space);
    MStatus translateBy(const MVector& v, MSpace::Space space);
    MStatus getRotation(MQuaternion& q, MSpace::Space space = MSpace::kTransform) const;
    MStatus getRotation(MEulerRotation& e) const;
    MStatus getRotation(double r[3], MTransformationMatrix::RotationOrder& order) const;
    MStatus setRotation(const MQuaternion& q, MSpace::Space space = MSpace::kTransform);
    MStatus setRotation(const MEulerRotation& e);
    MStatus setRotation(const double r[3], MTransformationMatrix::RotationOrder order);
    MStatus rotateBy(const MQuaternion& q, MSpace::Space space = MSpace::kTransform);
    MStatus rotateBy(const MEulerRotation& e, MSpace::Space space = MSpace::kTransform);
    MStatus getRotationQuaternion(double& x, double& y, double& z, double& w, MSpace::Space space = MSpace::kTransform) const;
    MStatus setRotationQuaternion(double x, double y, double z, double w, MSpace::Space space = MSpace::kTransform);
    MTransformationMatrix::RotationOrder rotationOrder(MStatus* status = 0) const;
    MStatus setRotationOrder(MTransformationMatrix::RotationOrder order, bool reorder);
    MStatus getScale(double s[3]) const;
    MStatus setScale(const double s[3]);
    MStatus scaleBy(const double s[3]);
    MStatus getShear(double s[3]) const;
    MStatus setShear(const double s[3]);
    MPoint scalePivot(MSpace::Space space, MStatus* status = 0) const;
    MStatus setScalePivot(const MPoint& p, MSpace::Space space, bool balance = true);
    MVector scalePivotTranslation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setScalePivotTranslation(const MVector& v, MSpace::Space space);
    MStatus shearBy(const double shear[3]);
    MPoint rotatePivot(MSpace::Space space, MStatus* status = 0) const;
    MStatus setRotatePivot(const MPoint& p, MSpace::Space space, bool balance = true);
    MVector rotatePivotTranslation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setRotatePivotTranslation(const MVector& v, MSpace::Space space);
    MStatus rotateByQuaternion(double x, double y, double z, double w, MSpace::Space space = MSpace::kTransform);
    MStatus rotateBy(const double rotation[3], MTransformationMatrix::RotationOrder order,
                     MSpace::Space space = MSpace::kTransform);
    MTransformationMatrix restPosition(MStatus* status) const;
    MStatus setRestPosition(const MTransformationMatrix& matrix);
    MStatus clearRestPosition();
    MStatus resetTransformation(const MMatrix& m);
    bool isLimited(LimitType type, MStatus* status = 0) const;
    double limitValue(LimitType type, MStatus* status = 0) const;
    MStatus setLimit(LimitType type, double value);
    MStatus enableLimit(LimitType type, bool flag);
    MQuaternion rotateOrientation(MSpace::Space space, MStatus* status = 0) const;
    MStatus setRotateOrientation(const MQuaternion& q, MSpace::Space space, bool balance = true);
    MStatus resetFromRestPosition();
};

// A joint: a transform with an orientation (jointOrient) between its rotation and its parent.
class MFnIkJoint : public MFnTransform {
public:
    MFnIkJoint();
    MFnIkJoint(const MObject& o, MStatus* status = 0);
    MFnIkJoint(const MDagPath& path, MStatus* status = 0);
    virtual MFn::Type type() const;
    MStatus getOrientation(MEulerRotation& rotation) const;
    MStatus getOrientation(MQuaternion& quaternion) const;
    MStatus setOrientation(const MEulerRotation& rotation);
    MStatus setOrientation(const MQuaternion& quaternion);
    MStatus getScaleOrientation(MQuaternion& quaternion) const;
    MStatus getSegmentScale(double scale[3]) const;
};

#endif
