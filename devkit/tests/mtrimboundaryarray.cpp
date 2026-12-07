// MTrimBoundaryArray: the boundary list, its iterators and the merged boundary object.

#include <maya/MFnNurbsCurve.h>
#include <maya/MTrimBoundaryArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static MObject curve(double y) {
    MPointArray points;
    points.append(MPoint(0.0, y, 0.0));
    points.append(MPoint(1.0, y, 0.0));
    MDoubleArray knots;
    knots.append(0.0);
    knots.append(0.0);
    knots.append(1.0);
    knots.append(1.0);
    MStatus status;
    MFnNurbsCurve maker;
    MObject out = maker.create(points, knots, 1, MFnNurbsCurve::kOpen, false, false, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess);
    return out;
}

static MObjectArray boundary(double first, double second) {
    MObjectArray out;
    out.append(curve(first));
    out.append(curve(second));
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
    CHECK(boundaries.set(boundary(4, 5), 9) == MS::kInvalidParameter);
    CHECK(boundaries.insert(boundary(6, 7), 1) == MS::kSuccess);
    CHECK(boundaries.length() == 3);
    CHECK(boundaries.insert(boundary(6, 7), 9) == MS::kInvalidParameter);
    CHECK(boundaries.remove(1) == MS::kSuccess);
    CHECK(boundaries.length() == 2);
    CHECK(boundaries.remove(9) == MS::kInvalidParameter);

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
    CHECK(status == MS::kInvalidParameter && missing.isNull());

    MTrimBoundaryArray copy(boundaries);
    CHECK(copy.length() == boundaries.length());
    CHECK(copy.clear() == MS::kSuccess);
    CHECK(copy.length() == 0);
    return 0;
}
