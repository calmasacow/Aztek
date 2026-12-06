// MFnPlugin: the registration calls for services that live beside commands and nodes.

#include <maya/MFnPlugin.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

void* creator() { return 0; }
void* secondCreator() { return 0; }
MPxCustomEvaluator* evaluatorCreator() { return 0; }
MPxTopologyEvaluator* topologyCreator() { return 0; }
MPxMaterialInformation* materialFactory(MObject&) { return 0; }
MPxBakeEngine* bakeFactory() { return 0; }

}  // namespace

int main() {
    CHECK(std::string(MFnPlugin::className()) == "MFnPlugin");
    CHECK(MFnPlugin::kDefaultDataLocation == MString("data"));
    CHECK(MFnPlugin::kImageFilePriorityDefault == MFnPlugin::kImageFilePriorityHigh);
    CHECK(MFnPlugin::kImageFilePriorityHighest < MFnPlugin::kImageFilePriorityHigh);

    MFnPlugin plugin;

    CHECK(plugin.registerDevice("azDevice", creator) == MS::kSuccess);
    CHECK(plugin.deregisterDevice("azDevice") == MS::kSuccess);
    CHECK(plugin.deregisterDevice("azDevice") == MS::kFailure);
    CHECK(plugin.registerDevice("azDevice", 0) == MStatus::kInvalidParameter);

    CHECK(plugin.registerFileTranslator("azTranslator", "az.png", creator) == MS::kSuccess);
    CHECK(plugin.registerFileTranslator("azTranslator2", 0, creator, "options.mel", "defaults", true, "cache") == MS::kSuccess);
    CHECK(plugin.deregisterFileTranslator("azTranslator") == MS::kSuccess);
    CHECK(plugin.deregisterFileTranslator("azTranslator2") == MS::kSuccess);

    CHECK(plugin.registerURIFileResolver("azResolver", "az", creator) == MS::kSuccess);
    CHECK(plugin.deregisterURIFileResolver("azResolver") == MS::kSuccess);

    CHECK(plugin.registerCacheFormat("azCache", creator) == MS::kSuccess);
    CHECK(plugin.deregisterCacheFormat("azCache") == MS::kSuccess);

    CHECK(plugin.registerDragAndDropBehavior("azDrop", creator) == MS::kSuccess);
    CHECK(plugin.deregisterDragAndDropBehavior("azDrop") == MS::kSuccess);

    CHECK(plugin.registerEvaluator("azEval", 12, evaluatorCreator) == MS::kSuccess);
    CHECK(plugin.deregisterEvaluator("azEval") == MS::kSuccess);
    CHECK(plugin.registerEvaluator("azEval", 12, creator) == MS::kSuccess);
    CHECK(plugin.deregisterEvaluator("azEval") == MS::kSuccess);
    CHECK(plugin.registerTopologyEvaluator("azTopo", 3, topologyCreator) == MS::kSuccess);
    CHECK(plugin.deregisterTopologyEvaluator("azTopo") == MS::kSuccess);
    CHECK(plugin.registerTopologyEvaluator("azTopo", 3, creator) == MS::kSuccess);
    CHECK(plugin.deregisterTopologyEvaluator("azTopo") == MS::kSuccess);

    MStringArray extensions;
    extensions.append("az");
    extensions.append("azx");
    CHECK(plugin.registerImageFile("azImage", creator, extensions) == MS::kSuccess);
    CHECK(plugin.registerImageFile("azImage2", creator, extensions, MFnPlugin::kImageFilePriorityLowest) == MS::kSuccess);
    CHECK(plugin.deregisterImageFile("azImage") == MS::kSuccess);
    CHECK(plugin.deregisterImageFile("azImage2") == MS::kSuccess);

    CHECK(plugin.registerRenderPassImpl("azPass", 0, creator, true) == MS::kSuccess);
    CHECK(plugin.deregisterRenderPassImpl("azPass") == MS::kSuccess);

    CHECK(plugin.registerAttributePatternFactory("azPattern", creator) == MS::kSuccess);
    CHECK(plugin.deregisterAttributePatternFactory("azPattern") == MS::kSuccess);

    CHECK(plugin.registerAnimCurveInterpolator("azCurve", 7, creator, 2) == MS::kSuccess);
    CHECK(plugin.deregisterAnimCurveInterpolator("azCurve") == MS::kSuccess);

    CHECK(plugin.registerDisplayFilter("azFilter", "Az Filter", "drawdb") == MS::kSuccess);
    CHECK(plugin.deregisterDisplayFilter("azFilter") == MS::kSuccess);
    CHECK(plugin.deregisterDisplayFilter("azFilter") == MS::kFailure);

    CHECK(plugin.registerRenderer("azRenderer", creator) == MS::kSuccess);
    CHECK(plugin.deregisterRenderer("azRenderer") == MS::kSuccess);

    MStatus menuStatus = MS::kFailure;
    MStringArray menu = plugin.addMenuItem("azItem", "azParent", "azCommand", "1", false, 0, &menuStatus);
    CHECK(menuStatus == MS::kSuccess && menu.length() == 1 && menu[0] == MString("azItem"));
    MStringArray labelled = plugin.addMenuItem("azItem2", "Az Label", "azParent", "azCommand", "2", true, 0, &menuStatus);
    CHECK(menuStatus == MS::kSuccess && labelled.length() == 1);
    MStringArray toRemove;
    toRemove.append("azItem");
    toRemove.append("azItem2");
    CHECK(plugin.removeMenuItem(toRemove) == MS::kSuccess);
    CHECK(plugin.removeMenuItem(toRemove) == MS::kFailure);

    CHECK(plugin.registerMaterialInfo("azMaterial", materialFactory) == MS::kSuccess);
    CHECK(plugin.unregisterMaterialInfo("azMaterial") == MS::kSuccess);
    CHECK(plugin.unregisterMaterialInfo("azMaterial") == MS::kFailure);

    CHECK(plugin.registerBakeEngine("azBake", bakeFactory) == MS::kSuccess);
    CHECK(plugin.unregisterBakeEngine("azBake") == MS::kSuccess);
    CHECK(plugin.unregisterBakeEngine("azBake") == MS::kFailure);

    CHECK(plugin.registerUI((PyObject*)0, (PyObject*)0) == MS::kSuccess);
    CHECK(plugin.registerUIStrings(0, "azStrings") == MS::kSuccess);

    CHECK(!MFnPlugin::registeringCallableScript());
    MFnPlugin::setRegisteringCallableScript();
    CHECK(MFnPlugin::registeringCallableScript());
    plugin.setCallableInfo(0);
    CHECK(plugin.getCallableInfo() == 0);

    // The command-shaped registrations need the host that loads a plug-in; without it they report failure.
    CHECK(plugin.registerControlCommand("azControl", 0) == MStatus::kInvalidParameter);
    CHECK(plugin.registerContextCommand("azContext", creator) == MStatus::kInvalidParameter);
    CHECK(plugin.deregisterContextCommand("azContext") == MS::kFailure);
    CHECK(plugin.registerModelEditorCommand("azEditor", creator, secondCreator) == MStatus::kInvalidParameter);
    return 0;
}
