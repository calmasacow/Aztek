// MItSurfaceCV: the row and vertex queries over an empty surface, and every path that rejects one.

#include <maya/MDagPath.h>
#include <maya/MItSurfaceCV.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItSurfaceCV::className()) == "MItSurfaceCV");
    MStatus status = MS::kSuccess;
    MItSurfaceCV empty(MObject::kNullObj, true, &status);
    CHECK(status == MS::kFailure);
    CHECK(empty.isDone(&status) && status == MS::kFailure);
    CHECK(empty.isRowDone(&status) && status == MS::kFailure);
    CHECK(empty.next() == MS::kFailure);
    CHECK(empty.nextRow() == MS::kFailure);
    CHECK(empty.reset() == MS::kFailure);
    CHECK(empty.reset(MObject::kNullObj, false) == MS::kFailure);

    MPoint point = empty.position(MSpace::kObject, &status);
    CHECK(status == MS::kFailure && point.x == 0.0 && point.y == 0.0 && point.z == 0.0);
    CHECK(empty.setPosition(MPoint(1.0, 2.0, 3.0), MSpace::kObject) == MS::kFailure);
    CHECK(empty.translateBy(MVector(1.0, 0.0, 0.0), MSpace::kObject) == MS::kFailure);
    CHECK(empty.index(&status) == -1 && status == MS::kFailure);
    int u = 7, v = 7;
    CHECK(empty.getIndex(u, v) == MS::kFailure);
    CHECK(empty.cv(&status).isNull());
    CHECK(empty.currentItem(&status).isNull());
    CHECK(!empty.hasHistoryOnCreate(&status) && status == MS::kFailure);
    CHECK(empty.updateSurface() == MS::kFailure);

    MDagPath path;
    MObject component;
    MItSurfaceCV pathIterator(path, component, true, &status);
    CHECK(status == MS::kFailure);
    CHECK(pathIterator.reset(path, component, false) == MS::kFailure);

    MItSurfaceCV second(MObject::kNullObj, false, &status);
    CHECK(status == MS::kFailure);
    CHECK(second.isRowDone());

    MItSurfaceCV copy(MObject::kNullObj, true, &status);
    CHECK(copy.isDone());
    return 0;
}
