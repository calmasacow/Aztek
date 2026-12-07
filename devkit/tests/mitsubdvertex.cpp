// MItSubdVertex: walking a subdivision surface's vertices and their level.

#include <maya/MFnSubd.h>
#include <maya/MItSubdVertex.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItSubdVertex::className()) == "MItSubdVertex");
    MStatus status;
    MFnSubd maker;
    MObject cube = maker.cube(1, &status);
    CHECK(status == MS::kSuccess && !cube.isNull());

    MItSubdVertex iterator(cube, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.level(&status) == 0 && status == MS::kSuccess);
    CHECK(!iterator.isDone(&status) && status == MS::kSuccess);
    CHECK(iterator.isValid(&status) && status == MS::kSuccess);
    MUint64 first = iterator.index(&status);
    CHECK(status == MS::kSuccess && first != 0);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.index(&status) != first && status == MS::kSuccess);

    int count = 1;
    while (!iterator.isDone()) {
        CHECK(iterator.next() == MS::kSuccess);
        ++count;
    }
    CHECK(count == 8);
    CHECK(!iterator.isValid(&status) && status == MS::kFailure);
    CHECK(iterator.index(&status) == 0 && status == MS::kFailure);

    iterator.setLevel(1, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.level(&status) == 1 && status == MS::kSuccess);
    iterator.setLevel(-1, &status);
    CHECK(status == MS::kFailure);
    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.index() == first);

    MObject nullObject;
    MItSubdVertex empty(nullObject, &status);
    CHECK(status == MS::kFailure);
    CHECK(empty.isDone(&status) && status == MS::kFailure);
    CHECK(empty.next() == MS::kFailure);
    CHECK(empty.reset() == MS::kFailure);
    CHECK(empty.level(&status) == 0 && status == MS::kFailure);
    empty.setLevel(1, &status);
    CHECK(status == MS::kFailure);
    return 0;
}
