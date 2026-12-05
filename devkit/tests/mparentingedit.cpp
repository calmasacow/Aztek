#include <maya/MParentingEdit.h>
#include <maya/MFnNumericData.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MParentingEdit::className()) == "MParentingEdit");
    MFnNumericData data;
    MStatus status;
    MObject child = data.create(MFnNumericData::kFloat, &status);
    MObject parent = data.create(MFnNumericData::kFloat, &status);
    MParentingEdit edit(child, parent, "child", "parent");
    CHECK(edit.editType(&status) == MEdit::kParentEdit);
    CHECK(status == MS::kSuccess);
    CHECK(edit.parentedObject(&status) == child);
    CHECK(status == MS::kSuccess);
    CHECK(edit.parent(&status) == parent);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(edit.parentedObjectName().asChar()) == "child");
    CHECK(std::string(edit.parentName().asChar()) == "parent");
    CHECK(std::string(edit.getString().asChar()) == "child -> parent");
    return 0;
}
