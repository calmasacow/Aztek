// Linux, after building aztek_host, with HOST_LIB pointing to libaztek_host.a and Python 3.13 on PATH:
// g++ -std=c++20 -fPIC -ffunction-sections -fdata-sections -Wl,--gc-sections -Iapp/src app/tests/channel_slide.cpp app/src/viewport.cpp "$HOST_LIB" $(pkg-config --cflags --libs Qt6Widgets) $(python3.13-config --embed --ldflags) -o channel_slide
// No window or event loop is needed. Forward commands without polling the panels.
#include "aztek.h"
#include "host.h"
#include "viewport.h"
#include <QJsonDocument>
#include <source_location>
#include <cmath>

static void require(bool ok, std::source_location at = std::source_location::current()) {
    if (!ok) qFatal("Channel slide check failed at line %u", unsigned(at.line()));
}

namespace az {

static int errors = 0;

static QJsonValue command(const QString& name, const QJsonObject& call, bool quiet) {
    auto run = quiet ? aztek_exec_quiet : aztek_exec;
    char* text = run(name.toUtf8().constData(), QJsonDocument(call).toJson().constData());
    const auto reply = QJsonDocument::fromJson(text).object();
    aztek_free(text);
    if (reply.contains("error")) {
        ++errors;
        return QJsonValue::Undefined;
    }
    require(reply.contains("ok"));
    return reply["ok"];
}

QJsonValue exec(const QString& name, const QJsonObject& call) { return command(name, call, false); }
QJsonValue exec_quiet(const QString& name, const QJsonObject& call) { return command(name, call, true); }
}

int main() {
    aztek_init();
    aztek_free(aztek_mel("group -em -n a; group -em -n b; setAttr b.rz 10;"));
    const QList<QPair<QString, double>> plugs{{"a.rz", 0}, {"b.rz", 10}};
    auto check = [&](double delta) {
        for (const auto& [plug, start] : plugs) {
            const auto v = az::exec_quiet("getAttr", {{"args", QJsonArray{plug}}});
            require(v.isDouble() && std::abs(v.toDouble() - start - delta) < 1e-6);
        }
    };
    check(0);
    int previews = az::apply_channel_slide(plugs, 5, false);
    check(5);
    while (previews-- > 0) aztek_retract();
    check(0);
    az::apply_channel_slide(plugs, 15, true);
    check(15);
    // Visibility is already on. Its successful no-op must not cost another retract.
    const QList<QPair<QString, double>> mixed{{"a.visibility", 1}, {"b.rz", 25}};
    previews = az::apply_channel_slide(mixed, 5, false);
    require(previews == 1);
    while (previews-- > 0) aztek_retract();
    check(15);
    require(az::apply_channel_slide({{"a.visibility", 1}}, 5, false) == 0);
    // Even a stray retract cannot consume the committed slide.
    aztek_retract();
    check(15);
    aztek_undo();
    check(0);
    aztek_redo();
    check(15);

    const auto committed = aztek_newest_undo_id();
    az::apply_channel_slide({{"a.rz", 15}, {"b.rz", 25}}, 0, true);
    require(aztek_newest_undo_id() == committed);
    check(15);

    az::apply_channel_slide({{"a.rz", 15}}, 2, true);
    auto rotation = [](const QString& plug) {
        return az::exec_quiet("getAttr", {{"args", QJsonArray{plug}}}).toDouble();
    };
    require(std::abs(rotation("a.rz") - 17) < 1e-6);
    require(std::abs(rotation("b.rz") - 25) < 1e-6);
    aztek_undo();
    check(15);
    require(az::errors == 0);

    // An unknown plug is skipped without an error; the valid siblings still make one undoable step.
    require(az::apply_channel_slide({{"missing.rz", 0}}, 3, true) == 0);
    az::apply_channel_slide({{"a.rz", 15}, {"missing.rz", 0}, {"b.rz", 25}}, 3, true);
    require(az::errors == 0);
    require(std::abs(rotation("a.rz") - 18) < 1e-6);
    require(std::abs(rotation("b.rz") - 28) < 1e-6);
    aztek_undo();
    check(15);

    // A real setAttr failure between two valid edits still leaves both valid edits in one undoable step.
    aztek_free(aztek_mel("addAttr -ln badMat -dt matrix a;"));
    az::apply_channel_slide({{"a.rz", 15}, {"a.badMat", 0}, {"b.rz", 25}}, 3, true);
    require(az::errors == 1);
    require(std::abs(rotation("a.rz") - 18) < 1e-6);
    require(std::abs(rotation("b.rz") - 28) < 1e-6);
    aztek_undo();
    check(15);
    aztek_free(aztek_mel("deleteAttr a.badMat;"));
    require(az::errors == 1);
    az::errors = 0;

    // A locked channel is not slid, and a mixed selection slides only what can change.
    az::exec_quiet("setAttr", {{"args", QJsonArray{"b.rz"}}, {"lock", true}});
    const double locked_start = az::exec_quiet("getAttr", {{"args", QJsonArray{"b.rz"}}}).toDouble();
    require(az::apply_channel_slide({{"b.rz", locked_start}}, 5, false) == 0);
    require(std::abs(rotation("b.rz") - locked_start) < 1e-6);
    az::apply_channel_slide({{"b.rz", locked_start}}, 5, true);
    require(std::abs(rotation("b.rz") - locked_start) < 1e-6);
    az::apply_channel_slide({{"a.rz", 15}, {"b.rz", locked_start}}, 2, true);
    require(std::abs(rotation("a.rz") - 17) < 1e-6);
    require(std::abs(rotation("b.rz") - locked_start) < 1e-6);
    aztek_undo();
    check(15);
    az::exec_quiet("setAttr", {{"args", QJsonArray{"b.rz"}}, {"lock", false}});
    require(az::errors == 0);

    // A keyed channel still slides at the current frame, where setAttr holds the value.
    az::exec_quiet("setKeyframe", {{"args", QJsonArray{"a.ty"}}, {"time", 1.0}, {"value", 2.0}});
    require(az::apply_channel_slide({{"a.ty", 2.0}}, 4.0, false) == 1);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.ty"}}}).toDouble() - 6.0) < 1e-6);
    aztek_retract();
    az::apply_channel_slide({{"a.ty", 2.0}}, 4.0, true);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.ty"}}}).toDouble() - 6.0) < 1e-6);
    aztek_undo();
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.ty"}}}).toDouble() - 2.0) < 1e-6);

    // A plainly connected channel is not slid; setAttr would refuse it.
    az::exec_quiet("connectAttr", {{"args", QJsonArray{"a.tx", "b.tx"}}});
    az::exec_quiet("setAttr", {{"args", QJsonArray{"a.tx", 3.0}}});
    require(az::apply_channel_slide({{"b.tx", 0.0}}, 5.0, false) == 0);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"b.tx"}}}).toDouble() - 3.0) < 1e-6);

    // A whole Vec3 with a driven component is not slid, as setAttr rejects it too.
    aztek_free(aztek_mel("group -em -n conT; group -em -n conD; pointConstraint -st x conT conD;"));
    require(az::apply_channel_slide({{"conD.translate", 0.0}}, 5.0, true) == 0);
    require(az::errors == 0);

    // A whole Vec3 with one locked component is not slid, as setAttr rejects changing it.
    aztek_free(aztek_mel("group -em -n lockVec; setAttr -lock true lockVec.translateY;"));
    require(az::apply_channel_slide({{"lockVec.translate", 0.0}}, 5.0, true) == 0);
    require(az::apply_channel_slide({{"lockVec.translateY", 0.0}}, 5.0, true) == 0);
    require(az::errors == 0);

    // A display-layer driven channel is not slid; setAttr refuses it too.
    az::exec_quiet("createDisplayLayer", {{"args", QJsonArray{"b"}}, {"name", "slideLayer"}});
    const double layer_before = az::exec_quiet("getAttr", {{"args", QJsonArray{"b.overrideDisplayType"}}}).toDouble();
    require(az::apply_channel_slide({{"b.overrideDisplayType", layer_before}}, 2.0, false) == 0);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"b.overrideDisplayType"}}}).toDouble() - layer_before) < 1e-6);
    require(az::errors == 0);

    // A channel in an animation layer slides through its routing at the current frame.
    aztek_free(aztek_mel("animLayer -at a.rx slideLayerA; setKeyframe -al slideLayerA -t 1 -v 4 a.rx; currentTime 1;"));
    const double layered_start = az::exec_quiet("getAttr", {{"args", QJsonArray{"a.rx"}}}).toDouble();
    require(std::abs(layered_start - 4.0) < 1e-6);
    require(az::apply_channel_slide({{"a.rx", layered_start}}, 2.0, false) == 1);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.rx"}}}).toDouble() - 6.0) < 1e-6);
    aztek_retract();
    az::apply_channel_slide({{"a.rx", layered_start}}, 2.0, true);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.rx"}}}).toDouble() - 6.0) < 1e-6);
    aztek_undo();
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.rx"}}}).toDouble() - layered_start) < 1e-6);

    // A muted channel slides through its mute routing.
    aztek_free(aztek_mel("setAttr a.ry 5; mute a.ry;"));
    require(az::apply_channel_slide({{"a.ry", 5.0}}, 2.0, false) == 1);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.ry"}}}).toDouble() - 7.0) < 1e-6);
    aztek_retract();
    az::apply_channel_slide({{"a.ry", 5.0}}, 2.0, true);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.ry"}}}).toDouble() - 7.0) < 1e-6);
    aztek_undo();
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"a.ry"}}}).toDouble() - 5.0) < 1e-6);
    aztek_free(aztek_mel("mute -d -f a.ry;"));

    // A clip-channel routed channel slides like a curve at the current frame.
    aztek_free(aztek_mel("polyCube -n clipBox; setKeyframe -t 1 -v 0 -at tx clipBox; setKeyframe -t 10 -v 10 -at tx clipBox; character -n clipHero clipBox.tx; clip -n walkClip -s 1 -end 10 clipHero; currentTime 1;"));
    const double clip_start = az::exec_quiet("getAttr", {{"args", QJsonArray{"clipBox.tx"}}}).toDouble();
    require(az::apply_channel_slide({{"clipBox.tx", clip_start}}, 3.0, false) == 1);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"clipBox.tx"}}}).toDouble() - clip_start - 3.0) < 1e-6);
    aztek_retract();
    az::apply_channel_slide({{"clipBox.tx", clip_start}}, 3.0, true);
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"clipBox.tx"}}}).toDouble() - clip_start - 3.0) < 1e-6);
    aztek_undo();
    require(std::abs(az::exec_quiet("getAttr", {{"args", QJsonArray{"clipBox.tx"}}}).toDouble() - clip_start) < 1e-6);
    require(az::errors == 0);
}
