// MSelectionList: the additional list editing and query entry points.

#include <maya/MSelectionList.h>
#include <maya/MDagPath.h>
#include <maya/MPlug.h>
#include <maya/MUuid.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MSelectionList::className()) == "MSelectionList");

    MSelectionList list;
    list.azAdd("pCube1", MObject());
    list.azAdd("pCube2", MObject());
    CHECK(list.length() == 2);

    MSelectionList other;
    other.azAdd("pCube2", MObject());
    other.azAdd("pCube3", MObject());
    CHECK(list.intersect(other) == MS::kSuccess);
    CHECK(list.length() == 1);
    CHECK(list.azItems()[0] == "pCube2");

    CHECK(list.replace(5, MObject()) == MS::kInvalidParameter);
    CHECK(list.replace(0, MPlug()) == MS::kInvalidParameter);
    CHECK(list.add(MUuid()) == MS::kInvalidParameter);

    MPlug plug;
    CHECK(!list.hasItem(plug));
    MDagPath path;
    MObject component;
    CHECK(!list.hasItemPartly(path, component));
    CHECK(list.merge(path, component) == MS::kInvalidParameter);

    MStatus status = MS::kFailure;
    CHECK(list.length(&status) == 1);
    CHECK(status == MS::kSuccess);
    CHECK(list.getPlug(9, plug) == MS::kInvalidParameter);
    CHECK(list.getPlug(9, true, plug) == MS::kInvalidParameter);
    return 0;
}
