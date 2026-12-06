// MFnNonExtendedLight: both object forms and every shadow-radius and depth-map setting.

#include <maya/MFnNonExtendedLight.h>
#include <maya/MFnPointLight.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static bool near(float a, float b) { return std::fabs(a - b) < 1e-5f; }

int main() {
    CHECK(std::strcmp(MFnNonExtendedLight::className(), "MFnNonExtendedLight") == 0);

    MFnNonExtendedLight empty;
    CHECK(empty.type() == MFn::kNonExtendedLight);

    MFnPointLight maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());

    MStatus objectStatus = MS::kFailure;
    MFnNonExtendedLight light(object, &objectStatus);
    CHECK(light.type() == MFn::kNonExtendedLight);

    const MObject constObject = object;
    MStatus constStatus = MS::kFailure;
    MFnNonExtendedLight constLight(constObject, &constStatus);

    MDagPath path;
    MStatus pathStatus = MS::kSuccess;
    MFnNonExtendedLight pathLight(path, &pathStatus);

    CHECK(light.setShadowRadius(3.5f) == MS::kSuccess);
    CHECK(near(light.shadowRadius(&status), 3.5f) && status == MS::kSuccess);

    CHECK(light.setCastSoftShadows(true) == MS::kSuccess);
    CHECK(light.castSoftShadows(&status) && status == MS::kSuccess);

    CHECK(light.setUseDepthMapShadows(true) == MS::kSuccess);
    CHECK(light.useDepthMapShadows(&status) && status == MS::kSuccess);

    CHECK(light.setDepthMapFilterSize(4) == MS::kSuccess);
    CHECK(light.depthMapFilterSize(&status) == 4 && status == MS::kSuccess);

    CHECK(light.setDepthMapResolution(1024) == MS::kSuccess);
    CHECK(light.depthMapResolution(&status) == 1024 && status == MS::kSuccess);

    CHECK(light.setDepthMapBias(0.125f) == MS::kSuccess);
    CHECK(near(light.depthMapBias(&status), 0.125f) && status == MS::kSuccess);

    CHECK(light.setUseDepthMapAutoFocus(false) == MS::kSuccess);
    CHECK(!light.useDepthMapAutoFocus(&status) && status == MS::kSuccess);

    CHECK(light.setDepthMapWidthFocus(2.25f) == MS::kSuccess);
    CHECK(near(light.depthMapWidthFocus(&status), 2.25f) && status == MS::kSuccess);

    CHECK(light.setDepthMapFocus(0.75f) == MS::kSuccess);
    CHECK(near(light.depthMapFocus(&status), 0.75f) && status == MS::kSuccess);
    return 0;
}
