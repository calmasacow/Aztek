// MObjectSetMessage: registering and removing a set-members-modified callback.

#include <maya/MObjectSetMessage.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static void setModified(MObject&, void* data) { *static_cast<int*>(data) += 1; }

int main() {
    CHECK(std::string(MObjectSetMessage::className()) == "MObjectSetMessage");
    MObject node;
    int calls = 0;
    MStatus status = MS::kFailure;
    MCallbackId id = MObjectSetMessage::addSetMembersModifiedCallback(node, setModified, &calls, &status);
    CHECK(status == MS::kSuccess);
    CHECK(id != 0);
    CHECK(MMessage::removeCallback(id) == MS::kSuccess);
    CHECK(MMessage::removeCallback(id) == MS::kSuccess);
    CHECK(calls == 0);
    return 0;
}
