// MFnFloatVectorArrayData: creation, indexing, copying and replacement of float vector arrays.

#include <maya/MFloatVectorArray.h>
#include <maya/MFnFloatVectorArrayData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnFloatVectorArrayData::className()) == "MFnFloatVectorArrayData");
    MFnFloatVectorArrayData maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(&status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(maker.type() == MFn::kFloatVectorArrayData);
    CHECK(maker.length() == 0);

    MFloatVectorArray values;
    values.append(MFloatVector(1.0f, 2.0f, 3.0f));
    values.append(MFloatVector(-4.0f, 5.5f, 6.25f));
    CHECK(maker.set(values) == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker[0].x == 1.0f && maker[0].z == 3.0f);
    CHECK(maker[1].y == 5.5f && maker[1].z == 6.25f);

    MFloatVector element(7.0f, 8.0f, 9.0f);
    CHECK(maker.set(element, 0) == MS::kSuccess);
    CHECK(maker[0].x == 7.0f && maker[0].y == 8.0f);
    CHECK(maker.set(element, 3) == MS::kInvalidParameter);

    MFloatVectorArray read;
    CHECK(maker.copyTo(read) == MS::kSuccess);
    CHECK(read.length() == 2 && read[0].z == 9.0f);

    MFloatVectorArray replacement;
    replacement.append(MFloatVector(0.5f, 0.25f, 0.125f));
    MObject second = maker.create(replacement, &status);
    CHECK(status == MS::kSuccess && !second.isNull());
    CHECK(maker.array(&status).length() == 1 && status == MS::kSuccess);

    MFnFloatVectorArrayData fromObject(maker.object(), &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.length(&status) == 1 && status == MS::kSuccess);
    CHECK(fromObject[0].z == 0.125f);
    return 0;
}
