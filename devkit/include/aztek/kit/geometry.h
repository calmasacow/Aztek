// Geometry function sets: MFnMesh over a mesh a compute was given, MFnNurbsCurve over a curve it was given.
#pragma once
#include <float.h>
#include "plugin.h"

struct AzCurve;

// The default tolerance of the NURBS surface and curve queries.
const double kMFnNurbsEpsilon = 1.0e-3;

namespace az {
// A curve a compute holds: the host's handle, released with the last object that points at it. A curve made or copied
// in the kit keeps its own CVs and knots instead.
struct CurveData {
    AzCurve* handle = 0;
    bool owned = false;
    int degree = 0;
    int form = 0;
    std::vector<double> knots;
    std::vector<MPoint> cvs;
    ~CurveData();
};
struct SurfaceData;
MObject curveObject(AzCurve* handle);
}

// A plane as the four coefficients of a*x + b*y + c*z + d = 0. The default plane has a zero normal and distance one;
// a point's distance is the absolute value, while the directed distance keeps the side's sign.
class MPlane {
public:
    MPlane();
    MPlane(const MPlane& other);
    MVector normal() const;
    double distance() const;
    void setPlane(double a, double b, double c, double d);
    void setPlane(const MVector& normal, double d);
    double distance(const MVector& point) const;
    double directedDistance(const MVector& point) const;
    static const char* className();

private:
    double a_, b_, c_, d_;
};

// The parameters a NURBS surface tessellates with: format and polygon type, the standard and fitted tolerances,
// subdivision switches and isoparm choices. The type only holds values; the host mesh commands read them.
class MTesselationParams {
public:
    enum TessFormat { kTriangleCountFormat, kStandardFitFormat, kGeneralFormat };
    enum PolyType { kTriangles, kQuads };
    enum IsoparmType { kSurface3DDistance, kSurface3DEquiSpaced, kSurfaceEquiSpaced, kSpanEquiSpaced };
    enum SubdivisionType {
        kUseFractionalTolerance,
        kUseChordHeightRatio,
        kUseMinEdgeLength,
        kUseMaxEdgeLength,
        kUseMaxNumberPolys,
        kUseMaxSubdivisionLevel,
        kUseMinScreenSize,
        kUseMaxUVRectangleSize,
        kUseTriangleEdgeSwapping,
        kUseRelativeTolerance,
        kUseEdgeSmooth,
        kLastFlag
    };

    MTesselationParams(TessFormat format = kStandardFitFormat, PolyType type = kTriangles);
    MTesselationParams(const MTesselationParams& other);
    ~MTesselationParams();
    MTesselationParams& operator=(const MTesselationParams& rhs);

    void setFormatType(TessFormat type);
    void setOutputType(PolyType type);
    void setTriangleCount(int count);
    void setStdChordHeightRatio(double value);
    void setStdFractionalTolerance(double value);
    void setStdMinEdgeLength(double value);
    void setSubdivisionFlag(SubdivisionType type, bool use);
    void setFitTolerance(double value);
    void setChordHeightRatio(double value);
    void setMinEdgeLength(double value);
    void setMaxEdgeLength(double value);
    void setMaxNumberPolys(int count);
    void setMaxSubdivisionLevel(double value);
    void setMinScreenSize(double width, double height);
    void setWorldspaceToScreenTransform(MMatrix& matrix);
    void setMaxUVRectangleSize(double width, double height);
    void setRelativeFitTolerance(double value);
    void setEdgeSmoothFactor(double value);
    void set3DDelta(double value);
    void setUIsoparmType(IsoparmType type);
    void setVIsoparmType(IsoparmType type);
    void setUNumber(int count);
    void setVNumber(int count);
    void setBoundingBoxDiagonal(double distance);
    void setUDistanceFraction(double value);
    void setVDistanceFraction(double value);

    // The issue's spellings for the format and output choices.
    void setTessellationType(TessFormat type) { setFormatType(type); }
    void setPolygonType(PolyType type) { setOutputType(type); }

    // The queries that read the values back, including through a copy.
    TessFormat formatType() const;
    PolyType outputType() const;
    int triangleCount() const;
    double stdChordHeightRatio() const;
    double stdFractionalTolerance() const;
    double stdMinEdgeLength() const;
    bool subdivisionFlag(SubdivisionType type) const;
    double fitTolerance() const;
    double chordHeightRatio() const;
    double minEdgeLength() const;
    double maxEdgeLength() const;
    int maxNumberPolys() const;
    double maxSubdivisionLevel() const;
    void getMinScreenSize(double& width, double& height) const;
    void getWorldspaceToScreenTransform(MMatrix& matrix) const;
    void getMaxUVRectangleSize(double& width, double& height) const;
    double relativeFitTolerance() const;
    double edgeSmoothFactor() const;
    double delta3D() const;
    IsoparmType uIsoparmType() const;
    IsoparmType vIsoparmType() const;
    int uNumber() const;
    int vNumber() const;
    double boundingBoxDiagonal() const;
    double uDistanceFraction() const;
    double vDistanceFraction() const;

    static const char* className() { return "MTesselationParams"; }
    // The defaults a tesselate() call uses when the caller gives no parameters.
    static MTesselationParams fsDefaultTesselationParams;

private:
    TessFormat format_;
    PolyType output_;
    int triangleCount_;
    double stdChordHeightRatio_;
    double stdFractionalTolerance_;
    double stdMinEdgeLength_;
    bool subdivision_[kLastFlag];
    double fitTolerance_;
    double chordHeightRatio_;
    double minEdgeLength_;
    double maxEdgeLength_;
    int maxNumberPolys_;
    double maxSubdivisionLevel_;
    double minScreen_[2];
    MMatrix worldToScreen_;
    double maxUVRectangle_[2];
    double relativeFitTolerance_;
    double edgeSmoothFactor_;
    double delta3D_;
    IsoparmType uIsoparm_;
    IsoparmType vIsoparm_;
    int uNumber_;
    int vNumber_;
    double boundingBoxDiagonal_;
    double uDistanceFraction_;
    double vDistanceFraction_;
};

class MFnNurbsCurveData : public MFnGeometryData {
public:
    MFnNurbsCurveData();
    MFnNurbsCurveData(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    // An empty curve data object; a compute writes the curve an attribute holds.
    MObject create(MStatus* status = 0);
};

class MFnNurbsSurfaceData : public MFnGeometryData {
public:
    MFnNurbsSurfaceData();
    MFnNurbsSurfaceData(MObject& object, MStatus* ReturnStatus = 0);
    MFnNurbsSurfaceData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnNurbsSurfaceData();
    virtual MFn::Type type() const;
    static const char* className();
    // An empty surface data object; a compute fills the surface an attribute holds.
    MObject create(MStatus* ReturnStatus = 0);
};

class MFnSubdData : public MFnGeometryData {
public:
    MFnSubdData();
    MFnSubdData(MObject& object, MStatus* ReturnStatus = 0);
    MFnSubdData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnSubdData();
    virtual MFn::Type type() const;
    static const char* className();
    // An empty subdivision surface data object; a compute fills the surface an attribute holds.
    MObject create(MStatus* ReturnStatus = 0);
};

class MFnSphereData : public MFnData {
public:
    MFnSphereData();
    MFnSphereData(MObject& object, MStatus* ReturnStatus = 0);
    MFnSphereData(const MObject& object, MStatus* ReturnStatus = 0);
    virtual ~MFnSphereData();
    virtual MFn::Type type() const;
    static const char* className();

    MObject create(double rad = 1, MStatus* ReturnStatus = 0);
    double radius(MStatus* ReturnStatus = 0) const;
    MStatus setRadius(double rad);
};

class MFnNurbsCurve : public MFnBase {
public:
    enum Form { kInvalid = 0, kOpen, kClosed, kPeriodic, kLast };
    MFnNurbsCurve();
    MFnNurbsCurve(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    static const char* className() { return "MFnNurbsCurve"; }
    MStatus getPointAtParam(double param, MPoint& out, MSpace::Space space = MSpace::kObject) const;
    MVector tangent(double param, MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MVector normal(double param, MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    double length(double tolerance = 1.0e-3, MStatus* status = 0) const;
    double findParamFromLength(double partLength, MStatus* status = 0) const;
    double findParamFromLength(double partLength, double tolerance, MStatus* status = 0) const;
    double findLengthFromParam(double param, MStatus* status = 0) const;
    MPoint closestPoint(const MPoint& to, double* param = 0, double tolerance = 1.0e-3, MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    // The guess flag is accepted for signature parity; the host search never needs a start parameter.
    MPoint closestPoint(const MPoint& to, bool paramAsGuess, double* param = 0, double tolerance = 1.0e-3,
                        MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    MStatus getParamAtPoint(const MPoint& at, double& param, MSpace::Space space = MSpace::kObject) const;
    MStatus getParamAtPoint(const MPoint& at, double& param, double tolerance, MSpace::Space space = MSpace::kObject) const;

    // A curve made here keeps its own CVs and knots, so its knots can be read and edited; a curve the host handed over
    // answers only what the host can: its knots are not available.
    MObject create(const MPointArray& controlVertices, const MDoubleArray& knotSequences, unsigned int degree, Form agForm,
                   bool create2D, bool createRational, const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    // Interpolates the edit points, chord length or uniform by uniformParam.
    MObject createWithEditPoints(const MPointArray& editPoints, unsigned int degree, Form agForm, bool create2D,
                                 bool createRational, bool uniformParam, const MObject& parentOrOwner = MObject::kNullObj,
                                 MStatus* status = 0);
    // From source curves: the kit copies the first, as the host has no loft.
    MObject create(const MObjectArray& sources, const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    // A copy; a host curve's knots are assumed uniform between its ends.
    MObject copy(const MObject& source, const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    // Reverses the CVs and the knot vector.
    MStatus reverse(bool constructionHistory = false);
    // Gives the first and last knots the multiplicity degree + 1.
    MStatus makeMultipleEndKnots();
    // The CV as a component object, as the reference returns one.
    MObject cv(unsigned int index, MStatus* status = 0) const;
    MStatus getCV(unsigned int index, MPoint& pt, MSpace::Space space = MSpace::kObject) const;
    MStatus setCV(unsigned int index, const MPoint& pt, MSpace::Space space = MSpace::kObject);
    Form form(MStatus* status = 0) const;
    int degree(MStatus* status = 0) const;
    int numCVs(MStatus* status = 0) const;
    int numSpans(MStatus* status = 0) const;
    int numKnots(MStatus* status = 0) const;
    MStatus getKnotDomain(double& start, double& end) const;
    MStatus getKnots(MDoubleArray& array) const;
    MStatus setKnots(const MDoubleArray& array, unsigned int startIndex, unsigned int endIndex);
    MStatus setKnot(unsigned int index, double param);
    // The CVs in the range as one component object.
    MObject cvs(unsigned int startIndex, unsigned int endIndex, MStatus* status = 0) const;
    MStatus getCVs(MPointArray& array, MSpace::Space space = MSpace::kObject) const;
    MStatus setCVs(const MPointArray& array, MSpace::Space space = MSpace::kObject);
    double knot(unsigned int index, MStatus* status = 0) const;
    // Removes the knot at the parameter, and with it one CV; the shape is not refitted.
    MStatus removeKnot(double atThisParam, bool removeAll = false);
    bool isPointOnCurve(const MPoint& point, double tolerance = 1.0e-3, MSpace::Space space = MSpace::kObject,
                        MStatus* status = 0) const;
    bool isParamOnCurve(double param, MStatus* status = 0) const;
    // Position, first and optional second derivative at the parameter.
    MStatus getDerivativesAtParm(double param, MPoint& pos, MVector& dU, MSpace::Space space,
                                 MVector* dUU = 0) const;
    bool isPlanar(MVector* planeNormal = 0, MStatus* status = 0) const;
    double distanceToPoint(const MPoint& pt, MSpace::Space space = MSpace::kObject, MStatus* status = 0) const;
    // The area a closed curve encloses; zero for an open one.
    double area(double tolerance = 1.0e-3, MStatus* status = 0) const;
    bool hasHistoryOnCreate(MStatus* status = 0) const;
    MStatus updateCurve();
    // Samples the curve into the requested spans; the endpoints stay put, the shape between them is approximate.
    MObject rebuild(unsigned int spans, unsigned int degree = 3, unsigned int keepRange = 1, unsigned int endKnots = 0,
                    bool keepEndPoints = true, bool keepTangents = true, bool keepControlPoints = false,
                    float tolerance = 0.01f, MStatus* status = 0) const;

private:
    AzCurve* azCurve(MStatus* status = 0) const;
    az::CurveData* azLocal() const;
};

// What the reference takes to speed up ray casts; Aztek's are not tuned by it.
class MMeshIsectAccelParams {
public:
    MMeshIsectAccelParams() {}
};

// The smooth mesh display settings. The kit keeps the values; the host has no subdivision surface behind them.
class MMeshSmoothOptions {
public:
    enum SubdivisionType { kInvalidSubdivision = -1, kCatmullClark = 0, kOpenSubdivCatmullClarkUniform = 2,
                           kOpenSubdivCatmullClarkAdaptive, kLastSubdivision };
    enum BoundaryRule { kInvalid = -1, kLegacy = 0, kCreaseAll, kCreaseEdge, kLast };
    enum OpenSubdivVertexBoundary { kInvalidBoundary = -1, kNone = 0, kSharpEdgesAndCorners, kSharpEdges, kAlwaysSharp,
                                    kLastBoundary };
    enum OpenSubdivCreaseMethod { kInvalidCreaseMethod = -1, kNormal = 0, kChaikin, kLastCreaseMethod };
    MMeshSmoothOptions();
    virtual ~MMeshSmoothOptions();
    void setDivisions(int numDivisions, MStatus* status = 0);
    int divisions(MStatus* status = 0) const;
    void setSmoothness(float smoothness, MStatus* status = 0);
    float smoothness(MStatus* status = 0) const;
    void setSmoothUVs(bool smoothUVs, MStatus* status = 0);
    bool smoothUVs(MStatus* status = 0) const;
    void setPropEdgeHardness(bool propEdgeHardness, MStatus* status = 0);
    bool propEdgeHardness(MStatus* status = 0) const;
    void setKeepBorderEdge(bool keepBorderEdge, MStatus* status = 0);
    bool keepBorderEdge(MStatus* status = 0) const;
    void setKeepHardEdge(bool keepHardEdge, MStatus* status = 0);
    bool keepHardEdge(MStatus* status = 0) const;
    void setBoundaryRule(BoundaryRule rule, MStatus* status = 0);
    BoundaryRule boundaryRule(MStatus* status = 0) const;
    void setOpenSubdivVertexBoundary(OpenSubdivVertexBoundary rule, MStatus* status = 0);
    OpenSubdivVertexBoundary openSubdivVertexBoundary(MStatus* status = 0) const;
    void setOpenSubdivFaceVaryingBoundary(OpenSubdivVertexBoundary smoothing, MStatus* status = 0);
    OpenSubdivVertexBoundary openSubdivFaceVaryingBoundary(MStatus* status = 0) const;
    void setOpenSubdivSmoothTriangles(bool smoothTriangles, MStatus* status = 0);
    bool openSubdivSmoothTriangles(MStatus* status = 0);
    void setOpenSubdivCreaseMethod(OpenSubdivCreaseMethod method, MStatus* status = 0);
    OpenSubdivCreaseMethod openSubdivCreaseMethod(MStatus* status = 0) const;
    void setSubdivisionType(SubdivisionType subdivision, MStatus* status = 0);
    SubdivisionType subdivisionType(MStatus* status = 0) const;
    void copy(const MMeshSmoothOptions& other);
    static const char* className() { return "MMeshSmoothOptions"; }

    // The kit's own: the values as last set.
    int azDivisions;
    float azSmoothness;
    bool azSmoothUVs, azPropEdgeHardness, azKeepBorderEdge, azKeepHardEdge, azSmoothTriangles;
    BoundaryRule azBoundaryRule;
    OpenSubdivVertexBoundary azVertexBoundary, azFaceVaryingBoundary;
    OpenSubdivCreaseMethod azCreaseMethod;
    SubdivisionType azSubdivisionType;
};

// Over mesh data, or over a mesh shape in the scene by its node or path; world space is the shape's when it has one.
class MFnMesh : public MFnDagNode {
public:
    MFnMesh();
    MFnMesh(const MObject& o, MStatus* status = 0);
    MFnMesh(const MDagPath& path, MStatus* status = 0);
    virtual MFn::Type type() const;
    static const char* className() { return "MFnMesh"; }
    enum MColorRepresentation { kAlpha = 1, kRGB = 3, kRGBA = 4 };
    enum SplitPlacement { kOnEdge, kInternalPoint, kInvalid };
    enum BoolOperation { kUnion = 1, kDifference, kIntersection };
    // A mesh made here: its points, faces and optional per-corner UVs.
    MObject create(int numVertices, int numPolygons, const MPointArray& vertexArray, const MIntArray& polygonCounts,
                   const MIntArray& polygonConnects, const MObject& parentOrOwner = MObject::kNullObj,
                   MStatus* status = 0);
    MObject create(int numVertices, int numPolygons, const MPointArray& vertexArray, const MIntArray& polygonCounts,
                   const MIntArray& polygonConnects, const MFloatArray& uArray, const MFloatArray& vArray,
                   const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    MObject create(int numVertices, int numPolygons, const MFloatPointArray& vertexArray, const MIntArray& polygonCounts,
                   const MIntArray& polygonConnects, const MObject& parentOrOwner = MObject::kNullObj,
                   MStatus* status = 0);
    // The same with a choice of double storage, and the float points with their UVs.
    MObject create(int numVertices, int numPolygons, const MPointArray& vertexArray, const MIntArray& polygonCounts,
                   const MIntArray& polygonConnects, bool storeDoubles, const MObject& parentOrOwner = MObject::kNullObj,
                   MStatus* status = 0);
    MObject create(int numVertices, int numPolygons, const MFloatPointArray& vertexArray, const MIntArray& polygonCounts,
                   const MIntArray& polygonConnects, const MFloatArray& uArray, const MFloatArray& vArray,
                   const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    // A mesh given by its edges: the faces are the edge loops the calls describe.
    MObject create(const MFloatPointArray& vertexArray, const MIntArray& edges, const MIntArray& edgeConnectsCount,
                   const MIntArray& edgeFaceConnects, const MIntArray& edgeFaceDesc,
                   const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    MObject create(const MPointArray& vertexArray, const MIntArray& edges, const MIntArray& edgeConnectsCount,
                   const MIntArray& edgeFaceConnects, const MIntArray& edgeFaceDesc, bool storeDoubles,
                   const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    int numVertices(MStatus* status = 0) const;
    int numPolygons(MStatus* status = 0) const;
    int numEdges(MStatus* status = 0) const;
    int numFaceVertices(MStatus* status = 0) const;
    int polygonVertexCount(int polygon, MStatus* status = 0) const;
    MStatus getPolygonVertices(int polygon, MIntArray& out) const;
    MStatus getVertices(MIntArray& counts, MIntArray& connects) const;
    MStatus getPoint(int vertex, MPoint& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getPoints(MPointArray& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getPoints(MFloatPointArray& out, MSpace::Space space = MSpace::kObject) const;
    MStatus setPoint(int vertex, const MPoint& p, MSpace::Space space = MSpace::kObject);
    MStatus setPoints(MPointArray& pts, MSpace::Space space = MSpace::kObject);
    MStatus setPoints(MFloatPointArray& pts, MSpace::Space space = MSpace::kObject);
    MStatus getVertexNormal(int vertex, MVector& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getVertexNormal(int vertex, bool angleWeighted, MVector& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getVertexNormals(bool angleWeighted, MFloatVectorArray& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getNormals(MFloatVectorArray& out, MSpace::Space space = MSpace::kObject) const;
    int numNormals(MStatus* status = 0) const;
    const float* getRawNormals(MStatus* status) const;
    MStatus setNormals(MFloatVectorArray& normals, MSpace::Space space = MSpace::kObject);
    MStatus getFaceVertexNormal(int faceIndex, int vertexIndex, MVector& normal,
                                MSpace::Space space = MSpace::kObject) const;
    MStatus getFaceVertexNormals(int faceIndex, MFloatVectorArray& normals,
                                 MSpace::Space space = MSpace::kObject) const;
    MStatus getNormalIds(MIntArray& normalIdCounts, MIntArray& normalIds) const;
    MStatus getFaceNormalIds(int faceIndex, MIntArray& normals) const;
    MStatus setFaceVertexNormal(MVector& normal, int faceIndex, int vertexIndex,
                                MSpace::Space space = MSpace::kObject, MDGModifier* modifier = 0);
    MStatus setVertexNormal(MVector& normal, int vertexIndex, MSpace::Space space = MSpace::kObject,
                            MDGModifier* modifier = 0);
    MStatus setFaceVertexNormals(MVectorArray& normalArray, MIntArray& faceList, MIntArray& vertexList,
                                 MSpace::Space space = MSpace::kObject);
    MStatus setVertexNormals(MVectorArray& normalArray, MIntArray& vertexList, MSpace::Space space = MSpace::kObject);
    bool isNormalLocked(int normalId, MStatus* status = 0) const;
    MStatus lockVertexNormals(MIntArray& vertexList);
    MStatus lockFaceVertexNormals(MIntArray& faceList, MIntArray& vertexList);
    MStatus unlockVertexNormals(MIntArray& vertexList);
    MStatus unlockFaceVertexNormals(MIntArray& faceList, MIntArray& vertexList);
    int getTangentId(int faceIndex, int vertexIndex, MStatus* status = 0) const;
    MStatus getTangents(MFloatVectorArray& tangents, MSpace::Space space = MSpace::kObject,
                        const MString* uvSet = 0) const;
    MStatus getFaceVertexTangent(int faceIndex, int vertexIndex, MVector& tangent,
                                 MSpace::Space space = MSpace::kObject, const MString* uvSet = 0) const;
    MStatus getFaceVertexTangents(int faceIndex, MFloatVectorArray& tangents,
                                  MSpace::Space space = MSpace::kObject, const MString* uvSet = 0) const;
    MStatus getBinormals(MFloatVectorArray& binormals, MSpace::Space space = MSpace::kObject,
                         const MString* uvSet = 0) const;
    MStatus getFaceVertexBinormal(int faceIndex, int vertexIndex, MVector& binormal,
                                  MSpace::Space space = MSpace::kObject, const MString* uvSet = 0) const;
    MStatus getFaceVertexBinormals(int faceIndex, MFloatVectorArray& binormals,
                                   MSpace::Space space = MSpace::kObject, const MString* uvSet = 0) const;
    bool isRightHandedTangent(int tangentId, const MString* uvSetName = 0, MStatus* status = 0) const;
    // Each face as a fan from its first corner: n - 2 triangles for n corners.
    MStatus getTriangles(MIntArray& triangleCounts, MIntArray& triangleVertices) const;
    MStatus getPolygonTriangleVertices(int polygon, int triangle, int vertices[3]) const;
    MStatus getClosestPoint(const MPoint& to, MPoint& out, MSpace::Space space = MSpace::kObject, int* closestPolygon = 0) const;
    MStatus getClosestNormal(const MPoint& to, MVector& out, MSpace::Space space = MSpace::kObject, int* closestPolygon = 0) const;
    static MMeshIsectAccelParams uniformGridParams(int xDiv, int yDiv, int zDiv);
    static MMeshIsectAccelParams autoUniformGridParams();
    static MString globalIntersectionAcceleratorsInfo();
    static void clearGlobalIntersectionAcceleratorInfo();
    // The nearest place a ray meets the mesh. The ids, sorting and acceleration arguments are taken and not used: every
    // face is tried.
    bool closestIntersection(const MFloatPoint& raySource, const MFloatVector& rayDirection, const MIntArray* faceIds, const MIntArray* triIds, bool idsSorted, MSpace::Space space, float maxParam, bool testBothDirections, MMeshIsectAccelParams* accelParams, MFloatPoint& hitPoint, float* hitRayParam, int* hitFace, int* hitTriangle, float* hitBary1, float* hitBary2, float tolerance = 1.0e-6f, MStatus* status = 0);

    MStatus getEdgeVertices(int edge, int2& vertices) const;
    MStatus getPolygonNormal(int polygon, MVector& out, MSpace::Space space = MSpace::kObject) const;
    int numUVs(MStatus* status = 0) const;
    int numUVs(const MString& uvSet, MStatus* status = 0) const;
    MStatus getUVs(MFloatArray& u, MFloatArray& v, const MString* uvSet = 0) const;
    MStatus getPolygonUV(int polygon, int corner, float& u, float& v, const MString* uvSet = 0) const;
    MStatus getPolygonUVid(int polygon, int corner, int& uvId, const MString* uvSet = 0) const;
    int numUVSets(MStatus* status = 0) const;
    MString createUVSetWithName(const MString& uvSetName, MDGModifier* modifier = 0, MStatus* status = 0,
                                const MUintArray* instances = 0);
    MString copyUVSetWithName(const MString& fromName, const MString& toName, MDGModifier* modifier = 0,
                              MStatus* status = 0);
    MStatus createUVSet(MString& uvSetName, MDGModifier* modifier = 0, const MUintArray* instances = 0);
    MStatus createUVSetDataMesh(MString& uvSetName);
    MStatus copyUVSet(const MString& fromName, MString& toName, MDGModifier* modifier = 0);
    MStatus getCurrentUVSetName(MString& setName, int instance = -1) const;
    MStatus renameUVSet(const MString& origName, const MString& newName, MDGModifier* modifier = 0);
    MStatus deleteUVSet(const MString& setName, MDGModifier* modifier = 0, MSelectionList* currentSelection = 0);
    MStatus setCurrentUVSetName(const MString& setName, MDGModifier* modifier = 0, MSelectionList* currentSelection = 0);
    MString currentUVSetName(MStatus* status = 0, int instance = -1) const;
    MStatus getUVSetNames(MStringArray& setNames) const;
    MStatus getUVSetFamilyNames(MStringArray& familyNames) const;
    MStatus getUVSetsInFamily(const MString& familyName, MStringArray& setNames) const;
    bool isUVSetPerInstance(const MString& name, MStatus* status = 0) const;
    MStatus getFaceUVSetNames(int polygonId, MStringArray& setNames) const;
    MStatus getAssociatedUVSetTextures(const MString uvSetName, MObjectArray& textures) const;
    MStatus getAssociatedUVSetInstances(const MString& uvSetName, MIntArray& instances) const;
    MStatus setUVs(const MFloatArray& uArray, const MFloatArray& vArray, const MString* uvSet = 0);
    MStatus setSomeUVs(const MIntArray& uvIds, const MFloatArray& uArray, const MFloatArray& vArray,
                       const MString* uvSet = 0);
    MStatus setUV(int uvId, float u, float v, const MString* uvSet = 0);
    MStatus getUV(int uvId, float& u, float& v, const MString* uvSet = 0) const;
    MStatus getPointAtUV(int polygonId, MPoint& closestPoint, float2& uvPoint, MSpace::Space space = MSpace::kObject,
                         const MString* uvSet = 0, float tolerance = 0.0f);
    MStatus getPointsAtUV(MIntArray& polygonIds, MPointArray& points, const float2& uvPoint,
                          MSpace::Space space = MSpace::kObject, const MString* uvSet = 0,
                          float tolerance = 0.0f) const;
    MStatus getUVAtPoint(MPoint& pt, float2& uvPoint, MSpace::Space space = MSpace::kObject,
                         const MString* uvSet = 0, int* closestPolygon = 0);
    MStatus getAxisAtPoint(MPoint& pt, MVector& normal, MVector& uTangent, MVector& vTangent,
                           MSpace::Space space = MSpace::kObject, const MString* uvSet = 0,
                           int* closestPolygon = 0);
    MStatus assignUV(int polygonId, int vertexIndex, int uvId, const MString* uvSet = 0);
    MStatus assignUVs(const MIntArray& uvCounts, const MIntArray& uvIds, const MString* uvSet = 0);
    MStatus clearUVs(const MString* uvSet = 0);
    MStatus getAssignedUVs(MIntArray& uvCounts, MIntArray& uvIds, const MString* uvSet = 0) const;
    MStatus getUvShellsIds(MIntArray& uvShellIds, unsigned int& nbUvShells, const MString* uvSet = 0) const;
    MStatus getPinUVs(MUintArray& pinIds, MDoubleArray& pinData, const MString* uvSet = 0) const;
    MStatus setPinUVs(const MUintArray& pinIds, const MDoubleArray& pinData, const MString* uvSet = 0);
    bool isPolygonUVReversed(int polygonId, const MString* uvSet = 0, MStatus* status = 0) const;

    // Topology editing: local to the mesh data, with the faces rebuilt around the changed corners.
    MObject addPolygon(const MPointArray& vertexArray, bool mergeVertices = true, double pointTolerance = 1.0e-5,
                       const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    MObject addPolygon(const MPointArray& vertexArray, int& faceIndex, bool mergeVertices = true,
                       double pointTolerance = 1.0e-5, const MObject& parentOrOwner = MObject::kNullObj,
                       MStatus* status = 0);
    MObject addPolygon(const MPointArray& vertexArray, const MIntArray& loopCounts, int& faceIndex,
                       bool mergeVertices = true, double pointTolerance = 1.0e-5,
                       const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    // Holes are kept with their face; the kit's face iteration does not walk them.
    MStatus addHoles(int faceIndex, const MPointArray& vertexArray, const MIntArray& loopCounts,
                     bool mergeVertices = true, double pointTolerance = 1.0e-5);
    MStatus deleteFace(int index, MDGModifier* modifier = 0);
    MStatus deleteEdge(int index, MDGModifier* modifier = 0);
    MStatus deleteVertex(int index, MDGModifier* modifier = 0);
    // Splits along the listed edges; internal points are taken and not placed.
    MStatus split(MIntArray& placements, MIntArray& edgeList, MFloatArray& edgeFactors,
                  MFloatPointArray& internalPoints);
    MStatus subdivideFaces(MIntArray& faceList, int divisionCount);
    MStatus subdivideEdges(MIntArray& edgeList, int divisionCount);
    MStatus extrudeFaces(MIntArray& faceList, int extrusionCount, MFloatVector* translation, bool extrudeTogether,
                         float thickness = 0.0f, float offset = 0.0f);
    MStatus extrudeEdges(MIntArray& edgeList, int extrusionCount, MFloatVector* translation, bool extrudeTogether,
                         float thickness = 0.0f, float offset = 0.0f);
    MStatus duplicateFaces(MIntArray& faceList, MFloatVector* translation);
    MStatus extractFaces(MIntArray& faceList, MFloatVector* translation);
    // Collapses the connected faces into one; a set without shared edges is left alone.
    MStatus collapseFaces(MIntArray& faceList);
    MStatus collapseEdges(MIntArray& edgeList);
    // A copy with the display options applied; the host has no smooth mesh to ask for.
    MObject generateSmoothMesh(const MObject& parentOrOwner = MObject::kNullObj, MMeshSmoothOptions* options = 0,
                               MStatus* status = 0);
    MObject generateSmoothMesh(MObject parentOrOwner, MStatus* status);
    MStatus getSmoothMeshDisplayOptions(MMeshSmoothOptions& options) const;
    MStatus setSmoothMeshDisplayOptions(const MMeshSmoothOptions& options);

    // The deprecated placement form, kept for source compatibility.
    MObject addPolygon(MPointArray& vertexArray, double polyTolerance, bool mergeVertices = true,
                       double pointTolerance = 1.0e-10, bool forceGeometry = true,
                       const MObject& parentOrOwner = MObject::kNullObj, MStatus* status = 0);

    // Triangle offsets and the count and lookup of the color sets.
    MStatus getTriangleOffsets(MIntArray& triangleCounts, MIntArray& triangleIndices) const;
    int numColors(MStatus* status = 0) const;
    int numColors(const MString& colorSet, MStatus* status = 0) const;
    bool hasColorChannels(const MString& colorSet, MStatus* status = 0) const;
    bool hasAlphaChannels(const MString& colorSet, MStatus* status = 0) const;
    MColorRepresentation getColorRepresentation(const MString& colorSet, MStatus* status = 0) const;
    bool isColorClamped(const MString& colorSet, MStatus* status = 0) const;
    MStatus setIsColorClamped(const MString& colorSet, bool clamped);

    // Boolean operations. The kit has no solid modeling kernel, so they report kNotImplemented and leave the mesh alone.
    MStatus booleanOp(BoolOperation op, MFnMesh& mesh1, MFnMesh& mesh2);
    MStatus booleanOps(BoolOperation op, const MObjectArray& meshes, bool useLegacy = false);

    // Every ray hit, with the accelerator argument taken and not used.
    bool anyIntersection(const MFloatPoint& raySource, const MFloatVector& rayDirection, const MIntArray* faceIds,
                         const MIntArray* triIds, bool idsSorted, MSpace::Space space, float maxParam,
                         bool testBothDirections, MMeshIsectAccelParams* accelerator, MFloatPoint& hitPoint,
                         float* hitRayParam, int* hitFace, int* hitTriangle, float* hitBary1, float* hitBary2,
                         float tolerance = 1.0e-6f, MStatus* status = 0);
    bool allIntersections(const MFloatPoint& raySource, const MFloatVector& rayDirection, const MIntArray* faceIds,
                          const MIntArray* triIds, bool idsSorted, MSpace::Space space, float maxParam,
                          bool testBothDirections, MMeshIsectAccelParams* accelerator, bool sortHits,
                          MFloatPointArray& hitPoints, MFloatArray* hitRayParams, MIntArray* hitFaces,
                          MIntArray* hitTriangles, MFloatArray* hitBary1, MFloatArray* hitBary2,
                          float tolerance = 1.0e-6f, MStatus* status = 0);
    MStatus sortIntersectionFaceTriIds(MIntArray* faceIds, MIntArray* triIds);
    MStatus freeCachedIntersectionAccelerator();
    MString cachedIntersectionAcceleratorInfo(MStatus* status = 0);
    bool intersect(const MPoint& raySource, const MVector& rayDirection, MPointArray& points,
                   double tolerance = 1.0e-10, MSpace::Space space = MSpace::kObject,
                   MIntArray* polygonIds = 0, MStatus* status = 0) const;
    bool intersect(MPoint& raySource, MVector& rayDirection, MPointArray& points, MStatus* status = 0) const;
    MStatus getClosestPointAndNormal(const MPoint& toThisPoint, MPoint& theClosestPoint, MVector& theNormal,
                                     MSpace::Space space = MSpace::kObject, int* closestPolygon = 0,
                                     MMeshIsectAccelParams* accelParams = 0) const;
    MStatus getClosestPoint(const MPoint& toThisPoint, MPoint& theClosestPoint, MSpace::Space space,
                            int* closestPolygon, MMeshIsectAccelParams* accelerator) const;
    MStatus getClosestNormal(const MPoint& toThisPoint, MVector& theNormal, MSpace::Space space,
                             int* closestPolygon, MMeshIsectAccelParams* accelerator) const;
    MStatus getClosestUVs(const float2& toThisUVPoint, MIntArray& uvIds, const MString* uvSet = 0) const;
    MStatus intersectFaceAtUV(const float2& toThisUVPoint, int& faceId, const MString* uvSet = 0) const;
    MStatus getConnectedShaders(unsigned int instanceNumber, MObjectArray& shaders, MIntArray& indices) const;
    MObject copy(const MObject& source, MObject parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    MStatus updateSurface();
    MStatus syncObject();
    const float* getRawPoints(MStatus* status) const;
    const double* getRawDoublePoints(MStatus* status) const;

    // Face, edge and vertex state.
    bool isPolygonConvex(int faceIndex, MStatus* status = 0) const;
    bool isEdgeSmooth(int edgeId, MStatus* status = 0) const;
    MStatus setEdgeSmoothing(int edgeId, bool smooth = true);
    MStatus setEdgeSmoothings(const MIntArray& edgeIds, const MIntArray& smooths);
    MStatus cleanupEdgeSmoothing();
    MStatus getCreaseEdges(MUintArray& edgeIds, MDoubleArray& creaseData) const;
    MStatus setCreaseEdges(const MUintArray& edgeIds, const MDoubleArray& creaseData);
    MUintArray getInvisibleFaces(MStatus* status = 0) const;
    MStatus setInvisibleFaces(const MUintArray& faceIds, bool makeVisible = false);
    MStatus getCreaseVertices(MUintArray& vertexIds, MDoubleArray& creaseData) const;
    MStatus setCreaseVertices(const MUintArray& vertexIds, const MDoubleArray& creaseData);

    // Color sets. A scene mesh's colors are kept with its function set, as the host has no color array to send them to.
    int numColorSets(MStatus* status = 0) const;
    MString createColorSetWithName(const MString& colorSetName, MDGModifier* modifier = 0,
                                   const MUintArray* instances = 0, MStatus* status = 0);
    MString createColorSetWithName(const MString& colorSetName, MDGModifier* modifier, MStatus* status);
    MStatus createColorSet(MString& colorSetName, MDGModifier* modifier = 0, const MUintArray* instances = 0);
    MStatus createColorSet(MString& colorSetName, MDGModifier* modifier, bool clamped, MColorRepresentation rep,
                           const MUintArray* instances = 0);
    MStatus getCurrentColorSetName(MString& setName, int instance = -1) const;
    MStatus deleteColorSet(const MString& colorSetName, MDGModifier* modifier = 0,
                           MSelectionList* currentSelection = 0);
    MStatus setCurrentColorSetName(const MString& setName, MDGModifier* modifier = 0,
                                   MSelectionList* currentSelection = 0);
    MString currentColorSetName(int instance = -1, MStatus* status = 0) const;
    MString currentColorSetName(MStatus* status) const;
    MStatus getColorSetNames(MStringArray& setNames) const;
    MStatus getColorSetFamilyNames(MStringArray& familyNames) const;
    MStatus getColorSetsInFamily(const MString& familyName, MStringArray& setNames) const;
    bool isColorSetPerInstance(const MString& name, MStatus* status = 0) const;
    MStatus getAssociatedColorSetInstances(const MString& setName, MIntArray& instances) const;
    MStatus setFaceColor(MColor& color, int index);
    MStatus setFaceColor(MColor& color, int index, MColorRepresentation rep);
    MStatus setVertexColor(MColor& color, int index, MDGModifier* modifier = 0);
    MStatus setVertexColor(MColor& color, int index, MDGModifier* modifier, MColorRepresentation rep);
    MStatus setFaceVertexColor(MColor& color, int faceIndex, int vertexIndex, MDGModifier* modifier = 0);
    MStatus setFaceVertexColor(MColor& color, int faceIndex, int vertexIndex, MDGModifier* modifier,
                               MColorRepresentation rep);
    MStatus setFaceVertexColor(int faceIndex, int localVertexIndex, MColor& color, MDGModifier* modifier = 0);
    MStatus setFaceVertexColor(int faceIndex, int localVertexIndex, MColor& color, MDGModifier* modifier,
                               MColorRepresentation rep);
    MStatus setFaceColors(MColorArray& colors, MIntArray& faceList);
    MStatus setFaceColors(MColorArray& colors, MIntArray& faceList, MColorRepresentation rep);
    MStatus setVertexColors(MColorArray& colors, MIntArray& vertexList, MDGModifier* modifier = 0);
    MStatus setVertexColors(MColorArray& colors, MIntArray& vertexList, MDGModifier* modifier,
                            MColorRepresentation rep);
    MStatus setFaceVertexColors(MColorArray& colors, MIntArray& faceList, MIntArray& vertexList,
                                MDGModifier* modifier = 0);
    MStatus setFaceVertexColors(MColorArray& colors, MIntArray& faceList, MIntArray& vertexList,
                                MDGModifier* modifier, MColorRepresentation rep);
    MStatus removeFaceColors(MIntArray& faceList);
    MStatus removeVertexColors(MIntArray& vertexList);
    MStatus removeFaceVertexColors(MIntArray& faceList, MIntArray& vertexList);
    MStatus getVertexColors(MColorArray& colors, const MString* colorSet = 0, const MColor* defaultUnsetColor = 0);
    MStatus getFaceVertexColors(MColorArray& colors, const MString* colorSet = 0, const MColor* defaultUnsetColor = 0);
    MStatus getFaceVertexColorIndex(int faceIndex, int localVertexIndex, int& colorIndex, const MString* colorSet = 0);
    MStatus setColors(const MColorArray& colors, const MString* colorSet = 0);
    MStatus setColors(const MColorArray& colors, const MString* colorSet, MColorRepresentation rep);
    MStatus setSomeColors(const MIntArray& colorIds, const MColorArray& colors, const MString* colorSet = 0);
    MStatus setSomeColors(const MIntArray& colorIds, const MColorArray& colors, const MString* colorSet,
                          MColorRepresentation rep);
    MStatus getColors(MColorArray& colors, const MString* colorSet = 0, const MColor* defaultUnsetColor = 0) const;
    MStatus getColorIndex(int faceIndex, int localVertexIndex, int& colorIndex, const MString* colorSet = 0);
    MStatus setColor(int colorId, const MColor& color, const MString* colorSet = 0);
    MStatus setColor(int colorId, const MColor& color, const MString* colorSet, MColorRepresentation rep);
    MStatus getColor(int colorId, MColor& color, const MString* colorSet = 0, const MColor* defaultUnsetColor = 0) const;
    MStatus assignColor(int polygonId, int vertexIndex, int colorId, const MString* colorSet = 0);
    MStatus assignColors(const MIntArray& colorIds, const MString* colorSet = 0);
    MStatus clearColors(const MString* colorSet = 0);
    bool displayColors(MStatus* status = 0) const;
    MStatus setDisplayColors(bool enable);

    // Holes and the boundary flags.
    int getHoles(MIntArray& holeInfoArray, MIntArray& holeVertexArray, MStatus* status = 0);
    bool onBoundary(int polygonId, MStatus* status = 0) const;

    // Blind data, kept with the mesh the function set works on.
    bool isBlindDataTypeUsed(int blindDataId, MStatus* status = 0) const;
    MStatus createBlindDataType(int blindDataId, MStringArray longNames, MStringArray shortNames,
                                MStringArray formatNames);
    bool hasBlindDataComponentId(int compID, MFn::Type compType, int blindDataId, MStatus* status = 0) const;
    bool hasBlindData(MFn::Type compType, int blindDataId, MStatus* status = 0) const;
    bool hasBlindDataComponentId(int compID, MFn::Type compType, MStatus* status = 0) const;
    bool hasBlindData(MFn::Type compType, MStatus* status = 0) const;
    MStatus getBlindDataTypes(MFn::Type compType, MIntArray& blindDataIds) const;
    MStatus getBlindDataAttrNames(int blindDataId, MStringArray& longNames, MStringArray& shortNames,
                                  MStringArray& formatNames) const;
    MStatus getFaceVertexBlindDataIndex(int faceIndex, int vertexIndex, int& blindDataIndex) const;
    MStatus getBlindDataFaceVertexIndices(int blindDataIndex, int& faceIndex, int& vertexIndex) const;
    MStatus getIntBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, int& data) const;
    MStatus getIntBlindData(MFn::Type compType, int blindDataId, MString attrName, MIntArray& compIDs,
                            MIntArray& data) const;
    MStatus getFloatBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, float& data) const;
    MStatus getFloatBlindData(MFn::Type compType, int blindDataId, MString attrName, MIntArray& compIDs,
                              MFloatArray& data) const;
    MStatus getDoubleBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, double& data) const;
    MStatus getDoubleBlindData(MFn::Type compType, int blindDataId, MString attrName, MIntArray& compIDs,
                               MDoubleArray& data) const;
    MStatus getBoolBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, bool& data) const;
    MStatus getBoolBlindData(MFn::Type compType, int blindDataId, MString attrName, MIntArray& compIDs,
                             MIntArray& data) const;
    MString stringBlindDataComponentId(int compID, MFn::Type compType, int blindDataId, MString attrName,
                                       MStatus* status = 0) const;
    MStatus getStringBlindData(MFn::Type compType, int blindDataId, MString attrName, MIntArray& compIDs,
                               MStringArray& data) const;
    MString binaryBlindDataComponentId(int compID, MFn::Type compType, int blindDataId, MString attrName,
                                       MStatus* status = 0) const;
    MStatus getBinaryBlindData(MFn::Type compType, int blindDataId, MString attrName, MIntArray& compIDs,
                               MStringArray& data) const;
    MStatus setIntBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, int data);
    MStatus setIntBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, int data);
    MStatus setIntBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MIntArray& data);
    MStatus setFloatBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, float data);
    MStatus setFloatBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, float data);
    MStatus setFloatBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MFloatArray& data);
    MStatus setDoubleBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, double data);
    MStatus setDoubleBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, double data);
    MStatus setDoubleBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MDoubleArray& data);
    MStatus setBoolBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, bool data);
    MStatus setBoolBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, bool data);
    MStatus setBoolBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MIntArray& data);
    MStatus setStringBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, MString data);
    MStatus setStringBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MString data);
    MStatus setStringBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MStringArray& data);
    MStatus setBinaryBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, MString data);
    MStatus setBinaryBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MString data);
    MStatus setBinaryBlindData(MIntArray& compIDs, MFn::Type compType, int blindDataId, MString attrName, MStringArray& data);
    MStatus setBinaryBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName, char* data, int length);
    MStatus clearBlindData(int compID, MFn::Type compType, int blindDataId, MString attrName);
    MStatus clearBlindData(MFn::Type compType, int blindDataId, MString attrName);
    MStatus clearBlindData(MFn::Type compType);
    MStatus clearBlindData(int compID, MFn::Type compType, int blindDataId);
    MStatus clearBlindData(MFn::Type compType, int blindDataId);
    static MString componentTypeName(MFn::Type compType, MStatus& status);
    static MFn::Type componentTypeFromName(const MString& assocName);
    void setCheckSamePointTwice(bool check = true);
    bool getCheckSamePointTwice();
    MStatus createInPlace(int numVertices, int numPolygons, const MFloatPointArray& vertexArray,
                          const MIntArray& polygonCounts, const MIntArray& polygonConnects);
    MStatus copyInPlace(const MObject& source);
    static MStatus polyTriangulate(const float* pointsAndHoles, unsigned int pointsCount, unsigned int outerPointsCount,
                                   unsigned int holesCount, bool considerNormal, const float* normals,
                                   unsigned short* triangles, int& trianglesCount);
    static MStatus polyTriangulate(const MFloatPointArray& points, const MIntArray& holes,
                                   unsigned int outerPointsCount, const MFloatVectorArray& normals, MIntArray& triangles);
    const adsk::Data::Associations* metadata(MStatus* status = 0) const;
    MStatus setMetadata(const adsk::Data::Associations& metadata);
    MStatus validateMetadata(MString& errors) const;

    // The kit's own: the matrix world space adds, when the mesh is a shape's.
    bool azWorld(MMatrix& out) const;
    // Each corner's edge, face by face: the edge from its point to the next.
    MStatus azCornerEdges(MIntArray& out) const;

private:
    mutable MMeshSmoothOptions smoothOptions_;
    mutable std::vector<float> rawNormals_;
    mutable std::vector<float> rawPointsF_;
    mutable std::vector<double> rawPointsD_;
    std::shared_ptr<az::MeshData> azMesh(MStatus* status = 0) const;
    std::shared_ptr<az::MeshData> nodeMesh_;
    int64_t node_ = -1;
};

// A NURBS surface shape in the scene, read through the host. Parameters are the surface's own; CVs go along V first for
// each U, as the reference orders them.
// A point found on a NURBS surface, with its parameter pair.
class MPointOnNurbs {
public:
    MPointOnNurbs();
    MPointOnNurbs(const MPointOnNurbs& other);
    MPointOnNurbs& operator=(const MPointOnNurbs& other);
    MPoint& getPoint();
    MPoint& getUV();

private:
    friend class MNurbsIntersector;
    MPoint point_;
    MPoint uv_;
};

// Closest-point and ray queries on a NURBS surface. The surface is sampled for rays; closest points use the surface's
// own search. The matrix maps the surface's space to the space the queries are in.
class MNurbsIntersector {
public:
    MNurbsIntersector();
    virtual ~MNurbsIntersector();
    MStatus create(MObject& nurbsObject, const MMatrix& matrix = MMatrix::identity);
    bool isCreated() const;
    MStatus getClosestPoint(const MPoint& point, MPointOnNurbs& nurbsPoint, double maxDistance = DBL_MAX) const;
    MStatus getIntersects(const MPoint& rayStartingPoint, const MVector& alongThisDirection, MDoubleArray& uArray,
                          MDoubleArray& vArray, MPointArray& points, double tolerance) const;
    MStatus getIntersect(const MPoint& rayStartingPoint, const MVector& alongThisDirection, double& u, double& v,
                         MPoint& pointOfIntersection, double tolerance) const;
    static const char* className();

private:
    MObject surface_;
    MMatrix matrix_;
    bool created_;
};

// A NURBS surface's trim boundaries: each region is a list of boundary curves in parameter space.
class MTrimBoundaryArray {
public:
    typedef std::vector<MObjectArray>::iterator Iterator;
    typedef std::vector<MObjectArray>::const_iterator ConstIterator;

    MTrimBoundaryArray();
    MTrimBoundaryArray(const MTrimBoundaryArray& other);
    ~MTrimBoundaryArray();
    MStatus reserve(unsigned int length);
    unsigned int length() const;
    unsigned int size() const;
    const MObjectArray& operator[](unsigned int index) const;
    const MObjectArray& get(unsigned int index) const;
    MStatus set(const MObjectArray& boundary, unsigned int index);
    MStatus insert(const MObjectArray& boundary, unsigned int index);
    MStatus append(const MObjectArray& boundary);
    MStatus remove(unsigned int index);
    MStatus clear();
    MObject getMergedBoundary(unsigned int index, MStatus* status = 0) const;
    Iterator begin() { return boundaries_.begin(); }
    Iterator end() { return boundaries_.end(); }
    ConstIterator begin() const { return boundaries_.begin(); }
    ConstIterator end() const { return boundaries_.end(); }
    ConstIterator cbegin() const { return boundaries_.cbegin(); }
    ConstIterator cend() const { return boundaries_.cend(); }
    static const char* className() { return "MTrimBoundaryArray"; }

private:
    std::vector<MObjectArray> boundaries_;
};

// A NURBS surface: a shape in the scene or a surface the kit owns. A surface made by create() or copy() keeps its CVs,
// knots, weights, trims and UV assignments so it can be edited; a scene surface answers the same queries from the host's
// data, which carries CV positions but not weights, so an edit or trim call on a scene surface reports failure rather
// than changing only a copy.
class MFnNurbsSurface : public MFnDagNode {
public:
    enum Form { kInvalid = 0, kOpen, kClosed, kPeriodic, kLast };
    enum BoundaryType { kInvalidBoundary = 0, kOuter, kInner, kSegment, kClosedSegment };
    MFnNurbsSurface();
    MFnNurbsSurface(MObject& object, MStatus* ReturnStatus = 0);
    MFnNurbsSurface(const MObject& object, MStatus* ReturnStatus = 0);
    MFnNurbsSurface(const MDagPath& object, MStatus* ret = 0);
    virtual ~MFnNurbsSurface();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnNurbsSurface"; }

    MObject create(const MPointArray& controlVertices, const MDoubleArray& uKnotSequences, const MDoubleArray& vKnotSequences,
                   unsigned int degreeInU, unsigned int degreeInV, Form formU, Form formV, bool createRational,
                   MObject parentOrOwner = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MObject copy(const MObject& source, MObject parentOrOwner = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MObject getDataObject() const;
    MObject cv(unsigned int indexU, unsigned int indexV, MStatus* ReturnStatus = 0);
    MObject cvsInU(unsigned int startIndex, unsigned int endIndex, unsigned int rowIndex, MStatus* ReturnStatus = 0);
    MObject cvsInV(unsigned int startIndex, unsigned int endIndex, unsigned int rowIndex, MStatus* ReturnStatus = 0);
    MStatus getCVs(MPointArray& array, MSpace::Space space = MSpace::kObject) const;
    MStatus setCVs(const MPointArray& array, MSpace::Space space = MSpace::kObject);
    MStatus getCV(unsigned int indexU, unsigned int indexV, MPoint& pnt, MSpace::Space space = MSpace::kObject) const;
    MStatus setCV(unsigned int indexU, unsigned int indexV, MPoint& pnt, MSpace::Space space = MSpace::kObject) const;
    Form formInU(MStatus* ReturnStatus = 0) const;
    Form formInV(MStatus* ReturnStatus = 0) const;
    bool isBezier(MStatus* ReturnStatus = 0) const;
    bool isUniform(MStatus* ReturnStatus = 0) const;
    bool isKnotU(double param, MStatus* ReturnStatus = 0) const;
    bool isKnotV(double param, MStatus* ReturnStatus = 0) const;
    bool isParamOnSurface(double paramU, double paramV, MStatus* ReturnStatus = 0) const;
    MStatus getKnotDomain(double& startU, double& endU, double& startV, double& endV) const;
    int degreeU(MStatus* ReturnStatus = 0) const;
    int degreeV(MStatus* ReturnStatus = 0) const;
    int numSpansInU(MStatus* ReturnStatus = 0) const;
    int numSpansInV(MStatus* ReturnStatus = 0) const;
    int numNonZeroSpansInU(MStatus* ReturnStatus = 0) const;
    int numNonZeroSpansInV(MStatus* ReturnStatus = 0) const;
    int numCVsInU(MStatus* ReturnStatus = 0) const;
    int numCVsInV(MStatus* ReturnStatus = 0) const;
    int numKnotsInU(MStatus* ReturnStatus = 0) const;
    int numKnotsInV(MStatus* ReturnStatus = 0) const;
    MStatus getKnotsInU(MDoubleArray& array) const;
    MStatus getKnotsInV(MDoubleArray& array) const;
    MStatus setKnotsInU(const MDoubleArray& array, unsigned int startIndex, unsigned int endIndex);
    MStatus setKnotsInV(const MDoubleArray& array, unsigned int startIndex, unsigned int endIndex);
    double knotInU(unsigned int index, MStatus* ReturnStatus = 0) const;
    double knotInV(unsigned int index, MStatus* ReturnStatus = 0) const;
    MStatus setKnotInU(unsigned int index, double param);
    MStatus setKnotInV(unsigned int index, double param);
    MStatus removeKnotInU(double atThisParam, bool removeAll = false);
    MStatus removeKnotInV(double atThisParam, bool removeAll = false);
    MStatus removeOneKnotInU(double atThisParam);
    MStatus removeOneKnotInV(double atThisParam);
    MVector normal(double paramInU, double paramInV, MSpace::Space space = MSpace::kObject,
                   MStatus* ReturnStatus = 0) const;
    MStatus getTangents(double paramInU, double paramInV, MVector& vectorInU, MVector& vectorInV,
                        MSpace::Space space = MSpace::kObject) const;
    MStatus getDerivativesAtParm(double paramInU, double paramInV, MPoint& pos, MVector& dU, MVector& dV,
                                 MSpace::Space space, MVector* dUU = 0, MVector* dVV = 0, MVector* dUV = 0) const;
    bool isFoldedOnBispan() const;
    double area(double tolerance = kMFnNurbsEpsilon, MStatus* ReturnStatus = 0) const;
    double area(MSpace::Space space, double tolerance = kMFnNurbsEpsilon, MStatus* ReturnStatus = 0) const;
    MPoint closestPoint(const MPoint& toThisPoint, double* paramU = 0, double* paramV = 0,
                        bool ignoreTrimBoundaries = false, double tolerance = kMFnNurbsEpsilon,
                        MSpace::Space space = MSpace::kObject, MStatus* ReturnStatus = 0) const;
    MPoint closestPoint(const MPoint& toThisPoint, bool paramAsStart, double* paramU, double* paramV,
                        bool ignoreTrimBoundaries = false, double tolerance = kMFnNurbsEpsilon,
                        MSpace::Space space = MSpace::kObject, MStatus* ReturnStatus = 0) const;
    bool isPointOnSurface(const MPoint& point, double tolerance = kMFnNurbsEpsilon, MSpace::Space space = MSpace::kObject,
                          MStatus* ReturnStatus = 0) const;
    MStatus getParamAtPoint(const MPoint& atThisPoint, double& paramU, double& paramV, bool ignoreTrimBoundaries,
                            MSpace::Space space = MSpace::kObject, double tolerance = kMFnNurbsEpsilon) const;
    MStatus getParamAtPoint(const MPoint& atThisPoint, double& paramU, double& paramV,
                            MSpace::Space space = MSpace::kObject) const;
    MStatus getPointAtParam(double paramU, double paramV, MPoint& point, MSpace::Space space = MSpace::kObject) const;
    double distanceToPoint(const MPoint& pt, MSpace::Space space = MSpace::kObject, MStatus* ReturnStatus = 0) const;
    MObject tesselate(MTesselationParams& parms = MTesselationParams::fsDefaultTesselationParams,
                      MObject parentOrOwner = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MObject tesselate(MTesselationParams& parms, MStatus* ReturnStatus);
    bool intersect(const MPoint& rayStartingPoint, const MVector& alongThisDirection, double& u, double& v,
                   MPoint& intersectionData, double tolerance = kMFnNurbsEpsilon, MSpace::Space space = MSpace::kObject,
                   bool calculateDistance = false, double* distance = 0, bool calculateExactHit = false,
                   bool* wasExactHit = 0, MStatus* ReturnStatus = 0) const;
    bool intersect(const MPoint& rayStartingPoint, const MVector& alongThisDirection, MDoubleArray& u, MDoubleArray& v,
                   MPointArray& intersectionData, double tolerance = kMFnNurbsEpsilon, MSpace::Space space = MSpace::kObject,
                   bool calculateDistance = false, MDoubleArray* distances = 0, bool calculateExactHit = false,
                   bool* wasExactHit = 0, MStatus* ReturnStatus = 0) const;
    bool hasHistoryOnCreate(MStatus* ReturnStatus = 0) const;
    MStatus updateSurface();
    bool isTrimmedSurface(MStatus* ReturnStatus = 0) const;
    unsigned int numRegions(MStatus* ReturnStatus = 0) const;
    bool isFlipNorm(unsigned int region, MStatus* ReturnStatus = 0) const;
    unsigned int numBoundaries(unsigned int region, MStatus* ReturnStatus = 0);
    BoundaryType boundaryType(unsigned int region, unsigned int boundary, MStatus* ReturnStatus = 0);
    unsigned int numEdges(unsigned int region, unsigned int boundary, MStatus* ReturnStatus = 0);
    MObjectArray edge(unsigned int region, unsigned int boundary, unsigned int edge, bool paramEdge = false,
                      MStatus* ReturnStatus = 0);
    bool isPointInTrimmedRegion(double u, double v, MStatus* ReturnStatus = 0);
    MStatus getTrimBoundaries(MTrimBoundaryArray& result, unsigned int region, bool paramEdge = true);
    MStatus trimWithBoundaries(const MTrimBoundaryArray& mBoundaries, bool flipNormal = false, double e_tol = kMFnNurbsEpsilon,
                               double pe_tol = 1.0e-5, bool createNewRegion = false);
    MStatus projectCurve(const MDagPath& curve, const MVector* direction = 0, bool constructionHistory = false);
    MStatus trim(const MDoubleArray& locatorU, const MDoubleArray& locatorV, bool constructionHistory = false);
    unsigned int numPatches(MStatus* ReturnStatus = 0) const;
    unsigned int numPatchesInU(MStatus* ReturnStatus = 0) const;
    unsigned int numPatchesInV(MStatus* ReturnStatus = 0) const;
    int numUVs(MStatus* ReturnStatus = 0) const;
    MStatus setUVs(const MFloatArray& uArray, const MFloatArray& vArray);
    MStatus getUVs(MFloatArray& uArray, MFloatArray& vArray) const;
    MStatus setUV(int uvId, float u, float v);
    MStatus getUV(int uvId, float& u, float& v) const;
    MStatus getPatchUV(int patchId, int cornerIndex, float& u, float& v) const;
    MStatus getPatchUVs(int patchId, MFloatArray& uArray, MFloatArray& vArray) const;
    MStatus getPatchUVid(int patchId, int cornerIndex, int& uvId) const;
    MStatus assignUV(int patchId, int cornerIndex, int uvId);
    MStatus assignUVs(const MIntArray& uvCounts, const MIntArray& uvIds);
    MStatus clearUVs();
    MStatus getAssignedUVs(MIntArray& uvCounts, MIntArray& uvIds) const;
    MStatus getConnectedShaders(unsigned int instanceNumber, MObjectArray& shaders, MIntArray& indices) const;

private:
    az::SurfaceData* azLocal() const;
    bool azRead(az::SurfaceData& out, MStatus* status) const;
};

// The packed names of subdivision vertices, edges and faces: base, first, level, path and corner fields in one 64-bit
// value, with the conversions and masks the subdivision tools use.
class MFnSubdNames {
public:
    MFnSubdNames();
    ~MFnSubdNames();
    static int base(MUint64 id);
    static int first(MUint64 id);
    static int level(MUint64 id);
    static int path(MUint64 id);
    static int corner(MUint64 id);
    static MStatus fromMUint64(MUint64 id, int& base, int& first, int& level, int& path, int& corner);
    static MStatus toMUint64(MUint64& id, int base, int first, int level, int path, int corner);
    static MUint64 baseFaceId(MUint64 id);
    static long baseFaceIndex(MUint64 id);
    static unsigned int baseFaceIndexFromId(MUint64 id);
    static MUint64 levelOneFaceId(MUint64 id);
    static long levelOneFaceAsLong(MUint64 id);
    static unsigned int levelOneFaceIndexFromId(MUint64 id);
    static MUint64 levelOneFaceIdFromLong(long one);
    static MUint64 levelOneFaceIdFromIndex(unsigned int index);
    static MUint64 baseFaceIdFromLong(long base);
    static MUint64 baseFaceIdFromIndex(unsigned int index);
    static MUint64 parentFaceId(MUint64 id);
    static MStatus nonBaseFaceVertices(MUint64 id, MUint64& vertex1, MUint64& vertex2, MUint64& vertex3,
                                       MUint64& vertex4);
    static MStatus nonBaseFaceEdges(MUint64 id, MUint64& edge1, MUint64& edge2, MUint64& edge3, MUint64& edge4);
    static MStatus fromSelectionIndices(MUint64& id, unsigned int firstIndex, unsigned int secondIndex);
    static MStatus toSelectionIndices(MUint64 id, unsigned int& firstIndex, unsigned int& secondIndex);
    static const char* className() { return "MFnSubdNames"; }
};

// A subdivision surface: a base polygon mesh, its control vertices, edits, creases and per-level queries. Aztek has no
// subdivision node, so the kit keeps the base mesh and the edit state itself; conversion makes an empty mesh or NURBS
// object with the host's node type and the query methods work from the stored base mesh.
class MFnSubd : public MFnDagNode {
public:
    MFnSubd();
    MFnSubd(MObject& object, MStatus* ReturnStatus = 0);
    MFnSubd(const MDagPath& object, MStatus* ret = 0);
    MFnSubd(const MObject& object, MStatus* ret = 0);
    virtual ~MFnSubd();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnSubd"; }

    MObject create(MStatus* status = 0);
    MObject cube(int level = 1, MStatus* status = 0);
    MObject sphere(int level = 1, MStatus* status = 0);
    MObject torus(int level = 1, MStatus* status = 0);
    MObject plane(int level = 1, MStatus* status = 0);
    MObject cone(int level = 1, MStatus* status = 0);
    MObject cylinder(int level = 1, MStatus* status = 0);

    MObject createBaseMesh(bool reverseNormal, int numVertices, int numPolygons, const MPointArray& vertexArray,
                           const MIntArray& polygonCounts, const MIntArray& polygonConnects,
                           MObject parentOrOwner = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MObject copy(const MObject& source, MObject parentOrOwner = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MObject collapse(const int level, bool makeNewNodeInvisible, MStatus* ReturnStatus = 0);

    int vertexBaseMeshAdd(double x, double y, double z, MStatus* ReturnStatus = 0);
    MUint64 polygonBaseMeshAdd(int vertexCount, const int vertexIds[], MStatus* ReturnStatus = 0);
    MUint64 polygonBaseMeshAddWithUVs(int vertexCount, const int vertexIds[], const double uValues[],
                                      const double vValues[], MStatus* ReturnStatus = 0);
    int editsPending(MStatus* ReturnStatus = 0) const;
    void editsUpdateAll(MStatus* ReturnStatus = 0);
    unsigned int levelMaxCurrent(MStatus* ReturnStatus = 0) const;
    unsigned int levelMaxAllowed(MStatus* ReturnStatus = 0) const;
    void levelFullySubdivideTo(int level, MStatus* ReturnStatus = 0);

    unsigned int vertexCount(int level = 0, MStatus* ReturnStatus = 0) const;
    MUint64 vertexIdFromBaseVertexIndex(int baseVertexIndex, MStatus* ReturnStatus = 0) const;
    int vertexBaseIndexFromVertexId(MUint64 vertexId, MStatus* ReturnStatus = 0) const;
    MStatus vertexEditsGetAllNonBase(MUint64Array& vertexIds, MVectorArray& edits,
                                     MSpace::Space space = MSpace::kObject) const;
    MStatus vertexEditsSetAllNonBase(const MUint64Array& vertexIds, const MVectorArray& edits,
                                     MSpace::Space space = MSpace::kObject);
    MStatus vertexEditsClearAllNonBase();
    MStatus vertexPositionGet(MUint64 vertId, MPoint& position, MSpace::Space space = MSpace::kObject) const;
    MStatus vertexEditGet(MUint64 vertId, MVector& edit, MSpace::Space space = MSpace::kObject) const;
    MStatus vertexPositionGetNoEdit(MUint64 vertId, MPoint& position, MSpace::Space space = MSpace::kObject) const;
    MStatus vertexPositionSet(MUint64 vertId, const MPoint& position, bool updateEdits,
                              MSpace::Space space = MSpace::kObject);
    MStatus vertexEditSet(MUint64 vertId, const MVector& edit, bool updateEdits,
                          MSpace::Space space = MSpace::kObject);
    MStatus vertexBaseMeshGet(MPointArray& positions, MSpace::Space space = MSpace::kObject) const;
    MStatus vertexBaseMeshSet(const MPointArray& positions, MSpace::Space space = MSpace::kObject);
    MStatus vertexBaseMeshGetWithId(MPointArray& positions, MUint64Array& vertexIds,
                                    MSpace::Space space = MSpace::kObject) const;
    MStatus vertexBaseMeshSetWithId(const MPointArray& positions, const MUint64Array& vertexIds,
                                    MSpace::Space space = MSpace::kObject);
    int vertexValence(MUint64 vertId, MStatus* ReturnStatus = 0) const;
    MStatus vertexNormal(MUint64 vertId, MVector& normal) const;
    MStatus vertexAdjacentVertices(MUint64 vertId, MUint64Array& vertList) const;
    MStatus vertexIncidentEdges(MUint64 vertId, MUint64Array& edgeList) const;
    MStatus vertexIncidentPolygons(MUint64 vertId, MUint64Array& polyList) const;
    bool vertexIsBoundary(MUint64 vertId, MStatus* ReturnStatus = 0) const;
    bool vertexIsValid(MUint64 vertId, MStatus* ReturnStatus = 0) const;
    bool vertexIsCreased(MUint64 vertId, MStatus* ReturnStatus = 0) const;
    bool vertexCreaseRelevant(MUint64 vertId, MStatus* ReturnStatus = 0) const;
    MStatus vertexSetCrease(MUint64 vertId, bool creased) const;
    MStatus vertexChildren(MUint64 vertId, MUint64Array& children) const;

    MStatus creasesGetAll(MUint64Array& vertexIds, MUint64Array& edgeIds) const;
    MStatus creasesSetAll(const MUint64Array& vertexIds, const MUint64Array& edgeIds);
    MStatus creasesClearAll() const;
    MStatus updateAllEditsAndCreases();

    unsigned int edgeCount(int level = 0, MStatus* ReturnStatus = 0) const;
    MUint64 edgeBetween(MUint64 vertex1, MUint64 vertex2, MStatus* ReturnStatus = 0) const;
    MStatus edgeVertices(MUint64 edge, MUint64& v1, MUint64& v2) const;
    MStatus edgeAdjacentPolygon(MUint64 edge, MUint64Array& polys) const;
    bool edgeIsBoundary(MUint64 edge, MStatus* ReturnStatus = 0) const;
    bool edgeIsValid(MUint64 edgeId, MStatus* ReturnStatus = 0) const;
    bool edgeIsCreased(MUint64 edgeId, MStatus* ReturnStatus = 0) const;
    bool edgeCreaseRelevant(MUint64 edgeId, MStatus* ReturnStatus = 0) const;
    MStatus edgeSetCrease(MUint64 edgeId, bool creased) const;
    MStatus edgeChildren(MUint64 edgeId, MUint64Array& children) const;

    unsigned int polygonCount(int level = 0, MStatus* ReturnStatus = 0) const;
    int polygonCountMaxWithGivenBaseMesh(int level = 1, MStatus* ReturnStatus = 0) const;
    unsigned int polygonVertexCount(MUint64 polyId, MStatus* ReturnStatus = 0) const;
    MStatus polygonVertices(MUint64 polyId, MUint64Array& vertIds) const;
    unsigned int polygonEdgeCount(MUint64 polyId, MStatus* ReturnStatus = 0) const;
    MStatus polygonEdges(MUint64 polyId, MUint64Array& edgeIds) const;
    bool polygonIsValid(MUint64 polyId, MStatus* ReturnStatus = 0) const;
    bool polygonHasChildren(MUint64 polyId, MStatus* ReturnStatus = 0) const;
    MStatus polygonChildren(MUint64 polyId, MUint64Array& children) const;
    MStatus polygonSubdivide(MUint64 polyId);
    MStatus polygonSetUseUVs(MUint64 polyId, bool useThem);
    bool polygonHasVertexUVs(MUint64 polyId, MStatus* ReturnStatus = 0);
    MStatus polygonGetVertexUVs(MUint64 polyId, MDoubleArray& uValues, MDoubleArray& vValues) const;
    MStatus polygonSetVertexUVs(MUint64 polyId, const MDoubleArray& uValues, const MDoubleArray& vValues);
    MStatus polygonGetCenterUV(MUint64 polyId, double& u, double& v) const;

    MStatus evaluatePosition(MUint64 polyId, double u, double v, bool uvNormalized, MPoint& position) const;
    MStatus evaluateNormal(MUint64 polyId, double u, double v, bool uvNormalized, MVector& nrml) const;
    MStatus evaluatePositionAndNormal(MUint64 polyId, double u, double v, bool uvNormalized, MPoint& pos,
                                      MVector& nrml) const;
    bool getCubicSpline(MUint64 polyId, MPointArray vertices, MStatus* ReturnStatus = 0);
    bool getCubicSpline(MUint64 polyId, MPoint vertices[16], MStatus* ReturnStatus = 0);
    MStatus getConnectedShaders(unsigned int instanceNumber, MObjectArray& shaders, MUint64Array& faces,
                                MIntArray& indices) const;
    MObject tesselate(bool uniform, int depth, int sample, MObject parentOrOwner = MObject::kNullObj,
                      MStatus* ReturnStatus = 0);
    MObject tessellateViaNurbs(MObject parentOrOwner = MObject::kNullObj, MStatus* ReturnStatus = 0);
    MStatus convertToNurbs(MObjectArray& newNurbsSurfaces);
    MStatus updateSubdSurface();
    MStatus vertexBaseMeshAddWithIndex(double x, double y, double z, int index);

    MObject convertToPolygon(MObject parentOrOwner = MObject::kNullObj, MStatus* status = 0);
    MBoundingBox boundingBox(MStatus* status = 0) const;

private:
    int64_t azNode(MStatus* status) const;
};
