// MFnLayeredShader: creation, compositing flag, per-layer colours and the hardware values.

#include <maya/MFnLayeredShader.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
static bool near(float a, float b) { return std::fabs(a - b) < 1.0e-6f; }

int main() {
    CHECK(std::string(MFnLayeredShader::className()) == "MFnLayeredShader");
    MFnLayeredShader empty;
    CHECK(empty.type() == MFn::kLayeredShader);

    MStatus status = MS::kFailure;
    MObject object = empty.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kLayeredShader);

    CHECK(empty.compositingFlag(&status) == 0 && status == MS::kSuccess);
    CHECK(empty.setCompositingFlag(2) == MS::kSuccess);
    CHECK(empty.compositingFlag(&status) == 2 && status == MS::kSuccess);

    CHECK(empty.setColor(MColor(0.1f, 0.2f, 0.3f), 0) == MS::kSuccess);
    CHECK(empty.setColor(MColor(0.4f, 0.5f, 0.6f), 1) == MS::kSuccess);
    MColor first = empty.color(0, &status);
    MColor second = empty.color(1, &status);
    CHECK(status == MS::kSuccess && near(first.r, 0.1f) && near(second.r, 0.4f));
    CHECK(near(empty.color(2, &status).r, 0.5f) && status == MS::kSuccess);

    CHECK(empty.setTransparency(MColor(0.2f, 0.3f, 0.4f), 1) == MS::kSuccess);
    CHECK(near(empty.transparency(1, &status).g, 0.3f) && status == MS::kSuccess);
    CHECK(empty.setGlowColor(MColor(0.6f, 0.7f, 0.8f), 2) == MS::kSuccess);
    CHECK(near(empty.glowColor(2, &status).b, 0.8f) && status == MS::kSuccess);

    CHECK(empty.setHardwareColor(MColor(0.25f, 0.5f, 0.75f)) == MS::kSuccess);
    CHECK(near(empty.hardwareColor(&status).g, 0.5f) && status == MS::kSuccess);
    CHECK(empty.setHardwareShader(MColor(0.125f, 0.25f, 0.5f)) == MS::kSuccess);
    CHECK(near(empty.hardwareShader(&status).b, 0.5f) && status == MS::kSuccess);

    MFnLayeredShader copy(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(copy.compositingFlag() == 2);
    const MObject constObject = object;
    MFnLayeredShader constCopy(constObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(constCopy.type() == MFn::kLayeredShader);

    MFnLayeredShader wrong(MObject(), &status);
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
