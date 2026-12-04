#include <maya/MPolyMessage.h>
#include <maya/MObject.h>
#include <maya/MString.h>
#include <maya/MUintArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onComponents(MUintArray[], unsigned int, void*) {}
void onTopology(MObject&, void*) {}
void onUV(MObject&, const MString&, MPolyMessage::MessageType, void*) {}
void onColor(MObject&, const MString&, MPolyMessage::ColorSetMessageType, void*) {}
}

int main() {
    CHECK(std::string(MPolyMessage::className()) == "MPolyMessage");
    CHECK(MPolyMessage::kVertexIndex == 0);
    CHECK(MPolyMessage::kEdgeIndex == 1);
    CHECK(MPolyMessage::kFaceIndex == 2);
    CHECK(MPolyMessage::kLastErrorIndex == 3);
    CHECK(MPolyMessage::kUVSetAdded == 0);
    CHECK(MPolyMessage::kUVSetDeleted == 1);
    CHECK(MPolyMessage::kCurrentUVSetChanged == 2);
    CHECK(MPolyMessage::kColorSetAdded == 0);
    CHECK(MPolyMessage::kColorSetDeleted == 1);
    CHECK(MPolyMessage::kCurrentColorSetChanged == 2);
    CHECK(MPolyMessage::deletedId() == 0xffffffffu);

    MObject node;
    bool want[MPolyMessage::kLastErrorIndex] = { true, false, true };
    MStatus status;
    MCallbackId ids[4];
    ids[0] = MPolyMessage::addPolyComponentIdChangedCallback(node, want, 3, onComponents, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[1] = MPolyMessage::addPolyTopologyChangedCallback(node, onTopology, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[2] = MPolyMessage::addUVSetChangedCallback(node, onUV, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[3] = MPolyMessage::addColorSetChangedCallback(node, onColor, 0, &status);
    CHECK(status == MS::kSuccess);

    for (int i = 0; i < 4; ++i) {
        CHECK(ids[i] != 0);
        for (int j = 0; j < i; ++j) CHECK(ids[i] != ids[j]);
        CHECK(MMessage::removeCallback(ids[i]) == MS::kSuccess);
    }

    MStatus missing;
    CHECK(MPolyMessage::addPolyTopologyChangedCallback(node, 0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
