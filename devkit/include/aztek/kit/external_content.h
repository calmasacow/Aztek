// Aztek plug-in kit: external content tables a node reports and receives.
#pragma once
#include "base.h"

// The new locations of a node's external content, keyed the same way as the information table.
class MExternalContentLocationTable {
public:
    MExternalContentLocationTable();
    ~MExternalContentLocationTable();

    MStatus addEntry(const MString& key, const MString& location);
    MStatus getEntry(unsigned int index, MString& key, MString& location) const;
    MStatus getLocation(const MString& key, MString& location) const;
    unsigned int length() const;

private:
    struct Entry {
        std::string key;
        std::string location;
    };
    std::vector<Entry> entries_;
};
