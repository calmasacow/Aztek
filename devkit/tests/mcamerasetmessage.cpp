#include <maya/MCameraSetMessage.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onLayer(MObject&, unsigned int, bool, void*) {}
void onCamera(MObject&, unsigned int, MObject&, MObject&, void*) {}
}

int main() {
    CHECK(std::string(MCameraSetMessage::className()) == "MCameraSetMessage");

    MStatus status;
    MCallbackId layer = MCameraSetMessage::addCameraLayerCallback(onLayer, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(layer != 0);

    MCallbackId camera = MCameraSetMessage::addCameraChangedCallback(onCamera, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(camera != 0);
    CHECK(camera != layer);

    CHECK(MMessage::removeCallback(layer) == MS::kSuccess);
    CHECK(MMessage::removeCallback(camera) == MS::kSuccess);

    MStatus missing;
    CHECK(MCameraSetMessage::addCameraLayerCallback(0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
