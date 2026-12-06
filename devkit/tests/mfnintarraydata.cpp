// MFnIntArrayData: creation, indexing, copying and replacement.

#include <maya/MFnIntArrayData.h>
#include <maya/MIntArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnIntArrayData::className()) == "MFnIntArrayData");
    MFnIntArrayData maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(&status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(maker.type() == MFn::kIntArrayData);
    MIntArray values;
    values.append(4);
    values.append(9);
    CHECK(maker.set(values) == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker[0] == 4 && maker[1] == 9);
    int& first = maker[0];
    CHECK(first == 4);
    MIntArray read;
    CHECK(maker.copyTo(read) == MS::kSuccess);
    CHECK(read.length() == 2 && read[1] == 9);
    MFnIntArrayData fromObject(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.array().length() == 2);
    return 0;
}
