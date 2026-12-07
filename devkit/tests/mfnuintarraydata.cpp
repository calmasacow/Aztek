// MFnUintArrayData: creation, indexing, copying and replacement.

#include <maya/MFnUintArrayData.h>
#include <maya/MUintArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnUintArrayData::className()) == "MFnUintArrayData");
    MFnUintArrayData maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(&status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(maker.type() == MFn::kUintArrayData);
    CHECK(maker.length() == 0);

    MUintArray values;
    values.append(4u);
    values.append(4000000000u);
    CHECK(maker.set(values) == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker[0] == 4u && maker[1] == 4000000000u);
    CHECK(maker.set(7u, 0) == MS::kSuccess);
    CHECK(maker[0] == 7u);
    CHECK(maker.set(1u, 9) == MS::kInvalidParameter);
    maker[0] = 12u;
    CHECK(maker[0] == 12u);

    MUintArray read;
    CHECK(maker.copyTo(read) == MS::kSuccess);
    CHECK(read.length() == 2 && read[0] == 12u && read[1] == 4000000000u);

    MUintArray replacement;
    replacement.append(1u);
    replacement.append(2u);
    replacement.append(3u);
    MObject second = maker.create(replacement, &status);
    CHECK(status == MS::kSuccess && !second.isNull());
    CHECK(maker.array(&status).length() == 3 && status == MS::kSuccess);

    MFnUintArrayData fromObject(maker.object(), &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.length(&status) == 3 && status == MS::kSuccess);
    CHECK(fromObject[2] == 3u);

    MFnUintArrayData wrong;
    MObject notData = MObject::kNullObj;
    MFnUintArrayData invalid(notData, &status);
    CHECK(status == MS::kInvalidParameter);
    CHECK(invalid.length(&status) == 0 && status == MS::kInvalidParameter);
    return 0;
}
