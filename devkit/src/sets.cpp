// Aztek plug-in kit: object sets and the membership the kit keeps for them.
#include "internal.h"

#include <map>

using namespace az;

namespace {
struct SetMember {
    std::string name;
    MObject component;
};

struct SetRecord {
    MFnSet::Restriction restriction = MFnSet::kNone;
    MString annotation;
    std::vector<SetMember> members;
};

std::map<std::string, SetRecord>& records() {
    static std::map<std::string, SetRecord> kept;
    return kept;
}

std::string keyOf(const MObject& object) {
    if (object.isNull()) return std::string();
    int64_t id = nodeOf(object);
    if (id >= 0) return "n" + std::to_string((long long)id);
    return "o" + std::to_string((unsigned long long)(uintptr_t)object.azData().get());
}

std::string objectMemberName(const MObject& object) {
    int64_t id = nodeOf(object);
    if (id >= 0) {
        std::string path = nodePath(id);
        if (!path.empty()) return path;
    }
    return "#" + std::to_string((unsigned long long)(uintptr_t)object.azData().get());
}

bool sameMember(const SetMember& a, const SetMember& b) {
    return a.name == b.name && a.component == b.component;
}

bool holds(const std::vector<SetMember>& members, const SetMember& member) {
    for (size_t i = 0; i < members.size(); ++i)
        if (sameMember(members[i], member)) return true;
    return false;
}

int64_t madeId(const Json& made) {
    return made.isArray() ? nodeNamed(made[(size_t)0].text()) : nodeNamed(made.text());
}

std::string setNodeName(const MObject& object) {
    int64_t id = nodeOf(object);
    if (id < 0) return std::string();
    std::string path = nodePath(id);
    return path.empty() ? std::string() : path;
}

SetRecord* recordOf(const MObject& object) {
    std::map<std::string, SetRecord>::iterator it = records().find(keyOf(object));
    return it == records().end() ? 0 : &it->second;
}

const SetRecord* recordOfConst(const MObject& object) {
    std::map<std::string, SetRecord>::const_iterator it = records().find(keyOf(object));
    return it == records().end() ? 0 : &it->second;
}

void addToRecord(const MObject& set, const SetMember& member) {
    SetRecord& record = records()[keyOf(set)];
    if (!holds(record.members, member)) record.members.push_back(member);
}

MStatus hostAdd(const MObject& set, const std::vector<SetMember>& members, bool adding) {
    if (!host) return MS::kSuccess;
    std::string name = setNodeName(set);
    if (name.empty()) return MS::kSuccess;
    Json args = Json::array();
    for (size_t i = 0; i < members.size(); ++i) args.push(members[i].name);
    if (members.empty()) return MS::kSuccess;
    args.push(name);
    MStatus status;
    command(adding ? "addToSet" : "removeFromSet", args, Json::object(), &status);
    return status ? MStatus(MS::kSuccess) : status;
}
}  // namespace

MFnSet::MFnSet() {}
MFnSet::MFnSet(MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status && *status && !object.hasFn(MFn::kSet)) *status = MS::kInvalidParameter;
}
MFnSet::MFnSet(const MObject& object, MStatus* status) : MFnDependencyNode(object, status) {
    if (status && *status && !object.hasFn(MFn::kSet)) *status = MS::kInvalidParameter;
}
MFnSet::~MFnSet() {}
MFn::Type MFnSet::type() const { return MFn::kSet; }

MObject MFnSet::create(const MSelectionList& members, Restriction restriction, MStatus* status) {
    MObject object;
    if (host) {
        Json args = Json::array();
        MStringArray names;
        members.getSelectionStrings(names);
        for (unsigned int i = 0; i < names.length(); ++i) args.push(names[i].asChar());
        MStatus madeStatus;
        Json made = command("createSet", args, Json::object(), &madeStatus);
        if (madeStatus) object = nodeObject(madeId(made));
    }
    if (object.isNull()) {
        std::shared_ptr<ObjectData> data = std::make_shared<ObjectData>();
        data->type = MFn::kSet;
        object = MObject(data);
    }
    obj_ = object;
    SetRecord& record = records()[keyOf(object)];
    record.restriction = restriction;
    record.members.clear();
    const std::vector<std::string>& items = members.azItems();
    const std::vector<MObject>& components = members.azComponents();
    for (size_t i = 0; i < items.size(); ++i) {
        SetMember member;
        member.name = items[i];
        member.component = i < components.size() ? components[i] : MObject();
        if (!holds(record.members, member)) record.members.push_back(member);
    }
    if (status) *status = MS::kSuccess;
    return object;
}

MStatus MFnSet::getUnion(const MObject& withSet, MSelectionList& result) {
    if (obj_.isNull() || withSet.isNull()) return MS::kInvalidParameter;
    result.clear();
    const SetRecord* mine = recordOfConst(obj_);
    const SetRecord* other = recordOfConst(withSet);
    if (mine)
        for (size_t i = 0; i < mine->members.size(); ++i) result.azAdd(mine->members[i].name, mine->members[i].component);
    if (other)
        for (size_t i = 0; i < other->members.size(); ++i) result.azAdd(other->members[i].name, other->members[i].component);
    return MS::kSuccess;
}

MStatus MFnSet::getUnion(const MObjectArray& setList, MSelectionList& result) {
    if (obj_.isNull()) return MS::kInvalidParameter;
    result.clear();
    const SetRecord* mine = recordOfConst(obj_);
    if (mine)
        for (size_t i = 0; i < mine->members.size(); ++i) result.azAdd(mine->members[i].name, mine->members[i].component);
    for (unsigned int s = 0; s < setList.length(); ++s) {
        const SetRecord* other = recordOfConst(setList[s]);
        if (!other) continue;
        for (size_t i = 0; i < other->members.size(); ++i) result.azAdd(other->members[i].name, other->members[i].component);
    }
    return MS::kSuccess;
}

MStatus MFnSet::getIntersection(const MObject& withSet, MSelectionList& result) {
    if (obj_.isNull() || withSet.isNull()) return MS::kInvalidParameter;
    result.clear();
    const SetRecord* mine = recordOfConst(obj_);
    const SetRecord* other = recordOfConst(withSet);
    if (!mine || !other) return MS::kSuccess;
    for (size_t i = 0; i < mine->members.size(); ++i)
        if (holds(other->members, mine->members[i])) result.azAdd(mine->members[i].name, mine->members[i].component);
    return MS::kSuccess;
}

MStatus MFnSet::getIntersection(const MObjectArray& setList, MSelectionList& result) {
    if (obj_.isNull()) return MS::kInvalidParameter;
    result.clear();
    const SetRecord* mine = recordOfConst(obj_);
    if (!mine) return MS::kSuccess;
    for (size_t i = 0; i < mine->members.size(); ++i) {
        bool everywhere = true;
        for (unsigned int s = 0; s < setList.length() && everywhere; ++s) {
            const SetRecord* other = recordOfConst(setList[s]);
            everywhere = other && holds(other->members, mine->members[i]);
        }
        if (everywhere) result.azAdd(mine->members[i].name, mine->members[i].component);
    }
    return MS::kSuccess;
}

MStatus MFnSet::clear() {
    if (obj_.isNull()) return MS::kInvalidParameter;
    SetRecord& record = records()[keyOf(obj_)];
    record.members.clear();
    if (host) {
        std::string name = setNodeName(obj_);
        if (!name.empty()) {
            Json flags = Json::object();
            flags.set("clear", name);
            command("sets", Json::array(), flags, 0);
        }
    }
    return MS::kSuccess;
}

MStatus MFnSet::getMembers(MSelectionList& members, bool) const {
    if (obj_.isNull()) return MS::kInvalidParameter;
    members.clear();
    const SetRecord* record = recordOfConst(obj_);
    if (record) {
        for (size_t i = 0; i < record->members.size(); ++i) members.azAdd(record->members[i].name, record->members[i].component);
        return MS::kSuccess;
    }
    if (host) {
        std::string name = setNodeName(obj_);
        if (!name.empty()) {
            Json args = Json::array();
            args.push(name);
            MStatus status;
            Json listed = command("setMembers", args, Json::object(), &status);
            if (status)
                for (size_t i = 0; i < listed.size(); ++i) members.azAdd(listed[i].str(), MObject());
        }
    }
    return MS::kSuccess;
}

MStatus MFnSet::addMember(const MObject& object) {
    if (obj_.isNull() || object.isNull()) return MS::kInvalidParameter;
    SetMember member;
    member.name = objectMemberName(object);
    addToRecord(obj_, member);
    std::vector<SetMember> one(1, member);
    return hostAdd(obj_, one, true);
}

MStatus MFnSet::addMember(const MDagPath& object, const MObject& component) {
    if (obj_.isNull() || object.azNode() < 0) return MS::kInvalidParameter;
    SetMember member;
    member.name = object.fullPathName().asChar();
    member.component = component;
    addToRecord(obj_, member);
    std::vector<SetMember> one(1, member);
    return hostAdd(obj_, one, true);
}

MStatus MFnSet::addMember(const MPlug& plug) {
    if (obj_.isNull() || plug.isNull()) return MS::kInvalidParameter;
    SetMember member;
    member.name = plug.azPath();
    addToRecord(obj_, member);
    std::vector<SetMember> one(1, member);
    return hostAdd(obj_, one, true);
}

MStatus MFnSet::addMembers(const MSelectionList& list) {
    if (obj_.isNull()) return MS::kInvalidParameter;
    std::vector<SetMember> added;
    const std::vector<std::string>& items = list.azItems();
    const std::vector<MObject>& components = list.azComponents();
    for (size_t i = 0; i < items.size(); ++i) {
        SetMember member;
        member.name = items[i];
        member.component = i < components.size() ? components[i] : MObject();
        addToRecord(obj_, member);
        added.push_back(member);
    }
    return hostAdd(obj_, added, true);
}

MStatus MFnSet::removeMember(const MObject& object) {
    if (obj_.isNull() || object.isNull()) return MS::kInvalidParameter;
    SetRecord* record = recordOf(obj_);
    if (!record) return MS::kSuccess;
    SetMember member;
    member.name = objectMemberName(object);
    std::vector<SetMember> removed;
    for (size_t i = 0; i < record->members.size();) {
        if (sameMember(record->members[i], member)) {
            removed.push_back(record->members[i]);
            record->members.erase(record->members.begin() + i);
        } else {
            ++i;
        }
    }
    return hostAdd(obj_, removed, false);
}

MStatus MFnSet::removeMember(const MDagPath& object, const MObject& component) {
    if (obj_.isNull() || object.azNode() < 0) return MS::kInvalidParameter;
    SetRecord* record = recordOf(obj_);
    if (!record) return MS::kSuccess;
    SetMember member;
    member.name = object.fullPathName().asChar();
    member.component = component;
    std::vector<SetMember> removed;
    for (size_t i = 0; i < record->members.size();) {
        if (sameMember(record->members[i], member)) {
            removed.push_back(record->members[i]);
            record->members.erase(record->members.begin() + i);
        } else {
            ++i;
        }
    }
    return hostAdd(obj_, removed, false);
}

MStatus MFnSet::removeMember(const MPlug& plug) {
    if (obj_.isNull() || plug.isNull()) return MS::kInvalidParameter;
    SetRecord* record = recordOf(obj_);
    if (!record) return MS::kSuccess;
    SetMember member;
    member.name = plug.azPath();
    std::vector<SetMember> removed;
    for (size_t i = 0; i < record->members.size();) {
        if (sameMember(record->members[i], member)) {
            removed.push_back(record->members[i]);
            record->members.erase(record->members.begin() + i);
        } else {
            ++i;
        }
    }
    return hostAdd(obj_, removed, false);
}

MStatus MFnSet::removeMembers(const MSelectionList& list) {
    if (obj_.isNull()) return MS::kInvalidParameter;
    SetRecord* record = recordOf(obj_);
    if (!record) return MS::kSuccess;
    std::vector<SetMember> removed;
    const std::vector<std::string>& items = list.azItems();
    const std::vector<MObject>& components = list.azComponents();
    for (size_t i = 0; i < items.size(); ++i) {
        SetMember member;
        member.name = items[i];
        member.component = i < components.size() ? components[i] : MObject();
        for (size_t k = 0; k < record->members.size();) {
            if (sameMember(record->members[k], member)) {
                removed.push_back(record->members[k]);
                record->members.erase(record->members.begin() + k);
            } else {
                ++k;
            }
        }
    }
    return hostAdd(obj_, removed, false);
}

bool MFnSet::isMember(const MObject& object, MStatus* status) const {
    if (obj_.isNull() || object.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* record = recordOfConst(obj_);
    if (!record) return false;
    SetMember member;
    member.name = objectMemberName(object);
    return holds(record->members, member);
}

bool MFnSet::isMember(const MDagPath& object, const MObject& component, MStatus* status) const {
    if (obj_.isNull() || object.azNode() < 0) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* record = recordOfConst(obj_);
    if (!record) return false;
    SetMember member;
    member.name = object.fullPathName().asChar();
    member.component = component;
    return holds(record->members, member);
}

bool MFnSet::isMember(const MPlug& plug, MStatus* status) const {
    if (obj_.isNull() || plug.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* record = recordOfConst(obj_);
    if (!record) return false;
    SetMember member;
    member.name = plug.azPath();
    return holds(record->members, member);
}

bool MFnSet::intersectsWith(const MObject& otherSet, MStatus* status) const {
    if (obj_.isNull() || otherSet.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* mine = recordOfConst(obj_);
    const SetRecord* other = recordOfConst(otherSet);
    if (!mine || !other) return false;
    for (size_t i = 0; i < mine->members.size(); ++i)
        if (holds(other->members, mine->members[i])) return true;
    return false;
}

bool MFnSet::hasRestrictions(MStatus* status) const {
    if (obj_.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return false;
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* record = recordOfConst(obj_);
    return record && record->restriction != kNone;
}

MFnSet::Restriction MFnSet::restriction(MStatus* status) const {
    if (obj_.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return kNone;
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* record = recordOfConst(obj_);
    return record ? record->restriction : kNone;
}

MString MFnSet::annotation(MStatus* status) const {
    if (obj_.isNull()) {
        if (status) *status = MS::kInvalidParameter;
        return MString();
    }
    if (status) *status = MS::kSuccess;
    const SetRecord* record = recordOfConst(obj_);
    if (record) return record->annotation;
    if (host) {
        std::string name = setNodeName(obj_);
        if (!name.empty()) {
            Json args = Json::array();
            args.push(name);
            Json flags = Json::object();
            flags.set("query", Json(true));
            flags.set("text", Json(true));
            MStatus queried;
            Json text = command("sets", args, flags, &queried);
            if (queried) return MString(text.str().c_str());
        }
    }
    return MString();
}

MStatus MFnSet::setAnnotation(const MString& annotation) {
    if (obj_.isNull()) return MS::kInvalidParameter;
    records()[keyOf(obj_)].annotation = annotation;
    if (host) {
        std::string name = setNodeName(obj_);
        if (!name.empty()) {
            Json args = Json::array();
            args.push(name);
            Json flags = Json::object();
            flags.set("edit", Json(true));
            flags.set("text", annotation.asChar());
            command("sets", args, flags, 0);
        }
    }
    return MS::kSuccess;
}

const char* MFnSet::className() { return "MFnSet"; }
