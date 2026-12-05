#include <maya/MFnNonAmbientLight.h>
#include <maya/MFnLight.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnNonAmbientLight::className()) == "MFnNonAmbientLight");
    MFnNumericData data;
    MStatus status;
    MObject object = data.create(MFnNumericData::kFloat, &status);
    MFnNonAmbientLight light(object);
    CHECK(light.type() == MFn::kNonAmbientLight);
    CHECK(light.decayRate(&status) >= 0);
    CHECK(status == MS::kSuccess);
    CHECK(light.setDecayRate(2) == MS::kSuccess);
    CHECK(light.decayRate() == 2);

    MFnLight base;
    CHECK(base.type() == MFn::kLight);
    CHECK(base.lightAmbient());
    CHECK(base.lightDiffuse());
    CHECK(base.lightSpecular());
    return 0;
}
