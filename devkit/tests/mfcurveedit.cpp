// MFcurveEdit: the curve, its name, the edit type and inherited edit state.

#include <maya/MFcurveEdit.h>
#include <maya/MEdit.h>
#include <maya/MObject.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFcurveEdit::className()) == "MFcurveEdit");
    MObject curve;
    MFcurveEdit edit(curve);
    MStatus status = MS::kFailure;
    CHECK(edit.fcurve(&status).isNull());
    CHECK(status == MS::kSuccess);
    CHECK(edit.fcurveName(&status).length() == 0);
    CHECK(status == MS::kSuccess);
    CHECK(edit.editType(&status) == MEdit::kFcurveEdit);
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
    CHECK(base->editType() == MEdit::kFcurveEdit);
    return 0;
}
