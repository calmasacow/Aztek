// MVector: element access and every scalar multiplication form.

#include <maya/MVector.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(MVector::kZaxis == MVector::Axis(2));

    MVector v(1.5, -2.0, 3.0);
    CHECK(v(0) == 1.5 && v(1) == -2.0 && v(2) == 3.0);
    v(1) = 4.0;
    CHECK(v.y == 4.0);
    v[2] = 6.0;
    CHECK(v.z == 6.0);

    CHECK(v * 2 == MVector(3.0, 8.0, 12.0));
    CHECK(v * 2.0 == MVector(3.0, 8.0, 12.0));
    CHECK(v * short(2) == MVector(3.0, 8.0, 12.0));
    CHECK(v * 2u == MVector(3.0, 8.0, 12.0));
    CHECK(v * static_cast<unsigned short>(2) == MVector(3.0, 8.0, 12.0));
    CHECK(v * 2.0f == MVector(3.0, 8.0, 12.0));

    MVector scaled = v;
    scaled *= 2;
    CHECK(scaled == MVector(3.0, 8.0, 12.0));
    scaled = v;
    scaled *= short(2);
    CHECK(scaled == MVector(3.0, 8.0, 12.0));
    scaled = v;
    scaled *= 2u;
    CHECK(scaled == MVector(3.0, 8.0, 12.0));
    scaled = v;
    scaled *= static_cast<unsigned short>(2);
    CHECK(scaled == MVector(3.0, 8.0, 12.0));
    scaled = v;
    scaled *= 2.0f;
    CHECK(scaled == MVector(3.0, 8.0, 12.0));
    scaled = v;
    scaled *= 2.0;
    CHECK(scaled == MVector(3.0, 8.0, 12.0));

    CHECK(2 * v == MVector(3.0, 8.0, 12.0));
    CHECK(2.0 * v == MVector(3.0, 8.0, 12.0));
    CHECK(v / 2 == MVector(0.75, 2.0, 3.0));
    CHECK(v.normal().length() > 0.999 && v.normal().length() < 1.001);
    return 0;
}
