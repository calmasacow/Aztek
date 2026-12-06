// MFnNurbsCurve creation, CVs, knots and the curve queries, through the public kit header.
#include <maya/MFnNurbsCurve.h>
#include <maya/MFnSingleIndexedComponent.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b, double tol = 1e-6) { return std::fabs(a - b) <= tol; }

static MPointArray straightCvs() {
    MPointArray cvs;
    for (int i = 0; i < 5; ++i) cvs.append(MPoint(i, 0, 0));
    return cvs;
}

static MDoubleArray straightKnots() {
    MDoubleArray knots;
    const double values[7] = {0, 0, 1, 2, 3, 4, 4};
    for (int i = 0; i < 7; ++i) knots.append(values[i]);
    return knots;
}

static MDoubleArray quadraticKnots() {
    MDoubleArray knots;
    const double values[8] = {0, 0, 0, 1, 2, 3, 3, 3};
    for (int i = 0; i < 8; ++i) knots.append(values[i]);
    return knots;
}

int main() {
    MFnNurbsCurve fn;
    MStatus status = MS::kFailure;
    MObject obj = fn.create(straightCvs(), straightKnots(), 1, MFnNurbsCurve::kOpen, false, false, MObject::kNullObj, &status);
    check(status == MS::kSuccess, "create reports success");
    check(!obj.isNull(), "create returns an object");

    MFnNurbsCurve curve(obj, &status);
    check(status == MS::kSuccess, "the created object is a curve");
    check(curve.numCVs(&status) == 5 && status == MS::kSuccess, "numCVs is the number given");
    check(curve.degree(&status) == 1, "degree is the one given");
    check(curve.numKnots(&status) == 7, "numKnots is CVs + degree + 1");
    check(curve.numSpans(&status) == 4, "numSpans is CVs - degree");
    check(curve.form(&status) == MFnNurbsCurve::kOpen, "form is the one given");

    double start = -1, end = -1;
    check(curve.getKnotDomain(start, end) == MS::kSuccess && near(start, 0) && near(end, 4),
          "the knot domain runs from the first to the last knot");

    MDoubleArray knots;
    check(curve.getKnots(knots) == MS::kSuccess && knots.length() == 7, "getKnots returns every knot");
    check(near(curve.knot(3, &status), 2) && status == MS::kSuccess, "knot reads the first interior knot");
    check(near(curve.knot(4, &status), 3), "knot reads the second interior knot");

    MPoint cv;
    check(curve.getCV(2, cv) == MS::kSuccess && near(cv.x, 2) && near(cv.y, 0), "getCV reads a CV");
    check(curve.setCV(2, MPoint(2, 1, 0)) == MS::kSuccess, "setCV writes a CV");
    check(curve.getCV(2, cv) == MS::kSuccess && near(cv.y, 1), "setCV is read back");
    check(curve.setCV(2, MPoint(2, 0, 0)) == MS::kSuccess, "the CV is put back");

    MPointArray all;
    check(curve.getCVs(all) == MS::kSuccess && all.length() == 5 && near(all[3].x, 3), "getCVs reads every CV");
    MPointArray changed = all;
    changed[1] = MPoint(1, 2, 0);
    check(curve.setCVs(changed) == MS::kSuccess, "setCVs writes every CV");
    check(curve.getCV(1, cv) == MS::kSuccess && near(cv.y, 2), "setCVs is read back");
    check(curve.setCVs(all) == MS::kSuccess, "the CVs are put back");

    MPoint p0, p1, pm;
    check(curve.getPointAtParam(0, p0) == MS::kSuccess && near(p0.x, 0), "the curve starts at the first CV");
    check(curve.getPointAtParam(4, p1) == MS::kSuccess && near(p1.x, 4), "the curve ends at the last CV");
    check(curve.getPointAtParam(2, pm) == MS::kSuccess && near(pm.x, 2), "a parameter resolves to its point");
    check(curve.isParamOnCurve(1.5, &status) && status == MS::kSuccess, "a parameter inside the domain is on the curve");
    check(!curve.isParamOnCurve(5, &status), "a parameter outside the domain is not on the curve");

    MPoint pos;
    MVector dU, dUU;
    check(curve.getDerivativesAtParm(1.5, pos, dU, MSpace::kObject, &dUU) == MS::kSuccess, "getDerivativesAtParm succeeds");
    check(near(pos.x, 1.5) && dU.x > 0 && near(dU.y, 0), "the first derivative follows the curve");
    check(near(dUU.length(), 0, 1e-6), "a straight curve has no second derivative");

    double param = -1;
    check(curve.getParamAtPoint(MPoint(2, 0, 0), param) == MS::kSuccess && near(param, 2), "getParamAtPoint finds the parameter");
    double guessed = 3.0;
    MPoint fromGuess = curve.closestPoint(MPoint(2, 1, 0), true, &guessed);
    check(near(fromGuess.x, 2) && near(guessed, 2), "closestPoint accepts a start parameter");
    check(curve.isPointOnCurve(MPoint(2, 0, 0)) == true, "a point on the curve is on it");
    check(curve.isPointOnCurve(MPoint(2, 1, 0)) == false, "a point off the curve is not on it");
    check(near(curve.distanceToPoint(MPoint(2, 1, 0)), 1, 1e-3), "distanceToPoint measures the gap");

    MVector planeNormal;
    check(curve.isPlanar(&planeNormal) == true && near(std::fabs(planeNormal.z), 1), "a flat curve is planar");
    check(near(curve.length(), 4, 1e-4), "length measures a straight curve");
    check(near(curve.findLengthFromParam(2), 2, 1e-3), "findLengthFromParam measures along the curve");
    check(near(curve.findParamFromLength(2), 2, 1e-3), "findParamFromLength inverts it");

    check(curve.hasHistoryOnCreate(&status) == false && status == MS::kSuccess, "a created curve has no history");
    check(curve.updateCurve() == MS::kSuccess, "updateCurve succeeds");

    MObject cvComponent = curve.cv(2, &status);
    check(status == MS::kSuccess && !cvComponent.isNull(), "cv returns a component");
    MFnSingleIndexedComponent component(cvComponent, &status);
    check(status == MS::kSuccess && component.element(0, &status) == 2, "the CV component names the CV");
    MObject cvsComponent = curve.cvs(1, 3, &status);
    check(status == MS::kSuccess && !cvsComponent.isNull(), "cvs returns a component");
    MFnSingleIndexedComponent many(cvsComponent, &status);
    check(many.elementCount(&status) == 3 && many.element(2, &status) == 3, "the CVs component names the range");

    check(curve.reverse() == MS::kSuccess, "reverse succeeds");
    check(curve.getCV(0, cv) == MS::kSuccess && near(cv.x, 4), "reverse turns the CVs around");
    check(curve.reverse() == MS::kSuccess, "reverse back succeeds");

    check(curve.makeMultipleEndKnots() == MS::kSuccess, "makeMultipleEndKnots succeeds");
    check(near(curve.knot(0, &status), 0) && near(curve.knot(6, &status), 4), "the end knots still hold the domain");

    check(curve.setKnot(3, 1.25) == MS::kSuccess && near(curve.knot(3, &status), 1.25), "setKnot writes a knot");
    MDoubleArray one;
    one.append(1.0);
    check(curve.setKnots(one, 3, 3) == MS::kSuccess && near(curve.knot(3, &status), 1.0), "setKnots writes the range");

    MObject copiedObj = curve.copy(obj, MObject::kNullObj, &status);
    check(status == MS::kSuccess && !copiedObj.isNull(), "copy returns a curve");
    MFnNurbsCurve copied(copiedObj, &status);
    check(status == MS::kSuccess && copied.numCVs(&status) == 5, "the copy has the same CVs");
    check(copied.getCV(0, cv) == MS::kSuccess && near(cv.x, 0), "the copy has the same first CV");

    MObject rebuiltObj = curve.rebuild(2, 2, 1, 0, true, true, false, 0.01f, &status);
    check(status == MS::kSuccess && !rebuiltObj.isNull(), "rebuild returns a curve");
    MFnNurbsCurve rebuilt(rebuiltObj, &status);
    MPoint beforeStart, beforeEnd, afterStart, afterEnd;
    curve.getPointAtParam(0, beforeStart);
    curve.getPointAtParam(4, beforeEnd);
    double rs = 0, re = 0;
    rebuilt.getKnotDomain(rs, re);
    rebuilt.getPointAtParam(rs, afterStart);
    rebuilt.getPointAtParam(re, afterEnd);
    check(beforeStart.distanceTo(afterStart) < 1e-6, "rebuild keeps the start point");
    check(beforeEnd.distanceTo(afterEnd) < 1e-6, "rebuild keeps the end point");

    MObject removedObj = fn.create(straightCvs(), quadraticKnots(), 2, MFnNurbsCurve::kOpen, false, false,
                                   MObject::kNullObj, &status);
    MFnNurbsCurve removed(removedObj, &status);
    int beforeKnots = removed.numKnots(&status);
    int beforeCvs = removed.numCVs(&status);
    check(removed.removeKnot(1.0) == MS::kSuccess, "removeKnot succeeds");
    int afterKnots = removed.numKnots(&status);
    int afterCvs = removed.numCVs(&status);
    check(afterKnots == beforeKnots - 1 && afterCvs == beforeCvs - 1, "removeKnot drops the knot and a CV");
    check(afterKnots == afterCvs + removed.degree(&status) + 1, "the curve stays a valid knot vector");
    MPoint still;
    check(removed.getPointAtParam(0, still) == MS::kSuccess && near(still.x, 0), "the curve still evaluates");

    MPointArray square;
    square.append(MPoint(0, 0, 0));
    square.append(MPoint(1, 0, 0));
    square.append(MPoint(1, 1, 0));
    square.append(MPoint(0, 1, 0));
    square.append(MPoint(0, 0, 0));
    MDoubleArray squareKnots;
    const double squareValues[7] = {0, 0, 1, 2, 3, 4, 4};
    for (int i = 0; i < 7; ++i) squareKnots.append(squareValues[i]);
    MObject squareObj = fn.create(square, squareKnots, 1, MFnNurbsCurve::kClosed, false, false, MObject::kNullObj, &status);
    MFnNurbsCurve closed(squareObj, &status);
    check(status == MS::kSuccess && near(closed.area(), 1, 1e-4), "area measures the closed curve");

    MPointArray edits;
    edits.append(MPoint(0, 0, 0));
    edits.append(MPoint(1, 1, 0));
    edits.append(MPoint(2, 0, 0));
    edits.append(MPoint(3, 1, 0));
    MObject interpolatedObj = fn.createWithEditPoints(edits, 3, MFnNurbsCurve::kOpen, false, false, false,
                                                      MObject::kNullObj, &status);
    check(status == MS::kSuccess && !interpolatedObj.isNull(), "createWithEditPoints returns a curve");
    MFnNurbsCurve interpolated(interpolatedObj, &status);
    MPoint first, last;
    double a = 0, b = 0;
    interpolated.getKnotDomain(a, b);
    interpolated.getPointAtParam(a, first);
    interpolated.getPointAtParam(b, last);
    check(first.distanceTo(edits[0]) < 1e-5, "the interpolated curve starts at the first edit point");
    check(last.distanceTo(edits[3]) < 1e-5, "the interpolated curve ends at the last edit point");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MFnNurbsCurve: all checks passed\n");
    return 0;
}
