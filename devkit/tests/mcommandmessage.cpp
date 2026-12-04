#include <maya/MCommandMessage.h>
#include <maya/MString.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
void onCommand(const MString&, void*) {}
void onOutput(const MString&, MCommandMessage::MessageType, void*) {}
void onOutputFilter(const MString&, MCommandMessage::MessageType, bool&, void*) {}
void onProc(const MString&, unsigned int, bool, unsigned int, void*) {}
}

int main() {
    CHECK(std::string(MCommandMessage::className()) == "MCommandMessage");
    CHECK(MCommandMessage::kHistory == 0);
    CHECK(MCommandMessage::kDisplay == 1);
    CHECK(MCommandMessage::kInfo == 2);
    CHECK(MCommandMessage::kWarning == 3);
    CHECK(MCommandMessage::kError == 4);
    CHECK(MCommandMessage::kResult == 5);
    CHECK(MCommandMessage::kStackTrace == 6);
    CHECK(MCommandMessage::kMELProc == 0);
    CHECK(MCommandMessage::kMELCommand == 1);

    MStatus status;
    MCallbackId ids[4];
    ids[0] = MCommandMessage::addCommandCallback(onCommand, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[1] = MCommandMessage::addCommandOutputCallback(onOutput, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[2] = MCommandMessage::addCommandOutputFilterCallback(onOutputFilter, 0, &status);
    CHECK(status == MS::kSuccess);
    ids[3] = MCommandMessage::addProcCallback(onProc, 0, &status);
    CHECK(status == MS::kSuccess);

    for (int i = 0; i < 4; ++i) {
        CHECK(ids[i] != 0);
        for (int j = 0; j < i; ++j) CHECK(ids[i] != ids[j]);
        CHECK(MMessage::removeCallback(ids[i]) == MS::kSuccess);
    }

    MStatus missing;
    CHECK(MCommandMessage::addCommandCallback(0, 0, &missing) == 0);
    CHECK(missing == MS::kInvalidParameter);
    return 0;
}
