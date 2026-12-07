// Aztek plug-in kit: iterators over the scene and meshes, component function sets, closest points on a mesh, the
// thread pool and the deformer function sets.
#pragma once
#include "geometry.h"
#include <deque>

// ---------------------------------------------------------------------------------------------------------------------
// Thread pool. Tasks run one after the other on the calling thread, in the order they were made: a compute may not
// reach the host from another thread, and a plug-in's tasks often do.

typedef void* MThreadRetVal;
typedef MThreadRetVal (*MThreadFunc)(void*);

class MThreadRootTask {
public:
    std::vector<std::pair<MThreadFunc, void*> > azTasks;
};

typedef void (*MThreadCallbackFunc)(void* data, MThreadRootTask* root);
typedef void (*MThreadLinearRegionFunc)(void* data);
typedef void (*MThreadAsyncCallbackFunc)(void* data);

// Asynchronous thread tasks. They run on the calling thread, in order, as the thread pool does.
class MThreadAsync {
public:
    static MStatus init();
    static MStatus createTask(MThreadFunc func, void* data, MThreadAsyncCallbackFunc afunc, MThreadRootTask* root);
    static void release();
    static const char* className();

private:
    MThreadAsync();
    MThreadAsync(const MThreadAsync&);
    ~MThreadAsync();
};

class MThreadPool {
public:
    static MStatus init();
    static void release();
    static MStatus newParallelRegion(MThreadCallbackFunc func, void* data);
    static MStatus createTask(MThreadFunc func, void* data, MThreadRootTask* root);
    static MStatus executeAndJoin(MThreadRootTask* root);
    static MStatus executeAndRelease(MThreadRootTask* root);
    static MStatus newParallelRegionWithSpinLock(MThreadCallbackFunc func, void* data);
    static const char* className() { return "MThreadPool"; }
};

class MThreadUtils {
public:
    static int getNumThreads();
    static void setNumThreads(int n);
    static void syncNumOpenMPThreads();
    static int getCacheLineSize();
};

// ---------------------------------------------------------------------------------------------------------------------
// Components

class MWeight {
public:
    MWeight() : influence_(1.0f), seam_(0.0f) {}
    MWeight(const MWeight& src) = default;
    ~MWeight() {}
    MWeight& operator=(const MWeight& other) = default;
    float influence() const { return influence_; }
    float seam() const { return seam_; }
    void setInfluence(float influence) { influence_ = influence; }
    void setSeam(float seam) { seam_ = seam; }
    static const char* className() { return "MWeight"; }

private:
    float influence_;
    float seam_;
};

class MFnComponent : public MFnBase {
public:
    MFnComponent();
    MFnComponent(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    int elementCount(MStatus* status = 0) const;
    MFn::Type componentType(MStatus* status = 0) const;
    bool isEmpty(MStatus* status = 0) const;
    bool isComplete(MStatus* status = 0) const;
    MStatus setComplete(bool complete);
    bool isEqual(const MObject& other, MStatus* status = 0) const;
    bool hasWeights() const;
    MWeight weight(int index, MStatus* status = 0) const;
    MStatus setWeight(int index, const MWeight& weight);
    MStatus setWeights(const MWeight& weight);
    static const char* className() { return "MFnComponent"; }
};

class MFnSingleIndexedComponent : public MFnComponent {
public:
    MFnSingleIndexedComponent();
    MFnSingleIndexedComponent(MObject& o, MStatus* status = 0);
    MFnSingleIndexedComponent(const MObject& o, MStatus* status = 0);
    virtual ~MFnSingleIndexedComponent();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnSingleIndexedComponent"; }
    MObject create(MFn::Type compType, MStatus* status = 0);
    MStatus addElement(int element);
    MStatus addElements(MIntArray& elements);
    int elementMax(MStatus* status = 0) const;
    int element(int index, MStatus* status = 0) const;
    MStatus getElements(MIntArray& out) const;
    MStatus setCompleteData(int numElements);
    MStatus getCompleteData(int& numElements) const;
};

// A component whose elements are an (u, v) pair: surface CVs and isoparms, mesh vertex-face pairs.
class MFnDoubleIndexedComponent : public MFnComponent {
public:
    MFnDoubleIndexedComponent();
    MFnDoubleIndexedComponent(MObject& o, MStatus* status = 0);
    MFnDoubleIndexedComponent(const MObject& o, MStatus* status = 0);
    virtual ~MFnDoubleIndexedComponent();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnDoubleIndexedComponent"; }
    MObject create(MFn::Type compType, MStatus* status = 0);
    MStatus addElement(int uIndex, int vIndex);
    MStatus addElements(const MIntArray& uIndexArray, const MIntArray& vIndexArray);
    MStatus getElement(int index, int& uIndex, int& vIndex) const;
    MStatus getElements(MIntArray& uIndexArray, MIntArray& vIndexArray) const;
    MStatus setCompleteData(int maxU, int maxV);
    MStatus getCompleteData(int& maxU, int& maxV) const;
};

// A component whose elements are a (s, t, u) triple: subdivision CVs.
class MFnTripleIndexedComponent : public MFnComponent {
public:
    MFnTripleIndexedComponent();
    MFnTripleIndexedComponent(MObject& o, MStatus* status = 0);
    MFnTripleIndexedComponent(const MObject& o, MStatus* status = 0);
    virtual ~MFnTripleIndexedComponent();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnTripleIndexedComponent"; }
    MObject create(MFn::Type compType, MStatus* status = 0);
    MStatus addElement(int sIndex, int tIndex, int uIndex);
    MStatus addElements(const MIntArray& sIndexArray, const MIntArray& tIndexArray, const MIntArray& uIndexArray);
    MStatus getElement(int index, int& sIndex, int& tIndex, int& uIndex) const;
    MStatus getElements(MIntArray& sIndexArray, MIntArray& tIndexArray, MIntArray& uIndexArray) const;
    MStatus setCompleteData(int maxS, int maxT, int maxU);
    MStatus getCompleteData(int& maxS, int& maxT, int& maxU) const;
};

// A single-indexed component whose indices may exceed 32 bits.
class MFnUint64SingleIndexedComponent : public MFnComponent {
public:
    MFnUint64SingleIndexedComponent();
    MFnUint64SingleIndexedComponent(MObject& o, MStatus* status = 0);
    MFnUint64SingleIndexedComponent(const MObject& o, MStatus* status = 0);
    virtual ~MFnUint64SingleIndexedComponent();
    virtual MFn::Type type() const;
    static const char* className() { return "MFnUint64SingleIndexedComponent"; }
    MObject create(MFn::Type compType, MStatus* status = 0);
    MStatus addElement(MUint64 element);
    MStatus addElements(const MUint64Array& elements);
    MUint64 element(int index, MStatus* status = 0) const;
    MStatus getElements(MUint64Array& out) const;
    MStatus setCompleteData(MUint64 numElements);
    MStatus getCompleteData(MUint64& numElements) const;
};

// ---------------------------------------------------------------------------------------------------------------------
// Closest points

class MPointOnMesh {
public:
    MPointOnMesh();
    const MFloatPoint& getPoint() const;
    const MFloatVector& getNormal() const;
    int faceIndex() const;
    int triangleIndex() const;
    void getBarycentricCoords(float& u, float& v) const;

    // The kit's own.
    MFloatPoint azPoint;
    MFloatVector azNormal;
    int azFace;
    int azTriangle;
    float azU, azV;
};

// Closest points on a mesh, every triangle tried. The point asked about is in world space, taken through the inverse
// of the matrix given to create(); the point found is in the mesh's own space.
class MMeshIntersector {
public:
    MMeshIntersector();
    virtual ~MMeshIntersector();
    // The face list, when given, limits the triangles the intersector will consider.
    MStatus create(MObject& meshObject, const MMatrix& matrix = MMatrix::identity, const MIntArray* facesOfInterest = 0);
    bool isCreated() const;
    MStatus getClosestPoint(const MPoint& point, MPointOnMesh& out, double maxDistance = 1.0e+300) const;
    static const char* className() { return "MMeshIntersector"; }

private:
    bool created_;
    MMatrix inverse_;
    std::vector<double> points_;
    std::vector<int> tris_;      // three points per triangle
    std::vector<int> triFace_;   // the face each comes from
    std::vector<int> triIndex_;  // and its index in that face
};

// ---------------------------------------------------------------------------------------------------------------------
// Iterators

class MItSelectionList {
public:
    enum selItemType { kUnknownItem = -1, kDagSelectionItem, kAnimSelectionItem, kDNselectionItem, kPlugSelectionItem };
    MItSelectionList(const MSelectionList& list, MFn::Type filter = MFn::kInvalid, MStatus* status = 0);
    ~MItSelectionList();
    bool isDone(MStatus* status = 0);
    MStatus next();
    MStatus reset();
    MStatus getDependNode(MObject& out);
    MStatus getDagPath(MDagPath& out, MObject& component);
    MStatus getDagPath(MDagPath& out);
    MStatus getPlug(MPlug& out) const;
    MStatus getStrings(MStringArray& out) const;
    bool hasComponents(MStatus* status = 0) const;
    selItemType itemType(MStatus* status = 0);
    MStatus setFilter(MFn::Type filter);
    static const char* className() { return "MItSelectionList"; }

private:
    void azSkip();
    MSelectionList list_;
    MFn::Type filter_;
    unsigned int at_;
};

class MItMeshVertex {
public:
    MItMeshVertex(const MDagPath& path, const MObject& component = MObject::kNullObj, MStatus* status = 0);
    MItMeshVertex(const MObject& mesh, MStatus* status = 0);
    ~MItMeshVertex();
    bool isDone(MStatus* status = 0);
    MStatus next();
    MStatus reset();
    int count(MStatus* status = 0);
    int index(MStatus* status = 0);
    MStatus setIndex(int index, int& prevIndex);
    MObject vertex(MStatus* status = 0);
    MPoint position(MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MStatus setPosition(const MPoint& point, MSpace::Space space = MSpace::kObject);
    MStatus translateBy(const MVector& vector, MSpace::Space space = MSpace::kObject);
    MStatus getNormal(MVector& out, MSpace::Space space = MSpace::kObject);
    MStatus getNormal(MVector& out, int faceIndex, MSpace::Space space = MSpace::kObject);
    MStatus getNormals(MVectorArray& out, MSpace::Space space = MSpace::kObject);
    MStatus getNormalIndices(MIntArray& out) const;
    MStatus numUVs(int& count, const MString* uvSet = 0);
    MStatus setUV(float2& uvPoint, const MString* uvSet = 0);
    MStatus getUV(float2& uvPoint, const MString* uvSet = 0);
    MStatus setUV(int faceId, float2& uvPoint, const MString* uvSet = 0);
    MStatus getUV(int faceId, float2& uvPoint, const MString* uvSet = 0) const;
    MStatus setUVs(MFloatArray& uArray, MFloatArray& vArray, MIntArray& faceIds, const MString* uvSet = 0);
    MStatus getUVs(MFloatArray& uArray, MFloatArray& vArray, MIntArray& faceIds, const MString* uvSet = 0) const;
    MStatus getUVIndices(MIntArray& out, const MString* uvSet = 0) const;
    MStatus updateSurface();
    MStatus geomChanged();
    bool connectedToFace(int faceIndex, MStatus* status = 0);
    bool connectedToEdge(int edgeIndex, MStatus* status = 0);
    MStatus getOppositeVertex(int& vertexId, int edgeId);
    bool hasColor(MStatus* status = 0) const;
    bool hasColor(int faceIndex, MStatus* status = 0) const;
    MStatus getColor(MColor& color, int faceIndex, const MString* colorSetName = 0) const;
    MStatus getColor(MColor& color, const MString* colorSetName = 0) const;
    MStatus getColors(MColorArray& colors, const MString* colorSetName = 0) const;
    MStatus getColorIndices(MIntArray& colorIndex, const MString* colorSetName = 0) const;
    MStatus getConnectedFaces(MIntArray& out);
    MStatus getConnectedEdges(MIntArray& out);
    MStatus getConnectedVertices(MIntArray& out);
    MStatus numConnectedFaces(int& out) const;
    MStatus numConnectedEdges(int& out) const;
    MObject currentItem(MStatus* status = 0);
    bool onBoundary(MStatus* status = 0);
    static const char* className() { return "MItMeshVertex"; }

private:
    void azBuild();
    int azCurrent() const { return at_ < ids_.size() ? ids_[at_] : -1; }
    MFnMesh mesh_;
    std::vector<int> ids_;
    size_t at_;
    std::vector<std::vector<int> > faces_;
    std::vector<std::vector<int> > edges_;
    std::vector<std::vector<int> > neighbours_;
};

// A mesh's faces, all of them or those of a component.
class MItMeshPolygon {
public:
    MItMeshPolygon(const MDagPath& path, const MObject& component = MObject::kNullObj, MStatus* status = 0);
    MItMeshPolygon(const MObject& mesh, MStatus* status = 0);
    ~MItMeshPolygon();
    static const char* className() { return "MItMeshPolygon"; }
    bool isDone(MStatus* status = 0);
    MStatus next();
    MStatus reset();
    MStatus reset(const MDagPath& path, const MObject& component = MObject::kNullObj);
    unsigned int count(MStatus* status = 0);
    unsigned int index(MStatus* status = 0);
    MStatus setIndex(int index, int& prevIndex);
    unsigned int polygonVertexCount(MStatus* status = 0);
    unsigned int vertexIndex(int corner, MStatus* status = 0);
    MStatus getVertices(MIntArray& out);
    MStatus getEdges(MIntArray& out);
    MStatus getConnectedFaces(MIntArray& out);
    MStatus getConnectedEdges(MIntArray& out);
    MStatus getConnectedVertices(MIntArray& out);
    MStatus numConnectedFaces(int& out) const;
    MStatus numConnectedEdges(int& out) const;
    MPoint center(MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MPoint point(int corner, MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MStatus getPoints(MPointArray& out, MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MStatus setPoint(const MPoint& p, unsigned int corner, MSpace::Space space = MSpace::kObject);
    MStatus setPoints(MPointArray& points, MSpace::Space space = MSpace::kObject);
    MObject polygon(MStatus* status = 0);
    unsigned int normalIndex(int vertex, MStatus* status = 0) const;
    MStatus getNormal(MVector& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getNormal(unsigned int corner, MVector& out, MSpace::Space space = MSpace::kObject) const;
    MStatus getNormals(MVectorArray& out, MSpace::Space space = MSpace::kObject) const;
    unsigned int tangentIndex(int vertex, MStatus* status = 0) const;
    MStatus getArea(double& out, MSpace::Space space = MSpace::kObject);
    MStatus getUVArea(double& area, const MString* uvSet = 0);
    bool hasValidTriangulation(MStatus* status = 0);
    MStatus numTriangles(int& out);
    MStatus getTriangle(int triangle, MPointArray& points, MIntArray& vertices, MSpace::Space space = MSpace::kObject);
    MStatus getTriangles(MPointArray& points, MIntArray& vertices, MSpace::Space space = MSpace::kObject);
    bool hasUVs(MStatus* status = 0) const;
    bool hasUVs(const MString& uvSet, MStatus* status = 0) const;
    MStatus setUV(int vertexId, float2& uvPoint, const MString* uvSet = 0);
    MStatus getUV(int corner, float2& uv, const MString* uvSet = 0);
    MStatus setUVs(MFloatArray& u, MFloatArray& v, const MString* uvSet = 0);
    MStatus getUVs(MFloatArray& u, MFloatArray& v, const MString* uvSet = 0);
    MStatus getPointAtUV(MPoint& pt, float2& uvPoint, MSpace::Space space = MSpace::kObject, const MString* uvSet = 0,
                        float tolerance = 0.0f);
    MStatus getAxisAtUV(MVector& normal, MVector& uTangent, MVector& vTangent, float2& uvPoint,
                        MSpace::Space space = MSpace::kObject, const MString* uvSet = 0, float tolerance = 0.0f);
    MStatus getUVAtPoint(MPoint& pt, float2& uvPoint, MSpace::Space space = MSpace::kObject, const MString* uvSet = 0);
    MStatus getUVIndex(int corner, int& index, const MString* uvSet = 0);
    MStatus getUVIndex(int corner, int& index, float& u, float& v, const MString* uvSet = 0);
    MStatus getUVSetNames(MStringArray& setNames) const;
    bool hasColor(MStatus* status = 0) const;
    bool hasColor(int localVertexIndex, MStatus* status = 0);
    MStatus getColor(MColor& color, const MString* colorSetName = 0);
    MStatus getColor(MColor& color, int vertexIndex);
    MStatus getColors(MColorArray& colors, const MString* colorSetName = 0);
    MStatus numColors(int& count, const MString* colorSetName = 0);
    MStatus getColorIndex(int vertexIndex, int& colorIndex, const MString* colorSetName = 0);
    MStatus getColorIndices(MIntArray& colorIndices, const MString* colorSetName = 0);
    MStatus updateSurface();
    MStatus geomChanged();
    bool isConnectedToFace(int face, MStatus* status = 0);
    bool isConnectedToEdge(int edge, MStatus* status = 0);
    bool isConnectedToVertex(int vertex, MStatus* status = 0);
    bool onBoundary(MStatus* status = 0);
    bool isConvex(MStatus* status = 0);
    bool zeroArea(MStatus* status = 0);
    bool zeroUVArea(MStatus* status = 0);
    bool zeroUVArea(const MString& uvSet, MStatus* status = 0);
    bool isStarlike(MStatus* status = 0);
    bool isLamina(MStatus* status = 0);
    bool isHoled(MStatus* status = 0);
    bool isPlanar(MStatus* status = 0);
    bool isUVReversed(const MString* uvSet = 0, MStatus* status = 0);
    MObject currentItem(MStatus* status = 0);

private:
    void azBuild();
    void azPick(const MObject& component);
    MFnMesh mesh_;
    std::vector<int> ids_;
    size_t at_;
    std::vector<int> start_;               // each face's first corner
    std::vector<int> counts_;
    std::vector<int> connects_;
    std::vector<int> cornerEdges_;
    std::vector<std::vector<int> > edgeFaces_;   // the faces on each edge
    std::vector<std::vector<int> > pointFaces_;  // the faces at each point
};

// A mesh's edges, all of them or those of a component.
class MItMeshEdge {
public:
    MItMeshEdge(const MDagPath& path, const MObject& component = MObject::kNullObj, MStatus* status = 0);
    MItMeshEdge(const MObject& mesh, MStatus* status = 0);
    MItMeshEdge(MObject& mesh, const MObject& component, MStatus* status = 0);
    ~MItMeshEdge();
    bool isDone(MStatus* status = 0);
    MStatus next();
    MStatus reset();
    MStatus reset(const MDagPath& path, const MObject& component = MObject::kNullObj);
    MStatus reset(MObject& mesh, const MObject& component = MObject::kNullObj);
    int count(MStatus* status = 0);
    int index(MStatus* status = 0);
    // An end's point: 0 or 1.
    int index(int end, MStatus* status = 0);
    MStatus setIndex(int index, int& prevIndex);
    MPoint point(int end, MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MStatus setPoint(const MPoint& point, unsigned int end, MSpace::Space space = MSpace::kObject);
    MPoint center(MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MStatus getLength(double& out, MSpace::Space space = MSpace::kObject);
    bool isSmooth(MStatus* status = 0) const;
    MStatus setSmoothing(bool smooth = true);
    MStatus cleanupSmoothing();
    MObject edge(MStatus* status = 0);
    MStatus updateSurface();
    MStatus geomChanged();
    MStatus getConnectedFaces(MIntArray& out, MStatus* status = 0);
    MStatus getConnectedEdges(MIntArray& out, MStatus* status = 0);
    int numConnectedFaces(MStatus* status = 0);
    int numConnectedEdges(MStatus* status = 0);
    MStatus numConnectedFaces(int& out) const;
    MStatus numConnectedEdges(int& out) const;
    bool connectedToFace(int face, MStatus* status = 0);
    bool connectedToEdge(int edge, MStatus* status = 0);
    bool onBoundary(MStatus* status = 0);
    MObject currentItem(MStatus* status = 0);
    static const char* className() { return "MItMeshEdge"; }

private:
    void azBuild();
    void azPick(const MObject& component);
    MFnMesh mesh_;
    std::vector<int> ids_;
    size_t at_;
    std::vector<int> ends_;                      // two points per edge
    std::vector<std::vector<int> > faces_;       // the faces on each edge
    std::vector<std::vector<int> > pointEdges_;  // the edges at each point
    std::vector<unsigned char> smooth_;
};

// A mesh's face vertices, all of them or those of a component, in face order and then corner order.
class MItMeshFaceVertex {
public:
    MItMeshFaceVertex(const MObject& polyObject, MStatus* status = 0);
    MItMeshFaceVertex(const MDagPath& polyObject, const MObject& component = MObject::kNullObj,
                      MStatus* status = 0);
    virtual ~MItMeshFaceVertex();
    bool isDone(MStatus* status = 0);
    MStatus next();
    MStatus reset();
    MStatus reset(const MObject& polyObject);
    MStatus reset(const MDagPath& polyObject, const MObject& component = MObject::kNullObj);
    int vertId(MStatus* status = 0) const;
    int faceId(MStatus* status = 0) const;
    int faceVertId(MStatus* status = 0) const;
    MObject faceVertex(MStatus* status = 0) const;
    MObject currentItem(MStatus* status = 0) const;
    MPoint position(MSpace::Space space = MSpace::kObject, MStatus* status = 0);
    MStatus getNormal(MVector& normal, MSpace::Space space = MSpace::kObject) const;
    int normalId(MStatus* status = 0) const;
    int tangentId(MStatus* status = 0) const;
    MVector getTangent(MSpace::Space space = MSpace::kObject, const MString* uvSet = 0,
                       MStatus* status = 0) const;
    MVector getBinormal(MSpace::Space space = MSpace::kObject, const MString* uvSet = 0,
                        MStatus* status = 0) const;
    bool hasUVs(MStatus* status = 0) const;
    bool hasUVs(const MString& uvSet, MStatus* status = 0) const;
    MStatus getUV(float2& uvPoint, const MString* uvSet = 0) const;
    MStatus getUVIndex(int& index, const MString* uvSet = 0);
    MStatus getUVIndex(int& index, float& u, float& v, const MString* uvSet = 0);
    bool hasColor(MStatus* status = 0) const;
    MStatus getColor(MColor& color, const MString* colorSetName = 0);
    MStatus getColorIndex(int& colorIndex, const MString* colorSetName = 0);
    MStatus updateSurface();
    MStatus geomChanged();
    MStatus setIndex(int faceId, int vertFaceId, int& prevFaceId, int& prevVertId);
    static const char* className() { return "MItMeshFaceVertex"; }

private:
    void azBuild();
    void azFill();
    int azCorner() const;
    int azCount() const { return (int)slots_.size(); }
    MFnMesh mesh_;
    std::vector<int> faceIds_;
    std::vector<int> faceStart_;
    std::vector<int> faceCounts_;
    std::vector<int> connects_;
    // One entry per visited corner: its face and its position within that face.
    struct Slot {
        int face;
        int local;
    };
    std::vector<Slot> slots_;
    size_t at_;
};

// A NURBS curve's control vertices, all of them or those of a component, with their positions and CV components.
class MItCurveCV {
public:
    MItCurveCV(MObject& curve, MStatus* ReturnStatus = 0);
    MItCurveCV(const MDagPath& curve, const MObject& component = MObject::kNullObj, MStatus* ReturnStatus = 0);
    virtual ~MItCurveCV();
    bool isDone(MStatus* ReturnStatus = 0) const;
    MStatus next();
    MStatus reset();
    MStatus reset(MObject& curve);
    MStatus reset(const MDagPath& curve, const MObject& component = MObject::kNullObj);
    MPoint position(MSpace::Space space = MSpace::kObject, MStatus* ReturnStatus = 0) const;
    MStatus setPosition(const MPoint& pt, MSpace::Space space = MSpace::kObject);
    MStatus translateBy(const MVector& vec, MSpace::Space space = MSpace::kObject);
    int index(MStatus* ReturnStatus = 0) const;
    MObject cv(MStatus* ReturnStatus = 0) const;
    MObject currentItem(MStatus* ReturnStatus = 0) const;
    bool hasHistoryOnCreate(MStatus* ReturnStatus = 0) const;
    MStatus updateCurve();
    static const char* className() { return "MItCurveCV"; }

private:
    void azBuild(const MObject& component);
    MFnNurbsCurve curve_;
    MObject curveObject_;
    std::vector<int> ids_;
    size_t at_;
    bool valid_;
};

// A NURBS surface's control vertices, row by row. Rows run along U when useURows is true, otherwise along V.
// Reading uses the surface's stored CVs; setPosition writes the scene surface's controlPoints attribute, so an object
// with no scene node behind it can be read but not moved.
class MItSurfaceCV {
public:
    MItSurfaceCV(const MObject& surface, bool useURows = true, MStatus* ReturnStatus = 0);
    MItSurfaceCV(const MDagPath& surface, const MObject& component = MObject::kNullObj, bool useURows = true,
                 MStatus* ReturnStatus = 0);
    virtual ~MItSurfaceCV();
    bool isDone(MStatus* ReturnStatus = 0) const;
    bool isRowDone(MStatus* ReturnStatus = 0) const;
    MStatus next();
    MStatus nextRow();
    MStatus reset();
    MStatus reset(const MObject& surface, bool useURows = true);
    MStatus reset(const MDagPath& surface, const MObject& component = MObject::kNullObj, bool useURows = true);
    MPoint position(MSpace::Space space = MSpace::kObject, MStatus* ReturnStatus = 0) const;
    MStatus setPosition(const MPoint& point, MSpace::Space space = MSpace::kObject);
    MStatus translateBy(const MVector& vector, MSpace::Space space = MSpace::kObject);
    int index(MStatus* ReturnStatus = 0) const;
    MStatus getIndex(int& indexU, int& indexV) const;
    MObject cv(MStatus* ReturnStatus = 0) const;
    MObject currentItem(MStatus* ReturnStatus = 0) const;
    bool hasHistoryOnCreate(MStatus* ReturnStatus = 0) const;
    MStatus updateSurface();
    static const char* className() { return "MItSurfaceCV"; }

private:
    void azBuild(const MObject& component);
    MFnNurbsSurface surface_;
    MObject surfaceObject_;
    int nu_;
    int nv_;
    int row_;
    int column_;
    bool useURows_;
    bool done_;
    bool valid_;
};

// The instanced paths in the scene: each instance's instancer, path, matrix and identifiers. The kit has no instancer
// node of its own, so this walks the instancers the host scene provides and is empty when there are none.
class MItInstancer {
public:
    MItInstancer();
    virtual ~MItInstancer();
    MStatus reset();
    MStatus next();
    MStatus nextParticle();
    MStatus nextInstancer();
    bool isDone() const;
    MObject instancer() const;
    MDagPath instancerPath() const;
    MDagPath path();
    MMatrix matrix();
    uintptr_t instancerId() const;
    unsigned int particleId() const;
    unsigned int pathId() const;
    static const char* className() { return "MItInstancer"; }

private:
    struct Entry {
        MObject instancer;
        MDagPath path;
        MMatrix matrix;
        uintptr_t id;
        unsigned int particle;
        unsigned int pathIndex;
    };
    std::vector<Entry> entries_;
    size_t at_;
};

// The scene's hierarchy, depth or breadth first, from the world or a root.
class MItDag {
public:
    enum TraversalType { kInvalidType = 0, kDepthFirst, kBreadthFirst };
    MItDag(TraversalType traversal = kDepthFirst, MFn::Type filter = MFn::kInvalid, MStatus* status = 0);
    ~MItDag();
    MStatus reset();
    MStatus reset(const MObject& root, TraversalType traversal = kDepthFirst, MFn::Type filter = MFn::kInvalid);
    MStatus reset(const MDagPath& root, TraversalType traversal = kDepthFirst, MFn::Type filter = MFn::kInvalid);
    bool isDone(MStatus* status = 0) const;
    MStatus next();
    MStatus prune();
    MObject currentItem(MStatus* status = 0) const;
    MObject item(MStatus* status = 0) const;
    MStatus getPath(MDagPath& out) const;
    MStatus getAllPaths(MDagPathArray& paths) const;
    MString fullPathName(MStatus* status = 0) const;
    MString partialPathName(MStatus* status = 0) const;
    unsigned int depth(MStatus* status = 0) const;
    MObject root(MStatus* status = 0);
    bool isInstanced(bool indirect = true, MStatus* status = 0) const;
    unsigned int instanceCount(bool total, MStatus* status = 0) const;
    MStatus traverseUnderWorld(bool flag);
    bool willTraverseUnderWorld(MStatus* status = 0) const;
    TraversalType getType(MStatus* status = 0) const;
    MStatus setTraversalType(TraversalType traversal);
    static const char* className() { return "MItDag"; }

private:
    void azStart();
    void azExpand(int64_t node, unsigned int depth);
    TraversalType traversal_;
    MFn::Type filter_;
    int64_t root_;  // -1: the world
    std::deque<std::pair<int64_t, unsigned int> > queue_;
    int64_t current_;
    unsigned int depth_;
    bool underWorld_ = false;
};

// The filter choices an iterator may be given: one function-set type, or a list of them, and what its root is.
class MIteratorType {
public:
    enum objFilterType { kMObject, kMDagPathObject, kMPlugObject };

    MIteratorType(MStatus* status = 0);
    MIteratorType(const MIteratorType& other, MStatus* status = 0);
    ~MIteratorType();
    void setFilterType(MFn::Type type, MStatus* status = 0);
    void setFilterList(MIntArray& listOfFilters, MStatus* status = 0);
    void setObjectType(objFilterType objType, MStatus* status = 0);
    MFn::Type getFilterType(MStatus* status = 0);
    MStatus getFilterList(MIntArray& listOfFilters);
    MIteratorType::objFilterType getObjectType(MStatus* status = 0);
    bool filterListEnabled();

private:
    MFn::Type filterType_;
    MIntArray filterList_;
    bool useFilterList_;
    objFilterType objType_;
};

// Every dependency node, in the host's order, optionally filtered by one type or a list of types.
class MItDependencyNodes {
public:
    MItDependencyNodes(MFn::Type filter = MFn::kInvalid, MStatus* status = 0);
    MItDependencyNodes(MIteratorType& infoObject, MStatus* status = 0);
    virtual ~MItDependencyNodes();
    MStatus reset(MFn::Type filter = MFn::kInvalid);
    MStatus reset(MIteratorType& infoObject);
    MObject thisNode(MStatus* status = 0) const;
    MStatus next();
    bool isDone(MStatus* status = 0) const;
    MObject item(MStatus* status = 0) const;
    static const char* className();

private:
    bool objectHasFnOnFilterOrList(const MObject& object);
    std::vector<int64_t> nodes_;
    size_t at_;
    MFn::Type filter_;
    MIntArray filterList_;
    bool useFilterList_;
};

class MItDependencyGraph {
public:
    enum Direction { kDownstream, kUpstream };
    enum Traversal { kDepthFirst, kBreadthFirst };
    enum Level { kNodeLevel, kPlugLevel };
    enum Relationship { kDependsOn, kConnectedTo, kEvaluationGraph };
    MItDependencyGraph(MObject& root, MFn::Type filter = MFn::kInvalid, Direction direction = kDownstream,
                       Traversal traversal = kDepthFirst, Level level = kNodeLevel, MStatus* status = 0);
    MItDependencyGraph(MPlug& root, MFn::Type filter = MFn::kInvalid, Direction direction = kDownstream,
                       Traversal traversal = kDepthFirst, Level level = kPlugLevel, MStatus* status = 0);
    MItDependencyGraph(MObject& root, MFn::Type filter, Direction direction, Traversal traversal, Level level,
                       Relationship relationship, MStatus* status = 0);
    MItDependencyGraph(MPlug& root, MFn::Type filter, Direction direction, Traversal traversal, Level level,
                       Relationship relationship, MStatus* status = 0);
    MItDependencyGraph(MObject& rootNode, MPlug& rootPlug, MIteratorType& infoObject,
                       Direction direction = kDownstream, Traversal traversal = kDepthFirst,
                       Level level = kNodeLevel, MStatus* status = 0);
    MItDependencyGraph(MObject& rootNode, MPlug& rootPlug, MIteratorType& infoObject, Direction direction,
                       Traversal traversal, Level level, Relationship relationship, MStatus* status = 0);
    ~MItDependencyGraph();
    bool isDone(MStatus* status = 0) const;
    MStatus next();
    MStatus reset();
    MStatus resetTo(MObject& rootNode, MFn::Type filter = MFn::kInvalid, Direction direction = kDownstream,
                    Traversal traversal = kDepthFirst, Level level = kNodeLevel,
                    Relationship relationship = kDependsOn);
    MStatus resetTo(MPlug& rootPlug, MFn::Type filter = MFn::kInvalid, Direction direction = kDownstream,
                    Traversal traversal = kDepthFirst, Level level = kPlugLevel,
                    Relationship relationship = kDependsOn);
    MStatus resetTo(MObject* rootNode, MPlug* rootPlug, MIteratorType& infoObject,
                    Direction direction = kDownstream, Traversal traversal = kDepthFirst,
                    Level level = kPlugLevel, Relationship relationship = kDependsOn);
    MStatus prune();
    MObject currentItem(MStatus* status = 0);
    MObject thisNode(MStatus* status = 0);
    MObject rootNode(MStatus* status = 0);
    MPlug rootPlug(MStatus* status = 0);
    MFn::Type currentFilter(MStatus* status = 0);
    MStatus setCurrentFilter(MFn::Type filter);
    MStatus resetFilter();
    bool isPruningOnFilter(MStatus* status = 0);
    MStatus enablePruningOnFilter();
    MStatus disablePruningOnFilter();
    bool isDirectionDownStream(MStatus* status = 0);
    Direction currentDirection(MStatus* status = 0) const;
    MStatus toggleDirection();
    bool isTraversalDepthFirst(MStatus* status = 0);
    Traversal currentTraversal(MStatus* status = 0);
    MStatus toggleTraversal();
    bool atNodeLevel(MStatus* status = 0);
    Level currentLevel(MStatus* status = 0);
    Relationship currentRelationship(MStatus* status = 0);
    MStatus setCurrentRelationship(Relationship relationship);
    MStatus setTraversalOverWorldSpaceDependents(bool value);
    bool isTraversingOverWorldSpaceDependents(MStatus* status = 0);
    MStatus toggleLevel();
    bool thisNodeHasUnknownType(MStatus* status = 0);
    MPlug thisPlug(MStatus* status = 0);
    MPlug previousPlug(MStatus* status = 0);
    MStatus getNodesVisited(MObjectArray& nodesVisited) const;
    MStatus getPlugsVisited(MPlugArray& plugsVisited) const;
    MStatus getNodePath(MObjectArray& path) const;
    MStatus getPlugPath(MPlugArray& path) const;
    static const char* className() { return "MItDependencyGraph"; }

private:
    void azWalk();
    int64_t root_;
    MFn::Type filter_;
    Direction direction_;
    Traversal traversal_;
    Level level_;
    Relationship relationship_;
    bool pruning_;
    bool overWorld_;
    MPlug rootPlug_;
    std::vector<int64_t> found_;
    std::vector<int64_t> nodesVisited_;
    std::vector<MPlug> plugs_;
    size_t at_;
};

// ---------------------------------------------------------------------------------------------------------------------
// Deformers

class MFnGeometryFilter : public MFnDependencyNode {
public:
    MFnGeometryFilter();
    MFnGeometryFilter(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MStatus getInputGeometry(MObjectArray& out) const;
    MStatus getOutputGeometry(MObjectArray& out) const;
    MObject inputShapeAtIndex(unsigned int index, MStatus* status = 0) const;
    MObject outputShapeAtIndex(unsigned int index, MStatus* status = 0) const;
    unsigned int indexForOutputShape(const MObject& shape, MStatus* status = 0) const;
    MStatus getPathAtIndex(unsigned int index, MDagPath& out) const;
    float envelope(MStatus* status = 0) const;
    MStatus setEnvelope(float envelope);
    MObject deformerSet(MStatus* status = 0) const;
    unsigned int numOutputConnections(MStatus* status = 0) const;
    unsigned int indexForGroupId(unsigned int groupId, MStatus* status = 0) const;
    unsigned int groupIdAtIndex(unsigned int index, MStatus* status = 0) const;

private:
    void azGeometry(std::vector<std::string>& names, std::vector<int>& indices) const;
};

class MFnWeightGeometryFilter : public MFnGeometryFilter {
public:
    MFnWeightGeometryFilter();
    MFnWeightGeometryFilter(const MObject& o, MStatus* status = 0);
    virtual MFn::Type type() const;
    MStatus getWeights(unsigned int index, const MObject& components, MFloatArray& weights) const;
    MStatus setWeight(const MDagPath& path, unsigned int index, const MObject& components, float weight);
    MStatus setWeight(const MDagPath& path, unsigned int index, const MObject& components, MFloatArray& weights);
};
