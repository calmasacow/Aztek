// MFnUInt64ArrayData: creation, indexing, copying and replacement without losing 64-bit values.

#include <maya/MFnUInt64ArrayData.h>
#include <maya/MUint64Array.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnUInt64ArrayData::className()) == "MFnUInt64ArrayData");
    MFnUInt64ArrayData maker;
    MStatus status = MS::kFailure;
    MObject object = maker.create(&status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(maker.type() == MFn::kUInt64ArrayData);
    CHECK(maker.length() == 0);

    MUint64Array values;
    values.append(1ull);
    values.append(0xfedcba9876543210ull);
    CHECK(maker.set(values) == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker[0] == 1ull && maker[1] == 0xfedcba9876543210ull);
    CHECK(maker.set(0x8000000000000000ull, 0) == MS::kSuccess);
    CHECK(maker[0] == 0x8000000000000000ull);
    CHECK(maker.set(1ull, 8) == MS::kInvalidParameter);
    maker[0] = 5ull;
    CHECK(maker[0] == 5ull);

    MUint64Array read;
    CHECK(maker.copyTo(read) == MS::kSuccess);
    CHECK(read.length() == 2 && read[0] == 5ull && read[1] == 0xfedcba9876543210ull);

    MUint64Array replacement;
    replacement.append(7ull);
    MObject second = maker.create(replacement, &status);
    CHECK(status == MS::kSuccess && !second.isNull());
    CHECK(maker.array(&status).length() == 1 && status == MS::kSuccess);

    MFnUInt64ArrayData fromObject(maker.object(), &status);
    CHECK(status == MS::kSuccess);
    CHECK(fromObject.length(&status) == 1 && status == MS::kSuccess);
    CHECK(fromObject[0] == 7ull);
    return 0;
}
