// MFnSubdData: creation, the data type, the object conversions and the base geometry data surface.

#include <maya/MFnGeometryData.h>
#include <maya/MFnSubdData.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnSubdData::className()) == "MFnSubdData");

    MFnSubdData maker;
    MStatus status = MS::kFailure;
    MObject data = maker.create(&status);
    CHECK(status == MS::kSuccess);
    CHECK(!data.isNull());
    CHECK(data.apiType() == MFn::kSubdivData);
    CHECK(std::string(data.apiTypeStr()) == "kSubdivData");
    CHECK(data.hasFn(MFn::kSubdivData));
    CHECK(data.hasFn(MFn::kData));
    CHECK(data.hasFn(MFn::kGeometryData));
    CHECK(maker.type() == MFn::kSubdivData);

    MStatus fromStatus = MS::kFailure;
    MFnSubdData from(data, &fromStatus);
    CHECK(fromStatus == MS::kSuccess);
    CHECK(from.type() == MFn::kSubdivData);
    CHECK(from.object() == data);

    MObject mutableData = data;
    MStatus mutableStatus = MS::kFailure;
    MFnSubdData fromMutable(mutableData, &mutableStatus);
    CHECK(mutableStatus == MS::kSuccess);
    CHECK(fromMutable.type() == MFn::kSubdivData);

    MStatus geometryStatus = MS::kFailure;
    MFnGeometryData geometry(data, &geometryStatus);
    CHECK(geometryStatus == MS::kSuccess);
    CHECK(geometry.isIdentity(&geometryStatus));
    CHECK(geometryStatus == MS::kSuccess);

    MStatus badStatus = MS::kSuccess;
    MFnSubdData bad(MObject(), &badStatus);
    CHECK(badStatus == MS::kInvalidParameter);

    MStatus secondStatus = MS::kFailure;
    MObject second = maker.create(&secondStatus);
    CHECK(secondStatus == MS::kSuccess);
    CHECK(!second.isNull());
    CHECK(second != data);
    return 0;
}
