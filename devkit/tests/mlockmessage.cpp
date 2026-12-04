// MLockMessage: lock enums and the four query callbacks.

#include <maya/MLockMessage.h>
#include <maya/MDagPath.h>
#include <maya/MObject.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static void nodeLock(MObject&, MObject&, void*, MLockMessage::LockEvent, bool& decision) { decision = true; }
static void dagLock(MDagPath&, MDagPath&, void*, MLockMessage::LockDAGEvent, bool& decision) { decision = true; }
static void plugLock(MPlug&, MPlug&, void*, MLockMessage::LockPlugEvent, bool& decision) { decision = true; }

int main() {
    CHECK(std::string(MLockMessage::className()) == "MLockMessage");
    CHECK(MLockMessage::kInvalidPlug == 0);
    CHECK(MLockMessage::kPlugDisconnect == 7);
    CHECK(MLockMessage::kLastPlug == 8);
    CHECK(MLockMessage::kInvalidDAG == 0);
    CHECK(MLockMessage::kCreateParentInstance == 7);
    CHECK(MLockMessage::kLastDAG == 8);
    CHECK(MLockMessage::kInvalid == 0);
    CHECK(MLockMessage::kLockAttr == 9);
    CHECK(MLockMessage::kLast == 10);

    MObject node;
    MDagPath path;
    MPlug plug;
    MStatus status = MS::kFailure;
    MCallbackId nodeId = MLockMessage::setNodeLockQueryCallback(node, nodeLock, 0, &status);
    CHECK(status == MS::kSuccess && nodeId != 0);
    MCallbackId dagId = MLockMessage::setNodeLockDAGQueryCallback(path, dagLock, 0, &status);
    CHECK(status == MS::kSuccess && dagId != 0);
    MCallbackId plugId = MLockMessage::setPlugLockQueryCallback(plug, plugLock, 0, &status);
    CHECK(status == MS::kSuccess && plugId != 0);
    MCallbackId objectId = MLockMessage::setPlugLockQueryCallback(node, plugLock, 0, &status);
    CHECK(status == MS::kSuccess && objectId != 0);
    CHECK(MMessage::removeCallback(nodeId) == MS::kSuccess);
    CHECK(MMessage::removeCallback(dagId) == MS::kSuccess);
    CHECK(MMessage::removeCallback(plugId) == MS::kSuccess);
    CHECK(MMessage::removeCallback(objectId) == MS::kSuccess);
    return 0;
}
