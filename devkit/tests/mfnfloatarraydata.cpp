// MFnFloatArrayData: creation, length, indexing and element updates.

#include <maya/MFnFloatArrayData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnFloatArrayData::className()) == "MFnFloatArrayData");

    MFloatArray values;
    values.append(1.5f);
    values.append(2.5f);
    values.append(3.5f);

    MFnFloatArrayData fn;
    MStatus status;
    MObject data = fn.create(values, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fn.length(&status) == 3);
    CHECK(status == MS::kSuccess);
    CHECK(fn[0] == 1.5f);
    CHECK(fn[2] == 3.5f);
    CHECK(fn[9] == 0.0f);

    CHECK(fn.set(9.5f, 1) == MS::kSuccess);
    CHECK(fn[1] == 9.5f);
    CHECK(fn.set(9.5f, 7) == MS::kInvalidParameter);

    MFloatArray copied;
    CHECK(fn.copyTo(copied) == MS::kSuccess);
    CHECK(copied.length() == 3);
    CHECK(copied[1] == 9.5f);

    MFnFloatArrayData fromObject(data, &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.length() == 3);
    CHECK(fromObject[2] == 3.5f);
    return 0;
}
