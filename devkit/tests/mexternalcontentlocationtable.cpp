// MExternalContentLocationTable: adding, updating, indexing and looking up content locations.

#include <maya/MExternalContentLocationTable.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MExternalContentLocationTable table;
    CHECK(table.length() == 0);

    CHECK(table.addEntry(MString("texture"), MString("/tmp/one.png")) == MS::kSuccess);
    CHECK(table.addEntry(MString("scene"), MString("/tmp/two.ma")) == MS::kSuccess);
    CHECK(table.length() == 2);

    MString key, location;
    CHECK(table.getEntry(0, key, location) == MS::kSuccess);
    CHECK(std::string(key.asChar()) == "texture");
    CHECK(std::string(location.asChar()) == "/tmp/one.png");
    CHECK(table.getEntry(1, key, location) == MS::kSuccess);
    CHECK(std::string(key.asChar()) == "scene");
    CHECK(std::string(location.asChar()) == "/tmp/two.ma");
    CHECK(table.getEntry(2, key, location) == MS::kFailure);

    CHECK(table.getLocation(MString("texture"), location) == MS::kSuccess);
    CHECK(std::string(location.asChar()) == "/tmp/one.png");
    CHECK(table.getLocation(MString("missing"), location) == MS::kFailure);

    CHECK(table.addEntry(MString("texture"), MString("/tmp/three.png")) == MS::kSuccess);
    CHECK(table.length() == 2);
    CHECK(table.getLocation(MString("texture"), location) == MS::kSuccess);
    CHECK(std::string(location.asChar()) == "/tmp/three.png");
    CHECK(table.getEntry(0, key, location) == MS::kSuccess);
    CHECK(std::string(location.asChar()) == "/tmp/three.png");
    return 0;
}
