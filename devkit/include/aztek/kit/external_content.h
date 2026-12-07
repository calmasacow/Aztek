// Aztek plug-in kit: external content tables a node reports and receives.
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

// A plug-in URI resolver: turns a URI into the full path the file is read from or written to. A plug-in derives one and
// sets its name; the kit keeps the live resolvers so the static lookups can find them.
class MPxFileResolver {
public:
    enum MPxFileResolverMode { kNone = (1 << 0), kInput = (1 << 1) };

    MPxFileResolver();
    virtual ~MPxFileResolver();
    virtual MString resolveURI(const MURI& uriValue, MPxFileResolver::MPxFileResolverMode mode, MStatus* ReturnStatus = 0);
    virtual MString resolveURIWithContext(const MURI& uriValue, MPxFileResolver::MPxFileResolverMode mode,
                                          const MString& contextNodeFullName, MStatus* ReturnStatus = 0);
    virtual MString uriScheme() const;
    MString resolverName() const;
    virtual void performAfterSaveURI(const MURI& uriValue, const MString& resolvedFullPath);
    static const char* className() { return "MPxFileResolver"; }
    static MPxFileResolver* findURIResolverByScheme(const MString& uriScheme);
    static MPxFileResolver* findURIResolverByName(const MString& resolverName);
    static MStringArray getURIResolversByScheme();
    static MStringArray getURIResolversByName();
    static int numURIResolvers();

    // The kit's own: names and registers the resolver so the static lookups can find it.
    void azSetResolverName(const MString& resolverName);

private:
    MString resolverName_;
    bool registered_;
};
