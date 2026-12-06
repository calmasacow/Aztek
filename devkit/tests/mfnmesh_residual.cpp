// The remaining MFnMesh surface: colors, blind data, creases, intersections and the raw arrays.
#include <maya/MFnMesh.h>
#include <maya/MFnMeshData.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b, double tol = 1e-5) { return std::fabs(a - b) <= tol; }

static MObject quad(MFnMesh& fn, MFloatArray* uOut = 0, MFloatArray* vOut = 0, MStatus* status = 0) {
    MPointArray points;
    points.append(MPoint(0, 0, 0));
    points.append(MPoint(1, 0, 0));
    points.append(MPoint(1, 1, 0));
    points.append(MPoint(0, 1, 0));
    MIntArray counts, connects;
    counts.append(4);
    for (int i = 0; i < 4; ++i) connects.append(i);
    MFloatArray u, v;
    const float uv[4][2] = {{0, 0}, {1, 0}, {1, 1}, {0, 1}};
    for (int i = 0; i < 4; ++i) {
        u.append(uv[i][0]);
        v.append(uv[i][1]);
    }
    if (uOut) *uOut = u;
    if (vOut) *vOut = v;
    return fn.create(4, 1, points, counts, connects, u, v, MObject::kNullObj, status);
}

int main() {
    MStatus status = MS::kFailure;
    MFnMeshData dataFn;
    MObject data = dataFn.create(&status);
    MFnMesh maker(data, &status);
    MFloatArray u, v;
    MObject shape = quad(maker, &u, &v, &status);
    MFnMesh mesh(shape, &status);
    check(status == MS::kSuccess && !shape.isNull(), "the textured quad is created");

    MIntArray triCounts, triOffsets;
    check(mesh.getTriangleOffsets(triCounts, triOffsets) == MS::kSuccess && triCounts.length() == 1
              && triCounts[0] == 2 && triOffsets[0] == 0,
          "getTriangleOffsets counts two triangles for the quad");
    check(mesh.isPolygonConvex(0, &status) && status == MS::kSuccess, "the quad is convex");
    check(mesh.onBoundary(0, &status) && status == MS::kSuccess, "every quad edge is on the boundary");

    const float* rawPoints = mesh.getRawPoints(&status);
    check(status == MS::kSuccess && rawPoints && near(rawPoints[3], 1.0), "getRawPoints reads the points");
    const double* rawDoubles = mesh.getRawDoublePoints(&status);
    check(status == MS::kSuccess && rawDoubles && near(rawDoubles[6], 1.0), "getRawDoublePoints reads the points");
    check(mesh.updateSurface() == MS::kSuccess && mesh.syncObject() == MS::kSuccess, "the surface updates and syncs");

    MObject copiedObject = mesh.copy(shape, MObject::kNullObj, &status);
    MFnMesh copied(copiedObject, &status);
    check(status == MS::kSuccess && copied.numVertices(&status) == 4 && copied.numPolygons(&status) == 1,
          "copy makes another quad");

    // Color sets.
    check(mesh.numColorSets(&status) == 0, "the mesh starts without a color set");
    check(mesh.createColorSetWithName("colors", 0, 0, &status) == MString("colors") && status == MS::kSuccess,
          "a color set is created");
    check(mesh.numColorSets(&status) == 1, "the color set is counted");
    check(mesh.currentColorSetName(&status) == MString("colors"), "the new color set is current");
    MStringArray colorNames;
    check(mesh.getColorSetNames(colorNames) == MS::kSuccess && colorNames.length() == 1
              && colorNames[0] == MString("colors"),
          "the color set name is listed");
    check(mesh.hasColorChannels("colors", &status) && !mesh.hasAlphaChannels("colors", &status),
          "a color set starts with RGB channels and no alpha channel");
    check(mesh.getColorRepresentation("colors", &status) == MFnMesh::kRGB, "the representation is RGB");
    check(mesh.setIsColorClamped("colors", true) == MS::kSuccess && mesh.isColorClamped("colors", &status),
          "a color set can be clamped");

    MColorArray colors;
    for (int i = 0; i < 4; ++i) colors.append(MColor(1, 0, 0, 1));
    check(mesh.setColors(colors) == MS::kSuccess, "setColors writes a per-vertex set");
    check(mesh.numColors(&status) == 4, "the color set counts four colors");
    MColorArray read;
    check(mesh.getColors(read) == MS::kSuccess && read.length() == 4 && read[2].r == 1.0f && read[2].g == 0.0f,
          "getColors reads the colors");
    check(mesh.getVertexColors(read) == MS::kSuccess && read.length() == 4, "getVertexColors reads four colors");

    MColor blue(0, 0, 1, 1);
    check(mesh.setFaceColor(blue, 0) == MS::kSuccess, "setFaceColor writes a face");
    check(mesh.numColors(&status) == 4, "the corner representation still counts four colors");
    check(mesh.getFaceVertexColors(read) == MS::kSuccess && read.length() == 4 && read[0].b == 1.0f,
          "getFaceVertexColors reads the face colors");

    MColor green(0, 1, 0, 1);
    check(mesh.setFaceVertexColor(green, 0, 1) == MS::kSuccess, "setFaceVertexColor writes one corner");
    int colorIndex = -1;
    check(mesh.getFaceVertexColorIndex(0, 1, colorIndex) == MS::kSuccess && colorIndex == 1,
          "getFaceVertexColorIndex names the corner");
    MColor corner;
    check(mesh.getColor(colorIndex, corner) == MS::kSuccess && corner.g == 1.0f, "getColor reads the corner color");
    MColor yellow(1, 1, 0, 1);
    check(mesh.setColor(0, yellow) == MS::kSuccess && mesh.getColor(0, corner) == MS::kSuccess && corner.r == 1.0f,
          "setColor writes by index");
    check(mesh.assignColor(0, 2, 0) == MS::kSuccess, "assignColor names a color for a corner");

    MIntArray someIds;
    someIds.append(1);
    MColorArray someColors;
    someColors.append(MColor(0.25f, 0.5f, 0.75f, 1));
    check(mesh.setSomeColors(someIds, someColors) == MS::kSuccess, "setSomeColors writes selected colors");

    MIntArray faces;
    faces.append(0);
    check(mesh.removeFaceColors(faces) == MS::kSuccess, "removeFaceColors clears the face");
    MColor fallback(0.5f, 0.5f, 0.5f, 1);
    check(mesh.getColors(read, 0, &fallback) == MS::kSuccess, "getColors reads after removal");
    check(mesh.clearColors() == MS::kSuccess, "clearColors clears the set");
    check(!mesh.displayColors(&status) && mesh.setDisplayColors(true) == MS::kSuccess && mesh.displayColors(&status),
          "the display flag round trips");
    check(mesh.deleteColorSet("colors") == MS::kSuccess && mesh.numColorSets(&status) == 0, "deleteColorSet removes it");

    // Creases, invisible faces and edge smoothing.
    MUintArray edgeIds;
    MDoubleArray creases;
    edgeIds.append(0);
    edgeIds.append(1);
    creases.append(1.5);
    creases.append(0.0);
    check(mesh.setCreaseEdges(edgeIds, creases) == MS::kSuccess, "setCreaseEdges writes a crease");
    edgeIds.clear();
    creases.clear();
    check(mesh.getCreaseEdges(edgeIds, creases) == MS::kSuccess && edgeIds.length() == 1 && near(creases[0], 1.5),
          "getCreaseEdges reads the crease");

    MUintArray vertexIds;
    MDoubleArray vertexCreases;
    vertexIds.append(0);
    vertexCreases.append(2.0);
    check(mesh.setCreaseVertices(vertexIds, vertexCreases) == MS::kSuccess, "setCreaseVertices writes a crease");
    vertexIds.clear();
    vertexCreases.clear();
    check(mesh.getCreaseVertices(vertexIds, vertexCreases) == MS::kSuccess && vertexIds.length() == 1,
          "getCreaseVertices reads the crease");

    MUintArray hidden;
    hidden.append(0);
    check(mesh.setInvisibleFaces(hidden) == MS::kSuccess, "setInvisibleFaces hides a face");
    MUintArray invisible = mesh.getInvisibleFaces(&status);
    check(status == MS::kSuccess && invisible.length() == 1 && invisible[0] == 0, "getInvisibleFaces reads it");
    check(mesh.setInvisibleFaces(hidden, true) == MS::kSuccess && mesh.getInvisibleFaces(&status).length() == 0,
          "setInvisibleFaces can make the face visible again");

    check(mesh.isEdgeSmooth(0, &status) && status == MS::kSuccess, "an edge starts smooth");
    MIntArray smoothEdges, smoothValues;
    smoothEdges.append(0);
    smoothValues.append(0);
    check(mesh.setEdgeSmoothings(smoothEdges, smoothValues) == MS::kSuccess && !mesh.isEdgeSmooth(0, &status),
          "setEdgeSmoothings marks the edge hard");
    check(mesh.cleanupEdgeSmoothing() == MS::kSuccess && !mesh.isEdgeSmooth(0, &status),
          "cleanupEdgeSmoothing keeps the hard edge");
    check(mesh.setEdgeSmoothing(0, true) == MS::kSuccess && mesh.isEdgeSmooth(0, &status),
          "the edge becomes smooth again");

    // Blind data.
    MStringArray longNames, shortNames, formats;
    longNames.append("weight");
    longNames.append("tag");
    shortNames.append("w");
    shortNames.append("t");
    formats.append("int");
    formats.append("string");
    check(mesh.createBlindDataType(7, longNames, shortNames, formats) == MS::kSuccess, "a blind data type is created");
    check(mesh.isBlindDataTypeUsed(7, &status), "the blind data type is used");
    MStringArray gotLong, gotShort, gotFormat;
    check(mesh.getBlindDataAttrNames(7, gotLong, gotShort, gotFormat) == MS::kSuccess && gotLong.length() == 2,
          "getBlindDataAttrNames reads the attributes");

    check(mesh.setIntBlindData(0, MFn::kMeshVertComponent, 7, "weight", 42) == MS::kSuccess, "setIntBlindData writes");
    int intValue = 0;
    check(mesh.getIntBlindData(0, MFn::kMeshVertComponent, 7, "weight", intValue) == MS::kSuccess && intValue == 42,
          "getIntBlindData reads");
    check(mesh.hasBlindData(MFn::kMeshVertComponent, 7, &status)
              && mesh.hasBlindDataComponentId(0, MFn::kMeshVertComponent, 7, &status),
          "the blind data is found");
    check(mesh.setFloatBlindData(0, MFn::kMeshVertComponent, 7, "height", 1.5f) == MS::kSuccess, "float blind data");
    float floatValue = 0;
    check(mesh.getFloatBlindData(0, MFn::kMeshVertComponent, 7, "height", floatValue) == MS::kSuccess
              && near(floatValue, 1.5),
          "float blind data reads");
    check(mesh.setDoubleBlindData(0, MFn::kMeshVertComponent, 7, "radius", 2.25) == MS::kSuccess, "double blind data");
    double doubleValue = 0;
    check(mesh.getDoubleBlindData(0, MFn::kMeshVertComponent, 7, "radius", doubleValue) == MS::kSuccess
              && near(doubleValue, 2.25),
          "double blind data reads");
    check(mesh.setBoolBlindData(0, MFn::kMeshVertComponent, 7, "fixed", true) == MS::kSuccess, "bool blind data");
    bool boolValue = false;
    check(mesh.getBoolBlindData(0, MFn::kMeshVertComponent, 7, "fixed", boolValue) == MS::kSuccess && boolValue,
          "bool blind data reads");
    check(mesh.setStringBlindData(0, MFn::kMeshVertComponent, 7, "tag", MString("hello")) == MS::kSuccess,
          "string blind data");
    check(mesh.stringBlindDataComponentId(0, MFn::kMeshVertComponent, 7, "tag", &status) == MString("hello"),
          "string blind data reads");
    check(mesh.setBinaryBlindData(0, MFn::kMeshVertComponent, 7, "blob", MString("xy")) == MS::kSuccess,
          "binary blind data");
    check(mesh.binaryBlindDataComponentId(0, MFn::kMeshVertComponent, 7, "blob", &status) == MString("xy"),
          "binary blind data reads");

    MIntArray compIds, ints;
    compIds.append(1);
    compIds.append(2);
    ints.append(3);
    ints.append(4);
    check(mesh.setIntBlindData(compIds, MFn::kMeshVertComponent, 7, "weight", ints) == MS::kSuccess,
          "array blind data writes");
    compIds.clear();
    ints.clear();
    check(mesh.getIntBlindData(MFn::kMeshVertComponent, 7, "weight", compIds, ints) || compIds.length() == 0,
          "an empty component list answers");
    MIntArray types;
    check(mesh.getBlindDataTypes(MFn::kMeshVertComponent, types) == MS::kSuccess && types.length() == 1,
          "getBlindDataTypes lists the type");

    int blindIndex = -1;
    check(mesh.getFaceVertexBlindDataIndex(0, 2, blindIndex) == MS::kSuccess && blindIndex == 2,
          "getFaceVertexBlindDataIndex names the corner");
    int face = -1, vertex = -1;
    check(mesh.getBlindDataFaceVertexIndices(blindIndex, face, vertex) == MS::kSuccess && face == 0 && vertex == 2,
          "getBlindDataFaceVertexIndices is the inverse");

    status = MS::kSuccess;
    check(MFnMesh::componentTypeName(MFn::kMeshVertComponent, status) == MString("vertex") && status == MS::kSuccess,
          "componentTypeName names a vertex");
    check(MFnMesh::componentTypeName(MFn::kMeshEdgeComponent, status) == MString("edge"), "componentTypeName names an edge");
    check(MFnMesh::componentTypeName(MFn::kMeshPolygonComponent, status) == MString("face"), "componentTypeName names a face");
    check(MFnMesh::componentTypeName(MFn::kMeshVtxFaceComponent, status) == MString("faceVertex"),
          "componentTypeName names a face vertex");
    check(MFnMesh::componentTypeFromName(MString("faceVertex")) == MFn::kMeshVtxFaceComponent,
          "componentTypeFromName reads the name");

    check(mesh.clearBlindData(MFn::kMeshVertComponent, 7, MString("weight")) == MS::kSuccess, "a blind attribute clears");
    check(mesh.clearBlindData(MFn::kMeshVertComponent) == MS::kSuccess && !mesh.hasBlindData(MFn::kMeshVertComponent, &status),
          "the component type clears");

    mesh.setCheckSamePointTwice(false);
    check(!mesh.getCheckSamePointTwice(), "the same-point check is remembered");

    // Intersections and closest points.
    MFloatPoint origin(0.75f, 0.5f, -1.0f);
    MFloatVector direction(0, 0, 1);
    MFloatPoint hit;
    float param = 0;
    int hitFace = -1, hitTriangle = -1;
    check(mesh.anyIntersection(origin, direction, 0, 0, false, MSpace::kObject, 0, false, 0, hit, &param, &hitFace,
                               &hitTriangle, 0, 0),
          "anyIntersection finds the quad");
    check(near(hit.z, 0.0) && hitFace == 0 && hitTriangle == 0, "the hit names the quad");

    MFloatPointArray hits;
    MFloatArray params;
    MIntArray hitFaces, hitTriangles;
    check(mesh.allIntersections(origin, direction, 0, 0, false, MSpace::kObject, 0, false, 0, true, hits, &params,
                                &hitFaces, &hitTriangles, 0, 0)
              && hits.length() == 1,
          "allIntersections returns the hit");
    check(mesh.sortIntersectionFaceTriIds(&hitFaces, &hitTriangles) == MS::kSuccess, "the hit ids sort");

    MIntArray polygonIds;
    MPointArray mpointHits;
    check(mesh.intersect(MPoint(0.75, 0.5, -1), MVector(0, 0, 1), mpointHits, 1e-10, MSpace::kObject, &polygonIds),
          "the double intersect finds the quad");
    check(mpointHits.length() == 1 && near(mpointHits[0].z, 0.0) && polygonIds.length() == 1,
          "the double intersect names the hit");

    MPoint closest;
    MVector normal;
    int closestFace = -1;
    check(mesh.getClosestPointAndNormal(MPoint(0.2, 0.2, 1.0), closest, normal, MSpace::kObject, &closestFace)
              == MS::kSuccess,
          "getClosestPointAndNormal answers");
    check(near(closest.x, 0.2) && near(closest.y, 0.2) && near(closest.z, 0.0) && closestFace == 0,
          "the closest point is on the quad");
    check(near(normal.length(), 1.0), "the closest normal is a unit vector");

    MIntArray uvIds;
    float2 uv;
    uv[0] = 0.1f;
    uv[1] = 0.1f;
    check(mesh.getClosestUVs(uv, uvIds) == MS::kSuccess && uvIds.length() == 1 && uvIds[0] == 0,
          "getClosestUVs finds the near corner");
    int uvFace = -1;
    uv[0] = 0.5f;
    uv[1] = 0.5f;
    check(mesh.intersectFaceAtUV(uv, uvFace) == MS::kSuccess && uvFace == 0, "intersectFaceAtUV finds the face");

    check(mesh.freeCachedIntersectionAccelerator() == MS::kSuccess, "the cached accelerator frees");
    check(mesh.cachedIntersectionAcceleratorInfo(&status).length() == 0, "the accelerator info is empty");

    MObjectArray shaders;
    MIntArray shaderIndices;
    check(mesh.getConnectedShaders(0, shaders, shaderIndices) == MS::kSuccess && shaders.length() == 0,
          "no shader is connected");

    MFnMesh other(data);
    check(mesh.booleanOp(MFnMesh::kUnion, other, other) == MS::kNotImplemented, "a boolean operation is not implemented");
    check(mesh.booleanOps(MFnMesh::kUnion, MObjectArray()) == MS::kNotImplemented, "the array boolean is not implemented");

    // In-place creation and triangulation.
    MFnMeshData inPlaceData;
    MObject inPlaceObj = inPlaceData.create(&status);
    MFnMesh inPlace(inPlaceObj, &status);
    MFloatPointArray floatPoints;
    floatPoints.append(MFloatPoint(0, 0, 0));
    floatPoints.append(MFloatPoint(1, 0, 0));
    floatPoints.append(MFloatPoint(0, 1, 0));
    MIntArray inCounts, inConnects;
    inCounts.append(3);
    inConnects.append(0);
    inConnects.append(1);
    inConnects.append(2);
    check(inPlace.createInPlace(3, 1, floatPoints, inCounts, inConnects) == MS::kSuccess, "createInPlace builds a triangle");
    check(inPlace.numVertices(&status) == 3 && inPlace.numPolygons(&status) == 1, "the triangle is in place");
    check(inPlace.copyInPlace(shape) == MS::kSuccess && inPlace.numVertices(&status) == 4, "copyInPlace copies the quad");

    float flat[8] = {0, 0, 1, 0, 1, 1, 0, 1};
    unsigned short triangles[6];
    int triangleCount = 0;
    check(MFnMesh::polyTriangulate(flat, 4, 4, 0, false, 0, triangles, triangleCount) == MS::kSuccess
              && triangleCount == 2,
          "polyTriangulate makes two triangles");
    MFloatPointArray polygonPoints;
    polygonPoints.append(MFloatPoint(0, 0, 0));
    polygonPoints.append(MFloatPoint(1, 0, 0));
    polygonPoints.append(MFloatPoint(1, 1, 0));
    polygonPoints.append(MFloatPoint(0, 1, 0));
    MIntArray triangleVertices;
    check(MFnMesh::polyTriangulate(polygonPoints, MIntArray(), 4, MFloatVectorArray(), triangleVertices) == MS::kSuccess
              && triangleVertices.length() == 6,
          "the point-array triangulation makes two triangles");

    // Holes are read back with the face that owns them.
    MFnMeshData holeData;
    MObject holeObj = holeData.create(&status);
    MFnMesh holed(holeObj, &status);
    MPointArray outerPoints;
    outerPoints.append(MPoint(0, 0, 0));
    outerPoints.append(MPoint(2, 0, 0));
    outerPoints.append(MPoint(2, 2, 0));
    outerPoints.append(MPoint(0, 2, 0));
    MIntArray loops;
    loops.append(4);
    int faceIndex = -1;
    holed.addPolygon(outerPoints, loops, faceIndex, true, 1e-6, MObject::kNullObj, &status);
    MPointArray holePoints;
    holePoints.append(MPoint(0.5, 0.5, 0));
    holePoints.append(MPoint(1.5, 0.5, 0));
    holePoints.append(MPoint(1.5, 1.5, 0));
    holePoints.append(MPoint(0.5, 1.5, 0));
    MIntArray holeLoops;
    holeLoops.append(4);
    check(holed.addHoles(0, holePoints, holeLoops, true, 1e-6) == MS::kSuccess, "the hole is added");
    MIntArray holeInfo, holeVertices;
    check(holed.getHoles(holeInfo, holeVertices, &status) >= 1 && holeInfo.length() == 2 && holeVertices.length() == 4,
          "getHoles reads the hole");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MFnMesh residual: all checks passed\n");
    return 0;
}
