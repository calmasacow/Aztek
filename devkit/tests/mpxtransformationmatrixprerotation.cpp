// MPxTransformationMatrixPreRotation: the constructors and the separate pre-rotation.

#include <maya/MPxTransformationMatrixPreRotation.h>
#include <maya/MMatrix.h>
#include <maya/MQuaternion.h>
#include <maya/MTransformationMatrix.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPxTransformationMatrixPreRotation empty;
    CHECK(empty.preRotation() == MQuaternion());

    MMatrix identity;
    MPxTransformationMatrixPreRotation fromMatrix(identity);
    CHECK(fromMatrix.preRotation() == MQuaternion());

    MQuaternion orientation(0.1, 0.2, 0.3, 0.9);
    orientation.normalizeIt();
    MTransformationMatrix xform;
    CHECK(xform.setRotationOrientation(orientation) == MS::kSuccess);
    MPxTransformationMatrixPreRotation fromXform(xform);
    CHECK(fromXform.preRotation() == orientation);

    MPxTransformationMatrixPreRotation copied(fromXform);
    CHECK(copied.preRotation() == orientation);

    MPxTransformationMatrix* base = &fromXform;
    CHECK(base->preRotation() == orientation);
    return 0;
}
