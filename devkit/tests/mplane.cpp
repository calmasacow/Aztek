#include <maya/MPlane.h>
#include <maya/MVector.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
#define CHECK_NEAR(a, b) CHECK((a) - (b) < 1e-12 && (b) - (a) < 1e-12)

int main() {
    CHECK(std::string(MPlane::className()) == "MPlane");

    MPlane empty;
    CHECK_NEAR(empty.normal().x, 0.0);
    CHECK_NEAR(empty.normal().y, 0.0);
    CHECK_NEAR(empty.normal().z, 0.0);
    CHECK_NEAR(empty.distance(), 1.0);

    MPlane plane;
    plane.setPlane(0.0, 1.0, 0.0, -2.0);
    CHECK_NEAR(plane.normal().x, 0.0);
    CHECK_NEAR(plane.normal().y, 1.0);
    CHECK_NEAR(plane.normal().z, 0.0);
    CHECK_NEAR(plane.distance(), -2.0);
    CHECK_NEAR(plane.directedDistance(MVector(4.0, 5.0, 6.0)), 3.0);
    CHECK_NEAR(plane.distance(MVector(4.0, 5.0, 6.0)), 3.0);
    CHECK_NEAR(plane.directedDistance(MVector(0.0, -1.0, 0.0)), -3.0);
    CHECK_NEAR(plane.distance(MVector(0.0, -1.0, 0.0)), 3.0);

    plane.setPlane(MVector(1.0, 2.0, 3.0), 4.0);
    CHECK_NEAR(plane.normal().x, 1.0);
    CHECK_NEAR(plane.normal().y, 2.0);
    CHECK_NEAR(plane.normal().z, 3.0);
    CHECK_NEAR(plane.distance(), 4.0);
    CHECK_NEAR(plane.directedDistance(MVector(1.0, 1.0, 1.0)), 10.0);
    CHECK_NEAR(plane.directedDistance(MVector(-2.0, 0.0, 0.0)), 2.0);
    CHECK_NEAR(plane.distance(MVector(-2.0, 0.0, 0.0)), 2.0);

    MPlane copy(plane);
    CHECK_NEAR(copy.normal().x, 1.0);
    CHECK_NEAR(copy.normal().y, 2.0);
    CHECK_NEAR(copy.normal().z, 3.0);
    CHECK_NEAR(copy.distance(), 4.0);
    copy.setPlane(0.0, 0.0, 1.0, 0.0);
    CHECK_NEAR(copy.distance(MVector(0.0, 0.0, -7.0)), 7.0);
    CHECK_NEAR(plane.normal().z, 3.0);

    plane.setPlane(2.0, 0.0, 0.0, 0.0);
    CHECK_NEAR(plane.directedDistance(MVector(-3.0, 9.0, 9.0)), -6.0);
    CHECK_NEAR(plane.distance(MVector(-3.0, 9.0, 9.0)), 6.0);
    return 0;
}
