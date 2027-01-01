#include "panels.h"
#include "aztek.h"
#include "colorchooser.h"
#include <QStyle>
#include <QMouseEvent>
#include "host.h"
#include "themes.h"
#include "icons.h"
#include "viewport.h"
#include "widgets.h"

#include <QApplication>
#include <algorithm>
#include <QCheckBox>
#include <QComboBox>
#include <QDropEvent>
#include <QFormLayout>
#include <QHash>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QJsonArray>
#include <QJsonDocument>
#include <QKeyEvent>
#include <QLabel>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QPlainTextEdit>
#include <QPainter>
#include <QPushButton>
#include <QScrollArea>
#include <QScrollBar>
#include <QSignalBlocker>
#include <QSplitter>
#include <QTabWidget>
#include <QDockWidget>
#include <QActionGroup>
#include <QSettings>
#include <functional>
#include <tuple>
#include <QInputDialog>
#include <QGuiApplication>
#include <QPointer>
#include <QTimer>
#include <QToolBar>
#include <QToolButton>
#include <QTreeWidget>
#include <QVBoxLayout>

namespace az {

namespace {

QJsonObject args(const QJsonArray& a) {
    QJsonObject o;
    o["args"] = a;
    return o;
}

// The Channel Box's settings (Ctrl+right-click > Settings and Channel Names), kept between sessions.
// While a box draws, the settings channelBox gave it come first.
static QJsonObject g_cb_options;

QVariant cb_setting(const QString& key, const QVariant& fallback) {
    if (g_cb_options.contains(key)) return g_cb_options[key].toVariant();
    return QSettings().value("channelBox/" + key, fallback);
}

static const double kCbSpeeds[] = {0.01, 0.1, 1.0, 10.0};
static const char* kCbManipulators[] = {"none", "invisible", "standard"};

bool is_main_channel_box(const QString& box) { return box == "mainChannelBox"; }

// The live channelBox edit for one stored Channel Box setting, on the box that owns it.
QJsonObject cb_edit_call(const QString& box, const QString& key, const QVariant& v) {
    QJsonObject call{{"edit", true}, {"args", QJsonArray{box}}};
    if (key == "names") {
        call["niceNames"] = v.toInt() == 0;
        call["longNames"] = v.toInt() == 1;
    } else if (key == "namespace") {
        call["showNamespace"] = v.toBool();
    } else if (key == "precision") {
        call["precision"] = v.toInt();
    } else if (key == "hyperbolic") {
        call["hyperbolic"] = v.toBool();
    } else if (key == "speed") {
        call["speed"] = kCbSpeeds[qBound(0, v.toInt(), 3)];
    } else if (key == "manipulators") {
        call["useManips"] = kCbManipulators[qBound(0, v.toInt(), 2)];
    } else {
        return {};
    }
    return call;
}

// Seed the host's built-in Channel Box from the saved Qt settings at startup, before any script can query it.
void seed_channel_box_settings() {
    QSettings s;
    QJsonObject call{{"edit", true}, {"args", QJsonArray{"mainChannelBox"}}};
    bool any = false;
    auto add = [&](const char* flag, const QJsonValue& v) {
        call[flag] = v;
        any = true;
    };
    if (s.contains("channelBox/names")) {
        const int i = s.value("channelBox/names").toInt();
        add("niceNames", i == 0);
        call["longNames"] = i == 1;
        any = true;
    }
    if (s.contains("channelBox/namespace")) add("showNamespace", s.value("channelBox/namespace").toBool());
    if (s.contains("channelBox/precision")) add("precision", s.value("channelBox/precision").toInt());
    if (s.contains("channelBox/hyperbolic")) add("hyperbolic", s.value("channelBox/hyperbolic").toBool());
    if (s.contains("channelBox/speed")) add("speed", kCbSpeeds[qBound(0, s.value("channelBox/speed").toInt(), 3)]);
    if (s.contains("channelBox/manipulators")) add("useManips", kCbManipulators[qBound(0, s.value("channelBox/manipulators").toInt(), 2)]);
    if (any) exec_quiet("channelBox", call);
}

// Keep the saved settings in step with the host's live Channel Box values, including script edits.
void cb_sync_saved(const QJsonObject& options) {
    QSettings s;
    auto save = [&](const char* key, const QVariant& v) {
        const QString full = QString("channelBox/") + key;
        if (!s.contains(full) || s.value(full) != v) s.setValue(full, v);
    };
    if (options.contains("names")) save("names", options["names"].toInt());
    if (options.contains("namespace")) save("namespace", options["namespace"].toBool());
    if (options.contains("precision")) save("precision", options["precision"].toInt());
    if (options.contains("hyperbolic")) save("hyperbolic", options["hyperbolic"].toBool());
    if (options.contains("speed")) save("speed", options["speed"].toInt());
    if (options.contains("manipulators")) save("manipulators", options["manipulators"].toInt());
}

// A Channel Box setting changed in its menus or buttons: kept between sessions for the main box, and told to the box
// it belongs to so channelBox -q says it.
void cb_store(const QString& box, const QString& key, const QVariant& v) {
    const QJsonObject call = cb_edit_call(box, key, v);
    if (call.isEmpty()) return;
    if (is_main_channel_box(box)) QSettings().setValue("channelBox/" + key, v);
    exec_quiet("channelBox", call);
}

QString fmt(double v) {
    // Three decimals as the reference shows by default; Settings > Change Precision sets another.
    const int places = cb_setting("precision", 3).toInt();
    QString s = QString::number(v, 'f', places);
    if (s.startsWith('-') && s.toDouble() == 0.0) s = s.mid(1);
    return s;
}

QString value_text(const QJsonObject& ch) {
    QJsonValue v = ch["value"];
    QString t = ch["type"].toString();
    if (t == "bool") return v.toBool() ? "on" : "off";
    if (t == "enum") {
        QJsonArray names = ch["enum"].toArray();
        int i = v.toInt();
        if (i >= 0 && i < names.size()) return names[i].toString();
        return QString::number(i);
    }
    if (t == "int") return QString::number(v.toInteger());
    if (t == "float") return fmt(v.toDouble());
    if (t == "string") return v.toString();
    return QString();
}

// Text typed into a field to the setAttr value for its type.
QJsonValue typed(const QString& t, const QString& text, const QJsonObject& ch) {
    QString s = text.trimmed();
    if (t == "bool") return QJsonValue(s == "on" || s == "1" || s == "true" || s == "yes");
    if (t == "int") return QJsonValue(qint64(s.toDouble()));
    if (t == "enum") {
        QJsonArray names = ch["enum"].toArray();
        for (int i = 0; i < names.size(); ++i)
            if (names[i].toString().compare(s, Qt::CaseInsensitive) == 0) return QJsonValue(i);
        return QJsonValue(qint64(s.toDouble()));
    }
    if (t == "float") return QJsonValue(s.toDouble());
    return QJsonValue(s);
}

void set_attr(const QString& plug, const QJsonValue& v, const QString& type) {
    QJsonObject call = args(QJsonArray{plug, v});
    if (type == "string") call["type"] = "string";
    exec("setAttr", call);
}

} // namespace

// ---------------------------------------------------------------------------------------------------------------------

Panel::Panel(QWidget* parent) : QWidget(parent) {
    connect(Host::get(), &Host::sceneChanged, this, &Panel::schedule);
}

void Panel::schedule() {
    if (pending_) return;
    pending_ = true;
    QTimer::singleShot(0, this, [this] {
        pending_ = false;
        // Not seen (closed, or a tab behind another): brought up to date when it shows, as showEvent schedules.
        if (!isVisible()) return;
        // Just shown, its window not laid out yet: nothing of it is on screen for a moment. It looks again shortly, or it
        // stayed out of date until the next change in the scene (#185). A tab behind another stops after a while and
        // waits for its dock to say it shows.
        if (visibleRegion().isEmpty()) {
            if (retries_ < 20) {
                ++retries_;
                QTimer::singleShot(50, this, [this] { schedule(); });
            }
            return;
        }
        retries_ = 0;
        if (!live_during_drag() && QApplication::mouseButtons() != Qt::NoButton && !underMouse()) {
            if (!waiting_for_release_) {
                waiting_for_release_ = true;
                auto* t = new QTimer(this);
                t->setInterval(80);
                connect(t, &QTimer::timeout, this, [this, t] {
                    if (QApplication::mouseButtons() != Qt::NoButton) return;
                    t->deleteLater();
                    waiting_for_release_ = false;
                    schedule();
                });
                t->start();
            }
            return;
        }
        // Don't pull a field out from under the user's typing.
        QWidget* f = QApplication::focusWidget();
        if (f && isAncestorOf(f) && f->property("editing").toBool()) return;
        QElapsedTimer t;
        t.start();
        refresh();
        profile_line(QString("panel %1").arg(metaObject()->className()), t);
    });
}

void Panel::showEvent(QShowEvent*) {
    retries_ = 0;
    schedule();
    // A dock tabbed behind another counts as shown with nothing of it on screen, so it waits; bringing its tab to the
    // front shows nothing new, only the dock says so. Tool Settings behind the Outliner stayed empty (#105).
    // Each panel watches its own dock, and the looks it took while hidden start again from none: a panel shown behind
    // another at start-up used them all up, and its tab brought to the front later never refreshed it (#253).
    for (QWidget* up = parentWidget(); up; up = up->parentWidget())
        if (auto* dock = qobject_cast<QDockWidget*>(up)) {
            if (watched_dock_ != dock) {
                watched_dock_ = dock;
                connect(dock, &QDockWidget::visibilityChanged, this, [this](bool on) {
                    if (!on) return;
                    retries_ = 0;
                    QTimer::singleShot(0, this, [this] { schedule(); });
                });
            }
            break;
        }
}

// ---------------------------------------------------------------------------------------------------------------------

// Channel names picked in the channel box (the reference's highlighted channels): their attribute names, kept across refreshes.
static QStringList g_channel_sel;
static QList<QLabel*> g_channel_labels;
// The value fields, which light up with their names when picked (#161).
static QList<QLineEdit*> g_channel_fields;
// Where a Shift+click or a drag over the names starts its range.
static QString g_channel_anchor;
// attr to whole plug for the picked channels under INPUTS or OUTPUTS, rebuilt from the rows of the current selection.
static QHash<QString, QString> g_input_plugs;
// Side-node plugs a script picked or a rename produced, kept only while their node is in the current selection's side
// nodes so a collapsed INPUTS or OUTPUTS row never falls back to another object's node.
static QHash<QString, QString> g_script_plugs;
// A lead input channel's plug to the same channel on the matching input nodes of the other selected objects. The
// match is by input stack index, node type and attribute name, as the reference does.
static QHash<QString, QStringList> g_input_nodes;

QStringList selected_channels() {
    return g_channel_sel;
}

QStringList selected_channel_plugs() {
    QStringList out;
    for (const QJsonValue& v : state()["selection"].toArray()) {
        const QString node = v.toString().section('.', 0, 0);
        if (node.isEmpty()) continue;
        for (const QString& a : g_channel_sel) {
            if (!ask("attributeQuery", QJsonObject{{"exists", true}, {"node", node}, {"args", QJsonArray{a}}}).toBool()) continue;
            const QString p = node + "." + a;
            if (!out.contains(p)) out << p;
        }
    }
    for (const QString& p : selected_input_plugs())
        if (!out.contains(p)) out << p;
    return out;
}

QStringList selected_input_plugs() {
    QStringList out;
    auto add = [&](const QString& plug) {
        QString attr = plug.section('.', -1);
        QStringList nodes = g_input_nodes.value(plug);
        if (nodes.isEmpty()) nodes << plug.section('.', 0, -2);
        for (const QString& n : nodes) {
            QString p = n + "." + attr;
            if (!out.contains(p)) out << p;
        }
    };
    // Read the labels, not only g_input_plugs: a drag over the names picks a run without a press on each label.
    for (QLabel* l : g_channel_labels) {
        if (!g_channel_sel.contains(l->property("attr").toString())) continue;
        QVariant input = l->property("inputPlug");
        if (input.isValid()) add(input.toString());
    }
    // A script's channelBox -select pick may have no label for the input yet.
    for (const QString& a : g_channel_sel) {
        if (!g_input_plugs.contains(a)) continue;
        QString plug = g_input_plugs[a];
        bool seen = false;
        for (QLabel* l : g_channel_labels)
            seen = seen || (l->property("attr").toString() == a && l->property("inputPlug").isValid());
        if (!seen) add(plug);
    }
    return out;
}

static bool cb_json_on(const QJsonValue& v, bool fallback = false) {
    if (v.isBool()) return v.toBool();
    if (v.isDouble()) return v.toDouble() != 0.0;
    if (v.isString()) return v.toString() == "true" || v.toString() == "on" || v.toString() == "1";
    return fallback;
}

QJsonValue cb_box_flag(const QString& box, const char* flag) {
    return ask("channelBox", QJsonObject{{"query", true}, {"args", QJsonArray{box}}, {flag, true}});
}

int box_manipulators(const QString& box) {
    const QString s = cb_box_flag(box, "useManips").toString("standard");
    return s == "none" ? 0 : s == "invisible" ? 1 : 2;
}

int box_speed(const QString& box) {
    const double v = cb_box_flag(box, "speed").toDouble(1.0);
    return v < 0.05 ? 0 : v < 0.5 ? 1 : v < 5.0 ? 2 : 3;
}

bool box_hyperbolic(const QString& box) {
    return cb_box_flag(box, "hyperbolic").toBool();
}

int box_precision(const QString& box) {
    return cb_box_flag(box, "precision").toInt(3);
}

bool box_namespace(const QString& box) {
    return cb_json_on(cb_box_flag(box, "showNamespace"), true);
}

int box_names(const QString& box) {
    if (cb_json_on(cb_box_flag(box, "niceNames"), true)) return 0;
    return cb_json_on(cb_box_flag(box, "longNames")) ? 1 : 2;
}

// The live settings of one Channel Box, also when it has no selection so its snapshot is null.
QJsonObject live_box_options(const QString& box) {
    QJsonObject o;
    o["names"] = box_names(box);
    o["namespace"] = box_namespace(box);
    o["precision"] = box_precision(box);
    o["hyperbolic"] = box_hyperbolic(box);
    o["speed"] = box_speed(box);
    o["manipulators"] = box_manipulators(box);
    return o;
}

int channel_box_manipulators() { return box_manipulators("mainChannelBox"); }
int channel_box_speed() { return box_speed("mainChannelBox"); }
bool channel_box_hyperbolic() { return box_hyperbolic("mainChannelBox"); }
int channel_box_precision() { return box_precision("mainChannelBox"); }
bool channel_box_namespace() { return box_namespace("mainChannelBox"); }
int channel_box_names() { return box_names("mainChannelBox"); }

// The INPUTS or OUTPUTS node a picked side channel belongs to, or empty for a main object channel.
QString channel_side_node(const QString& attr) {
    for (QLabel* l : g_channel_labels)
        if (l->property("attr").toString() == attr && l->property("inputPlug").isValid()) return l->property("node").toString();
    const QString plug = g_input_plugs.value(attr);
    return plug.isEmpty() ? QString() : plug.section('.', 0, -2);
}

QString side_node_of_plug(const QString& plug) {
    return plug.section('.', 0, -2);
}

// Keep the side-plug map on this selection: a shown INPUTS or OUTPUTS row wins, a script pick or rename survives only
// while its node is one of this selection's side nodes, and an ordinary row pick is let go when its row is collapsed or
// another object is selected.
void refresh_channel_side_plugs(const QJsonObject& cb) {
    QSet<QString> current;
    auto add_nodes = [&](const QJsonValue& nodes) {
        for (const QJsonValue& n : nodes.toArray()) {
            const QString p = n.toObject()["path"].toString();
            if (!p.isEmpty()) current.insert(p);
        }
    };
    add_nodes(cb["inputs"]);
    add_nodes(cb["outputs"]);
    for (auto it = g_script_plugs.begin(); it != g_script_plugs.end();) {
        if (!g_channel_sel.contains(it.key()) || !current.contains(side_node_of_plug(it.value()))) it = g_script_plugs.erase(it);
        else ++it;
    }
    QHash<QString, QString> updated;
    for (const QString& a : g_channel_sel) {
        bool found = false;
        for (QLabel* l : g_channel_labels)
            if (l->property("attr").toString() == a && l->property("inputPlug").isValid()) {
                updated.insert(a, l->property("inputPlug").toString());
                found = true;
                break;
            }
        if (found) continue;
        const QString scripted = g_script_plugs.value(a);
        if (!scripted.isEmpty()) updated.insert(a, scripted);
    }
    g_input_plugs = updated;
}

// Send the picked channels, their side-node plugs and the highlighted side channel's Show Manipulator handle. Safe to
// call on every refresh: it never changes the temporary tool override.
void sync_channel_picks(int manips) {
    QJsonArray attrs, plugs;
    for (const QString& a : g_channel_sel) attrs.append(a);
    for (const QString& p : selected_input_plugs()) plugs.append(p);
    query("uiChannelPicks", QString::fromUtf8(QJsonDocument(QJsonObject{{"attrs", attrs}, {"plugs", plugs}}).toJson(QJsonDocument::Compact)));
    QString active;
    if (manips == 2 && !g_channel_sel.isEmpty()) {
        const QString last = g_channel_sel.last();
        bool side = g_input_plugs.contains(last);
        if (!side)
            for (QLabel* l : g_channel_labels)
                if (l->property("attr").toString() == last && l->property("inputPlug").isValid()) {
                    side = true;
                    break;
                }
        if (side) active = last;
    }
    if (query("uiShowManipAttr", active).toBool())
        for (QWidget* w : QApplication::allWidgets())
            if (auto* v = qobject_cast<ViewportWidget*>(w)) v->update();
}

// The last picked transform channel supplies a temporary manipulator only under Standard Manipulators. Only pick
// changes and a change of the setting call this: activating a tool cancels the override until the next pick.
void sync_channel_tool(int manips) {
    // Only Standard Manipulators takes the temporary channel manipulator; Invisible allows the slider alone.
    const QString attr = manips != 2 || g_channel_sel.isEmpty() ? QString() : g_channel_sel.last();
    if (query("uiChannelSpace", attr).toBool())
        for (QWidget* w : QApplication::allWidgets())
            if (auto* v = qobject_cast<ViewportWidget*>(w)) v->update();
}

void tell_channel_space() {
    const int manips = channel_box_manipulators();
    sync_channel_picks(manips);
    sync_channel_tool(manips);
}

namespace {
void restyle_channel_labels();
}

void clear_channel_selection() {
    g_channel_sel.clear();
    g_input_plugs.clear();
    g_script_plugs.clear();
    g_channel_anchor.clear();
    restyle_channel_labels();
}

namespace {

void restyle_channel_labels() {
    tell_channel_space();
    for (QLabel* l : g_channel_labels) {
        l->setProperty("picked", g_channel_sel.contains(l->property("attr").toString()));
        l->style()->unpolish(l);
        l->style()->polish(l);
    }
    for (QLineEdit* f : g_channel_fields) {
        const bool on = g_channel_sel.contains(f->property("attr").toString());
        if (f->property("picked").toBool() == on) continue;
        f->setProperty("picked", on);
        f->style()->unpolish(f);
        f->style()->polish(f);
    }
}

// The widget under a global position, also on platforms where widgetAt has no windowing backend (offscreen checks).
QWidget* channel_widget_at(const QPoint& pos) {
    if (QWidget* at = QApplication::widgetAt(pos)) return at;
    QWidget* found = nullptr;
    for (QWidget* top : QApplication::topLevelWidgets()) {
        if (!top->isVisible() || !top->geometry().contains(pos)) continue;
        QWidget* w = top;
        while (w->isVisible()) {
            QWidget* child = w->childAt(w->mapFromGlobal(pos));
            if (!child || !child->isVisible()) break;
            w = child;
        }
        found = w;
    }
    return found;
}

// The channel names from the anchor's row to this one, in the order the box shows them.
QStringList channel_range(const QString& to) {
    int a = -1, b = -1;
    for (int i = 0; i < g_channel_labels.size(); ++i) {
        QString n = g_channel_labels[i]->property("attr").toString();
        if (a < 0 && n == g_channel_anchor) a = i;
        if (b < 0 && n == to) b = i;
    }
    if (a < 0 || b < 0) return {to};
    QStringList out;
    for (int i = qMin(a, b); i <= qMax(a, b); ++i) {
        QString n = g_channel_labels[i]->property("attr").toString();
        if (!out.contains(n)) out << n;
    }
    return out;
}

// The reference's picking, on a name or a value: click picks one, Ctrl+click toggles, Shift+click picks the run from the
// last click. A click on a value that is already picked keeps the others, so the value typed there goes to all of them.
void pick_channel(const QString& a, Qt::KeyboardModifiers mods, bool on_value) {
    g_script_plugs.clear();
    query("uiChannelFreshPick", QString());
    if (mods & Qt::ControlModifier) {
        if (g_channel_sel.contains(a)) g_channel_sel.removeAll(a);
        else g_channel_sel << a;
        g_channel_anchor = a;
    } else if ((mods & Qt::ShiftModifier) && !g_channel_anchor.isEmpty()) {
        g_channel_sel = channel_range(a);
    } else if (!(on_value && g_channel_sel.contains(a))) {
        g_channel_sel = {a};
        g_input_plugs.clear();
        g_channel_anchor = a;
    }
}

// A value field: a click picks its channel the same way, before the field takes the focus. A drag over the values picks
// the run, as a drag over the names does, and what's typed next goes to all of them (#161).
class ChannelValueClicks : public QObject {
public:
    using QObject::QObject;
protected:
    bool eventFilter(QObject* o, QEvent* e) override {
        // A click into a value, or a double-click on it, takes the whole value, so what's typed replaces it, as in the
        // reference; a double-click would otherwise take only the word under it (#200).
        if (e->type() == QEvent::MouseButtonDblClick && static_cast<QMouseEvent*>(e)->button() == Qt::LeftButton) {
            if (auto* f = qobject_cast<QLineEdit*>(o)) {
                f->setFocus(Qt::MouseFocusReason);
                f->selectAll();
                return true;
            }
        }
        // A click that brings the focus into a value takes the whole value once the click is over: the field puts
        // its cursor where the press was.
        if (e->type() == QEvent::FocusIn && static_cast<QFocusEvent*>(e)->reason() == Qt::MouseFocusReason) select_on_release_ = true;
        if (e->type() == QEvent::MouseButtonPress && static_cast<QMouseEvent*>(e)->button() == Qt::LeftButton) {
            pick_channel(o->property("attr").toString(), static_cast<QMouseEvent*>(e)->modifiers(), true);
            restyle_channel_labels();
            dragged_ = false;
            if (!(static_cast<QMouseEvent*>(e)->modifiers() & (Qt::ControlModifier | Qt::ShiftModifier))) g_channel_anchor = o->property("attr").toString();
        } else if (e->type() == QEvent::MouseMove && (static_cast<QMouseEvent*>(e)->buttons() & Qt::LeftButton) && !g_channel_anchor.isEmpty()) {
            QWidget* over = channel_widget_at(static_cast<QMouseEvent*>(e)->globalPosition().toPoint());
            auto* field = qobject_cast<QLineEdit*>(over);
            auto* name = qobject_cast<QLabel*>(over);
            QString attr;
            if (field && g_channel_fields.contains(field)) attr = field->property("attr").toString();
            else if (name && g_channel_labels.contains(name)) attr = name->property("attr").toString();
            if (attr.isEmpty() || (!dragged_ && attr == o->property("attr").toString())) return false;
            dragged_ = true;
            QStringList run = channel_range(attr);
            if (run != g_channel_sel) {
                g_channel_sel = run;
                restyle_channel_labels();
            }
            // The run, not the text under the drag.
            return true;
        } else if (e->type() == QEvent::MouseButtonRelease && (dragged_ || select_on_release_)) {
            dragged_ = false;
            select_on_release_ = false;
            if (auto* f = qobject_cast<QLineEdit*>(o)) {
                QPointer<QLineEdit> keep(f);
                QTimer::singleShot(0, f, [keep] {
                    if (!keep) return;
                    keep->setFocus(Qt::MouseFocusReason);
                    keep->selectAll();
                });
            }
        }
        return false;
    }

private:
    bool dragged_ = false;
    bool select_on_release_ = false;
};

// A channel name: click picks it, Ctrl+click toggles, Shift+click or a drag down the names picks a run.
class ChannelLabel : public QLabel {
public:
    ChannelLabel(const QString& text, QWidget* parent) : QLabel(text, parent) {}
protected:
    void mouseMoveEvent(QMouseEvent* e) override {
        if (!(e->buttons() & Qt::LeftButton) || g_channel_anchor.isEmpty()) return QLabel::mouseMoveEvent(e);
        auto* over = qobject_cast<QLabel*>(channel_widget_at(e->globalPosition().toPoint()));
        if (!over || !g_channel_labels.contains(over)) return;
        QStringList run = channel_range(over->property("attr").toString());
        if (run == g_channel_sel) return;
        g_channel_sel = run;
        restyle_channel_labels();
    }
    void mousePressEvent(QMouseEvent* e) override {
        if (e->button() != Qt::LeftButton) return QLabel::mousePressEvent(e);
        QString a = property("attr").toString();
        pick_channel(a, e->modifiers(), false);
        if (property("inputPlug").isValid())
            g_input_plugs[a] = property("inputPlug").toString();
        else
            g_input_plugs.remove(a);
        restyle_channel_labels();
    }
    void mouseReleaseEvent(QMouseEvent* e) override {
        QLabel::mouseReleaseEvent(e);
        if (e->button() != Qt::LeftButton || !property("inputPlug").isValid()) return;
        // Showing the node's handles is deferred to the release. Doing it on the press changed the tool under the mouse
        // and stopped a drag down the input names after the first label.
        QString plug = property("inputPlug").toString();
        const int manips = channel_box_manipulators();
        if (manips == 2) query("uiShowManip", plug.section('.', 0, -2));
        // show_node lets the highlighted handle go; the pick sync lights this one again.
        sync_channel_picks(manips);
    }
};

// A value typed into a field. When its channel is picked, it goes to every picked channel of that node, and for the
// objects' own channels to every selected object, as one undo step. +=, -=, *= and /= work on each plug's own value.
void commit_channels(QLabel* edited, const QString& plug, const QString& text) {
    QString attr = edited->property("attr").toString();
    QString node = edited->property("node").toString();
    QList<QJsonObject> chans;
    if (g_channel_sel.contains(attr)) {
        for (QLabel* l : g_channel_labels)
            if (l->property("node").toString() == node && g_channel_sel.contains(l->property("attr").toString()))
                chans << QJsonObject::fromVariantMap(l->property("channel").toMap());
    } else {
        chans << QJsonObject::fromVariantMap(edited->property("channel").toMap());
    }
    QStringList nodes = edited->property("parallelNodes").toStringList();
    if (nodes.isEmpty()) {
        nodes << node;
        if (edited->property("main").toBool()) {
            nodes.clear();
            for (const QJsonValue& v : state()["selection"].toArray()) {
                QString n = v.toString().section('.', 0, 0);
                if (!nodes.contains(n)) nodes << n;
            }
            if (nodes.isEmpty()) nodes << node;
        }
    }
    QString t = text.trimmed();
    QString op;
    for (QString o : {"+=", "-=", "*=", "/="})
        if (t.startsWith(o)) op = o;
    bool many = chans.size() * nodes.size() > 1;
    if (many) exec_quiet("undoInfo", QJsonObject{{"openChunk", true}});
    for (const QJsonObject& c : chans) {
        QString type = c["type"].toString();
        if (c["state"].toString() == "locked" && c["plug"].toString() != plug) continue;
        for (const QString& n : nodes) {
            QString p = n + "." + c["attr"].toString();
            QString value = t;
            if (!op.isEmpty() && (type == "float" || type == "int")) {
                double current = p == c["plug"].toString() ? c["value"].toDouble() : ask("getAttr", args(QJsonArray{p})).toDouble();
                double x = t.mid(2).toDouble();
                double r = op == "+=" ? current + x : op == "-=" ? current - x : op == "*=" ? current * x : (x != 0 ? current / x : current);
                value = QString::number(r, 'g', 12);
            }
            set_attr(p, typed(type, value, c), type);
        }
    }
    if (many) exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}});
}

// A value chosen from a row's dropdown. A main row's value goes to every selected object, as typed values do; a
// shape's or an input's row changes only that node. Visibility and the enums use this path.
void set_channel_value(QLineEdit* edit, const QString& plug, const QJsonObject& ch, const QJsonValue& value) {
    QString attr = ch["attr"].toString();
    QString type = ch["type"].toString();
    QStringList nodes = edit->property("parallelNodes").toStringList();
    if (nodes.isEmpty() && edit->property("main").toBool()) {
        for (const QJsonValue& v : state()["selection"].toArray()) {
            QString n = v.toString().section('.', 0, 0);
            if (!nodes.contains(n)) nodes << n;
        }
    }
    if (nodes.isEmpty()) nodes << plug.section('.', 0, 0);
    if (nodes.size() > 1) exec_quiet("undoInfo", QJsonObject{{"openChunk", true}});
    for (const QString& n : nodes) set_attr(n + "." + attr, value, type);
    if (nodes.size() > 1) exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}});
}

void fill_channels_menu(QMenu* m, bool titled, const QString& box = "mainChannelBox");

// A channel row: right-aligned name, value field. Enter commits a setAttr.
QWidget* channel_row(const QJsonObject& ch, QWidget* parent, int label_width, const QString& box) {
    auto* row = new QWidget(parent);
    auto* h = new QHBoxLayout(row);
    h->setContentsMargins(0, 0, 0, 0);
    h->setSpacing(4);
    const int names = cb_setting("names", 0).toInt();
    const QString shown = names == 1 ? ch["attr"].toString() : names == 2 ? ch["short"].toString(ch["attr"].toString()) : ch["nice"].toString();
    QStringList parallel;
    auto* label = new ChannelLabel(shown, row);
    label->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
    label->setFixedWidth(label_width);
    label->setToolTip(ch["plug"].toString());
    label->setObjectName("channelName");
    label->setProperty("attr", ch["attr"].toString());
    if (parent->property("inInputs").toBool()) {
        QString plug = ch["plug"].toString();
        label->setProperty("inputPlug", plug);
        parallel = g_input_nodes.value(plug);
        if (!parallel.isEmpty()) label->setProperty("parallelNodes", parallel);
    }
    label->setProperty("picked", g_channel_sel.contains(ch["attr"].toString()));
    // The node the row belongs to, and whether it is the selected objects' own channel (the value goes to every
    // selected object) or a shape's or an input's (the value goes to that node).
    QString node = ch["plug"].toString().section('.', 0, -2);
    label->setProperty("node", node);
    label->setProperty("main", parent->property("mainNode").toString() == node);
    label->setProperty("channel", ch.toVariantMap());
    // channelBox -attrColor and -attrBgColor.
    {
        QString style;
        auto colour = [](const QJsonValue& v) {
            QJsonArray a = v.toArray();
            return a.size() >= 3 ? QColor::fromRgbF(float(a[0].toDouble()), float(a[1].toDouble()), float(a[2].toDouble())).name() : QString();
        };
        if (!colour(ch["fg"]).isEmpty()) style += "color: " + colour(ch["fg"]) + ";";
        if (!colour(ch["bg"]).isEmpty()) style += "background-color: " + colour(ch["bg"]) + ";";
        if (!style.isEmpty()) label->setStyleSheet("QLabel { " + style + " }");
    }
    g_channel_labels << label;
    auto* edit = new QLineEdit(value_text(ch), row);
    edit->setProperty("attr", ch["attr"].toString());
    edit->setProperty("picked", g_channel_sel.contains(ch["attr"].toString()));
    edit->setProperty("main", label->property("main"));
    if (!parallel.isEmpty()) edit->setProperty("parallelNodes", parallel);
    g_channel_fields << edit;
    static auto* clicks = new ChannelValueClicks(qApp);
    edit->installEventFilter(clicks);
    // The reference's channel colours: keyed, key on this frame, changed since keyed, driven, locked.
    QString st = ch["state"].toString();
    edit->setObjectName(st == "keyed" ? "channelKeyed" : st == "keyOnFrame" ? "channelKeyOnFrame" : st == "changed" ? "channelChanged"
                        : st == "layered" ? "channelLayered" : st == "muted" ? "channelMuted" : st == "locked" ? "channelLocked" : (st == "connected" || ch["connected"].toBool()) ? "channelConnected" : "channelValue");
    edit->setFixedHeight(18);
    if (g_cb_options.contains("fieldWidth")) edit->setFixedWidth(qMax(20, g_cb_options["fieldWidth"].toInt()));
    // Keep the picked channels when opening the menu on one of them.
    auto row_menu = [attr = ch["attr"].toString(), box](QWidget* w, const QPoint& at) {
        pick_channel(attr, Qt::NoModifier, true);
        QMenu m;
        fill_channels_menu(&m, true, box);
        m.exec(w->mapToGlobal(at));
    };
    label->setContextMenuPolicy(Qt::CustomContextMenu);
    QObject::connect(label, &QWidget::customContextMenuRequested, label, [row_menu, label](const QPoint& at) { row_menu(label, at); });
    edit->setContextMenuPolicy(Qt::CustomContextMenu);
    QObject::connect(edit, &QWidget::customContextMenuRequested, edit, [row_menu, edit](const QPoint& at) { row_menu(edit, at); });
    QString plug = ch["plug"].toString();
    QObject::connect(edit, &QLineEdit::textEdited, edit, [edit] { edit->setProperty("editing", true); });
    QObject::connect(edit, &QLineEdit::editingFinished, edit, [edit, label, plug] {
        if (!edit->property("editing").toBool()) return;
        edit->setProperty("editing", false);
        commit_channels(label, plug, edit->text());
    });
    const QString type = ch["type"].toString();
    QJsonArray choices = type == "bool" ? QJsonArray{"off", "on"} : ch["enum"].toArray();
    // Sparse enum values are stored as label=value. Keep their existing numeric editor until those values are supported.
    for (int i = 0; i < choices.size(); ++i)
        if (choices.at(i).toString().contains('=')) {
            choices = QJsonArray{};
            break;
        }
    if (!choices.isEmpty()) {
        auto* drop = edit->addAction(edit->style()->standardIcon(QStyle::SP_ArrowDown), QLineEdit::TrailingPosition);
        drop->setText("Choose value");
        drop->setToolTip("Choose value (Alt+Down)");
        drop->setShortcut(QKeySequence("Alt+Down"));
        drop->setShortcutContext(Qt::WidgetShortcut);
        drop->setEnabled(st != "locked" && st != "connected");
        auto* menu = new QMenu(edit);
        for (int i = 0; i < choices.size(); ++i) {
            const QString text = choices[i].toString();
            if (text.isEmpty()) continue;
            QAction* action = menu->addAction(text);
            action->setCheckable(true);
            action->setData(i);
            QObject::connect(action, &QAction::triggered, edit, [edit, plug, i, type, ch] {
                if (edit->property("choiceVersion").toULongLong() != aztek_version()) return;
                edit->setProperty("editing", false);
                QPointer<QLineEdit> current(edit);
                set_channel_value(edit, plug, ch, type == "bool" ? QJsonValue(i != 0) : QJsonValue(i));
                if (!current) return;
                QJsonObject updated = ch;
                updated["value"] = ask("getAttr", args(QJsonArray{plug}));
                current->setText(value_text(updated));
            });
        }
        const auto row_version = aztek_version();
        QObject::connect(drop, &QAction::triggered, edit, [edit, label, menu, plug, type, row_version] {
            if (aztek_version() != row_version) return;
            pick_channel(label->property("attr").toString(), Qt::NoModifier, true);
            restyle_channel_labels();
            QJsonValue value = ask("getAttr", args(QJsonArray{plug}));
            int current = type == "bool" ? int(value.toBool()) : value.toInt(-1);
            for (auto* action : menu->actions()) action->setChecked(action->data().toInt() == current);
            edit->setProperty("choiceVersion", QVariant::fromValue(qulonglong(aztek_version())));
            menu->popup(edit->mapToGlobal(QPoint(0, edit->height())));
        });
    }
    h->addWidget(label);
    h->addWidget(edit, 1);
    // A script-created box reads and edits its own stored settings; its channel rows do not drive the main box's picks.
    if (!is_main_channel_box(box)) row->setEnabled(false);
    return row;
}

QWidget* section(const QString& text, QWidget* parent) {
    auto* l = new QLabel(text, parent);
    l->setObjectName("channelSection");
    return l;
}

} // namespace

namespace {

// A right-click menu's name at its top, as the reference shows it.
void menu_title(QMenu* m, const QString& text) {
    QAction* a = m->addAction(text);
    QFont f = a->font();
    f.setBold(true);
    a->setFont(f);
    a->setEnabled(false);
    m->addSeparator();
}

// The reference's Channels menu, also the channel box's right-click menu (#137): keys, mutes, the key clipboard, values,
// freezing, connections, locks and animation layers, on the picked channels of the selected objects.
void fill_channels_menu(QMenu* m, bool titled, const QString& box) {
    QJsonArray picked;
    for (const QString& a : g_channel_sel) picked.append(a);
    bool any = !picked.isEmpty();
    auto objects = [] {
        QStringList out;
        for (const QJsonValue& o : state()["selection"].toArray()) {
            const QString n = o.toString().section('.', 0, 0);
            if (!out.contains(n)) out << n;
        }
        return out;
    };
    auto plugs = [objects] {
        QJsonArray out;
        for (const QString& n : objects())
            for (const QString& a : g_channel_sel) out.append(n + "." + a);
        return out;
    };
    auto each = [plugs](std::function<void(const QJsonValue&)> f) {
        const QJsonArray all = plugs();
        if (all.size() > 1) exec_quiet("undoInfo", QJsonObject{{"openChunk", true}});
        for (const QJsonValue& pl : all) f(pl);
        if (all.size() > 1) exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}});
    };
    if (titled) menu_title(m, "Channels");
    m->addAction("Key Selected", [picked] { exec("setKeyframe", QJsonObject{{"attribute", picked}}); })->setEnabled(any);
    m->addAction("Key All Keyable", [] { exec("setKeyframe"); });
    m->addAction("Breakdown Selected", [picked] { exec("setKeyframe", QJsonObject{{"attribute", picked}, {"breakdown", true}}); })->setEnabled(any);
    m->addAction("Breakdown All", [] { exec("setKeyframe", QJsonObject{{"breakdown", true}}); });
    m->addAction("Mute Selected", [each] { each([](const QJsonValue& pl) { exec("mute", QJsonObject{{"args", QJsonArray{pl}}}); }); })->setEnabled(any);
    m->addAction("Mute All", [] { exec("mute"); });
    m->addAction("Unmute Selected", [each] {
        each([](const QJsonValue& pl) { exec("mute", QJsonObject{{"args", QJsonArray{pl}}, {"disable", true}, {"force", true}}); });
    })->setEnabled(any);
    m->addAction("Unmute All", [] { exec("mute", QJsonObject{{"disable", true}, {"force", true}}); });
    m->addSeparator();
    for (auto [label, key, fallback] : {std::tuple{"Sync Selection in Graph Editor", "syncGraphEditor", true}, std::tuple{"Sync Timeline Display", "syncTimeline", false}}) {
        QAction* a = m->addAction(label);
        a->setCheckable(true);
        a->setChecked(cb_setting(key, fallback).toBool());
        QObject::connect(a, &QAction::toggled, [key = QString(key), box](bool on) {
            if (is_main_channel_box(box)) QSettings().setValue("channelBox/" + key, on);
        });
    }
    m->addSeparator();
    // The key clipboard, on the picked channels.
    m->addAction("Cut Selected", [picked] { exec("cutKey", QJsonObject{{"attribute", picked}}); })->setEnabled(any);
    m->addAction("Copy Selected", [picked] { exec("copyKey", QJsonObject{{"attribute", picked}}); })->setEnabled(any);
    m->addAction("Paste Selected", [picked] { exec("pasteKey", QJsonObject{{"attribute", picked}}); })->setEnabled(any);
    m->addAction("Delete Selected", [picked] { exec("cutKey", QJsonObject{{"attribute", picked}, {"clear", true}}); })->setEnabled(any);
    m->addSeparator();
    // Values: copied from the lead object's picked channels, pasted onto the same channels of the selected objects.
    static QList<QPair<QString, QJsonValue>> copied;
    m->addAction("Copy Selected Attribute Values", [objects] {
        copied.clear();
        const QStringList objs = objects();
        if (objs.isEmpty()) return;
        for (const QString& a : g_channel_sel) copied.append({a, ask("getAttr", QJsonObject{{"args", QJsonArray{objs.last() + "." + a}}})});
    })->setEnabled(any);
    m->addAction("Paste Selected Attribute Values", [objects] {
        exec_quiet("undoInfo", QJsonObject{{"openChunk", true}});
        for (const QString& n : objects())
            for (const auto& [a, v] : copied)
                if (!v.isUndefined() && !v.isNull()) exec("setAttr", QJsonObject{{"args", QJsonArray{n + "." + a, v}}});
        exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}});
    })->setEnabled(!copied.isEmpty());
    m->addSeparator();
    // The lead object's values of the picked channels, given to the other selected objects.
    m->addAction("Duplicate Values", [objects] {
        const QStringList objs = objects();
        if (objs.size() < 2) return;
        exec_quiet("undoInfo", QJsonObject{{"openChunk", true}});
        for (const QString& a : g_channel_sel) {
            const QJsonValue v = ask("getAttr", QJsonObject{{"args", QJsonArray{objs.last() + "." + a}}});
            for (int i = 0; i + 1 < objs.size(); ++i) exec("setAttr", QJsonObject{{"args", QJsonArray{objs[i] + "." + a, v}}});
        }
        exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}});
    })->setEnabled(any);
    QMenu* freeze = m->addMenu("Freeze");
    for (auto [label, flags] : {std::pair{"Translate", QJsonObject{{"translate", true}}}, std::pair{"Rotate", QJsonObject{{"rotate", true}}},
                                std::pair{"Scale", QJsonObject{{"scale", true}}}, std::pair{"All", QJsonObject{{"translate", true}, {"rotate", true}, {"scale", true}}}}) {
        QJsonObject call = flags;
        call["apply"] = true;
        freeze->addAction(label, [call] { exec("makeIdentity", call); });
    }
    m->addSeparator();
    m->addAction("Break Connections", [each] { each([](const QJsonValue& pl) { exec("disconnectAttr", QJsonObject{{"args", QJsonArray{pl}}}); }); })->setEnabled(any);
    // The nodes driving the picked channels.
    m->addAction("Select Connection", [plugs] {
        QJsonArray sources;
        for (const QJsonValue& pl : plugs()) {
            const QJsonArray s = ask("listConnections", QJsonObject{{"args", QJsonArray{pl}}, {"source", true}, {"destination", false}, {"skipConversionNodes", true}}).toArray();
            for (const QJsonValue& n : s)
                if (!sources.contains(n)) sources.append(n);
        }
        if (!sources.isEmpty()) exec("select", QJsonObject{{"args", sources}, {"replace", true}});
    })->setEnabled(any);
    m->addSeparator();
    m->addAction("Lock Selected", [each] { each([](const QJsonValue& pl) { exec("setAttr", QJsonObject{{"args", QJsonArray{pl}}, {"lock", true}}); }); })->setEnabled(any);
    m->addAction("Unlock Selected", [each] { each([](const QJsonValue& pl) { exec("setAttr", QJsonObject{{"args", QJsonArray{pl}}, {"lock", false}}); }); })->setEnabled(any);
    m->addAction("Hide Selected", [each] { each([](const QJsonValue& pl) { exec("setAttr", QJsonObject{{"args", QJsonArray{pl}}, {"keyable", false}, {"channelBox", false}}); }); })->setEnabled(any);
    m->addAction("Lock and Hide Selected", [each] {
        each([](const QJsonValue& pl) { exec("setAttr", QJsonObject{{"args", QJsonArray{pl}}, {"lock", true}, {"keyable", false}, {"channelBox", false}}); });
    })->setEnabled(any);
    // Nonkeyable but still in the box, shown grey, as the reference's.
    m->addAction("Make Selected Nonkeyable", [each] { each([](const QJsonValue& pl) { exec("setAttr", QJsonObject{{"args", QJsonArray{pl}}, {"keyable", false}, {"channelBox", true}}); }); })->setEnabled(any);
    m->addAction("Make Selected Keyable", [each] { each([](const QJsonValue& pl) { exec("setAttr", QJsonObject{{"args", QJsonArray{pl}}, {"keyable", true}}); }); })->setEnabled(any);
    m->addSeparator();
    // The animation layers picked in the Anim layer editor.
    auto selected_layers = [] {
        QStringList out;
        for (const QJsonValue& l : ask("ls", QJsonObject{{"type", "animLayer"}}).toArray())
            if (ask("animLayer", QJsonObject{{"args", QJsonArray{l}}, {"query", true}, {"selected", true}}).toBool()) out << l.toString();
        return out;
    };
    const bool layers = !selected_layers().isEmpty();
    m->addAction("Add to Selected Layers", [plugs, selected_layers] {
        for (const QString& l : selected_layers()) exec("animLayer", QJsonObject{{"args", QJsonArray{l}}, {"edit", true}, {"attribute", plugs()}});
    })->setEnabled(any && layers);
    m->addAction("Remove From Selected Layers", [plugs, selected_layers] {
        for (const QString& l : selected_layers()) exec("animLayer", QJsonObject{{"args", QJsonArray{l}}, {"edit", true}, {"removeAttribute", plugs()}});
    })->setEnabled(any && layers);
    // Character sets: the picked channels go in or come out of the current set, and another set can be made current.
    auto current_chars = [] {
        QStringList out;
        for (const QJsonValue& v : ask("currentCharacters", QJsonObject{{"query", true}}).toArray()) out << v.toString();
        return out;
    };
    const QStringList chars_now = current_chars();
    m->addAction("Add to Character Set", [plugs, chars_now] {
        if (chars_now.isEmpty()) return;
        for (const QJsonValue& pl : plugs()) exec_quiet("character", QJsonObject{{"args", QJsonArray{pl}}, {"addElement", chars_now[0]}});
        Host::get()->poke();
    })->setEnabled(any && !chars_now.isEmpty());
    m->addAction("Remove from Character Set", [plugs, chars_now] {
        if (chars_now.isEmpty()) return;
        for (const QJsonValue& pl : plugs()) exec_quiet("character", QJsonObject{{"args", QJsonArray{pl}}, {"remove", chars_now[0]}});
        Host::get()->poke();
    })->setEnabled(any && !chars_now.isEmpty());
    QMenu* set_char = m->addMenu("Set Current Character Set");
    QAction* no_char = set_char->addAction("None");
    no_char->setCheckable(true);
    no_char->setChecked(chars_now.isEmpty());
    QObject::connect(no_char, &QAction::triggered, [] { exec("currentCharacters", QJsonObject{{"clear", true}}); });
    for (const QJsonValue& cv : ask("ls", QJsonObject{{"type", "character"}}).toArray()) {
        const QString n = cv.toString();
        QAction* a = set_char->addAction(n);
        a->setCheckable(true);
        a->setChecked(chars_now.contains(n));
        QObject::connect(a, &QAction::triggered, [n] { exec("currentCharacters", QJsonObject{{"args", QJsonArray{n}}}); });
    }
}

// Ctrl+right-click: the reference's Edit menu for the node the click was on (the object, a shape or an input): editors,
// attributes, the node itself and the Channel Box's settings (#137).
void fill_edit_menu(QMenu* m, const QString& node, std::function<void()> refresh, bool title = true, const QString& box = "mainChannelBox") {
    const bool any = !g_channel_sel.isEmpty();
    const bool have = !node.isEmpty();
    if (title) menu_title(m, "Edit");
    m->addAction("Expressions...", [] { mel_action("ExpressionEditor"); })->setEnabled(any);
    m->addAction("Set Driven Key...", [] { mel_action("SetDrivenKeyOptions"); })->setEnabled(any);
    m->addAction("Graph Editor", [] { mel_action("GraphEditor"); });
    m->addAction("Channel Control", [] { mel_action("ChannelControlEditor"); });
    m->addAction("Connection Editor", [] { mel_action("ConnectionEditor"); });
    m->addAction("Attribute Editor", [] { mel_action("AttributeEditor"); });
    // The material on the object, in the Attribute Editor.
    m->addAction("Material Attributes", [node] {
        const QJsonArray shapes = ask("listRelatives", QJsonObject{{"args", QJsonArray{node}}, {"shapes", true}, {"fullPath", true}}).toArray();
        const QJsonArray from = shapes.isEmpty() ? QJsonArray{node} : shapes;
        for (const QJsonValue& s : from) {
            const QJsonArray sgs = ask("listConnections", QJsonObject{{"args", QJsonArray{s}}, {"type", "shadingEngine"}}).toArray();
            if (sgs.isEmpty()) continue;
            const QJsonArray mats = ask("listConnections", QJsonObject{{"args", QJsonArray{sgs[0].toString() + ".surfaceShader"}}, {"source", true}, {"destination", false}}).toArray();
            if (mats.isEmpty()) continue;
            exec("select", QJsonObject{{"args", QJsonArray{mats[0]}}, {"replace", true}});
            mel_action("AttributeEditor");
            return;
        }
    })->setEnabled(have);
    m->addSeparator();
    m->addAction("Add Attribute", [] { mel_action("AddAttribute"); })->setEnabled(have);
    // Rename the one picked attribute (one added with Add Attribute).
    m->addAction("Edit Attribute", [node, refresh] {
        const QString a = g_channel_sel.first();
        bool ok = false;
        const QString to = QInputDialog::getText(main_window_widget(), "Edit Attribute", "Name:", QLineEdit::Normal, a, &ok).trimmed();
        if (!ok || to.isEmpty() || to == a) return;
        const QString side = channel_side_node(a);
        const QString owner = side.isEmpty() ? node : side;
        // A side node's channel keeps its plug new name across the restyle and the rebuild below.
        QString old_plug = g_input_plugs.value(a);
        if (old_plug.isEmpty()) {
            for (QLabel* l : g_channel_labels)
                if (l->property("attr").toString() == a && l->property("inputPlug").isValid()) {
                    old_plug = l->property("inputPlug").toString();
                    break;
                }
        }
        const QJsonValue renamed = exec("renameAttr", QJsonObject{{"args", QJsonArray{owner + "." + a, to}}});
        if (renamed.isUndefined()) return;
        g_channel_sel = {to};
        g_channel_anchor = to;
        g_input_plugs.clear();
        g_script_plugs.clear();
        if (!old_plug.isEmpty()) {
            const QString side_node = side_node_of_plug(old_plug);
            const QString plug = side_node.isEmpty() ? to : side_node + "." + to;
            g_input_plugs.insert(to, plug);
            g_script_plugs.insert(to, plug);
        }
        restyle_channel_labels();
        refresh();
    })->setEnabled(g_channel_sel.size() == 1 && have);
    QAction* dup = m->addAction("Duplicate Attribute");
    dup->setEnabled(false);
    dup->setToolTip("Not in Aztek yet.");
    m->addAction("Delete Attributes", [node, refresh] {
        exec_quiet("undoInfo", QJsonObject{{"openChunk", true}});
        for (const QString& a : g_channel_sel) {
            const QString side = channel_side_node(a);
            const QString owner = side.isEmpty() ? node : side;
            exec("deleteAttr", QJsonObject{{"args", QJsonArray{owner + "." + a}}});
        }
        exec_quiet("undoInfo", QJsonObject{{"closeChunk", true}});
        clear_channel_selection();
        refresh();
    })->setEnabled(any);
    // Assets (containers) are not in Aztek: these stay off.
    for (const char* label : {"Publish to Asset", "Unpublish from Asset", "Lock Unpublished Attributes", "Unlock Unpublished Attributes"}) {
        QAction* a = m->addAction(label);
        a->setEnabled(false);
        a->setToolTip("Assets are not in Aztek yet.");
    }
    m->addSeparator();
    m->addAction("Select Node", [node] { exec("select", QJsonObject{{"args", QJsonArray{node}}, {"replace", true}}); })->setEnabled(have);
    m->addAction("Delete Node", [node] { exec("delete", QJsonObject{{"args", QJsonArray{node}}}); })->setEnabled(have);
    m->addAction("Delete History", [node] { exec("delete", QJsonObject{{"args", QJsonArray{node}}, {"constructionHistory", true}}); })->setEnabled(have);
    QMenu* settings = m->addMenu("Settings");
    const int manips = box_manipulators(box);
    auto radio = [settings, refresh, box](const QString& key, int current, const QStringList& labels, bool enabled = true) {
        auto* group = new QActionGroup(settings);
        for (int i = 0; i < labels.size(); ++i) {
            QAction* a = settings->addAction(labels[i]);
            a->setCheckable(true);
            a->setChecked(current == i);
            a->setEnabled(enabled);
            group->addAction(a);
            QObject::connect(a, &QAction::triggered, [key, i, refresh, box] {
                cb_store(box, key, i);
                refresh();
            });
        }
    };
    radio("speed", box_speed(box), {"Slowest", "Slow", "Medium", "Fast"}, manips != 0);
    settings->addSeparator();
    for (auto [label, key, current, enabled] : {std::tuple{"Hyperbolic", "hyperbolic", box_hyperbolic(box), manips != 0},
                                                   std::tuple{"Show Namespace", "namespace", box_namespace(box), true}}) {
        QAction* a = settings->addAction(label);
        a->setCheckable(true);
        a->setChecked(current);
        a->setEnabled(enabled);
        QObject::connect(a, &QAction::toggled, [key = QString(key), refresh, box](bool on) {
            cb_store(box, key, on);
            refresh();
        });
    }
    settings->addSeparator();
    // No Manipulators disables the middle-drag slider and the temporary channel manipulator; Invisible keeps the
    // slider and hides the manipulator; Standard shows and uses it (#310, #2236).
    radio("manipulators", manips, {"No Manipulators", "Invisible Manipulators", "Standard Manipulators"}, true);
    settings->addSeparator();
    settings->addAction("Change Precision...", [refresh, box] {
        bool ok = false;
        const int p = QInputDialog::getInt(main_window_widget(), "Change Precision", "Decimal places:", box_precision(box), 0, 15, 1, &ok);
        if (!ok) return;
        cb_store(box, "precision", p);
        refresh();
    });
    settings->addAction("Reset to Default", [refresh, box] {
        if (is_main_channel_box(box)) {
            QSettings s;
            for (const char* k : {"speed", "hyperbolic", "namespace", "manipulators", "precision"}) s.remove(QString("channelBox/") + k);
        }
        QJsonObject call{{"edit", true}, {"args", QJsonArray{box}}, {"speed", 1.0}, {"hyperbolic", false}, {"showNamespace", true}, {"useManips", "standard"}, {"precision", 3}};
        exec_quiet("channelBox", call);
        refresh();
    });
    QMenu* names = m->addMenu("Channel Names");
    auto* group = new QActionGroup(names);
    const QStringList kinds{"Nice", "Long", "Short"};
    const int names_mode = box_names(box);
    for (int i = 0; i < kinds.size(); ++i) {
        QAction* a = names->addAction(kinds[i]);
        a->setCheckable(true);
        a->setChecked(names_mode == i);
        group->addAction(a);
        QObject::connect(a, &QAction::triggered, [i, refresh, box] {
            cb_store(box, "names", i);
            refresh();
        });
    }
}

} // namespace

ChannelBox::ChannelBox(QWidget* parent, const QString& name) : Panel(parent), name_(name) {
    const bool is_main = is_main_channel_box(name);
    if (is_main) {
        show_type_ = QSettings().value("channelBox/showType", "all").toString();
        filter_ = QSettings().value("channelBox/filter", "all").toString();
        invert_filter_ = QSettings().value("channelBox/invertFilter", false).toBool();
    }
    auto* lay = new QVBoxLayout(this);
    lay->setContentsMargins(0, 0, 0, 0);
    lay->setSpacing(0);
    // The reference's three buttons above the channels, at the right: manipulators, slider speed, hyperbolic.
    auto* top = new QWidget(this);
    auto* top_l = new QHBoxLayout(top);
    top_l->setContentsMargins(2, 1, 2, 1);
    top_l->setSpacing(2);
    top_l->addStretch(1);
    auto top_button = [this, top, top_l](const char* object, const QString& tip) {
        auto* b = new QToolButton(top);
        b->setObjectName(object);
        b->setFixedSize(19, 19);
        b->setIconSize(QSize(16, 16));
        b->setAutoRaise(true);
        b->setToolTip(tip);
        top_l->addWidget(b);
        return b;
    };
    manip_button_ = top_button("cbManipsButton", "Switch between using standard manipulators, no manipulators, or invisible manipulators when attributes are selected in the Channel Box");
    // Standard shows and uses the temporary channel manipulator, Invisible keeps only the middle-drag slider, and
    // No Manipulators disables both (#310, #2236).
    speed_button_ = top_button("cbSpeedButton", "Switch between slowest / slow / medium / fast channel slider setting\nHold Ctrl, Ctrl+Shift or Shift while dragging to further slow down or speed up the current drag speed setting");
    hyperbolic_button_ = top_button("cbHyperbolicButton", "Switch between linear and hyperbolic channel slider setting");
    hyperbolic_button_->setCheckable(true);
    connect(manip_button_, &QToolButton::clicked, this, [this] {
        cb_store(name_, "manipulators", (box_manipulators(name_) + 1) % 3);
        refresh();
    });
    connect(speed_button_, &QToolButton::clicked, this, [this] {
        cb_store(name_, "speed", (box_speed(name_) + 1) % 4);
        refresh();
    });
    connect(hyperbolic_button_, &QToolButton::toggled, this, [this](bool on) {
        cb_store(name_, "hyperbolic", on);
        refresh();
    });
    lay->addWidget(top);
    // The reference's menu bar over the channels: Channels, Edit, Object, Show.
    auto* bar = new QMenuBar(this);
    bar->setNativeMenuBar(false);
    bar->setObjectName("panelMenus");
    QMenu* channels = bar->addMenu("Channels");
    channels->setEnabled(is_main);
    connect(channels, &QMenu::aboutToShow, channels, [this, channels] {
        channels->clear();
        fill_channels_menu(channels, false, name_);
    });
    QMenu* edit = bar->addMenu("Edit");
    connect(edit, &QMenu::aboutToShow, edit, [this, edit] {
        edit->clear();
        const QJsonArray sel = state()["selection"].toArray();
        QString lead = sel.isEmpty() ? QString() : sel.last().toString().section('.', 0, 0);
        // A picked INPUTS or OUTPUTS channel belongs to its side node for Edit Attribute and Delete Attributes.
        if (g_channel_sel.size() == 1) {
            const QString side = channel_side_node(g_channel_sel.first());
            if (!side.isEmpty()) lead = side;
        }
        fill_edit_menu(edit, lead, [this] { refresh(); }, false, name_);
    });
    // Object: the selected objects; picking one shows it here.
    QMenu* object = bar->addMenu("Object");
    connect(object, &QMenu::aboutToShow, object, [object] {
        object->clear();
        QJsonArray sel = state()["selection"].toArray();
        QStringList nodes;
        for (const QJsonValue& v : sel) {
            QString n = v.toString().section('.', 0, 0);
            if (!nodes.contains(n)) nodes << n;
        }
        if (nodes.isEmpty()) object->addAction("Nothing selected")->setEnabled(false);
        for (const QString& n : nodes) {
            QAction* a = object->addAction(n.section('|', -1), [nodes, n] {
                // The lead object is the last selected: move this one to the end.
                QJsonArray order;
                for (const QString& o : nodes)
                    if (o != n) order.append(o);
                order.append(n);
                exec("select", QJsonObject{{"args", order}, {"replace", true}});
            });
            a->setCheckable(true);
            a->setChecked(n == nodes.last());
        }
    });
    // Show: the reference's Assets submenu and Show at top. The attribute category filters follow later.
    QMenu* show = bar->addMenu("Show");
    QMenu* assets = show->addMenu("Assets");
    auto* asset_group = new QActionGroup(assets);
    for (auto [label, value] : {std::pair{"All attributes", "all"}, {"Selected object attributes", "select"}}) {
        QAction* a = assets->addAction(label);
        a->setCheckable(true);
        a->setData(value);
        a->setChecked(show_type_ == value);
        asset_group->addAction(a);
        connect(a, &QAction::triggered, this, [this, a, is_main] {
            show_type_ = a->data().toString();
            if (is_main) QSettings().setValue("channelBox/showType", show_type_);
            refresh();
        });
    }
    connect(assets, &QMenu::aboutToShow, this, [this, assets] {
        for (QAction* a : assets->actions()) if (a->isCheckable()) a->setChecked(a->data().toString() == show_type_);
    });
    assets->addSeparator();
    QAction* at_top = assets->addAction("Show at top");
    at_top->setCheckable(true);
    at_top->setChecked(is_main && QSettings().value("channelBox/containerAtTop", false).toBool());
    at_top->setToolTip("Show the asset at the top of the channel box when an asset member is selected.");
    connect(at_top, &QAction::toggled, this, [this, is_main](bool on) {
        if (is_main) QSettings().setValue("channelBox/containerAtTop", on);
        exec_quiet("channelBox", QJsonObject{{"edit", true}, {"args", QJsonArray{name_}}, {"containerAtTop", on}});
    });
    QMenu* attrs = show->addMenu("Attributes");
    auto* filter_group = new QActionGroup(attrs);
    for (auto [label, value] : {std::pair{"All", "all"}, {"Keyable", "keyable"}, {"Non-keyable", "nonkeyable"}, {"Connected", "connected"}}) {
        QAction* a = attrs->addAction(label);
        a->setCheckable(true);
        a->setData(value);
        a->setChecked(filter_ == value);
        filter_group->addAction(a);
        connect(a, &QAction::triggered, this, [this, a, is_main] {
            filter_ = a->data().toString();
            if (is_main) QSettings().setValue("channelBox/filter", filter_);
            refresh();
        });
    }
    show->addSeparator();
    QAction* invert = show->addAction("Invert Shown");
    invert->setCheckable(true);
    invert->setChecked(invert_filter_);
    connect(invert, &QAction::toggled, this, [this, is_main](bool on) {
        invert_filter_ = on;
        if (is_main) QSettings().setValue("channelBox/invertFilter", on);
        refresh();
    });
    show->addAction("Show All", this, [this, is_main] {
        filter_ = "all";
        invert_filter_ = false;
        if (is_main) {
            QSettings().setValue("channelBox/filter", filter_);
            QSettings().setValue("channelBox/invertFilter", invert_filter_);
        }
        refresh();
    });
    connect(show, &QMenu::aboutToShow, this, [this, attrs, invert] {
        for (QAction* a : attrs->actions()) if (a->isCheckable()) a->setChecked(a->data().toString() == filter_);
        invert->setChecked(invert_filter_);
    });
    show->addSeparator();
    QAction* create_entry = show->addAction("Create Entry...");
    create_entry->setEnabled(false);
    create_entry->setToolTip("Not in Aztek yet.");
    QAction* delete_entry = show->addAction("Delete Entry...");
    delete_entry->setEnabled(false);
    delete_entry->setToolTip("Not in Aztek yet.");
    lay->addWidget(bar);
    scroll_ = new QScrollArea(this);
    scroll_->setWidgetResizable(true);
    scroll_->setFrameShape(QFrame::NoFrame);
    lay->addWidget(scroll_);
    setObjectName("channelBox");
    setContextMenuPolicy(Qt::CustomContextMenu);
    connect(this, &QWidget::customContextMenuRequested, this, [this](const QPoint& p) {
        QMenu m;
        if (QGuiApplication::keyboardModifiers() & Qt::ControlModifier) {
            // The node of the row or heading under the click: an input, a shape or the object.
            QString node;
            for (QWidget* w = childAt(p); w && node.isEmpty() && w != this; w = w->parentWidget()) {
                node = w->property("node").toString();
                if (node.isEmpty()) {
                    for (QObject* c : w->children())
                        if (c->property("node").isValid() && node.isEmpty()) node = c->property("node").toString();
                }
            }
            if (node.isEmpty() && body_) node = body_->property("mainNode").toString();
            if (node.isEmpty()) return;
            fill_edit_menu(&m, node, [this] { refresh(); }, true, name_);
        } else {
            fill_channels_menu(&m, true, name_);
        }
        m.exec(mapToGlobal(p));
    });
    if (is_main) seed_channel_box_settings();
}

void ChannelBox::add_channels(QVBoxLayout* lay, const QJsonArray& channels, int label_width) {
    int w = label_width;
    if (w <= 0) {
        QFontMetrics fm(font());
        w = 60;
        for (const QJsonValue& c : channels) w = qMax(w, fm.horizontalAdvance(c.toObject()["nice"].toString()) + 8);
        if (options_.contains("labelWidth")) w = qMax(10, options_["labelWidth"].toInt());
    }
    for (const QJsonValue& v : channels) {
        const QJsonObject c = v.toObject();
        const bool keyable = c["keyable"].toBool(true);
        const bool on = filter_ == "keyable" ? keyable : filter_ == "nonkeyable" ? !keyable : filter_ == "connected" ? c["connected"].toBool() : true;
        if (invert_filter_ ? !on : on) lay->addWidget(channel_row(c, body_, w, name_));
    }
}

// The INPUTS or OUTPUTS heading and its nodes, each a button that opens its channels.
void ChannelBox::add_nodes(QVBoxLayout* lay, const QString& heading, const QJsonArray& nodes, int label_width) {
    if (nodes.isEmpty()) return;
    lay->addSpacing(6);
    lay->addWidget(section(heading, body_));
    for (const QJsonValue& v : nodes) {
        QJsonObject in = v.toObject();
        QString p = in["path"].toString();
        auto* b = new QPushButton(in["name"].toString(), body_);
        b->setProperty("node", p);
        b->setObjectName("channelNodeButton");
        b->setFlat(true);
        if (!is_main_channel_box(name_)) b->setEnabled(false);
        connect(b, &QPushButton::clicked, this, [this, p] {
            // The Show Manipulator tool shows the node picked here.
            query("uiShowManip", p);
            if (open_inputs_.contains(p))
                open_inputs_.remove(p);
            else
                open_inputs_.insert(p);
            refresh();
        });
        lay->addWidget(b);
        if (open_inputs_.contains(p)) {
            body_->setProperty("inInputs", true);
            add_channels(lay, in["channels"].toArray(), label_width);
            body_->setProperty("inInputs", false);
        }
    }
}

void ChannelBox::apply_flags(const QJsonObject& props) {
    if (props.contains("takeFocus") && props["takeFocus"].toBool()) setFocus(Qt::OtherFocusReason);
    if (props.contains("maxWidth") && props["maxWidth"].toInt() > 0) setMaximumWidth(props["maxWidth"].toInt());
    if (props.contains("maxHeight") && props["maxHeight"].toInt() > 0) setMaximumHeight(props["maxHeight"].toInt());
    refresh();
}

void ChannelBox::refresh() {
    const bool is_main = is_main_channel_box(name_);
    QJsonObject cb = query("channelBox", name_).toObject();
    const bool no_selection = cb.isEmpty();
    options_ = cb.value("options").toObject();
    // A box with no selection has a null snapshot, but its own settings still decide its buttons and what is saved.
    if (no_selection) options_ = live_box_options(name_);
    const int live_manipulators = no_selection ? options_.value("manipulators").toInt(2) : box_manipulators(name_);
    const int own_speed = box_speed(name_);
    const bool own_hyper = box_hyperbolic(name_);
    bool sync_channel_space = is_main && last_manipulators_ != -1 && last_manipulators_ != live_manipulators;
    last_manipulators_ = live_manipulators;
    if (manip_button_) {
        const int m = live_manipulators;
        manip_button_->setIcon(icon(m == 0 ? "channelBoxNoManips" : m == 1 ? "channelBoxInvisibleManips" : "channelBoxManips"));
        manip_button_->setProperty("manipulators", m);
        static const char* speed_icons[] = {"channelBoxSlowest", "channelBoxSlow", "channelBoxMedium", "channelBoxFast"};
        speed_button_->setIcon(icon(speed_icons[qBound(0, own_speed, 3)]));
        speed_button_->setProperty("speed", own_speed);
        speed_button_->setEnabled(m != 0);
        hyperbolic_button_->setIcon(icon("channelBoxHyperbolic"));
        hyperbolic_button_->setEnabled(m != 0);
        const QSignalBlocker block(hyperbolic_button_);
        hyperbolic_button_->setChecked(own_hyper);
    }
    // A script's picks (channelBox -select) replace the ones made here.
    static quint64 seen_serial = 0;
    if (is_main && cb.contains("picks")) {
        QJsonObject pk = cb["picks"].toObject();
        const quint64 serial = quint64(pk["serial"].toDouble());
        if (serial != seen_serial) {
            seen_serial = serial;
            g_channel_sel.clear();
            g_input_plugs.clear();
            g_script_plugs.clear();
            for (const QJsonValue& a : pk["attrs"].toArray()) g_channel_sel << a.toString();
            for (const QJsonValue& p : pk["plugs"].toArray()) {
                const QString plug = p.toString();
                g_input_plugs.insert(plug.section('.', -1), plug);
                g_script_plugs.insert(plug.section('.', -1), plug);
            }
            sync_channel_space = true;
        }
    }
    if (is_main) cb_sync_saved(options_);
    g_cb_options = options_;
    struct Reset {
        ~Reset() { g_cb_options = QJsonObject(); }
    } reset;
    // A script-created box keeps its rows to itself: main's pick lists and tool override stay main's.
    struct KeepLists {
        bool main;
        QList<QLabel*> labels;
        QList<QLineEdit*> fields;
        ~KeepLists() {
            if (!main) {
                g_channel_labels = labels;
                g_channel_fields = fields;
            }
        }
    } keep_lists{is_main, g_channel_labels, g_channel_fields};
    g_channel_labels.clear();
    g_channel_fields.clear();
    int scroll = scroll_->verticalScrollBar()->value();
    body_ = new QWidget();
    auto* lay = new QVBoxLayout(body_);
    lay->setContentsMargins(4, 4, 4, 4);
    lay->setSpacing(1);
    if (no_selection) {
        // Nothing selected: the reference's message, and the picked channels go too, as in the reference (#136).
        if (is_main) {
            if (!g_channel_sel.isEmpty()) {
                clear_channel_selection();
            } else {
                g_input_plugs.clear();
                g_script_plugs.clear();
                sync_channel_picks(live_manipulators);
                if (sync_channel_space) sync_channel_tool(live_manipulators);
            }
        }
        lay->addStretch(1);
        auto* msg = new QLabel("Select objects in the scene to view, edit and set keyframes on channels (attributes)", body_);
        msg->setObjectName("channelEmpty");
        msg->setAlignment(Qt::AlignCenter);
        msg->setWordWrap(true);
        lay->addWidget(msg);
        lay->addStretch(1);
        scroll_->setWidget(body_);
        return;
    }
    const QJsonArray objects = cb["objects"].toArray();
    // Under INPUTS, the reference edits the same input channel on every selected object whose input at the same stack
    // index has the same node type and the same attribute. Build that list once for the lead's rows.
    if (is_main) g_input_nodes.clear();
    if (is_main && !objects.isEmpty()) {
        const QJsonObject lead = objects.last().toObject();
        const QJsonArray lead_inputs = lead["inputs"].toArray();
        for (int i = 0; i < lead_inputs.size(); ++i) {
            const QJsonObject input = lead_inputs.at(i).toObject();
            const QString type = input["type"].toString();
            const QString input_path = input["path"].toString();
            for (const QJsonValue& cv : input["channels"].toArray()) {
                const QJsonObject channel = cv.toObject();
                const QString attr = channel["attr"].toString();
                QStringList nodes{input_path};
                for (int j = 0; j + 1 < objects.size(); ++j) {
                    const QJsonArray others = objects.at(j).toObject()["inputs"].toArray();
                    if (i >= others.size()) continue;
                    const QJsonObject other = others.at(i).toObject();
                    if (other["type"].toString() != type) continue;
                    bool has = false;
                    for (const QJsonValue& ov : other["channels"].toArray())
                        has = has || ov.toObject()["attr"].toString() == attr;
                    if (has) nodes << other["path"].toString();
                }
                g_input_nodes[channel["plug"].toString()] = nodes;
            }
        }
    }
    // One label column for the whole box: every attribute label, in the object and in its shapes, inputs and outputs,
    // ends at the same edge as the reference's.
    int label_width = 60;
    {
        QFontMetrics fm(font());
        auto scan = [&](const QJsonArray& channels) {
            for (const QJsonValue& v : channels) label_width = qMax(label_width, fm.horizontalAdvance(v.toObject()["nice"].toString()) + 8);
        };
        auto scan_node = [&](const QJsonObject& o) {
            scan(o["channels"].toArray());
            for (const QJsonValue& sh : o["shapes"].toArray()) scan(sh.toObject()["channels"].toArray());
            for (const char* key : {"inputs", "outputs"})
                for (const QJsonValue& n : o[key].toArray()) scan(n.toObject()["channels"].toArray());
        };
        if (objects.isEmpty()) scan_node(cb);
        else
            for (const QJsonValue& v : objects) scan_node(v.toObject());
        if (options_.contains("labelWidth")) label_width = qMax(10, options_["labelWidth"].toInt());
    }
    // One block for the selection. With more than one object the reference shows the lead's block only, its name
    // followed by "..." as a sign that the same channels are edited on every selected object. The lead is the last
    // selected object, as the reference names it.
    auto add_object = [&](const QJsonObject& o, bool multiple) {
        // Object name, editable to rename. The "..." is the multiple-selection mark, not part of the name.
        // Settings > Show Namespace off drops the namespace from the name shown.
        const QString full = o["name"].toString();
        const QString shown = (cb_setting("namespace", true).toBool() ? full : full.section(':', -1)) + (multiple ? "..." : "");
        auto* name = new QLineEdit(shown, body_);
        name->setObjectName("channelHeader");
        const QString path = o["path"].toString();
        connect(name, &QLineEdit::textEdited, name, [name] { name->setProperty("editing", true); });
        connect(name, &QLineEdit::editingFinished, name, [name, path, shown, multiple] {
            if (!name->property("editing").toBool()) return;
            name->setProperty("editing", false);
            QString renamed = name->text().trimmed();
            if (multiple && renamed.endsWith("...")) renamed.chop(3);
            renamed = renamed.trimmed();
            if (renamed.isEmpty()) {
                name->setText(shown);
                return;
            }
            exec("rename", args(QJsonArray{path, renamed}));
        });
        name->setProperty("node", path);
        lay->addWidget(name);
        body_->setProperty("mainNode", path);
        add_channels(lay, o["channels"].toArray(), label_width);
        const QJsonArray shapes = o["shapes"].toArray();
        if (!shapes.isEmpty()) {
            lay->addSpacing(6);
            lay->addWidget(section("SHAPES", body_));
            for (const QJsonValue& s : shapes) {
                auto* l = new QLabel(s.toObject()["name"].toString(), body_);
                l->setProperty("node", s.toObject()["path"].toString());
                l->setObjectName("channelNode");
                l->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
                lay->addWidget(l);
                add_channels(lay, s.toObject()["channels"].toArray(), label_width);
            }
        }
        add_nodes(lay, "INPUTS", o["inputs"].toArray(), label_width);
        add_nodes(lay, "OUTPUTS", o["outputs"].toArray(), label_width);
    };
    if (!objects.isEmpty()) {
        add_object(objects.last().toObject(), objects.size() > 1);
    } else {
        add_object(cb, false);
    }
    lay->addStretch(1);
    scroll_->setWidget(body_);
    scroll_->verticalScrollBar()->setValue(scroll);
    if (is_main) {
        refresh_channel_side_plugs(cb);
        // Picks and plugs follow the rebuilt rows safely every time; only script picks or a change of manipulators
        // resync the temporary tool override, so activating a tool cancels it until a new pick.
        sync_channel_picks(live_manipulators);
        if (sync_channel_space) sync_channel_tool(live_manipulators);
    }
}

// ---------------------------------------------------------------------------------------------------------------------

LayerEditor::LayerEditor(QWidget* parent) : Panel(parent) {
    auto* lay = new QVBoxLayout(this);
    lay->setContentsMargins(2, 2, 2, 2);
    lay->setSpacing(2);
    // The reference's Display tab menu bar: Layers, Options, Help.
    auto* mb = new QMenuBar(this);
    mb->setNativeMenuBar(false);
    mb->setObjectName("panelMenus");
    QMenu* layers_menu = mb->addMenu("Layers");
    auto current_layer = [this]() -> QString {
        auto* it = list_ ? list_->currentItem() : nullptr;
        return it ? it->data(0, Qt::UserRole).toString() : QString();
    };
    auto create = [this](bool empty) {
        QJsonObject c;
        if (empty) c["empty"] = true;
        if (QSettings().value("displayLayer/makeCurrent", false).toBool()) c["makeCurrent"] = true;
        exec("createDisplayLayer", c);
        Host::get()->poke();
    };
    layers_menu->addAction("Create Empty Layer", this, [create] { create(true); });
    layers_menu->addAction("Create Layer from Selected", this, [create] { create(false); });
    layers_menu->addSeparator();
    layers_menu->addAction("Select Objects in Selected Layers", this, [this, current_layer] {
        const QString layer = current_layer();
        if (layer.isEmpty()) return;
        const QJsonArray members = ask("displayLayer", args(QJsonArray{layer})).toObject()["members"].toArray();
        if (!members.isEmpty()) exec("select", args(members));
    });
    layers_menu->addAction("Remove Selected Objects from Selected Layers", this, [current_layer] {
        const QString layer = current_layer();
        if (layer.isEmpty()) return;
        QJsonArray a{"defaultLayer"};
        for (const QJsonValue& v : state()["selection"].toArray()) a.append(v.toString());
        if (a.size() > 1) exec("editDisplayLayerMembers", args(a));
        Host::get()->poke();
    });
    layers_menu->addSeparator();
    layers_menu->addAction("Membership", this, [this] { show_relationship_editor(this, "displayLayers"); });
    layers_menu->addAction("Attributes", this, [current_layer] {
        const QString layer = current_layer();
        if (layer.isEmpty()) return;
        exec("select", args(QJsonArray{layer}));
        mel_action("AttributeEditor");
    });
    layers_menu->addSeparator();
    layers_menu->addAction("Delete Selected Layers", this, [current_layer] {
        const QString layer = current_layer();
        if (!layer.isEmpty()) exec("deleteDisplayLayer", args(QJsonArray{layer}));
        Host::get()->poke();
    });
    layers_menu->addAction("Delete Unused Layers", this, [this] {
        for (const QJsonValue& v : query("layers").toArray()) {
            QJsonObject l = v.toObject();
            if (l["members"].toArray().isEmpty()) exec("deleteDisplayLayer", args(QJsonArray{l["name"]}));
        }
        Host::get()->poke();
    });
    layers_menu->addSeparator();
    auto set_layers = [this](const char* scope, const char* attr, int value) {
        QStringList names;
        if (QString(scope) == "all") {
            for (const QJsonValue& v : query("layers").toArray()) names << v.toObject()["name"].toString();
        } else {
            for (QTreeWidgetItem* it : list_->selectedItems()) names << it->data(0, Qt::UserRole).toString();
            if (names.isEmpty()) {
                if (QTreeWidgetItem* it = list_->currentItem()) names << it->data(0, Qt::UserRole).toString();
            }
        }
        for (const QString& n : names) exec("setAttr", args(QJsonArray{n + "." + attr, value}));
        Host::get()->poke();
    };
    auto add_set_menu = [set_layers](QMenu* parent, const QString& label, const char* scope) {
        QMenu* sub = parent->addMenu(label);
        sub->addAction("Visible", [set_layers, scope] { set_layers(scope, "visibility", 1); });
        sub->addAction("Invisible", [set_layers, scope] { set_layers(scope, "visibility", 0); });
        sub->addAction("Visible Playback", [set_layers, scope] { set_layers(scope, "hideOnPlayback", 0); });
        sub->addAction("Invisible Playback", [set_layers, scope] { set_layers(scope, "hideOnPlayback", 1); });
        sub->addSeparator();
        sub->addAction("Normal", [set_layers, scope] { set_layers(scope, "displayType", 0); });
        sub->addAction("Template", [set_layers, scope] { set_layers(scope, "displayType", 1); });
        sub->addAction("Reference", [set_layers, scope] { set_layers(scope, "displayType", 2); });
        sub->addSeparator();
        sub->addAction("Full Detail", [set_layers, scope] { set_layers(scope, "levelOfDetail", 0); });
        sub->addAction("Bounding Box", [set_layers, scope] { set_layers(scope, "levelOfDetail", 1); });
        sub->addSeparator();
        sub->addAction("Shaded", [set_layers, scope] { set_layers(scope, "shading", 1); });
        sub->addAction("Unshaded", [set_layers, scope] { set_layers(scope, "shading", 0); });
        sub->addSeparator();
        sub->addAction("Textured", [set_layers, scope] { set_layers(scope, "texturing", 1); });
        sub->addAction("Untextured", [set_layers, scope] { set_layers(scope, "texturing", 0); });
    };
    add_set_menu(layers_menu, "Set All Layers", "all");
    add_set_menu(layers_menu, "Set Selected Layers", "selected");
    add_set_menu(layers_menu, "Set Only Selected Layers", "selected");
    layers_menu->addSeparator();
    auto* sort_group = new QActionGroup(layers_menu);
    for (auto [label, value] : {std::pair{"Chronologically", "chronological"}, {"Alphabetically", "alphabetical"}}) {
        QAction* a = layers_menu->addAction(label);
        a->setCheckable(true);
        a->setData(value);
        a->setChecked(QSettings().value("displayLayer/sort", "chronological").toString() == value);
        sort_group->addAction(a);
        connect(a, &QAction::triggered, this, [this, a] {
            QSettings().setValue("displayLayer/sort", a->data().toString());
            refresh();
        });
    }
    QMenu* options_menu = mb->addMenu("Options");
    auto option = [this, options_menu](const char* label, const char* key, bool value) {
        QAction* a = options_menu->addAction(label);
        a->setCheckable(true);
        a->setChecked(QSettings().value(key, value).toBool());
        connect(a, &QAction::toggled, this, [this, key = QString(key)](bool on) {
            QSettings().setValue(key, on);
            refresh();
        });
    };
    option("Make New Layers Current", "displayLayer/makeCurrent", false);
    QAction* add_objects = options_menu->addAction("Add New Objects to Current Layer");
    add_objects->setCheckable(true);
    add_objects->setEnabled(false);
    add_objects->setToolTip("Not in Aztek yet.");
    QAction* auto_overrides = options_menu->addAction("Auto Overrides");
    auto_overrides->setCheckable(true);
    auto_overrides->setEnabled(false);
    auto_overrides->setToolTip("Not in Aztek yet.");
    option("Show Namespace", "displayLayer/namespace", true);
    QMenu* help_menu = mb->addMenu("Help");
    help_menu->addAction("Help on Display Layers", [] { mel_action("showHelp DisplayLayer"); });
    lay->addWidget(mb);
    auto* bar = new QToolBar(this);
    bar->setIconSize(QSize(16, 16));
    auto move = [this](int dir) {
        QTreeWidgetItem* it = list_ ? list_->currentItem() : nullptr;
        if (!it) return;
        const int row = list_->indexOfTopLevelItem(it), count = list_->topLevelItemCount();
        const int to = row + dir;
        if (to < 0 || to >= count) return;
        const QString layer = it->data(0, Qt::UserRole).toString();
        exec("reorderDisplayLayer", args(QJsonArray{layer, count - 1 - to}));
        Host::get()->poke();
    };
    bar->addAction(icon("moveUp"), "Move selection up in list", [move] { move(-1); });
    bar->addAction(icon("moveDown"), "Move selection down in list", [move] { move(1); });
    bar->addAction(icon("newLayerEmpty"), "Create a new layer", [create] { create(true); });
    bar->addAction(icon("newLayerSelected"), "Create a new layer and assign selected objects", [create] { create(false); });
    lay->addWidget(bar);
    list_ = new QTreeWidget(this);
    // V, P, T or R, colour, name.
    list_->setColumnCount(5);
    list_->setHeaderHidden(true);
    list_->setRootIsDecorated(false);
    list_->header()->setStretchLastSection(true);
    list_->setIndentation(0);
    list_->setUniformRowHeights(true);
    list_->header()->setMinimumSectionSize(18);
    for (int i = 0; i < 4; ++i) {
        list_->header()->setSectionResizeMode(i, QHeaderView::Fixed);
        list_->setColumnWidth(i, 20);
    }
    list_->header()->setSectionResizeMode(4, QHeaderView::Stretch);
    list_->setDragDropMode(QAbstractItemView::InternalMove);
    list_->setSelectionMode(QAbstractItemView::ExtendedSelection);
    lay->addWidget(list_, 1);
    // A drag in the list is the new order, top first.
    connect(list_->model(), &QAbstractItemModel::rowsMoved, this, [this] {
        for (int i = 0; i < list_->topLevelItemCount(); ++i)
            exec_quiet("reorderDisplayLayer", QJsonObject{{"args", QJsonArray{list_->topLevelItem(i)->data(0, Qt::UserRole).toString(), list_->topLevelItemCount() - 1 - i}}});
        Host::get()->poke();
    });
    connect(list_, &QTreeWidget::itemClicked, this, [this](QTreeWidgetItem* it, int col) {
        if (list_->itemWidget(it, col)) return;
        QString layer = it->data(0, Qt::UserRole).toString();
        if (col == 0) {
            bool vis = it->data(0, Qt::UserRole + 1).toBool();
            exec("setAttr", args(QJsonArray{layer + ".visibility", !vis}));
        } else if (col == 1) {
            bool play = it->data(1, Qt::UserRole).toBool();
            exec("setAttr", args(QJsonArray{layer + ".hideOnPlayback", play}));
        } else if (col == 2) {
            // Cycles normal, template, reference as the reference's display type button.
            int t = (it->data(2, Qt::UserRole).toInt() + 1) % 3;
            exec("setAttr", args(QJsonArray{layer + ".displayType", t}));
        } else if (col == 3) {
            ColorChoice c = choose_display_color(this, "Layer Color", it->data(3, Qt::UserRole).toInt(), it->data(3, Qt::UserRole + 1).toBool(), it->data(3, Qt::UserRole + 2).value<QColor>());
            if (c.accepted) {
                exec("setAttr", args(QJsonArray{layer + ".overrideRGBColors", c.use_rgb}));
                if (c.use_rgb) {
                    exec("setAttr", QJsonObject{{"args", QJsonArray{layer + ".overrideColorRGB", c.rgb.redF(), c.rgb.greenF(), c.rgb.blueF()}}, {"type", "double3"}});
                } else {
                    exec("setAttr", args(QJsonArray{layer + ".color", c.index}));
                }
            }
        }
    });
    connect(list_, &QTreeWidget::itemDoubleClicked, this, [](QTreeWidgetItem* it, int col) {
        if (col == 4) exec("select", args(it->data(4, Qt::UserRole).toJsonArray()));
    });
    list_->setContextMenuPolicy(Qt::CustomContextMenu);
    connect(list_, &QWidget::customContextMenuRequested, this, [this, add_set_menu](const QPoint& p) {
        QTreeWidgetItem* it = list_->itemAt(p);
        if (!it) return;
        const QString layer = it->data(0, Qt::UserRole).toString();
        const QJsonArray members = it->data(4, Qt::UserRole).toJsonArray();
        QMenu m;
        QAction* title = m.addAction(layer + "...");
        title->setEnabled(false);
        m.addSeparator();
        m.addAction("Add Selected Objects", [layer] {
            QJsonArray a{layer};
            for (const QJsonValue& s : state()["selection"].toArray()) a.append(s);
            exec("editDisplayLayerMembers", args(a));
        });
        m.addAction("Remove Selected Objects", [] { exec("removeFromDisplayLayer"); });
        m.addAction("Select Objects", [members] { exec("select", args(members)); });
        m.addSeparator();
        add_set_menu(&m, "Set All Layers", "all");
        add_set_menu(&m, "Set Selected Layers", "selected");
        add_set_menu(&m, "Set Only Selected Layers", "selected");
        m.addSeparator();
        m.addAction("Empty the Layer", [layer] {
            exec("editDisplayLayerMembers", QJsonObject{{"args", QJsonArray{layer}}, {"clear", true}});
            Host::get()->poke();
        });
        m.addAction("Delete Layer", [layer] { exec("deleteDisplayLayer", args(QJsonArray{layer})); });
        m.addAction("Delete Selected Layers", [this, layer] {
            QSet<QString> names{layer};
            for (QTreeWidgetItem* sel : list_->selectedItems()) names.insert(sel->data(0, Qt::UserRole).toString());
            QJsonArray a;
            for (const QString& n : names) a.append(n);
            exec("deleteDisplayLayer", args(a));
            Host::get()->poke();
        });
        m.addAction("Membership", [this] { show_relationship_editor(this, "displayLayers"); });
        m.addAction("Attributes", [layer] {
            exec("select", args(QJsonArray{layer}));
            mel_action("AttributeEditor");
        });
        m.exec(list_->viewport()->mapToGlobal(p));
    });
}

void LayerEditor::refresh() {
    list_->clear();
    QList<QJsonObject> rows;
    for (const QJsonValue& v : query("layers").toArray()) rows << v.toObject();
    if (QSettings().value("displayLayer/sort", "chronological").toString() == "alphabetical")
        std::sort(rows.begin(), rows.end(), [](const QJsonObject& a, const QJsonObject& b) {
            return a["name"].toString().compare(b["name"].toString(), Qt::CaseInsensitive) < 0;
        });
    const bool namespaces = QSettings().value("displayLayer/namespace", true).toBool();
    auto layer_colour = [](const QJsonObject& l) -> QColor {
        if (l["useRgb"].toBool()) {
            const QJsonArray c = l["rgb"].toArray();
            if (c.size() >= 3) return QColor::fromRgbF(c[0].toDouble(), c[1].toDouble(), c[2].toDouble());
        }
        const int index = l["colorIndex"].toInt();
        return index > 0 ? palette_color(index) : QColor();
    };
    for (const QJsonObject& l : rows) {
        auto* it = new QTreeWidgetItem(list_);
        const bool vis = l["visible"].toBool();
        const bool play = l.contains("playback") ? l["playback"].toBool() : true;
        const int type = l["displayType"].toInt();
        const QString layer = l["name"].toString();
        const QString name = namespaces ? layer : layer.section(':', -1);
        it->setText(4, name);
        it->setData(0, Qt::UserRole, layer);
        it->setData(0, Qt::UserRole + 1, vis);
        it->setData(1, Qt::UserRole, play);
        it->setData(2, Qt::UserRole, type);
        it->setData(4, Qt::UserRole, l["members"].toArray());
        it->setSizeHint(0, QSize(0, 24));
        auto boxed = [](const QString& text, bool on, const QString& tip) {
            auto* b = new QToolButton;
            b->setText(text);
            b->setCheckable(true);
            b->setChecked(on);
            b->setFixedSize(18, 18);
            b->setToolTip(tip);
            b->setProperty("layerToggle", true);
            return b;
        };
        auto* vbox = boxed("V", vis, "Visible");
        connect(vbox, &QToolButton::toggled, this, [layer](bool on) {
            exec("setAttr", args(QJsonArray{layer + ".visibility", on}));
            Host::get()->poke();
        });
        list_->setItemWidget(it, 0, vbox);
        auto* pbox = boxed("P", play, "Visible on playback");
        connect(pbox, &QToolButton::toggled, this, [layer](bool on) {
            exec("setAttr", args(QJsonArray{layer + ".hideOnPlayback", !on}));
            Host::get()->poke();
        });
        list_->setItemWidget(it, 1, pbox);
        auto* tbox = new QToolButton;
        tbox->setText(type == 1 ? "T" : type == 2 ? "R" : "");
        tbox->setFixedSize(18, 18);
        tbox->setToolTip(type == 1 ? "Template" : type == 2 ? "Reference" : "Normal");
        tbox->setProperty("layerTypeButton", true);
        connect(tbox, &QToolButton::clicked, this, [layer, type] {
            exec("setAttr", args(QJsonArray{layer + ".displayType", (type + 1) % 3}));
            Host::get()->poke();
        });
        list_->setItemWidget(it, 2, tbox);
        const bool use_rgb = l["useRgb"].toBool();
        const int index = l["colorIndex"].toInt();
        const QColor colour = layer_colour(l);
        auto* colour_button = new QToolButton;
        colour_button->setFixedSize(18, 18);
        colour_button->setIconSize(QSize(14, 14));
        colour_button->setToolTip("Layer color. Click to choose.");
        colour_button->setProperty("layerSwatch", true);
        QPixmap swatch(14, 14);
        swatch.fill(Qt::transparent);
        QPainter sp(&swatch);
        if (colour.isValid()) sp.fillRect(QRectF(1, 1, 12, 12), colour);
        sp.setPen(QPen(classic_theme() ? QColor(190, 190, 190) : theme_color("text"), 1));
        sp.drawRect(QRectF(1, 1, 12, 12));
        if (!colour.isValid()) sp.drawLine(QPointF(2, 12), QPointF(12, 2));
        sp.end();
        colour_button->setIcon(QIcon(swatch));
        connect(colour_button, &QToolButton::clicked, this, [this, layer, index, use_rgb, colour] {
            ColorChoice c = choose_display_color(this, "Layer Color", index, use_rgb, colour);
            if (!c.accepted) return;
            exec("setAttr", args(QJsonArray{layer + ".overrideRGBColors", c.use_rgb}));
            if (c.use_rgb) exec("setAttr", QJsonObject{{"args", QJsonArray{layer + ".overrideColorRGB", c.rgb.redF(), c.rgb.greenF(), c.rgb.blueF()}}, {"type", "double3"}});
            else exec("setAttr", args(QJsonArray{layer + ".color", c.index}));
            Host::get()->poke();
        });
        list_->setItemWidget(it, 3, colour_button);
        it->setFlags((it->flags() | Qt::ItemIsDragEnabled) & ~Qt::ItemIsDropEnabled);
        it->setToolTip(4, QString("%1 members. Double-click to select them.").arg(l["members"].toArray().size()));
    }
}

} // namespace az
