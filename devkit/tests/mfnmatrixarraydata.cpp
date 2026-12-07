// MFnMatrixArrayData: creation, indexing, copying and replacement of matrix arrays.

#include <maya/MFnMatrixArrayData.h>
#include <maya/MMatrixArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnMatrixArrayData::className()) == "MFnMatrixArrayData");
    MFnMatrixArrayData maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(&status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(maker.type() == MFn::kMatrixArrayData);
    CHECK(maker.length() == 0);

    MMatrix first;
    first.setToIdentity();
    first[0][3] = 2.0;
    MMatrix second;
    second[1][3] = 3.0;
    MMatrixArray values;
    values.append(first);
    values.append(second);
    CHECK(maker.set(values) == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker[0][0][3] == 2.0 && maker[0][1][3] == 3.0);

    MMatrix replacement;
    replacement[2][3] = 9.0;
    CHECK(maker.set(replacement, 1) == MS::kSuccess);
    CHECK(maker[1][2][3] == 9.0);
    CHECK(maker.set(replacement, 5) == MS::kInvalidParameter);

    MMatrixArray read;
    CHECK(maker.copyTo(read) == MS::kSuccess);
    CHECK(read.length() == 2 && read[1][2][3] == 9.0);

    MFnMatrixArrayData fromObject(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.length(&status) == 2 && status == MS::kSuccess);
    CHECK(fromObject.array(&status).length() == 2 && status == MS::kSuccess);
    return 0;
}
