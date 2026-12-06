// MQuaternion: the array getter, negation, scaling and matrix conversion.

#include <maya/MQuaternion.h>
#include <maya/MMatrix.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MQuaternion q(1.0, 2.0, 3.0, 4.0);
    double values[4] = {0, 0, 0, 0};
    CHECK(q.get(values) == MS::kSuccess);
    CHECK(values[0] == 1.0 && values[1] == 2.0 && values[2] == 3.0 && values[3] == 4.0);
    CHECK(q.get(0) == MS::kInvalidParameter);

    MQuaternion negated(q);
    negated.negateIt();
    CHECK(negated.x == -1.0 && negated.y == -2.0 && negated.z == -3.0 && negated.w == -4.0);
    MQuaternion scaled(q);
    scaled.scaleIt(2.0);
    CHECK(scaled.x == 2.0 && scaled.y == 4.0 && scaled.z == 6.0 && scaled.w == 8.0);

    MMatrix matrix = q;
    CHECK(matrix == q.asMatrix());
    return 0;
}
