// MFnComponentListData: creating a component list, adding, finding and removing components.

#include <maya/MFnComponentListData.h>
#include <maya/MFnSingleIndexedComponent.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnComponentListData::className()) == "MFnComponentListData");
    MFnComponentListData maker;
    MStatus status = MS::kFailure;
    MObject data = maker.create(&status);
    CHECK(status == MS::kSuccess && !data.isNull());
    CHECK(data.apiType() == MFn::kComponentListData);
    CHECK(data.hasFn(MFn::kData));
    CHECK(maker.type() == MFn::kComponentListData);
    CHECK(maker.length(&status) == 0 && status == MS::kSuccess);

    MFnSingleIndexedComponent components;
    MObject first = components.create(MFn::kMeshVertComponent);
    MFnSingleIndexedComponent otherMaker;
    MObject second = otherMaker.create(MFn::kMeshVertComponent);
    CHECK(maker.add(first) == MS::kSuccess);
    CHECK(maker.add(second) == MS::kSuccess);
    CHECK(maker.length() == 2);
    CHECK(maker.has(first, &status) && status == MS::kSuccess);
    CHECK(maker[0] == first);
    CHECK(maker[9].isNull());
    CHECK(maker.remove(first) == MS::kSuccess);
    CHECK(maker.length() == 1);
    CHECK(!maker.has(first));
    CHECK(maker.remove(0u) == MS::kSuccess);
    CHECK(maker.length() == 0);
    CHECK(maker.remove(0u) == MS::kFailure);
    CHECK(maker.add(first) == MS::kSuccess);
    CHECK(maker.clear() == MS::kSuccess);
    CHECK(maker.length() == 0);
    MObject nullObject;
    CHECK(maker.add(nullObject) == MS::kFailure);

    MFnComponentListData empty;
    CHECK(empty.length(&status) == 0 && status == MS::kInvalidParameter);
    CHECK(empty.clear() == MS::kFailure);
    return 0;
}
