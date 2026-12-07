// MFnSet: creating sets, adding and removing members, combining them, restrictions and annotations.

#include <maya/MFnSet.h>
#include <maya/MFnMeshData.h>
#include <maya/MSelectionList.h>
#include <maya/MObjectArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnSet::className()) == "MFnSet");

    MFnMeshData meshData;
    MObject first = meshData.create();
    MObject second = meshData.create();
    MObject third = meshData.create();
    CHECK(!first.isNull() && !second.isNull() && !third.isNull());

    MFnSet set;
    MSelectionList empty;
    MObject made = set.create(empty, MFnSet::kNone);
    CHECK(!made.isNull());
    CHECK(set.type() == MFn::kSet);
    CHECK(set.restriction() == MFnSet::kNone);
    CHECK(!set.hasRestrictions());
    CHECK(std::string(set.annotation().asChar()) == "");
    CHECK(set.setAnnotation("first note") == MS::kSuccess);
    CHECK(std::string(set.annotation().asChar()) == "first note");

    MSelectionList members;
    CHECK(set.getMembers(members, true) == MS::kSuccess);
    CHECK(members.length() == 0);

    CHECK(set.addMember(first) == MS::kSuccess);
    CHECK(set.isMember(first));
    CHECK(!set.isMember(second));
    CHECK(set.addMember(first) == MS::kSuccess);
    CHECK(set.getMembers(members, true) == MS::kSuccess);
    CHECK(members.length() == 1);

    CHECK(set.addMember(second) == MS::kSuccess);
    CHECK(set.getMembers(members, false) == MS::kSuccess);
    CHECK(members.length() == 2);

    MFnSet other;
    other.create(empty, MFnSet::kEdgesOnly);
    CHECK(!other.intersectsWith(made));
    CHECK(other.addMember(second) == MS::kSuccess);
    CHECK(set.intersectsWith(other.object()));

    MSelectionList combined;
    CHECK(set.getUnion(made, combined) == MS::kSuccess);
    CHECK(combined.length() == 2);
    MObjectArray sets;
    CHECK(sets.append(other.object()) == MS::kSuccess);
    CHECK(set.getUnion(sets, combined) == MS::kSuccess);
    CHECK(combined.length() == 2);
    CHECK(set.getIntersection(other.object(), combined) == MS::kSuccess);
    CHECK(combined.length() == 1);
    CHECK(set.getIntersection(sets, combined) == MS::kSuccess);
    CHECK(combined.length() == 1);

    CHECK(set.removeMember(first) == MS::kSuccess);
    CHECK(!set.isMember(first));
    CHECK(set.isMember(second));
    CHECK(set.getMembers(members, true) == MS::kSuccess);
    CHECK(members.length() == 1);

    MSelectionList extra;
    extra.azAdd("synthetic.one", MObject());
    extra.azAdd("synthetic.two", MObject());
    CHECK(set.addMembers(extra) == MS::kSuccess);
    CHECK(set.getMembers(members, true) == MS::kSuccess);
    CHECK(members.length() == 3);
    CHECK(set.removeMembers(extra) == MS::kSuccess);
    CHECK(set.getMembers(members, true) == MS::kSuccess);
    CHECK(members.length() == 1);

    CHECK(set.clear() == MS::kSuccess);
    CHECK(set.getMembers(members, true) == MS::kSuccess);
    CHECK(members.length() == 0);

    MFnSet restricted;
    restricted.create(empty, MFnSet::kVerticesOnly);
    CHECK(restricted.restriction() == MFnSet::kVerticesOnly);
    CHECK(restricted.hasRestrictions());

    MStatus status = MS::kSuccess;
    MDagPath noPath;
    CHECK(set.addMember(noPath, MObject()) == MS::kInvalidParameter);
    MPlug noPlug;
    CHECK(set.addMember(noPlug) == MS::kInvalidParameter);

    MFnSet invalid;
    invalid.create(empty);
    CHECK(!invalid.isMember(MObject(), &status));
    CHECK(status == MS::kInvalidParameter);
    return 0;
}
