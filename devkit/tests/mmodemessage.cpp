#include <maya/MModelMessage.h>
#include <maya/MObject.h>
#include <maya/MObjectArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onBasic(void*) {}
void onNodes(MObject&, void*) {}
void onPairs(MObjectArray&, MObjectArray&, void*) {}
}

int main() {
    CHECK(std::string(MModelMessage::className()) == "MModelMessage");
    CHECK(MModelMessage::kActiveListModified == 0);

    MStatus status;
    MObject node;
    MCallbackId ids[6];
    ids[0] = MModelMessage::addCallback(MModelMessage::kActiveListModified, onBasic, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[1] = MModelMessage::addBeforeDuplicateCallback(onBasic, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[2] = MModelMessage::addPostDuplicateNodeListCallback(onPairs, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[3] = MModelMessage::addAfterDuplicateCallback(onBasic, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[4] = MModelMessage::addNodeAddedToModelCallback(node, onNodes, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[5] = MModelMessage::addNodeRemovedFromModelCallback(node, onNodes, 0, &status);
    CHECK(status == MS::kSuccess);

    for (int i = 0; i < 6; ++i) {
        CHECK(ids[i] != 0);
        for (int j = 0; j < i; ++j) CHECK(ids[i] != ids[j]);
        CHECK(MMessage::removeCallback(ids[i]) == MS::kSuccess);
    }

    MStatus missing;
    CHECK(MModelMessage::addCallback(MModelMessage::kActiveListModified, 0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
