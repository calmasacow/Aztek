#include <QApplication>
#include "host.h"
#include "aztek.h"
#include "scriptui.h"

#include <QJsonDocument>
#include <cstdio>

namespace az {

QString take(char* p) {
    if (!p) return QString();
    QString s = QString::fromUtf8(p);
    aztek_free(p);
    return s;
}

QJsonValue parse(const QString& s) {
    if (s.isEmpty()) return QJsonValue();
    QJsonDocument d = QJsonDocument::fromJson(("[" + s + "]").toUtf8());
    return d.array().at(0);
}

QJsonValue query(const char* what, const QString& arg) {
    return parse(take(aztek_query(what, arg.toUtf8().constData())));
}

QJsonObject completion_index() { return parse(take(aztek_completion_index())).toObject(); }

QJsonObject completion_class(const QString& module, const QString& name) {
    return parse(take(aztek_completion_class(module.toUtf8().constData(), name.toUtf8().constData()))).toObject();
}

QJsonObject state() { return query("state").toObject(); }

QJsonValue exec(const QString& name, const QJsonObject& call) {
    QByteArray c = QJsonDocument(call).toJson(QJsonDocument::Compact);
    QJsonObject r = parse(take(aztek_exec(name.toUtf8().constData(), c.constData()))).toObject();
    Host::get()->poke();
    if (r.contains("error")) return QJsonValue(QJsonValue::Undefined);
    return r.value("ok");
}

QJsonValue exec_quiet(const QString& name, const QJsonObject& call) {
    QByteArray c = QJsonDocument(call).toJson(QJsonDocument::Compact);
    QJsonObject r = parse(take(aztek_exec_quiet(name.toUtf8().constData(), c.constData()))).toObject();
    if (r.contains("error")) return QJsonValue(QJsonValue::Undefined);
    return r.value("ok");
}

QJsonValue ask(const QString& name, const QJsonObject& call) {
    QByteArray c = QJsonDocument(call).toJson(QJsonDocument::Compact);
    QJsonObject r = parse(take(aztek_ask(name.toUtf8().constData(), c.constData()))).toObject();
    if (r.contains("error")) return QJsonValue(QJsonValue::Undefined);
    return r.value("ok");
}

static QJsonValue run_mel(const QString& src) {
    return parse(take(aztek_mel(src.toUtf8().constData())));
}

QJsonValue mel_action(const QString& src) {
    QJsonValue r = run_mel(src);
    // Queue the edit's handles before the scene refresh drains the UI requests.
    QJsonArray wrap{r};
    query("uiAfterAction", QString::fromUtf8(QJsonDocument(wrap).toJson(QJsonDocument::Compact)));
    Host::get()->poke();
    return r;
}

QJsonValue mel(const QString& src) {
    QJsonValue v = run_mel(src);
    Host::get()->poke();
    return v;
}

void python(const QString& src) {
    aztek_python(src.toUtf8().constData());
    Host::get()->poke();
}

void profile_line(const QString& what, const QElapsedTimer& since) {
    static const bool on = qEnvironmentVariableIsSet("AZTEK_PROFILE");
    if (on) fprintf(stderr, "%s %.2f\n", qPrintable(what), since.nsecsElapsed() / 1e6);
}

Qt::WindowFlags editor_window_flags() {
    return Qt::Dialog | Qt::WindowTitleHint | Qt::WindowSystemMenuHint | Qt::WindowMinMaxButtonsHint | Qt::WindowCloseButtonHint;
}

QWidget* main_window_widget() {
    for (QWidget* w : QApplication::topLevelWidgets())
        if (w->inherits("QMainWindow")) return w;
    return nullptr;
}

void log(const QString& text, int kind) {
    aztek_log(text.toUtf8().constData(), kind);
    Host::get()->poke();
}

QString quote(const QString& s) { return s.contains(' ') ? "\"" + s + "\"" : s; }

Host* Host::get() {
    static Host* h = new Host();
    return h;
}

Host::Host() {
    aztek_init();
    timer_.setInterval(50);
    connect(&timer_, &QTimer::timeout, this, &Host::poke);
    timer_.start();
}

void Host::set_trax_selection(const QJsonArray& selection) {
    if (trax_selection_ == selection) return;
    trax_selection_ = selection;
    emit traxSelectionChanged();
}

void Host::set_discrete_hold(bool on) {
    if (discrete_hold_ == on) return;
    discrete_hold_ = on;
    emit discreteHoldChanged(on);
}

void Host::poke() {
    // A dialog's event loop on top of a suspended command: nothing new starts until it returns.
    if (aztek_ui_in_hook()) return;
    // Panels refreshing may run commands that poke again: the outer call picks those up.
    static bool busy = false;
    if (busy) return;
    busy = true;
    struct Done { ~Done() { busy = false; } } done;
    aztek_idle();
    scriptui_sync();
    QJsonArray lines = parse(take(aztek_take_log())).toArray();
    static bool echo = qEnvironmentVariableIsSet("AZTEK_ECHO");
    if (echo)
        for (const QJsonValue& l : lines) fprintf(stderr, "%s\n", l.toObject()["text"].toString().toUtf8().constData());
    if (!lines.isEmpty()) emit logLines(lines);
    quint64 v = aztek_version();
    if (v != version_) {
        version_ = v;
        emit sceneChanged();
    }
}

} // namespace az
