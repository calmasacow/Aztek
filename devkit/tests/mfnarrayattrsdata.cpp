// MFnArrayAttrsData: creation, listing and the typed array accessors.

#include <maya/MFnArrayAttrsData.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnArrayAttrsData::className()) == "MFnArrayAttrsData");
    MFnArrayAttrsData maker;
    MStatus status = MS::kFailure;
    MObject data = maker.create(&status);
    CHECK(status == MS::kSuccess && !data.isNull());
    CHECK(data.apiType() == MFn::kDynArrayAttrsData);
    CHECK(data.hasFn(MFn::kData));
    CHECK(maker.type() == MFn::kDynArrayAttrsData);
    CHECK(maker.count() == 0);
    CHECK(maker.list(&status).length() == 0 && status == MS::kSuccess);

    MFnArrayAttrsData::Type type = MFnArrayAttrsData::kInvalid;
    CHECK(!maker.checkArrayExist("vectors", type, &status));
    CHECK(status == MS::kSuccess);
    CHECK(type == MFnArrayAttrsData::kInvalid);

    MVectorArray vectors = maker.vectorArray("vectors", &status);
    CHECK(status == MS::kSuccess && vectors.length() == 0);
    CHECK(maker.count() == 1);
    CHECK(maker.checkArrayExist("vectors", type, &status) && type == MFnArrayAttrsData::kVectorArray);
    MDoubleArray doubles = maker.doubleArray("doubles", &status);
    CHECK(status == MS::kSuccess && doubles.length() == 0);
    MIntArray ints = maker.intArray("ints", &status);
    CHECK(status == MS::kSuccess && ints.length() == 0);
    MStringArray strings = maker.stringArray("strings", &status);
    CHECK(status == MS::kSuccess && strings.length() == 0);
    CHECK(maker.count() == 4);
    CHECK(maker.list(&status).length() == 4 && status == MS::kSuccess);
    CHECK(maker.getVectorData("vectors", &status).length() == 0 && status == MS::kSuccess);
    CHECK(maker.getDoubleData("doubles", &status).length() == 0 && status == MS::kSuccess);
    CHECK(maker.getIntData("ints", &status).length() == 0 && status == MS::kSuccess);
    CHECK(maker.getStringData("strings", &status).length() == 0 && status == MS::kSuccess);

    MFnArrayAttrsData empty;
    CHECK(empty.count() == 0);
    CHECK(!empty.checkArrayExist("none", type, &status));
    CHECK(status == MS::kInvalidParameter);
    CHECK(empty.clear() == MS::kFailure);

    MFnArrayAttrsData attached(data, &status);
    CHECK(status == MS::kSuccess);
    CHECK(attached.clear() == MS::kSuccess);
    CHECK(attached.count() == 0);
    return 0;
}
