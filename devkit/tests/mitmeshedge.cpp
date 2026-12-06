// MItMeshEdge: the additional point, smoothing, surface and class-name entry points.

#include <maya/MItMeshEdge.h>
#include <maya/MFnMesh.h>
#include <maya/MFnMeshData.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MPointArray square(double x, double y) {
    MPointArray p;
    p.append(MPoint(x, y, 0));
    p.append(MPoint(x + 1, y, 0));
    p.append(MPoint(x + 1, y + 1, 0));
    p.append(MPoint(x, y + 1, 0));
    return p;
}

int main() {
    CHECK(std::string(MItMeshEdge::className()) == "MItMeshEdge");

    MFnMeshData meshData;
    MObject data = meshData.create();
    MFnMesh mesh(data);
    int face = -1;
    mesh.addPolygon(square(0, 0), face, true, 1e-6, MObject::kNullObj);
    mesh.addPolygon(square(1, 0), face, true, 1e-6, MObject::kNullObj);

    MObject component;
    MItMeshEdge it(data, component);
    CHECK(!it.isDone());
    CHECK(it.count() == 7);

    int first = it.index();
    CHECK(first >= 0);
    MPoint before = it.point(0);
    CHECK(it.setPoint(MPoint(before.x + 0.25, before.y - 0.5, before.z), 0) == MS::kSuccess);
    MPoint after = it.point(0);
    CHECK(std::fabs(after.x - (before.x + 0.25)) < 1e-9);
    CHECK(it.setPoint(before, 9) == MS::kInvalidParameter);

    CHECK(it.isSmooth());
    CHECK(it.setSmoothing(false) == MS::kSuccess);
    CHECK(!it.isSmooth());
    CHECK(it.setSmoothing(true) == MS::kSuccess);
    CHECK(it.isSmooth());
    CHECK(it.cleanupSmoothing() == MS::kSuccess);

    MObject current = it.currentItem();
    CHECK(!current.isNull());
    CHECK(!it.edge().isNull());
    CHECK(it.updateSurface() == MS::kSuccess);
    CHECK(it.geomChanged() == MS::kSuccess);

    it.reset();
    int previous = -1;
    CHECK(it.setIndex(first, previous) == MS::kSuccess);
    CHECK(previous == 0);
    CHECK(it.index() == first);
    return 0;
}
