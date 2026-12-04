#include <maya/MItDependencyNodes.h>
#include <maya/MIteratorType.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItDependencyNodes::className()) == "MItDependencyNodes");

    MStatus status;
    MIteratorType info(&status);
    CHECK(status == MS::kSuccess);
    CHECK(info.getFilterType(&status) == MFn::kInvalid);
    CHECK(status == MS::kSuccess);
    CHECK(info.getObjectType(&status) == MIteratorType::kMObject);
    CHECK(status == MS::kSuccess);
    CHECK(!info.filterListEnabled());

    info.setFilterType(MFn::kTransform, &status);
    CHECK(status == MS::kSuccess);
    CHECK(info.getFilterType(&status) == MFn::kTransform);
    CHECK(info.getObjectType(&status) == MIteratorType::kMObject);

    MIntArray filters;
    filters.append((int)MFn::kMesh);
    filters.append((int)MFn::kTransform);
    info.setFilterList(filters, &status);
    CHECK(status == MS::kSuccess);
    CHECK(info.filterListEnabled());
    MIntArray read;
    CHECK(info.getFilterList(read) == MS::kSuccess);
    CHECK(read.length() == 2);
    CHECK(read[0] == (int)MFn::kMesh);
    CHECK(read[1] == (int)MFn::kTransform);

    info.setObjectType(MIteratorType::kMPlugObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(info.getObjectType(&status) == MIteratorType::kMPlugObject);
    info.setObjectType((MIteratorType::objFilterType)99, &status);
    CHECK(status == MS::kInvalidParameter);

    MIteratorType copy(info, &status);
    CHECK(status == MS::kSuccess);
    CHECK(copy.filterListEnabled());
    CHECK(copy.getObjectType(&status) == MIteratorType::kMPlugObject);

    MItDependencyNodes empty(MFn::kInvalid, &status);
    CHECK(status == MS::kSuccess);
    CHECK(empty.isDone(&status));
    CHECK(status == MS::kSuccess);
    CHECK(empty.thisNode(&status).isNull());
    CHECK(status == MS::kFailure);
    CHECK(empty.item(&status).isNull());
    CHECK(empty.next() == MS::kSuccess);
    CHECK(empty.isDone());
    CHECK(empty.reset() == MS::kSuccess);
    CHECK(empty.isDone());
    CHECK(empty.reset(info) == MS::kSuccess);
    CHECK(empty.isDone());
    return 0;
}
