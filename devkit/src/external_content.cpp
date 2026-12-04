// MExternalContentInfoTable and MExternalContentLocationTable: the external content a node reports and receives.

#include "internal.h"

MExternalContentInfoTable::MExternalContentInfoTable() {}
MExternalContentInfoTable::~MExternalContentInfoTable() {}

MStatus MExternalContentInfoTable::addResolvedEntry(const MString& key, const MString& unresolvedLocation,
                                                    const MString& resolvedLocation, const MStringArray& roles) {
    return addResolvedEntry(key, unresolvedLocation, resolvedLocation, MString(), roles);
}

MStatus MExternalContentInfoTable::addResolvedEntry(const MString& key, const MString& unresolvedLocation,
                                                    const MString& resolvedLocation,
                                                    const MString& contextNodeFullName, const MStringArray& roles) {
    const std::string k = key.asChar();
    for (size_t i = 0; i < entries_.size(); ++i) {
        if (entries_[i].key == k) {
            entries_[i].unresolved = unresolvedLocation.asChar();
            entries_[i].resolved = resolvedLocation.asChar();
            entries_[i].context = contextNodeFullName.asChar();
            entries_[i].roles = roles;
            return MS::kSuccess;
        }
    }
    Entry entry;
    entry.key = k;
    entry.unresolved = unresolvedLocation.asChar();
    entry.resolved = resolvedLocation.asChar();
    entry.context = contextNodeFullName.asChar();
    entry.roles = roles;
    entries_.push_back(entry);
    return MS::kSuccess;
}

MStatus MExternalContentInfoTable::addUnresolvedEntry(const MString& key, const MString& unresolvedLocation,
                                                      const MStringArray& roles) {
    return addUnresolvedEntry(key, unresolvedLocation, MString(), roles);
}

MStatus MExternalContentInfoTable::addUnresolvedEntry(const MString& key, const MString& unresolvedLocation,
                                                      const MString& contextNodeFullName,
                                                      const MStringArray& roles) {
    return addResolvedEntry(key, unresolvedLocation, MString(), contextNodeFullName, roles);
}

MStatus MExternalContentInfoTable::getInfo(const MString& key, MString& unresolvedLocation,
                                           MString& resolvedLocation, MStringArray& roles) const {
    MString context;
    return getInfo(key, unresolvedLocation, resolvedLocation, context, roles);
}

MStatus MExternalContentInfoTable::getInfo(const MString& key, MString& unresolvedLocation,
                                           MString& resolvedLocation, MString& contextNodeFullName,
                                           MStringArray& roles) const {
    const std::string k = key.asChar();
    for (size_t i = 0; i < entries_.size(); ++i) {
        if (entries_[i].key == k) {
            unresolvedLocation = MString(entries_[i].unresolved.c_str());
            resolvedLocation = MString(entries_[i].resolved.c_str());
            contextNodeFullName = MString(entries_[i].context.c_str());
            roles = entries_[i].roles;
            return MS::kSuccess;
        }
    }
    return MS::kFailure;
}

MStatus MExternalContentInfoTable::getEntry(unsigned int index, MString& key, MString& unresolvedLocation,
                                            MString& resolvedLocation, MStringArray& roles) const {
    MString context;
    return getEntry(index, key, unresolvedLocation, resolvedLocation, context, roles);
}

MStatus MExternalContentInfoTable::getEntry(unsigned int index, MString& key, MString& unresolvedLocation,
                                            MString& resolvedLocation, MString& contextNodeFullName,
                                            MStringArray& roles) const {
    if (index >= entries_.size()) return MS::kFailure;
    key = MString(entries_[index].key.c_str());
    unresolvedLocation = MString(entries_[index].unresolved.c_str());
    resolvedLocation = MString(entries_[index].resolved.c_str());
    contextNodeFullName = MString(entries_[index].context.c_str());
    roles = entries_[index].roles;
    return MS::kSuccess;
}

unsigned int MExternalContentInfoTable::length() const { return static_cast<unsigned int>(entries_.size()); }

// ---------------------------------------------------------------------------------------------------------------------
// MExternalContentLocationTable

MExternalContentLocationTable::MExternalContentLocationTable() {}
MExternalContentLocationTable::~MExternalContentLocationTable() {}

MStatus MExternalContentLocationTable::addEntry(const MString& key, const MString& location) {
    const std::string k = key.asChar();
    for (size_t i = 0; i < entries_.size(); ++i) {
        if (entries_[i].key == k) {
            entries_[i].location = location.asChar();
            return MS::kSuccess;
        }
    }
    Entry entry;
    entry.key = k;
    entry.location = location.asChar();
    entries_.push_back(entry);
    return MS::kSuccess;
}

MStatus MExternalContentLocationTable::getEntry(unsigned int index, MString& key, MString& location) const {
    if (index >= entries_.size()) return MS::kFailure;
    key = MString(entries_[index].key.c_str());
    location = MString(entries_[index].location.c_str());
    return MS::kSuccess;
}

MStatus MExternalContentLocationTable::getLocation(const MString& key, MString& location) const {
    const std::string k = key.asChar();
    for (size_t i = 0; i < entries_.size(); ++i) {
        if (entries_[i].key == k) {
            location = MString(entries_[i].location.c_str());
            return MS::kSuccess;
        }
    }
    return MS::kFailure;
}

unsigned int MExternalContentLocationTable::length() const { return static_cast<unsigned int>(entries_.size()); }
