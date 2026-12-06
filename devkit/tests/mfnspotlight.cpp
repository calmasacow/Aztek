// MFnSpotLight: both creation forms, the cone and its four barn doors, and the three decay regions.

#include <maya/MFnSpotLight.h>
#include <maya/MFnNonExtendedLight.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static bool near(double a, double b) { return std::fabs(a - b) < 1e-5; }

int main() {
    CHECK(std::strcmp(MFnSpotLight::className(), "MFnSpotLight") == 0);

    MFnSpotLight empty;
    CHECK(empty.type() == MFn::kSpotLight);

    MStatus status = MS::kFailure;
    MObject object = empty.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kSpotLight);

    MObject parent;
    MStatus parentStatus = MS::kFailure;
    MObject inParent = empty.create(parent, true, false, &parentStatus);
    CHECK(parentStatus == MS::kSuccess && inParent.apiType() == MFn::kSpotLight);
    MStatus shortStatus = MS::kFailure;
    CHECK(empty.create(parent, true, &shortStatus).apiType() == MFn::kSpotLight);
    CHECK(shortStatus == MS::kSuccess);

    MStatus objectStatus = MS::kFailure;
    MFnSpotLight light(object, &objectStatus);
    CHECK(objectStatus == MS::kSuccess);
    CHECK(light.type() == MFn::kSpotLight);

    const MObject constObject = object;
    MStatus constStatus = MS::kFailure;
    MFnSpotLight constLight(constObject, &constStatus);
    CHECK(constStatus == MS::kSuccess);
    CHECK(constLight.type() == MFn::kSpotLight);

    MDagPath path;
    MStatus pathStatus = MS::kSuccess;
    MFnSpotLight pathLight(path, &pathStatus);

    MFnNonExtendedLight extended(object, &status);
    CHECK(extended.type() == MFn::kNonExtendedLight);

    CHECK(light.setConeAngle(35.5) == MS::kSuccess);
    CHECK(near(light.coneAngle(&status), 35.5) && status == MS::kSuccess);

    CHECK(light.setPenumbraAngle(-2.25) == MS::kSuccess);
    CHECK(near(light.penumbraAngle(&status), -2.25) && status == MS::kSuccess);

    CHECK(light.setDropOff(4.75) == MS::kSuccess);
    CHECK(near(light.dropOff(&status), 4.75) && status == MS::kSuccess);

    CHECK(light.setBarnDoors(true) == MS::kSuccess);
    CHECK(light.barnDoors(&status) && status == MS::kSuccess);

    const MFnSpotLight::MBarnDoor doors[4] = {MFnSpotLight::kLeft, MFnSpotLight::kRight, MFnSpotLight::kTop,
                                              MFnSpotLight::kBottom};
    for (int i = 0; i < 4; ++i) {
        CHECK(light.setBarnDoorAngle(doors[i], i + 1.5) == MS::kSuccess);
        CHECK(near(light.barnDoorAngle(doors[i], &status), i + 1.5) && status == MS::kSuccess);
    }

    CHECK(light.setUseDecayRegions(true) == MS::kSuccess);
    CHECK(light.useDecayRegions(&status) && status == MS::kSuccess);

    const MFnSpotLight::MDecayRegion regions[3] = {MFnSpotLight::kFirst, MFnSpotLight::kSecond,
                                                   MFnSpotLight::kThird};
    for (int i = 0; i < 3; ++i) {
        CHECK(light.setStartDistance(regions[i], 10.0f + i) == MS::kSuccess);
        CHECK(near(light.startDistance(regions[i], &status), 10.0f + i) && status == MS::kSuccess);
        CHECK(light.setEndDistance(regions[i], 20.0f + i) == MS::kSuccess);
        CHECK(near(light.endDistance(regions[i], &status), 20.0f + i) && status == MS::kSuccess);
    }
    return 0;
}
