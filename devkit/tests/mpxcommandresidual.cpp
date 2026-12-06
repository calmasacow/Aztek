#include <maya/MPxCommand.h>
#include <cstdio>
#include <cstdlib>
#define CHECK(x) do { if (!(x)) { std::fprintf(stderr, "%s\n", #x); std::abort(); } } while (false)
int main() {
    MPxCommand command;
    CHECK(command.setUndoable(true) == MS::kSuccess);
    MPxCommand::setResult(5);
    int i = 0;
    CHECK(MPxCommand::getCurrentResult(i) == MS::kSuccess);
    CHECK(i == 5);
    MString s;
    CHECK(MPxCommand::getCurrentResult(s) == MS::kSuccess);
    MIntArray ints;
    CHECK(MPxCommand::getCurrentResult(ints) == MS::kSuccess);
    return 0;
}
