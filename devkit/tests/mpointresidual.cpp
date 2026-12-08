#include <maya/MPoint.h>
#include <maya/MVector.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MPoint p(1.0, 2.0, 3.0, 2.0);
    CHECK(p[0] == 1.0 && p[1] == 2.0 && p[2] == 3.0 && p[3] == 2.0);
    p[0] = 4.0;
    p[1] = 5.0;
    CHECK(p.x == 4.0 && p.y == 5.0);
    double doubles[4] = {0.0, 0.0, 0.0, 0.0};
    CHECK(p.get(doubles) == MS::kSuccess);
    CHECK(doubles[0] == 4.0 && doubles[1] == 5.0 && doubles[2] == 3.0 && doubles[3] == 2.0);
    float floats[4] = {0.0f, 0.0f, 0.0f, 0.0f};
    CHECK(p.get(floats) == MS::kSuccess);
    CHECK(floats[0] == 4.0f && floats[1] == 5.0f && floats[2] == 3.0f && floats[3] == 2.0f);
    MPoint q(p);
    CHECK(q == p);
    CHECK(q.distanceTo(MPoint(4.0, 5.0, 5.0, 2.0)) == 2.0);
    CHECK((p + MVector(1.0, 1.0, 1.0)) == MPoint(5.0, 6.0, 4.0, 2.0));
    return 0;
}
