// MFnDirectionalLight: creation, type, shadow angle and light-position use.

#include <maya/MDagPath.h>
#include <maya/MFnDirectionalLight.h>
#include <maya/MFnNonExtendedLight.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
static bool near(float a, float b) { return std::fabs(a - b) < 1.0e-6f; }

int main() {
    CHECK(std::string(MFnDirectionalLight::className()) == "MFnDirectionalLight");
    MFnDirectionalLight empty;
    CHECK(empty.type() == MFn::kDirectionalLight);

    MStatus status = MS::kFailure;
    MObject object = empty.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kDirectionalLight);

    CHECK(near(empty.shadowAngle(&status), 0.0f) && status == MS::kSuccess);
    CHECK(empty.setShadowAngle(0.35f) == MS::kSuccess);
    CHECK(near(empty.shadowAngle(), 0.35f));
    CHECK(!empty.useLightPosition(&status) && status == MS::kSuccess);
    CHECK(empty.setUseLightPosition(true) == MS::kSuccess);
    CHECK(empty.useLightPosition());

    MFnDirectionalLight parented;
    MObject child = parented.create(MObject::kNullObj, true, false, &status);
    CHECK(status == MS::kSuccess && child.apiType() == MFn::kDirectionalLight);
    MObject shortChild = parented.create(MObject::kNullObj, true, &status);
    CHECK(status == MS::kSuccess && shortChild.apiType() == MFn::kDirectionalLight);

    MFnDirectionalLight copy(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(near(copy.shadowAngle(), 0.35f));
    const MObject constObject = object;
    MFnDirectionalLight constCopy(constObject, &status);
    CHECK(status == MS::kSuccess);
    MDagPath path;
    MFnDirectionalLight pathCopy(path, &status);
    CHECK(status == MS::kInvalidParameter);

    MFnNonExtendedLight base(object, &status);
    CHECK(base.type() == MFn::kNonExtendedLight);
    MFnDirectionalLight wrong(MObject(), &status);
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
