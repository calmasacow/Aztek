#include <maya/MContainerMessage.h>
#include <maya/MObject.h>
#include <maya/MString.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onPublish(MObject&, const MString&, bool, void*) {}
void onBound(MObject&, const MString&, bool, void*) {}
}

int main() {
    CHECK(std::string(MContainerMessage::className()) == "MContainerMessage");

    MStatus status;
    MCallbackId publish = MContainerMessage::addPublishAttrCallback(onPublish, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(publish != 0);

    MCallbackId bound = MContainerMessage::addBoundAttrCallback(onBound, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(bound != 0);
    CHECK(bound != publish);

    CHECK(MMessage::removeCallback(publish) == MS::kSuccess);
    CHECK(MMessage::removeCallback(bound) == MS::kSuccess);

    MStatus missing;
    CHECK(MContainerMessage::addPublishAttrCallback(0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
