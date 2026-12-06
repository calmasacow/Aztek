// MFloatMatrix: arithmetic, products, inverse and determinant helpers.

#include <maya/MFloatMatrix.h>
#include <maya/MMatrix.h>
#include <cassert>
#include <cmath>
#include <sstream>

int main() {
    MFloatMatrix identity;
    assert(identity[0][0] == 1.0f && identity[1][1] == 1.0f && identity[2][2] == 1.0f);
    assert(identity.det4x4() == 1.0f);
    assert(identity.det3x3() == 1.0f);

    const float values[4][4] = {{1.0f, 2.0f, 0.0f, 0.0f},
                                {0.0f, 1.0f, 0.0f, 0.0f},
                                {0.0f, 0.0f, 1.0f, 0.0f},
                                {0.0f, 0.0f, 0.0f, 1.0f}};
    MFloatMatrix shear(values);
    MFloatMatrix twice = shear + shear;
    assert(twice[0][1] == 4.0f);
    assert((twice - shear)[0][1] == 2.0f);

    MFloatMatrix composed;
    assert(&composed.setToProduct(identity, shear) == &composed);
    assert(composed.isEquivalent(shear));

    MFloatMatrix scaled = shear * 2.0f;
    assert(scaled[0][1] == 4.0f);
    scaled *= 0.5f;
    assert(scaled[0][1] == 2.0f);
    assert((2.0f * shear)[0][1] == 4.0f);

    MFloatMatrix product;
    product = shear;
    product *= identity;
    assert(product == shear);

    double wide[4][4];
    assert(shear.get(wide) == MS::kSuccess);
    assert(wide[0][1] == 2.0);
    assert(shear.transpose()[1][0] == 2.0f);
    assert(shear.adjoint()[0][1] == -2.0f);
    assert(shear.adjoint()[1][0] == 0.0f);
    assert(shear.inverse()[0][1] == -2.0f);
    assert(shear.homogenize()[3][3] == 1.0f);

    std::ostringstream text;
    text << shear;
    assert(!text.str().empty());
    return 0;
}
