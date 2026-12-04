#include <maya/MConditionMessage.h>
#include <maya/MString.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onCondition(bool, void*) {}
}

int main() {
    CHECK(std::string(MConditionMessage::className()) == "MConditionMessage");

    MStatus status;
    MCallbackId id = MConditionMessage::addConditionCallback(MString("playingBack"), onCondition, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(id != 0);
    CHECK(MMessage::removeCallback(id) == MS::kSuccess);

    MStatus missing;
    CHECK(MConditionMessage::addConditionCallback(MString("playingBack"), 0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);

    MStringArray names;
    CHECK(MConditionMessage::getConditionNames(names) == MS::kSuccess);
    CHECK(names.length() == 0);

    MStatus stateStatus;
    CHECK(!MConditionMessage::getConditionState(MString("playingBack"), &stateStatus));
    CHECK(stateStatus == MS::kSuccess);
    return 0;
}
