#include <maya/MNurbsIntersector.h>
#include <maya/MDoubleArray.h>
#include <maya/MPointArray.h>
#include <maya/MVector.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MNurbsIntersector::className()) == "MNurbsIntersector");

    MPointOnNurbs on;
    CHECK(on.getPoint() == MPoint(0.0, 0.0, 0.0));
    CHECK(on.getUV() == MPoint(0.0, 0.0, 0.0));
    MPointOnNurbs copy(on);
    CHECK(copy.getPoint() == on.getPoint());
    copy.getPoint() = MPoint(1.0, 2.0, 3.0);
    copy.getUV() = MPoint(0.25, 0.75, 0.0);
    MPointOnNurbs assigned;
    assigned = copy;
    CHECK(assigned.getPoint() == MPoint(1.0, 2.0, 3.0));
    CHECK(assigned.getUV() == MPoint(0.25, 0.75, 0.0));

    MNurbsIntersector intersector;
    CHECK(!intersector.isCreated());

    MObject noSurface;
    CHECK(intersector.create(noSurface) == MS::kInvalidParameter);
    CHECK(!intersector.isCreated());

    MPointOnNurbs closest;
    CHECK(intersector.getClosestPoint(MPoint(0.0, 0.0, 0.0), closest) == MS::kFailure);

    MDoubleArray us, vs;
    MPointArray points;
    CHECK(intersector.getIntersects(MPoint(0.0, 0.0, 0.0), MVector(0.0, 0.0, 1.0), us, vs, points, 1.0e-6) == MS::kFailure);
    CHECK(us.length() == 0);
    CHECK(vs.length() == 0);
    CHECK(points.length() == 0);

    double u = 0.0, v = 0.0;
    MPoint hit;
    CHECK(intersector.getIntersect(MPoint(0.0, 0.0, 0.0), MVector(0.0, 0.0, 1.0), u, v, hit, 1.0e-6) == MS::kFailure);
    return 0;
}
