#include <maya/MPoint.h>
#include <maya/MVector.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MPoint p(1.0, 2.0, 3.0, 2.0);
    CHECK(p[0] == 1.0 && p[1] == 2.0 && p[2] == 3.0 && p[3] == 2.0);
    MPoint q(p);
    CHECK(q == p);
    CHECK((p + MVector(1.0, 1.0, 1.0)) == MPoint(2.0, 3.0, 4.0, 2.0));
    CHECK(p.distanceTo(MPoint(1.0, 2.0, 5.0)) == 2.0);
    return 0;
}
