// MFnAreaLight: creation, the area-light type, object conversions and the light base.

#include <maya/MFnAreaLight.h>
#include <maya/MFnLight.h>
#include <maya/MFnNonAmbientLight.h>
#include <maya/MFnNonExtendedLight.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnAreaLight::className()) == "MFnAreaLight");
    CHECK(std::string(MFnNonExtendedLight::className()) == "MFnNonExtendedLight");
    CHECK(std::string(MFnNonAmbientLight::className()) == "MFnNonAmbientLight");
    CHECK(std::string(MFnLight::className()) == "MFnLight");

    MFnAreaLight maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(true, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!object.isNull());
    CHECK(object.apiType() == MFn::kAreaLight);
    CHECK(maker.type() == MFn::kAreaLight);

    MObject parent;
    MStatus parentStatus = MS::kFailure;
    MObject inParent = maker.create(parent, true, &parentStatus);
    CHECK(parentStatus == MS::kSuccess);
    CHECK(inParent.apiType() == MFn::kAreaLight);
    MStatus transformStatus = MS::kFailure;
    MObject withTransform = maker.create(parent, true, true, &transformStatus);
    CHECK(transformStatus == MS::kSuccess);
    CHECK(withTransform.apiType() == MFn::kAreaLight);

    MStatus fromStatus = MS::kFailure;
    MFnAreaLight fromObject(object, &fromStatus);
    CHECK(fromStatus == MS::kSuccess);
    CHECK(fromObject.type() == MFn::kAreaLight);

    MStatus badStatus = MS::kSuccess;
    MFnAreaLight bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);

    MFnNonExtendedLight extended(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(extended.type() == MFn::kNonExtendedLight);
    MFnNonAmbientLight nonAmbient(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(nonAmbient.type() == MFn::kNonAmbientLight);
    MFnLight light(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(light.type() == MFn::kLight);
    return 0;
}
