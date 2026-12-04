// MConnectDisconnectAttrEdit: source and destination plugs, connection flag and inherited edit state.

#include <maya/MConnectDisconnectAttrEdit.h>
#include <maya/MEdit.h>
#include <maya/MPlug.h>

#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MEdit::className()) == "MEdit");
    CHECK(std::string(MConnectDisconnectAttrEdit::className()) == "MConnectDisconnectAttrEdit");

    MPlug source;
    MPlug destination;
    MConnectDisconnectAttrEdit connected(source, destination, true);
    MStatus status = MS::kFailure;
    CHECK(connected.srcPlug(&status).isNull());
    CHECK(status == MS::kSuccess);
    CHECK(connected.dstPlug(&status).isNull());
    CHECK(status == MS::kSuccess);
    CHECK(connected.srcPlugName(&status).length() == 0);
    CHECK(status == MS::kSuccess);
    CHECK(connected.dstPlugName(&status).length() == 0);
    CHECK(status == MS::kSuccess);
    CHECK(connected.isConnection());
    CHECK(connected.editType(&status) == MEdit::kConnectDisconnectEdit);
    CHECK(status == MS::kSuccess);

    CHECK(!connected.isApplied());
    CHECK(!connected.isFailed());
    CHECK(connected.isTopLevel());
    CHECK(connected.getString().length() == 0);
    CHECK(connected.setApplied(true) == MS::kSuccess);
    CHECK(connected.isApplied());
    CHECK(connected.setFailed(true) == MS::kSuccess);
    CHECK(connected.isFailed());
    CHECK(!connected.hasEditData());
    CHECK(!connected.matches(0));

    MConnectDisconnectAttrEdit disconnected(source, destination, false);
    CHECK(!disconnected.isConnection());
    CHECK(disconnected.editType() == MEdit::kConnectDisconnectEdit);

    MEdit* base = &connected;
    CHECK(base->editType() == MEdit::kConnectDisconnectEdit);
    return 0;
}
