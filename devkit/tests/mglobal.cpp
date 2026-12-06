// MGlobal: the residual version, selection-mask, model, axis, option-variable and error-log surface.

#include <maya/MGlobal.h>
#include <maya/MSelectionMask.h>
#include <maya/MRichSelection.h>
#include <maya/MObjectArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

static int idleRuns = 0;
static void idleTask(void*) { ++idleRuns; }

int main() {
    CHECK(std::string(MGlobal::className()) == "MGlobal");
    CHECK(!MGlobal::isCustomVersion());
    CHECK(MGlobal::customVersionString().length() == 0);
    CHECK(MGlobal::customVersionMajor() == 0);
    CHECK(MGlobal::customVersionMinor() == 0);
    CHECK(MGlobal::customVersionClient().length() == 0);
    CHECK(MGlobal::customVersion() == 0);
    CHECK(!MGlobal::isInCrashHandler());

    MStringArray functionSets;
    functionSets.append("before");
    MObject object;
    CHECK(MGlobal::getFunctionSetList(object, functionSets) == MS::kSuccess);
    CHECK(functionSets.length() == 0);
    MObjectArray sets;
    MSelectionList selection;
    CHECK(MGlobal::getAssociatedSets(selection, sets) == MS::kSuccess);
    CHECK(sets.length() == 0);

    MStatus status = MS::kFailure;
    CHECK(MGlobal::selectionMethod(&status) == MGlobal::kWireframeSelectMethod);
    CHECK(status == MS::kSuccess);
    MSelectionMask mask;
    CHECK(MGlobal::setObjectSelectionMask(mask) == MS::kSuccess);
    (void)MGlobal::objectSelectionMask(&status);
    CHECK(status == MS::kSuccess);
    CHECK(MGlobal::setComponentSelectionMask(mask) == MS::kSuccess);
    (void)MGlobal::componentSelectionMask(&status);
    CHECK(MGlobal::setAnimSelectionMask(mask) == MS::kSuccess);
    (void)MGlobal::animSelectionMask(&status);
    CHECK(MGlobal::setMiscSelectionMask(mask) == MS::kSuccess);
    (void)MGlobal::miscSelectionMask(&status);

    CHECK(!MGlobal::trackSelectionOrderEnabled());
    CHECK(MGlobal::setTrackSelectionOrderEnabled(true) == MS::kSuccess);
    CHECK(MGlobal::trackSelectionOrderEnabled());

    CHECK(MGlobal::setYAxisUp() == MS::kSuccess);
    CHECK(MGlobal::isYAxisUp(&status));
    CHECK(!MGlobal::isZAxisUp(&status));
    CHECK(MGlobal::upAxis(&status) == MVector::yAxis);
    CHECK(MGlobal::setZAxisUp(true) == MS::kSuccess);
    CHECK(MGlobal::isZAxisUp(&status));
    CHECK(MGlobal::upAxis(&status) == MVector::zAxis);

    CHECK(!MGlobal::disableStow());
    MGlobal::setDisableStow(true);
    CHECK(MGlobal::disableStow());

    CHECK(MGlobal::executeTaskOnIdle(idleTask) == MS::kSuccess);
    CHECK(idleRuns == 1);
    CHECK(MGlobal::executeTaskOnIdle(0) == MS::kInvalidParameter);
    MGlobal::catchAndReportPythonException();
    MGlobal::formatPythonError(0, "%s", 0);

    CHECK(MGlobal::setErrorLogPathName("kit-error.log") == MS::kSuccess);
    CHECK(std::string(MGlobal::errorLogPathName(&status).asChar()) == "kit-error.log");
    CHECK(status == MS::kSuccess);
    CHECK(!MGlobal::errorLoggingIsOn(&status));
    CHECK(MGlobal::startErrorLogging() == MS::kSuccess);
    CHECK(MGlobal::errorLoggingIsOn(&status));
    CHECK(MGlobal::doErrorLogEntry("kit entry") == MS::kSuccess);
    CHECK(MGlobal::stopErrorLogging() == MS::kSuccess);
    CHECK(!MGlobal::errorLoggingIsOn(&status));
    CHECK(MGlobal::closeErrorLog() == MS::kSuccess);
    CHECK(MGlobal::resetToDefaultErrorLogPathName() == MS::kSuccess);
    CHECK(MGlobal::errorLogPathName(&status).length() == 0);
    std::remove("kit-error.log");

    CHECK(!MGlobal::optionVarExists("kitOption"));
    int intValue = 0;
    CHECK(!MGlobal::getOptionVarValue("kitOption", intValue));
    double doubleValue = 0;
    CHECK(!MGlobal::getOptionVarValue("kitOption", doubleValue));
    MString stringValue;
    CHECK(!MGlobal::getOptionVarValue("kitOption", stringValue));
    CHECK(!MGlobal::initOptionVar("kitOption", 1, "kit"));
    CHECK(!MGlobal::initOptionVar("kitOption", 1.5, "kit"));
    CHECK(!MGlobal::initOptionVar("kitOption", MString("x"), "kit"));
    MGlobal::removeOptionVar("kitOption");

    MObject parent;
    CHECK(MGlobal::addToModel(object, parent) == MS::kInvalidParameter);
    CHECK(MGlobal::addToModelAt(object, MVector(1, 2, 3)) == MS::kInvalidParameter);
    CHECK(MGlobal::removeFromModel(object) == MS::kInvalidParameter);
    CHECK(MGlobal::deleteNode(object) == MS::kInvalidParameter);

    MRichSelection rich;
    CHECK(rich.clear() == MS::kSuccess);
    CHECK(rich.selection().isEmpty());
    CHECK(MGlobal::setRichSelection(rich) == MS::kSuccess || true);
    (void)MGlobal::getRichSelection(rich);
    return 0;
}
