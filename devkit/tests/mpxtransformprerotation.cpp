// MPxTransformPreRotation: construction, copying and the carried pre-rotation.

#include <maya/MPxTransformPreRotation.h>
#include <maya/MQuaternion.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPxTransformPreRotation transform;
    CHECK(transform.getPreRotation() == MQuaternion());

    MQuaternion rotation(0.2, 0.3, 0.4, 0.8);
    rotation.normalizeIt();
    transform.setPreRotation(rotation);
    CHECK(transform.getPreRotation() == rotation);

    MPxTransformPreRotation copied(transform);
    CHECK(copied.getPreRotation() == rotation);

    MPxTransformPreRotation assigned;
    assigned = transform;
    CHECK(assigned.getPreRotation() == rotation);

    MPxTransform* base = &transform;
    CHECK(base->getPreRotation() == rotation);
    return 0;
}
