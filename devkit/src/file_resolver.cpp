// MPxFileResolver: the plug-in URI resolver base and the kit's registry of live resolvers.

#include "internal.h"

#include <vector>

namespace {

std::vector<MPxFileResolver*>& resolvers() {
    static std::vector<MPxFileResolver*> live;
    return live;
}

void unregister(MPxFileResolver* resolver) {
    std::vector<MPxFileResolver*>& live = resolvers();
    for (std::vector<MPxFileResolver*>::iterator it = live.begin(); it != live.end(); ++it) {
        if (*it == resolver) {
            live.erase(it);
            return;
        }
    }
}

}  // namespace

MPxFileResolver::MPxFileResolver() : registered_(false) {}
MPxFileResolver::~MPxFileResolver() {
    if (registered_) unregister(this);
}
MString MPxFileResolver::resolveURI(const MURI& uriValue, MPxFileResolver::MPxFileResolverMode, MStatus* ReturnStatus) {
    if (ReturnStatus) *ReturnStatus = uriValue.isEmpty() ? MS::kInvalidParameter : MS::kNotImplemented;
    return MString();
}
MString MPxFileResolver::resolveURIWithContext(const MURI& uriValue, MPxFileResolver::MPxFileResolverMode mode,
                                               const MString&, MStatus* ReturnStatus) {
    return resolveURI(uriValue, mode, ReturnStatus);
}
MString MPxFileResolver::uriScheme() const { return MString(); }
MString MPxFileResolver::resolverName() const { return resolverName_; }
void MPxFileResolver::performAfterSaveURI(const MURI&, const MString&) {}
void MPxFileResolver::azSetResolverName(const MString& resolverName) {
    resolverName_ = resolverName;
    if (registered_) return;
    resolvers().push_back(this);
    registered_ = true;
}
MPxFileResolver* MPxFileResolver::findURIResolverByScheme(const MString& scheme) {
    std::vector<MPxFileResolver*>& live = resolvers();
    for (size_t i = 0; i < live.size(); ++i)
        if (live[i]->uriScheme() == scheme) return live[i];
    return 0;
}
MPxFileResolver* MPxFileResolver::findURIResolverByName(const MString& name) {
    std::vector<MPxFileResolver*>& live = resolvers();
    for (size_t i = 0; i < live.size(); ++i)
        if (live[i]->resolverName() == name) return live[i];
    return 0;
}
MStringArray MPxFileResolver::getURIResolversByScheme() {
    MStringArray out;
    std::vector<MPxFileResolver*>& live = resolvers();
    for (size_t i = 0; i < live.size(); ++i) {
        MString scheme = live[i]->uriScheme();
        if (scheme.length() > 0) out.append(scheme);
    }
    return out;
}
MStringArray MPxFileResolver::getURIResolversByName() {
    MStringArray out;
    std::vector<MPxFileResolver*>& live = resolvers();
    for (size_t i = 0; i < live.size(); ++i) {
        MString name = live[i]->resolverName();
        if (name.length() > 0) out.append(name);
    }
    return out;
}
int MPxFileResolver::numURIResolvers() { return (int)resolvers().size(); }
