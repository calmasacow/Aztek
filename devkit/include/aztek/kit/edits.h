// Aztek plug-in kit: edits recorded for references and assemblies.
#pragma once
#include "scene.h"

// Data a plug-in attaches to one edit. A derived class supplies the two comparisons; the base forwards to them.
class MPxEditData {
public:
    MPxEditData();
    virtual ~MPxEditData();
    bool isEqual(const MPxEditData* other) const;
    bool isLessThan(const MPxEditData* other) const;
    static const char* className();

protected:
    virtual bool performIsEqual(const MPxEditData* other) const = 0;
    virtual bool performIsLessThan(const MPxEditData* other) const = 0;

public:
    void* _dataValue;
    char* _dataStringValue;
};

// The state Maya stores for one edit. Derived edit classes fill in the parts they expose.
class MEdit {
public:
    enum EditType {
        kNullEdit,
        kSetAttrEdit,
        kConnectDisconnectEdit,
        kAddRemoveAttrEdit,
        kParentEdit,
        kFcurveEdit
    };

    virtual ~MEdit();
    MEdit(const MEdit& other);
    MEdit& operator=(const MEdit& other);
    virtual EditType editType(MStatus* ReturnStatus = 0) const;
    MString getString(MStatus* ReturnStatus = 0) const;
    bool isApplied(MStatus* ReturnStatus = 0) const;
    bool isFailed(MStatus* ReturnStatus = 0) const;
    bool isTopLevel(MStatus* ReturnStatus = 0) const;
    MStatus setApplied(bool isApplied);
    MStatus setFailed(bool failed);
    bool hasEditData() const;
    bool matches(const MPxEditData* editData) const;
    static const char* className();

protected:
    MEdit(const void* edit, int editType);
    explicit MEdit(EditType type);
    void azSetString(const MString& text);
    void azSetTopLevel(bool topLevel);
    void azSetEditData(const MPxEditData* editData);

private:
    void* state_;
    friend class MItEdits;
};

// A parenting edit on a referenced or assembled DAG node: the child, its new parent, and both names.
class MParentingEdit : public MEdit {
public:
    ~MParentingEdit() override;
    MObject parentedObject(MStatus* ReturnStatus = 0) const;
    MObject parent(MStatus* ReturnStatus = 0) const;
    MString parentedObjectName(MStatus* ReturnStatus = 0) const;
    MString parentName(MStatus* ReturnStatus = 0) const;
    EditType editType(MStatus* ReturnStatus = 0) const override;
    static const char* className();

    // The kit's own: makes an edit the iterator would otherwise hand over.
    MParentingEdit(const MObject& child, const MObject& parent, const MString& childName, const MString& parentName);

private:
    MParentingEdit(const void* edit, int editType);
    MObject child_;
    MObject parent_;
    MString childName_;
    MString parentName_;
};

// An attribute addition or removal on a referenced or assembled node.
class MAddRemoveAttrEdit : public MEdit {
public:
    ~MAddRemoveAttrEdit() override;

    MObject node(MStatus* ReturnStatus = 0) const;
    MString attributeName(MStatus* ReturnStatus = 0) const;
    MString nodeName(MStatus* ReturnStatus = 0) const;
    bool isAttributeAdded() const;
    EditType editType(MStatus* ReturnStatus = 0) const override;
    static const char* className();

    // The kit's own: makes an edit the iterator would otherwise hand over.
    MAddRemoveAttrEdit(const MObject& node, const MString& attributeName, bool isAttributeAdded);

private:
    MAddRemoveAttrEdit(const void* edit, int editType, bool isAdd);
    MObject node_;
    MString attributeName_;
    bool added_;
};

// A connection or disconnection edit between two plugs.
class MConnectDisconnectAttrEdit : public MEdit {
public:
    ~MConnectDisconnectAttrEdit() override;

    MPlug srcPlug(MStatus* ReturnStatus = 0) const;
    MPlug dstPlug(MStatus* ReturnStatus = 0) const;
    MString srcPlugName(MStatus* ReturnStatus = 0) const;
    MString dstPlugName(MStatus* ReturnStatus = 0) const;
    bool isConnection() const;
    EditType editType(MStatus* ReturnStatus = 0) const override;
    static const char* className();

    // The kit's own: makes an edit the iterator would otherwise hand over.
    MConnectDisconnectAttrEdit(const MPlug& srcPlug, const MPlug& dstPlug, bool isConnection);

private:
    MConnectDisconnectAttrEdit(const void* edit, int editType, bool isConnect);
    MPlug srcPlug_;
    MPlug dstPlug_;
    bool connection_;
};

// An edit to an animation curve in a referenced or assembled file.
class MFcurveEdit : public MEdit {
public:
    MObject fcurve(MStatus* ReturnStatus = 0) const;
    MString fcurveName(MStatus* ReturnStatus = 0) const;
    EditType editType(MStatus* ReturnStatus = 0) const override;
    static const char* className();

    // The kit's own: makes an edit the iterator would otherwise hand over.
    MFcurveEdit(const MObject& fcurve);

private:
    MFcurveEdit(const void* edit, bool loaded);
    MObject fcurve_;
};

// An attribute-value edit on a referenced or assembled plug.
class MSetAttrEdit : public MEdit {
public:
    ~MSetAttrEdit() override;
    MPlug plug(MStatus* ReturnStatus = 0) const;
    MString plugName(MStatus* ReturnStatus = 0) const;
    EditType editType(MStatus* ReturnStatus = 0) const override;
    static const char* className();

    // The kit's own: makes an edit the iterator would otherwise hand over.
    MSetAttrEdit(const MPlug& plug);

private:
    MSetAttrEdit(const void* edit, int editType);
    MPlug plug_;
};

// An iterator over the edits recorded for a reference or assembly, forward or reverse, successful or all.
class MItEdits {
public:
    enum EditStatus { SUCCESSFUL_EDITS, ALL_EDITS };
    enum Direction { kForward, kReverse };

    MItEdits(MObject& editsOwner, const MObject& targetNode = MObject::kNullObj, EditStatus editStatus = ALL_EDITS,
             Direction direction = kForward, MStatus* ReturnStatus = 0);
    MItEdits(MObject& editsOwner, const MString& targetNodeName, EditStatus editStatus = ALL_EDITS,
             Direction direction = kForward, MStatus* ReturnStatus = 0);
    virtual ~MItEdits();
    MStatus reset();
    MStatus next();
    bool isDone(MStatus* ReturnStatus = 0);
    bool isReverse(MStatus* ReturnStatus = 0) const;
    MString currentEditString(MStatus* ReturnStatus = 0) const;
    MEdit::EditType currentEditType(MStatus* ReturnStatus = 0) const;
    bool removeCurrentEdit(MStatus* ReturnStatus = 0);
    MEdit edit(MStatus* ReturnStatus = 0) const;
    MAddRemoveAttrEdit addRemoveAttrEdit(MStatus* ReturnStatus = 0) const;
    MSetAttrEdit setAttrEdit(MStatus* ReturnStatus = 0) const;
    MParentingEdit parentingEdit(MStatus* ReturnStatus = 0) const;
    MFcurveEdit fcurveEdit(MStatus* ReturnStatus = 0) const;
    MConnectDisconnectAttrEdit connectDisconnectEdit(MStatus* ReturnStatus = 0) const;
    static const char* className() { return "MItEdits"; }

    // The kit's own: records an edit for an owner so the iterator can walk it, and clears an owner's edits.
    static MStatus azAddEdit(const MObject& owner, const MEdit& edit);
    static MStatus azClearEdits(const MObject& owner);

private:
    void azBuild();
    int azCurrent() const;
    MObject owner_;
    MObject target_;
    MString targetName_;
    EditStatus editStatus_;
    Direction direction_;
    std::vector<size_t> order_;
    size_t at_;
    bool valid_;
};
