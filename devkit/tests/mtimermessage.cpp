#include <maya/MTimerMessage.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onTimer(float, float, void*) {}
void onSleep() {}
}

int main() {
    CHECK(std::string(MTimerMessage::className()) == "MTimerMessage");

    CHECK(MTimerMessage::sleepCallback() == 0);
    CHECK(MTimerMessage::setSleepCallback(onSleep) == MS::kSuccess);
    CHECK(MTimerMessage::sleepCallback() == onSleep);
    CHECK(MTimerMessage::setSleepCallback(0) == MS::kSuccess);
    CHECK(MTimerMessage::sleepCallback() == 0);

    MStatus status;
    MCallbackId first = MTimerMessage::addTimerCallback(0.25f, onTimer, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(first != 0);

    MCallbackId second = MTimerMessage::addTimerCallback(1.5f, onTimer, 0, &status);
    CHECK(status == MS::kSuccess);
    CHECK(second != 0);
    CHECK(second != first);

    CHECK(MMessage::removeCallback(first) == MS::kSuccess);
    CHECK(MMessage::removeCallback(second) == MS::kSuccess);

    MStatus missing;
    CHECK(MTimerMessage::addTimerCallback(1.0f, 0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
