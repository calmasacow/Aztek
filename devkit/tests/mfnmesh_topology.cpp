// MFnMesh polygon creation, editing and the smooth mesh, through the public kit header.
#include <maya/MFnMesh.h>
#include <maya/MFnMeshData.h>
#include <maya/MMeshSmoothOptions.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static MPointArray square(double x, double y) {
    MPointArray points;
    points.append(MPoint(x, y, 0));
    points.append(MPoint(x + 1, y, 0));
    points.append(MPoint(x + 1, y + 1, 0));
    points.append(MPoint(x, y + 1, 0));
    return points;
}

int main() {
    MFnMeshData dataFn;
    MStatus status = MS::kFailure;
    MObject data = dataFn.create(&status);
    check(status == MS::kSuccess, "mesh data is created");
    MFnMesh mesh(data, &status);
    check(status == MS::kSuccess, "the mesh function set takes the data");

    int face = -1;
    MObject faceObj = mesh.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj, &status);
    check(status == MS::kSuccess && !faceObj.isNull() && face == 0, "addPolygon makes the first face");
    check(mesh.numVertices(&status) == 4 && mesh.numPolygons(&status) == 1, "the first polygon has four vertices");
    check(mesh.numFaceVertices(&status) == 4, "the first polygon has four corners");
    check(mesh.numEdges(&status) == 4, "the first polygon has four edges");

    MPointArray adjacent = square(1, 0);
    MObject second = mesh.addPolygon(adjacent, face, true, 1e-6, MObject::kNullObj, &status);
    check(status == MS::kSuccess && face == 1, "the adjacent polygon is added");
    check(mesh.numPolygons(&status) == 2, "the mesh has two polygons");
    check(mesh.numVertices(&status) == 6, "mergeVertices shares the common edge");
    check(mesh.numEdges(&status) == 7, "the shared edge is one edge");

    MIntArray corners;
    check(mesh.getPolygonVertices(0, corners) == MS::kSuccess && corners.length() == 4, "getPolygonVertices reads the face");
    check(mesh.deleteFace(1) == MS::kSuccess && mesh.numPolygons(&status) == 1, "deleteFace drops a face");
    check(mesh.numFaceVertices(&status) == 4, "the remaining face keeps its corners");

    MIntArray extrude;
    extrude.append(0);
    MFloatVector up(0, 0, 1);
    check(mesh.extrudeFaces(extrude, 1, &up, false) == MS::kSuccess, "extrudeFaces succeeds");
    check(mesh.numPolygons(&status) == 5, "the extrusion adds a top face and four sides");
    check(mesh.numVertices(&status) == 10, "the extrusion adds four vertices");

    MObject smoothObj = mesh.generateSmoothMesh(MObject::kNullObj, 0, &status);
    check(status == MS::kSuccess && !smoothObj.isNull(), "generateSmoothMesh returns an object");
    MFnMesh smooth(smoothObj, &status);
    check(status == MS::kSuccess && smooth.numPolygons(&status) == mesh.numPolygons(&status),
          "the smooth mesh keeps the polygon count");

    MMeshSmoothOptions options;
    check(options.divisions(&status) == 1 && status == MS::kSuccess, "the smooth options start at one division");
    options.setDivisions(3, &status);
    check(options.divisions(&status) == 3, "the smooth options keep the divisions");
    options.setSmoothness(0.75f, &status);
    check(status == MS::kSuccess && options.smoothness(&status) == 0.75f,
          "the smooth options keep the smoothness");
    options.setSubdivisionType(MMeshSmoothOptions::kOpenSubdivCatmullClarkAdaptive, &status);
    check(status == MS::kSuccess
              && options.subdivisionType(&status) == MMeshSmoothOptions::kOpenSubdivCatmullClarkAdaptive,
          "the smooth options keep the subdivision type");
    check(mesh.setSmoothMeshDisplayOptions(options) == MS::kSuccess, "setSmoothMeshDisplayOptions succeeds");
    MMeshSmoothOptions read;
    check(mesh.getSmoothMeshDisplayOptions(read) == MS::kSuccess && read.divisions() == 3,
          "getSmoothMeshDisplayOptions returns the settings");

    check(read.smoothness() == 0.75f
              && read.subdivisionType() == MMeshSmoothOptions::kOpenSubdivCatmullClarkAdaptive,
          "the copied options keep the smoothness and subdivision type");

    MFnMeshData freshData;
    MObject freshObj = freshData.create(&status);
    MFnMesh fresh(freshObj, &status);
    fresh.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj, &status);
    int before = fresh.numPolygons(&status);
    MIntArray duplicate;
    duplicate.append(0);
    MFloatVector offset(0, 0, 2);
    check(fresh.duplicateFaces(duplicate, &offset) == MS::kSuccess && fresh.numPolygons(&status) == before + 1,
          "duplicateFaces adds a copy");
    check(fresh.extractFaces(duplicate, &offset) == MS::kSuccess && fresh.numPolygons(&status) == before + 2,
          "extractFaces adds a copy");

    MFnMeshData edgeData;
    MObject edgeObj = edgeData.create(&status);
    MFnMesh edgeMesh(edgeObj, &status);
    edgeMesh.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj, &status);
    check(edgeMesh.deleteEdge(0) == MS::kSuccess && edgeMesh.numPolygons(&status) == 0, "deleteEdge drops the face using it");

    MFnMeshData vertexData;
    MObject vertexObj = vertexData.create(&status);
    MFnMesh vertexMesh(vertexObj, &status);
    vertexMesh.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj, &status);
    check(vertexMesh.deleteVertex(0) == MS::kSuccess && vertexMesh.numPolygons(&status) == 0,
          "deleteVertex drops the face using it");

    MFnMeshData holeData;
    MObject holeObj = holeData.create(&status);
    MFnMesh holed(holeObj, &status);
    MPointArray outer = square(0, 0);
    MIntArray loops;
    loops.append(4);
    holed.addPolygon(outer, loops, face, true, 1e-6, MObject::kNullObj, &status);
    MPointArray hole;
    hole.append(MPoint(0.25, 0.25, 0));
    hole.append(MPoint(0.75, 0.25, 0));
    hole.append(MPoint(0.75, 0.75, 0));
    hole.append(MPoint(0.25, 0.75, 0));
    MIntArray holeLoops;
    holeLoops.append(4);
    check(holed.addHoles(0, hole, holeLoops, true, 1e-6) == MS::kSuccess, "addHoles succeeds");

    MIntArray placements, edgeList;
    MFloatArray factors;
    MFloatPointArray internal;
    placements.append(0);
    edgeList.append(0);
    factors.append(0.5f);
    check(holed.split(placements, edgeList, factors, internal) == MS::kSuccess, "split succeeds");

    MIntArray subFaces;
    subFaces.append(0);
    check(holed.subdivideFaces(subFaces, 2) == MS::kSuccess, "subdivideFaces succeeds");
    MIntArray subEdges;
    subEdges.append(0);
    check(holed.subdivideEdges(subEdges, 2) == MS::kSuccess, "subdivideEdges succeeds");

    MFnMeshData collapseData;
    MObject collapseObj = collapseData.create(&status);
    MFnMesh collapse(collapseObj, &status);
    collapse.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj, &status);
    collapse.addPolygon(square(1, 0), face, true, 1e-6, MObject::kNullObj, &status);
    MIntArray both;
    both.append(0);
    both.append(1);
    check(collapse.collapseFaces(both) == MS::kSuccess, "collapseFaces succeeds");
    check(collapse.numPolygons(&status) == 1, "collapseFaces leaves one face");

    MFnMeshData collapseEdgeData;
    MObject collapseEdgeObj = collapseEdgeData.create(&status);
    MFnMesh collapseEdge(collapseEdgeObj, &status);
    collapseEdge.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj, &status);
    MIntArray oneEdge;
    oneEdge.append(0);
    check(collapseEdge.collapseEdges(oneEdge) == MS::kSuccess, "collapseEdges succeeds");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MFnMesh topology: all checks passed\n");
    return 0;
}
