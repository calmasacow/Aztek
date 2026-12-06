// Aztek plug-in kit: the registration calls a plug-in makes for services the host does not run itself.
#include "internal.h"

#include <map>
#include <set>
#include <string>

using namespace az;

namespace {

// Services are recorded per name so a plug-in's initialize/uninitialize pair behaves the same whether or not the host
// acts on the registration. Commands and nodes go to the host; the rest is kept here.
struct Services {
    std::map<std::string, MCreatorFunction> evaluators;
    std::map<std::string, MCreatorFunction> topologyEvaluators;
    std::map<std::string, MCreatorFunction> devices;
    std::map<std::string, MCreatorFunction> translators;
    std::map<std::string, MCreatorFunction> uriResolvers;
    std::map<std::string, MCreatorFunction> cacheFormats;
    std::map<std::string, MCreatorFunction> dragDrop;
    std::map<std::string, MCreatorFunction> imageFiles;
    std::map<std::string, MCreatorFunction> renderPasses;
    std::map<std::string, MCreatorFunction> attributePatterns;
    std::map<std::string, MCreatorFunction> animCurves;
    std::map<std::string, MCreatorFunction> renderers;
    std::map<std::string, std::pair<std::string, std::string> > displayFilters;
    std::map<std::string, MMaterialInfoFactoryFnPtr> materialInfos;
    std::map<std::string, MBakeEngineCreatorFnPtr> bakeEngines;
    std::set<std::string> menuItems;
    bool registeringCallable;
    Services() : registeringCallable(false) {}
};

Services& services() {
    static Services s;
    return s;
}

MStatus keep(std::map<std::string, MCreatorFunction>& registry, const MString& name, MCreatorFunction creator) {
    if (!creator) return fail(MStatus::kInvalidParameter, std::string("register: no creator for ") + name.asChar());
    registry[name.asChar()] = creator;
    return MS::kSuccess;
}

MStatus drop(std::map<std::string, MCreatorFunction>& registry, const MString& name) {
    std::map<std::string, MCreatorFunction>::iterator it = registry.find(name.asChar());
    if (it == registry.end()) return fail(MStatus::kFailure, std::string("deregister: ") + name.asChar() + " was not registered");
    registry.erase(it);
    return MS::kSuccess;
}

}  // namespace

const MString MFnPlugin::kDefaultDataLocation = "data";

MStatus MFnPlugin::registerControlCommand(const MString& name, MCreatorFunction creator) {
    return registerCommand(name, creator);
}

MStatus MFnPlugin::deregisterControlCommand(const MString& name) {
    return deregisterCommand(name);
}

MStatus MFnPlugin::registerModelEditorCommand(const MString& name, MCreatorFunction creator, MCreatorFunction) {
    return registerCommand(name, creator);
}

MStatus MFnPlugin::deregisterModelEditorCommand(const MString& name) {
    return deregisterCommand(name);
}

MStatus MFnPlugin::registerContextCommand(const MString& name, MCreatorFunction creator) {
    return registerCommand(name, creator);
}

MStatus MFnPlugin::registerContextCommand(const MString& name, MCreatorFunction creator, const MString& toolName,
                                          MCreatorFunction toolCreator, MCreateSyntaxFunction toolSyntax) {
    MStatus status = registerCommand(name, creator);
    if (!status) return status;
    status = registerCommand(toolName, toolCreator, toolSyntax);
    if (!status) {
        deregisterCommand(name);
        return status;
    }
    return MS::kSuccess;
}

MStatus MFnPlugin::deregisterContextCommand(const MString& name) {
    return deregisterCommand(name);
}

MStatus MFnPlugin::deregisterContextCommand(const MString& name, const MString& toolName) {
    MStatus tool = deregisterCommand(toolName);
    MStatus context = deregisterCommand(name);
    return tool && context ? MS::kSuccess : MS::kFailure;
}

MStatus MFnPlugin::registerEvaluator(const MString& name, unsigned int, MCustomEvaluatorCreatorFunction creator) {
    return keep(services().evaluators, name, (MCreatorFunction)creator);
}

MStatus MFnPlugin::registerEvaluator(const MString& name, unsigned int priority, MCreatorFunction creator) {
    return registerEvaluator(name, priority, (MCustomEvaluatorCreatorFunction)creator);
}

MStatus MFnPlugin::deregisterEvaluator(const MString& name) {
    return drop(services().evaluators, name);
}

MStatus MFnPlugin::registerTopologyEvaluator(const MString& name, unsigned int, MTopologyEvaluatorCreatorFunction creator) {
    return keep(services().topologyEvaluators, name, (MCreatorFunction)creator);
}

MStatus MFnPlugin::registerTopologyEvaluator(const MString& name, unsigned int priority, MCreatorFunction creator) {
    return registerTopologyEvaluator(name, priority, (MTopologyEvaluatorCreatorFunction)creator);
}

MStatus MFnPlugin::deregisterTopologyEvaluator(const MString& name) {
    return drop(services().topologyEvaluators, name);
}

MStatus MFnPlugin::registerDevice(const MString& name, MCreatorFunction creator) {
    return keep(services().devices, name, creator);
}

MStatus MFnPlugin::deregisterDevice(const MString& name) {
    return drop(services().devices, name);
}

MStatus MFnPlugin::registerFileTranslator(const MString& name, const char*, MCreatorFunction creator, const char*,
                                          const char*, bool, MString) {
    return keep(services().translators, name, creator);
}

MStatus MFnPlugin::deregisterFileTranslator(const MString& name) {
    return drop(services().translators, name);
}

MStatus MFnPlugin::registerURIFileResolver(const MString& name, const MString&, MCreatorFunction creator) {
    return keep(services().uriResolvers, name, creator);
}

MStatus MFnPlugin::deregisterURIFileResolver(const MString& name) {
    return drop(services().uriResolvers, name);
}

MStatus MFnPlugin::registerCacheFormat(const MString& name, MCreatorFunction creator) {
    return keep(services().cacheFormats, name, creator);
}

MStatus MFnPlugin::deregisterCacheFormat(const MString& name) {
    return drop(services().cacheFormats, name);
}

MStatus MFnPlugin::registerDragAndDropBehavior(const MString& name, MCreatorFunction creator) {
    return keep(services().dragDrop, name, creator);
}

MStatus MFnPlugin::deregisterDragAndDropBehavior(const MString& name) {
    return drop(services().dragDrop, name);
}

MStatus MFnPlugin::registerImageFile(const MString& name, MCreatorFunction creator, const MStringArray&,
                                     ImageFilePriority) {
    return keep(services().imageFiles, name, creator);
}

MStatus MFnPlugin::deregisterImageFile(const MString& name) {
    return drop(services().imageFiles, name);
}

MStatus MFnPlugin::registerRenderPassImpl(const MString& id, MRenderPassDef*, MCreatorFunction creator, bool) {
    return keep(services().renderPasses, id, creator);
}

MStatus MFnPlugin::deregisterRenderPassImpl(const MString& id) {
    return drop(services().renderPasses, id);
}

MStatus MFnPlugin::registerAttributePatternFactory(const MString& type, MCreatorFunction creator) {
    return keep(services().attributePatterns, type, creator);
}

MStatus MFnPlugin::deregisterAttributePatternFactory(const MString& type) {
    return drop(services().attributePatterns, type);
}

MStatus MFnPlugin::registerAnimCurveInterpolator(const MString& type, int, MCreatorFunction creator, int) {
    return keep(services().animCurves, type, creator);
}

MStatus MFnPlugin::deregisterAnimCurveInterpolator(const MString& type) {
    return drop(services().animCurves, type);
}

MStatus MFnPlugin::registerDisplayFilter(const MString& name, const MString& label, const MString& classification) {
    services().displayFilters[name.asChar()] = std::make_pair(std::string(label.asChar()), std::string(classification.asChar()));
    return MS::kSuccess;
}

MStatus MFnPlugin::deregisterDisplayFilter(const MString& name) {
    std::map<std::string, std::pair<std::string, std::string> >::iterator it = services().displayFilters.find(name.asChar());
    if (it == services().displayFilters.end()) return fail(MStatus::kFailure, std::string("deregisterDisplayFilter: ") + name.asChar() + " was not registered");
    services().displayFilters.erase(it);
    return MS::kSuccess;
}

MStatus MFnPlugin::registerRenderer(const MString& name, MCreatorFunction creator) {
    return keep(services().renderers, name, creator);
}

MStatus MFnPlugin::deregisterRenderer(const MString& name) {
    return drop(services().renderers, name);
}

MStringArray MFnPlugin::addMenuItem(const MString& item, const MString& parent, const MString& command,
                                    const MString& params, bool, const MString*, MStatus* status, const MString*) {
    // The parent and command are part of the item's identity, so two plug-ins can offer the same leaf name.
    std::string key = std::string(parent.asChar()) + "/" + item.asChar() + "/" + command.asChar() + "/" + params.asChar();
    services().menuItems.insert(key);
    MStringArray made;
    made.append(item);
    if (status) *status = MS::kSuccess;
    return made;
}

MStringArray MFnPlugin::addMenuItem(const MString& item, const MString& label, const MString& parent, const MString& command,
                                    const MString& params, bool needOptionBox, const MString* optBoxFunction,
                                    MStatus* status, const MString* extraParams) {
    (void)label;
    return addMenuItem(item, parent, command, params, needOptionBox, optBoxFunction, status, extraParams);
}

MStatus MFnPlugin::removeMenuItem(MStringArray& names) {
    bool any = false;
    for (unsigned int i = 0; i < names.length(); ++i) {
        const std::string name = names[i].asChar();
        for (std::set<std::string>::iterator it = services().menuItems.begin(); it != services().menuItems.end(); ++it) {
            if (it->find("/" + name + "/") == std::string::npos) continue;
            services().menuItems.erase(it);
            any = true;
            break;
        }
    }
    return any ? MStatus(MS::kSuccess) : fail(MStatus::kFailure, "removeMenuItem: no such item");
}

MStatus MFnPlugin::registerMaterialInfo(const MString& type, MMaterialInfoFactoryFnPtr factory) {
    if (!factory) return fail(MStatus::kInvalidParameter, "registerMaterialInfo: no factory");
    services().materialInfos[type.asChar()] = factory;
    return MS::kSuccess;
}

MStatus MFnPlugin::unregisterMaterialInfo(const MString& type) {
    std::map<std::string, MMaterialInfoFactoryFnPtr>::iterator it = services().materialInfos.find(type.asChar());
    if (it == services().materialInfos.end()) return fail(MStatus::kFailure, std::string("unregisterMaterialInfo: ") + type.asChar() + " was not registered");
    services().materialInfos.erase(it);
    return MS::kSuccess;
}

MStatus MFnPlugin::registerBakeEngine(const MString& type, MBakeEngineCreatorFnPtr factory) {
    if (!factory) return fail(MStatus::kInvalidParameter, "registerBakeEngine: no factory");
    services().bakeEngines[type.asChar()] = factory;
    return MS::kSuccess;
}

MStatus MFnPlugin::unregisterBakeEngine(const MString& type) {
    std::map<std::string, MBakeEngineCreatorFnPtr>::iterator it = services().bakeEngines.find(type.asChar());
    if (it == services().bakeEngines.end()) return fail(MStatus::kFailure, std::string("unregisterBakeEngine: ") + type.asChar() + " was not registered");
    services().bakeEngines.erase(it);
    return MS::kSuccess;
}

void MFnPlugin::setCallableInfo(MPluginCallableInfo* info) {
    MMessage::setCallableInfo(info);
}

MPluginCallableInfo* MFnPlugin::getCallableInfo() {
    return MMessage::getCallableInfo();
}

void MFnPlugin::setRegisteringCallableScript() {
    services().registeringCallable = true;
    MMessage::setRegisteringCallableScript();
}

bool MFnPlugin::registeringCallableScript() {
    return services().registeringCallable || MMessage::registeringCallableScript();
}

MStatus MFnPlugin::registerUI(PyObject*, PyObject*, PyObject*, PyObject*) {
    // Scripted UI callbacks are host objects the kit does not interpret.
    return MS::kSuccess;
}
