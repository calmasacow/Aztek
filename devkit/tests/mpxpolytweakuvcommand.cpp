#include <maya/MPxPolyTweakUVCommand.h>
#include <maya/MArgDatabase.h>
#include <maya/MFloatArray.h>
#include <maya/MIntArray.h>
#include <maya/MSyntax.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPxPolyTweakUVCommand command;
    MArgDatabase args;
    CHECK(command.parseSyntax(args) == MS::kSuccess);
    MIntArray uvList;
    MFloatArray u, v;
    CHECK(command.getTweakedUVs(MObject(), uvList, u, v) == MS::kNotImplemented);
    MSyntax syntax = MPxPolyTweakUVCommand::newSyntax();
    (void)syntax;
    return 0;
}
