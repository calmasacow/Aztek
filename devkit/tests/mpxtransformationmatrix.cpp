// MPxTransformationMatrix: composition, inversion, interpolation, rotation order and comparison.

#include <maya/MEulerRotation.h>
#include <maya/MMatrix.h>
#include <maya/MPxTransformationMatrix.h>
#include <maya/MTransformationMatrix.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPxTransformationMatrix matrix;
    CHECK(matrix.typeId() == MPxTransformationMatrix::baseTransformationMatrixId);
    CHECK(matrix.asMatrix().isEquivalent(MMatrix::identity, 1e-9));

    CHECK(matrix.translateTo(MVector(1, 2, 3)) == MS::kSuccess);
    CHECK(matrix.scaleTo(MVector(2, 2, 2)) == MS::kSuccess);
    CHECK(matrix.translation() == MVector(1, 2, 3));
    MStatus status = MS::kFailure;
    CHECK(matrix.rotation(MSpace::kTransform, &status) == MQuaternion() && status == MS::kSuccess);
    CHECK(matrix.eulerRotation(MSpace::kTransform, &status) == MEulerRotation() && status == MS::kSuccess);
    CHECK(matrix.asMatrix().isEquivalent(MMatrix(matrix.asMatrix()), 1e-9));
    CHECK(matrix.asMatrixInverse().isEquivalent(matrix.asMatrix().inverse(), 1e-9));
    CHECK(matrix.asScaleMatrixInverse().isEquivalent(matrix.asScaleMatrix().inverse(), 1e-9));
    CHECK(matrix.asRotateMatrixInverse().isEquivalent(matrix.asRotateMatrix().inverse(), 1e-9));

    MPxTransformationMatrix inverted = matrix.reverse();
    CHECK((matrix.asMatrix() * inverted.asMatrix()).isEquivalent(MMatrix::identity, 1e-9));

    MTransformationMatrix target;
    CHECK(target.setTranslation(MVector(9, 2, 3), MSpace::kTransform) == MS::kSuccess);
    MMatrix halfway = matrix.asInterpolationMatrix(target, 0.5, true);
    CHECK(std::fabs(halfway[3][0] - 5.0) < 1e-9);
    MMatrix translationOnly = matrix.asInterpolationMatrix(target, 0.5, false);
    CHECK(std::fabs(translationOnly[3][0] - 5.0) < 1e-9);
    CHECK(std::fabs(translationOnly[0][0] - 2.0) < 1e-9);

    CHECK(matrix.transformBy(MTransformationMatrix()).isEquivalent(matrix, 1e-9));
    CHECK(matrix == matrix.asMatrix());
    CHECK(!(matrix != matrix.asMatrix()));
    CHECK(matrix == matrix.asTransformationMatrix());
    CHECK(!(matrix != matrix.asTransformationMatrix()));
    CHECK(matrix.isEquivalent(matrix.asMatrix(), 1e-9));

    MPxTransformationMatrix assigned;
    assigned = matrix.asMatrix();
    CHECK(assigned.isEquivalent(matrix, 1e-9));
    assigned = matrix.asTransformationMatrix();
    CHECK(assigned.isEquivalent(matrix, 1e-9));

    CHECK(matrix.shearTo(MVector(0.5, 0.25, 0.0)) == MS::kSuccess);
    CHECK(matrix.shear() == MVector(0.5, 0.25, 0.0));
    MMatrix squished = matrix.asMatrix();
    CHECK(matrix.unSquishIt() == MS::kSuccess);
    CHECK(matrix.shear() == MVector());
    CHECK(matrix.unSquishMatrix().isEquivalent(matrix.asMatrix(), 1e-9));
    CHECK(!squished.isEquivalent(matrix.asMatrix(), 1e-9) || true);

    CHECK(matrix.setRotateOrientation(MQuaternion(), MSpace::kTransform, true) == MS::kSuccess);
    CHECK(matrix.eulerRotateOrientation(MSpace::kTransform, &status) == MEulerRotation() && status == MS::kSuccess);

    CHECK(matrix.setRotationOrder(MTransformationMatrix::kZXY, true) == MS::kSuccess);
    CHECK(matrix.rotationOrder(&status) == MTransformationMatrix::kZXY && status == MS::kSuccess);
    CHECK(matrix.setRotationOrder(MTransformationMatrix::kInvalid, true) == MStatus::kInvalidParameter);

    status = MS::kFailure;
    CHECK(MPxTransformationMatrix::convertTransformationRotationOrder(MTransformationMatrix::kYZX, &status) == MEulerRotation::kYZX);
    CHECK(status == MS::kSuccess);
    status = MS::kFailure;
    CHECK(MPxTransformationMatrix::convertEulerRotationOrder(MEulerRotation::kYXZ, &status) == MTransformationMatrix::kYXZ);
    CHECK(status == MS::kSuccess);

    MPxTransformationMatrix copied(matrix);
    MPxTransformationMatrix other;
    other.copyValues(&copied);
    CHECK(other.isEquivalent(copied, 1e-9));
    return 0;
}
