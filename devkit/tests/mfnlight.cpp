// MFnLight: construction from both object forms and every colour, shadow and direction accessor.

#include <maya/MFnLight.h>
#include <maya/MFnPointLight.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static bool near(float a, float b) { return std::fabs(a - b) < 1e-5f; }

int main() {
    CHECK(std::strcmp(MFnLight::className(), "MFnLight") == 0);

    MFnLight empty;
    CHECK(empty.type() == MFn::kLight);

    MFnPointLight maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());

    MStatus nonConstStatus = MS::kFailure;
    MFnLight light(object, &nonConstStatus);
    CHECK(light.type() == MFn::kLight);

    const MObject constObject = object;
    MStatus constStatus = MS::kFailure;
    MFnLight constLight(constObject, &constStatus);

    MDagPath path;
    MStatus pathStatus = MS::kSuccess;
    MFnLight pathLight(path, &pathStatus);

    CHECK(light.setColor(MColor(0.25f, 0.5f, 0.75f)) == MS::kSuccess);
    MColor color = light.color(&status);
    CHECK(status == MS::kSuccess && near(color.r, 0.25f) && near(color.g, 0.5f) && near(color.b, 0.75f));

    CHECK(light.setIntensity(2.5f) == MS::kSuccess);
    CHECK(near(light.intensity(&status), 2.5f) && status == MS::kSuccess);

    CHECK(light.setUseRayTraceShadows(true) == MS::kSuccess);
    CHECK(light.useRayTraceShadows(&status) && status == MS::kSuccess);
    CHECK(light.setUseRayTraceShadows(false) == MS::kSuccess);
    CHECK(!light.useRayTraceShadows());

    CHECK(light.setShadowColor(MColor(0.1f, 0.2f, 0.3f)) == MS::kSuccess);
    MColor shadow = light.shadowColor(&status);
    CHECK(status == MS::kSuccess && near(shadow.r, 0.1f) && near(shadow.g, 0.2f) && near(shadow.b, 0.3f));

    CHECK(light.setCenterOfIllumination(12.0) == MS::kSuccess);
    CHECK(std::fabs(light.centerOfIllumination(&status) - 12.0) < 1e-6 && status == MS::kSuccess);

    CHECK(light.setNumShadowSamples(5) == MS::kSuccess);
    CHECK(light.numShadowSamples(&status) == 5 && status == MS::kSuccess);

    CHECK(light.setRayDepthLimit(7) == MS::kSuccess);
    CHECK(light.rayDepthLimit(&status) == 7 && status == MS::kSuccess);

    CHECK(light.setOpticalFXvisibility(MColor(0.4f, 0.5f, 0.6f)) == MS::kSuccess);
    MColor visibility = light.opticalFXvisibility(&status);
    CHECK(status == MS::kSuccess && near(visibility.r, 0.4f) && near(visibility.g, 0.5f) &&
          near(visibility.b, 0.6f));

    MColor combined = light.lightIntensity(&status);
    CHECK(status == MS::kSuccess && near(combined.r, 0.25f * 2.5f) && near(combined.g, 0.5f * 2.5f) &&
          near(combined.b, 0.75f * 2.5f));

    MFloatVector direction = light.lightDirection(1, MSpace::kWorld, &status);
    CHECK(status == MS::kSuccess && near(direction.z, -1.0f));
    MFloatVector plain = light.lightDirection(&status);
    CHECK(status == MS::kSuccess && near(plain.x, 0.0f) && near(plain.y, 0.0f) && near(plain.z, -1.0f));

    CHECK(light.lightAmbient(&status) && status == MS::kSuccess);
    CHECK(light.lightDiffuse(&status) && status == MS::kSuccess);
    CHECK(light.lightSpecular(&status) && status == MS::kSuccess);
    return 0;
}
