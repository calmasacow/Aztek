// MPxGeometryData: the geometry-value base, its default hooks and its matrix state.

#include <maya/MIntArray.h>
#include <maya/MMatrix.h>
#include <maya/MObjectArray.h>
#include <maya/MPxGeometryData.h>
#include <maya/MPxGeometryIterator.h>
#include <maya/MString.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

class TestGeometryData : public MPxGeometryData {
public:
    void copy(const MPxData&) override { copied = true; }
    MTypeId typeId() const override { return MTypeId(0x58000001u); }
    MString name() const override { return MString("testGeometry"); }
    bool copied = false;
};

}  // namespace

int main() {
    CHECK(std::string(MPxGeometryData::className()) == "MPxGeometryData");
    CHECK(MPxData::kGeometryData == 1);
    TestGeometryData data;
    CHECK(std::string(data.name().asChar()) == "testGeometry");
    CHECK(data.typeId().id() == 0x58000001u);

    MObjectArray components;
    MObject component;
    CHECK(data.iterator(components, component, true) == 0);
    CHECK(data.iterator(components, component, true, true) == 0);
    CHECK(!data.updateCompleteVertexGroup(component));
    CHECK(!data.deleteComponent(components));
    MIntArray groupIds;
    MObjectArray groupComponents;
    CHECK(!data.deleteComponentsFromGroups(components, groupIds, groupComponents));
    CHECK(!data.smartCopy(&data));

    MMatrix identity = data.matrix();
    CHECK(identity.isEquivalent(MMatrix()));
    MMatrix read;
    CHECK(!data.matrix(read));

    MMatrix transform;
    transform[0][3] = 5.0;
    transform[2][3] = -2.0;
    data.setMatrix(transform);
    CHECK(data.matrix()[0][3] == 5.0);
    CHECK(data.matrix(read));
    CHECK(read.isEquivalent(transform));

    data.copy(data);
    CHECK(data.copied);
    return 0;
}
