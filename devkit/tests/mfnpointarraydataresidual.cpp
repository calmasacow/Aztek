#include <maya/MFnPointArrayData.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MFnPointArrayData maker;
    MPointArray points;
    points.append(MPoint(1,2,3));
    points.append(MPoint(4,5,6));
    MStatus status;
    MObject data = maker.create(points, &status);
    CHECK(status == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker[0] == MPoint(1,2,3));
    MPoint p(7,8,9);
    CHECK(maker.set(p, 1) == MS::kSuccess);
    CHECK(maker[1] == MPoint(7,8,9));
    const MFnPointArrayData& cm = maker;
    CHECK(cm[0] == MPoint(1,2,3));
    MPointArray out;
    CHECK(maker.copyTo(out) == MS::kSuccess);
    CHECK(out.length() == 2);
    return 0;
}
