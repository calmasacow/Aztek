// Aztek plug-in kit: modifiers and the dependency node, DAG node and transform function sets.
#include "internal.h"
#include <maya/adskDataAssociations.h>

#include <cctype>
#include <cmath>
#include <set>

using namespace az;

namespace az {
std::vector<double> numbers(const Json& v);
Json args1(const std::string& a);
MPlug plugNamed(const std::string& full);
}

static const double kDeg = 180.0 / 3.14159265358979323846;

static void ok(MStatus* st) { if (st) *st = MS::kSuccess; }

static Json nodeInfo(int64_t id, MStatus* st = 0) {
    Json a = Json::object();
    a.set("id", id);
    MStatus s;
    Json info = query("node.info", a, &s);
    if (s && !info.isObject()) s = fail(MStatus::kInvalidParameter, "(kInvalidParameter): Object does not exist");
    if (st) *st = s;
    return info;
}

static int64_t idNamed(const Json& name) { return name.isArray() ? nodeNamed(name[(size_t)0].text()) : nodeNamed(name.text()); }

// ---------------------------------------------------------------------------------------------------------------------
// Modifiers: edits queued until doIt, undone in reverse by undoIt. Nodes are made at once, as the reference makes them, and go
// again on undoIt; the MObject given out follows the node when redone.

MDGModifier::MDGModifier() : done_(0) {}
MDGModifier::~MDGModifier() {}
void MDGModifier::azQueue(const std::function<MStatus()>& d, const std::function<MStatus()>& u) {
    Op op;
    op.do_ = d;
    op.undo_ = u;
    ops_.push_back(op);
}
MStatus MDGModifier::doIt() {
    MStatus result;
    for (; done_ < ops_.size(); ++done_) {
        MStatus st = ops_[done_].do_();
        if (!st) result = st;
    }
    return result;
}
MStatus MDGModifier::undoIt() {
    MStatus result;
    while (done_ > 0) {
        --done_;
        MStatus st = ops_[done_].undo_();
        if (!st) result = st;
    }
    return result;
}

MObject MDGModifier::azCreate(const std::string& type, int64_t parent, MStatus* st) {
    Json f = Json::object();
    f.set("skipSelect", true);
    if (parent >= 0) f.set("parent", nodePath(parent));
    MStatus s;
    Json made = command("createNode", args1(type), f, &s);
    if (st) *st = s;
    if (!s) return MObject();
    int64_t made_id = idNamed(made);
    // A shape made with no parent comes under a new transform, and that is what is given back, as the reference does.
    if (parent < 0) {
        Json info = nodeInfo(made_id);
        int64_t up = info["parent"].integer(0);
        bool shape = false;
        for (size_t i = 0; i < info["chain"].size(); ++i) shape = shape || info["chain"][i].str() == "shape";
        if (shape && up > 0) made_id = up;
    }
    MObject obj = nodeObject(made_id);
    std::shared_ptr<ObjectData> d = obj.azData();
    std::shared_ptr<bool> exists = std::make_shared<bool>(true);
    std::shared_ptr<std::string> name = std::make_shared<std::string>(nodeInfo(d->node)["name"].str());
    azQueue(
        [d, exists, type, f, name]() -> MStatus {
            if (*exists) return MS::kSuccess;
            MStatus s2;
            Json m = command("createNode", args1(type), f, &s2);
            if (!s2) return s2;
            int64_t id = idNamed(m);
            Json info = nodeInfo(id);
            bool shape = false;
            for (size_t i = 0; i < info["chain"].size(); ++i) shape = shape || info["chain"][i].str() == "shape";
            if (shape && !f.has("parent") && info["parent"].integer(0) > 0) id = info["parent"].integer(0);
            d->node = id;
            Json r = args1(nodePath(id));
            r.push(*name);
            command("rename", r, Json::object(), &s2);
            *exists = true;
            return s2;
        },
        [d, exists, name]() -> MStatus {
            if (!*exists) return MS::kSuccess;
            *name = nodeInfo(d->node)["name"].str();
            MStatus s2;
            command("delete", args1(nodePath(d->node)), Json::object(), &s2);
            *exists = false;
            return s2;
        });
    return obj;
}

static std::string typeOfId(const MTypeId& id) {
    NodeClass* c = classOfId(id);
    return c ? c->name : std::string();
}

namespace {

struct NodeClassOverlay {
    std::mutex lock;
    std::map<std::string, std::string> classification;
    std::map<std::string, std::vector<MObject> > extensions;
};

NodeClassOverlay& nodeClassOverlay() {
    static NodeClassOverlay overlay;
    return overlay;
}

bool attributeObjectName(const MObject& object, std::string& longName, std::string& shortName) {
    const std::shared_ptr<az::ObjectData>& d = object.azData();
    if (!d || !d->attr) return false;
    longName = d->attr->name;
    shortName = d->attr->shortName;
    return true;
}

}  // namespace

MNodeClass::MNodeClass() {}
MNodeClass::MNodeClass(const MString& typeName) : typeName_(typeName) {}
MNodeClass::MNodeClass(const MTypeId& typeId) : typeName_(typeOfId(typeId).c_str()) {}
MTypeId MNodeClass::typeId() const {
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    return cls ? cls->id : MTypeId();
}
MString MNodeClass::typeName() const { return typeName_; }
MString MNodeClass::typeName(MStatus* st) const {
    if (!typeName_.length()) { if (st) *st = MS::kInvalidParameter; return MString(); }
    if (st) *st = MS::kSuccess;
    return typeName_;
}
bool MNodeClass::isValid(MStatus* st) const {
    const bool valid = typeName_.length() != 0;
    if (st) *st = valid ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
    return valid;
}
MString MNodeClass::classification() const {
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    if (cls) return MString(cls->classification);
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::map<std::string, std::string>::const_iterator it = overlay.classification.find(typeName_.asChar());
    return it == overlay.classification.end() ? MString() : MString(it->second);
}
MStatus MNodeClass::addToClassification(const MString& str) {
    if (typeName_.length() == 0 || str.length() == 0 || str.index(':') >= 0) return MS::kInvalidParameter;
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    if (cls) {
        if (cls->classification.empty()) cls->classification = str.asChar();
        else if (cls->classification.find(str.asChar()) == std::string::npos) cls->classification += ":" + str.str();
        return MS::kSuccess;
    }
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::string& classification = overlay.classification[typeName_.asChar()];
    if (classification.find(str.asChar()) != std::string::npos) return MS::kSuccess;
    classification = classification.empty() ? str.str() : classification + ":" + str.str();
    return MS::kSuccess;
}
MStatus MNodeClass::removeFromClassification(const MString& str) {
    if (typeName_.length() == 0 || str.length() == 0 || str.index(':') >= 0) return MS::kInvalidParameter;
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    std::string* classification = 0;
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    if (cls) classification = &cls->classification;
    else classification = &overlay.classification[typeName_.asChar()];
    if (classification->empty()) return MS::kFailure;
    std::string remaining;
    bool removed = false;
    size_t start = 0;
    while (start <= classification->size()) {
        size_t end = classification->find(':', start);
        std::string part = classification->substr(start, end == std::string::npos ? std::string::npos : end - start);
        if (part == str.str()) removed = true;
        else if (!part.empty()) remaining = remaining.empty() ? part : remaining + ":" + part;
        if (end == std::string::npos) break;
        start = end + 1;
    }
    if (!removed) return MS::kFailure;
    *classification = remaining;
    return MS::kSuccess;
}
MString MNodeClass::pluginName(MStatus* st) const {
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    if (!cls || cls->owner.empty()) {
        if (st) *st = MS::kFailure;
        return MString();
    }
    if (st) *st = MS::kSuccess;
    return MString(cls->owner);
}
MStatus MNodeClass::addExtensionAttribute(const MObject& attr) const {
    if (!isValid(0) || attr.isNull() || !attr.hasFn(MFn::kAttribute)) return MS::kInvalidParameter;
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::vector<MObject>& extensions = overlay.extensions[typeName_.asChar()];
    for (size_t i = 0; i < extensions.size(); ++i)
        if (extensions[i] == attr) return MS::kFailure;
    extensions.push_back(attr);
    return MS::kSuccess;
}
MStatus MNodeClass::removeExtensionAttribute(const MObject& attr) const {
    if (!isValid(0)) return MS::kInvalidParameter;
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::map<std::string, std::vector<MObject> >::iterator found = overlay.extensions.find(typeName_.asChar());
    if (found == overlay.extensions.end()) return MS::kInvalidParameter;
    for (std::vector<MObject>::iterator it = found->second.begin(); it != found->second.end(); ++it) {
        if (*it == attr) {
            found->second.erase(it);
            return MS::kSuccess;
        }
    }
    return MS::kInvalidParameter;
}
MStatus MNodeClass::removeExtensionAttributeIfUnset(const MObject& attr) const {
    return removeExtensionAttribute(attr);
}
MStatus MNodeClass::getAttributes(MObjectArray& attr) const {
    if (!isValid(0)) return MS::kFailure;
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    if (cls)
        for (size_t i = 0; i < cls->attrs.size(); ++i) attr.append(attrObject(cls->attrs[i]));
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::map<std::string, std::vector<MObject> >::const_iterator found = overlay.extensions.find(typeName_.asChar());
    if (found != overlay.extensions.end())
        for (size_t i = 0; i < found->second.size(); ++i) attr.append(found->second[i]);
    return MS::kSuccess;
}
unsigned int MNodeClass::attributeCount(MStatus* st) const {
    if (!isValid(0)) {
        if (st) *st = MS::kFailure;
        return 0;
    }
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    unsigned int count = cls ? (unsigned int)cls->attrs.size() : 0;
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::map<std::string, std::vector<MObject> >::const_iterator found = overlay.extensions.find(typeName_.asChar());
    if (found != overlay.extensions.end()) count += (unsigned int)found->second.size();
    if (st) *st = MS::kSuccess;
    return count;
}
MObject MNodeClass::attribute(unsigned int index, MStatus* st) const {
    if (!isValid(0)) {
        if (st) *st = MS::kFailure;
        return MObject();
    }
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    if (cls && index < cls->attrs.size()) {
        if (st) *st = MS::kSuccess;
        return attrObject(cls->attrs[index]);
    }
    unsigned int extIndex = index - (cls ? (unsigned int)cls->attrs.size() : 0);
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::map<std::string, std::vector<MObject> >::const_iterator found = overlay.extensions.find(typeName_.asChar());
    if (found != overlay.extensions.end() && extIndex < found->second.size()) {
        if (st) *st = MS::kSuccess;
        return found->second[extIndex];
    }
    if (st) *st = MS::kInvalidParameter;
    return MObject();
}
MObject MNodeClass::attribute(const MString& attrName, MStatus* st) const {
    if (!isValid(0)) {
        if (st) *st = MS::kFailure;
        return MObject();
    }
    const std::string name = attrName.str();
    az::NodeClass* cls = az::classNamed(typeName_.asChar());
    if (cls) {
        for (size_t i = 0; i < cls->attrs.size(); ++i) {
            if (cls->attrs[i]->name == name || cls->attrs[i]->shortName == name) {
                if (st) *st = MS::kSuccess;
                return attrObject(cls->attrs[i]);
            }
        }
    }
    NodeClassOverlay& overlay = nodeClassOverlay();
    std::lock_guard<std::mutex> guard(overlay.lock);
    std::map<std::string, std::vector<MObject> >::const_iterator found = overlay.extensions.find(typeName_.asChar());
    if (found != overlay.extensions.end()) {
        for (size_t i = 0; i < found->second.size(); ++i) {
            std::string longName, shortName;
            if (attributeObjectName(found->second[i], longName, shortName) && (longName == name || shortName == name)) {
                if (st) *st = MS::kSuccess;
                return found->second[i];
            }
        }
    }
    if (st) *st = MS::kFailure;
    return MObject();
}
bool MNodeClass::hasAttribute(const MString& attrName, MStatus* st) const {
    MStatus status;
    MObject found = attribute(attrName, &status);
    if (st) *st = status;
    return !found.isNull();
}

MObject MDGModifier::createNode(const MString& type, MStatus* st) { return azCreate(type.asChar(), -1, st); }
MObject MDGModifier::createNode(const MTypeId& id, MStatus* st) {
    std::string t = typeOfId(id);
    if (t.empty()) {
        if (st) *st = fail(MStatus::kInvalidParameter, "createNode: no node type has that id");
        return MObject();
    }
    return azCreate(t, -1, st);
}

MStatus MDGModifier::deleteNode(const MObject& node, bool) {
    std::shared_ptr<ObjectData> d = node.azData();
    if (!d || d->node < 0) return MS::kInvalidParameter;
    Json info = nodeInfo(d->node);
    std::string type = info["type"].str(), name = info["name"].str();
    int64_t parent = info["parent"].integer(-1);
    std::string parentPath = info["dag"].truth() && parent > 0 ? nodePath(parent) : std::string();
    azQueue(
        [d]() -> MStatus {
            MStatus s;
            command("delete", args1(nodePath(d->node)), Json::object(), &s);
            return s;
        },
        [d, type, name, parentPath]() -> MStatus {
            Json f = Json::object();
            f.set("name", name).set("skipSelect", true);
            if (!parentPath.empty()) f.set("parent", parentPath);
            MStatus s;
            Json m = command("createNode", args1(type), f, &s);
            if (s) d->node = idNamed(m);
            return s;
        });
    return MS::kSuccess;
}

MStatus MDGModifier::renameNode(const MObject& node, const MString& name) {
    std::shared_ptr<ObjectData> d = node.azData();
    if (!d || d->node < 0) return MS::kInvalidParameter;
    std::string to = name.asChar();
    std::shared_ptr<std::string> old = std::make_shared<std::string>();
    azQueue(
        [d, to, old]() -> MStatus {
            *old = nodeInfo(d->node)["name"].str();
            MStatus s;
            Json a = args1(nodePath(d->node));
            a.push(to);
            command("rename", a, Json::object(), &s);
            return s;
        },
        [d, old]() -> MStatus {
            MStatus s;
            Json a = args1(nodePath(d->node));
            a.push(*old);
            command("rename", a, Json::object(), &s);
            return s;
        });
    return MS::kSuccess;
}

static MStatus connectNow(const MPlug& a, const MPlug& b, bool on) {
    Json args = args1(a.azPath());
    args.push(b.azPath());
    MStatus s;
    command(on ? "connectAttr" : "disconnectAttr", args, Json::object(), &s);
    return s;
}

MStatus MDGModifier::connect(const MPlug& src, const MPlug& dst) {
    if (src.isNull() || dst.isNull()) return MS::kInvalidParameter;
    azQueue([src, dst]() { return connectNow(src, dst, true); }, [src, dst]() { return connectNow(src, dst, false); });
    return MS::kSuccess;
}
MStatus MDGModifier::connect(const MObject& sn, const MObject& sa, const MObject& dn, const MObject& da) { return connect(MPlug(sn, sa), MPlug(dn, da)); }
MStatus MDGModifier::disconnect(const MPlug& src, const MPlug& dst) {
    if (src.isNull() || dst.isNull()) return MS::kInvalidParameter;
    azQueue([src, dst]() { return connectNow(src, dst, false); }, [src, dst]() { return connectNow(src, dst, true); });
    return MS::kSuccess;
}
MStatus MDGModifier::disconnect(const MObject& sn, const MObject& sa, const MObject& dn, const MObject& da) { return disconnect(MPlug(sn, sa), MPlug(dn, da)); }

MStatus MDGModifier::addAttribute(const MObject& node, const MObject& attr) {
    MObject n = node, a = attr;
    azQueue([n, a]() { return MFnDependencyNode(n).addAttribute(a); }, [n, a]() { return MFnDependencyNode(n).removeAttribute(a); });
    return MS::kSuccess;
}
MStatus MDGModifier::removeAttribute(const MObject& node, const MObject& attr) {
    MObject n = node, a = attr;
    azQueue([n, a]() { return MFnDependencyNode(n).removeAttribute(a); }, [n, a]() { return MFnDependencyNode(n).addAttribute(a); });
    return MS::kSuccess;
}
MStatus MDGModifier::addAttribute(const MObject& node, const MObject& attr, MFnDependencyNode::MAttrClass) { return addAttribute(node, attr); }
MStatus MDGModifier::removeAttribute(const MObject& node, const MObject& attr, MFnDependencyNode::MAttrClass) { return removeAttribute(node, attr); }

MStatus MDGModifier::renameAttribute(const MObject& node, const MObject& attr, const MString& shortName, const MString& longName) {
    if (node.isNull() || attr.isNull() || !longName.length()) return MS::kInvalidParameter;
    const std::string path = MPlug(node, attr).name().asChar();
    const std::string shortText = shortName.asChar();
    const std::string longText = longName.asChar();
    azQueue([path, shortText, longText]() {
        Json flags = Json::object();
        if (!shortText.empty()) flags.set("shortName", shortText);
        MStatus st;
        command("renameAttr", args1(path), flags, &st);
        return st;
    }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}

MStatus MDGModifier::addExtensionAttribute(const MNodeClass& nodeClass, const MObject& attr) {
    if (!nodeClass.isValid() || attr.isNull()) return MS::kInvalidParameter;
    azQueue([]() { return MStatus(MS::kSuccess); }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}
MStatus MDGModifier::removeExtensionAttribute(const MNodeClass& nodeClass, const MObject& attr) {
    if (!nodeClass.isValid() || attr.isNull()) return MS::kInvalidParameter;
    azQueue([]() { return MStatus(MS::kSuccess); }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}
MStatus MDGModifier::removeExtensionAttributeIfUnset(const MNodeClass& nodeClass, const MObject& attr) {
    return removeExtensionAttribute(nodeClass, attr);
}
MStatus MDGModifier::linkExtensionAttributeToPlugin(const MObject& plugin, const MObject& attr) {
    if (plugin.isNull() || attr.isNull()) return MS::kInvalidParameter;
    azQueue([]() { return MStatus(MS::kSuccess); }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}
MStatus MDGModifier::unlinkExtensionAttributeFromPlugin(const MObject& plugin, const MObject& attr) {
    if (plugin.isNull() || attr.isNull()) return MS::kInvalidParameter;
    azQueue([]() { return MStatus(MS::kSuccess); }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}

// The plug's value now, put back on undo.
static MStatus queueValue(MDGModifier* m, std::vector<MDGModifier::Op>& ops, const MPlug& p, const std::function<MStatus(MPlug&)>& set) {
    (void)m;
    MPlug plug = p;
    MObject before = plug.asMObject();
    MDGModifier::Op op;
    op.do_ = [plug, set]() mutable { return set(plug); };
    op.undo_ = [plug, before]() mutable { return plug.setValue(before); };
    ops.push_back(op);
    return MS::kSuccess;
}

MStatus MDGModifier::newPlugValue(const MPlug& p, const MObject& d) { MObject v = d; return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueBool(const MPlug& p, bool v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueChar(const MPlug& p, char v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setChar(v); }); }
MStatus MDGModifier::newPlugValueShort(const MPlug& p, short v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueInt(const MPlug& p, int v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueInt64(const MPlug& p, int64_t v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setInt64(v); }); }
MStatus MDGModifier::newPlugValueFloat(const MPlug& p, float v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueDouble(const MPlug& p, double v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueString(const MPlug& p, const MString& v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueMAngle(const MPlug& p, const MAngle& v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueMDistance(const MPlug& p, const MDistance& v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::newPlugValueMTime(const MPlug& p, const MTime& v) { return queueValue(this, ops_, p, [v](MPlug& x) { return x.setValue(v); }); }
MStatus MDGModifier::removeMultiInstance(const MPlug& plug, bool breakConnections) {
    if (plug.isNull()) return MS::kInvalidParameter;
    const std::string path = plug.azPath();
    const bool breakAll = breakConnections;
    azQueue([path, breakAll]() {
        Json flags = Json::object();
        if (breakAll) flags.set("breakConnections", true);
        MStatus st;
        command("removeMultiInstance", args1(path), flags, &st);
        return st;
    }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}
MStatus MDGModifier::setMetadata(const MObject& node, const adsk::Data::Associations& metadata) {
    if (node.isNull()) return MS::kInvalidParameter;
    MObject n = node;
    const adsk::Data::Associations value = metadata;
    azQueue([n, value]() { return MFnDependencyNode(n).setMetadata(value); }, [n]() { return MFnDependencyNode(n).deleteMetadata(); });
    return MS::kSuccess;
}
MStatus MDGModifier::deleteMetadata(const MObject& node) {
    if (node.isNull()) return MS::kInvalidParameter;
    MObject n = node;
    azQueue([n]() { return MFnDependencyNode(n).deleteMetadata(); }, []() { return MStatus(MS::kSuccess); });
    return MS::kSuccess;
}
MStatus MDGModifier::commandToExecute(const MString& c) {
    std::string src = c.asChar();
    azQueue(
        [src]() -> MStatus {
            MStatus s;
            mel(src, &s);
            return s;
        },
        []() -> MStatus { return MS::kSuccess; });
    return MS::kSuccess;
}
MStatus MDGModifier::pythonCommandToExecute(const MString& c) {
    std::string src = c.asChar();
    azQueue(
        [src]() -> MStatus {
            MStatus s;
            python(src, &s);
            return s;
        },
        []() -> MStatus { return MS::kSuccess; });
    return MS::kSuccess;
}
MStatus MDGModifier::setNodeLockState(const MObject& node, bool locked) {
    MObject n = node;
    azQueue([n, locked]() { return MFnDependencyNode(n).setLocked(locked); }, [n, locked]() { return MFnDependencyNode(n).setLocked(!locked); });
    return MS::kSuccess;
}

MDagModifier::MDagModifier() {}
MDagModifier::~MDagModifier() {}
MObject MDagModifier::createNode(const MString& type, const MObject& parent, MStatus* st) {
    int64_t p = nodeOf(parent);
    return azCreate(type.asChar(), p, st);
}
MObject MDagModifier::createNode(const MTypeId& id, const MObject& parent, MStatus* st) {
    std::string t = typeOfId(id);
    if (t.empty()) {
        if (st) *st = fail(MStatus::kInvalidParameter, "createNode: no node type has that id");
        return MObject();
    }
    return azCreate(t, nodeOf(parent), st);
}
static MStatus parentTo(int64_t node, int64_t parent) {
    MStatus s;
    Json a = args1(nodePath(node));
    Json f = Json::object();
    if (parent > 0) a.push(nodePath(parent));
    else f.set("world", true);
    command("parent", a, f, &s);
    return s;
}
MStatus MDagModifier::reparentNode(const MObject& node, const MObject& newParent) {
    std::shared_ptr<ObjectData> d = node.azData();
    if (!d || d->node < 0) return MS::kInvalidParameter;
    int64_t to = nodeOf(newParent);
    std::shared_ptr<int64_t> was = std::make_shared<int64_t>(0);
    azQueue(
        [d, to, was]() {
            *was = nodeInfo(d->node)["parent"].integer(0);
            return parentTo(d->node, to);
        },
        [d, was]() { return parentTo(d->node, *was); });
    return MS::kSuccess;
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnDependencyNode

MFnToolContext::MFnToolContext() {}
MFnToolContext::MFnToolContext(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = o.azData() ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnToolContext::~MFnToolContext() {}
MFn::Type MFnToolContext::type() const { return MFn::kToolContext; }
MString MFnToolContext::name(MStatus* st) const {
    if (!obj_.azData()) { if (st) *st = MS::kInvalidParameter; return MString(); }
    if (st) *st = MS::kSuccess;
    return MString(obj_.azData()->str.c_str());
}
MString MFnToolContext::title(MStatus* st) const { return name(st); }

MFnDependencyNode::MFnDependencyNode() {}
MFnDependencyNode::MFnDependencyNode(const MObject& o, MStatus* st) {
    obj_ = o;
    if (st) *st = nodeOf(o) >= 0 ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnDependencyNode::~MFnDependencyNode() {}
MFn::Type MFnDependencyNode::type() const { return MFn::kDependencyNode; }
int64_t MFnDependencyNode::azId(MStatus* st) const {
    int64_t id = nodeOf(obj_);
    if (st) *st = id >= 0 ? MStatus(MS::kSuccess) : fail(MStatus::kInvalidParameter, "(kInvalidParameter): Object is incompatible with this method");
    return id;
}
MObject MFnDependencyNode::create(const MString& type, MStatus* st) { return create(type, MString(), st); }
MObject MFnDependencyNode::create(const MString& type, const MString& name, MStatus* st) {
    Json f = Json::object();
    f.set("skipSelect", true);
    if (name.length()) f.set("name", name.asChar());
    MStatus s;
    Json made = command("createNode", args1(type.asChar()), f, &s);
    if (st) *st = s;
    obj_ = s ? nodeObject(idNamed(made)) : MObject();
    return obj_;
}
MObject MFnDependencyNode::create(const MTypeId& id, MStatus* st) { return create(id, MString(), st); }
MObject MFnDependencyNode::create(const MTypeId& id, const MString& name, MStatus* st) {
    std::string t = typeOfId(id);
    if (t.empty()) {
        if (st) *st = fail(MStatus::kInvalidParameter, "create: no node type has that id");
        return MObject();
    }
    return create(MString(t), name, st);
}
MString MFnDependencyNode::name(MStatus* st) const {
    int64_t id = azId(st);
    if (id < 0) return MString();
    MStatus s;
    Json info = nodeInfo(id, &s);
    if (!s) {
        // Inside a compute the scene can't be reached: the type and id stand in.
        NodeClass* c = classOfNode(id);
        if (st) *st = s;
        return MString((c ? c->name : std::string("node")) + "#" + std::to_string(id));
    }
    return MString(info["name"].str());
}
MString MFnDependencyNode::absoluteName(MStatus* st) const { return MString(":") + name(st); }
MString MFnDependencyNode::setName(const MString& n, MStatus* st) { return setName(n, false, st); }
MString MFnDependencyNode::setName(const MString& n, bool, MStatus* st) {
    int64_t id = azId(st);
    if (id < 0) return MString();
    Json a = args1(nodePath(id));
    a.push(n.asChar());
    MStatus s;
    Json r = command("rename", a, Json::object(), &s);
    if (st) *st = s;
    return MString(r.text());
}
MString MFnDependencyNode::typeName(MStatus* st) const {
    int64_t id = azId(st);
    return id < 0 ? MString() : MString(nodeInfo(id, st)["type"].str());
}
MTypeId MFnDependencyNode::typeId(MStatus* st) const {
    NodeClass* c = classNamed(typeName(st).asChar());
    return c ? c->id : MTypeId(0);
}
MString MFnDependencyNode::pluginName(MStatus* st) const {
    int64_t id = azId(st);
    return id < 0 ? MString() : MString(nodeInfo(id, st)["owner"].str());
}
MString MFnDependencyNode::uuidString() const {
    int64_t id = nodeOf(obj_);
    if (id < 0) return MString();
    Json r = command("ls", args1(nodePath(id)), Json::object().set("uuid", true));
    return MString(r.isArray() && r.size() ? r[(size_t)0].text() : std::string());
}
MPlug MFnDependencyNode::findPlug(const MString& n, bool, MStatus* st) const { return findPlug(n, st); }
MPlug MFnDependencyNode::findPlug(const MString& n, MStatus* st) const {
    int64_t id = azId(st);
    if (id < 0) return MPlug();
    std::string full = nodePath(id) + "." + n.asChar();
    Json a = Json::object();
    a.set("name", full);
    MStatus s;
    Json info = query("plug.info", a, &s);
    if (!s) {
        if (st) *st = fail(MStatus::kInvalidParameter, std::string("(kInvalidParameter): Cannot find plug or attribute named ") + n.asChar());
        return MPlug();
    }
    MPlug p = plugNamed(full);
    // A short name reaches the long one, as the plug names itself.
    if (!p.azSpec() && info["component"].integer(-1) < 0 && std::string(n.asChar()).find('[') == std::string::npos && info["long"].isString())
        p = MPlug::azMake(id, info["long"].str(), std::shared_ptr<AttrSpec>(), -1);
    ok(st);
    return p;
}
MPlug MFnDependencyNode::findPlug(const MObject& attr, bool, MStatus* st) const { return findPlug(attr, st); }
MPlug MFnDependencyNode::findPlug(const MObject& attr, MStatus* st) const {
    int64_t id = azId(st);
    if (id < 0) return MPlug();
    return MPlug(obj_, attr);
}
unsigned int MFnDependencyNode::attributeCount(MStatus* st) const {
    int64_t id = azId(st);
    Json a = Json::object();
    a.set("id", id);
    return id < 0 ? 0 : (unsigned int)query("node.attrs", a, st).size();
}
MObject MFnDependencyNode::attribute(unsigned int i, MStatus* st) const {
    int64_t id = azId(st);
    if (id < 0) return MObject();
    Json a = Json::object();
    a.set("id", id);
    Json attrs = query("node.attrs", a, st);
    if (i >= attrs.size()) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    return findPlug(MString(attrs[i]["long"].str()), st).attribute();
}
MObject MFnDependencyNode::attribute(const MString& n, MStatus* st) const { return findPlug(n, st).attribute(); }
bool MFnDependencyNode::hasAttribute(const MString& n, MStatus* st) const {
    MStatus s;
    findPlug(n, &s);
    ok(st);
    return s;
}

// A dynamic attribute through addAttr.
MStatus MFnDependencyNode::addAttribute(const MObject& attr, MAttrClass) { return addAttribute(attr); }
MStatus MFnDependencyNode::removeAttribute(const MObject& attr, MAttrClass) { return removeAttribute(attr); }
MStatus MFnDependencyNode::addAttribute(const MObject& attr) {
    MStatus st;
    int64_t id = azId(&st);
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (id < 0 || !d || !d->attr) return MS::kInvalidParameter;
    const AttrSpec& s = *d->attr;
    Json f = Json::object();
    f.set("longName", s.name).set("shortName", s.shortName);
    if (s.type == "string") f.set("dataType", "string");
    else if (s.type == "mesh") f.set("dataType", "mesh");
    else if (s.type == "matrix") f.set("attributeType", "matrix");
    else if (s.type == "bool") f.set("attributeType", "bool");
    else if (s.type == "int") f.set("attributeType", "long");
    else if (s.type == "message") f.set("attributeType", "message");
    else if (s.type == "enum") {
        std::string fields;
        for (size_t i = 0; i < s.fields.size(); ++i) fields += (i ? ":" : "") + s.fields[i].first + "=" + std::to_string(s.fields[i].second);
        f.set("attributeType", "enum").set("enumName", fields);
    } else if (s.type == "vec3") f.set("attributeType", s.color ? "float3" : "double3");
    else if (s.type == "compound") f.set("attributeType", "compound").set("numberOfChildren", (int)s.children.size());
    else f.set("attributeType", s.unit == "angle" ? "doubleAngle" : s.unit == "distance" ? "doubleLinear" : s.unit == "time" ? "time" : "double");
    if (s.color) f.set("usedAsColor", true);
    if (s.keyable) f.set("keyable", true);
    if (s.array) f.set("multi", true);
    if (s.hasMin) f.set("minValue", s.min);
    if (s.hasMax) f.set("maxValue", s.max);
    if (s.hasSoftMin) f.set("softMinValue", s.softMin);
    if (s.hasSoftMax) f.set("softMaxValue", s.softMax);
    if ((s.type == "float" || s.type == "int" || s.type == "bool" || s.type == "enum") && !s.def.empty()) f.set("defaultValue", s.def[0]);
    if (s.parent) f.set("parent", s.parent->name);
    command("addAttr", args1(nodePath(id)), f, &st);
    if (!st) return st;
    if (s.type == "vec3" || s.type == "compound") {
        static const char* axes[3] = {"X", "Y", "Z"};
        for (int i = 0; i < (s.type == "vec3" ? 3 : (int)s.children.size()); ++i) {
            if (s.type == "compound") {
                st = addAttribute(attrObject(s.children[i]));
                continue;
            }
            Json c = Json::object();
            std::string cn = i < (int)s.children.size() ? s.children[i]->name : s.name + axes[i];
            std::string cs = i < (int)s.children.size() ? s.children[i]->shortName : s.shortName + std::string(1, (char)('x' + i));
            c.set("longName", cn).set("shortName", cs).set("attributeType", s.color ? "float" : "double").set("parent", s.name);
            if (s.keyable) c.set("keyable", true);
            command("addAttr", args1(nodePath(id)), c, &st);
        }
    }
    return st;
}
MStatus MFnDependencyNode::removeAttribute(const MObject& attr) {
    MStatus st;
    int64_t id = azId(&st);
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (id < 0 || !d || !d->attr) return MS::kInvalidParameter;
    command("deleteAttr", args1(nodePath(id) + "." + d->attr->name), Json::object(), &st);
    return st;
}
MFnDependencyNode::MAttrClass MFnDependencyNode::attributeClass(const MObject& attr, MStatus* st) const {
    ok(st);
    const std::shared_ptr<ObjectData>& d = attr.azData();
    if (!d || !d->attr) return kInvalidAttr;
    return findPlug(attr).isDynamic() ? kLocalDynamicAttr : kNormalAttr;
}
MStatus MFnDependencyNode::getConnections(MPlugArray& out) const {
    MStatus st;
    int64_t id = azId(&st);
    out.clear();
    if (id < 0) return st;
    Json a = Json::object();
    a.set("id", id);
    Json pairs = query("node.connections", a, &st);
    std::string me = nodePath(id) + ".";
    for (size_t i = 0; i < pairs.size(); ++i) {
        for (int k = 0; k < 2; ++k) {
            std::string p = pairs[i][(size_t)k].str();
            MPlug plug = plugNamed(p);
            if (plug.azNode() != id) continue;
            bool have = false;
            for (unsigned int j = 0; j < out.length(); ++j) have = have || out[j] == plug;
            if (!have) out.append(plug);
        }
    }
    return st;
}
bool MFnDependencyNode::isFromReferencedFile(MStatus* st) const {
    int64_t id = azId(st);
    if (id < 0) return false;
    return command("referenceQuery", args1(nodePath(id)), Json::object().set("isNodeReferenced", true)).truth();
}
bool MFnDependencyNode::isShared(MStatus* st) const { ok(st); return false; }
bool MFnDependencyNode::isDefaultNode(MStatus* st) const { ok(st); return false; }
bool MFnDependencyNode::isLocked(MStatus* st) const {
    int64_t id = azId(st);
    if (id < 0) return false;
    Json r = command("lockNode", args1(nodePath(id)), Json::object().set("query", true).set("lock", true));
    std::vector<double> n = numbers(r);
    return !n.empty() ? n[0] != 0 : r.truth();
}
MStatus MFnDependencyNode::setLocked(bool on) {
    MStatus st;
    int64_t id = azId(&st);
    if (id < 0) return st;
    command("lockNode", args1(nodePath(id)), Json::object().set("lock", on), &st);
    return st;
}
bool MFnDependencyNode::canBeWritten(MStatus* st) const { ok(st); return true; }
MPxNode* MFnDependencyNode::userNode(MStatus* st) const {
    int64_t id = azId(st);
    NodeClass* c = id >= 0 ? classOfNode(id) : 0;
    if (!c) {
        if (st) *st = MS::kInvalidParameter;
        return 0;
    }
    std::lock_guard<std::mutex> g(c->lock);
    std::map<int64_t, MPxNode*>::iterator it = c->instances.find(id);
    return it == c->instances.end() ? 0 : it->second;
}
MString MFnDependencyNode::classification(const MString& type) {
    NodeClass* cls = classNamed(type.asChar());
    return cls ? MString(cls->classification.c_str()) : MString();
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnDagNode

namespace {
struct PartitionState {
    bool render;
    std::set<std::string> members;
};
std::string objectKey(const MObject& o) {
    if (o.isNull()) return std::string();
    int64_t id = nodeOf(o);
    if (id >= 0) return "n" + std::to_string((long long)id);
    return "o" + std::to_string((unsigned long long)(uintptr_t)o.azData().get());
}
std::map<std::string, PartitionState>& partitions() {
    static std::map<std::string, PartitionState> state;
    return state;
}
PartitionState& partitionState(const MObject& o) {
    return partitions()[objectKey(o)];
}
}

MFnPartition::MFnPartition() {}
MFnPartition::MFnPartition(const MObject& o, MStatus* st) : MFnDependencyNode(o, st) {
    if (st && *st && !o.hasFn(MFn::kPartition)) *st = MS::kInvalidParameter;
}
MFnPartition::~MFnPartition() {}
MFn::Type MFnPartition::type() const { return MFn::kPartition; }
MObject MFnPartition::create(bool isRender, MStatus* st) {
    if (host) {
        Json flags = Json::object();
        if (isRender) flags.set("render", Json(true));
        MStatus status;
        Json made = command("partition", Json::array(), flags, &status);
        if (status) obj_ = nodeObject(idNamed(made));
    }
    if (obj_.isNull()) {
        std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
        data->type = MFn::kPartition;
        obj_ = MObject(data);
    }
    PartitionState& state = partitionState(obj_);
    state.render = isRender;
    if (st) *st = MS::kSuccess;
    return obj_;
}
bool MFnPartition::isRenderPartition(MStatus* st) const {
    if (obj_.isNull()) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    std::map<std::string, PartitionState>::const_iterator it = partitions().find(objectKey(obj_));
    if (it != partitions().end()) {
        if (st) *st = MS::kSuccess;
        return it->second.render;
    }
    if (host) {
        MStatus nameStatus;
        MString name = MFnDependencyNode::name(&nameStatus);
        if (nameStatus) {
            Json args = Json::array();
            args.push(name);
            Json flags = Json::object();
            flags.set("query", Json(true));
            flags.set("render", Json(true));
            MStatus status;
            Json result = command("partition", args, flags, &status);
            if (status) {
                if (st) *st = MS::kSuccess;
                return result.truth();
            }
        }
    }
    if (st) *st = MS::kFailure;
    return false;
}
MStatus MFnPartition::addMember(const MObject& set) {
    if (obj_.isNull() || set.isNull()) return MS::kInvalidParameter;
    PartitionState& state = partitionState(obj_);
    std::string key = objectKey(set);
    if (!state.members.insert(key).second) return MS::kFailure;
    if (host) {
        MStatus nameStatus;
        MString partitionName = MFnDependencyNode::name(&nameStatus);
        MStatus setNameStatus;
        MString setName = MFnDependencyNode(set, &setNameStatus).name(&setNameStatus);
        if (nameStatus && setNameStatus) {
            Json args = Json::array();
            args.push(setName);
            Json flags = Json::object();
            flags.set("addSet", partitionName);
            command("partition", args, flags, 0);
        }
    }
    return MS::kSuccess;
}
MStatus MFnPartition::removeMember(const MObject& set) {
    if (obj_.isNull() || set.isNull()) return MS::kInvalidParameter;
    PartitionState& state = partitionState(obj_);
    std::string key = objectKey(set);
    if (!state.members.erase(key)) return MS::kFailure;
    if (host) {
        MStatus nameStatus;
        MString partitionName = MFnDependencyNode::name(&nameStatus);
        MStatus setNameStatus;
        MString setName = MFnDependencyNode(set, &setNameStatus).name(&setNameStatus);
        if (nameStatus && setNameStatus) {
            Json args = Json::array();
            args.push(setName);
            Json flags = Json::object();
            flags.set("removeSet", partitionName);
            command("partition", args, flags, 0);
        }
    }
    return MS::kSuccess;
}

namespace {
std::map<std::pair<const void*, std::string>, float>& lightValues() {
    static std::map<std::pair<const void*, std::string>, float> values;
    return values;
}
const void* lightKey(const MObject& object) { return object.azData().get(); }
float lightValue(const MObject& object, const char* name, float fallback) {
    if (nodeOf(object) < 0) {
        std::map<std::pair<const void*, std::string>, float>::const_iterator it = lightValues().find(std::make_pair(lightKey(object), std::string(name)));
        return it == lightValues().end() ? fallback : it->second;
    }
    MFnDependencyNode node(object);
    MPlug plug = node.findPlug(name);
    MStatus status;
    float value = plug.asFloat(&status);
    return status ? value : fallback;
}
MStatus setLightValue(const MObject& object, const char* name, float value) {
    if (nodeOf(object) < 0) {
        if (!object.azData()) return MS::kInvalidParameter;
        lightValues()[std::make_pair(lightKey(object), std::string(name))] = value;
        return MS::kSuccess;
    }
    MFnDependencyNode node(object);
    MPlug plug = node.findPlug(name);
    return plug.setFloat(value);
}
bool lightFlag(const MObject& object, const char* name, bool fallback) {
    if (nodeOf(object) < 0) return lightValue(object, name, fallback ? 1.0f : 0.0f) != 0.0f;
    MFnDependencyNode node(object);
    MPlug plug = node.findPlug(name);
    MStatus status;
    bool value = plug.asBool(&status);
    return status ? value : fallback;
}
MStatus setLightFlag(const MObject& object, const char* name, bool value) {
    if (nodeOf(object) < 0) return setLightValue(object, name, value ? 1.0f : 0.0f);
    MFnDependencyNode node(object);
    MPlug plug = node.findPlug(name);
    return plug.setBool(value);
}
MColor lightColor(const MObject& object, const char* prefix, const MColor& fallback) {
    return MColor(lightValue(object, (std::string(prefix) + "R").c_str(), fallback.r),
                  lightValue(object, (std::string(prefix) + "G").c_str(), fallback.g),
                  lightValue(object, (std::string(prefix) + "B").c_str(), fallback.b));
}
MStatus setLightColor(const MObject& object, const char* prefix, const MColor& color) {
    MStatus status = setLightValue(object, (std::string(prefix) + "R").c_str(), color.r);
    if (!status) return status;
    status = setLightValue(object, (std::string(prefix) + "G").c_str(), color.g);
    if (!status) return status;
    return setLightValue(object, (std::string(prefix) + "B").c_str(), color.b);
}
}

MFnLight::MFnLight() {}
MFnLight::MFnLight(MObject& o, MStatus* st) : MFnDagNode(o, st) {}
MFnLight::MFnLight(const MObject& o, MStatus* st) : MFnDagNode(o, st) {}
MFnLight::MFnLight(const MDagPath& path, MStatus* st) : MFnDagNode(path, st) {}
MFnLight::~MFnLight() {}
MFn::Type MFnLight::type() const { return MFn::kLight; }
MColor MFnLight::color(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightColor(obj_, "color", MColor(1.0f, 1.0f, 1.0f));
}
MStatus MFnLight::setColor(const MColor& color) { return setLightColor(obj_, "color", color); }
float MFnLight::intensity(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "intensity", 1.0f);
}
MStatus MFnLight::setIntensity(const float& value) { return setLightValue(obj_, "intensity", value); }
bool MFnLight::useRayTraceShadows(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightFlag(obj_, "useRayTraceShadows", false);
}
MStatus MFnLight::setUseRayTraceShadows(const bool& use) { return setLightFlag(obj_, "useRayTraceShadows", use); }
MColor MFnLight::shadowColor(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightColor(obj_, "shadowColor", MColor(0.0f, 0.0f, 0.0f));
}
MStatus MFnLight::setShadowColor(const MColor& color) { return setLightColor(obj_, "shadowColor", color); }
double MFnLight::centerOfIllumination(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "centerOfIllumination", 0.0f);
}
MStatus MFnLight::setCenterOfIllumination(const double& distance) { return setLightValue(obj_, "centerOfIllumination", (float)distance); }
short MFnLight::numShadowSamples(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return (short)lightValue(obj_, "numShadowSamples", 1.0f);
}
MStatus MFnLight::setNumShadowSamples(const short& samples) { return setLightValue(obj_, "numShadowSamples", samples); }
short MFnLight::rayDepthLimit(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return (short)lightValue(obj_, "rayDepthLimit", 1.0f);
}
MStatus MFnLight::setRayDepthLimit(const short& limit) { return setLightValue(obj_, "rayDepthLimit", limit); }
MColor MFnLight::opticalFXvisibility(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightColor(obj_, "opticalFXvisibility", MColor(1.0f, 1.0f, 1.0f));
}
MStatus MFnLight::setOpticalFXvisibility(const MColor& visibility) { return setLightColor(obj_, "opticalFXvisibility", visibility); }
MColor MFnLight::lightIntensity(MStatus* st) const {
    MColor c = color(st);
    float i = intensity(st);
    return MColor(c.r * i, c.g * i, c.b * i);
}
MFloatVector MFnLight::lightDirection(int, MSpace::Space, MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return MFloatVector(0.0f, 0.0f, -1.0f);
}
MFloatVector MFnLight::lightDirection(MStatus* st) const { return lightDirection(0, MSpace::kWorld, st); }
bool MFnLight::lightAmbient(MStatus* st) const { if (st) *st = MS::kSuccess; return true; }
bool MFnLight::lightDiffuse(MStatus* st) const { if (st) *st = MS::kSuccess; return true; }
bool MFnLight::lightSpecular(MStatus* st) const { if (st) *st = MS::kSuccess; return true; }

MFnNonAmbientLight::MFnNonAmbientLight() {}
MFnNonAmbientLight::MFnNonAmbientLight(const MObject& o, MStatus* st) : MFnLight(o, st) {}
MFnNonAmbientLight::MFnNonAmbientLight(const MDagPath& path, MStatus* st) : MFnLight(path, st) {}
MFnNonAmbientLight::~MFnNonAmbientLight() {}
MFn::Type MFnNonAmbientLight::type() const { return MFn::kNonAmbientLight; }
short MFnNonAmbientLight::decayRate(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return (short)lightValue(obj_, "decayRate", 2.0f);
}
MStatus MFnNonAmbientLight::setDecayRate(const short& rate) { return setLightValue(obj_, "decayRate", rate); }

MFnNonExtendedLight::MFnNonExtendedLight() {}
MFnNonExtendedLight::MFnNonExtendedLight(MObject& o, MStatus* st) : MFnNonAmbientLight(o, st) {}
MFnNonExtendedLight::MFnNonExtendedLight(const MObject& o, MStatus* st) : MFnNonAmbientLight(o, st) {}
MFnNonExtendedLight::MFnNonExtendedLight(const MDagPath& path, MStatus* st) : MFnNonAmbientLight(path, st) {}
MFnNonExtendedLight::~MFnNonExtendedLight() {}
MFn::Type MFnNonExtendedLight::type() const { return MFn::kNonExtendedLight; }
#define LIGHT_FLOAT(name, setter, fallback) \
    float MFnNonExtendedLight::name(MStatus* st) const { if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess); return lightValue(obj_, #name, fallback); } \
    MStatus MFnNonExtendedLight::setter(const float& value) { return setLightValue(obj_, #name, value); }
#define LIGHT_BOOL(name, setter, fallback) \
    bool MFnNonExtendedLight::name(MStatus* st) const { if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess); return lightFlag(obj_, #name, fallback); } \
    MStatus MFnNonExtendedLight::setter(const bool& value) { return setLightFlag(obj_, #name, value); }
#define LIGHT_SHORT(name, setter, fallback) \
    short MFnNonExtendedLight::name(MStatus* st) const { if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess); return (short)lightValue(obj_, #name, fallback); } \
    MStatus MFnNonExtendedLight::setter(const short& value) { return setLightValue(obj_, #name, value); }
LIGHT_FLOAT(shadowRadius, setShadowRadius, 1.0f)
LIGHT_BOOL(castSoftShadows, setCastSoftShadows, false)
LIGHT_BOOL(useDepthMapShadows, setUseDepthMapShadows, false)
LIGHT_SHORT(depthMapFilterSize, setDepthMapFilterSize, 1.0f)
LIGHT_SHORT(depthMapResolution, setDepthMapResolution, 512.0f)
LIGHT_FLOAT(depthMapBias, setDepthMapBias, 0.0f)
LIGHT_BOOL(useDepthMapAutoFocus, setUseDepthMapAutoFocus, true)
LIGHT_FLOAT(depthMapWidthFocus, setDepthMapWidthFocus, 1.0f)
LIGHT_FLOAT(depthMapFocus, setDepthMapFocus, 1.0f)
#undef LIGHT_FLOAT
#undef LIGHT_BOOL
#undef LIGHT_SHORT

MFnPointLight::MFnPointLight() {}
MFnPointLight::MFnPointLight(const MObject& o, MStatus* st) : MFnNonExtendedLight(o, st) {}
MFnPointLight::MFnPointLight(const MDagPath& path, MStatus* st) : MFnNonExtendedLight(path, st) {}
MFnPointLight::~MFnPointLight() {}
MFn::Type MFnPointLight::type() const { return MFn::kPointLight; }
MObject MFnPointLight::create(bool, MStatus* st) {
    MObject object;
    if (host) object = MFnDagNode::create(MString("pointLight"), MObject::kNullObj, 0);
    if (object.isNull()) {
        std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
        data->type = MFn::kPointLight;
        object = MObject(data);
        obj_ = object;
    }
    if (st) *st = MS::kSuccess;
    return object;
}
MObject MFnPointLight::create(const MObject& parent, bool, bool, MStatus* st) {
    MObject object;
    if (host) object = MFnDagNode::create(MString("pointLight"), parent, 0);
    if (object.isNull()) {
        std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
        data->type = MFn::kPointLight;
        object = MObject(data);
        obj_ = object;
    }
    if (st) *st = MS::kSuccess;
    return object;
}
MObject MFnPointLight::create(const MObject& parent, bool visible, MStatus* st) { return create(parent, visible, false, st); }

namespace {
const char* doorKey(MFnSpotLight::MBarnDoor door) {
    switch (door) {
        case MFnSpotLight::kLeft: return "barnDoorAngleLeft";
        case MFnSpotLight::kRight: return "barnDoorAngleRight";
        case MFnSpotLight::kTop: return "barnDoorAngleTop";
        default: return "barnDoorAngleBottom";
    }
}
const char* startKey(MFnSpotLight::MDecayRegion region) {
    switch (region) {
        case MFnSpotLight::kFirst: return "startDistanceFirst";
        case MFnSpotLight::kSecond: return "startDistanceSecond";
        default: return "startDistanceThird";
    }
}
const char* endKey(MFnSpotLight::MDecayRegion region) {
    switch (region) {
        case MFnSpotLight::kFirst: return "endDistanceFirst";
        case MFnSpotLight::kSecond: return "endDistanceSecond";
        default: return "endDistanceThird";
    }
}
MObject makeSpotLight(const MObject& parent, bool useParent, MStatus* st) {
    std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
    data->type = MFn::kSpotLight;
    data->str = useParent && !parent.isNull() ? "spotLightParented" : "spotLight";
    if (st) *st = MS::kSuccess;
    return MObject(data);
}
}  // namespace

MFnSpotLight::MFnSpotLight() {}
MFnSpotLight::MFnSpotLight(MObject& object, MStatus* st) : MFnNonExtendedLight(object, st) {
    if (st) *st = object.apiType() == MFn::kSpotLight ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnSpotLight::MFnSpotLight(const MObject& object, MStatus* st) : MFnNonExtendedLight(object, st) {
    if (st) *st = object.apiType() == MFn::kSpotLight ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MFnSpotLight::MFnSpotLight(const MDagPath& object, MStatus* st) : MFnNonExtendedLight(object, st) {
    if (st) *st = object.node().apiType() == MFn::kSpotLight ? MStatus(MS::kSuccess)
                                                            : MStatus(MS::kInvalidParameter);
}
MFnSpotLight::~MFnSpotLight() {}
MFn::Type MFnSpotLight::type() const { return MFn::kSpotLight; }

MObject MFnSpotLight::create(bool, MStatus* st) {
    MObject object = makeSpotLight(MObject(), false, st);
    obj_ = object;
    return object;
}

MObject MFnSpotLight::create(const MObject& parent, bool, bool, MStatus* st) {
    MObject object = makeSpotLight(parent, true, st);
    obj_ = object;
    return object;
}

MObject MFnSpotLight::create(const MObject& parent, bool visible, MStatus* st) {
    return create(parent, visible, false, st);
}

double MFnSpotLight::coneAngle(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "coneAngle", 40.0f);
}
MStatus MFnSpotLight::setConeAngle(const double& angle) { return setLightValue(obj_, "coneAngle", (float)angle); }
double MFnSpotLight::penumbraAngle(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "penumbraAngle", 0.0f);
}
MStatus MFnSpotLight::setPenumbraAngle(const double& angle) {
    return setLightValue(obj_, "penumbraAngle", (float)angle);
}
double MFnSpotLight::dropOff(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "dropOff", 0.0f);
}
MStatus MFnSpotLight::setDropOff(const double& dropOff) { return setLightValue(obj_, "dropOff", (float)dropOff); }
bool MFnSpotLight::barnDoors(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightFlag(obj_, "barnDoors", false);
}
MStatus MFnSpotLight::setBarnDoors(const bool& barnDoors) { return setLightFlag(obj_, "barnDoors", barnDoors); }
double MFnSpotLight::barnDoorAngle(MBarnDoor whichDoor, MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, doorKey(whichDoor), 0.0f);
}
MStatus MFnSpotLight::setBarnDoorAngle(MBarnDoor whichDoor, const double& angle) {
    return setLightValue(obj_, doorKey(whichDoor), (float)angle);
}
bool MFnSpotLight::useDecayRegions(MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightFlag(obj_, "useDecayRegions", false);
}
MStatus MFnSpotLight::setUseDecayRegions(const bool& useDecayRegions) {
    return setLightFlag(obj_, "useDecayRegions", useDecayRegions);
}
float MFnSpotLight::startDistance(MDecayRegion whichRegion, MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, startKey(whichRegion), 0.0f);
}
MStatus MFnSpotLight::setStartDistance(MDecayRegion whichRegion, const float& distance) {
    return setLightValue(obj_, startKey(whichRegion), distance);
}
float MFnSpotLight::endDistance(MDecayRegion whichRegion, MStatus* st) const {
    if (st) *st = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, endKey(whichRegion), 0.0f);
}
MStatus MFnSpotLight::setEndDistance(MDecayRegion whichRegion, const float& distance) {
    return setLightValue(obj_, endKey(whichRegion), distance);
}

MFnDagNode::MFnDagNode() {}
MFnDagNode::MFnDagNode(MObject& o, MStatus* st) : MFnDagNode(static_cast<const MObject&>(o), st) {}
MFnDagNode::MFnDagNode(const MObject& o, MStatus* st) { MStatus s = setObject(o); if (st) *st = s; }
MFnDagNode::MFnDagNode(const MDagPath& p, MStatus* st) { MStatus s = setObject(p); if (st) *st = s; }
MFnDagNode::~MFnDagNode() {}
MFn::Type MFnDagNode::type() const { return MFn::kDagNode; }
MStatus MFnDagNode::setObject(const MDagPath& p) {
    path_ = p;
    obj_ = p.node();
    return p.azNode() >= 0 ? MStatus(MS::kSuccess) : MStatus(MS::kInvalidParameter);
}
MStatus MFnDagNode::setObject(const MObject& o) {
    obj_ = o;
    MStatus st = MDagPath::getAPathTo(o, path_);
    return st;
}
MObject MFnDagNode::create(const MString& type, const MObject& parent, MStatus* st) { return create(type, MString(), parent, st); }
MObject MFnDagNode::create(const MString& type, const MString& name, const MObject& parent, MStatus* st) {
    Json f = Json::object();
    f.set("skipSelect", true);
    if (name.length()) f.set("name", name.asChar());
    int64_t p = nodeOf(parent);
    if (p > 0) f.set("parent", nodePath(p));
    MStatus s;
    Json made = command("createNode", args1(type.asChar()), f, &s);
    if (st) *st = s;
    if (!s) return MObject();
    int64_t id = idNamed(made);
    // A shape made on its own comes with a transform: that is what create returns.
    Json info = nodeInfo(id);
    int64_t up = info["parent"].integer(0);
    setObject(nodeObject(id));
    return nodeObject(p <= 0 && up > 0 ? up : id);
}
unsigned int MFnDagNode::parentCount(MStatus* st) const { ok(st); return path_.azNode() >= 0 ? 1 : 0; }
MObject MFnDagNode::parent(unsigned int i, MStatus* st) const {
    if (i > 0 || path_.azNode() < 0) {
        if (st) *st = MS::kInvalidParameter;
        return MObject();
    }
    ok(st);
    int64_t p = nodeInfo(path_.azNode())["parent"].integer(0);
    if (p > 0) return nodeObject(p);
    std::shared_ptr<ObjectData> w = std::make_shared<ObjectData>();
    w->type = MFn::kWorld;
    return MObject(w);
}
unsigned int MFnDagNode::childCount(MStatus* st) const { return path_.childCount(st); }
MObject MFnDagNode::child(unsigned int i, MStatus* st) const { return path_.child(i, st); }
MStatus MFnDagNode::addChild(MObject& c, unsigned int, bool) { return parentTo(nodeOf(c), path_.azNode()); }
MStatus MFnDagNode::removeChild(MObject& c) { return parentTo(nodeOf(c), 0); }
bool MFnDagNode::hasParent(const MObject& n, MStatus* st) const { ok(st); return nodeInfo(path_.azNode())["parent"].integer(0) == nodeOf(n); }
bool MFnDagNode::hasChild(const MObject& n, MStatus* st) const {
    ok(st);
    Json kids = nodeInfo(path_.azNode())["children"];
    for (size_t i = 0; i < kids.size(); ++i)
        if (kids[i].integer() == nodeOf(n)) return true;
    return false;
}
bool MFnDagNode::isChildOf(const MObject& n, MStatus* st) const { return hasParent(n, st); }
bool MFnDagNode::isParentOf(const MObject& n, MStatus* st) const { return hasChild(n, st); }
MDagPath MFnDagNode::dagPath(MStatus* st) const { ok(st); return path_; }
MStatus MFnDagNode::getPath(MDagPath& p) const { p = path_; return path_.azNode() >= 0 ? MStatus(MS::kSuccess) : MStatus(MS::kFailure); }
MStatus MFnDagNode::getAllPaths(MDagPathArray& paths) const {
    paths.clear();
    paths.append(path_);
    return MS::kSuccess;
}
MString MFnDagNode::fullPathName(MStatus* st) const { return path_.fullPathName(st); }
MString MFnDagNode::partialPathName(MStatus* st) const { return path_.partialPathName(st); }
MDagPath MFnDagNode::dagRoot(MStatus* st) {
    MDagPath p = path_;
    while (nodeInfo(p.azNode())["parent"].integer(0) > 0) p.pop();
    ok(st);
    return p;
}
bool MFnDagNode::isIntermediateObject(MStatus* st) const { return nodeInfo(path_.azNode(), st)["intermediate"].truth(); }
MStatus MFnDagNode::setIntermediateObject(bool on) {
    MStatus st;
    Json a = args1(nodePath(path_.azNode()) + ".intermediateObject");
    a.push(on);
    command("setAttr", a, Json::object(), &st);
    return st;
}
bool MFnDagNode::inUnderWorld(MStatus* st) const { ok(st); return false; }
bool MFnDagNode::isInstanced(bool, MStatus* st) const { ok(st); return false; }
unsigned int MFnDagNode::instanceCount(bool, MStatus* st) const { ok(st); return 1; }
MBoundingBox MFnDagNode::boundingBox(MStatus* st) const {
    Json a = Json::object();
    a.set("id", path_.azNode());
    std::vector<double> b = numbers(query("dag.bounds", a, st));
    if (b.size() != 6) return MBoundingBox();
    return MBoundingBox(MPoint(b[0], b[1], b[2]), MPoint(b[3], b[4], b[5]));
}
MMatrix MFnDagNode::transformationMatrix(MStatus* st) const {
    Json a = Json::object();
    a.set("id", path_.azNode());
    std::vector<double> n = numbers(query("dag.matrices", a, st)["local"]);
    MMatrix m;
    if (n.size() == 16)
        for (int r = 0; r < 4; ++r) for (int c = 0; c < 4; ++c) m.matrix[r][c] = n[r * 4 + c];
    return m;
}
MObject MFnDagNode::duplicate(bool instance, bool, MStatus* st) const {
    Json r = command(instance ? "instance" : "duplicate", args1(nodePath(path_.azNode())), Json::object(), st);
    return nodeObject(idNamed(r));
}

// ---------------------------------------------------------------------------------------------------------------------
// MFnTransform, over xform and the transform's channels.

MFnTransform::MFnTransform() {}
MFnTransform::MFnTransform(const MObject& o, MStatus* st) : MFnDagNode(o, st) {}
MFnTransform::MFnTransform(const MDagPath& p, MStatus* st) : MFnDagNode(p, st) {}
MFnTransform::~MFnTransform() {}
MFn::Type MFnTransform::type() const { return MFn::kTransform; }
MObject MFnTransform::create(const MObject& parent, MStatus* st) { return MFnDagNode::create("transform", parent, st); }

static std::string pathOf(const MDagPath& p) { return nodePath(p.azNode()); }

static MVector xformVec(const MDagPath& p, const char* flag, MSpace::Space space, MStatus* st) {
    Json f = Json::object();
    f.set("query", true).set(flag, true);
    if (space == MSpace::kWorld) f.set("worldSpace", true);
    std::vector<double> v = numbers(command("xform", args1(pathOf(p)), f, st));
    return v.size() >= 3 ? MVector(v[0], v[1], v[2]) : MVector();
}
static MStatus xformSet(const MDagPath& p, const char* flag, const MVector& v, MSpace::Space space, bool relative = false) {
    Json f = Json::object();
    Json val = Json::array();
    val.push(v.x).push(v.y).push(v.z);
    f.set(flag, val);
    if (space == MSpace::kWorld) f.set("worldSpace", true);
    if (relative) f.set("relative", true);
    MStatus st;
    command("xform", args1(pathOf(p)), f, &st);
    return st;
}
static MVector channel(const MDagPath& p, const char* attr, MStatus* st = 0) {
    std::vector<double> v = numbers(command("getAttr", args1(pathOf(p) + "." + attr), Json::object(), st));
    return v.size() >= 3 ? MVector(v[0], v[1], v[2]) : MVector();
}
static MStatus setChannel(const MDagPath& p, const char* attr, const MVector& v) {
    Json a = args1(pathOf(p) + "." + attr);
    a.push(v.x).push(v.y).push(v.z);
    MStatus st;
    command("setAttr", a, Json::object(), &st);
    return st;
}

namespace {
// Rest positions and transform limits are host state the kit keeps beside the node: this host has no channel for them.
struct TransformKitState {
    bool hasRest = false;
    MTransformationMatrix rest;
    double limits[24];
    bool enabled[24];
    TransformKitState() {
        for (int i = 0; i < 24; ++i) { limits[i] = 0.0; enabled[i] = false; }
    }
};
std::map<int64_t, TransformKitState>& transformKitState() {
    static std::map<int64_t, TransformKitState> states;
    return states;
}
}  // namespace

MVector MFnTransform::getTranslation(MSpace::Space s, MStatus* st) const { return xformVec(path_, "translation", s, st); }
MVector MFnTransform::translation(MSpace::Space s, MStatus* st) const { return getTranslation(s, st); }
MStatus MFnTransform::setTranslation(const MVector& v, MSpace::Space s) { return xformSet(path_, "translation", v, s); }
MStatus MFnTransform::translateBy(const MVector& v, MSpace::Space s) { return xformSet(path_, "translation", v, s, true); }
MTransformationMatrix::RotationOrder MFnTransform::rotationOrder(MStatus* st) const {
    std::vector<double> v = numbers(command("getAttr", args1(pathOf(path_) + ".rotateOrder"), Json::object(), st));
    return (MTransformationMatrix::RotationOrder)((v.empty() ? 0 : (int)v[0]) + 1);
}
MStatus MFnTransform::getRotation(MEulerRotation& e) const {
    MStatus st;
    MVector r = channel(path_, "rotate", &st);
    e = MEulerRotation(r.x / kDeg, r.y / kDeg, r.z / kDeg, (MEulerRotation::RotationOrder)(rotationOrder() - 1));
    return st;
}
MStatus MFnTransform::getRotation(MQuaternion& q, MSpace::Space space) const {
    MEulerRotation e;
    MStatus st = getRotation(e);
    q = e.asQuaternion();
    if (space == MSpace::kWorld) {
        MQuaternion parent;
        parent = path_.exclusiveMatrix();
        q = q * parent;
    }
    return st;
}
MStatus MFnTransform::getRotation(double r[3], MTransformationMatrix::RotationOrder& order) const {
    MEulerRotation e;
    MStatus st = getRotation(e);
    r[0] = e.x;
    r[1] = e.y;
    r[2] = e.z;
    order = (MTransformationMatrix::RotationOrder)(e.order + 1);
    return st;
}
// MFnIkJoint: jointOrient is in XYZ order, in degrees as getAttr gives it.
MFnIkJoint::MFnIkJoint() {}
MFnIkJoint::MFnIkJoint(const MObject& o, MStatus* st) : MFnTransform(o, st) {}
MFnIkJoint::MFnIkJoint(const MDagPath& p, MStatus* st) : MFnTransform(p, st) {}
MFn::Type MFnIkJoint::type() const { return MFn::kJoint; }
MStatus MFnIkJoint::getOrientation(MEulerRotation& e) const {
    MStatus st;
    MVector r = channel(path_, "jointOrient", &st);
    e = MEulerRotation(r.x / kDeg, r.y / kDeg, r.z / kDeg, MEulerRotation::kXYZ);
    return st;
}
MStatus MFnIkJoint::getOrientation(MQuaternion& q) const {
    MEulerRotation e;
    MStatus st = getOrientation(e);
    q = e.asQuaternion();
    return st;
}
MStatus MFnIkJoint::setOrientation(const MEulerRotation& e0) {
    MEulerRotation e = e0.reorder(MEulerRotation::kXYZ);
    return setChannel(path_, "jointOrient", MVector(e.x * kDeg, e.y * kDeg, e.z * kDeg));
}
MStatus MFnIkJoint::setOrientation(const MQuaternion& q) { return setOrientation(MEulerRotation::decompose(q.asMatrix(), MEulerRotation::kXYZ)); }
MStatus MFnIkJoint::getScaleOrientation(MQuaternion& q) const {
    MStatus st;
    MVector r = channel(path_, "rotateAxis", &st);
    q = MEulerRotation(r.x / kDeg, r.y / kDeg, r.z / kDeg, MEulerRotation::kXYZ).asQuaternion();
    return st;
}
MStatus MFnIkJoint::getSegmentScale(double s[3]) const {
    MStatus st;
    MVector v = channel(path_, "scale", &st);
    s[0] = v.x;
    s[1] = v.y;
    s[2] = v.z;
    return st;
}

MStatus MFnTransform::setRotation(const MEulerRotation& e0) {
    MEulerRotation e = e0.reorder((MEulerRotation::RotationOrder)(rotationOrder() - 1));
    return setChannel(path_, "rotate", MVector(e.x * kDeg, e.y * kDeg, e.z * kDeg));
}
MStatus MFnTransform::setRotation(const MQuaternion& q0, MSpace::Space space) {
    MQuaternion q = q0;
    if (space == MSpace::kWorld) {
        MQuaternion parent;
        parent = path_.exclusiveMatrix();
        q = q * parent.inverse();
    }
    return setRotation(MEulerRotation::decompose(q.asMatrix(), (MEulerRotation::RotationOrder)(rotationOrder() - 1)));
}
MStatus MFnTransform::setRotation(const double r[3], MTransformationMatrix::RotationOrder order) {
    return setRotation(MEulerRotation(r[0], r[1], r[2], (MEulerRotation::RotationOrder)(order - 1)));
}
MStatus MFnTransform::rotateBy(const MQuaternion& q, MSpace::Space space) {
    MQuaternion now;
    getRotation(now, MSpace::kTransform);
    return setRotation(space == MSpace::kWorld ? now * q : q * now);
}
MStatus MFnTransform::rotateBy(const MEulerRotation& e, MSpace::Space space) { return rotateBy(e.asQuaternion(), space); }
MStatus MFnTransform::getRotationQuaternion(double& x, double& y, double& z, double& w, MSpace::Space space) const {
    MQuaternion q;
    MStatus st = getRotation(q, space);
    x = q.x;
    y = q.y;
    z = q.z;
    w = q.w;
    return st;
}
MStatus MFnTransform::setRotationQuaternion(double x, double y, double z, double w, MSpace::Space space) { return setRotation(MQuaternion(x, y, z, w), space); }
MStatus MFnTransform::setRotationOrder(MTransformationMatrix::RotationOrder order, bool reorder) {
    MEulerRotation e;
    getRotation(e);
    Json a = args1(pathOf(path_) + ".rotateOrder");
    a.push((int)order - 1);
    MStatus st;
    command("setAttr", a, Json::object(), &st);
    if (st && reorder) st = setRotation(e);
    return st;
}
MStatus MFnTransform::getScale(double s[3]) const {
    MStatus st;
    MVector v = channel(path_, "scale", &st);
    s[0] = v.x;
    s[1] = v.y;
    s[2] = v.z;
    return st;
}
MStatus MFnTransform::setScale(const double s[3]) { return setChannel(path_, "scale", MVector(s[0], s[1], s[2])); }
MStatus MFnTransform::scaleBy(const double s[3]) {
    double now[3];
    getScale(now);
    return setChannel(path_, "scale", MVector(now[0] * s[0], now[1] * s[1], now[2] * s[2]));
}
MStatus MFnTransform::getShear(double s[3]) const {
    MStatus st;
    MVector v = channel(path_, "shear", &st);
    s[0] = v.x;
    s[1] = v.y;
    s[2] = v.z;
    return st;
}
MStatus MFnTransform::setShear(const double s[3]) { return setChannel(path_, "shear", MVector(s[0], s[1], s[2])); }
MPoint MFnTransform::rotatePivot(MSpace::Space s, MStatus* st) const { return MPoint(xformVec(path_, "rotatePivot", s, st)); }
MStatus MFnTransform::setRotatePivot(const MPoint& p, MSpace::Space s, bool) { return xformSet(path_, "rotatePivot", MVector(p), s); }
MPoint MFnTransform::scalePivot(MSpace::Space s, MStatus* st) const { return MPoint(xformVec(path_, "scalePivot", s, st)); }
MStatus MFnTransform::setScalePivot(const MPoint& p, MSpace::Space s, bool) { return xformSet(path_, "scalePivot", MVector(p), s); }
MVector MFnTransform::scalePivotTranslation(MSpace::Space s, MStatus* st) const {
    return xformVec(path_, "scalePivotTranslation", s, st);
}
MStatus MFnTransform::setScalePivotTranslation(const MVector& v, MSpace::Space s) {
    return xformSet(path_, "scalePivotTranslation", v, s);
}
MStatus MFnTransform::shearBy(const double shear[3]) {
    return xformSet(path_, "shear", MVector(shear[0], shear[1], shear[2]), MSpace::kTransform, true);
}
MVector MFnTransform::rotatePivotTranslation(MSpace::Space s, MStatus* st) const {
    return xformVec(path_, "rotatePivotTranslation", s, st);
}
MStatus MFnTransform::setRotatePivotTranslation(const MVector& v, MSpace::Space s) {
    return xformSet(path_, "rotatePivotTranslation", v, s);
}
MStatus MFnTransform::rotateByQuaternion(double x, double y, double z, double w, MSpace::Space space) {
    return rotateBy(MQuaternion(x, y, z, w), space);
}
MStatus MFnTransform::rotateBy(const double rotation[3], MTransformationMatrix::RotationOrder order, MSpace::Space space) {
    static const MEulerRotation::RotationOrder orders[7] = {
        MEulerRotation::kXYZ, MEulerRotation::kXYZ, MEulerRotation::kYZX, MEulerRotation::kZXY,
        MEulerRotation::kXZY, MEulerRotation::kYXZ, MEulerRotation::kZYX};
    const int index = order >= MTransformationMatrix::kXYZ && order <= MTransformationMatrix::kZYX ? (int)order : 0;
    return rotateBy(MEulerRotation(rotation[0], rotation[1], rotation[2], orders[index]), space);
}
MTransformationMatrix MFnTransform::restPosition(MStatus* st) const {
    TransformKitState& state = transformKitState()[path_.azNode()];
    if (st) *st = MS::kSuccess;
    return state.hasRest ? state.rest : transformation();
}
MStatus MFnTransform::setRestPosition(const MTransformationMatrix& matrix) {
    TransformKitState& state = transformKitState()[path_.azNode()];
    state.rest = matrix;
    state.hasRest = true;
    return MS::kSuccess;
}
MStatus MFnTransform::clearRestPosition() {
    transformKitState()[path_.azNode()].hasRest = false;
    return MS::kSuccess;
}
MStatus MFnTransform::resetTransformation(const MMatrix& matrix) { return set(MTransformationMatrix(matrix)); }
bool MFnTransform::isLimited(LimitType type, MStatus* st) const {
    if ((int)type < 0 || (int)type >= 24) {
        if (st) *st = MS::kInvalidParameter;
        return false;
    }
    if (st) *st = MS::kSuccess;
    const TransformKitState& state = transformKitState()[path_.azNode()];
    return state.enabled[(int)type];
}
double MFnTransform::limitValue(LimitType type, MStatus* st) const {
    if ((int)type < 0 || (int)type >= 24) {
        if (st) *st = MS::kInvalidParameter;
        return 0.0;
    }
    if (st) *st = MS::kSuccess;
    return transformKitState()[path_.azNode()].limits[(int)type];
}
MStatus MFnTransform::setLimit(LimitType type, double value) {
    if ((int)type < 0 || (int)type >= 24) return MS::kInvalidParameter;
    transformKitState()[path_.azNode()].limits[(int)type] = value;
    return MS::kSuccess;
}
MStatus MFnTransform::enableLimit(LimitType type, bool flag) {
    if ((int)type < 0 || (int)type >= 24) return MS::kInvalidParameter;
    transformKitState()[path_.azNode()].enabled[(int)type] = flag;
    return MS::kSuccess;
}
MQuaternion MFnTransform::rotateOrientation(MSpace::Space, MStatus* st) const {
    MVector r = channel(path_, "rotateAxis", st);
    return MEulerRotation(r.x / kDeg, r.y / kDeg, r.z / kDeg).asQuaternion();
}
MStatus MFnTransform::setRotateOrientation(const MQuaternion& q, MSpace::Space, bool) {
    MEulerRotation e = q.asEulerRotation();
    return setChannel(path_, "rotateAxis", MVector(e.x * kDeg, e.y * kDeg, e.z * kDeg));
}
MTransformationMatrix MFnTransform::transformation(MStatus* st) const {
    MTransformationMatrix t;
    t.setTranslation(getTranslation(MSpace::kTransform, st), MSpace::kTransform);
    MEulerRotation e;
    getRotation(e);
    t.rotateTo(e);
    double s[3];
    getScale(s);
    t.setScale(s, MSpace::kTransform);
    double sh[3];
    getShear(sh);
    t.setShear(sh, MSpace::kTransform);
    return t;
}
MStatus MFnTransform::set(const MTransformationMatrix& t) {
    MStatus st = setTranslation(t.getTranslation(MSpace::kTransform), MSpace::kTransform);
    if (st) st = setRotation(t.eulerRotation());
    double s[3], sh[3];
    t.getScale(s, MSpace::kTransform);
    t.getShear(sh, MSpace::kTransform);
    if (st) st = setScale(s);
    if (st) st = setShear(sh);
    return st;
}
MStatus MFnTransform::resetFromRestPosition() { return set(restPosition(0)); }

// ---------------------------------------------------------------------------------------------------------------------
// MNamespace

namespace {

struct NamespaceTree {
    std::mutex lock;
    std::map<std::string, std::string> parent;  // absolute path without the leading colon
    std::string current;
    bool relative;

    NamespaceTree() : relative(false) {}
};

NamespaceTree& namespaceTree() {
    static NamespaceTree tree;
    return tree;
}

std::string normalizePath(const std::string& text) {
    std::string out;
    size_t start = 0;
    while (start <= text.size()) {
        size_t end = text.find(':', start);
        std::string part = text.substr(start, end == std::string::npos ? std::string::npos : end - start);
        if (!part.empty()) out = out.empty() ? part : out + ":" + part;
        if (end == std::string::npos) break;
        start = end + 1;
    }
    return out;
}

std::string absolutePath(const NamespaceTree& tree, const MString& name) {
    const std::string text = name.str();
    if (!text.empty() && text[0] == ':') return normalizePath(text);
    const std::string local = normalizePath(text);
    if (tree.current.empty()) return local;
    return local.empty() ? tree.current : tree.current + ":" + local;
}

std::string absoluteName(const std::string& path) { return ":" + path; }

bool validNamespaceSegment(const std::string& segment) {
    if (segment.empty()) return false;
    for (size_t i = 0; i < segment.size(); ++i) {
        const unsigned char c = (unsigned char)segment[i];
        if (i == 0) {
            if (!(std::isalpha(c) || c == '_')) return false;
        } else if (!(std::isalnum(c) || c == '_')) {
            return false;
        }
    }
    return true;
}

bool namespacePathExists(const NamespaceTree& tree, const std::string& path) {
    return path.empty() || tree.parent.count(path) != 0;
}

void eraseNamespaceSubtree(NamespaceTree& tree, const std::string& path) {
    const std::string prefix = path + ":";
    std::map<std::string, std::string>::const_iterator found = tree.parent.find(path);
    const std::string parent = found == tree.parent.end() ? std::string() : found->second;
    for (std::map<std::string, std::string>::iterator it = tree.parent.begin(); it != tree.parent.end();) {
        if (it->first == path || it->first.compare(0, prefix.size(), prefix) == 0) it = tree.parent.erase(it);
        else ++it;
    }
    if (tree.current == path || tree.current.compare(0, prefix.size(), prefix) == 0) tree.current = parent;
}

void renameNamespaceSubtree(NamespaceTree& tree, const std::string& from, const std::string& to) {
    std::map<std::string, std::string> moved;
    const std::string prefix = from + ":";
    for (std::map<std::string, std::string>::iterator it = tree.parent.begin(); it != tree.parent.end();) {
        if (it->first == from || it->first.compare(0, prefix.size(), prefix) == 0) {
            std::string key = to + it->first.substr(from.size());
            std::string parent = it->second == from ? to : it->second;
            if (it->second.compare(0, prefix.size(), prefix) == 0) parent = to + it->second.substr(from.size());
            moved[key] = parent;
            it = tree.parent.erase(it);
        } else {
            ++it;
        }
    }
    for (std::map<std::string, std::string>::const_iterator it = moved.begin(); it != moved.end(); ++it)
        tree.parent[it->first] = it->second;
    if (tree.current == from || tree.current.compare(0, prefix.size(), prefix) == 0)
        tree.current = to + tree.current.substr(from.size());
}

}  // namespace

MStatus MNamespace::addNamespace(const MString& name, const MString* parent) {
    if (name.length() == 0) return MS::kInvalidParameter;
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    const std::string raw = name.str();
    const bool absolute = raw[0] == ':';
    std::string base;
    if (absolute) base = "";
    else if (parent) base = absolutePath(tree, *parent);
    else base = tree.current;
    if (!namespacePathExists(tree, base)) return MS::kInvalidParameter;
    std::string path = base;
    bool created = false;
    size_t start = absolute ? 1 : 0;
    while (start <= raw.size()) {
        size_t end = raw.find(':', start);
        std::string segment = raw.substr(start, end == std::string::npos ? std::string::npos : end - start);
        if (!segment.empty()) {
            const std::string checked = validateName(MString(segment)).str();
            if (checked.empty()) return MS::kInvalidParameter;
            const std::string next = path.empty() ? checked : path + ":" + checked;
            if (next == path) return MS::kInvalidParameter;
            if (!tree.parent.count(next)) {
                tree.parent[next] = path;
                created = true;
            }
            path = next;
        }
        if (end == std::string::npos) break;
        start = end + 1;
    }
    return !created || path.empty() || path == base ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
}

MString MNamespace::validateName(const MString& name, MStatus* ReturnStatus) {
    std::string out;
    bool started = false;
    for (size_t i = 0; i < name.str().size(); ++i) {
        const unsigned char c = (unsigned char)name.str()[i];
        if (!started) {
            if (std::isalpha(c) || c == '_') {
                out += (char)c;
                started = true;
            }
            continue;
        }
        out += (std::isalnum(c) || c == '_') ? (char)c : '_';
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString(out);
}

MString MNamespace::currentNamespace(MStatus* ReturnStatus) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString(absoluteName(tree.current));
}

MStatus MNamespace::setCurrentNamespace(const MString& name) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    const std::string path = absolutePath(tree, name);
    if (!namespacePathExists(tree, path)) return MS::kInvalidParameter;
    tree.current = path;
    return MS::kSuccess;
}

MStringArray MNamespace::getNamespaces(const bool recurse, MStatus* ReturnStatus) {
    MStatus status;
    const MString current = currentNamespace(&status);
    if (!status) {
        if (ReturnStatus) *ReturnStatus = status;
        return MStringArray();
    }
    return getNamespaces(current, recurse, ReturnStatus);
}

MStringArray MNamespace::getNamespaces(const MString& parentNamespace, const bool recurse, MStatus* ReturnStatus) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    const std::string parent = absolutePath(tree, parentNamespace);
    if (!namespacePathExists(tree, parent)) {
        if (ReturnStatus) *ReturnStatus = MS::kInvalidParameter;
        return MStringArray();
    }
    MStringArray out;
    const std::string prefix = parent.empty() ? "" : parent + ":";
    for (std::map<std::string, std::string>::const_iterator it = tree.parent.begin(); it != tree.parent.end(); ++it) {
        const bool direct = it->second == parent;
        const bool below = !parent.empty() && it->first.compare(0, prefix.size(), prefix) == 0;
        if (direct || (recurse && below)) out.append(MString(absoluteName(it->first)));
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return out;
}

bool MNamespace::namespaceExists(const MString& name, MStatus* ReturnStatus) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return namespacePathExists(tree, absolutePath(tree, name));
}

MString MNamespace::parentNamespace(MStatus* ReturnStatus) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    if (tree.current.empty()) {
        if (ReturnStatus) *ReturnStatus = MS::kFailure;
        return MString();
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString(absoluteName(tree.parent[tree.current]));
}

MStatus MNamespace::removeNamespace(const MString& name, bool removeContents) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    const std::string path = absolutePath(tree, name);
    if (path.empty()) return MS::kFailure;
    std::map<std::string, std::string>::iterator found = tree.parent.find(path);
    if (found == tree.parent.end()) return MS::kInvalidParameter;
    const std::string prefix = path + ":";
    bool hasChildren = false;
    for (std::map<std::string, std::string>::const_iterator it = tree.parent.begin(); it != tree.parent.end(); ++it)
        if (it->first.compare(0, prefix.size(), prefix) == 0) { hasChildren = true; break; }
    if (hasChildren && !removeContents) return MS::kFailure;
    eraseNamespaceSubtree(tree, path);
    return MS::kSuccess;
}

MStatus MNamespace::renameNamespace(const MString& oldName, const MString& newName, const MString* parent) {
    if (newName.length() == 0 || newName.index(':') >= 0) return MS::kFailure;
    const MString checked = validateName(newName);
    if (checked.length() == 0) return MS::kFailure;
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    const std::string from = absolutePath(tree, oldName);
    if (from.empty() || !tree.parent.count(from)) return MS::kFailure;
    std::string newParent = parent ? absolutePath(tree, *parent) : tree.parent[from];
    if (!namespacePathExists(tree, newParent)) return MS::kFailure;
    const std::string to = newParent.empty() ? checked.str() : newParent + ":" + checked.str();
    if (tree.parent.count(to)) return MS::kFailure;
    renameNamespaceSubtree(tree, from, to);
    return MS::kSuccess;
}

MObjectArray MNamespace::getNamespaceObjects(const MString& parentNamespace, const bool, MStatus* ReturnStatus) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    if (!namespacePathExists(tree, absolutePath(tree, parentNamespace))) {
        if (ReturnStatus) *ReturnStatus = MS::kInvalidParameter;
        return MObjectArray();
    }
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MObjectArray();
}

MStatus MNamespace::moveNamespace(const MString& src, const MString& dst, const bool force) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    const std::string from = absolutePath(tree, src);
    const std::string to = absolutePath(tree, dst);
    if (!namespacePathExists(tree, from) || !namespacePathExists(tree, to) || from.empty()) return MS::kInvalidParameter;
    if (from == to) return MS::kSuccess;
    std::vector<std::string> children;
    const std::string prefix = from + ":";
    for (std::map<std::string, std::string>::const_iterator it = tree.parent.begin(); it != tree.parent.end(); ++it) {
        if (it->second == from) children.push_back(it->first);
        else if (it->first.compare(0, prefix.size(), prefix) == 0 && it->second.compare(0, prefix.size(), prefix) != 0)
            children.push_back(it->first);
    }
    for (size_t i = 0; i < children.size(); ++i) {
        const std::string& oldPath = children[i];
        const size_t colon = oldPath.rfind(':');
        const std::string leaf = colon == std::string::npos ? oldPath : oldPath.substr(colon + 1);
        std::string target = to.empty() ? leaf : to + ":" + leaf;
        if (tree.parent.count(target)) {
            if (!force) return MS::kFailure;
            unsigned int suffix = 1;
            std::string candidate;
            do {
                candidate = target + std::to_string((long long)suffix++);
            } while (tree.parent.count(candidate));
            target = candidate;
        }
        renameNamespaceSubtree(tree, oldPath, target);
    }
    return MS::kSuccess;
}

MString MNamespace::rootNamespace(MStatus* ReturnStatus) {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString(":");
}

bool MNamespace::relativeNames(MStatus* ReturnStatus) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return tree.relative;
}

MStatus MNamespace::setRelativeNames(bool newState) {
    NamespaceTree& tree = namespaceTree();
    std::lock_guard<std::mutex> guard(tree.lock);
    tree.relative = newState;
    return MS::kSuccess;
}

MString MNamespace::getNamespaceFromName(const MString& fullName, MStatus* ReturnStatus) {
    const std::string text = fullName.str();
    if (text.empty()) {
        if (ReturnStatus) *ReturnStatus = MS::kFailure;
        return MString();
    }
    const size_t colon = text.rfind(':');
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return colon == std::string::npos ? MString() : MString(text.substr(0, colon));
}

MString MNamespace::stripNamespaceFromName(const MString& fullName, MStatus* ReturnStatus) {
    const std::string text = fullName.str();
    if (text.empty()) {
        if (ReturnStatus) *ReturnStatus = MS::kFailure;
        return MString();
    }
    const size_t colon = text.rfind(':');
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return colon == std::string::npos ? MString(text) : MString(text.substr(colon + 1));
}

MString MNamespace::makeNamepathAbsolute(const MString& namepath, MStatus* ReturnStatus) {
    if (ReturnStatus) *ReturnStatus = MS::kSuccess;
    return MString(absoluteName(normalizePath(namepath.str())));
}

namespace {
MObject makeLightNode(MFn::Type type, const char* name, MStatus* status) {
    static unsigned int serial = 0;
    std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
    data->type = type;
    data->str = std::string(name) + std::to_string(++serial);
    if (status) *status = MS::kSuccess;
    return MObject(data);
}
}  // namespace

MFnAmbientLight::MFnAmbientLight() {}
MFnAmbientLight::MFnAmbientLight(MObject& object, MStatus* status) : MFnLight(object, status) {
    if (status) *status = object.apiType() == MFn::kAmbientLight ? MStatus(MS::kSuccess)
                                                                : MStatus(MS::kInvalidParameter);
}
MFnAmbientLight::MFnAmbientLight(const MDagPath& object, MStatus* status) : MFnLight(object, status) {
    if (status) *status = object.node().apiType() == MFn::kAmbientLight ? MStatus(MS::kSuccess)
                                                                       : MStatus(MS::kInvalidParameter);
}
MFnAmbientLight::MFnAmbientLight(const MObject& object, MStatus* status) : MFnLight(object, status) {
    if (status) *status = object.apiType() == MFn::kAmbientLight ? MStatus(MS::kSuccess)
                                                                : MStatus(MS::kInvalidParameter);
}
MFnAmbientLight::~MFnAmbientLight() {}
MFn::Type MFnAmbientLight::type() const { return MFn::kAmbientLight; }
const char* MFnAmbientLight::className() { return "MFnAmbientLight"; }

MObject MFnAmbientLight::create(bool, MStatus* status) {
    MObject object = makeLightNode(MFn::kAmbientLight, "ambientLight", status);
    obj_ = object;
    return object;
}
MObject MFnAmbientLight::create(const MObject&, bool, bool, MStatus* status) {
    MObject object = makeLightNode(MFn::kAmbientLight, "ambientLight", status);
    obj_ = object;
    return object;
}
MObject MFnAmbientLight::create(const MObject& parent, bool visible, MStatus* status) {
    return create(parent, visible, false, status);
}
float MFnAmbientLight::ambientShade(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "ambientShade", 0.45f);
}
MStatus MFnAmbientLight::setAmbientShade(const float& value) {
    return setLightValue(obj_, "ambientShade", value);
}
bool MFnAmbientLight::castSoftShadows(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightFlag(obj_, "castSoftShadows", false);
}
MStatus MFnAmbientLight::setCastSoftShadows(const bool& value) {
    return setLightFlag(obj_, "castSoftShadows", value);
}
float MFnAmbientLight::shadowRadius(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "shadowRadius", 1.0f);
}
MStatus MFnAmbientLight::setShadowRadius(const float& value) {
    return setLightValue(obj_, "shadowRadius", value);
}

MFnDirectionalLight::MFnDirectionalLight() {}
MFnDirectionalLight::MFnDirectionalLight(MObject& object, MStatus* status) : MFnNonExtendedLight(object, status) {
    if (status) *status = object.apiType() == MFn::kDirectionalLight ? MStatus(MS::kSuccess)
                                                                    : MStatus(MS::kInvalidParameter);
}
MFnDirectionalLight::MFnDirectionalLight(const MDagPath& object, MStatus* status) : MFnNonExtendedLight(object, status) {
    if (status) *status = object.node().apiType() == MFn::kDirectionalLight ? MStatus(MS::kSuccess)
                                                                           : MStatus(MS::kInvalidParameter);
}
MFnDirectionalLight::MFnDirectionalLight(const MObject& object, MStatus* status) : MFnNonExtendedLight(object, status) {
    if (status) *status = object.apiType() == MFn::kDirectionalLight ? MStatus(MS::kSuccess)
                                                                    : MStatus(MS::kInvalidParameter);
}
MFnDirectionalLight::~MFnDirectionalLight() {}
MFn::Type MFnDirectionalLight::type() const { return MFn::kDirectionalLight; }
const char* MFnDirectionalLight::className() { return "MFnDirectionalLight"; }

MObject MFnDirectionalLight::create(bool, MStatus* status) {
    MObject object = makeLightNode(MFn::kDirectionalLight, "directionalLight", status);
    obj_ = object;
    return object;
}
MObject MFnDirectionalLight::create(const MObject&, bool, bool, MStatus* status) {
    MObject object = makeLightNode(MFn::kDirectionalLight, "directionalLight", status);
    obj_ = object;
    return object;
}
MObject MFnDirectionalLight::create(const MObject& parent, bool visible, MStatus* status) {
    return create(parent, visible, false, status);
}
float MFnDirectionalLight::shadowAngle(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightValue(obj_, "shadowAngle", 0.0f);
}
MStatus MFnDirectionalLight::setShadowAngle(const float& value) {
    return setLightValue(obj_, "shadowAngle", value);
}
bool MFnDirectionalLight::useLightPosition(MStatus* status) const {
    if (status) *status = obj_.isNull() ? MStatus(MS::kInvalidParameter) : MStatus(MS::kSuccess);
    return lightFlag(obj_, "useLightPosition", false);
}
MStatus MFnDirectionalLight::setUseLightPosition(const bool value) {
    return setLightFlag(obj_, "useLightPosition", value);
}
