// MSetAttrEdit: the plug, its name, the edit type and inherited edit state.

#include <maya/MSetAttrEdit.h>
#include <maya/MEdit.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MSetAttrEdit::className()) == "MSetAttrEdit");
    MPlug plug;
    MSetAttrEdit edit(plug);
    MStatus status = MS::kFailure;
    CHECK(edit.plug(&status).isNull());
    CHECK(status == MS::kSuccess);
    CHECK(edit.plugName(&status).length() == 0);
    CHECK(status == MS::kSuccess);
    CHECK(edit.editType(&status) == MEdit::kSetAttrEdit);
    CHECK(status == MS::kSuccess);
    CHECK(!edit.isApplied());
    CHECK(!edit.isFailed());
    CHECK(edit.isTopLevel());
    CHECK(edit.getString().length() == 0);
    CHECK(edit.setApplied(true) == MS::kSuccess);
    CHECK(edit.isApplied());
    CHECK(edit.setFailed(true) == MS::kSuccess);
    CHECK(edit.isFailed());
    CHECK(!edit.hasEditData());
    CHECK(!edit.matches(0));
    MEdit* base = &edit;
    CHECK(base->editType() == MEdit::kSetAttrEdit);
    return 0;
}
