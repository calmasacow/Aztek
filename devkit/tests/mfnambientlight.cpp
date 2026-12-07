// MFnAmbientLight: creation, type, shade, soft shadows and shadow radius.

#include <maya/MDagPath.h>
#include <maya/MFnAmbientLight.h>
#include <maya/MFnLight.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)
static bool near(float a, float b) { return std::fabs(a - b) < 1.0e-6f; }

int main() {
    CHECK(std::string(MFnAmbientLight::className()) == "MFnAmbientLight");
    MFnAmbientLight empty;
    CHECK(empty.type() == MFn::kAmbientLight);

    MStatus status = MS::kFailure;
    MObject object = empty.create(true, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kAmbientLight);

    CHECK(near(empty.ambientShade(&status), 0.45f) && status == MS::kSuccess);
    CHECK(empty.setAmbientShade(0.8f) == MS::kSuccess);
    CHECK(near(empty.ambientShade(), 0.8f));
    CHECK(!empty.castSoftShadows(&status) && status == MS::kSuccess);
    CHECK(empty.setCastSoftShadows(true) == MS::kSuccess);
    CHECK(empty.castSoftShadows());
    CHECK(near(empty.shadowRadius(&status), 1.0f) && status == MS::kSuccess);
    CHECK(empty.setShadowRadius(2.5f) == MS::kSuccess);
    CHECK(near(empty.shadowRadius(), 2.5f));

    MFnAmbientLight parented;
    MObject child = parented.create(MObject::kNullObj, true, false, &status);
    CHECK(status == MS::kSuccess && child.apiType() == MFn::kAmbientLight);
    MObject shortChild = parented.create(MObject::kNullObj, true, &status);
    CHECK(status == MS::kSuccess && shortChild.apiType() == MFn::kAmbientLight);

    MFnAmbientLight copy(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(near(copy.ambientShade(), 0.8f));
    const MObject constObject = object;
    MFnAmbientLight constCopy(constObject, &status);
    CHECK(status == MS::kSuccess);
    MDagPath path;
    MFnAmbientLight pathCopy(path, &status);
    CHECK(status == MS::kInvalidParameter);

    MFnLight light(object, &status);
    CHECK(light.type() == MFn::kLight);
    MFnAmbientLight wrong(MObject(), &status);
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
