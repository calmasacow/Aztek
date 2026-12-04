// Aztek plug-in kit: MFnAssembly, a function set over an assembly node. Written for Aztek from the public API reference;
// see docs/openmaya_work/SUBAGENT_RULES.md for the clean-room rules. The host has no assembly node type, so an assembly
// is a transform node (when the host is there) or a kit-owned object, plus the representation records kept here.

#include "internal.h"

#include <aztek/kit/scene.h>

#include <map>
#include <string>
#include <vector>

namespace {

struct Representation {
    std::string name;
    std::string type;
    std::string label;
};

struct AssemblyData {
    std::string key;
    std::string name;
    std::vector<Representation> representations;
    std::string active;
    std::string initial;
    std::string parent;
    std::vector<std::string> children;
    bool supportsEdits = true;
    bool supportsMembers = true;
};

std::map<std::string, AssemblyData>& registry() {
    static std::map<std::string, AssemblyData> data;
    return data;
}

std::map<std::string, MObject>& objects() {
    static std::map<std::string, MObject> found;
    return found;
}

std::string objectKey(const MObject& object) {
    std::shared_ptr<az::ObjectData> data = object.azData();
    if (!data) return "";
    if (data->node >= 0) return "n" + std::to_string(data->node);
    return "o" + std::to_string(reinterpret_cast<std::uintptr_t>(data.get()));
}

std::string hostName(const MObject& object) {
    if (object.isNull()) return "";
    if (az::nodeOf(object) < 0) {
        std::shared_ptr<az::ObjectData> data = object.azData();
        return data ? data->str : "";
    }
    MStatus status;
    MFnDependencyNode node(object, &status);
    return status == MS::kSuccess ? node.name(&status).asChar() : "";
}

AssemblyData& dataFor(const MObject& object) {
    std::string key = objectKey(object);
    std::map<std::string, AssemblyData>::iterator it = registry().find(key);
    if (it != registry().end()) return it->second;
    AssemblyData data;
    data.key = key;
    data.name = hostName(object);
    if (!key.empty()) objects()[key] = object;
    return registry()[key] = data;
}

std::string nameOf(const MObject& object) {
    if (object.isNull()) return "";
    std::map<std::string, AssemblyData>::const_iterator it = registry().find(objectKey(object));
    if (it != registry().end() && !it->second.name.empty()) return it->second.name;
    return hostName(object);
}

int repIndex(const AssemblyData& data, const std::string& name) {
    for (size_t i = 0; i < data.representations.size(); ++i)
        if (data.representations[i].name == name) return static_cast<int>(i);
    return -1;
}

MObject objectForKey(const std::string& key) {
    std::map<std::string, MObject>::const_iterator it = objects().find(key);
    if (it != objects().end()) return it->second;
    std::map<std::string, AssemblyData>::const_iterator data = registry().find(key);
    if (data == registry().end() || data->second.name.empty()) return MObject::kNullObj;
    MSelectionList list;
    if (MGlobal::getSelectionListByName(MString(data->second.name.c_str()), list) != MS::kSuccess) return MObject::kNullObj;
    MObject object;
    if (list.getDependNode(0, object) != MS::kSuccess) return MObject::kNullObj;
    objects()[key] = object;
    return object;
}

void setStatus(MStatus* status, MS::MStatusCode code) {
    if (status) *status = MStatus(code);
}

bool isLocalObject(const MObject& object) {
    return !object.isNull() && az::nodeOf(object) < 0 && object.apiType() == MFn::kAssembly;
}

} // namespace

MFnAssembly::MFnAssembly() : MFnDagNode() {}

MFnAssembly::MFnAssembly(MObject& object, MStatus* ReturnStatus) : MFnDagNode(object, ReturnStatus) {
    if (ReturnStatus && *ReturnStatus != MS::kSuccess && isLocalObject(object)) {
        obj_ = object;
        *ReturnStatus = MS::kSuccess;
    }
    if (!object.isNull()) dataFor(object);
}

MFnAssembly::MFnAssembly(const MObject& object, MStatus* ReturnStatus) : MFnDagNode(object, ReturnStatus) {
    if (ReturnStatus && *ReturnStatus != MS::kSuccess && isLocalObject(object)) {
        obj_ = object;
        *ReturnStatus = MS::kSuccess;
    }
    if (!object.isNull()) dataFor(object);
}

MFnAssembly::MFnAssembly(const MDagPath& object, MStatus* ret) : MFnDagNode(object, ret) {
    if (ret && *ret == MS::kSuccess) dataFor(object.node());
}

MFnAssembly::~MFnAssembly() {}

MFn::Type MFnAssembly::type() const { return MFn::kAssembly; }

MObject MFnAssembly::create(const MString& name, MStatus* status) {
    return create(name, MObject::kNullObj, status);
}

MObject MFnAssembly::create(const MString& name, const MObject& parent, MStatus* status) {
    MObject object;
    if (az::host) {
        object = MFnDagNode::create("transform", name, parent, status);
        if (object.isNull()) object = MObject();
    }
    if (object.isNull()) {
        std::shared_ptr<az::ObjectData> data = std::make_shared<az::ObjectData>();
        data->type = MFn::kAssembly;
        data->str = name.asChar();
        object = MObject(data);
        obj_ = object;
        setStatus(status, MS::kSuccess);
    }
    if (object.isNull()) return object;
    std::string key = objectKey(object);
    AssemblyData& data = dataFor(object);
    data.key = key;
    data.name = name.asChar()[0] ? name.asChar() : hostName(object);
    objects()[key] = object;
    if (!parent.isNull()) {
        std::string parentKey = objectKey(parent);
        if (registry().find(parentKey) != registry().end()) {
            data.parent = parentKey;
            registry()[parentKey].children.push_back(key);
        }
    }
    return object;
}

// ---------------------------------------------------------------------------------------------------------------------
// Representations.

MString MFnAssembly::createRepresentation(const MString& input, const MString& type, MDagModifier*, MStatus* status) {
    return createRepresentation(input, type, input, 0, status);
}

MString MFnAssembly::createRepresentation(const MString& input, const MString& type, const MString& representation,
                                           MDagModifier*, MStatus* status) {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    AssemblyData& data = dataFor(obj_);
    std::string name = representation.asChar()[0] ? representation.asChar() : input.asChar();
    if (name.empty()) name = "representation" + std::to_string(data.representations.size() + 1);
    int found = repIndex(data, name);
    if (found < 0) {
        Representation rep;
        rep.name = name;
        rep.type = type.asChar();
        rep.label = name;
        data.representations.push_back(rep);
    } else {
        data.representations[static_cast<size_t>(found)].type = type.asChar();
    }
    if (data.initial.empty()) data.initial = name;
    setStatus(status, MS::kSuccess);
    return MString(name.c_str());
}

MStatus MFnAssembly::postLoad() {
    if (obj_.isNull()) return MS::kFailure;
    dataFor(obj_);
    return MS::kSuccess;
}

MStatus MFnAssembly::activate(const MString& representation) {
    if (obj_.isNull()) return MS::kFailure;
    AssemblyData& data = dataFor(obj_);
    if (repIndex(data, representation.asChar()) < 0) return MS::kFailure;
    data.active = representation.asChar();
    return MS::kSuccess;
}

MString MFnAssembly::getActive(MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    setStatus(status, MS::kSuccess);
    return MString(dataFor(obj_).active.c_str());
}

MStatus MFnAssembly::activateNonRecursive(const MString& representation) { return activate(representation); }

bool MFnAssembly::canActivate(MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return !dataFor(obj_).representations.empty();
}

bool MFnAssembly::isActive(const MString& representation, MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return dataFor(obj_).active == representation.asChar();
}

MString MFnAssembly::getInitialRep(MStatus* status) const {
    bool has = false;
    return getInitialRep(has, status);
}

MString MFnAssembly::getInitialRep(bool& hasInitialRep, MStatus* status) const {
    hasInitialRep = false;
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    const AssemblyData& data = dataFor(obj_);
    std::string initial = data.initial;
    if (initial.empty() && !data.representations.empty()) initial = data.representations.front().name;
    hasInitialRep = !initial.empty();
    setStatus(status, MS::kSuccess);
    return MString(initial.c_str());
}

MStringArray MFnAssembly::getRepresentations(MStatus* status) const {
    MStringArray out;
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return out;
    }
    const AssemblyData& data = dataFor(obj_);
    for (size_t i = 0; i < data.representations.size(); ++i)
        out.append(MString(data.representations[i].name.c_str()));
    setStatus(status, MS::kSuccess);
    return out;
}

MString MFnAssembly::getRepType(const MString& representation, MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    const AssemblyData& data = dataFor(obj_);
    int index = repIndex(data, representation.asChar());
    if (index < 0) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    setStatus(status, MS::kSuccess);
    return MString(data.representations[static_cast<size_t>(index)].type.c_str());
}

MString MFnAssembly::getRepLabel(const MString& representation, MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    const AssemblyData& data = dataFor(obj_);
    int index = repIndex(data, representation.asChar());
    if (index < 0) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    setStatus(status, MS::kSuccess);
    return MString(data.representations[static_cast<size_t>(index)].label.c_str());
}

MStringArray MFnAssembly::repTypes(MStatus* status) const {
    MStringArray out;
    std::vector<std::string> seen;
    if (!obj_.isNull()) {
        const AssemblyData& data = dataFor(obj_);
        for (size_t i = 0; i < data.representations.size(); ++i) {
            const std::string& type = data.representations[i].type;
            bool found = false;
            for (size_t j = 0; j < seen.size(); ++j)
                if (seen[j] == type) found = true;
            if (!found && !type.empty()) {
                seen.push_back(type);
                out.append(MString(type.c_str()));
            }
        }
    }
    if (out.length() == 0)
        for (const char* type : {"mayaAscii", "mayaBinary", "gpuCache", "Alembic", "USD"}) out.append(MString(type));
    setStatus(status, MS::kSuccess);
    return out;
}

MStatus MFnAssembly::deleteRepresentation(const MString& representation) {
    if (obj_.isNull()) return MS::kFailure;
    AssemblyData& data = dataFor(obj_);
    int index = repIndex(data, representation.asChar());
    if (index < 0) return MS::kFailure;
    std::string name = representation.asChar();
    data.representations.erase(data.representations.begin() + index);
    if (data.active == name) data.active.clear();
    if (data.initial == name) data.initial.clear();
    return MS::kSuccess;
}

MStatus MFnAssembly::deleteAllRepresentations() {
    if (obj_.isNull()) return MS::kFailure;
    AssemblyData& data = dataFor(obj_);
    data.representations.clear();
    data.active.clear();
    data.initial.clear();
    return MS::kSuccess;
}

MString MFnAssembly::getRepNamespace(MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    setStatus(status, MS::kSuccess);
    return MString(nameOf(obj_).c_str());
}

MString MFnAssembly::setRepName(const MString& representation, const MString& newName, MStatus* status) {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    AssemblyData& data = dataFor(obj_);
    int index = repIndex(data, representation.asChar());
    if (index < 0 || !newName.asChar()[0] || repIndex(data, newName.asChar()) >= 0) {
        setStatus(status, MS::kFailure);
        return MString();
    }
    std::string oldName = data.representations[static_cast<size_t>(index)].name;
    data.representations[static_cast<size_t>(index)].name = newName.asChar();
    if (data.active == oldName) data.active = newName.asChar();
    if (data.initial == oldName) data.initial = newName.asChar();
    setStatus(status, MS::kSuccess);
    return MString(newName.asChar());
}

MStatus MFnAssembly::setRepLabel(const MString& representation, const MString& label) {
    if (obj_.isNull()) return MS::kFailure;
    AssemblyData& data = dataFor(obj_);
    int index = repIndex(data, representation.asChar());
    if (index < 0) return MS::kFailure;
    data.representations[static_cast<size_t>(index)].label = label.asChar();
    return MS::kSuccess;
}

MStatus MFnAssembly::importFile(const MString& fileName, const char* type, bool, const char*, bool) {
    MStatus status;
    if (fileName.asChar()[0] == 0) return MS::kInvalidParameter;
    std::string chosen = (type && *type) ? type : "mayaAscii";
    if (!type || !*type) {
        std::string name = fileName.asChar();
        size_t dot = name.rfind('.');
        if (dot != std::string::npos) {
            std::string extension = name.substr(dot + 1);
            if (extension == "ma") chosen = "mayaAscii";
            else if (extension == "mb") chosen = "mayaBinary";
            else chosen = extension;
        }
    }
    createRepresentation(fileName, MString(chosen.c_str()), fileName, 0, &status);
    return status;
}

MString MFnAssembly::getAbsoluteRepNamespace(MStatus* status) const { return getRepNamespace(status); }

bool MFnAssembly::isTopLevel(MStatus* status) const {
    return getParentAssembly(status).isNull();
}

bool MFnAssembly::supportsEdits(MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return dataFor(obj_).supportsEdits;
}

bool MFnAssembly::supportsMemberChanges(MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return dataFor(obj_).supportsMembers;
}

bool MFnAssembly::canRepApplyEdits(const MString& representation, MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return repIndex(dataFor(obj_), representation.asChar()) >= 0;
}

bool MFnAssembly::handlesAddEdits(MStatus* status) const {
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return false;
    }
    setStatus(status, MS::kSuccess);
    return true;
}

MObject MFnAssembly::getParentAssembly(MStatus* status) const {
    MObject none;
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return none;
    }
    setStatus(status, MS::kSuccess);
    const AssemblyData& data = dataFor(obj_);
    if (!data.parent.empty()) {
        MObject parent = objectForKey(data.parent);
        if (!parent.isNull()) return parent;
    }
    if (az::nodeOf(obj_) >= 0 && parentCount() > 0) {
        MObject parent = MFnDagNode::parent(0, status);
        if (!parent.isNull() && registry().find(objectKey(parent)) != registry().end()) return parent;
    }
    return none;
}

MObjectArray MFnAssembly::getSubAssemblies(MStatus* status) const {
    MObjectArray out;
    if (obj_.isNull()) {
        setStatus(status, MS::kFailure);
        return out;
    }
    setStatus(status, MS::kSuccess);
    const AssemblyData& data = dataFor(obj_);
    for (size_t i = 0; i < data.children.size(); ++i) {
        MObject child = objectForKey(data.children[i]);
        if (!child.isNull()) out.append(child);
    }
    if (out.length() == 0 && az::nodeOf(obj_) >= 0) {
        unsigned int count = childCount();
        for (unsigned int i = 0; i < count; ++i) {
            MObject child = MFnDagNode::child(i);
            if (!child.isNull() && registry().find(objectKey(child)) != registry().end()) out.append(child);
        }
    }
    return out;
}

MString MFnAssembly::getRepresentation(MStatus* status) const { return getActive(status); }

MStatus MFnAssembly::setRepresentation(const MString& representation) { return activate(representation); }

bool MFnAssembly::isProxy(MStatus* status) const { return !getParentAssembly(status).isNull(); }

MObject MFnAssembly::getAssembly(MStatus* status) const { return object(status); }

MObjectArray MFnAssembly::getTopLevelAssemblies() {
    MObjectArray out;
    for (std::map<std::string, AssemblyData>::const_iterator it = registry().begin(); it != registry().end(); ++it) {
        if (!it->second.parent.empty()) continue;
        MObject object = objectForKey(it->first);
        if (!object.isNull()) out.append(object);
    }
    return out;
}
