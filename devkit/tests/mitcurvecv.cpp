// MItCurveCV: walking a curve's control vertices, reading and moving them.

#include <maya/MDagPath.h>
#include <maya/MDoubleArray.h>
#include <maya/MFnNurbsCurve.h>
#include <maya/MItCurveCV.h>
#include <maya/MObject.h>
#include <maya/MPointArray.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
static bool near(double a, double b) { return std::fabs(a - b) < 1.0e-9; }

int main() {
    CHECK(std::string(MItCurveCV::className()) == "MItCurveCV");

    MPointArray points;
    points.append(MPoint(0.0, 0.0, 0.0));
    points.append(MPoint(1.0, 0.0, 0.0));
    points.append(MPoint(1.0, 1.0, 0.0));
    points.append(MPoint(2.0, 1.0, 0.0));
    MDoubleArray knots;
    for (int i = 0; i < 4; ++i) knots.append(0.0);
    for (int i = 0; i < 4; ++i) knots.append(1.0);

    MStatus status;
    MFnNurbsCurve maker;
    MObject curve = maker.create(points, knots, 3, MFnNurbsCurve::kOpen, false, false, MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !curve.isNull());

    MItCurveCV iterator(curve, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!iterator.isDone(&status) && status == MS::kSuccess);
    CHECK(iterator.index(&status) == 0 && status == MS::kSuccess);
    CHECK(near(iterator.position(MSpace::kObject, &status).x, 0.0) && status == MS::kSuccess);

    MObject cv = iterator.cv(&status);
    CHECK(status == MS::kSuccess && !cv.isNull());
    CHECK(cv.apiType() == MFn::kCurveCVComponent);
    MObject current = iterator.currentItem(&status);
    CHECK(status == MS::kSuccess && current.apiType() == MFn::kCurveCVComponent);

    CHECK(iterator.setPosition(MPoint(0.0, 0.5, 0.0), MSpace::kObject) == MS::kSuccess);
    CHECK(near(iterator.position().y, 0.5));
    CHECK(iterator.translateBy(MVector(1.0, 0.0, 0.0), MSpace::kObject) == MS::kSuccess);
    CHECK(near(iterator.position().x, 1.0));

    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.index(&status) == 1 && status == MS::kSuccess);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.isDone(&status) && status == MS::kSuccess);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.position(MSpace::kObject, &status).x == 0.0 && status == MS::kFailure);
    CHECK(iterator.index(&status) == -1 && status == MS::kFailure);
    CHECK(iterator.cv(&status).isNull());

    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.index() == 0);
    CHECK(!iterator.hasHistoryOnCreate(&status) && status == MS::kSuccess);
    CHECK(iterator.updateCurve() == MS::kSuccess);

    CHECK(iterator.reset(curve) == MS::kSuccess);
    CHECK(iterator.index() == 0);

    MDagPath path;
    CHECK(iterator.reset(path) == MS::kFailure);
    MObject component;
    MItCurveCV emptyPath(path, component, &status);
    CHECK(status == MS::kFailure);
    MObject nullCurve;
    MItCurveCV emptyCurve(nullCurve, &status);
    CHECK(status == MS::kFailure);
    CHECK(iterator.updateCurve() == MS::kFailure || status == MS::kFailure);
    return 0;
}
