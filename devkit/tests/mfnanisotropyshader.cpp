// MFnAnisotropyShader: creation, both object forms and every tangent, correlation, roughness and index accessor.

#include <maya/MFnAnisotropyShader.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static bool near(float a, float b) { return std::fabs(a - b) < 1e-5f; }

int main() {
    CHECK(std::strcmp(MFnAnisotropyShader::className(), "MFnAnisotropyShader") == 0);

    MFnAnisotropyShader maker;
    CHECK(maker.type() == MFn::kAnisotropy);
    MStatus status = MS::kFailure;
    MObject object = maker.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kAnisotropy);

    MFnAnisotropyShader shader(object, &status);
    CHECK(status == MS::kSuccess);

    const MObject constObject = object;
    MStatus constStatus = MS::kFailure;
    MFnAnisotropyShader constShader(constObject, &constStatus);
    CHECK(constStatus == MS::kSuccess);

    MStatus badStatus = MS::kSuccess;
    MFnAnisotropyShader bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);

    CHECK(shader.setTangentUCamera(MColor(0.1f, 0.2f, 0.3f)) == MS::kSuccess);
    MColor u = shader.tangentUCamera(&status);
    CHECK(status == MS::kSuccess && near(u.r, 0.1f) && near(u.g, 0.2f) && near(u.b, 0.3f));

    CHECK(shader.setTangentVCamera(MColor(0.4f, 0.5f, 0.6f)) == MS::kSuccess);
    MColor v = shader.tangentVCamera(&status);
    CHECK(status == MS::kSuccess && near(v.r, 0.4f) && near(v.g, 0.5f) && near(v.b, 0.6f));

    CHECK(shader.setCorrelationX(0.25f) == MS::kSuccess);
    CHECK(near(shader.correlationX(&status), 0.25f) && status == MS::kSuccess);

    CHECK(shader.setCorrelationY(-0.75f) == MS::kSuccess);
    CHECK(near(shader.correlationY(&status), -0.75f) && status == MS::kSuccess);

    CHECK(shader.setRoughness(0.35f) == MS::kSuccess);
    CHECK(near(shader.roughness(&status), 0.35f) && status == MS::kSuccess);

    CHECK(shader.setRotateAngle(45.0f) == MS::kSuccess);
    CHECK(near(shader.rotateAngle(&status), 45.0f) && status == MS::kSuccess);

    CHECK(shader.setRefractiveIndex(1.45f) == MS::kSuccess);
    CHECK(near(shader.refractiveIndex(&status), 1.45f) && status == MS::kSuccess);

    CHECK(shader.setAnisotropicReflectivity(true) == MS::kSuccess);
    CHECK(shader.anisotropicReflectivity(&status) && status == MS::kSuccess);
    CHECK(shader.setAnisotropicReflectivity(false) == MS::kSuccess);
    CHECK(!shader.anisotropicReflectivity());

    MFnAnisotropyShader* owned = new MFnAnisotropyShader(object, &status);
    delete owned;
    return 0;
}
