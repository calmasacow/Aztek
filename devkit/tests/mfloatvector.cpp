// MFloatVector: element access, angle, parallelism and normal transform.

#include <maya/MFloatVector.h>
#include <maya/MFloatMatrix.h>

#include <cassert>
#include <cmath>

int main() {
    MFloatVector v(1, 0, 0);
    assert(v(0) == 1.0f);
    v(1) = 2.0f;
    assert(v.y == 2.0f);
    assert(std::fabs(MFloatVector(1, 0, 0).angle(MFloatVector(0, 1, 0)) - 1.5707963f) < 1e-5f);
    assert(MFloatVector(1, 0, 0).isParallel(MFloatVector(2, 0, 0)));
    assert(!MFloatVector(1, 0, 0).isParallel(MFloatVector(0, 1, 0)));
    MFloatVector normal = MFloatVector(1, 0, 0).transformAsNormal(MFloatMatrix());
    assert(normal == MFloatVector(1, 0, 0));
    return 0;
}
