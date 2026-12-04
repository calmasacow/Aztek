// MExternalContentInfoTable: resolved and unresolved entries, key and index reads, roles and contexts.

#include <maya/MExternalContentInfoTable.h>
#include <maya/MStringArray.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    MExternalContentInfoTable table;
    CHECK(table.length() == 0);

    MStringArray roles;
    roles.append(MString("texture"));
    roles.append(MString("input"));
    CHECK(table.addResolvedEntry(MString("color"), MString("${TEXTURES}/color.png"),
                                 MString("/project/textures/color.png"), roles) == MS::kSuccess);
    CHECK(table.addResolvedEntry(MString("scene"), MString("${SCENES}/scene.ma"),
                                 MString("/project/scenes/scene.ma"), MString("|assembly"),
                                 roles) == MS::kSuccess);
    CHECK(table.length() == 2);

    MString unresolved, resolved, context;
    MStringArray readRoles;
    CHECK(table.getInfo(MString("color"), unresolved, resolved, readRoles) == MS::kSuccess);
    CHECK(std::string(unresolved.asChar()) == "${TEXTURES}/color.png");
    CHECK(std::string(resolved.asChar()) == "/project/textures/color.png");
    CHECK(readRoles.length() == 2);
    CHECK(std::string(readRoles[0].asChar()) == "texture");
    CHECK(table.getInfo(MString("scene"), unresolved, resolved, context, readRoles) == MS::kSuccess);
    CHECK(std::string(context.asChar()) == "|assembly");
    CHECK(readRoles.length() == 2);
    CHECK(table.getInfo(MString("missing"), unresolved, resolved, readRoles) == MS::kFailure);

    MString key;
    CHECK(table.getEntry(0, key, unresolved, resolved, readRoles) == MS::kSuccess);
    CHECK(std::string(key.asChar()) == "color");
    CHECK(readRoles.length() == 2);
    CHECK(table.getEntry(1, key, unresolved, resolved, context, readRoles) == MS::kSuccess);
    CHECK(std::string(key.asChar()) == "scene");
    CHECK(std::string(context.asChar()) == "|assembly");
    CHECK(table.getEntry(2, key, unresolved, resolved, readRoles) == MS::kFailure);

    MStringArray noRoles;
    CHECK(table.addUnresolvedEntry(MString("audio"), MString("${AUDIO}/sound.wav"), noRoles) == MS::kSuccess);
    CHECK(table.addUnresolvedEntry(MString("cache"), MString("${CACHE}/cache.abc"), MString("|assembly"),
                                   noRoles) == MS::kSuccess);
    CHECK(table.length() == 4);
    CHECK(table.getInfo(MString("audio"), unresolved, resolved, context, readRoles) == MS::kSuccess);
    CHECK(std::string(unresolved.asChar()) == "${AUDIO}/sound.wav");
    CHECK(resolved.length() == 0);
    CHECK(context.length() == 0);
    CHECK(table.getInfo(MString("cache"), unresolved, resolved, context, readRoles) == MS::kSuccess);
    CHECK(std::string(context.asChar()) == "|assembly");

    CHECK(table.addResolvedEntry(MString("color"), MString("${TEXTURES}/color2.png"),
                                 MString("/project/textures/color2.png"), roles) == MS::kSuccess);
    CHECK(table.length() == 4);
    CHECK(table.getInfo(MString("color"), unresolved, resolved, readRoles) == MS::kSuccess);
    CHECK(std::string(resolved.asChar()) == "/project/textures/color2.png");
    return 0;
}
