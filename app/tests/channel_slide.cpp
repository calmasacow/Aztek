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

    // A failed edit between two valid ones must leave one undoable step.
    az::apply_channel_slide({{"a.rz", 15}, {"missing.rz", 0}, {"b.rz", 25}}, 3, true);
    require(az::errors == 1);
    check(18);
    aztek_undo();
    check(15);
}
