// MItSubdEdge: walking a subdivision surface's edges, their sharpness and boundary state.

#include <maya/MFnSubd.h>
#include <maya/MItSubdEdge.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItSubdEdge::className()) == "MItSubdEdge");
    MStatus status;
    MFnSubd maker;
    MObject cube = maker.cube(1, &status);
    CHECK(status == MS::kSuccess && !cube.isNull());

    MItSubdEdge iterator(cube, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.level(&status) == 0 && status == MS::kSuccess);
    CHECK(!iterator.isDone(&status) && status == MS::kSuccess);
    CHECK(iterator.isValid(&status) && status == MS::kSuccess);
    MUint64 first = iterator.index(&status);
    CHECK(status == MS::kSuccess && first != 0);
    CHECK(!iterator.isSharp(&status) && status == MS::kSuccess);
    CHECK(!iterator.isBoundary(&status) && status == MS::kSuccess);
    iterator.setSharpness(true, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.isSharp(&status) && status == MS::kSuccess);
    iterator.setSharpness(false, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!iterator.isSharp(&status) && status == MS::kSuccess);

    int count = 0;
    while (!iterator.isDone()) {
        ++count;
        CHECK(iterator.next() == MS::kSuccess);
    }
    CHECK(count == 12);
    CHECK(!iterator.isValid(&status) && status == MS::kFailure);
    CHECK(!iterator.isSharp(&status) && status == MS::kFailure);
    CHECK(!iterator.isBoundary(&status) && status == MS::kFailure);

    iterator.setLevel(2, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.level(&status) == 2 && status == MS::kSuccess);
    iterator.setLevel(-1, &status);
    CHECK(status == MS::kFailure);
    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.index() == first);

    MObject nullObject;
    MItSubdEdge empty(nullObject, &status);
    CHECK(status == MS::kFailure);
    CHECK(empty.isDone(&status) && status == MS::kFailure);
    CHECK(empty.next() == MS::kFailure);
    CHECK(empty.reset() == MS::kFailure);
    CHECK(empty.level(&status) == 0 && status == MS::kFailure);
    empty.setLevel(1, &status);
    CHECK(status == MS::kFailure);
    return 0;
}
