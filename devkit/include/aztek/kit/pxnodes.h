// Aztek plug-in kit: transforms, constraints, shapes, data and IK solvers of a plug-in's own.
#pragma once
#include "viewport.h"
#include "anim.h"
#include "gpu.h"

class MPxEditData;

// The registry of cache rule filters usable by cacheEvaluator rules.
class MCacheConfigRuleRegistry {
public:
    static MStatus registerFilter(const MString& filterName, MCreateCacheConfigRuleFilterFunction creatorFunction);
    static MStatus unregisterFilter(const MString& filterName);
    static const char* className();
    static void setRegisteringCallableScript();
    static bool registeringCallableScript();

private:
    static bool registeringCallableScript_;
};

// A camera set node: the list of camera layers and their per-layer settings.
class MPxCameraSet : public MPxNode {
public:
    MPxCameraSet();
    ~MPxCameraSet() override;
    MPxNode::Type type() const override;

    static MObject cameraLayer;
    static MObject camera;
    static MObject sceneData;
    static MObject active;
    static MObject order;

    static const char* className();
    MObject thisMObject() const override;
};

// A custom cache rule filter: decides whether an evaluation node matches a caching rule.
class MPxCacheConfigRuleFilter {
public:
    virtual ~MPxCacheConfigRuleFilter();
    virtual void preRulesExecution();
    virtual void postRulesExecution();
    virtual bool isMatch(const MEvaluationNode& evalNode);
};
class MPxAssembly;

// ---------------------------------------------------------------------------------------------------------------------
// Assemblies

// An assembly: a node whose active representation supplies its members. The representation store, activation and
// representation properties are provided by the plug-in; this base supplies the activation flow, namespace, edit and
// lifecycle hooks and the node queries Maya calls.
class MPxAssembly : public MPxNode {
public:
    MPxAssembly();
    ~MPxAssembly() override;
    MPxNode::Type type() const override;

    virtual MString createRepresentation(const MString& input, const MString& type, const MString& representation,
                                         MDagModifier* undoRedo = 0, MStatus* ReturnStatus = 0) = 0;
    virtual bool activate(const MString& representation);
    virtual MString getActive() const = 0;
    virtual bool isActive(const MString& representation) const;
    virtual MStringArray getRepresentations(MStatus* ReturnStatus = 0) const = 0;
    virtual MString getRepType(const MString& representation) const = 0;
    virtual MString getRepLabel(const MString& representation) const = 0;
    virtual MStringArray repTypes() const = 0;
    virtual MStatus deleteRepresentation(const MString& representation) = 0;
    virtual MStatus deleteAllRepresentations() = 0;
    virtual MString getRepNamespace() const;
    virtual void updateRepNamespace(const MString& repNamespace);
    virtual MString setRepName(const MString& representation, const MString& newName, MStatus* ReturnStatus = 0) = 0;
    virtual MStatus setRepLabel(const MString& representation, const MString& label) = 0;

    virtual bool supportsEdits() const;
    virtual bool supportsMemberChanges() const;
    virtual bool canRepApplyEdits(const MString& representation) const;
    virtual bool handlesAddEdits() const;
    virtual MStatus addEdits();
    virtual void beforeSave();
    virtual void postLoad();
    virtual void memberAdded(MObject& member);
    virtual void memberRemoved(MObject& member);

    bool performActivate(const MString& representation);
    bool performInactivate();
    virtual bool activateRep(const MString& representation) = 0;
    virtual bool inactivateRep();
    virtual void postActivateRep(const MString& representation);
    virtual void preApplyEdits();
    virtual void preUnapplyEdits();
    virtual void postApplyEdits();
    virtual void postUnapplyEdits();
    virtual MString getInitialRep(const MObject& assembly, bool& hasInitialRep, MStatus* ReturnStatus = 0) const;

    static const char* className();

    void* getInstancePtr();
    void setInstancePtr(void* ptr);

    bool activating() const;

    MTypeId typeId() const override;
    MString typeName() const override;
    MString name() const override;
    MObject thisMObject() const override;
    MStatus setExistWithoutInConnections(bool flag) override;
    bool existWithoutInConnections(MStatus* ReturnStatus = 0) const override;
    MStatus setExistWithoutOutConnections(bool flag) override;
    bool existWithoutOutConnections(MStatus* ReturnStatus = 0) const override;

    MStatus addSetAttrEdit(const MString& targetAssembly, const MString& plugName, const MString& parameters,
                           MPxEditData* editData = 0);
    MStatus addConnectAttrEdit(const MString& targetAssembly, const MString& srcPlugName, const MString& dstPlugName,
                               MPxEditData* editData = 0);
    MStatus addDisconnectAttrEdit(const MString& targetAssembly, const MString& srcPlugName,
                                  const MString& dstPlugName, MPxEditData* editData = 0);
    MStatus addDeleteAttrEdit(const MString& targetAssembly, const MString& nodeName, const MString& attributeName,
                              MPxEditData* editData = 0);
    MStatus addAddAttrEdit(const MString& targetAssembly, const MString& nodeName, const MString& longAttributeName,
                           const MString& shortAttributeName, const MString& parameters, MPxEditData* editData = 0);
    MStatus addParentEdit(const MString& targetAssembly, const MString& childNodeName, const MString& parentNodeName,
                          const MString& parameters, MPxEditData* editData = 0);

protected:
    MDataBlock forceCache();
    MStatus setDoNotWrite(bool flag);
    bool doNotWrite(MStatus* ReturnStatus = 0) const;
    void setMPSafe(bool flag);
    virtual MString getInitialRep(const MObject& assembly, MStatus* ReturnStatus = 0) const;

private:
    std::string azRepNamespace_;
    bool azRepNamespaceSet_;
    bool azActivating_;
    bool azDoNotWrite_;
    void* azInstancePtr_;
};

// ---------------------------------------------------------------------------------------------------------------------
// Transforms

// What a plug-in's transform makes its matrix from. asMatrix puts the parts together as the reference does:
// [Sp]^-1 [S] [Sh] [Sp] [St] [Rp]^-1 [Ra] [R] [Rp] [Rt] [T], points as rows.
class MPxTransformationMatrix {
public:
    enum RotationOrder { kInvalid, kXYZ, kYZX, kZXY, kXZY, kYXZ, kZYX, kLast };
    MPxTransformationMatrix();
    MPxTransformationMatrix(const MMatrix& m);
    MPxTransformationMatrix(const MTransformationMatrix& m);
    MPxTransformationMatrix(const MPxTransformationMatrix& other);
    virtual ~MPxTransformationMatrix();
    MPxTransformationMatrix& operator=(const MPxTransformationMatrix& other);
    MPxTransformationMatrix& operator=(const MMatrix& m);
    MPxTransformationMatrix& operator=(const MTransformationMatrix& m);
    virtual void copyValues(MPxTransformationMatrix* other);
    virtual MTypeId typeId() const;
    bool operator==(const MPxTransformationMatrix& other) const;
    bool operator!=(const MPxTransformationMatrix& other) const;
    bool operator==(const MTransformationMatrix& other) const;
    bool operator!=(const MTransformationMatrix& other) const;
    bool operator==(const MMatrix& other) const;
    bool operator!=(const MMatrix& other) const;
    virtual bool isEquivalent(const MPxTransformationMatrix& other, double tolerance = 1e-10) const;
    virtual bool isEquivalent(const MTransformationMatrix& other, double tolerance = 1e-10) const;
    virtual bool isEquivalent(const MMatrix& other, double tolerance = 1e-10) const;
    virtual MPxTransformationMatrix reverse() const;
    virtual MPxTransformationMatrix& transformBy(const MTransformationMatrix& xform);
    virtual MMatrix asMatrix() const;
    virtual MMatrix asMatrix(double percent) const;
    virtual MMatrix asMatrixInverse() const;
    virtual MMatrix asScaleMatrix() const;
    virtual MMatrix asScaleMatrixInverse() const;
    virtual MMatrix asRotateMatrix() const;
    virtual MMatrix asRotateMatrixInverse() const;
    // The matrix part-way to another one; rot decides whether the rotation is blended too.
    virtual MMatrix asInterpolationMatrix(const MTransformationMatrix& toM, double percent, bool rot, int direction = 0) const;
    virtual MStatus decomposeMatrix(const MMatrix& m);
    virtual MVector translation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus translateTo(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus translateBy(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MQuaternion rotation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MEulerRotation eulerRotation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus rotateTo(const MQuaternion& q, MSpace::Space space = MSpace::kTransform);
    virtual MStatus rotateTo(const MEulerRotation& e, MSpace::Space space = MSpace::kTransform);
    virtual MStatus rotateBy(const MQuaternion& q, MSpace::Space space = MSpace::kTransform);
    virtual MStatus rotateBy(const MEulerRotation& e, MSpace::Space space = MSpace::kTransform);
    virtual MTransformationMatrix::RotationOrder rotationOrder(MStatus* status = 0) const;
    virtual MStatus setRotationOrder(MTransformationMatrix::RotationOrder order, bool preserve = true);
    virtual MVector scale(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus scaleTo(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus scaleBy(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MVector shear(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus shearTo(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus shearBy(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MPoint scalePivot(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus setScalePivot(const MPoint& p, MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MVector scalePivotTranslation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus setScalePivotTranslation(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MPoint rotatePivot(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus setRotatePivot(const MPoint& p, MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MVector rotatePivotTranslation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MStatus setRotatePivotTranslation(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MQuaternion rotateOrientation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MEulerRotation eulerRotateOrientation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0) const;
    virtual MQuaternion preRotation() const;
    virtual MStatus setRotateOrientation(const MQuaternion& q, MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MStatus setRotateOrientation(const MEulerRotation& e, MSpace::Space space = MSpace::kTransform, bool balance = true);
    // Removes the shear from the transformation, in place or as a matrix.
    virtual MStatus unSquishIt();
    virtual MMatrix unSquishMatrix() const;
    MTransformationMatrix asTransformationMatrix() const;
    static MPxTransformationMatrix* creator();
    static MTypeId baseTransformationMatrixId;
    static const MPxTransformationMatrix identity;
    static MEulerRotation::RotationOrder convertTransformationRotationOrder(MTransformationMatrix::RotationOrder order, MStatus* status = 0);
    static MTransformationMatrix::RotationOrder convertEulerRotationOrder(MEulerRotation::RotationOrder order, MStatus* status = 0);
    static MEulerRotation::RotationOrder convertRotationOrder(RotationOrder order, MStatus* status = 0);
    static RotationOrder convertRotationOrder(MEulerRotation::RotationOrder order, MStatus* status = 0);

protected:
    MVector translationValue;
    MVector scaleValue;
    MEulerRotation rotationValue;
    MQuaternion rotateOrientationValue;
    MVector shearValue;
    MPoint scalePivotValue;
    MVector scalePivotTranslationValue;
    MPoint rotatePivotValue;
    MVector rotatePivotTranslationValue;
};

// A transformation matrix that carries a separate pre-rotation.
class MPxTransformationMatrixPreRotation : public MPxTransformationMatrix {
public:
    MPxTransformationMatrixPreRotation();
    MPxTransformationMatrixPreRotation(const MTransformationMatrix& xform);
    MPxTransformationMatrixPreRotation(const MPxTransformationMatrixPreRotation& other);
    MPxTransformationMatrixPreRotation(const MMatrix& matrix);
    ~MPxTransformationMatrixPreRotation() override;
    virtual MQuaternion preRotation() const;

private:
    MQuaternion preRotation_;
};

class MPxTransform : public MPxNode {
public:
    MPxTransform();
    MPxTransform(MPxTransformationMatrix* tm);
    virtual ~MPxTransform();
    virtual Type type() const;
    virtual void postConstructor();
    virtual MPxTransformationMatrix* createTransformationMatrix();
    virtual bool isBounded() const;
    virtual MBoundingBox boundingBox() const;
    virtual bool treatAsTransform() const;
    // The matrix from the data block: by default the transform's channels into the transformation matrix.
    virtual MStatus computeLocalTransformation(MPxTransformationMatrix* xform, MDataBlock& block);
    virtual MStatus compute(const MPlug& plug, MDataBlock& data);
    // Taken and not called: channels set here are not offered to the plug-in first.
    virtual MStatus validateAndSetValue(const MPlug& plug, const MDataHandle& handle);
    virtual MMatrix getMatrix(MStatus* status = 0);
    virtual MMatrix getMatrixInverse(MStatus* status = 0);
    virtual void resetTransformation(const MMatrix& m);
    virtual void resetTransformation(MPxTransformationMatrix* xform);
    MPxTransformationMatrix* transformationMatrixPtr() const;
    const MPxTransformationMatrix& transformationMatrix() const;
    virtual MStatus updateMatrixAttrs();
    virtual MStatus updateMatrixAttrs(MObject& attr);
    static void mustCallValidateAndSet(MObject& attr);
    static MStatus setNonAffineMatricesEnabled(bool enabled);
    static bool isNonAffineMatricesEnabled(MStatus* status);
    void copyInternalData(MPxNode* other) override;

    // The transform operations the proxy's transformation matrix holds, through the proxy.
    virtual MVector getTranslation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MStatus translateTo(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus translateBy(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MQuaternion getRotation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MEulerRotation getEulerRotation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MStatus rotateTo(const MQuaternion& q, MSpace::Space space = MSpace::kTransform);
    virtual MStatus rotateBy(const MQuaternion& q, MSpace::Space space = MSpace::kTransform);
    virtual MStatus rotateTo(const MEulerRotation& e, MSpace::Space space = MSpace::kTransform);
    virtual MStatus rotateBy(const MEulerRotation& e, MSpace::Space space = MSpace::kTransform);
    virtual MVector getScale(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MStatus scaleTo(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus scaleBy(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MVector getShear(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MStatus shearTo(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus shearBy(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MPoint getScalePivot(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MPoint getRotatePivot(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MVector getScalePivotTranslation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MVector getRotatePivotTranslation(MSpace::Space space = MSpace::kTransform, MStatus* status = 0);
    virtual MStatus setScalePivot(const MPoint& p, MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MStatus setScalePivotTranslation(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MStatus setRotatePivot(const MPoint& p, MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MStatus setRotatePivotTranslation(const MVector& v, MSpace::Space space = MSpace::kTransform);
    virtual MTransformationMatrix::RotationOrder getRotationOrder();
    virtual MStatus setRotationOrder(MTransformationMatrix::RotationOrder ro, bool reorder = true);
    virtual MQuaternion getRotateOrientation(MSpace::Space apiSpace = MSpace::kTransform, MStatus* status = 0);
    virtual MStatus setRotateOrientation(const MQuaternion& q, MSpace::Space apiSpace = MSpace::kTransform,
                                         bool balance = true);
    virtual MQuaternion getPreRotation() const;
    static const char* className() { return "MPxTransform"; }
    // Limits are kept on the proxy; a translate, scale, shear or rotate that would pass one is held at it.
    virtual MStatus clearLimits();
    bool isLimited(MFnTransform::LimitType type, MStatus* status = 0) const;
    double limitValue(MFnTransform::LimitType type, MStatus* status = 0) const;
    MStatus setLimit(MFnTransform::LimitType type, double value);
    MStatus enableLimit(MFnTransform::LimitType type, bool flag);

    MPxTransformationMatrix* baseTransformationMatrix;

protected:
    virtual MVector applyTranslationLimits(const MVector& value, MDataBlock& block, MStatus* status = 0);
    virtual MVector applyTranslationLocks(const MVector& toTest, const MVector& saved, MStatus* status = 0);
    virtual MEulerRotation applyRotationLimits(const MEulerRotation& value, MDataBlock& block, MStatus* status = 0);
    virtual MEulerRotation applyRotationLocks(const MEulerRotation& toTest, const MEulerRotation& saved, MStatus* status = 0);
    virtual MVector applyScaleLimits(const MVector& value, MDataBlock& block, MStatus* status = 0);
    virtual MVector applyScaleLocks(const MVector& toTest, const MVector& saved, MStatus* status = 0);
    virtual MVector applyShearLocks(const MVector& toTest, const MVector& saved, MStatus* status = 0);
    virtual MEulerRotation applyRotateOrientationLocks(const MEulerRotation& toTest, const MEulerRotation& saved,
                                                       MStatus* status = 0);
    virtual MVector applyScaleLocksPivot(const MPoint& toTest, const MPoint& saved, MStatus* status = 0);
    virtual MVector applyRotatePivotLocks(const MPoint& toTest, const MPoint& saved, MStatus* status = 0);
    virtual MVector applyScaleLocksPivotTranslate(const MVector& toTest, const MVector& saved, MStatus* status = 0);
    virtual MVector applyRotatePivotLocksTranslate(const MVector& toTest, const MVector& saved, MStatus* status = 0);
    MStatus dirtyMatrix();
    MStatus dirtyTranslation(const MVector& value);
    MStatus dirtyRotation(const MEulerRotation& value);
    MStatus dirtyScale(const MVector& value);
    MStatus dirtyShear(const MVector& value);
    MStatus dirtyRotateOrientation(const MEulerRotation& value);
    MStatus dirtyScalePivot(const MPoint& value);
    MStatus dirtyRotatePivot(const MPoint& value);
    MStatus dirtyScalePivotTranslation(const MVector& value);
    MStatus dirtyRotatePivotTranslation(const MVector& value);
    virtual MStatus checkAndSetTranslation(MDataBlock& block, const MPlug& plug, const MVector& value,
                                           MSpace::Space space = MSpace::kTransform);
    virtual MStatus checkAndSetRotation(MDataBlock& block, const MPlug& plug, const MEulerRotation& value,
                                        MSpace::Space space = MSpace::kTransform);
    virtual MStatus checkAndSetScale(MDataBlock& block, const MPlug& plug, const MVector& value,
                                     MSpace::Space space = MSpace::kTransform);
    virtual MStatus checkAndSetShear(MDataBlock& block, const MPlug& plug, const MVector& value,
                                     MSpace::Space space = MSpace::kTransform);
    virtual MStatus checkAndSetRotateOrientation(MDataBlock& block, const MPlug& plug, const MEulerRotation& value,
                                                 MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MStatus checkAndSetRotatePivot(MDataBlock& block, const MPlug& plug, const MPoint& value,
                                           MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MStatus checkAndSetRotatePivotTranslation(MDataBlock& block, const MPlug& plug, const MVector& value,
                                                      MSpace::Space space = MSpace::kTransform);
    virtual MStatus checkAndSetScalePivot(MDataBlock& block, const MPlug& plug, const MPoint& value,
                                          MSpace::Space space = MSpace::kTransform, bool balance = true);
    virtual MStatus checkAndSetScalePivotTranslation(MDataBlock& block, const MPlug& plug, const MVector& value,
                                                     MSpace::Space space = MSpace::kTransform);

public:
    MStatus _dirtyMatrix() { return dirtyMatrix(); }
    MStatus _dirtyTranslation(const MVector& v) { return dirtyTranslation(v); }
    MStatus _dirtyRotation(const MEulerRotation& e) { return dirtyRotation(e); }
    MStatus _dirtyScale(const MVector& v) { return dirtyScale(v); }
    MStatus _dirtyShear(const MVector& v) { return dirtyShear(v); }
    MStatus _dirtyRotateOrientation(const MEulerRotation& e) { return dirtyRotateOrientation(e); }
    MStatus _dirtyScalePivot(const MPoint& p) { return dirtyScalePivot(p); }
    MStatus _dirtyRotatePivot(const MPoint& p) { return dirtyRotatePivot(p); }
    MStatus _dirtyScalePivotTranslation(const MVector& v) { return dirtyScalePivotTranslation(v); }
    MStatus _dirtyRotatePivotTranslation(const MVector& v) { return dirtyRotatePivotTranslation(v); }

    static MObject nodeBoundingBox;
    static MObject translate, translateX, translateY, translateZ;
    static MObject rotate, rotateX, rotateY, rotateZ;
    static MObject rotateOrder;
    static MObject scale, scaleX, scaleY, scaleZ;
    static MObject shear, shearXY, shearXZ, shearYZ;
    static MObject rotatePivot, rotatePivotX, rotatePivotY, rotatePivotZ;
    static MObject rotatePivotTranslate, rotatePivotTranslateX, rotatePivotTranslateY, rotatePivotTranslateZ;
    static MObject scalePivot, scalePivotX, scalePivotY, scalePivotZ;
    static MObject scalePivotTranslate, scalePivotTranslateX, scalePivotTranslateY, scalePivotTranslateZ;
    static MObject rotateAxis, rotateAxisX, rotateAxisY, rotateAxisZ;
    static MObject inheritsTransform;
    static MObject displayHandle, displayRotatePivot, displayScalePivot, displayLocalAxis;
    static MObject matrix, inverseMatrix, worldMatrix, worldInverseMatrix, parentMatrix, parentInverseMatrix, xformMatrix;
    static MObject offsetParentMatrix;
    static MObject visibility;
    static MObject nodeBoundingBoxMin, nodeBoundingBoxMinX, nodeBoundingBoxMinY, nodeBoundingBoxMinZ;
    static MObject nodeBoundingBoxMax, nodeBoundingBoxMaxX, nodeBoundingBoxMaxY, nodeBoundingBoxMaxZ;
    static MObject nodeBoundingBoxSize, nodeBoundingBoxSizeX, nodeBoundingBoxSizeY, nodeBoundingBoxSizeZ;
    static MObject center, boundingBoxCenterX, boundingBoxCenterY, boundingBoxCenterZ;
    static MObject intermediateObject, isTemplated, ghosting;
    static MObject instObjGroups, objectGroups, objectGrpCompList, objectGroupId, objectGroupColor;
    static MObject useObjectColor, objectColor;
    static MObject drawOverride, overrideDisplayType, overrideLevelOfDetail, overrideShading, overrideTexturing,
                   overridePlayback, overrideEnabled, overrideVisibility, overrideColor;
    static MObject lodVisibility;
    static MObject renderLayerInfo, renderLayerId, renderLayerRenderable, renderLayerColor;

private:
    MVector azClampTranslation(const MVector& v) const;
    MVector azClampScale(const MVector& v) const;
    MVector azClampShear(const MVector& v) const;
    MEulerRotation azClampRotation(const MEulerRotation& e) const;
    bool limitEnabled_[24];
    double limitValues_[24];
};

// ---------------------------------------------------------------------------------------------------------------------
// Constraints

// A constraint node: in the DAG, under the object it drives. Its compute makes the outputs the command connects.
// A transform that carries a separate pre-rotation.
class MPxTransformPreRotation : public MPxTransform {
public:
    MPxTransformPreRotation();
    MPxTransformPreRotation(const MPxTransformPreRotation& other);
    MPxTransformPreRotation& operator=(const MPxTransformPreRotation& other);
    ~MPxTransformPreRotation() override;
    virtual MQuaternion getPreRotation() const;

    // The kit's own: sets the carried pre-rotation.
    void setPreRotation(const MQuaternion& preRotation);

private:
    MQuaternion preRotation_;
};

class MPxConstraint : public MPxNode {
public:
    enum TargetType { kTargetTypeNone, kTargetTypeTransform, kTargetTypeGeometry };
    MPxConstraint();
    virtual ~MPxConstraint();
    virtual Type type() const;
    virtual MStatus getOutputAttributes(MObjectArray& attributeArray);
    virtual const MObject passiveOutputAttribute() const;
    virtual const MObject weightAttribute() const;
    virtual const MObject targetAttribute() const;
    virtual void getOutputAttributes(MObjectArray& attributeArray) const;
    virtual MTypeId constraintTypeId() const;
    virtual MPxConstraint::TargetType targetType() const;
    static MObject enableRestPosition;
    static MObject lockOutput;
};

// The command that makes a constraint: the last object named (or selected) is driven, the others are its targets. The
// virtual functions name the attributes it connects.
class MPxConstraintCommand : public MPxCommand {
public:
    enum TargetType { kTransform, kGeometryShape };
    MPxConstraintCommand();
    virtual ~MPxConstraintCommand();
    virtual MStatus doIt(const MArgList& args);
    virtual MStatus undoIt();
    virtual MStatus redoIt();
    virtual bool isUndoable() const;
    virtual MStatus appendSyntax();
    virtual MStatus parseArgs(const MArgList& argList);
    virtual MTypeId constraintTypeId() const;
    virtual const MObject& constraintInstancedAttribute() const;
    virtual const MObject& constraintOutputAttribute() const;
    virtual const MObject& constraintTargetInstancedAttribute() const;
    virtual const MObject& constraintTargetAttribute() const;
    virtual const MObject& constraintTargetWeightAttribute() const;
    virtual const MObject& objectAttribute() const;
    virtual TargetType targetType() const;
    virtual MStatus connectTarget(MDagPath& targetPath, int index);
    virtual MStatus connectObjectAndConstraint(MDGModifier& modifier);
    virtual void createdConstraint(MPxConstraint* constraint);
    virtual MStatus setRestPosition(MObject& restPosition);
    virtual bool supportsOffset() const;
    virtual bool hasVectorFlags() const;
    virtual bool hasUpVectorFlags() const;
    virtual MStatus handleNewTargets(MObject& constraint);
    MStatus connectTargetAttribute(MDagPath& targetPath, int index, MObject& targetAttribute, MObject& constraintAttribute, bool targetAttrIsArray = false);
    MStatus connectObjectAttribute(MDagPath& childPath, MObject& objectAttribute, MObject& constraintAttribute, bool objectAttrIsArray = false);
    MStatus connectTargetMatrixAttribute(MDagPath& targetPath, int index, MObject& constraintAttribute);
    MSyntax& syntax();

    // The kit's own.
    MSyntax azSyntax;
    MObject azConstraint;
};

// ---------------------------------------------------------------------------------------------------------------------
// Shapes

// What can be picked: kept for the plug-ins that name it; nothing picks with it yet.
class MSelectionMask {
public:
    enum SelectionType { kSelectHandles, kSelectLocalAxis, kSelectObjectsMask, kSelectNurbsCurves, kSelectNurbsSurfaces, kSelectMeshes, kSelectPointsForGravity, kSelectComponentsMask, kSelectCVs, kSelectMeshVerts, kSelectMeshEdges, kSelectMeshFaces, kSelectVertices, kSelectEdges, kSelectFacets, kSelectJoints, kSelectLocators, kSelectIkHandles, kSelectCurves, kSelectSurfaces, kSelectAll };
    MSelectionMask();
    MSelectionMask(SelectionType type);
    MStatus setMask(SelectionType type);
    MStatus addMask(SelectionType type);
    bool intersects(SelectionType type, MStatus* status = 0) const;
    bool intersects(const MSelectionMask& other, MStatus* status = 0) const;

private:
    unsigned long long bits_;
};
class MDrawRequest {};
class MSelectInfo {};

// A shape whose geometry is the plug-in's. Its bounding box is the plug-in's; nothing draws it yet.
class MPxGeometryIterator;

class MPxSurfaceShape : public MPxNode {
public:
    enum MatchResult { kMatchOk, kMatchNone, kMatchTooMany, kMatchInvalidName, kMatchInvalidAttribute, kMatchInvalidAttributeIndex,
                       kMatchInvalidAttributeRange, kMatchInvalidAttributeDim };
    enum MVertexCachingMode { kNoPointCaching, kSavePoints, kRestorePoints, kUpdatePoints, kTransformOriginalPoints };
    enum MVertexOffsetMode { kNormal, kUTangent, kVTangent, kUVNTriad };
    enum MChildChanged { kObjectChanged, kBoundingBoxChanged };
    MPxSurfaceShape();
    virtual ~MPxSurfaceShape();
    virtual Type type() const;
    static const char* className() { return "MPxSurfaceShape"; }
    virtual bool isBounded() const;
    virtual MBoundingBox boundingBox() const;
    virtual bool evalNodeAffectsDrawDb(const MEvaluationNode& evaluationNode);
    virtual MObject geometryData() const;
    virtual MObject localShapeInAttr() const;
    virtual MObject localShapeOutAttr() const;
    virtual MObject worldShapeOutAttr() const;
    virtual MObject cachedShapeAttr() const;
    virtual bool deleteComponents(const MObjectArray& componentList, MDoubleArray& undoInfo);
    virtual bool undeleteComponents(const MObjectArray& componentList, MDoubleArray& undoInfo);
    virtual void componentToPlugs(MObject& component, MSelectionList& selectionList) const;
    virtual bool match(const MSelectionMask& mask, const MObjectArray& componentList) const;
    virtual MObject createFullVertexGroup() const;
    virtual MObject createFullRenderGroup() const;
    virtual MSelectionMask getShapeSelectionMask() const;
    virtual MSelectionMask getComponentSelectionMask() const;
    virtual bool excludeAsPluginShape() const;
    virtual void transformUsing(const MMatrix& mat, const MObjectArray& componentList);
    virtual void transformUsing(const MMatrix& mat, const MObjectArray& componentList, MVertexCachingMode cachingMode, MPointArray* pointCache);
    virtual void tweakUsing(const MMatrix& mat, const MObjectArray& componentList, MVertexCachingMode cachingMode, MPointArray* pointCache, MArrayDataHandle& handle);
    // The transformation-matrix forms, with an optional space and freeze plane.
    virtual void weightedTransformUsing(const MTransformationMatrix& xform, const MMatrix* space, const MObjectArray& componentList,
                                        MVertexCachingMode cachingMode, MPointArray* pointCache, const MPlane* freezePlane);
    virtual void weightedTweakUsing(const MTransformationMatrix& xform, const MMatrix* space, const MObjectArray& componentList,
                                    MVertexCachingMode cachingMode, MPointArray* pointCache, const MPlane* freezePlane,
                                    MArrayDataHandle& handle);
    virtual bool vertexOffsetDirection(MObject& component, MVectorArray& direction, MVertexOffsetMode mode, bool normalize);
    virtual MObject newControlPointComponent() const;
    virtual MatchResult matchComponent(const MSelectionList& item, const MAttributeSpecArray& spec, MSelectionList& list);
    virtual MFn::Type renderGroupComponentType() const;
    virtual bool canMakeLive() const;
    virtual bool closestPoint(const MPoint& raySource, const MVector& rayDirection, MPoint& theClosestPoint, MVector& theClosestNormal,
                              bool findClosestOnMiss, double tolerance = 1e-10);
    virtual void closestPoint(const MPoint& toThisPoint, MPoint& theClosestPoint, double tolerance = 1e-10);
    virtual bool pointAtParm(const MPoint& atThisParm, MPoint& evaluatedPoint);
    virtual MPxGeometryIterator* geometryIteratorSetup(MObjectArray& componentList, MObject& components, bool forReadOnly = false);
    virtual bool acceptsGeometryIterator(bool writeable = true);
    virtual bool acceptsGeometryIterator(MObject& component, bool writeable = true, bool forReadOnly = false);
    MObjectArray activeComponents() const;
    bool hasActiveComponents() const;
    bool isRenderable() const;
    void setRenderable(bool renderable);
    MMatrix getWorldMatrix(MDataBlock& block, unsigned int instance) const;
    void childChanged(MChildChanged mode = kObjectChanged);
    bool convertToTweakNodePlug(MPlug& plug) const;

    // The kit's own name for the renderable attribute, kept apart from the isRenderable query.
    static MObject azIsRenderableAttr;
    static MObject mControlPoints, mControlValueX, mControlValueY, mControlValueZ;
    static MObject mHasHistoryOnCreate;
    static MObject nodeBoundingBox, nodeBoundingBoxMin, nodeBoundingBoxMax, nodeBoundingBoxSize;

private:
    bool renderable_ = true;
};

// The iterator a plug-in shape gives Maya to walk its components, over a component list or over the whole geometry.
class MPxGeometryIterator {
public:
    MPxGeometryIterator(void* userGeometry, MObjectArray& components);
    MPxGeometryIterator(void* userGeometry, MObject& components);
    virtual ~MPxGeometryIterator();
    virtual bool isDone() const;
    virtual MStatus next();
    virtual void reset();
    virtual void component(MObject& component);
    virtual bool hasPoints() const;
    virtual int iteratorCount() const;
    virtual MPoint point() const;
    virtual void setPoint(const MPoint& point) const;
    virtual int setPointGetNext(MPoint& point);
    virtual int index() const;
    virtual bool hasNormals() const;
    virtual int indexUnsimplified() const;
    int currentPoint() const;
    void setCurrentPoint(int point);
    int maxPoints() const;
    void setMaxPoints(int points);
    void setObject(MPxSurfaceShape& object);
    void* geometry() const;
    static const char* className() { return "MPxGeometryIterator"; }

private:
    void* geometry_;
    std::vector<MObject> components_;
    int current_;
    int maxPoints_;
    MPxSurfaceShape* object_;
};

// The phong values a material override gives the viewport. Only values; nothing draws with them yet.
class MaterialInputData {
public:
    float shininess = 0.0f;
    MColor ambient;
    MColor diffuse;
    MColor emission;
    MColor specular;
    bool hasTransparency = false;
};

// A plug-in's override of a shader's viewport material. A derived class answers the dirty, texture and material
// computations; the base keeps the node and the material kind.
class MPxMaterialInformation {
public:
    enum MaterialType { kSimpleMaterial = 0, kTexture, kOverrideDraw };

    MPxMaterialInformation(MObject& materialNode);
    virtual ~MPxMaterialInformation();
    bool useMaterialAsTexture();
    virtual bool materialInfoIsDirty(const MPlug& plug) = 0;
    virtual bool connectAsTexture(const MPlug& plug) = 0;
    virtual bool textureDisconnected(const MPlug& plug) = 0;
    virtual bool computeMaterial(MaterialInputData& data) = 0;

protected:
    MPxMaterialInformation();
    MObject fMaterialNode;
    MaterialType fMaterialType;
};

// A shape whose geometry is a list of component control points. The list is the plug-in's; the component and selection
// helpers read and select those points, and nothing draws them yet.
class MPxComponentShape : public MPxSurfaceShape {
public:
    void transformUsing(const MMatrix& matrix, const MObjectArray& componentList) override;
    void transformUsing(const MMatrix& mat, const MObjectArray& componentList, MPxSurfaceShape::MVertexCachingMode cachingMode, MPointArray* pointCache) override;
    void componentToPlugs(MObject& component, MSelectionList& list) const override;
    bool match(const MSelectionMask& mask, const MObjectArray& componentList) const override;
    MObject createFullVertexGroup() const override;
    MObject localShapeInAttr() const override;
    MVectorArray* getControlPoints();
    MStatus setControlPoints(MVectorArray* cps);

protected:
    MVectorArray myfCps;
};

// A node that supplies a mesh's face triangulation. A plug-in registers a triangulation function under a name; the
// kit keeps the registrations and the node itself computes nothing.
class MPxPolyTrg : public MPxNode {
public:
    typedef void (*polyTrgFnct)(const float* vert, const float* norm, const int* loopSizes, const int nbLoop, const int nbTrg, unsigned short* trg);

    MPxPolyTrg();
    ~MPxPolyTrg() override;
    void postConstructor() override;
    MStatus compute(const MPlug& plug, MDataBlock& dataBlock) override;
    bool isAbstractClass() const override;
    MStatus registerTrgFunction(const char* name, polyTrgFnct f);
    MStatus unregisterTrgFunction(const char* name);
};

// A representation owned by an assembly. A derived representation supplies activation and its type; the base keeps
// the owning assembly and the name. The kit has no assembly service to inactivate through, so inactivate succeeds
// without changing a scene.
class MPxRepresentation {
public:
    virtual ~MPxRepresentation();
    virtual bool activate() = 0;
    virtual bool inactivate();
    virtual MString getType() const = 0;
    MString getName() const;
    virtual bool canApplyEdits() const;
    virtual void getExternalContent(MExternalContentInfoTable& table) const;
    virtual void setExternalContent(const MExternalContentLocationTable& table);
    MPxAssembly* _getAssembly() const { return getAssembly(); }

protected:
    MPxRepresentation(MPxAssembly* assembly, const MString& name);
    MPxAssembly* getAssembly() const;

private:
    MPxRepresentation& operator=(const MPxRepresentation&);
    MPxAssembly* const fAssembly_;
    const MString fName_;
};

// A plug-in baking engine for a shader's viewport appearance. The base keeps the transparency request and the UV
// range; the derived engine bakes into the image it is given.
class MPxBakeEngine {
public:
    MPxBakeEngine();
    virtual ~MPxBakeEngine();
    void setNeedTransparency(bool t);
    void getUVRange(MFloatArray minUV, MFloatArray maxUV);
    virtual MStatus bake(const MDagPath& objectPath, const MDagPath& cameraPath, const MPlug& samplePlug, MImage& bakeResult) = 0;

private:
    bool needTransparency_;
    MFloatArray minUV_;
    MFloatArray maxUV_;
};

// The parent class of a plug-in set. The attributes are the set's documented inputs; the kit keeps them as objects,
// with the host's set node answering their values.
class MPxObjectSet : public MPxNode {
public:
    MPxObjectSet();
    ~MPxObjectSet() override;
    MPxNode::Type type() const override;
    virtual bool canBeDeleted(bool isSrcNode);
    static const char* className() { return "MPxObjectSet"; }
    MObject thisMObject() const override;

    static MObject dagSetMembers;
    static MObject DNSetMembers;
    static MObject memberWireframeColor;
    static MObject annotation;
    static MObject isLayer;
    static MObject verticesOnlySet;
    static MObject edgesOnlySet;
    static MObject facetsOnlySet;
    static MObject editPointsOnlySet;
    static MObject renderableOnlySet;
    static MObject partition;
    static MObject groupNodes;
    static MObject usedByNodes;
};

// The base for a UV tweak command over several polygon meshes. A derived command parses its flags, may pre-process each
// mesh's UV list, and supplies the moved UVs; the kit's execution steps keep their results and are not undoable.
class MPxMultiPolyTweakUVCommand : public MPxCommand {
public:
    MPxMultiPolyTweakUVCommand();
    ~MPxMultiPolyTweakUVCommand() override;
    virtual MStatus parseSyntax(MArgDatabase& argData);
    static MSyntax newSyntax();
    virtual MStatus preProcessUVs(const MObject& mesh, const MIntArray& uvList);
    virtual MStatus getTweakedUVs(const MObject& mesh, MIntArray& uvList, MFloatArray& uPos, MFloatArray& vPos);

private:
    MStatus doIt(const MArgList& args) override;
    MStatus undoIt() override;
    MStatus redoIt() override;
    bool isUndoable() const override;
};

// The base for a UV tweak command on one polygon mesh. A derived command parses its flags and supplies the moved UVs;
// the kit's execution steps keep their results and are not undoable.
class MPxPolyTweakUVCommand : public MPxCommand {
public:
    MPxPolyTweakUVCommand();
    ~MPxPolyTweakUVCommand() override;
    virtual MStatus parseSyntax(MArgDatabase& argData);
    virtual MStatus getTweakedUVs(const MObject& mesh, MIntArray& uvList, MFloatArray& uPos, MFloatArray& vPos);
    static MSyntax newSyntax();

private:
    MStatus doIt(const MArgList& args) override;
    MStatus undoIt() override;
    MStatus redoIt() override;
    bool isUndoable() const override;
};

// A plug-in attribute pattern factory. A derived factory makes patterns from a string or a file and names itself.
class MPxAttributePatternFactory {
public:
    MPxAttributePatternFactory();
    virtual ~MPxAttributePatternFactory();
    virtual MStatus createPatternsFromString(const MString& patternString, MAttributePatternArray& createdPatterns) const = 0;
    virtual MStatus createPatternsFromFile(const MString& patternFile, MAttributePatternArray& createdPatterns) const = 0;
    virtual MString name() const = 0;
    static const char* className();
};

// A plug-in image file reader. A derived reader opens the file, describes it, loads its images, optionally prepares a
// GL load, and closes it; the base reports that it has no such reader.
class MPxImageFile {
public:
    MPxImageFile();
    virtual ~MPxImageFile();
    virtual MStatus open(MString pathname, MImageFileInfo* info);
    virtual MStatus load(MImage& image, unsigned int imageNumber);
    virtual MStatus glLoad(const MImageFileInfo& info, unsigned int imageNumber);
    virtual MStatus close();
};

// A motion path node: the path attributes and the orientation, banking and offset evaluation a moving object uses. The
// path is the curve attached with azSetPathCurve; the data block is accepted for signature parity.
class MPxMotionPathNode : public MPxNode {
public:
    enum worldUpVectorValue { kUpScene, kUpObject, kUpObjectRotation, kUpVector, kUpNormal };

    MPxMotionPathNode();
    ~MPxMotionPathNode() override;
    MPxNode::Type type() const override;
    static const char* className();
    MPoint position(MDataBlock& data, double f, MStatus* status = 0) const;
    MStatus getVectors(MDataBlock& data, double f, MVector& front, MVector& side, MVector& up,
                       const MVector* worldUp = 0) const;
    MQuaternion banking(MDataBlock& data, double f, const MVector& worldUp, double bankScale, double bankLimit,
                        MStatus* status = 0) const;
    MStatus evaluatePath(MDataBlock& data, double u, double uRange, bool wraparound, double sideOffset,
                         double upOffset, bool follow, bool inverseFront, bool inverseUp, int frontAxis, int upAxis,
                         double frontTwist, double upTwist, double sideTwist, bool bank, double bankScale,
                         double bankLimit, MPoint& resultPosition, MMatrix& resultOrientation) const;
    double parametricToFractional(double u, MStatus* status = 0) const;
    double fractionalToParametric(double f, MStatus* status = 0) const;
    double wraparoundFractionalValue(double f, MStatus* status = 0) const;
    MMatrix matrix(const MVector& front, const MVector& side, const MVector& up, int frontAxisIdx = 1,
                   int upAxisIdx = 2, MStatus* status = 0) const;

    // The kit's own: the curve the path is read from. A host node can also supply it in the data block.
    void azSetPathCurve(const MObject& curve);
    MObject azPathCurve() const;

    static MObject uValue;
    static MObject frontTwist;
    static MObject upTwist;
    static MObject sideTwist;
    static MObject flowNode;
    static MObject pathGeometry;
    static MObject positionMarkerTime;
    static MObject orientationMarkerTime;
    static MObject follow;
    static MObject normal;
    static MObject inverseUp;
    static MObject inverseFront;
    static MObject frontAxis;
    static MObject upAxis;
    static MObject worldUpType;
    static MObject worldUpVector;
    static MObject worldUpMatrix;
    static MObject bank;
    static MObject bankScale;
    static MObject bankThreshold;
    static MObject fractionMode;
    static MObject updateOrientationMarkers;
    static MObject allCoordinates;
    static MObject xCoordinate;
    static MObject yCoordinate;
    static MObject zCoordinate;
    static MObject orientMatrix;
    static MObject rotate;
    static MObject rotateX;
    static MObject rotateY;
    static MObject rotateZ;
    static MObject rotateOrder;

private:
    MObject path_;
};

// An image plane node: the attributes an image plane exposes and the file it resolves for a frame. A derived node
// supplies the drawing; the base keeps the file and dirty state.
class MPxImagePlane : public MPxNode {
public:
    MPxImagePlane();
    ~MPxImagePlane() override;
    MPxNode::Type type() const override;
    virtual MStatus loadImageMap(const MString& fileName, int frame, MImage& image);
    bool getExactImageFile(const MString& refFileName, MString& actualName);
    MString exactImageFile(const MString& refFileName);
    void refreshImage();
    void setImageDirty();
    static const char* className();
    bool azImageDirty() const { return imageDirty_; }

    static MObject imageType;
    static MObject imageName;
    static MObject useFrameExtension;
    static MObject frameExtension;
    static MObject coverage;
    static MObject coverageX;
    static MObject coverageY;
    static MObject coverageOrigin;
    static MObject coverageOriginX;
    static MObject coverageOriginY;
    static MObject sourceTexture;
    static MObject fit;
    static MObject displayMode;
    static MObject displayOnlyIfCurrent;
    static MObject colorGain;
    static MObject colorGainR;
    static MObject colorGainG;
    static MObject colorGainB;
    static MObject colorOffset;
    static MObject colorOffsetR;
    static MObject colorOffsetG;
    static MObject colorOffsetB;
    static MObject alphaGain;
    static MObject shadingSamplesOverride;
    static MObject shadingSamples;
    static MObject maxShadingSamples;
    static MObject lockedToCamera;
    static MObject depth;
    static MObject squeezeCorrection;
    static MObject size;
    static MObject sizeX;
    static MObject sizeY;
    static MObject offset;
    static MObject offsetX;
    static MObject offsetY;
    static MObject center;
    static MObject centerX;
    static MObject centerY;
    static MObject centerZ;
    static MObject width;
    static MObject height;
    static MObject visibleInReflections;
    static MObject visibleInRefractions;
    static MObject rotate;
    static MObject alreadyPremult;
    static MObject useDepthMap;
    static MObject composite;
    static MObject depthOversample;
    static MObject separateDepth;
    static MObject depthFile;
    static MObject depthBias;
    static MObject depthScale;

private:
    bool imageDirty_;
};

// What would draw a shape in the reference's legacy viewport: kept so plug-ins build, never called.
class MPxSurfaceShapeUI {
public:
    MPxSurfaceShapeUI();
    virtual ~MPxSurfaceShapeUI();
    virtual void draw(const MDrawRequest& request, M3dView& view) const;
    virtual bool select(MSelectInfo& selectInfo, MSelectionList& selectionList, MPointArray& worldSpaceSelectPts) const;
    MPxSurfaceShape* surfaceShape() const;
    static MPxSurfaceShapeUI* surfaceShapeUI(const MDagPath& path, MStatus* status = 0);
};

// A file translator. A derived translator identifies, reads and writes a format; the kit's base answers that it
// supports neither direction.
class MPxFileTranslator {
public:
    enum MFileKind { kIsMyFileType, kCouldBeMyFileType, kNotMyFileType };
    enum FileAccessMode {
        kUnknownAccessMode,
        kOpenAccessMode,
        kReferenceAccessMode,
        kImportAccessMode,
        kSaveAccessMode,
        kExportAccessMode,
        kExportActiveAccessMode
    };
    MPxFileTranslator();
    virtual ~MPxFileTranslator();
    virtual MStatus reader(const MFileObject& file, const MString& optionsString, FileAccessMode mode);
    virtual MStatus writer(const MFileObject& file, const MString& optionsString, FileAccessMode mode);
    virtual bool haveReadMethod() const;
    virtual bool haveWriteMethod() const;
    virtual bool haveNamespaceSupport() const;
    virtual bool haveReferenceMethod() const;
    virtual bool allowMultipleFileOptimization() const;
    virtual MString defaultExtension() const;
    virtual MString filter() const;
    virtual bool canBeOpened() const;
    virtual MPxFileTranslator::MFileKind identifyFile(const MFileObject& file, const char* buffer, short size) const;
    static MPxFileTranslator::FileAccessMode fileAccessMode();
};

// The stream a Maya ASCII filter writes its extra blocks to.
class MPxMayaAsciiFilterOutput {
public:
    MPxMayaAsciiFilterOutput(void* outputFile);
    MPxMayaAsciiFilterOutput& operator<<(const char* data);
    // The kit's own: the text written so far.
    const std::string& azText() const { return text_; }

private:
    void* file_;
    std::string text_;
};

// A Maya ASCII file filter: the lines to write and the extra blocks around them.
class MPxMayaAsciiFilter : public MPxFileTranslator {
public:
    MPxMayaAsciiFilter();
    ~MPxMayaAsciiFilter() override;
    bool haveWriteMethod() const override;
    bool haveReadMethod() const override;
    MStatus reader(const MFileObject& file, const MString& optionsString, FileAccessMode mode) override;
    MStatus writer(const MFileObject& file, const MString& optionsString, FileAccessMode mode) override;

protected:
    const MFileObject file() const;
    virtual MStatus processReadOptions(const MString& optionsString);
    virtual MStatus processWriteOptions(const MString& optionsString);
    virtual bool writesRequirements() const;
    virtual bool writesMetadata() const;
    virtual bool writesCreateNode(const MObject& node) const;
    virtual bool writesSetAttr(const MPlug& srcPlug) const;
    virtual bool writesConnectAttr(const MPlug& srcPlug, const MPlug& destPlug) const;
    virtual bool writesDisconnectAttr(const MPlug& srcPlug, const MPlug& destPlug) const;
    virtual bool writesParentNode(const MDagPath& parent, const MDagPath& child) const;
    virtual bool writesSelectNode(const MObject& node) const;
    virtual bool writesFileReference(const MFileObject& referenceFile) const;
    virtual MStatus writePostHeader(MPxMayaAsciiFilterOutput& fileIO);
    virtual MStatus writePostRequires(MPxMayaAsciiFilterOutput& fileIO);
    virtual MStatus writePreCreateNodesBlock(MPxMayaAsciiFilterOutput& fileIO);
    virtual MStatus writePostCreateNodesBlock(MPxMayaAsciiFilterOutput& fileIO);
    virtual MStatus writePreConnectAttrsBlock(MPxMayaAsciiFilterOutput& fileIO);
    virtual MStatus writePostConnectAttrsBlock(MPxMayaAsciiFilterOutput& fileIO);
    virtual MStatus writePreTrailer(MPxMayaAsciiFilterOutput& fileIO);

private:
    MFileObject fileObject_;
};

// ---------------------------------------------------------------------------------------------------------------------
// Data

class MFnPluginData : public MFnData {
public:
    MFnPluginData();
    MFnPluginData(MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MTypeId typeId(MStatus* status = 0) const;
    // The value: the object a creator made. A value read from a plug is the host's; leave it as it is.
    MPxData* data(MStatus* status = 0);
    const MPxData* constData(MStatus* status = 0) const;
    MObject create(const MTypeId& id, MStatus* status = 0);
};

// ---------------------------------------------------------------------------------------------------------------------
// Cache formats

// The description of a cache: file distribution, frame timing and the channels it contains. It is a plain record the
// kit keeps for a format plug-in to read and write.
class MCacheFormatDescription {
public:
    enum CacheFileDistribution { kNoFile, kOneFile, kOneFilePerFrame };
    enum CacheDataType { kUnknownData, kDouble, kDoubleArray, kDoubleVectorArray, kInt32Array, kFloatArray, kFloatVectorArray };
    enum CacheSamplingType { kRegular, kIrregular };

    MCacheFormatDescription();
    virtual ~MCacheFormatDescription();
    void setDistribution(CacheFileDistribution distribution);
    void setTimePerFrame(const MTime& timePerFrame);
    void addDescriptionInfo(const MString& info);
    unsigned int addChannel(const MString& channelName, const MString& interpretation, CacheDataType dataType,
                            CacheSamplingType samplingType, const MTime& samplingRate, const MTime& startTime,
                            const MTime& endTime, MStatus* status = 0);
    CacheFileDistribution getDistribution() const;
    MTime getTimePerFrame() const;
    void getStartAndEndTimes(MTime& startTime, MTime& endTime) const;
    void getDescriptionInfo(MStringArray& info) const;
    MStringArray getDescriptionInfo() const;
    unsigned int getNumChannels() const;
    MString getChannelName(unsigned int channelIndex) const;
    MString getChannelInterpretation(unsigned int channelIndex) const;
    CacheDataType getChannelDataType(unsigned int channelIndex) const;
    CacheSamplingType getChannelSamplingType(unsigned int channelIndex) const;
    MTime getChannelSamplingRate(unsigned int channelIndex) const;
    MTime getChannelStartTime(unsigned int channelIndex) const;
    MTime getChannelEndTime(unsigned int channelIndex) const;
    static const char* className();

private:
    struct Channel {
        MString name;
        MString interpretation;
        CacheDataType dataType;
        CacheSamplingType samplingType;
        MTime samplingRate;
        MTime startTime;
        MTime endTime;
    };
    CacheFileDistribution distribution_;
    MTime timePerFrame_;
    MStringArray descriptionInfo_;
    std::vector<Channel> channels_;
};

// A cache file format. A plug-in format derives from this and overrides the reads and writes it supports; the kit's
// default keeps a small binary stream, writing it to the file named in open() when close() is called.
class MPxCacheFormat {
public:
    enum FileAccessMode { kRead, kWrite, kReadWrite };

    MPxCacheFormat();
    virtual ~MPxCacheFormat();
    virtual MStatus open(const MString& fileName, FileAccessMode mode);
    virtual void close();
    virtual MStatus isValid();
    virtual MStatus rewind();
    virtual MString extension();
    virtual MStatus readHeader();
    virtual MStatus writeHeader(const MString& version, MTime& startTime, MTime& endTime);
    virtual void beginWriteChunk();
    virtual void endWriteChunk();
    virtual MStatus beginReadChunk();
    virtual void endReadChunk();
    virtual MStatus writeTime(MTime& time);
    virtual MStatus readTime(MTime& time);
    virtual MStatus findTime(MTime& time, MTime& foundTime);
    virtual MStatus readNextTime(MTime& foundTime);
    virtual unsigned readArraySize();
    virtual MStatus writeDoubleArray(const MDoubleArray& array);
    virtual MStatus writeFloatArray(const MFloatArray& array);
    virtual MStatus writeIntArray(const MIntArray& array);
    virtual MStatus writeDoubleVectorArray(const MVectorArray& array);
    virtual MStatus writeFloatVectorArray(const MFloatVectorArray& array);
    virtual MStatus writeInt32(int value);
    virtual MStatus readDoubleArray(MDoubleArray& array, unsigned size);
    virtual MStatus readFloatArray(MFloatArray& array, unsigned size);
    virtual MStatus readIntArray(MIntArray& array, unsigned size);
    virtual MStatus readDoubleVectorArray(MVectorArray& array, unsigned arraySize);
    virtual MStatus readFloatVectorArray(MFloatVectorArray& array, unsigned arraySize);
    virtual int readInt32();
    virtual MStatus writeChannelName(const MString& name);
    virtual MStatus findChannelName(const MString& name);
    virtual MStatus readChannelName(MString& name);
    virtual bool handlesDescription();
    virtual MStatus readDescription(MCacheFormatDescription& description, const MString& descriptionFileLocation,
                                    const MString& baseFileName);
    virtual MStatus writeDescription(const MCacheFormatDescription& description, const MString& descriptionFileLocation,
                                     const MString& baseFileName);
    static const char* className();

    // The kit's own: string records and a raw byte skip for formats built on the default stream. The 2022 surface
    // spells its string calls as channel names; these cover a format that stores free strings.
    virtual MStatus writeString(const MString& value);
    virtual MStatus readString(MString& value);
    virtual MStatus writeStringArray(const MStringArray& array);
    virtual MStatus readStringArray(MStringArray& array, unsigned size);
    virtual MStatus skip(unsigned int bytes);

    // The kit's own: the header's version and times as last written or read, for a format's own diagnostics.
    MString version() const;
    MTime startTime() const;
    MTime endTime() const;

private:
    enum StreamTag {
        kHeaderTag = 1,
        kBeginChunkTag,
        kEndChunkTag,
        kTimeTag,
        kIntTag,
        kDoubleArrayTag,
        kFloatArrayTag,
        kIntArrayTag,
        kDoubleVectorArrayTag,
        kFloatVectorArrayTag,
        kChannelTag,
        kStringTag,
        kStringArrayTag
    };
    bool putRecord(unsigned char tag, const std::vector<unsigned char>& payload);
    bool nextRecord(unsigned char& tag, std::vector<unsigned char>& payload);
    bool getRecord(unsigned char tag, std::vector<unsigned char>& payload);
    static bool isArrayTag(int tag);

    std::string fileName_;
    FileAccessMode mode_ = kRead;
    std::vector<unsigned char> data_;
    size_t pos_ = 0;
    bool open_ = false;
    bool valid_ = false;
    std::string headerVersion_;
    MTime headerStart_;
    MTime headerEnd_;
    std::vector<unsigned char> pendingArray_;
    unsigned pendingCount_ = 0;
    int pendingTag_ = 0;
};

// ---------------------------------------------------------------------------------------------------------------------
// IK solvers

class MIkHandleGroup {
public:
    MIkHandleGroup();
    virtual ~MIkHandleGroup();
    int priority(MStatus* status = 0) const;
    int solverID(MStatus* status = 0) const;
    bool solverPriority(int*, MStatus* status = 0) const;
    MStatus setPriority(int priority);
    MStatus setSolverID(int id);
    MStatus checkEffectorAtGoal();
    bool isUnderControl(MStatus* status = 0) const;
    unsigned int handleCount() const;
    MObject handle(unsigned int index);
    unsigned int dofCount() const;
    unsigned int solve(MStatus* status = 0);

    // The kit's own.
    std::vector<int64_t> azHandles;
    int azPriority, azSolver;
};

// While a solver solves, its handle, effector and joints answer from what the host sent: their channels, matrices and
// world positions as the solve leaves them. Nothing else in the scene can be reached.
class MPxIkSolverNode : public MPxNode {
public:
    MPxIkSolverNode();
    virtual ~MPxIkSolverNode();
    virtual Type type() const;
    virtual MStatus preSolve();
    virtual MStatus doSolve();
    virtual MStatus postSolve(MStatus status);
    virtual MString solverTypeName() const;
    bool rotatePlane(MStatus* status = 0) const;
    MStatus setRotatePlane(bool rotatePlane);
    bool singleChainOnly(MStatus* status = 0) const;
    MStatus setSingleChainOnly(bool singleChainOnly);
    bool positionOnly(MStatus* status = 0) const;
    MStatus setPositionOnly(bool positionOnly);
    bool supportJointLimits(MStatus* status = 0) const;
    MStatus setSupportJointLimits(bool supportJointLimits);
    bool uniqueSolution(MStatus* status = 0) const;
    MStatus setUniqueSolution(bool uniqueSolution);
    virtual bool isSingleChainOnly() const;
    virtual bool isPositionOnly() const;
    virtual bool hasJointLimitSupport() const;
    virtual bool hasUniqueSolution() const;
    virtual bool groupHandlesByTopology() const;
    virtual MStatus setFuncValueTolerance(double tolerance);
    virtual MStatus setMaxIterations(int value);
    MIkHandleGroup* handleGroup() const;
    virtual void setHandleGroup(MIkHandleGroup* group);
    const MMatrix* toWorldSpace() const;
    const MMatrix* toSolverSpace() const;
    double funcValueTolerance() const;
    int maxIterations() const;
    virtual void snapHandle(MObject& handle);
    virtual bool isAttributeCreatedBySolver(MObject& attr) const;

private:
    MIkHandleGroup* group_;
    MMatrix toWorld_, toSolver_;
    double tolerance_;
    int iterations_;
    bool rotatePlane_, singleChain_, positionOnly_, limits_, unique_;
};

class MFnIkHandle : public MFnTransform {
public:
    MFnIkHandle();
    MFnIkHandle(const MObject& o, MStatus* status = 0);
    MFnIkHandle(const MDagPath& path, MStatus* status = 0);
    virtual MFn::Type type() const;
    MStatus getStartJoint(MDagPath& jointPath) const;
    MStatus getEffector(MDagPath& effectorPath) const;
    MObject solver(MStatus* status = 0) const;
    double priority(MStatus* status = 0) const;
    double weight(MStatus* status = 0) const;
    double poWeight(MStatus* status = 0) const;
};

class MFnIkEffector : public MFnTransform {
public:
    MFnIkEffector();
    MFnIkEffector(const MObject& o, MStatus* status = 0);
    MFnIkEffector(const MDagPath& path, MStatus* status = 0);
    virtual MFn::Type type() const;
};
