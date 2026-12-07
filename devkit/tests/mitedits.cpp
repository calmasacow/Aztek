// MItEdits: walking recorded edits forward and reverse, their types and specific edit views.

#include <maya/MAddRemoveAttrEdit.h>
#include <maya/MConnectDisconnectAttrEdit.h>
#include <maya/MEdit.h>
#include <maya/MFcurveEdit.h>
#include <maya/MFnReference.h>
#include <maya/MItEdits.h>
#include <maya/MParentingEdit.h>
#include <maya/MPlug.h>
#include <maya/MSetAttrEdit.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MItEdits::className()) == "MItEdits");
    MStatus status;
    MFnReference maker;
    MObject owner = maker.create("/tmp/kit/ref.ma", "kit:ref", &status);
    CHECK(status == MS::kSuccess);
    MFnReference otherMaker;
    MObject other = otherMaker.create("/tmp/kit/other.ma", "kit:other", &status);

    MAddRemoveAttrEdit add(owner, MString("customAttribute"), true);
    MPlug emptyPlug;
    MSetAttrEdit set(emptyPlug);
    MParentingEdit parent(owner, other, MString("child"), MString("newParent"));
    MFcurveEdit fcurve(owner);
    MConnectDisconnectAttrEdit connect(MPlug(), MPlug(), true);
    set.setApplied(true);
    parent.setFailed(true);

    CHECK(MItEdits::azAddEdit(owner, add) == MS::kSuccess);
    CHECK(MItEdits::azAddEdit(owner, set) == MS::kSuccess);
    CHECK(MItEdits::azAddEdit(owner, parent) == MS::kSuccess);
    CHECK(MItEdits::azAddEdit(owner, fcurve) == MS::kSuccess);
    CHECK(MItEdits::azAddEdit(owner, connect) == MS::kSuccess);

    MObject target;
    MItEdits iterator(owner, target, MItEdits::ALL_EDITS, MItEdits::kForward, &status);
    CHECK(status == MS::kSuccess);
    CHECK(!iterator.isDone(&status) && status == MS::kSuccess);
    CHECK(!iterator.isReverse(&status) && status == MS::kSuccess);

    CHECK(iterator.currentEditType(&status) == MEdit::kAddRemoveAttrEdit && status == MS::kSuccess);
    CHECK(std::string(iterator.currentEditString(&status).asChar()) == "customAttribute");
    CHECK(status == MS::kSuccess);
    MEdit base = iterator.edit(&status);
    CHECK(status == MS::kSuccess && base.editType() == MEdit::kAddRemoveAttrEdit);
    MAddRemoveAttrEdit addView = iterator.addRemoveAttrEdit(&status);
    CHECK(status == MS::kSuccess && addView.node() == owner && addView.isAttributeAdded());
    CHECK(iterator.setAttrEdit(&status).editType() != MEdit::kSetAttrEdit || status == MS::kFailure);

    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kSetAttrEdit);
    CHECK(iterator.edit().isApplied());
    CHECK(iterator.setAttrEdit(&status).editType() == MEdit::kSetAttrEdit && status == MS::kSuccess);

    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kParentEdit);
    MParentingEdit parentView = iterator.parentingEdit(&status);
    CHECK(status == MS::kSuccess && parentView.parentedObject() == owner);
    CHECK(std::string(parentView.parentName().asChar()) == "newParent");
    CHECK(iterator.currentEditString(&status).length() != 0);
    CHECK(iterator.fcurveEdit(&status).editType() != MEdit::kFcurveEdit || status == MS::kFailure);

    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kFcurveEdit);
    MFcurveEdit fcurveView = iterator.fcurveEdit(&status);
    CHECK(status == MS::kSuccess && fcurveView.fcurve() == owner);

    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kConnectDisconnectEdit);
    MConnectDisconnectAttrEdit connectView = iterator.connectDisconnectEdit(&status);
    CHECK(status == MS::kSuccess && connectView.isConnection());
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.isDone(&status) && status == MS::kSuccess);

    MItEdits reverse(owner, target, MItEdits::ALL_EDITS, MItEdits::kReverse, &status);
    CHECK(status == MS::kSuccess && reverse.isReverse());
    CHECK(reverse.currentEditType() == MEdit::kConnectDisconnectEdit);

    MItEdits successful(owner, target, MItEdits::SUCCESSFUL_EDITS, MItEdits::kForward, &status);
    CHECK(status == MS::kSuccess);
    CHECK(successful.currentEditType() == MEdit::kAddRemoveAttrEdit);
    CHECK(successful.next() == MS::kSuccess);
    CHECK(successful.currentEditType() == MEdit::kSetAttrEdit);
    CHECK(successful.next() == MS::kSuccess);
    CHECK(successful.currentEditType() == MEdit::kFcurveEdit);

    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kAddRemoveAttrEdit);
    CHECK(iterator.removeCurrentEdit(&status) && status == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kSetAttrEdit);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kParentEdit);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kFcurveEdit);
    CHECK(iterator.next() == MS::kSuccess);
    CHECK(iterator.currentEditType() == MEdit::kConnectDisconnectEdit);

    MString targetName("child");
    MItEdits named(owner, targetName, MItEdits::ALL_EDITS, MItEdits::kForward, &status);
    CHECK(status == MS::kSuccess);
    CHECK(named.currentEditType() == MEdit::kParentEdit);
    MItEdits namedTarget(owner, target, MItEdits::ALL_EDITS, MItEdits::kForward, &status);
    CHECK(status == MS::kSuccess);

    CHECK(MItEdits::azClearEdits(owner) == MS::kSuccess);
    CHECK(iterator.reset() == MS::kSuccess);
    CHECK(iterator.isDone());

    MObject nullOwner;
    MItEdits invalid(nullOwner, target, MItEdits::ALL_EDITS, MItEdits::kForward, &status);
    CHECK(status == MS::kInvalidParameter);
    CHECK(invalid.isDone(&status) && status == MS::kFailure);
    CHECK(invalid.next() == MS::kFailure);
    CHECK(invalid.reset() == MS::kFailure);
    CHECK(!invalid.removeCurrentEdit(&status) && status == MS::kFailure);
    CHECK(invalid.edit(&status).editType() == MEdit::kNullEdit);
    CHECK(invalid.addRemoveAttrEdit(&status).editType() == MEdit::kAddRemoveAttrEdit && status == MS::kFailure);
    return 0;
}
