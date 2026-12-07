// MTemplateCreateNodeCommand: the create/undo/redo command template and its syntax class.

#include <maya/MTemplateCreateNodeCommand.h>
#include <maya/MArgList.h>
#include <maya/MArgParser.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

struct NodeClass {
    static MStatus initialize() { return MS::kSuccess; }
    static const char* className() { return "transform"; }
    MStatus doIt(const MArgList&) { return MS::kSuccess; }
};

const char commandName[] = "azTemplateCreateNode";

typedef MTemplateCreateNodeCommand<NodeClass, commandName, NodeClass> CreateNodeCommand;

}  // namespace

int main() {
    CHECK(std::string(MTemplateCreateNodeCommand_newSyntax::newSyntax().className()) == "MSyntax");
    CreateNodeCommand command;
    CHECK(command.isUndoable());

    MArgList noArguments;
    CHECK(command.doIt(noArguments) != MS::kSuccess);
    CHECK(command.redoIt() != MS::kSuccess);
    CHECK(command.undoIt() == MS::kFailure);
    CHECK(MTemplateCreateNodeCommand_newSyntax::newSyntax().azFlags().size() >= 1);

    void* made = CreateNodeCommand::creator();
    CHECK(made != 0);
    delete static_cast<CreateNodeCommand*>(made);
    return 0;
}
