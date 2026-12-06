// MMeshIntersector: creation from a mesh, closest-point search and face restriction.

#include <maya/MFnMesh.h>
#include <maya/MFloatArray.h>
#include <maya/MIntArray.h>
#include <maya/MMatrix.h>
#include <maya/MMeshIntersector.h>
#include <maya/MPointArray.h>
#include <maya/MPointOnMesh.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MMeshIntersector::className()) == "MMeshIntersector");
    MStatus status;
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

    MMeshIntersector intersector;
    CHECK(!intersector.isCreated());
    CHECK(intersector.create(mesh) == MS::kSuccess);
    CHECK(intersector.isCreated());

    MPointOnMesh on;
    CHECK(intersector.getClosestPoint(MPoint(0.25, 0.75, 2.0), on) == MS::kSuccess);
    CHECK(std::fabs(on.getPoint().x - 0.25) < 1e-5 && std::fabs(on.getPoint().y - 0.75) < 1e-5 && std::fabs(on.getPoint().z) < 1e-5);
    CHECK(on.faceIndex() == 0);
    CHECK(std::fabs(on.getNormal().z) > 0.99);

    const MMeshIntersector& readOnly = intersector;
    CHECK(readOnly.isCreated());
    MPointOnMesh constHit;
    CHECK(readOnly.getClosestPoint(MPoint(0.5, 0.5, 1.0), constHit) == MS::kSuccess);
    CHECK(readOnly.getClosestPoint(MPoint(0.5, 0.5, 1.0), constHit, 0.1) == MS::kFailure);

    MIntArray faces;
    faces.append(0);
    MMeshIntersector restricted;
    CHECK(restricted.create(mesh, MMatrix::identity, &faces) == MS::kSuccess);
    CHECK(restricted.getClosestPoint(MPoint(0.5, 0.5, 1.0), on) == MS::kSuccess);

    MIntArray missing;
    missing.append(9);
    MMeshIntersector empty;
    CHECK(empty.create(mesh, MMatrix::identity, &missing) == MS::kFailure);
    CHECK(!empty.isCreated());

    // A matrix moves the hit back into the caller's space.
    MMatrix shift;
    shift[3][0] = 10.0;
    MMeshIntersector moved;
    CHECK(moved.create(mesh, shift) == MS::kSuccess);
    CHECK(moved.getClosestPoint(MPoint(10.5, 0.5, 1.0), on) == MS::kSuccess);
    CHECK(std::fabs(on.getPoint().x - 0.5) < 1e-5);

    MMeshIntersector invalid;
    MObject nothing;
    CHECK(invalid.create(nothing) != MS::kSuccess);
    CHECK(!invalid.isCreated());
    return 0;
}
