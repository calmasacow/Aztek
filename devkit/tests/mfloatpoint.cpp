// Tests MFloatPoint's arithmetic, homogeneous forms and array access through the public kit header.
#include <maya/MFloatPoint.h>
#include <maya/MFloatMatrix.h>

#include <cmath>
#include <cstdio>
#include <cstring>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(float a, float b, float tol = 1e-5f) { return std::fabs(a - b) <= tol; }

int main() {
    float f[4] = {1, 2, 3, 4};
    double d[4] = {5, 6, 7, 8};
    MFloatPoint fromFloat(f);
    MFloatPoint fromDouble(d);
    check(fromFloat.x == 1 && fromFloat.w == 4, "the float array constructor reads all four");
    check(fromDouble.x == 5 && fromDouble.w == 8, "the double array constructor reads all four");

    double backD[4] = {0, 0, 0, 0};
    float backF[4] = {0, 0, 0, 0};
    check(fromFloat.get(backD) == MS::kSuccess && backD[0] == 1 && backD[3] == 4, "get reads into doubles");
    check(fromFloat.get(backF) == MS::kSuccess && backF[1] == 2, "get reads into floats");

    MFloatPoint cast;
    check(cast.setCast(MVector(3, 4, 5)) == MS::kSuccess && cast.x == 3 && cast.w == 1,
          "setCast takes a vector and fixes w");
    check(cast.setCast(d) == MS::kSuccess && cast.y == 6 && cast.w == 8, "setCast takes a four-double array");

    check(fromFloat(2) == 3.0f && fromFloat[3] == 4.0f, "the call operator reads an element");
    fromFloat(0) = 9.0f;
    fromFloat[3] = 1.0f;
    check(fromFloat.x == 9.0f && fromFloat.w == 1.0f, "the call and index operators write an element");

    MFloatPoint p(1, 2, 3, 2);
    p += MFloatVector(1, 1, 1);
    check(p.x == 2 && p.y == 3 && p.z == 4 && p.w == 2, "operator+= moves the position and keeps w");
    p -= MFloatVector(2, 2, 2);
    check(p.x == 0 && p.y == 1 && p.z == 2 && p.w == 2, "operator-= moves the position back");

    MFloatPoint scaled = p * 3;
    check(scaled.x == 0 && scaled.y == 3 && scaled.z == 6 && scaled.w == 2, "the integer scale keeps w");
    check((2 * p).y == 2.0f, "an integer on the left scales too");
    check((p * 2.0).z == 4.0f, "a double scale works");
    check((p * 2.0f).z == 4.0f, "a float scale works");
    check((p * 2u).z == 4.0f, "an unsigned scale works");
    check((static_cast<short>(2) * p).z == 4.0f, "a short on the left scales too");
    check((p / 2.0f).z == 1.0f, "division scales down and keeps w");
    MFloatPoint multiplied = p;
    multiplied *= 2;
    check(multiplied.z == 4.0f, "operator*= scales in place");

    MFloatMatrix identity;
    MFloatPoint moved = p * identity;
    check(moved.x == p.x && moved.y == p.y && moved.z == p.z && moved.w == p.w,
          "the identity matrix leaves the point alone");
    check((identity * p).z == p.z, "the matrix on the left agrees");
    MFloatPoint inPlace = p;
    inPlace *= identity;
    check(inPlace.z == p.z, "operator*= applies the matrix in place");

    MFloatPoint hom(2, 4, 6, 2);
    check(near(hom.cartesianize().x, 1.0f) && hom.w == 1.0f, "cartesianize divides by w");
    MFloatPoint rat(2, 4, 6, 2);
    check(near(rat.rationalize().x, 1.0f) && rat.w == 2.0f, "rationalize divides but leaves w");
    MFloatPoint homo(1, 2, 3, 2);
    check(near(homo.homogenize().x, 2.0f) && homo.w == 2.0f, "homogenize multiplies by w");

    check(MFloatPoint(1, 2, 3).isEquivalent(MFloatPoint(1, 2, 3)), "equal points are equivalent");
    check(!MFloatPoint(1, 2, 3).isEquivalent(MFloatPoint(1, 2, 4)), "distant points are not equivalent");
    check(MFloatPoint(0, 0, 0).isEquivalent(MFloatPoint(0.001f, 0, 0), 0.01f), "the tolerance is honoured");
    check(near(MFloatPoint(3, 4, 0).distanceTo(MFloatPoint(0, 0, 0)), 5.0f), "distanceTo measures the distance");
    check(std::strcmp(MFloatPoint::className(), "MFloatPoint") == 0, "className names the class");
    check(MFloatPoint::origin.x == 0 && MFloatPoint::origin.w == 1, "the origin is the default point");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MFloatPoint: all checks passed\n");
    return 0;
}
