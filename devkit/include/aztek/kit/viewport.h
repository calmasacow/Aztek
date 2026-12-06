// Aztek plug-in kit: locator nodes and their drawing.
//
// A locator node from a plug-in is a shape in the scene and computes like any node. Its Viewport 2.0 draw override is
// created and asked for what it draws (prepareForDraw, addUIDrawables); the lines, circles, cones and text it adds are
// collected for the host's viewport. The legacy draw through M3dView is not called.
#pragma once
#include "plugin.h"
#include "messages.h"

class M3dView {
public:
    enum DisplayStyle { kBoundingBox, kFlatShaded, kGouraudShaded, kWireFrame, kPoints };
    enum DisplayStatus { kActive, kLive, kDormant, kInvisible, kHilite, kTemplate, kActiveTemplate, kActiveComponent, kLead, kIntermediateObject, kActiveAffected, kNoStatus };
    enum TextPosition { kLeft, kCenter, kRight };
    enum ColorTable { kActiveColors, kDormantColors, kTemplateColor, kBackgroundColor };
    M3dView();
    static M3dView active3dView(MStatus* status = 0);
    MStatus beginGL();
    MStatus endGL();
    void setDrawColor(const MColor& color);
    void setDrawColor(unsigned int index, ColorTable table = kActiveColors);
    MStatus drawText(const MString& text, const MPoint& position, TextPosition align = kLeft);
    MStatus modelViewMatrix(MMatrix& out) const;
    MStatus projectionMatrix(MMatrix& out) const;
    MStatus refresh(bool all = false, bool force = false);
    int portWidth(MStatus* status = 0);
    int portHeight(MStatus* status = 0);
};

class MPxLocatorNode : public MPxNode {
public:
    MPxLocatorNode();
    virtual ~MPxLocatorNode();
    virtual Type type() const;
    virtual void draw(M3dView& view, const MDagPath& path, M3dView::DisplayStyle style, M3dView::DisplayStatus status);
    virtual bool isBounded() const;
    virtual MBoundingBox boundingBox() const;
    virtual bool isTransparent() const;
    virtual bool drawLast() const;
    virtual bool excludeAsLocator() const;
    MColor color(M3dView::DisplayStatus status);

    static MObject underWorldObject;
    static MObject localPosition;
    static MObject localPositionX;
    static MObject localPositionY;
    static MObject localPositionZ;
    static MObject worldPosition;
    static MObject worldPositionX;
    static MObject worldPositionY;
    static MObject worldPositionZ;
    static MObject localScale;
    static MObject localScaleX;
    static MObject localScaleY;
    static MObject localScaleZ;
    static MObject nodeBoundingBox;
};

class MUserData {
public:
    MUserData();
    MUserData(bool deleteAfterUse);
    virtual ~MUserData();
    bool deleteAfterUse() const;
    void setDeleteAfterUse(bool on);

private:
    bool delete_;
};

namespace MHWRender {

enum DrawAPI { kNone = 0, kOpenGL = 1 << 0, kDirectX11 = 1 << 1, kOpenGLCoreProfile = 1 << 2, kAllDevices = kOpenGL | kDirectX11 | kOpenGLCoreProfile };
inline DrawAPI operator|(DrawAPI a, DrawAPI b) { return (DrawAPI)((int)a | (int)b); }

enum DisplayStatus { kActive, kLive, kDormant, kInvisible, kHilite, kTemplate, kActiveTemplate, kActiveComponent, kLead, kIntermediateObject, kActiveAffected, kNoStatus };

class MFrameContext {
public:
    MFrameContext();
    virtual ~MFrameContext();
    MDagPath getCurrentCameraPath(MStatus* status = 0) const;
    void getViewportDimensions(int& originX, int& originY, int& width, int& height) const;
};

class MDrawContext : public MFrameContext {
public:
    MDrawContext();
};

// What a draw override draws: kept as shapes in object space, each with the colour set before it.
class MUIDrawManager {
public:
    enum TextAlignment { kLeft, kCenter, kRight };
    enum LineStyle { kSolid, kShortDotted, kShortDashed, kDashed, kDotted };
    enum Primitive { kPoints, kLines, kLineStrip, kClosedLine, kTriangles, kTriStrip };
    MUIDrawManager();
    void beginDrawable();
    void endDrawable();
    void setColor(const MColor& color);
    void setLineWidth(float width);
    void setLineStyle(LineStyle style);
    void setPointSize(float size);
    void setFontSize(unsigned int size);
    void line(const MPoint& a, const MPoint& b);
    void point(const MPoint& p);
    void circle(const MPoint& center, const MVector& normal, double radius, bool filled = false);
    void rect(const MPoint& center, const MVector& up, const MVector& normal, double scaleX, double scaleY, bool filled = false);
    void sphere(const MPoint& center, double radius, bool filled = false);
    void cone(const MPoint& base, const MVector& direction, double radius, double height, bool filled = false);
    void box(const MPoint& center, const MVector& up, const MVector& right, double scaleX = 1.0, double scaleY = 1.0, double scaleZ = 1.0, bool filled = false);
    void text(const MPoint& position, const MString& text, TextAlignment alignment = kLeft, const int* backgroundSize = 0, const MColor* backgroundColor = 0, bool dynamic = false);
    void mesh(Primitive mode, const MPointArray& position);

    // The kit's own: what was drawn, as the host reads it.
    struct Item {
        int kind;  // 0 line (a, b), 1 circle (a centre, b normal, r), 2 cone (a base, b direction, r, h), 3 text (a), 4 point, 5 sphere
        MColor color;
        MPoint a, b;
        double r, h;
        bool filled;
        std::string text;
    };
    std::vector<Item> azItems;

private:
    MColor color_;
};

typedef void (*GeometryDrawOverrideCb)(const MDrawContext& context, const MUserData* data);

class MPxDrawOverride {
public:
    MPxDrawOverride(const MObject& obj, GeometryDrawOverrideCb callback, bool isAlwaysDirty = true);
    virtual ~MPxDrawOverride();
    virtual DrawAPI supportedDrawAPIs() const;
    virtual bool isBounded(const MDagPath& objPath, const MDagPath& cameraPath) const;
    virtual MBoundingBox boundingBox(const MDagPath& objPath, const MDagPath& cameraPath) const;
    virtual bool disableInternalBoundingBoxDraw() const;
    virtual MUserData* prepareForDraw(const MDagPath& objPath, const MDagPath& cameraPath, const MFrameContext& frameContext, MUserData* oldData) = 0;
    virtual bool hasUIDrawables() const;
    virtual void addUIDrawables(const MDagPath& objPath, MUIDrawManager& drawManager, const MFrameContext& frameContext, const MUserData* data);
    virtual bool excludedFromPostEffects() const;
    virtual bool isTransparent() const;
};

typedef MPxDrawOverride* (*DrawOverrideCreator)(const MObject& obj);

class MDrawRegistry {
public:
    static MStatus registerDrawOverrideCreator(const MString& drawClassification, const MString& registrantId, DrawOverrideCreator creator);
    static MStatus deregisterDrawOverrideCreator(const MString& drawClassification, const MString& registrantId);
};

class MGeometryUtilities {
public:
    static DisplayStatus displayStatus(const MDagPath& path, MStatus* status = 0);
    static MColor wireframeColor(const MDagPath& path);
};

class MRenderer {
public:
    static void setGeometryDrawDirty(const MObject& obj, bool topologyChanged = true);
};

}  // namespace MHWRender

class MFnCamera : public MFnDagNode {
public:
    MFnCamera();
    MFnCamera(const MObject& o, MStatus* status = 0);
    MFnCamera(const MDagPath& path, MStatus* status = 0);
    virtual MFn::Type type() const;
    MPoint eyePoint(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MVector viewDirection(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MVector upDirection(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MVector rightDirection(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    // Position and lens values come from the camera shape and its parent transform.
    MPoint centerOfInterestPoint(MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MStatus set(const MPoint& eye, const MVector& view, const MVector& up, double horizontalFov, double aspectRatio);
    MStatus setEyePoint(const MPoint& eye, MSpace::Space space = MSpace::kObject);
    MStatus setCenterOfInterestPoint(const MPoint& interest, MSpace::Space space = MSpace::kObject);
    bool hasSamePerspective(const MDagPath& otherCamera, MStatus* status = 0);
    MStatus copyViewFrom(const MDagPath& otherCamera);
    MStatus getFilmFrustum(double distance, double& width, double& height, double& offsetX, double& offsetY,
                           bool applyPanZoom = false) const;
    MStatus getFilmFrustum(double distance, MPoint corners[4], bool applyPanZoom = false) const;
    MStatus getFilmFrustum(double distance, MPointArray corners, bool applyPanZoom = false) const;
    MStatus getPortFieldOfView(int width, int height, double& horizontalFov, double& verticalFov) const;
    MStatus getViewParameters(double aspect, double& width, double& height, double& offsetX, double& offsetY,
                              bool applyOverscan = false, bool applySqueeze = false, bool applyPanZoom = false) const;
    MStatus getViewingFrustum(double aspect, double& left, double& right, double& bottom, double& top,
                              bool applyOverscan = false, bool applySqueeze = false, bool applyPanZoom = false) const;
    MStatus getRenderingFrustum(double aspect, double& left, double& right, double& bottom, double& top) const;
    MFloatMatrix projectionMatrix(MStatus* status = 0) const;
    MStatus setIsOrtho(bool state);
    MStatus setIsOrtho(bool state, double useDist);
    bool isOrtho(MStatus* status = 0) const;
    double focalLength(MStatus* status = 0) const;
    MStatus setFocalLength(double length);
    double nearClippingPlane(MStatus* status = 0) const;
    double farClippingPlane(MStatus* status = 0) const;
    MStatus setNearClippingPlane(double distance);
    MStatus setFarClippingPlane(double distance);
    MStatus setNearFarClippingPlanes(double nearDistance, double farDistance);
    double orthoWidth(MStatus* status = 0) const;
    MStatus setOrthoWidth(double width);
    enum FilmFit { kFillFilmFit, kHorizontalFilmFit, kVerticalFilmFit, kOverscanFilmFit, kInvalid };
    enum RollOrder { kRotateTranslate, kTranslateRotate };
    MStatus setStereo(bool stereo) { return MS::kSuccess; }
    bool isStereo(MStatus* status = 0) const { return false; }
    MStatus setParallelView(bool parallelView) { return MS::kSuccess; }
    bool isParallelView(MStatus* status = 0) const { return false; }
    MStatus setEyeOffset(double offset) { return MS::kSuccess; }
    double eyeOffset(MStatus* status = 0) const { return 0.0; }
     MStatus		setHorizontalFilmAperture( double hFilmAperture ) { return MS::kSuccess; }
     double		horizontalFilmAperture( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setVerticalFilmAperture( double vFilmAperture ) { return MS::kSuccess; }
     double      verticalFilmAperture( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		getFilmApertureLimits( double & min, double & max ) const { return MS::kSuccess; }
     MStatus		setAspectRatio( double aspectRatio ) { return MS::kSuccess; }
     double      aspectRatio( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		getAspectRatioLimits(double & min, double & max) const { return MS::kSuccess; }
     MStatus		setVerticalLock( bool lockFlag ) { return MS::kSuccess; }
     bool        isVerticalLock( MStatus * ReturnStatus = NULL ) const { return false; }
     double		horizontalFilmOffset( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setHorizontalFilmOffset( double hOffset ) { return MS::kSuccess; }
     double		verticalFilmOffset( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setVerticalFilmOffset( double vOffset ) { return MS::kSuccess; }
     bool		shakeEnabled( MStatus * ReturnStatus = NULL) const { return false; }
     MStatus		setShakeEnabled( bool enabled ) { return MS::kSuccess; }
     double		horizontalShake( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setHorizontalShake( double hOffset ) { return MS::kSuccess; }
     double		verticalShake( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setVerticalShake( double vOffset ) { return MS::kSuccess; }
     bool		shakeOverscanEnabled( MStatus * ReturnStatus = NULL) const { return false; }
     MStatus		setShakeOverscanEnabled( bool enabled ) { return MS::kSuccess; }
     double		shakeOverscan( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setShakeOverscan( double vOffset ) { return MS::kSuccess; }
     bool        panZoomEnabled( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus     setPanZoomEnabled( bool enabled ) { return MS::kSuccess; }
     bool        renderPanZoom( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus     setRenderPanZoom( bool render ) { return MS::kSuccess; }
     double      horizontalPan( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus     setHorizontalPan( double hPan ) { return MS::kSuccess; }
     double      verticalPan( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus     setVerticalPan( double vPan ) { return MS::kSuccess; }
     double      zoom( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus     setZoom( double zoom ) { return MS::kSuccess; }
     bool		stereoHITEnabled( MStatus * ReturnStatus = NULL) const { return false; }
     MStatus		setStereoHITEnabled( bool enabled ) { return MS::kSuccess; }
     double		stereoHIT( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setStereoHIT( double vOffset ) { return MS::kSuccess; }
     MStatus		setFilmFit( FilmFit filmFit ) { return MS::kSuccess; }
     FilmFit		filmFit( MStatus * ReturnStatus = NULL ) const { return kInvalid; }
     MStatus		setFilmFitOffset( double filmFitOffset ) { return MS::kSuccess; }
     double		filmFitOffset( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setOverscan( double overscan ) { return MS::kSuccess; }
     double		overscan( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setHorizontalRollPivot( double horizontalRollPivot ) { return MS::kSuccess; }
     double		horizontalRollPivot( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus 	setVerticalRollPivot( double verticalRollPivot ) { return MS::kSuccess; }
     double		verticalRollPivot( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus 	setFilmRollValue( double filmRollValue ) { return MS::kSuccess; }
     double 		filmRollValue( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setFilmRollOrder( RollOrder filmRollOrder ) { return MS::kSuccess; }
     RollOrder	filmRollOrder( MStatus * ReturnStatus = NULL ) const { return kRotateTranslate; }
     MStatus		setPreScale( double sf ) { return MS::kSuccess; }
     double		preScale( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setPostScale( double sf ) { return MS::kSuccess; }
     double		postScale( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setFilmTranslateH( double translate ) { return MS::kSuccess; }
     double		filmTranslateH( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setFilmTranslateV( double translate ) { return MS::kSuccess; }
     double		filmTranslateV( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MFloatMatrix postProjectionMatrix( MStatus * ReturnStatus = NULL ) const { return MFloatMatrix(); }
     MStatus		setDisplayGateMask( bool displayGateMask ) { return MS::kSuccess; }
     bool		isDisplayGateMask( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus		setDisplayFilmGate( bool displayFilmGate ) { return MS::kSuccess; }
     bool		isDisplayFilmGate( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus		setHorizontalFieldOfView( double fov ) { return MS::kSuccess; }
     double      horizontalFieldOfView( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setVerticalFieldOfView( double fov ) { return MS::kSuccess; }
     double      verticalFieldOfView( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		getFocalLengthLimits( double & min, double & max ) const { return MS::kSuccess; }
     MStatus		setLensSqueezeRatio( double lensSqueezeRatio ) { return MS::kSuccess; }
     double      lensSqueezeRatio( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setClippingPlanes( bool ClippingPlanes ) { return MS::kSuccess; }
     bool        isClippingPlanes( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus		setDepthOfField( bool depthOfField ) { return MS::kSuccess; }
     bool        isDepthOfField( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus		setFStop( double fStop ) { return MS::kSuccess; }
     double      fStop( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setFocusDistance( double distance ) { return MS::kSuccess; }
     double		focusDistance( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setNearFocusDistance( double nearFocusDistance ) { return MS::kSuccess; }
     double      nearFocusDistance( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setFarFocusDistance( double farFocusDistance ) { return MS::kSuccess; }
     double      farFocusDistance( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		computeDepthOfField() { return MS::kSuccess; }
     MStatus		computeDepthOfField( double nearLimit ) { return MS::kSuccess; }
     MStatus		setMotionBlur( bool motionBlur ) { return MS::kSuccess; }
     bool        isMotionBlur( MStatus * ReturnStatus = NULL ) const { return false; }
     MStatus		setShutterAngle( double shutterAngle ) { return MS::kSuccess; }
     double      shutterAngle( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setCenterOfInterest( double dist ) { return MS::kSuccess; }
     double      centerOfInterest( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setCameraScale( double scale ) { return MS::kSuccess; }
     double      cameraScale( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setTumblePivot( const MPoint& point ) { return MS::kSuccess; }
     MPoint		tumblePivot( MStatus * ReturnStatus = NULL ) const { return MPoint(); }
     double      unnormalizedNearClippingPlane( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     double      unnormalizedFarClippingPlane( MStatus * ReturnStatus = NULL ) const { return 0.0; }
     MStatus		setUsePivotAsLocalSpace( const bool how ) { return MS::kSuccess; }
     bool		usePivotAsLocalSpace( MStatus * ReturnStatus = NULL ) const { return false; }
     public: MFloatMatrix	postProjectionMatrix( const MDGContext& context, MStatus * ReturnStatus = NULL ) const { return MFloatMatrix(); }
};

