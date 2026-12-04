// Aztek plug-in kit: the external content table a node reports.
#pragma once
#include "base.h"

// The external content a node depends on, with its unresolved and resolved locations, owner context and roles.
class MExternalContentInfoTable {
public:
    MExternalContentInfoTable();
    ~MExternalContentInfoTable();

    MStatus addResolvedEntry(const MString& key, const MString& unresolvedLocation,
                             const MString& resolvedLocation, const MStringArray& roles);
    MStatus addResolvedEntry(const MString& key, const MString& unresolvedLocation,
                             const MString& resolvedLocation, const MString& contextNodeFullName,
                             const MStringArray& roles);
    MStatus addUnresolvedEntry(const MString& key, const MString& unresolvedLocation,
                               const MStringArray& roles = MStringArray());
    MStatus addUnresolvedEntry(const MString& key, const MString& unresolvedLocation,
                               const MString& contextNodeFullName, const MStringArray& roles = MStringArray());

    MStatus getInfo(const MString& key, MString& unresolvedLocation, MString& resolvedLocation,
                    MStringArray& roles) const;
    MStatus getInfo(const MString& key, MString& unresolvedLocation, MString& resolvedLocation,
                    MString& contextNodeFullName, MStringArray& roles) const;
    MStatus getEntry(unsigned int index, MString& key, MString& unresolvedLocation, MString& resolvedLocation,
                     MStringArray& roles) const;
    MStatus getEntry(unsigned int index, MString& key, MString& unresolvedLocation, MString& resolvedLocation,
                     MString& contextNodeFullName, MStringArray& roles) const;

    unsigned int length() const;

private:
    struct Entry {
        std::string key;
        std::string unresolved;
        std::string resolved;
        std::string context;
        MStringArray roles;
    };
    std::vector<Entry> entries_;
};
