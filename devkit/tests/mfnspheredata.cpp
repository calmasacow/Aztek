// MFnSphereData: creation, the sphere type, the radius and the object conversions.

#include <maya/MFnData.h>
#include <maya/MFnSphereData.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnSphereData::className()) == "MFnSphereData");

    MFnSphereData maker;
    MStatus status = MS::kFailure;
    MObject data = maker.create(2.5, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!data.isNull());
    CHECK(data.apiType() == MFn::kSphereData);
    CHECK(std::string(data.apiTypeStr()) == "kSphereData");
    CHECK(data.hasFn(MFn::kSphereData));
    CHECK(data.hasFn(MFn::kData));
    CHECK(maker.type() == MFn::kSphereData);

    MStatus radiusStatus = MS::kFailure;
    CHECK(maker.radius(&radiusStatus) == 2.5);
    CHECK(radiusStatus == MS::kSuccess);
    CHECK(maker.setRadius(4.0) == MS::kSuccess);
    CHECK(maker.radius() == 4.0);

    MStatus fromStatus = MS::kFailure;
    MFnSphereData fromData(data, &fromStatus);
    CHECK(fromStatus == MS::kSuccess);
    CHECK(fromData.type() == MFn::kSphereData);
    CHECK(fromData.radius() == 4.0);

    MObject mutableData = data;
    MStatus mutableStatus = MS::kFailure;
    MFnSphereData fromMutable(mutableData, &mutableStatus);
    CHECK(mutableStatus == MS::kSuccess);
    CHECK(fromMutable.radius() == 4.0);

    MStatus defaultStatus = MS::kFailure;
    MObject defaultData = maker.create(1.0, &defaultStatus);
    CHECK(defaultStatus == MS::kSuccess);
    MFnSphereData defaultSphere(defaultData);
    CHECK(defaultSphere.radius() == 1.0);

    MStatus badStatus = MS::kSuccess;
    MFnSphereData bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);
    CHECK(bad.radius() == 0.0);
    CHECK(bad.setRadius(1.0) == MS::kInvalidParameter);
    return 0;
}
