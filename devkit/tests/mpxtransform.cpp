// MPxTransform's transform operations and limits, through the public kit header.
#include <maya/MPxTransform.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>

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

int main() {
    MPxTransform tx;
    MStatus status = MS::kSuccess;

    check(tx.translateTo(MVector(1, 2, 3)) == MS::kSuccess, "translateTo succeeds");
    MVector t = tx.getTranslation(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(t.x, 1) && near(t.y, 2) && near(t.z, 3), "getTranslation reads the translation back");
    check(tx.translateBy(MVector(1, 1, 1)) == MS::kSuccess, "translateBy succeeds");
    t = tx.getTranslation();
    check(near(t.x, 2) && near(t.y, 3) && near(t.z, 4), "translateBy adds to the translation");

    check(tx.rotateTo(MEulerRotation(0, 0, 0.5)) == MS::kSuccess, "rotateTo succeeds");
    MEulerRotation e = tx.getEulerRotation(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(e.z, 0.5), "getEulerRotation reads the rotation back");
    MQuaternion q = tx.getRotation(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(q.asEulerRotation().z, 0.5), "getRotation reads the same rotation");
    check(tx.rotateBy(MEulerRotation(0, 0, 0.25)) == MS::kSuccess, "rotateBy succeeds");
    e = tx.getEulerRotation();
    check(near(e.z, 0.75), "rotateBy adds to the rotation");
    check(tx.rotateTo(MQuaternion()) == MS::kSuccess, "rotateTo a quaternion succeeds");
    e = tx.getEulerRotation();
    check(near(e.x, 0) && near(e.y, 0) && near(e.z, 0), "the quaternion rotation is read back");

    check(tx.scaleTo(MVector(2, 3, 4)) == MS::kSuccess, "scaleTo succeeds");
    MVector s = tx.getScale(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(s.x, 2) && near(s.y, 3) && near(s.z, 4), "getScale reads the scale back");
    check(tx.scaleBy(MVector(2, 2, 2)) == MS::kSuccess, "scaleBy succeeds");
    s = tx.getScale();
    check(near(s.x, 4) && near(s.y, 6) && near(s.z, 8), "scaleBy multiplies the scale");

    check(tx.shearTo(MVector(0.1, 0.2, 0.3)) == MS::kSuccess, "shearTo succeeds");
    MVector sh = tx.getShear(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(sh.x, 0.1) && near(sh.y, 0.2) && near(sh.z, 0.3), "getShear reads the shear back");
    check(tx.shearBy(MVector(2, 2, 2)) == MS::kSuccess, "shearBy succeeds");
    sh = tx.getShear();
    check(near(sh.x, 0.2) && near(sh.y, 0.4) && near(sh.z, 0.6), "shearBy multiplies the shear");

    check(tx.setScalePivot(MPoint(1, 2, 3)) == MS::kSuccess, "setScalePivot succeeds");
    MPoint sp = tx.getScalePivot(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(sp.x, 1) && near(sp.y, 2) && near(sp.z, 3), "getScalePivot reads the pivot back");
    check(tx.setScalePivotTranslation(MVector(0.5, 0.5, 0.5)) == MS::kSuccess, "setScalePivotTranslation succeeds");
    MVector spt = tx.getScalePivotTranslation(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(spt.x, 0.5) && near(spt.y, 0.5) && near(spt.z, 0.5), "the scale pivot translation round-trips");

    check(tx.setRotatePivot(MPoint(4, 5, 6)) == MS::kSuccess, "setRotatePivot succeeds");
    MPoint rp = tx.getRotatePivot(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(rp.x, 4) && near(rp.y, 5) && near(rp.z, 6), "getRotatePivot reads the pivot back");
    check(tx.setRotatePivotTranslation(MVector(-1, -1, -1)) == MS::kSuccess, "setRotatePivotTranslation succeeds");
    MVector rpt = tx.getRotatePivotTranslation(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(rpt.x, -1) && near(rpt.y, -1) && near(rpt.z, -1), "the rotate pivot translation round-trips");

    check(tx.getRotationOrder() == MTransformationMatrix::kXYZ, "the default rotation order is XYZ");
    check(tx.setRotationOrder(MTransformationMatrix::kZYX, true) == MS::kSuccess, "setRotationOrder succeeds");
    check(tx.getRotationOrder() == MTransformationMatrix::kZYX, "getRotationOrder reads the order back");

    check(tx.setRotateOrientation(MQuaternion(0.5, MVector(0, 0, 1))) == MS::kSuccess, "setRotateOrientation succeeds");
    MQuaternion ro = tx.getRotateOrientation(MSpace::kTransform, &status);
    check(status == MS::kSuccess && near(ro.asEulerRotation().z, 0.5), "getRotateOrientation reads the orientation back");

    check(tx.setLimit(MFnTransform::kTranslateMaxX, 1.0) == MS::kSuccess, "setLimit succeeds");
    check(tx.isLimited(MFnTransform::kTranslateMaxX, &status) == false && status == MS::kSuccess, "a limit is off until enabled");
    check(tx.enableLimit(MFnTransform::kTranslateMaxX, true) == MS::kSuccess, "enableLimit succeeds");
    check(tx.isLimited(MFnTransform::kTranslateMaxX, &status) == true, "the limit is on");
    check(near(tx.limitValue(MFnTransform::kTranslateMaxX, &status), 1.0), "limitValue reads the limit");
    check(tx.translateTo(MVector(5, 3, 4)) == MS::kSuccess, "translateTo with a limit succeeds");
    t = tx.getTranslation();
    check(near(t.x, 1) && near(t.y, 3) && near(t.z, 4), "the translation limit clamps the X value");
    check(tx.translateBy(MVector(5, 0, 0)) == MS::kSuccess, "translateBy with a limit succeeds");
    check(near(tx.getTranslation().x, 1), "the translation limit clamps an increment");

    check(tx.setLimit(MFnTransform::kRotateMaxX, 0.1) == MS::kSuccess, "a rotation limit is set");
    check(tx.enableLimit(MFnTransform::kRotateMaxX, true) == MS::kSuccess, "the rotation limit is enabled");
    check(tx.rotateTo(MEulerRotation(0.5, 0, 0)) == MS::kSuccess, "rotateTo with a limit succeeds");
    check(near(tx.getEulerRotation().x, 0.1), "the rotation limit clamps the angle");

    check(tx.clearLimits() == MS::kSuccess, "clearLimits succeeds");
    check(tx.isLimited(MFnTransform::kTranslateMaxX, &status) == false, "clearLimits turns the limits off");
    check(tx.translateTo(MVector(5, 0, 0)) == MS::kSuccess, "translateTo without a limit succeeds");
    check(near(tx.getTranslation().x, 5), "the value is no longer clamped");

    MStatus residualStatus = MS::kFailure;
    (void)tx.getMatrix(&residualStatus);
    (void)tx.getMatrixInverse(&residualStatus);
    check(tx.updateMatrixAttrs() == MS::kSuccess, "updateMatrixAttrs succeeds");
    MObject transformAttr = MPxTransform::translate;
    check(tx.updateMatrixAttrs(transformAttr) == MS::kSuccess, "updateMatrixAttrs on one attribute succeeds");
    MFnNumericAttribute custom;
    MObject customAttr = custom.create("kitResidual", "kr", MFnNumericData::kDouble);
    MPxTransform::mustCallValidateAndSet(customAttr);

    check(!MPxTransform::isNonAffineMatricesEnabled(&residualStatus), "non-affine matrices start disabled");
    check(MPxTransform::setNonAffineMatricesEnabled(true) == MS::kSuccess, "non-affine matrices can be enabled");
    check(MPxTransform::isNonAffineMatricesEnabled(&residualStatus), "non-affine matrices report enabled");
    check(MPxTransform::setNonAffineMatricesEnabled(false) == MS::kSuccess, "non-affine matrices can be disabled");
    check(!MPxTransform::isNonAffineMatricesEnabled(&residualStatus), "non-affine matrices report disabled");

    tx.copyInternalData(&tx);
    check(tx.getPreRotation().isEquivalent(MQuaternion()), "the default pre-rotation is the identity");
    check(!MPxTransform::nodeBoundingBox.isNull(), "the bounding box attribute exists");
    check(!MPxTransform::translate.isNull(), "the translate attribute exists");
    check(!MPxTransform::rotate.isNull(), "the rotate attribute exists");
    check(!MPxTransform::scale.isNull(), "the scale attribute exists");
    check(!MPxTransform::matrix.isNull(), "the matrix attribute exists");
    check(!MPxTransform::visibility.isNull(), "the visibility attribute exists");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MPxTransform: all checks passed\n");
    return 0;
}
