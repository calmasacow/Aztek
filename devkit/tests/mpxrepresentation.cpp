#include <maya/MPxRepresentation.h>
#include <maya/MExternalContentInfoTable.h>
#include <maya/MExternalContentLocationTable.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

// Keep these checks enabled in the default Release build.
#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

namespace {
class Representation : public MPxRepresentation {
public:
    Representation(MPxAssembly* assembly, const MString& name) : MPxRepresentation(assembly, name) {}
    bool activate() override { return true; }
    MString getType() const override { return MString("kitRepresentation"); }
};
}

int main() {
    Representation representation(0, MString("kitInput"));
    CHECK(std::string(representation.getName().asChar()) == "kitInput");
    CHECK(std::string(representation.getType().asChar()) == "kitRepresentation");
    CHECK(representation.activate());
    CHECK(representation.inactivate());
    CHECK(!representation.canApplyEdits());
    CHECK(representation._getAssembly() == 0);

    MExternalContentInfoTable info;
    CHECK(info.length() == 0);
    MStringArray roles;
    roles.append("texture");
    CHECK(info.addResolvedEntry("tex", "source.png", "/resolved/source.png", "rep", roles) == MS::kSuccess);
    CHECK(info.addUnresolvedEntry("ref", "reference.ma", "rep", roles) == MS::kSuccess);
    CHECK(info.length() == 2);
    CHECK(info.addUnresolvedEntry("", "missing.ma", "rep", roles) == MS::kInvalidParameter);

    MExternalContentLocationTable locations;
    CHECK(locations.length() == 0);
    CHECK(locations.addEntry("tex", "/new/source.png") == MS::kSuccess);
    CHECK(locations.addEntry("ref", "/new/reference.ma") == MS::kSuccess);
    CHECK(locations.length() == 2);
    MString key, location;
    CHECK(locations.getEntry(1, key, location) == MS::kSuccess);
    CHECK(std::string(key.asChar()) == "ref");
    CHECK(std::string(location.asChar()) == "/new/reference.ma");
    CHECK(locations.getEntry(2, key, location) == MS::kInvalidParameter);
    CHECK(locations.getLocation("tex", location) == MS::kSuccess);
    CHECK(std::string(location.asChar()) == "/new/source.png");
    CHECK(locations.getLocation("missing", location) == MS::kFailure);

    representation.getExternalContent(info);
    representation.setExternalContent(locations);
    return 0;
}
