// Tests MArgParser's distance, angle and time accessors through the public kit header.
#include <maya/MArgParser.h>

#include <cmath>
#include <cstdio>

static int failures = 0;

static void check(bool ok, const char* what) {
    if (!ok) {
        std::printf("FAIL %s\n", what);
        ++failures;
    }
}

static bool near(double a, double b) { return std::fabs(a - b) < 1e-9; }

int main() {
    MSyntax syntax;
    syntax.addArg(MSyntax::kDistance);
    syntax.addArg(MSyntax::kAngle);
    syntax.addArg(MSyntax::kTime);
    syntax.addFlag("-d", "-distance", MSyntax::kDistance);
    syntax.addFlag("-a", "-angle", MSyntax::kAngle);
    syntax.addFlag("-t", "-time", MSyntax::kTime);

    // Three command arguments, then the same values as distance, angle and time flags.
    MArgList args;
    args.addArg(2.5);
    args.addArg(45.0);
    args.addArg(12.0);
    args.addArg(MString("-d"));
    args.addArg(30.0);
    args.addArg(MString("-a"));
    args.addArg(1.5);
    args.addArg(MString("-t"));
    args.addArg(48.0);

    MStatus parsed;
    MArgParser parser(syntax, args, &parsed);
    check(parsed == MS::kSuccess, "the parser accepts the documented arguments");

    MStatus status = MS::kFailure;
    MDistance distance = parser.commandArgumentMDistance(0, &status);
    check(status == MS::kSuccess, "commandArgumentMDistance reports success");
    check(near(distance.asCentimeters(), 2.5), "commandArgumentMDistance reads the command argument in the UI unit");

    status = MS::kFailure;
    MAngle angle = parser.commandArgumentMAngle(1, &status);
    check(status == MS::kSuccess, "commandArgumentMAngle reports success");
    check(near(angle.asDegrees(), 45.0), "commandArgumentMAngle reads the command argument in the UI unit");

    status = MS::kFailure;
    MTime time = parser.commandArgumentMTime(2, &status);
    check(status == MS::kSuccess, "commandArgumentMTime reports success");
    check(near(time.value(), 12.0), "commandArgumentMTime reads the command argument in the UI unit");

    // The status argument is optional on all six accessors, as the reference declares it.
    check(near(parser.commandArgumentMDistance(0).asCentimeters(), 2.5), "commandArgumentMDistance works without a status");
    check(near(parser.flagArgumentMDistance("-d", 0).asCentimeters(), 30.0), "flagArgumentMDistance reads the flag");
    check(near(parser.flagArgumentMAngle("-a", 0).asDegrees(), 1.5), "flagArgumentMAngle reads the flag");
    check(near(parser.flagArgumentMTime("-t", 0).value(), 48.0), "flagArgumentMTime reads the flag");

    status = MS::kSuccess;
    MDistance missing = parser.commandArgumentMDistance(3, &status);
    check(status == MS::kInvalidParameter, "a missing command argument reports kInvalidParameter");
    check(near(missing.value(), 0.0), "a missing command argument returns the default value");

    check(MString(MArgParser::className()) == "MArgParser", "the class names itself");
    MArgParser copied(parser);
    check(copied.isFlagSet("-d") == parser.isFlagSet("-d"), "a copy keeps the parsed flags");
    check(near(copied.flagArgumentMDistance("-d", 0).asCentimeters(), 30.0), "a copy keeps the flag values");

    MArgParser assigned;
    assigned = parser;
    check(assigned.isFlagSet("-a") == parser.isFlagSet("-a"), "assignment keeps the parsed flags");
    check(near(assigned.flagArgumentMAngle("-a", 0).asDegrees(), 1.5), "assignment keeps the flag values");

    if (failures) {
        std::printf("%d check(s) failed\n", failures);
        return 1;
    }
    std::printf("MArgParser M-accessors: all checks passed\n");
    return 0;
}
