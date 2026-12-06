#include <maya/MFloatPointArray.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MFloatPointArray a;
    CHECK(a.length() == 0);
    a.append(MFloatPoint(1,2,3));
    a.append(MFloatPoint(4,5,6));
    CHECK(a.length() == 2);
    CHECK(a[1] == MFloatPoint(4,5,6));
    MFloatPoint p(7,8,9);
    CHECK(a.set(p, 0) == MS::kSuccess);
    CHECK(a[0] == p);
    MFloatPoint out[2];
    CHECK(a.get(out) == MS::kSuccess);
    CHECK(out[1] == MFloatPoint(4,5,6));
    CHECK(a.insert(MFloatPoint(0,0,0), 0) == MS::kSuccess);
    CHECK(a.remove(0) == MS::kSuccess);
    CHECK(a.copy(a) == MS::kSuccess);
    CHECK(a.length() == 2);
    return 0;
}
