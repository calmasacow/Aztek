#include <maya/MFnPointLight.h>
#include <maya/MFnLight.h>
#include <maya/MFnNonAmbientLight.h>
#include <maya/MFnNonExtendedLight.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnPointLight::className()) == "MFnPointLight");
    MFnPointLight light;
    MStatus status;
    MObject object = light.create(&status);
    CHECK(!object.isNull());
    CHECK(light.type() == MFn::kPointLight);

    MFnPointLight parented;
    MObject child = parented.create(MObject::kNullObj, true, false, &status);
    CHECK(!child.isNull());
    CHECK(parented.type() == MFn::kPointLight);
    CHECK(parented.create(MObject::kNullObj, true, &status) == child || parented.type() == MFn::kPointLight);

    MFnLight base;
    CHECK(base.type() == MFn::kLight);
    MFnNonAmbientLight nonAmbient;
    CHECK(nonAmbient.type() == MFn::kNonAmbientLight);
    MFnNonExtendedLight nonExtended;
    CHECK(nonExtended.type() == MFn::kNonExtendedLight);
    return 0;
}
