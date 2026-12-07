// MTemplateCommand: the undoable form of a template action.

#include <maya/MTemplateCommand.h>
#include <maya/MArgList.h>
#include <maya/MSyntax.h>

#include <cstdio>
#include <cstdlib>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

int runs = 0;

struct Command {
    MStatus doIt(const MArgList&) {
        ++runs;
        return MS::kSuccess;
    }
};

struct CommandSyntax {
    static MSyntax newSyntax() {
        MSyntax syntax;
        syntax.addFlag("-v", "-value", MSyntax::kLong);
        syntax.setObjectType(MSyntax::kStringObjects, 0);
        return syntax;
    }
};

const char commandName[] = "azTemplateCommand";

typedef MTemplateCommand<Command, commandName, CommandSyntax> CommandType;

}  // namespace

int main() {
    CommandType command;
    CHECK(command.isUndoable());
    CHECK(command.doIt(MArgList()) == MS::kSuccess && runs == 1);
    CHECK(command.hasSyntax() == false);
    CHECK(command.isHistoryOn() == false);

    void* made = CommandType::creator();
    CHECK(made != 0);
    delete static_cast<CommandType*>(made);
    CHECK(CommandType::registerCommand(MObject()) != MS::kSuccess);
    CHECK(CommandType::deregisterCommand(MObject()) != MS::kSuccess);
    return 0;
}
