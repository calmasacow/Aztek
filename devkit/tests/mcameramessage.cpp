#include <maya/MCameraMessage.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onBegin(MObject&, void*) {}
void onEnd(MObject&, void*) {}
}

int main() {
    CHECK(std::string(MCameraMessage::className()) == "MCameraMessage");

    MObject camera;
    MStatus status;
    MCallbackId begin = MCameraMessage::addBeginManipulationCallback(camera, onBegin, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(begin != 0);

    MCallbackId end = MCameraMessage::addEndManipulationCallback(camera, onEnd, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(end != 0);
    CHECK(end != begin);

    CHECK(MMessage::removeCallback(begin) == MS::kSuccess);
    CHECK(MMessage::removeCallback(end) == MS::kSuccess);

    MStatus missing;
    CHECK(MCameraMessage::addBeginManipulationCallback(camera, 0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
