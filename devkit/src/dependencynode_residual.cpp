// Aztek plug-in kit: the dependency node's identity, aliases, flags, metadata and timing state.
#include "internal.h"
#include <maya/adskDataAssociations.h>

#include <map>
#include <memory>
#include <set>
#include <string>

using namespace az;

namespace {

// What a node carries that the host has no column for. Keyed by the node's scene id, created on first use.
struct NodeExtras {
    MUuid uuid;
    bool hasUuid = false;
    std::set<unsigned int> flags;
    bool doNotWrite = false;
    bool affectsAnim = false;
    std::string icon;
    std::map<std::string, std::string> aliasToName;
    std::map<std::string, std::string> plugToAlias;
    std::shared_ptr<adsk::Data::Associations> metadata;
    MExternalContentInfoTable info;
    MExternalContentLocationTable locations;
};

std::map<int64_t, NodeExtras>& extras() {
    static std::map<int64_t, NodeExtras> table;
    return table;
}

MStatus needNode(int64_t id, MStatus* status) {
    if (status) *status = id >= 0 ? MStatus(MS::kSuccess) : fail(MStatus::kInvalidParameter, "(kInvalidParameter): Object is incompatible with this method");
    return id >= 0 ? MS::kSuccess : MStatus(MS::kInvalidParameter);
}

std::string keyOf(const MPlug& plug) {
    MStatus status;
    MString name = plug.name(&status);
    return status ? name.asChar() : std::string();
}

std::map<std::string, std::set<unsigned int> >& flagPool() {
    static std::map<std::string, std::set<unsigned int> > pool;
    return pool;
}

bool& timingEnabled() {
    static bool on = false;
    return on;
}

MFnDependencyNode::MdgTimerState& timerState() {
    static MFnDependencyNode::MdgTimerState state = MFnDependencyNode::kTimerOff;
    return state;
}

}  // namespace

MString MFnDependencyNode::uniqueName(MStatus* status) const {
    return name(status);
}

MUuid MFnDependencyNode::uuid(MStatus* status) const {
    int64_t id = azId(status);
    if (id < 0) return MUuid();
    NodeExtras& e = extras()[id];
    if (!e.hasUuid) {
        MString stored = uuidString();
        if (stored.length()) e.uuid = MUuid(stored, 0);
        else e.uuid.generate();
        e.hasUuid = true;
    }
    if (status) *status = MS::kSuccess;
    return e.uuid;
}

void MFnDependencyNode::setUuid(const MUuid& uuid, MStatus* status) {
    int64_t id = azId(status);
    if (id < 0) return;
    NodeExtras& e = extras()[id];
    e.uuid = uuid;
    e.hasUuid = true;
    if (status) *status = MS::kSuccess;
}

MObject MFnDependencyNode::reorderedAttribute(unsigned int index, MStatus* status) const {
    return attribute(index, status);
}

MStatus MFnDependencyNode::getAffectedAttributes(const MObject& attr, MObjectArray& affected) const {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0 || !attr.azData() || !attr.azData()->attr) return MStatus(MS::kInvalidParameter);
    NodeClass* cls = classOfNode(id);
    if (!cls) return MS::kSuccess;
    const AttrSpec* source = attr.azData()->attr.get();
    for (size_t i = 0; i < cls->affects.size(); ++i) {
        if (cls->affects[i].first != source) continue;
        const AttrSpec* target = cls->affects[i].second;
        if (!target) continue;
        MObject made = attribute(MString(target->name.c_str()), 0);
        if (!made.isNull()) affected.append(made);
    }
    return MS::kSuccess;
}

MStatus MFnDependencyNode::getAffectedByAttributes(const MObject& attr, MObjectArray& affectedBy) const {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0 || !attr.azData() || !attr.azData()->attr) return MStatus(MS::kInvalidParameter);
    NodeClass* cls = classOfNode(id);
    if (!cls) return MS::kSuccess;
    const AttrSpec* target = attr.azData()->attr.get();
    for (size_t i = 0; i < cls->affects.size(); ++i) {
        if (cls->affects[i].second != target) continue;
        const AttrSpec* source = cls->affects[i].first;
        if (!source) continue;
        MObject made = attribute(MString(source->name.c_str()), 0);
        if (!made.isNull()) affectedBy.append(made);
    }
    return MS::kSuccess;
}

bool MFnDependencyNode::isTrackingEdits(MStatus* status) const {
    return needNode(azId(0), status) && false;
}

bool MFnDependencyNode::hasUniqueName(MStatus* status) const {
    return needNode(azId(0), status) && true;
}

MString MFnDependencyNode::parentNamespace(MStatus* status) const {
    MString full = name(status);
    if (!status || !*status) return MString();
    const std::string text = full.asChar();
    size_t cut = text.find_last_of(':');
    if (cut == std::string::npos) return MString(":");
    return MString(text.substr(0, cut + 1).c_str());
}

bool MFnDependencyNode::isNewAttribute(const MObject& attr, MStatus* status) const {
    if (azId(status) < 0 || !attr.azData() || !attr.azData()->attr) return false;
    if (status) *status = MS::kSuccess;
    return false;
}

MStatus MFnDependencyNode::setFlag(unsigned int flag, bool state) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    NodeExtras& e = extras()[id];
    if (state) e.flags.insert(flag);
    else e.flags.erase(flag);
    return MS::kSuccess;
}

bool MFnDependencyNode::isFlagSet(unsigned int flag, MStatus* status) const {
    int64_t id = azId(status);
    if (id < 0) return false;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    return it != extras().end() && it->second.flags.count(flag) != 0;
}

MStatus MFnDependencyNode::setDoNotWrite(bool flag) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    extras()[id].doNotWrite = flag;
    return MS::kSuccess;
}

MObject MFnDependencyNode::getAliasAttr(bool, MStatus* status) {
    int64_t id = azId(status);
    if (id < 0) return MObject();
    std::map<int64_t, NodeExtras>::iterator it = extras().find(id);
    if (it == extras().end() || it->second.aliasToName.empty()) return MObject();
    return attribute(MString(it->second.aliasToName.begin()->second.c_str()), status);
}

bool MFnDependencyNode::setAlias(const MString& alias, const MString& name, const MPlug& plug, bool add, MStatus* status) {
    int64_t id = azId(status);
    if (id < 0) return false;
    NodeExtras& e = extras()[id];
    const std::string aliasText = alias.asChar();
    if (!add) {
        std::map<std::string, std::string>::iterator found = e.aliasToName.find(aliasText);
        if (found != e.aliasToName.end()) {
            e.plugToAlias.erase(found->second);
            e.aliasToName.erase(found);
        }
        if (status) *status = MS::kSuccess;
        return true;
    }
    if (!name.length()) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    e.aliasToName[aliasText] = name.asChar();
    std::string plugName = keyOf(plug);
    if (!plugName.empty()) e.plugToAlias[plugName] = aliasText;
    if (status) *status = MS::kSuccess;
    return true;
}

bool MFnDependencyNode::findAlias(const MString& alias, MObject& attr, MStatus* status) const {
    int64_t id = azId(status);
    if (id < 0) return false;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    if (it == extras().end()) return false;
    std::map<std::string, std::string>::const_iterator found = it->second.aliasToName.find(alias.asChar());
    if (found == it->second.aliasToName.end()) return false;
    attr = attribute(MString(found->second.c_str()), status);
    return !attr.isNull();
}

bool MFnDependencyNode::getAliasList(MStringArray& names, MStatus* status) {
    int64_t id = azId(status);
    if (id < 0) return false;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    if (it == extras().end()) return true;
    for (std::map<std::string, std::string>::const_iterator a = it->second.aliasToName.begin(); a != it->second.aliasToName.end(); ++a)
        names.append(MString(a->first.c_str()));
    return true;
}

MString MFnDependencyNode::plugsAlias(const MPlug& plug, MStatus* status) {
    MString alias;
    if (!getPlugsAlias(plug, alias, status)) return MString();
    return alias;
}

bool MFnDependencyNode::getPlugsAlias(const MPlug& plug, MString& alias, MStatus* status) {
    int64_t id = azId(status);
    if (id < 0) return false;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    if (it == extras().end()) return false;
    std::map<std::string, std::string>::const_iterator found = it->second.plugToAlias.find(keyOf(plug));
    if (found == it->second.plugToAlias.end()) return false;
    alias = MString(found->second.c_str());
    return true;
}

MStatus MFnDependencyNode::setIcon(const MString& filename) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    extras()[id].icon = filename.asChar();
    return MS::kSuccess;
}

MString MFnDependencyNode::icon(MStatus* status) const {
    int64_t id = azId(status);
    if (id < 0) return MString();
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    return it == extras().end() ? MString() : MString(it->second.icon.c_str());
}

MStatus MFnDependencyNode::getExternalContent(MExternalContentInfoTable& table) const {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    if (it != extras().end()) table = it->second.info;
    return MS::kSuccess;
}

MStatus MFnDependencyNode::addExternalContentForFileAttr(MExternalContentInfoTable&, const MObject& attr) const {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0 || !attr.azData() || !attr.azData()->attr) return MStatus(MS::kInvalidParameter);
    return MS::kSuccess;
}

MStatus MFnDependencyNode::setExternalContentForFileAttr(const MObject& attr, const MExternalContentLocationTable& table) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0 || !attr.azData() || !attr.azData()->attr) return MStatus(MS::kInvalidParameter);
    extras()[id].locations = table;
    return MS::kSuccess;
}

MStatus MFnDependencyNode::setExternalContent(const MExternalContentLocationTable& table) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    extras()[id].locations = table;
    return MS::kSuccess;
}

bool MFnDependencyNode::affectsAnimation(MStatus* status) const {
    int64_t id = azId(status);
    if (id < 0) return false;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    return it != extras().end() && it->second.affectsAnim;
}

MStatus MFnDependencyNode::setAffectsAnimation() {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    extras()[id].affectsAnim = true;
    return MS::kSuccess;
}

const adsk::Data::Associations* MFnDependencyNode::metadata(MStatus* status) const {
    int64_t id = azId(status);
    if (id < 0) return 0;
    std::map<int64_t, NodeExtras>::const_iterator it = extras().find(id);
    if (it == extras().end() || !it->second.metadata) return 0;
    return it->second.metadata.get();
}

MStatus MFnDependencyNode::setMetadata(const adsk::Data::Associations& value) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    extras()[id].metadata = std::make_shared<adsk::Data::Associations>(value);
    return MS::kSuccess;
}

MStatus MFnDependencyNode::deleteMetadata() {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    extras()[id].metadata.reset();
    return MS::kSuccess;
}

MStatus MFnDependencyNode::validateMetadata(MString& errors) const {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    errors = MString();
    return MS::kSuccess;
}

MStatus MFnDependencyNode::dgTimerOn() {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    timerState() = kTimerOn;
    return MS::kSuccess;
}

MStatus MFnDependencyNode::dgTimerOff() {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    timerState() = kTimerOff;
    return MS::kSuccess;
}

MFnDependencyNode::MdgTimerState MFnDependencyNode::dgTimerQueryState(MStatus* status) {
    int64_t id = azId(status);
    if (id < 0) return kTimerInvalidState;
    return timerState();
}

MStatus MFnDependencyNode::dgTimerReset() {
    MStatus status;
    int64_t id = azId(&status);
    return id < 0 ? status : MStatus(MS::kSuccess);
}

double MFnDependencyNode::dgTimer(MdgTimerMetric, MdgTimerType, MStatus* status) const {
    int64_t id = azId(status);
    return id < 0 ? 0.0 : 0.0;
}

MStatus MFnDependencyNode::dgCallbacks(MdgTimerType, MStringArray& callbacks, MDoubleArray& values) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    callbacks.clear();
    values.clear();
    return MS::kSuccess;
}

MStatus MFnDependencyNode::dgCallbackIds(MdgTimerType, const MString&, MCallbackIdArray& ids, MDoubleArray& values) {
    MStatus status;
    int64_t id = azId(&status);
    if (id < 0) return status;
    ids.clear();
    values.clear();
    return MS::kSuccess;
}

unsigned int MFnDependencyNode::allocateFlag(const MString pluginName, MStatus* status) {
    std::set<unsigned int>& used = flagPool()[pluginName.asChar()];
    unsigned int flag = 1;
    while (used.count(flag)) ++flag;
    used.insert(flag);
    if (status) *status = MS::kSuccess;
    return flag;
}

MStatus MFnDependencyNode::deallocateFlag(const MString pluginName, unsigned int flag) {
    std::map<std::string, std::set<unsigned int> >::iterator it = flagPool().find(pluginName.asChar());
    if (it == flagPool().end() || !it->second.erase(flag)) return MStatus(MS::kInvalidParameter);
    return MS::kSuccess;
}

MStatus MFnDependencyNode::deallocateAllFlags(const MString pluginName) {
    flagPool().erase(pluginName.asChar());
    return MS::kSuccess;
}

void MFnDependencyNode::enableDGTiming(bool enable) {
    timingEnabled() = enable;
}
