#include <maya/MFnSubd.h>
#include <maya/MDoubleArray.h>
#include <maya/MIntArray.h>
#include <maya/MObjectArray.h>
#include <maya/MPointArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnSubd::className()) == "MFnSubd");
    MFnSubd maker;
    MObject empty = maker.create();
    CHECK(!empty.isNull());
    CHECK(MFnSubd(empty).type() == MFn::kSubdiv);

    CHECK(!maker.cube(1).isNull());
    CHECK(!maker.sphere(1).isNull());
    CHECK(!maker.torus(1).isNull());
    CHECK(!maker.plane(1).isNull());
    CHECK(!maker.cone(1).isNull());
    CHECK(!maker.cylinder(1).isNull());

    MPointArray positions;
    positions.append(MPoint(0, 0, 0));
    positions.append(MPoint(1, 0, 0));
    positions.append(MPoint(1, 1, 0));
    positions.append(MPoint(0, 1, 0));
    MIntArray counts;
    counts.append(4);
    MIntArray connects;
    connects.append(0); connects.append(1); connects.append(2); connects.append(3);
    MStatus status;
    MObject base = maker.createBaseMesh(false, 4, 1, positions, counts, connects, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!base.isNull());

    MFnSubd subd(base);
    CHECK(subd.type() == MFn::kSubdiv);
    CHECK(subd.vertexCount() == 4);
    CHECK(subd.polygonCount() == 1);
    CHECK(subd.edgeCount() == 4);
    CHECK(subd.levelMaxCurrent() == 0);
    CHECK(subd.levelMaxAllowed() >= 0);
    subd.levelFullySubdivideTo(1, &status);
    CHECK(status == MS::kSuccess);
    CHECK(subd.levelMaxCurrent() == 1);
    CHECK(subd.vertexCount(1) > subd.vertexCount());
    CHECK(subd.polygonCountMaxWithGivenBaseMesh(1) > 0);
    CHECK(subd.vertexIdFromBaseVertexIndex(0) == 1);
    CHECK(subd.vertexBaseIndexFromVertexId(1) == 0);
    CHECK(subd.vertexIsValid(1, &status));
    CHECK(!subd.vertexIsValid(99, &status));
    CHECK(subd.vertexValence(1) == 1);
    CHECK(subd.vertexIsBoundary(1, &status));

    MVector normal;
    CHECK(subd.vertexNormal(1, normal) == MS::kSuccess);
    MUint64Array list;
    CHECK(subd.vertexAdjacentVertices(1, list) == MS::kSuccess);
    CHECK(list.length() == 2);
    CHECK(subd.vertexIncidentEdges(1, list) == MS::kSuccess);
    CHECK(list.length() == 2);
    CHECK(subd.vertexIncidentPolygons(1, list) == MS::kSuccess);
    CHECK(list.length() == 1);

    MPoint position;
    CHECK(subd.vertexPositionGetNoEdit(1, position) == MS::kSuccess);
    CHECK(subd.vertexPositionSet(1, MPoint(0.1, 0.2, 0.3), true) == MS::kSuccess);
    CHECK(subd.vertexPositionGet(1, position) == MS::kSuccess);
    CHECK(subd.vertexEditSet(1, MVector(0.5, 0, 0), true) == MS::kSuccess);
    MVector edit;
    CHECK(subd.vertexEditGet(1, edit) == MS::kSuccess);
    CHECK(subd.editsPending() == 1);
    MUint64Array editIds;
    MVectorArray edits;
    CHECK(subd.vertexEditsGetAllNonBase(editIds, edits) == MS::kSuccess);
    CHECK(editIds.length() == 1);
    CHECK(subd.vertexEditsSetAllNonBase(editIds, edits) == MS::kSuccess);
    CHECK(subd.vertexEditsClearAllNonBase() == MS::kSuccess);
    subd.editsUpdateAll(&status);
    CHECK(status == MS::kSuccess);
    CHECK(subd.updateAllEditsAndCreases() == MS::kSuccess);

    MPointArray readPositions;
    CHECK(subd.vertexBaseMeshGet(readPositions) == MS::kSuccess);
    CHECK(readPositions.length() == 4);
    MUint64Array ids;
    CHECK(subd.vertexBaseMeshGetWithId(readPositions, ids) == MS::kSuccess);
    CHECK(ids.length() == 4);
    CHECK(subd.vertexBaseMeshSet(readPositions) == MS::kSuccess);
    CHECK(subd.vertexBaseMeshSetWithId(readPositions, ids) == MS::kSuccess);
    CHECK(subd.vertexBaseMeshAdd(2, 2, 2, &status) == 4);
    CHECK(status == MS::kSuccess);
    CHECK(subd.vertexBaseMeshAddWithIndex(3, 3, 3, 4) == MS::kSuccess);
    int polyVerts[4] = {0, 1, 2, 3};
    double u[4] = {0, 1, 1, 0}, v[4] = {0, 0, 1, 1};
    MUint64 poly2 = subd.polygonBaseMeshAdd(4, polyVerts, &status);
    CHECK(status == MS::kSuccess && poly2 == 2);
    MUint64 poly3 = subd.polygonBaseMeshAddWithUVs(4, polyVerts, u, v, &status);
    CHECK(status == MS::kSuccess && poly3 == 3);

    CHECK(subd.polygonIsValid(1, &status));
    CHECK(subd.polygonVertexCount(1, &status) == 4);
    CHECK(subd.polygonVertices(1, list) == MS::kSuccess);
    CHECK(list.length() == 4);
    CHECK(subd.polygonEdgeCount(1, &status) == 4);
    CHECK(subd.polygonEdges(1, list) == MS::kSuccess);
    CHECK(list.length() == 4);
    CHECK(subd.polygonHasChildren(1, &status) == true);
    CHECK(subd.polygonChildren(1, list) == MS::kSuccess);
    CHECK(subd.polygonSubdivide(1) == MS::kSuccess);
    CHECK(subd.polygonSetUseUVs(1, true) == MS::kSuccess);
    CHECK(subd.polygonHasVertexUVs(1, &status) == false);
    MDoubleArray us, vs;
    CHECK(subd.polygonSetVertexUVs(1, MDoubleArray(4, 0.5), MDoubleArray(4, 0.5)) == MS::kSuccess);
    CHECK(subd.polygonGetVertexUVs(1, us, vs) == MS::kSuccess);
    CHECK(us.length() == 4);
    double cu = 0, cv = 0;
    CHECK(subd.polygonGetCenterUV(1, cu, cv) == MS::kSuccess);

    MPoint evaluated;
    MVector evaluatedNormal;
    CHECK(subd.evaluatePosition(1, 0.5, 0.5, true, evaluated) == MS::kSuccess);
    CHECK(subd.evaluateNormal(1, 0.5, 0.5, true, evaluatedNormal) == MS::kSuccess);
    CHECK(subd.evaluatePositionAndNormal(1, 0.5, 0.5, true, evaluated, evaluatedNormal) == MS::kSuccess);
    MPointArray spline;
    CHECK(subd.getCubicSpline(1, spline, &status));
    MPoint points[16];
    CHECK(subd.getCubicSpline(1, points, &status));

    MUint64 edge = subd.edgeBetween(1, 2, &status);
    CHECK(status == MS::kSuccess && edge != 0);
    MUint64 ev1 = 0, ev2 = 0;
    CHECK(subd.edgeVertices(edge, ev1, ev2) == MS::kSuccess);
    CHECK(subd.edgeAdjacentPolygon(edge, list) == MS::kSuccess);
    CHECK(subd.edgeIsValid(edge, &status));
    CHECK(subd.edgeIsBoundary(edge, &status) == false);
    CHECK(subd.edgeIsCreased(edge, &status) == false);
    CHECK(subd.edgeCreaseRelevant(edge, &status));
    CHECK(subd.edgeSetCrease(edge, true) == MS::kSuccess);
    CHECK(subd.edgeChildren(edge, list) == MS::kSuccess);

    CHECK(subd.vertexSetCrease(1, true) == MS::kSuccess);
    CHECK(subd.vertexIsCreased(1, &status));
    CHECK(subd.vertexCreaseRelevant(1, &status));
    MUint64Array creaseVerts, creaseEdges;
    CHECK(subd.creasesGetAll(creaseVerts, creaseEdges) == MS::kSuccess);
    CHECK(creaseVerts.length() == 1);
    CHECK(subd.creasesSetAll(creaseVerts, creaseEdges) == MS::kSuccess);
    CHECK(subd.creasesClearAll() == MS::kSuccess);
    CHECK(subd.vertexChildren(1, list) == MS::kSuccess);

    MObjectArray shaders, nurbs;
    MIntArray shaderIndices;
    CHECK(subd.getConnectedShaders(0, shaders, list, shaderIndices) == MS::kSuccess);
    CHECK(!subd.tesselate(true, 1, 1).isNull());
    CHECK(!subd.tessellateViaNurbs().isNull());
    CHECK(subd.convertToNurbs(nurbs) == MS::kSuccess);
    CHECK(nurbs.length() == 1);
    CHECK(subd.updateSubdSurface() == MS::kSuccess);
    CHECK(!subd.convertToPolygon().isNull());
    MBoundingBox box = subd.boundingBox(&status);
    CHECK(status == MS::kSuccess);
    CHECK(box.width() >= 0.0);

    MObject copied = subd.copy(base, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !copied.isNull());
    CHECK(MFnSubd(copied).vertexCount() == subd.vertexCount());
    MObject collapsed = subd.collapse(1, false, &status);
    CHECK(status == MS::kSuccess && !collapsed.isNull());
    return 0;
}
