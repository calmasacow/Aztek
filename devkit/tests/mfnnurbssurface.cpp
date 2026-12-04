// Check the U and V knot queries through the public plug-in headers.
#include <maya/MDagPath.h>
#include <maya/MDoubleArray.h>
#include <maya/MFnNurbsSurface.h>
#include <maya/MFnPlugin.h>
#include <maya/MGlobal.h>
#include <maya/MSelectionList.h>

static MStatus check(bool ok, const char* message) {
    if (ok) return MS::kSuccess;
    MGlobal::displayError(message);
    return MS::kFailure;
}

MStatus initializePlugin(MObject) {
    MStatus status = MGlobal::executeCommand("nurbsPlane -name kitKnotPlane -ch 0 -u 3 -v 2;");
    if (!status) return status;
    MSelectionList selection;
    MDagPath path;
    if (!(status = selection.add("kitKnotPlane"))) return status;
    if (!(status = selection.getDagPath(0, path))) return status;
    if (!(status = path.extendToShape())) return status;
    MFnNurbsSurface surface(path, &status);
    if (!status) return status;

    MDoubleArray u, v;
    if (!(status = surface.getKnotsInU(u))) return status;
    if (!(status = surface.getKnotsInV(v))) return status;
    if (!(status = check(u.length() == 8 && v.length() == 7, "Expected different U and V knot counts"))) return status;
    if (!(status = check(surface.knotInU(3, &status) == u[3] && status, "Read the first interior U knot"))) return status;
    if (!(status = check(surface.knotInV(3, &status) == v[3] && status, "Read the first interior V knot"))) return status;
    if (!(status = check(surface.isKnotU(u[3], &status) && status, "Recognize an interior U knot"))) return status;
    if (!(status = check(surface.isKnotV(v[3], &status) && status, "Recognize an interior V knot"))) return status;
    if (!(status = check(surface.isKnotU(u[3] + 1.0e-10), "Recognize a knot within the tolerance"))) return status;
    if (!(status = check(!surface.isKnotU(u[3] + 1.0e-9), "Reject a nearby value outside the tolerance"))) return status;
    if (!(status = check(!surface.isKnotU((u[3] + u[4]) / 2, &status) && status, "Reject a parameter between U knots"))) return status;
    if (!(status = check(!surface.isKnotV((v[2] + v[3]) / 2, &status) && status, "Reject a parameter between V knots"))) return status;

    surface.knotInU(u.length(), &status);
    if (!(status = check(status == MS::kInvalidParameter, "Reject an index past the U knot vector"))) return status;
    surface.knotInV(v.length(), &status);
    if (!(status = check(status == MS::kInvalidParameter, "Reject an index past the V knot vector"))) return status;
    return check(!surface.isKnotU(u[0] - 1, &status) && status == MS::kInvalidParameter,
                 "Reject a parameter outside the U domain");
}

MStatus uninitializePlugin(MObject) { return MS::kSuccess; }
