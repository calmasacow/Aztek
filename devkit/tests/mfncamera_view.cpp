// Exercise the camera function set through the public plug-in headers.
#include <maya/MDagPath.h>
#include <maya/MFloatMatrix.h>
#include <maya/MFnCamera.h>
#include <maya/MFnPlugin.h>
#include <maya/MGlobal.h>
#include <maya/MPoint.h>
#include <maya/MSelectionList.h>
#include <maya/MStringArray.h>
#include <maya/MVector.h>

#include <cmath>

static bool near(double actual, double expected) { return std::abs(actual - expected) < 1e-5; }

static MStatus createCamera(const char* command, MDagPath& path) {
    MStringArray names;
    MStatus status = MGlobal::executeCommand(command, names);
    if (!status) return status;
    if (names.length() != 2) return MS::kFailure;
    MSelectionList selection;
    status = selection.add(names[1]);
    return status ? selection.getDagPath(0, path) : status;
}

static MStatus check(bool ok, const char* message) {
    if (ok) return MS::kSuccess;
    MGlobal::displayError(message);
    return MS::kFailure;
}

MStatus initializePlugin(MObject) {
    MDagPath a, b;
    MStatus status = createCamera("camera -name kitViewA;", a);
    if (!status) return status;
    status = createCamera("camera -name kitViewB;", b);
    if (!status) return status;
    MFnCamera camera(a), copy(b);
    if (!(status = check(camera.hasSamePerspective(b), "Fresh cameras should match"))) return status;

    if (!(status = camera.setEyePoint(MPoint(3, 4, 5), MSpace::kWorld))) return status;
    if (!(status = camera.setCenterOfInterestPoint(MPoint(3, 8, 2), MSpace::kWorld))) return status;
    if (!(status = check(camera.eyePoint(MSpace::kWorld).isEquivalent(MPoint(3, 4, 5), 1e-5)
            && camera.centerOfInterestPoint(MSpace::kWorld).isEquivalent(MPoint(3, 8, 2), 1e-5),
            "Eye and interest should round-trip"))) return status;

    double width, height, x, y;
    if (!(status = camera.getFilmFrustum(10, width, height, x, y))) return status;
    if (!(status = check(near(width, 72.0 / 7) && near(height, 48.0 / 7) && near(x, 0) && near(y, 0),
            "Default film frustum should match the reference"))) return status;

    MPoint corners[4];
    if (!(status = camera.getFilmFrustum(10, corners))) return status;
    if (!(status = check(corners[0].isEquivalent(MPoint(36.0 / 7, 24.0 / 7, 10), 1e-5)
            && corners[2].isEquivalent(MPoint(-36.0 / 7, -24.0 / 7, 10), 1e-5),
            "Film corners should follow the reference order"))) return status;
    if (!(status = camera.getViewParameters(2, width, height, x, y))) return status;
    if (!(status = check(near(width, 1.41732) && near(height, 0.70866),
            "Horizontal film fit should preserve the film width"))) return status;
    if (!(status = camera.getPortFieldOfView(200, 100, x, y))) return status;
    if (!(status = check(near(x, 0.9500215125) && near(y, 0.5033799435),
            "Port field of view should follow its aspect ratio"))) return status;

    status = MGlobal::executeCommand(MString("setAttr \"") + a.fullPathName() + ".lensSqueezeRatio\" 1.5;");
    if (!status) return status;
    if (!(status = camera.getRenderingFrustum(2, width, height, x, y))) return status;
    if (!(status = check(near(width, -0.0771428571) && near(height, 0.0771428571),
            "Rendering frustum should apply lens squeeze"))) return status;

    if (!(status = camera.setNearClippingPlane(0.5))) return status;
    if (!(status = check(!camera.hasSamePerspective(b), "Moving the camera should change its perspective"))) return status;
    if (!(status = copy.copyViewFrom(a))) return status;
    if (!(status = check(copy.hasSamePerspective(a) && near(copy.nearClippingPlane(), 0.5),
            "Copy should match the original view"))) return status;
    if (!(status = copy.set(MPoint(2, 3, 4), MVector(1, 0, 0), MVector(0, 1, 0), 1.0, 2.0))) return status;
    if (!(status = check(copy.viewDirection(MSpace::kWorld).isEquivalent(MVector(1, 0, 0), 1e-5)
            && near(copy.focalLength(), 43.9317053211), "Set should aim the camera and set its lens"))) return status;
    if (!(status = copy.setEyePoint(MPoint(1, 2, 3)))) return status;
    if (!(status = check(copy.eyePoint(MSpace::kWorld).isEquivalent(MPoint(-1, 5, 5), 1e-5),
            "Object-space eye point should follow the camera's axes"))) return status;
    const MFloatMatrix projection = copy.projectionMatrix(&status);
    if (!status) return status;
    if (!(status = check(near(projection[2][3], -1) && near(projection[3][3], 0),
            "Perspective projection should divide by depth"))) return status;

    if (!(status = copy.setIsOrtho(true))) return status;
    if (!(status = copy.setOrthoWidth(8))) return status;
    if (!(status = copy.getViewingFrustum(2, width, height, x, y))) return status;
    return check(near(width, -4) && near(height, 4) && near(x, -2) && near(y, 2),
                 "Orthographic frustum should use the orthographic width");
}

MStatus uninitializePlugin(MObject) { return MS::kSuccess; }
