// MFnTransform: rest position and limit state.

#include <maya/MFnTransform.h>
#include <maya/MTransformationMatrix.h>
#include <cassert>
#include <cmath>

int main() {
    MFnTransform transform;
    MStatus status = MS::kFailure;

    MTransformationMatrix rest;
    assert(rest.setTranslation(MVector(1.0, 2.0, 3.0), MSpace::kTransform) == MS::kSuccess);
    assert(transform.setRestPosition(rest) == MS::kSuccess);

    MTransformationMatrix stored = transform.restPosition(&status);
    assert(status == MS::kSuccess);
    assert(std::fabs(stored.getTranslation(MSpace::kTransform).y - 2.0) < 1e-9);

    assert(transform.clearRestPosition() == MS::kSuccess);

    status = MS::kFailure;
    assert(!transform.isLimited(MFnTransform::kTranslateMaxX, &status));
    assert(status == MS::kSuccess);
    assert(transform.enableLimit(MFnTransform::kTranslateMaxX, true) == MS::kSuccess);
    assert(transform.isLimited(MFnTransform::kTranslateMaxX, &status));
    assert(status == MS::kSuccess);

    assert(transform.setLimit(MFnTransform::kTranslateMaxX, 12.5) == MS::kSuccess);
    assert(transform.limitValue(MFnTransform::kTranslateMaxX, &status) == 12.5);
    assert(status == MS::kSuccess);

    assert(transform.enableLimit(MFnTransform::kTranslateMaxX, false) == MS::kSuccess);
    assert(!transform.isLimited(MFnTransform::kTranslateMaxX));

    status = MS::kSuccess;
    assert(!transform.isLimited((MFnTransform::LimitType)99, &status));
    assert(status == MS::kInvalidParameter);
    assert(transform.setLimit((MFnTransform::LimitType)-1, 0.0) == MS::kInvalidParameter);
    return 0;
}
