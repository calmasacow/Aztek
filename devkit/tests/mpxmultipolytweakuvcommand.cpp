#include <maya/MPxMultiPolyTweakUVCommand.h>
#include <maya/MArgDatabase.h>
#include <maya/MFloatArray.h>
#include <maya/MIntArray.h>

#include <cstdio>
#include <cstdlib>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MPxMultiPolyTweakUVCommand command;
    MArgDatabase args;
    CHECK(command.parseSyntax(args) == MS::kSuccess);
    MIntArray uvs;
    uvs.append(1);
    CHECK(command.preProcessUVs(MObject(), uvs) == MS::kSuccess);
    MFloatArray u, v;
    CHECK(command.getTweakedUVs(MObject(), uvs, u, v) == MS::kNotImplemented);
    MSyntax syntax = MPxMultiPolyTweakUVCommand::newSyntax();
    (void)syntax;
    return 0;
}
