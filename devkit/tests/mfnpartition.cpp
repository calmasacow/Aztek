#include <maya/MFnPartition.h>
#include <maya/MFnNumericData.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MFnPartition partition;
    MStatus status;
    MObject object = partition.create(false, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!object.isNull());
    CHECK(partition.type() == MFn::kPartition);
    CHECK(!partition.isRenderPartition(&status));
    CHECK(status == MS::kSuccess);

    MFnNumericData data;
    MObject first = data.create(MFnNumericData::kFloat, &status);
    CHECK(status == MS::kSuccess);
    MObject second = data.create(MFnNumericData::kFloat, &status);
    CHECK(status == MS::kSuccess);

    CHECK(partition.addMember(first) == MS::kSuccess);
    CHECK(partition.addMember(first) == MS::kFailure);
    CHECK(partition.addMember(second) == MS::kSuccess);
    CHECK(partition.removeMember(first) == MS::kSuccess);
    CHECK(partition.removeMember(first) == MS::kFailure);
    CHECK(partition.addMember(MObject()) == MS::kInvalidParameter);
    CHECK(partition.removeMember(MObject()) == MS::kInvalidParameter);

    MFnPartition render;
    MObject renderObject = render.create(true, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!renderObject.isNull());
    CHECK(render.isRenderPartition(&status));
    CHECK(status == MS::kSuccess);

    MFnPartition empty;
    CHECK(!empty.isRenderPartition(&status));
    CHECK(status == MS::kInvalidParameter);
    CHECK(MFnPartition::kNone == 0);
    CHECK(MFnPartition::kVerticesOnly == 1);
    CHECK(MFnPartition::kEdgesOnly == 2);
    CHECK(MFnPartition::kFacetsOnly == 3);
    CHECK(MFnPartition::kEditPointsOnly == 4);
    CHECK(MFnPartition::kRenderableOnly == 5);
    return 0;
}
