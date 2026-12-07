// MTemplateAction: action dispatch, creator, and command registration through the template.

#include <maya/MTemplateAction.h>
#include <maya/MArgList.h>
#include <maya/MSyntax.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

int runs = 0;

struct Action {
    MStatus doIt(const MArgList&) {
        ++runs;
        return MS::kSuccess;
    }
};

struct ActionSyntax {
    static MSyntax newSyntax() {
        MSyntax syntax;
        syntax.addFlag("-a", "-amount", MSyntax::kDouble);
        return syntax;
    }
};

const char commandName[] = "azTemplateAction";

typedef MTemplateAction<Action, commandName, ActionSyntax> ActionCommand;

}  // namespace

int main() {
    ActionCommand command;
    CHECK(command.doIt(MArgList()) == MS::kSuccess);
    CHECK(runs == 1);
    CHECK(!command.isUndoable());

    void* made = ActionCommand::creator();
    CHECK(made != 0);
    ActionCommand* copy = static_cast<ActionCommand*>(made);
    CHECK(copy->doIt(MArgList()) == MS::kSuccess && runs == 2);
    delete copy;

    CHECK(ActionCommand::registerCommand(MObject()) != MS::kSuccess);
    CHECK(ActionCommand::deregisterCommand(MObject()) != MS::kSuccess);
    return 0;
}
