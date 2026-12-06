// MItMeshPolygon: polygon components, normals, UVs, colours and topology queries.

#include <maya/MColorArray.h>
#include <maya/MFloatArray.h>
#include <maya/MFnMesh.h>
#include <maya/MIntArray.h>
#include <maya/MItMeshPolygon.h>
#include <maya/MPointArray.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItMeshPolygon::className()) == "MItMeshPolygon");
    MStatus status = MS::kFailure;
    MPointArray points;
    points.append(MPoint(0, 0, 0));
    points.append(MPoint(1, 0, 0));
    points.append(MPoint(1, 1, 0));
    points.append(MPoint(0, 1, 0));
    MIntArray counts, connects;
    counts.append(4);
    for (int i = 0; i < 4; ++i) connects.append(i);
    MFloatArray u, v;
    for (int i = 0; i < 4; ++i) {
        u.append(i == 1 || i == 2 ? 1.0f : 0.0f);
        v.append(i >= 2 ? 1.0f : 0.0f);
    }
    MFnMesh meshFn;
    MObject mesh = meshFn.create(4, 1, points, counts, connects, u, v, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !mesh.isNull());

    MFnMesh colored(mesh, &status);
    CHECK(status == MS::kSuccess);
    MString colorSet = colored.createColorSetWithName("azColor", 0, 0, &status);
    CHECK(status == MS::kSuccess);
    MColorArray colors;
    colors.append(MColor(1, 0, 0));
    colors.append(MColor(0, 1, 0));
    colors.append(MColor(0, 0, 1));
    colors.append(MColor(1, 1, 0));
    CHECK(colored.setColors(colors, &colorSet) == MS::kSuccess);

    MItMeshPolygon it(mesh, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!it.isDone(&status) && status == MS::kSuccess);
    CHECK(it.count(&status) == 1 && status == MS::kSuccess);
    CHECK(it.index(&status) == 0 && status == MS::kSuccess);
    CHECK(it.polygonVertexCount(&status) == 4 && status == MS::kSuccess);

    MObject component = it.polygon(&status);
    CHECK(status == MS::kSuccess && !component.isNull());
    MObject current = it.currentItem(&status);
    CHECK(!current.isNull() && status == MS::kSuccess);
    CHECK(it.vertexIndex(0, &status) == 0 && status == MS::kSuccess);
    CHECK(it.vertexIndex(3, &status) == 3 && status == MS::kSuccess);
    CHECK(it.vertexIndex(4, &status) == 0 && status == MStatus::kInvalidParameter);

    MIntArray vertices;
    CHECK(it.getVertices(vertices) == MS::kSuccess && vertices.length() == 4);
    MPointArray corners;
    CHECK(it.getPoints(corners) == MS::kSuccess && corners.length() == 4);
    CHECK(corners[0].x == 0 && corners[2].y == 1);
    CHECK(it.setPoints(corners) == MS::kSuccess);
    MPoint centre = it.center(MSpace::kObject, &status);
    CHECK(status == MS::kSuccess && std::fabs(centre.x - 0.5) < 1e-6 && std::fabs(centre.y - 0.5) < 1e-6);

    MVector normal;
    CHECK(it.getNormal(normal, MSpace::kObject) == MS::kSuccess && std::fabs(normal.z) > 0.9);
    CHECK(it.getNormal(0, normal, MSpace::kObject) == MS::kSuccess);
    MVectorArray normals;
    CHECK(it.getNormals(normals, MSpace::kObject) == MS::kSuccess && normals.length() == 4);
    CHECK(it.normalIndex(0, &status) == 0 && status == MS::kSuccess);
    CHECK(it.tangentIndex(1, &status) == 1 && status == MS::kSuccess);

    CHECK(it.hasUVs(&status) && status == MS::kSuccess);
    CHECK(it.hasUVs(MString("map1"), &status) && status == MS::kSuccess);
    float2 uvCorner;
    CHECK(it.getUV(1, uvCorner, 0) == MS::kSuccess && uvCorner[0] == 1.0f && uvCorner[1] == 0.0f);
    MFloatArray us, vs;
    CHECK(it.getUVs(us, vs, 0) == MS::kSuccess && us.length() == 4 && vs.length() == 4);
    int uvIndex = -1;
    float uu = 0, vv = 0;
    CHECK(it.getUVIndex(1, uvIndex, uu, vv, 0) == MS::kSuccess && uu == 1.0f && vv == 0.0f);
    CHECK(it.getUVIndex(1, uvIndex, 0) == MS::kSuccess);
    MStringArray uvSets;
    CHECK(it.getUVSetNames(uvSets) == MS::kSuccess && uvSets.length() >= 1);

    float2 lookup;
    lookup[0] = 1.0f;
    lookup[1] = 1.0f;
    MPoint atUV;
    CHECK(it.getPointAtUV(atUV, lookup, MSpace::kObject, 0, 0.1f) == MS::kSuccess);
    CHECK(std::fabs(atUV.x - 1.0) < 1e-5 && std::fabs(atUV.y - 1.0) < 1e-5);
    MVector n, tu, tv;
    CHECK(it.getAxisAtUV(n, tu, tv, lookup, MSpace::kObject, 0, 0.1f) == MS::kSuccess);
    MPoint fromPoint(1, 1, 0);
    float2 foundUV;
    CHECK(it.getUVAtPoint(fromPoint, foundUV, MSpace::kObject, 0) == MS::kSuccess);
    CHECK(foundUV[0] == 1.0f && foundUV[1] == 1.0f);
    CHECK(it.setUV(0, uvCorner, 0) == MS::kSuccess);
    CHECK(it.setUVs(us, vs, 0) == MS::kSuccess);

    CHECK(it.hasColor(&status) && status == MS::kSuccess);
    CHECK(it.hasColor(0, &status) && status == MS::kSuccess);
    MColor color;
    CHECK(it.getColor(color, 0) == MS::kSuccess);
    CHECK(it.getColors(colors, 0) == MS::kSuccess && colors.length() == 4);
    int colorCount = 0;
    CHECK(it.numColors(colorCount, 0) == MS::kSuccess);
    int colorIndex = -1;
    CHECK(it.getColorIndex(0, colorIndex, 0) == MS::kSuccess);
    MIntArray colorIndices;
    CHECK(it.getColorIndices(colorIndices, 0) == MS::kSuccess && colorIndices.length() == 4);

    double area = 0;
    CHECK(it.getArea(area) == MS::kSuccess && area > 0.9 && area < 1.1);
    double uvArea = 0;
    CHECK(it.getUVArea(uvArea, 0) == MS::kSuccess && uvArea > 0.9 && uvArea < 1.1);
    CHECK(!it.zeroArea(&status) && status == MS::kSuccess);
    CHECK(!it.zeroUVArea(&status) && status == MS::kSuccess);
    CHECK(!it.zeroUVArea(MString("map1"), &status) && status == MS::kSuccess);

    MIntArray edges, faces, connectedVertices;
    CHECK(it.getEdges(edges) == MS::kSuccess && edges.length() == 4);
    CHECK(it.getConnectedFaces(faces) == MS::kSuccess);
    CHECK(it.getConnectedEdges(edges) == MS::kSuccess && edges.length() == 0);
    CHECK(it.getConnectedVertices(connectedVertices) == MS::kSuccess && connectedVertices.length() == 0);
    CHECK(it.isConnectedToEdge(0, &status) == false && status == MS::kSuccess);
    CHECK(it.isConnectedToVertex(0, &status) == false && status == MS::kSuccess);
    CHECK(!it.isConnectedToFace(-1, &status) && status == MS::kSuccess);
    int connected = -1;
    CHECK(it.numConnectedFaces(connected) == MS::kSuccess && connected == 0);
    CHECK(it.numConnectedEdges(connected) == MS::kSuccess && connected == 0);
    CHECK(it.onBoundary(&status) && status == MS::kSuccess);

    CHECK(it.isPlanar(&status) && status == MS::kSuccess);
    CHECK(it.isStarlike(&status) && status == MS::kSuccess);
    CHECK(!it.isHoled(&status) && status == MS::kSuccess);
    CHECK(!it.isLamina(&status) && status == MS::kSuccess);
    CHECK(!it.isUVReversed(0, &status) && status == MS::kSuccess);
    CHECK(it.updateSurface() == MS::kSuccess);
    CHECK(it.geomChanged() == MS::kSuccess);
    CHECK(it.hasValidTriangulation(&status) && status == MS::kSuccess);
    CHECK(it.next() == MS::kSuccess && it.isDone(&status) && status == MS::kSuccess);
    return 0;
}
