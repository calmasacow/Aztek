// MAddRemoveAttrEdit: the node, attribute name, node name, add/remove flag and inherited edit state.

#include <maya/MAddRemoveAttrEdit.h>
#include <maya/MEdit.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MEdit::className()) == "MEdit");
    CHECK(std::string(MAddRemoveAttrEdit::className()) == "MAddRemoveAttrEdit");

    MObject node;
    MAddRemoveAttrEdit added(node, MString("customAttribute"), true);
    MStatus status = MS::kFailure;
    CHECK(added.node(&status).isNull());
    CHECK(status == MS::kSuccess);
    CHECK(std::string(added.attributeName(&status).asChar()) == "customAttribute");
    CHECK(status == MS::kSuccess);
    CHECK(added.nodeName(&status).length() == 0);
    CHECK(status == MS::kSuccess);
    CHECK(added.isAttributeAdded());
    CHECK(added.editType(&status) == MEdit::kAddRemoveAttrEdit);
    CHECK(status == MS::kSuccess);

    CHECK(!added.isApplied(&status));
    CHECK(status == MS::kSuccess);
    CHECK(!added.isFailed(&status));
    CHECK(status == MS::kSuccess);
    CHECK(added.isTopLevel(&status));
    CHECK(status == MS::kSuccess);
    CHECK(added.getString(&status).length() == 0);
    CHECK(status == MS::kSuccess);
    CHECK(added.setApplied(true) == MS::kSuccess);
    CHECK(added.isApplied());
    CHECK(added.setFailed(true) == MS::kSuccess);
    CHECK(added.isFailed());
    CHECK(!added.hasEditData());
    CHECK(!added.matches(0));

    MAddRemoveAttrEdit removed(node, MString("goneAttribute"), false);
    CHECK(!removed.isAttributeAdded());
    CHECK(removed.editType() == MEdit::kAddRemoveAttrEdit);
    CHECK(std::string(removed.attributeName().asChar()) == "goneAttribute");

    MEdit* base = &added;
    CHECK(base->editType() == MEdit::kAddRemoveAttrEdit);
    return 0;
}
