#include <maya/MFnLightDataAttribute.h>
#include <maya/MFnNumericAttribute.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MFnNumericAttribute numeric;
    MObject children[8];
    for (int i = 0; i < 8; ++i) {
        MStatus childStatus;
        children[i] = numeric.create(MString("child") + i, MString("c") + i, MFnNumericData::kFloat, 0.0, &childStatus);
        CHECK(childStatus == MS::kSuccess);
    }

    MFnLightDataAttribute light;
    MStatus status;
    MObject attr = light.create("kitLight", "kl", children[0], children[1], children[2], children[3],
                                children[4], children[5], children[6], children[7], &status);
    CHECK(status == MS::kSuccess);
    CHECK(!attr.isNull());
    CHECK(light.type() == MFn::kLightDataAttribute);
    for (unsigned int i = 0; i < 8; ++i) CHECK(light.child(i) == children[i]);
    MStatus missing;
    CHECK(light.child(8, &missing).isNull());
    CHECK(missing == MS::kInvalidParameter);

    int blind = 42;
    CHECK(light.setDefault(0.0f, 0.0f, -1.0f, 1.0f, 0.5f, 0.25f, true, false, true, 0.75f, 0.125f, &blind) == MS::kSuccess);
    float dx = 0, dy = 0, dz = 0, ir = 0, ig = 0, ib = 0, sf = 0, psi = 0;
    bool ambient = false, diffuse = true, specular = false;
    void* gotBlind = 0;
    CHECK(light.getDefault(dx, dy, dz, ir, ig, ib, ambient, diffuse, specular, sf, psi, gotBlind) == MS::kSuccess);
    CHECK(dx == 0.0f && dy == 0.0f && dz == -1.0f);
    CHECK(ir == 1.0f && ig == 0.5f && ib == 0.25f);
    CHECK(ambient);
    CHECK(!diffuse);
    CHECK(specular);
    CHECK(sf == 0.75f && psi == 0.125f);
    CHECK(gotBlind == &blind);

    MFnLightDataAttribute empty;
    float a = 0, b = 0, c = 0, d = 0, e = 0, f = 0, g = 0, h = 0;
    bool i = false, j = false, k = false;
    void* l = 0;
    CHECK(empty.getDefault(a, b, c, d, e, f, i, j, k, g, h, l) == MS::kInvalidParameter);
    return 0;
}
