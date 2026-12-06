// MEulerRotation: assignment, inversion, alternate and closest solutions, cuts and products.

#include <maya/MEulerRotation.h>
#include <maya/MQuaternion.h>
#include <maya/MMatrix.h>
#include <maya/MVector.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static bool nearAngle(double a, double b) {
    double d = std::fmod(a - b, 2.0 * 3.14159265358979323846);
    if (d > 3.14159265358979323846) d -= 2.0 * 3.14159265358979323846;
    if (d < -3.14159265358979323846) d += 2.0 * 3.14159265358979323846;
    return std::fabs(d) < 1e-9;
}

int main() {
    MEulerRotation identity;
    CHECK(identity.isZero());
    CHECK(MEulerRotation(1e-12, -1e-12, 0).isZero());
    CHECK(!MEulerRotation(0.5, 0, 0).isZero(1e-6));

    MEulerRotation r(0.3, 0.4, 0.5);
    CHECK(&r.setValue(MVector(0.6, 0.7, 0.8), MEulerRotation::kYZX) == &r);
    CHECK(nearAngle(r.x, 0.6) && nearAngle(r.y, 0.7) && nearAngle(r.z, 0.8));
    CHECK(r.order == MEulerRotation::kYZX);
    r.setValue(MVector(0.3, 0.4, 0.5), MEulerRotation::kXYZ);

    MEulerRotation fromQuaternion;
    fromQuaternion = MQuaternion(0.4, MVector::yAxis);
    MEulerRotation expected = MEulerRotation::decompose(MQuaternion(0.4, MVector::yAxis).asMatrix(), MEulerRotation::kXYZ);
    CHECK(fromQuaternion.isEquivalent(expected));

    MEulerRotation fromMatrix;
    fromMatrix = r.asMatrix();
    CHECK(fromMatrix.isEquivalent(r));

    MEulerRotation inverse = r.inverse();
    MEulerRotation product = r * inverse;
    CHECK(product.isZero(1e-9));
    MEulerRotation inverted = r;
    inverted.invertIt();
    CHECK(inverted.isEquivalent(inverse));

    MEulerRotation alternate = r.alternateSolution();
    CHECK(alternate.isEquivalent(r));
    CHECK(!alternate.isZero());
    MEulerRotation alternateSet = r;
    alternateSet.setToAlternateSolution();
    CHECK(alternateSet.isEquivalent(alternate));
    CHECK(MEulerRotation::alternateSolution(r).isEquivalent(alternate));

    MEulerRotation target(0.0, 3.0, -3.0);
    MEulerRotation closest = r.closestSolution(target);
    CHECK(closest.isEquivalent(r));
    MEulerRotation closestSet;
    CHECK(&closestSet.setToClosestSolution(r, target) == &closestSet);
    CHECK(closestSet.isEquivalent(closest));
    MEulerRotation closestSetOne = target;
    CHECK(&closestSetOne.setToClosestSolution(r) == &closestSetOne);
    CHECK(closestSetOne.isEquivalent(target.closestSolution(r)));

    MEulerRotation cut = r.closestCut(target);
    CHECK(cut.isEquivalent(r));
    CHECK(std::fabs(cut.x) <= 3.14159265358979323846 + 1e-12);
    CHECK(std::fabs(cut.y) <= 3.14159265358979323846 + 1e-12);
    CHECK(std::fabs(cut.z) <= 3.14159265358979323846 + 1e-12);
    CHECK(MEulerRotation::closestCut(r, target).isEquivalent(cut));
    MEulerRotation cutSet;
    CHECK(&cutSet.setToClosestCut(r, target) == &cutSet);
    CHECK(cutSet.isEquivalent(cut));
    CHECK(&cutSet.setToClosestCut(target) == &cutSet);
    CHECK(cutSet.isEquivalent(cut.closestCut(target)));

    MEulerRotation other(0.1, -0.2, 0.3);
    MEulerRotation composed = r * other;
    CHECK(composed.isEquivalent(MEulerRotation::decompose(r.asMatrix() * other.asMatrix(), r.order)));
    MEulerRotation byQuaternion = r * MQuaternion(0.2, MVector::xAxis);
    CHECK(byQuaternion.isEquivalent(MEulerRotation::decompose(r.asMatrix() * MQuaternion(0.2, MVector::xAxis).asMatrix(), r.order)));
    MEulerRotation multiplied = r;
    multiplied *= other;
    CHECK(multiplied.isEquivalent(composed));
    multiplied = r;
    multiplied *= MQuaternion(0.2, MVector::xAxis);
    CHECK(multiplied.isEquivalent(byQuaternion));

    MEulerRotation bounded = MEulerRotation(4.0, -4.0, 7.0).bound();
    CHECK(nearAngle(bounded.x, 4.0 - 2.0 * 3.14159265358979323846));
    CHECK(nearAngle(bounded.y, -4.0 + 2.0 * 3.14159265358979323846));
    MEulerRotation boundSet;
    CHECK(&boundSet.boundIt(MEulerRotation(4.0, -4.0, 7.0)) == &boundSet);
    CHECK(boundSet.isEquivalent(bounded));
    CHECK(&boundSet.boundIt() == &boundSet);
    CHECK(MEulerRotation::bound(MEulerRotation(4.0, -4.0, 7.0)).isEquivalent(bounded));
    return 0;
}
