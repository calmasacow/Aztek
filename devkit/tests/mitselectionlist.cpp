// MItSelectionList: the class name, an empty list, filtering and the item queries.

#include <maya/MItSelectionList.h>
#include <maya/MSelectionList.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItSelectionList::className()) == "MItSelectionList");

    MSelectionList list;
    MStatus status = MS::kFailure;
    MItSelectionList it(list, MFn::kInvalid, &status);
    CHECK(status == MS::kSuccess);
    CHECK(it.isDone());
    CHECK(!it.hasComponents());
    CHECK(it.itemType() == MItSelectionList::kUnknownItem);
    CHECK(it.next() == MS::kSuccess);
    CHECK(it.isDone());
    CHECK(it.reset() == MS::kSuccess);
    CHECK(it.isDone());
    CHECK(it.setFilter(MFn::kMesh) == MS::kSuccess);
    CHECK(it.isDone());

    MObject node;
    CHECK(it.getDependNode(node) == MS::kInvalidParameter);
    MStringArray strings;
    CHECK(it.getStrings(strings) == MS::kInvalidParameter);
    return 0;
}
