// MPxFileResolver: URI resolution, scheme and name lookups, and the live-resolver registry.

#include <maya/MFnPlugin.h>
#include <maya/MPxFileResolver.h>
#include <maya/MStringArray.h>
#include <maya/MURI.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {

class TestResolver : public MPxFileResolver {
public:
    TestResolver() : saved(false), resolved(false), contextual(false) {}
    MString resolveURI(const MURI& uri, MPxFileResolver::MPxFileResolverMode mode, MStatus* status) override {
        resolved = true;
        lastMode = mode;
        if (status) *status = MS::kSuccess;
        return MString("resolved/") + uri.getFileName();
    }
    MString resolveURIWithContext(const MURI& uri, MPxFileResolver::MPxFileResolverMode mode,
                                  const MString& context, MStatus* status) override {
        contextual = true;
        lastContext = context;
        return resolveURI(uri, mode, status);
    }
    MString uriScheme() const override { return MString("aztest"); }
    void performAfterSaveURI(const MURI&, const MString& path) override {
        saved = true;
        savedPath = path;
    }
    bool saved;
    bool resolved;
    bool contextual;
    MPxFileResolver::MPxFileResolverMode lastMode;
    MString lastContext;
    MString savedPath;
};

}  // namespace

int main() {
    CHECK(std::string(MPxFileResolver::className()) == "MPxFileResolver");
    CHECK(MPxFileResolver::kNone == 1);
    CHECK(MPxFileResolver::kInput == 2);
    CHECK(MPxFileResolver::numURIResolvers() == 0);
    CHECK(MPxFileResolver::findURIResolverByScheme("aztest") == 0);
    CHECK(MPxFileResolver::getURIResolversByName().length() == 0);

    {
        TestResolver resolver;
        CHECK(resolver.resolverName() == MString());
        resolver.azSetResolverName("azResolver");
        CHECK(resolver.resolverName() == MString("azResolver"));
        CHECK(MPxFileResolver::numURIResolvers() == 1);
        CHECK(MPxFileResolver::findURIResolverByName("azResolver") == &resolver);
        CHECK(MPxFileResolver::findURIResolverByScheme("aztest") == &resolver);
        MStringArray names = MPxFileResolver::getURIResolversByName();
        MStringArray schemes = MPxFileResolver::getURIResolversByScheme();
        CHECK(names.length() == 1 && names[0] == MString("azResolver"));
        CHECK(schemes.length() == 1 && schemes[0] == MString("aztest"));

        MURI uri("aztest://folder/image.png");
        MStatus status = MS::kFailure;
        MString resolved = resolver.resolveURI(uri, MPxFileResolver::kInput, &status);
        CHECK(status == MS::kSuccess && resolved == MString("resolved/image.png"));
        CHECK(resolver.resolved && resolver.lastMode == MPxFileResolver::kInput);

        resolved = resolver.resolveURIWithContext(uri, MPxFileResolver::kNone, "|group|node", &status);
        CHECK(status == MS::kSuccess && resolved == MString("resolved/image.png"));
        CHECK(resolver.contextual && resolver.lastContext == MString("|group|node"));

        resolver.performAfterSaveURI(uri, "C:/cache/image.png");
        CHECK(resolver.saved && resolver.savedPath == MString("C:/cache/image.png"));
    }
    CHECK(MPxFileResolver::numURIResolvers() == 0);
    CHECK(MPxFileResolver::findURIResolverByName("azResolver") == 0);

    MPxFileResolver base;
    MURI uri("aztest://folder/image.png");
    MStatus status = MS::kSuccess;
    CHECK(base.resolveURI(uri, MPxFileResolver::kInput, &status) == MString());
    CHECK(status == MS::kNotImplemented);
    CHECK(base.uriScheme() == MString());
    return 0;
}
