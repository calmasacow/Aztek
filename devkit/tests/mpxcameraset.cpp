// MPxCameraSet: the node type, the layer attributes and the object query.

#include <maya/MPxCameraSet.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MPxCameraSet::className()) == "MPxCameraSet");
    CHECK(!MPxCameraSet::cameraLayer.isNull());
    CHECK(!MPxCameraSet::camera.isNull());
    CHECK(!MPxCameraSet::sceneData.isNull());
    CHECK(!MPxCameraSet::active.isNull());
    CHECK(!MPxCameraSet::order.isNull());

    MPxCameraSet cameraSet;
    CHECK(cameraSet.type() == MPxNode::kCameraSetNode);
    CHECK(cameraSet.thisMObject().isNull());
    MPxNode* base = &cameraSet;
    CHECK(base->type() == MPxNode::kCameraSetNode);
    return 0;
}
