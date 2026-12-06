// MTransformationMatrix: assignment, shear addition, rotation addition, axis rotation and pivot translations.

#include <maya/MTransformationMatrix.h>
#include <maya/MMatrix.h>
#include <maya/MQuaternion.h>
#include <maya/MEulerRotation.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MTransformationMatrix::className()) == "MTransformationMatrix");

    MTransformationMatrix t;
    CHECK(t.rotationOrder() == MTransformationMatrix::kXYZ);

    t.setTranslation(MVector(1, 2, 3), MSpace::kTransform);
    double scale[3] = {2, 3, 4};
    t.setScale(scale, MSpace::kTransform);
    double shear[3] = {0.1, 0.2, 0.3};
    CHECK(t.setShear(shear, MSpace::kTransform) == MS::kSuccess);
    double added[3] = {1, 2, 3};
    CHECK(t.addShear(added, MSpace::kTransform) == MS::kSuccess);
    double out[3];
    CHECK(t.getShear(out, MSpace::kTransform) == MS::kSuccess);
    CHECK(std::fabs(out[0] - 1.1) < 1e-12 && std::fabs(out[1] - 2.2) < 1e-12 && std::fabs(out[2] - 3.3) < 1e-12);

    MMatrix matrix = t.asMatrix();
    CHECK(std::fabs(matrix[3][0] - 1) < 1e-12);
    CHECK(std::fabs(matrix[3][1] - 2) < 1e-12);
    CHECK(std::fabs(matrix[3][2] - 3) < 1e-12);

    MTransformationMatrix fromMatrix;
    fromMatrix = matrix;
    CHECK(fromMatrix.isEquivalent(t));
    MTransformationMatrix copied;
    copied = t;
    CHECK(copied == t);

    MTransformationMatrix rotated;
    CHECK(rotated.setToRotationAxis(MVector(0, 1, 0), 3.14159265358979323846 / 2) == MS::kSuccess);
    MQuaternion aroundY = rotated.rotation();
    MQuaternion expected(3.14159265358979323846 / 2, MVector(0, 1, 0));
    CHECK(std::fabs(std::fabs(aroundY.w) - std::fabs(expected.w)) < 1e-9);

    MTransformationMatrix addedRotation;
    CHECK(addedRotation.addRotationQuaternion(0, 0, 0, 1, MSpace::kTransform) == MS::kSuccess);
    CHECK(addedRotation.eulerRotation().isZero(1e-9));
    CHECK(addedRotation.addRotationQuaternion(expected.x, expected.y, expected.z, expected.w,
                                              MSpace::kTransform) == MS::kSuccess);
    CHECK(addedRotation.eulerRotation().isEquivalent(MEulerRotation::decompose(expected.asMatrix(), MEulerRotation::kXYZ)));

    MTransformationMatrix eulerAdded;
    double yRotation[3] = {0, 3.14159265358979323846 / 2, 0};
    CHECK(eulerAdded.addRotation(yRotation, MTransformationMatrix::kXYZ, MSpace::kTransform) == MS::kSuccess);
    CHECK(eulerAdded.eulerRotation().isEquivalent(MEulerRotation(0, 3.14159265358979323846 / 2, 0)));
    CHECK(eulerAdded.addRotation(yRotation, MTransformationMatrix::kInvalid, MSpace::kTransform) == MS::kInvalidParameter);

    CHECK(t.scalePivotTranslation(MSpace::kTransform).length() == 0);
    CHECK(t.setScalePivotTranslation(MVector(0.5, 0.25, 0.125), MSpace::kTransform) == MS::kSuccess);
    MVector spt = t.scalePivotTranslation(MSpace::kTransform);
    CHECK(std::fabs(spt.x - 0.5) < 1e-12 && std::fabs(spt.y - 0.25) < 1e-12 && std::fabs(spt.z - 0.125) < 1e-12);

    CHECK(t.rotatePivotTranslation(MSpace::kTransform).length() == 0);
    CHECK(t.setRotatePivotTranslation(MVector(-0.5, -0.25, -0.125), MSpace::kTransform) == MS::kSuccess);
    MVector rpt = t.rotatePivotTranslation(MSpace::kTransform);
    CHECK(std::fabs(rpt.x + 0.5) < 1e-12 && std::fabs(rpt.y + 0.25) < 1e-12 && std::fabs(rpt.z + 0.125) < 1e-12);

    CHECK(t.setScalePivot(MPoint(1, 2, 3), MSpace::kTransform, false) == MS::kSuccess);
    CHECK(std::fabs(t.scalePivot(MSpace::kTransform).x - 1) < 1e-12);
    CHECK(t.setRotatePivot(MPoint(3, 2, 1), MSpace::kTransform, false) == MS::kSuccess);
    CHECK(std::fabs(t.rotatePivot(MSpace::kTransform).z - 1) < 1e-12);
    return 0;
}
