// MItSubdFace: walking a subdivision surface's faces and their level.

#include <maya/MFnSubd.h>
#include <maya/MItSubdFace.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItSubdFace::className()) == "MItSubdFace");
    MStatus status;
    MFnSubd maker;
    MObject cube = maker.cube(1, &status);
    CHECK(status == MS::kSuccess && !cube.isNull());

    MItSubdFace iterator(cube, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.level(&status) == 0 && status == MS::kSuccess);
    CHECK(!iterator.isDone(&status) && status == MS::kSuccess);
    CHECK(iterator.isValid(&status) && status == MS::kSuccess);
    MUint64 first = iterator.index(&status);
    CHECK(status == MS::kSuccess && first != 0);

    int count = 0;
    while (!iterator.isDone()) {
        ++count;
        CHECK(iterator.next() == MS::kSuccess);
    }
    CHECK(count == 6);
    CHECK(!iterator.isValid(&status) && status == MS::kFailure);
    CHECK(iterator.index(&status) == 0 && status == MS::kFailure);

    iterator.setLevel(1, &status);
    CHECK(status == MS::kSuccess);
    CHECK(iterator.level(&status) == 1 && status == MS::kSuccess);
    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.index() == first);

    MObject nullObject;
    MItSubdFace empty(nullObject, &status);
    CHECK(status == MS::kFailure);
    CHECK(empty.isDone(&status) && status == MS::kFailure);
    CHECK(empty.next() == MS::kFailure);
    CHECK(empty.reset() == MS::kFailure);
    CHECK(empty.level(&status) == 0 && status == MS::kFailure);
    empty.setLevel(1, &status);
    CHECK(status == MS::kFailure);
    return 0;
}
