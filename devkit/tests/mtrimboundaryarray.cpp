// MTrimBoundaryArray: the boundary list, its iterators and the merged boundary object.

#include <maya/MTrimBoundaryArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MObjectArray boundary(int first, int second) {
    MObjectArray out;
    out.append(MObject());
    out.append(MObject());
    (void)first;
    (void)second;
    return out;
}

int main() {
    CHECK(std::string(MTrimBoundaryArray::className()) == "MTrimBoundaryArray");
    MTrimBoundaryArray boundaries;
    CHECK(boundaries.length() == 0);
    CHECK(boundaries.size() == 0);
    CHECK(boundaries.reserve(4) == MS::kSuccess);
    CHECK(boundaries.append(boundary(0, 1)) == MS::kSuccess);
    CHECK(boundaries.append(boundary(2, 3)) == MS::kSuccess);
    CHECK(boundaries.length() == 2 && boundaries.size() == 2);
    CHECK(boundaries[0].length() == 2);
    CHECK(boundaries.get(1).length() == 2);
    CHECK(boundaries.set(boundary(4, 5), 0) == MS::kSuccess);
    CHECK(boundaries.set(boundary(4, 5), 9) == MS::kFailure);
    CHECK(boundaries.insert(boundary(6, 7), 1) == MS::kSuccess);
    CHECK(boundaries.length() == 3);
    CHECK(boundaries.insert(boundary(6, 7), 9) == MS::kFailure);
    CHECK(boundaries.remove(1) == MS::kSuccess);
    CHECK(boundaries.length() == 2);
    CHECK(boundaries.remove(9) == MS::kFailure);

    unsigned int seen = 0;
    for (MTrimBoundaryArray::Iterator it = boundaries.begin(); it != boundaries.end(); ++it) ++seen;
    CHECK(seen == 2);
    const MTrimBoundaryArray& constBoundaries = boundaries;
    seen = 0;
    for (MTrimBoundaryArray::ConstIterator it = constBoundaries.cbegin(); it != constBoundaries.cend(); ++it) ++seen;
    CHECK(seen == 2);
    seen = 0;
    for (MTrimBoundaryArray::ConstIterator it = constBoundaries.begin(); it != constBoundaries.end(); ++it) ++seen;
    CHECK(seen == 2);

    MStatus status = MS::kFailure;
    MObject merged = boundaries.getMergedBoundary(0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!merged.isNull());
    CHECK(merged.apiType() == MFn::kNurbsCurveData);
    MObject missing = boundaries.getMergedBoundary(9, &status);
    CHECK(status == MS::kFailure && missing.isNull());

    MTrimBoundaryArray copy(boundaries);
    CHECK(copy.length() == boundaries.length());
    CHECK(copy.clear() == MS::kSuccess);
    CHECK(copy.length() == 0);
    return 0;
}
