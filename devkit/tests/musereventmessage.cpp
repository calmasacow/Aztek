#include <maya/MUserEventMessage.h>
#include <maya/MMessage.h>
#include <maya/MString.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onEvent(void* data) { ++*(int*)data; }
}

int main() {
    CHECK(std::string(MUserEventMessage::className()) == "MUserEventMessage");
    CHECK(!MUserEventMessage::isUserEvent(MString("kitEvent")));
    CHECK(MUserEventMessage::registerUserEvent(MString("kitEvent")) == MS::kSuccess);
    CHECK(MUserEventMessage::isUserEvent(MString("kitEvent")));
    CHECK(MUserEventMessage::registerUserEvent(MString("kitEvent")) == MS::kFailure);
    CHECK(MUserEventMessage::registerUserEvent(MString()) == MS::kInvalidParameter);

    int calls = 0;
    MStatus status;
    MCallbackId id = MUserEventMessage::addUserEventCallback(MString("kitEvent"), onEvent, &calls, &status);
    CHECK(status == MS::kSuccess);
    CHECK(id != 0);
    CHECK(MUserEventMessage::postUserEvent(MString("kitEvent")) == MS::kSuccess);
    CHECK(calls == 1);
    CHECK(MUserEventMessage::postUserEvent(MString("missing")) == MS::kFailure);
    CHECK(MMessage::removeCallback(id) == MS::kSuccess);
    CHECK(MUserEventMessage::postUserEvent(MString("kitEvent")) == MS::kSuccess);
    CHECK(calls == 1);

    MStatus missing;
    CHECK(MUserEventMessage::addUserEventCallback(MString("missing"), onEvent, &calls, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    CHECK(MUserEventMessage::deregisterUserEvent(MString("kitEvent")) == MS::kSuccess);
    CHECK(!MUserEventMessage::isUserEvent(MString("kitEvent")));
    CHECK(MUserEventMessage::deregisterUserEvent(MString("kitEvent")) == MS::kFailure);
    return 0;
}
