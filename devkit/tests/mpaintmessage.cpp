// MPaintMessage: registering and removing a vertex colour callback.

#include <maya/MPaintMessage.h>
#include <maya/MDagPath.h>
#include <maya/MObject.h>
#include <maya/MPlug.h>
#include <maya/MColorArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static int calls = 0;
static void vertexColours(MDagPath&, MObject&, MPlug&, MColorArray&, void* data) {
    *static_cast<int*>(data) += 1;
}

int main() {
    CHECK(std::string(MPaintMessage::className()) == "MPaintMessage");
    MStatus status = MS::kFailure;
    MCallbackId id = MPaintMessage::addVertexColorCallback(vertexColours, &calls, &status);
    CHECK(status == MS::kSuccess);
    CHECK(id != 0);
    CHECK(MMessage::removeCallback(id) == MS::kSuccess);
    CHECK(calls == 0);
    return 0;
}
