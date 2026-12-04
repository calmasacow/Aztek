// MExternalContentLocationTable: the location values a node receives for its external content.

#include "internal.h"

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
