#include "widgets.h"
#include "aztek.h"
#include "uvoptions.h"
#include <algorithm>
#include <QHelpEvent>
#include <QToolTip>
#include "host.h"
#include "icons.h"

#include <QApplication>
#include <QButtonGroup>
#include <QFrame>
#include <QRadioButton>
#include <QCheckBox>
#include <QColorDialog>
#include <QComboBox>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QGridLayout>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QJsonDocument>
#include <QKeyEvent>
#include <QImage>
#include <QLabel>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QHash>
#include <QListWidget>
#include <QMouseEvent>
#include <QPainter>
#include <QPushButton>
#include <QSet>
#include <QSettings>
#include <QSpinBox>
#include <QStackedWidget>
#include <QToolButton>
#include <QVBoxLayout>
#include <cmath>

#ifndef AZTEK_VERSION
#define AZTEK_VERSION "dev"
#endif

namespace az {

QPixmap splash_pixmap() {
    // 1200 x 670 artwork (app/icons/make_splash.py), shown at 600 x 335.
    QPixmap pm(":/aztek-splash.png");
    QPainter p(&pm);
    p.setRenderHint(QPainter::TextAntialiasing);
    QFont f = p.font();
    f.setPixelSize(30);
    p.setFont(f);
    p.setPen(QColor(235, 235, 235));
    p.drawText(QRect(44, 584, 600, 50), Qt::AlignLeft | Qt::AlignVCenter,
               QString("Aztek  Version %1").arg(AZTEK_VERSION));
    p.end();
    pm.setDevicePixelRatio(2.0);
    return pm;
}

void show_about(QWidget* parent) {
    QDialog d(parent);
    d.setWindowTitle("About Aztek");
    auto* v = new QVBoxLayout(&d);
    auto* img = new QLabel(&d);
    img->setPixmap(splash_pixmap());
    v->addWidget(img);
    auto* text = new QLabel(QString("Aztek %1<br>Modelling, UVs, rigging and animation.<br>Rust core, Qt interface, Vulkan viewport.<br><br>"
                                    "<a href=\"https://github.com/srlegrand/Aztek\" style=\"color:#7fb4d6\">github.com/srlegrand/Aztek</a><br><br>"
                                    "Free under MIT-0. Copy it, change it and re-host it anywhere, with or without credit.")
                                .arg(AZTEK_VERSION),
                            &d);
    text->setOpenExternalLinks(true);
    text->setTextFormat(Qt::RichText);
    v->addWidget(text);
    auto* ok = new QDialogButtonBox(QDialogButtonBox::Ok, &d);
    QObject::connect(ok, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    v->addWidget(ok);
    d.exec();
}


// ---------------------------------------------------------------------------------------------------------------------
// Option boxes

namespace {

QJsonObject command_def(const QString& name) {
    static QJsonArray all;
    if (all.isEmpty()) all = query("commands").toArray();
    for (const QJsonValue& c : all)
        if (c.toObject()["name"].toString() == name) return c.toObject();
    return QJsonObject();
}

// The flag definitions carry no types in the commands list, so read them off the defaults the command reports.
QJsonValue flag_default(const QString& cmd, const QString& flag) {
    static QHash<QString, QJsonObject> cache;
    if (!cache.contains(cmd)) cache[cmd] = query("flagDefaults", cmd).toObject();
    return cache[cmd].value(flag);
}

QString nice(const QString& name) {
    QString out;
    for (int i = 0; i < name.size(); ++i) {
        QChar c = name[i];
        if (i == 0)
            out += c.toUpper();
        else if (c.isUpper()) {
            out += ' ';
            out += c;
        } else
            out += c;
    }
    return out;
}

} // namespace

QJsonObject OptionsDialog::saved(const QString& command) {
    QSettings s;
    QJsonObject call;
    s.beginGroup("options/" + command);
    // Settings saved for a flag the command no longer has are dropped, else every run would fail on it.
    QSet<QString> known;
    for (const QJsonValue& fv : command_def(command)["flags"].toArray()) {
        known.insert(fv.toObject()["name"].toString());
        known.insert(fv.toObject()["short"].toString());
    }
    if (command == "u3dLayout") {
        for (const auto& row : query("optionBox", command).toArray())
            if (row.toObject()["disabled"].toBool()) s.remove(row.toObject()["flag"].toString());
    }
    for (const QString& k : s.childKeys()) {
        if (!known.isEmpty() && !known.contains(k)) {
            s.remove(k);
            continue;
        }
        QJsonValue v = parse(s.value(k).toString());
        if (!v.isUndefined() && !v.isNull()) call[k] = v;
    }
    return call;
}

void OptionsDialog::open(const QString& command, const QString& title, const QJsonObject& fixed, const QPoint& at, std::function<void(const QJsonObject&)> apply) {
    // The eight UV mapping tools have their own replica windows, whichever menu or marking menu opened the box.
    if (uv_open_mapping_options_for_command(main_window_widget(), command, title, fixed, at)) return;
    auto* d = new OptionsDialog(command, title);
    d->fixed_ = fixed;
    d->apply_ = std::move(apply);
    d->setAttribute(Qt::WA_DeleteOnClose);
    if (!at.isNull()) d->move(at);
    d->show();
}

// Owned by the main window, whatever was active when it opened: it stays above the main window, also after Reset
// Settings opens it again (#139).
OptionsDialog::OptionsDialog(const QString& command, const QString& title) : QDialog(main_window_widget()), command_(command) {
    // Callers pass the window's name without "Options" (#181); one that already ends in it isn't doubled.
    QString base = title.endsWith(" Options") ? title.chopped(8) : title;
    setWindowTitle(base + " Options");
    // Edit holds Save and Reset Settings, as in every option window of the reference (#139).
    auto* bar = new QMenuBar(this);
    QMenu* edit = bar->addMenu("Edit");
    QJsonObject def = command_def(command);
    QJsonObject saved_call = saved(command);
    auto* lay = new QVBoxLayout(this);
    lay->setMenuBar(bar);
    auto* doc = new QLabel(def["doc"].toString(), this);
    doc->setWordWrap(true);
    doc->setObjectName("optionsDoc");
    lay->addWidget(doc);
    auto* form = new QFormLayout();
    form->setLabelAlignment(Qt::AlignRight);
    // A command with a layout of its own has the reference's rows; others list their flags.
    QJsonArray layout = query("optionBox", command).toArray();
    if (!layout.isEmpty()) doc->hide();
    for (const QJsonValue& rv : layout) {
        QJsonObject r = rv.toObject();
        QString name = r["flag"].toString(), kind = r["kind"].toString();
        QJsonValue dflt = saved_call.contains(name) ? saved_call[name] : r["default"];
        QWidget* w = nullptr;
        if (r["separatorBefore"].toBool()) {
            auto* line = new QFrame(this);
            line->setFrameShape(QFrame::HLine);
            line->setFrameShadow(QFrame::Sunken);
            form->addRow(line);
        }
        if (kind == "bool") {
            // Inline: the label beside the box, as the reference's option windows show their switches.
            auto* cb = new QCheckBox(r["inline"].toBool() ? r["label"].toString() : QString(), this);
            cb->setChecked(dflt.toBool());
            // A greyed-out switch doesn't apply.
            readers_.append([cb, name](QJsonObject& o) { o[name] = cb->isEnabled() && cb->isChecked(); });
            value_of_[name] = [cb] { return QJsonValue(cb->isChecked()); };
            connect(cb, &QCheckBox::toggled, this, [this] { apply_rules(); });
            w = cb;
        } else if (kind == "radio") {
            // One of a few, as radio buttons down the row.
            auto* box = new QWidget(this);
            auto* v = new QVBoxLayout(box);
            v->setContentsMargins(0, 0, 0, 0);
            v->setSpacing(2);
            auto* group = new QButtonGroup(box);
            QList<QPair<QRadioButton*, QJsonValue>> choices;
            for (const QJsonValue& cv : r["choices"].toArray()) {
                QJsonArray pair = cv.toArray();
                auto* rb = new QRadioButton(pair[0].toString(), box);
                rb->setChecked(pair[1] == dflt);
                group->addButton(rb);
                v->addWidget(rb);
                choices.append({rb, pair[1]});
                connect(rb, &QRadioButton::toggled, this, [this] { apply_rules(); });
            }
            auto current = [choices] {
                for (const auto& c : choices)
                    if (c.first->isChecked()) return c.second;
                return choices.isEmpty() ? QJsonValue() : choices.first().second;
            };
            readers_.append([current, name](QJsonObject& o) { o[name] = current(); });
            value_of_[name] = current;
            w = box;
        } else if (kind == "float" || kind == "int") {
            auto* sb = new QDoubleSpinBox(this);
            sb->setRange(-1e9, 1e9);
            sb->setDecimals(kind == "int" ? 0 : 4);
            sb->setValue(dflt.toDouble());
            bool as_int = kind == "int";
            readers_.append([sb, name, as_int](QJsonObject& o) { o[name] = as_int ? QJsonValue(qint64(sb->value())) : QJsonValue(sb->value()); });
            w = sb;
        } else if (kind == "string") {
            auto* e = new QLineEdit(dflt.toString(), this);
            readers_.append([e, name](QJsonObject& o) {
                if (!e->text().isEmpty()) o[name] = e->text();
            });
            w = e;
        } else if (kind == "enum") {
            auto* c = new QComboBox(this);
            for (const QJsonValue& cv : r["choices"].toArray()) {
                QJsonArray pair = cv.toArray();
                c->addItem(pair[0].toString(), pair[1].toVariant());
                if (pair[1] == dflt) c->setCurrentIndex(c->count() - 1);
            }
            readers_.append([c, name](QJsonObject& o) { o[name] = QJsonValue::fromVariant(c->currentData()); });
            w = c;
        } else if (kind == "vec3" || kind == "box") {
            auto* row = new QWidget(this);
            auto* h = new QHBoxLayout(row);
            h->setContentsMargins(0, 0, 0, 0);
            QList<QDoubleSpinBox*> sbs;
            for (int k = 0; k < (kind == "box" ? 4 : 3); ++k) {
                auto* sb = new QDoubleSpinBox(row);
                sb->setRange(-1e9, 1e9);
                sb->setDecimals(4);
                sb->setValue(dflt.toArray()[k].toDouble());
                h->addWidget(sb);
                sbs << sb;
            }
            readers_.append([sbs, name](QJsonObject& o) {
                QJsonArray values;
                for (auto* sb : sbs) values.append(sb->value());
                o[name] = values;
            });
            w = row;
        } else if (kind == "searchReplace") {
            const QJsonArray pair = dflt.toArray();
            auto* search = new QLineEdit(pair.at(0).toString(), this);
            auto* replace = new QLineEdit(pair.at(1).toString(), this);
            form->addRow(r["label"].toString() + ":", search);
            form->addRow("Replace with:", replace);
            readers_.append([search, replace, name](QJsonObject& o) {
                if (!search->text().isEmpty()) o[name] = QJsonArray{search->text(), replace->text()};
            });
        } else if (kind == "axes") {
            // All, X, Y, Z: the axes left out are what the flag skips.
            auto* row = new QWidget(this);
            auto* h = new QHBoxLayout(row);
            h->setContentsMargins(0, 0, 0, 0);
            QJsonArray skipped = dflt.toArray();
            auto* all = new QCheckBox("All", row);
            all->setChecked(skipped.isEmpty());
            h->addWidget(all);
            QList<QCheckBox*> axes;
            for (const char* a : {"X", "Y", "Z"}) {
                auto* cb = new QCheckBox(a, row);
                cb->setChecked(!skipped.contains(QString(a).toLower()));
                cb->setEnabled(!all->isChecked());
                connect(all, &QCheckBox::toggled, cb, [cb](bool on) { cb->setEnabled(!on); });
                h->addWidget(cb);
                axes << cb;
            }
            h->addStretch(1);
            readers_.append([all, axes, name](QJsonObject& o) {
                if (all->isChecked()) return;
                QJsonArray out;
                for (int k = 0; k < 3; ++k)
                    if (!axes[k]->isChecked()) out.append(QString("xyz").mid(k, 1));
                if (!out.isEmpty()) o[name] = out;
            });
            w = row;
        }
        if (w) {
            if (r["disabled"].toBool()) {
                w->setEnabled(false);
                w->setToolTip("Not implemented yet");
            }
            widget_of_[name] = w;
            if (kind == "bool" && r["inline"].toBool()) form->addRow(QString(), w);
            else form->addRow(r["label"].toString() + ":", w);
        }
        // Greyed out while another row holds a value: Duplicate Special's input options under Instance (#144).
        const QJsonObject when = r["disabledWhen"].toObject();
        if (!when.isEmpty() && w) {
            const QString other = when["flag"].toString();
            const QJsonValue value = when["value"];
            rules_.append([this, w, other, value] {
                if (value_of_.contains(other)) w->setEnabled(value_of_[other]() != value);
            });
        }
        // Two switches of which only one can be on: turning this one on turns the other off and greys it out.
        const QString excludes = r["excludes"].toString();
        if (!excludes.isEmpty() && kind == "bool") {
            auto* cb = static_cast<QCheckBox*>(w);
            exclusions_.append([this, cb, excludes] {
                auto* other = qobject_cast<QCheckBox*>(widget_of_.value(excludes));
                if (!other || !cb->isEnabled()) return;
                if (cb->isChecked()) {
                    other->blockSignals(true);
                    other->setChecked(false);
                    other->blockSignals(false);
                    other->setEnabled(false);
                } else if (!other->isChecked()) {
                    other->setEnabled(true);
                }
            });
        }
    }
    apply_rules();
    if (layout.isEmpty()) for (const QJsonValue& fv : def["flags"].toArray()) {
        QJsonObject f = fv.toObject();
        QString name = f["name"].toString();
        if (name == "args" || name == "constructionHistory" || name == "name") continue;
        QJsonValue dflt = saved_call.contains(name) ? saved_call[name] : flag_default(command, name);
        QWidget* w = nullptr;
        if (dflt.isBool()) {
            auto* cb = new QCheckBox(this);
            cb->setChecked(dflt.toBool());
            readers_.append([cb, name](QJsonObject& o) { o[name] = cb->isChecked(); });
            w = cb;
        } else if (dflt.isDouble()) {
            double x = dflt.toDouble();
            bool integral = x == std::floor(x) && std::abs(x) < 1e9 && !flag_default(command, name).toString().contains('.');
            QJsonValue raw = flag_default(command, name);
            // Integers stay integers when the default was one.
            if (raw.isDouble() && raw.toDouble() == std::floor(raw.toDouble()) && f["doc"].toString().contains("count", Qt::CaseInsensitive)) integral = true;
            auto* sb = new QDoubleSpinBox(this);
            sb->setRange(-1e9, 1e9);
            sb->setDecimals(integral && raw.toDouble() == std::floor(raw.toDouble()) ? 0 : 4);
            sb->setValue(x);
            bool as_int = sb->decimals() == 0;
            readers_.append([sb, name, as_int](QJsonObject& o) { o[name] = as_int ? QJsonValue(qint64(sb->value())) : QJsonValue(sb->value()); });
            w = sb;
        } else if (dflt.isString()) {
            auto* e = new QLineEdit(dflt.toString(), this);
            readers_.append([e, name](QJsonObject& o) {
                if (!e->text().isEmpty()) o[name] = e->text();
            });
            w = e;
        } else if (dflt.isArray() && dflt.toArray().size() == 3) {
            auto* row = new QWidget(this);
            auto* h = new QHBoxLayout(row);
            h->setContentsMargins(0, 0, 0, 0);
            QList<QDoubleSpinBox*> sbs;
            for (int k = 0; k < 3; ++k) {
                auto* sb = new QDoubleSpinBox(row);
                sb->setRange(-1e9, 1e9);
                sb->setDecimals(4);
                sb->setValue(dflt.toArray()[k].toDouble());
                h->addWidget(sb);
                sbs << sb;
            }
            readers_.append([sbs, name](QJsonObject& o) { o[name] = QJsonArray{sbs[0]->value(), sbs[1]->value(), sbs[2]->value()}; });
            w = row;
        } else {
            continue;
        }
        w->setToolTip(f["doc"].toString());
        auto* label = new QLabel(nice(name) + ":", this);
        label->setToolTip(f["doc"].toString());
        form->addRow(label, w);
    }
    lay->addLayout(form);
    lay->addStretch(1);
    auto* buttons = new QHBoxLayout();
    // The first button names what the command does, as in the reference: Delete for Delete Non Deformer History.
    static const QHash<QString, QString> action_labels = {{"bakePartialHistory", "Delete"}};
    auto* apply_close = new QPushButton(action_labels.value(command, base), this);
    auto* apply = new QPushButton("Apply", this);
    auto* close_button = new QPushButton("Close", this);
    buttons->addWidget(apply_close);
    buttons->addWidget(apply);
    buttons->addWidget(close_button);
    lay->addLayout(buttons);
    auto run = [this] {
        QJsonObject call = collect();
        store(call);
        for (auto it = fixed_.begin(); it != fixed_.end(); ++it)
            if (!call.contains(it.key())) call[it.key()] = it.value();
        if (apply_) apply_(call);
        else az::exec(command_, call);
    };
    connect(apply_close, &QPushButton::clicked, this, [this, run] {
        run();
        close();
    });
    connect(apply, &QPushButton::clicked, this, run);
    connect(close_button, &QPushButton::clicked, this, &QDialog::close);
    edit->addAction("Save Settings", this, [this] { store(collect()); });
    edit->addAction("Reset Settings", this, [this, title] {
        QSettings s;
        s.remove("options/" + command_);
        const QString cmd = command_;
        const QJsonObject fixed = fixed_;
        const QPoint at = pos();
        close();
        OptionsDialog::open(cmd, title, fixed, at, apply_);
    });
    // Help, beside Edit, as every option window of the reference has (#181).
    QMenu* help = bar->addMenu("Help");
    const QString doc_text = def["doc"].toString();
    help->addAction("Help on " + base + "...", this, [this, base, doc_text] {
        QMessageBox::information(this, base, doc_text.isEmpty() ? base : doc_text);
    });
    resize(440, sizeHint().height());
}

void OptionsDialog::apply_rules() {
    // What greys rows out first, then the pairs that switch each other off among those left.
    for (auto& f : rules_) f();
    for (auto& f : exclusions_) f();
}

QJsonObject OptionsDialog::collect() const {
    QJsonObject o;
    for (auto& r : readers_) r(o);
    if (command_ == "u3dLayout") {
        for (auto it = widget_of_.cbegin(); it != widget_of_.cend(); ++it)
            if (!it.value()->isEnabled()) o.remove(it.key());
    }
    return o;
}

void OptionsDialog::store(const QJsonObject& call) const {
    QSettings s;
    s.beginGroup("options/" + command_);
    if (command_ == "mirrorJoint" && !call.contains("searchReplace")) s.remove("searchReplace");
    for (auto it = call.begin(); it != call.end(); ++it) {
        QJsonArray wrap{it.value()};
        QString text = QString::fromUtf8(QJsonDocument(wrap).toJson(QJsonDocument::Compact));
        s.setValue(it.key(), text.mid(1, text.size() - 2));
    }
}

// ---------------------------------------------------------------------------------------------------------------------

namespace {

class RowWidget : public QWidget {
public:
    RowWidget(const QString& label, const QString& shortcut, std::function<void()> run, std::function<void()> options, QWidget* parent)
        : QWidget(parent), run_(std::move(run)), options_(std::move(options)) {
        setMouseTracking(true);
        setAttribute(Qt::WA_Hover);
        auto* h = new QHBoxLayout(this);
        h->setContentsMargins(0, 2, 4, 2);
        h->setSpacing(6);
        auto* l = new QLabel(label, this);
        l->setObjectName("menuOptionLabel");
        l->setIndent(0);
        h->addWidget(l, 1);
        if (!shortcut.isEmpty()) {
            auto* s = new QLabel(shortcut, this);
            s->setObjectName("menuShortcut");
            h->addWidget(s);
        }
        box_ = new QLabel(this);
        box_->setPixmap(icon("options", 14).pixmap(14, 14));
        box_->setFixedSize(16, 16);
        box_->setToolTip("Options");
        h->addWidget(box_);
        setMinimumHeight(22);
    }
protected:
    void mouseReleaseEvent(QMouseEvent* e) override {
        if ((e->modifiers() & (Qt::ControlModifier | Qt::ShiftModifier)) == (Qt::ControlModifier | Qt::ShiftModifier) && shelf_capture()) {
            if (auto* a = parent() ? property("rowAction").value<QAction*>() : nullptr) shelf_capture()(a);
            while (QWidget* p = QApplication::activePopupWidget()) p->close();
            return;
        }
        bool box = box_zone().contains(e->position().toPoint());
        // Close every open menu before running, as a normal item would.
        while (QWidget* p = QApplication::activePopupWidget()) p->close();
        if (box)
            options_();
        else
            run_();
    }
    // As the reference: the row lights up over its label, and only the box over the box, so it is plain which runs.
    void paintEvent(QPaintEvent*) override {
        if (!underMouse()) return;
        QPainter p(this);
        if (over_box_) {
            const QRect r = box_zone();
            p.fillRect(r, palette().highlight());
            p.setPen(QColor(150, 190, 215));
            p.drawRect(r.adjusted(0, 0, -1, -1));
        } else {
            p.fillRect(rect().adjusted(0, 0, -box_zone().width() - 2, 0), palette().highlight());
        }
    }
    void mouseMoveEvent(QMouseEvent* e) override {
        const bool over = box_zone().contains(e->position().toPoint());
        if (over != over_box_) {
            over_box_ = over;
            update();
        }
    }
    void enterEvent(QEnterEvent* e) override {
        if (auto* menu = qobject_cast<QMenu*>(parentWidget()))
            menu->setActiveAction(property("rowAction").value<QAction*>());
        over_box_ = box_zone().contains(e->position().toPoint());
        update();
    }
    void leaveEvent(QEvent*) override {
        over_box_ = false;
        update();
    }
private:
    QRect box_zone() const { return QRect(box_->geometry().left() - 4, 0, box_->geometry().width() + 8, height()); }
    bool over_box_ = false;
    std::function<void()> run_, options_;
    QLabel* box_;
};

} // namespace

OptionRow::OptionRow(const QString& label, const QString& shortcut, std::function<void()> run, std::function<void()> options, QObject* parent)
    : QWidgetAction(parent), label_(label), shortcut_(shortcut), run_(std::move(run)), options_(std::move(options)) {
    setText(label);
    connect(this, &QAction::triggered, this, [this] { run_(); });
}

QWidget* OptionRow::createWidget(QWidget* parent) {
    auto* w = new RowWidget(label_, shortcut_, run_, options_, parent);
    w->setProperty("rowAction", QVariant::fromValue(static_cast<QAction*>(this)));
    return w;
}

std::function<void(QAction*)>& shelf_capture() {
    static std::function<void(QAction*)> f;
    return f;
}

// ---------------------------------------------------------------------------------------------------------------------
// Time slider

TimeSlider::TimeSlider(QWidget* parent) : QWidget(parent) {
    setMinimumHeight(30);
    setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    setObjectName("timeSlider");
    connect(Host::get(), &Host::sceneChanged, this, &TimeSlider::refresh_state);
}

static QColor color_from(const QJsonValue& v, const QColor& fallback) {
    QJsonArray a = v.toArray();
    if (a.size() < 3) return fallback;
    auto c = [&](int i) { return int(std::clamp(a[i].toDouble(), 0.0, 1.0) * 255.0 + 0.5); };
    return QColor(c(0), c(1), c(2), a.size() > 3 ? c(3) : 255);
}

void TimeSlider::refresh_state() {
    QJsonObject st = ask("aztekTimeControlState", QJsonObject{}).toObject();
    if (st.isEmpty()) return;
    path_ = st["path"].toString(path_);
    cur_color_ = st["hasCurrentFrameColor"].toBool() ? color_from(st["currentFrameColor"], {}) : QColor();
    fg_color_ = st["hasForegroundColor"].toBool() ? color_from(st["foregroundColor"], {}) : QColor();
    bg_color_ = st["enableBackground"].toBool() ? color_from(st["backgroundColor"], {}) : QColor();
    waveform_ = st["waveform"].toString("top");
    tick_span_ = std::max(1, st["tickSpan"].toInt(1));
    global_time_ = st["globalTime"].toBool(true);
    snap_ = st["snap"].toBool(true);
    tick_width_ = std::max(1, st["tickSize"].toInt(tick_width_));
    enabled_ = st["enable"].toBool(true);
    setToolTip(st["annotation"].toString());
    setVisible(st["visible"].toBool(true) && st["manage"].toBool(true));
    update();
}

// The mouse scripts timeControl -pressCommand and -releaseCommand gave.
void TimeSlider::fire(const char* flag) {
    QJsonObject ev{{"path", path_}, {"fire", QJsonArray{flag}}};
    aztek_ui_event(QJsonDocument(ev).toJson(QJsonDocument::Compact).constData());
    Host::get()->poke();
}

void draw_waveform(QPainter& p, const QJsonArray& peaks, const QRectF& band, const QString& part, const QColor& c) {
    if (peaks.isEmpty()) return;
    p.setPen(c);
    const double w = band.width();
    for (int i = 0; i < peaks.size(); ++i) {
        QJsonArray b = peaks[i].toArray();
        double lo = b.size() > 0 ? b[0].toDouble() : 0.0, hi = b.size() > 1 ? b[1].toDouble() : 0.0;
        if (lo == 0.0 && hi == 0.0) continue;
        double x = band.left() + i * w / peaks.size();
        if (part == "both") {
            const double mid = band.center().y(), half = band.height() * 0.5;
            p.drawLine(QPointF(x, mid - hi * half), QPointF(x, mid - lo * half));
        } else if (part == "bottom") {
            p.drawLine(QPointF(x, band.top()), QPointF(x, band.top() - lo * band.height()));
        } else {
            p.drawLine(QPointF(x, band.bottom()), QPointF(x, band.bottom() - hi * band.height()));
        }
    }
}

void TimeSlider::set_time(double t) {
    t = qBound(start_, snap_ ? std::round(t) : t, end_);
    if (t == time_) return;
    time_ = t;
    update();
    // With -globalTime off the slider keeps its own time and leaves the scene's alone.
    if (global_time_ || signalsBlocked()) emit timeChanged(t);
}

void TimeSlider::set_range(double a, double b) {
    start_ = a;
    end_ = qMax(a + 1, b);
    time_ = qBound(start_, time_, end_);
    update();
}

void TimeSlider::set_keys(const QVector<double>& k) {
    if (k == keys_) return;
    keys_ = k;
    update();
}

void TimeSlider::set_breakdowns(const QVector<double>& k) {
    if (k == breakdowns_) return;
    breakdowns_ = k;
    update();
}

void TimeSlider::set_bookmarks(const QVector<Bookmark>& b) {
    bool same = b.size() == bookmarks_.size();
    for (int i = 0; same && i < b.size(); ++i)
        same = b[i].node == bookmarks_[i].node && b[i].start == bookmarks_[i].start && b[i].stop == bookmarks_[i].stop && b[i].color == bookmarks_[i].color && b[i].name == bookmarks_[i].name;
    if (same) return;
    bookmarks_ = b;
    update();
}

std::pair<double, double> TimeSlider::picked_range() const {
    if (range_a_ != range_b_) return {qMin(range_a_, range_b_), qMax(range_a_, range_b_) - 1};
    return {time_, time_};
}

// The bookmark under x, along the slider's top band; part: 1 near its start, 2 near its end, 0 in between.
int TimeSlider::bookmark_at(double x, int* part) const {
    const double w = width() - 16, span = end_ - start_;
    for (int i = bookmarks_.size() - 1; i >= 0; --i) {
        const Bookmark& b = bookmarks_[i];
        const double a = 8 + (b.start - start_) / span * w, z = 8 + (b.stop + 1 - start_) / span * w;
        if (x >= a - 3 && x <= z + 3) {
            if (part) *part = std::abs(x - a) <= 4 ? 1 : std::abs(x - z) <= 4 ? 2 : 0;
            return i;
        }
    }
    return -1;
}

bool TimeSlider::event(QEvent* e) {
    if (e->type() == QEvent::ToolTip && bookmarks_shown) {
        auto* h = static_cast<QHelpEvent*>(e);
        if (h->pos().y() <= 8) {
            const int i = bookmark_at(h->pos().x(), nullptr);
            if (i >= 0) {
                const Bookmark& b = bookmarks_[i];
                QToolTip::showText(h->globalPos(), QString("%1\n%2 - %3").arg(b.name.isEmpty() ? b.node : b.name).arg(b.start).arg(b.stop), this);
                return true;
            }
        }
        QToolTip::hideText();
        e->ignore();
        return true;
    }
    return QWidget::event(e);
}

QString TimeSlider::range_text() const {
    double a = qMin(range_a_, range_b_), b = qMax(range_a_, range_b_);
    return QString("%1:%2").arg(a).arg(b);
}

double TimeSlider::frame_at(int x) const {
    double w = qMax(1, width() - 16);
    return start_ + (x - 8) / w * (end_ - start_);
}

void TimeSlider::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const auto colors = QApplication::palette();
    p.fillRect(rect(), bg_color_.isValid() ? bg_color_ : colors.color(QPalette::Base));
    double w = width() - 16;
    double span = end_ - start_;
    // The sound timeControl shows: its waveform behind the ticks, a column per pixel, the part -waveform asks for.
    {
        QJsonArray peaks = ask("aztekSoundPeaks", QJsonObject{{"start", start_}, {"end", end_}, {"count", int(std::max(1.0, w))}}).toArray();
        draw_waveform(p, peaks, QRectF(8, height() * 0.05, w, height() * 0.9), waveform_, QColor(90, 150, 125));
    }
    // The range selected with Shift-drag, red as in the reference.
    if (range_a_ != range_b_) {
        double a = 8 + (qMin(range_a_, range_b_) + move_by_ - start_) / span * w;
        double b = 8 + (qMax(range_a_, range_b_) + move_by_ - start_) / span * w;
        p.fillRect(QRectF(a, 0, b - a, height()), QColor(200, 60, 60, 110));
    }
    // Bookmarks: a band of each one's colour along the top, its frames lightly tinted below.
    if (bookmarks_shown)
        for (int i = 0; i < bookmarks_.size(); ++i) {
            const Bookmark& b = bookmarks_[i];
            const double by = i == bm_drag_ ? bm_by_ : 0.0;
            const double s0 = b.start + (bm_part_ != 2 || i != bm_drag_ ? by : 0), s1 = b.stop + (bm_part_ != 1 || i != bm_drag_ ? by : 0);
            const double a = 8 + (s0 - start_) / span * w, z = 8 + (s1 + 1 - start_) / span * w;
            if (z < 0 || a > width()) continue;
            QColor c = b.color;
            p.fillRect(QRectF(a, 0, z - a, 6), c);
            c.setAlpha(40);
            p.fillRect(QRectF(a, 6, z - a, height() - 6), c);
        }
    // Keep the playhead behind the ruler and key ticks even when zoomed in.
    const double current = 8 + (time_ - start_) / span * w;
    const double marker = qBound(2.0, w / span, 6.0);
    p.fillRect(QRectF(current - marker / 2, 0, marker, height()),
               cur_color_.isValid() ? cur_color_ : colors.color(QPalette::Highlight));
    // A tick per frame when there's room, labels every few; -tickSpan sets the spacing.
    int step = 1;
    for (int s : {1, 2, 5, 10, 20, 50, 100, 200, 500, 1000})
        if (w / (span / s) >= 40) {
            step = s;
            break;
        }
    if (tick_span_ > 1) step = tick_span_ * std::max(1, int(std::ceil(double(step) / tick_span_)));
    p.setPen(fg_color_.isValid() ? fg_color_ : colors.color(QPalette::Text));
    QFont f = font();
    f.setPointSizeF(qMax(6.5, f.pointSizeF() - 1));
    p.setFont(f);
    const QString label = QString::number(time_);
    const int labelWidth = p.fontMetrics().horizontalAdvance(label);
    const bool visible = time_ >= start_ && time_ <= end_;
    const double labelX = current + 4 + labelWidth <= width() ? current + 4 : current - 4 - labelWidth;
    for (int fr = int(std::ceil(start_)); fr <= int(end_); ++fr) {
        double x = 8 + (fr - start_) / span * w;
        bool major = fr % step == 0;
        if (w / span >= 4 || major) p.drawLine(QPointF(x, height() - (major ? 10 : 5)), QPointF(x, height()));
        if (major && (!visible || fr != time_)) {
            const QString text = QString::number(fr);
            if (!visible || x + 2 + p.fontMetrics().horizontalAdvance(text) < labelX - 2 || x > labelX + labelWidth)
                p.drawText(QPointF(x + 2, height() - 12), text);
        }
    }
    // Keys on the selection: red bars; breakdowns green.
    if (ticks_shown_)
        for (double k : keys_) {
            if (k < start_ || k > end_) continue;
            double kx = 8 + (k - start_) / span * w;
            const double kw = std::max(1, tick_width_);
            p.fillRect(QRectF(kx - kw * 0.5, height() - 10, kw, 10), breakdowns_.contains(k) ? QColor(60, 190, 80) : QColor(204, 40, 40));
        }
    if (visible) p.drawText(QPointF(labelX, height() - 12), label);
}

void TimeSlider::mousePressEvent(QMouseEvent* e) {
    if (!enabled_) return;
    double fr = frame_at(int(e->position().x()));
    if (snap_) fr = std::round(fr);
    if (e->button() == Qt::RightButton) {
        emit contextMenuAt(e->globalPosition().toPoint());
        return;
    }
    fire("pressCommand");
    if ((e->modifiers() & Qt::ControlModifier) && bookmarks_shown) {
        // Ctrl-drag moves a bookmark, by its edges resizes it.
        int part = 0;
        const int i = bookmark_at(e->position().x(), &part);
        if (i >= 0) {
            bm_drag_ = i;
            bm_part_ = part;
            bm_from_ = fr;
            bm_by_ = 0;
            return;
        }
    }
    if (e->modifiers() & Qt::ShiftModifier) {
        selecting_ = true;
        range_a_ = fr;
        range_b_ = fr + 1;
        update();
        return;
    }
    double lo = qMin(range_a_, range_b_), hi = qMax(range_a_, range_b_);
    if (range_a_ != range_b_ && fr >= lo && fr <= hi) {
        moving_ = true;
        move_from_ = fr;
        move_by_ = 0;
        return;
    }
    range_a_ = range_b_ = 0;
    set_time(fr);
}

void TimeSlider::mouseMoveEvent(QMouseEvent* e) {
    if (!e->buttons() || !enabled_) return;
    double fr = frame_at(int(e->position().x()));
    if (snap_) fr = std::round(fr);
    if (bm_drag_ >= 0) {
        bm_by_ = fr - bm_from_;
        update();
        return;
    }
    if (selecting_) {
        range_b_ = fr >= range_a_ ? fr + 1 : fr;
        update();
    } else if (moving_) {
        move_by_ = fr - move_from_;
        update();
    } else {
        set_time(fr);
    }
}

void TimeSlider::mouseReleaseEvent(QMouseEvent* e) {
    if (!enabled_) return;
    if (e->button() != Qt::RightButton) fire("releaseCommand");
    if (bm_drag_ >= 0) {
        if (bm_by_ != 0 && bm_drag_ < bookmarks_.size()) {
            const Bookmark& b = bookmarks_[bm_drag_];
            double a = b.start + (bm_part_ != 2 ? bm_by_ : 0), z = b.stop + (bm_part_ != 1 ? bm_by_ : 0);
            if (z < a) std::swap(a, z);
            emit bookmarkMoved(b.node, a, z);
        }
        bm_drag_ = -1;
        bm_by_ = 0;
        update();
        return;
    }
    if (moving_ && move_by_ != 0) {
        double lo = qMin(range_a_, range_b_), hi = qMax(range_a_, range_b_);
        emit rangeMoved(lo, hi, move_by_);
        range_a_ += move_by_;
        range_b_ += move_by_;
    }
    moving_ = false;
    move_by_ = 0;
    selecting_ = false;
    double lo = qMin(range_a_, range_b_), hi = qMax(range_a_, range_b_);
    ask("timeControl", QJsonObject{{"edit", true}, {"rangeArray", lo != hi ? QJsonArray{lo, hi} : QJsonArray{}}});
    update();
}

// ---------------------------------------------------------------------------------------------------------------------
// Sound strip (soundControl)

SoundStrip::SoundStrip(QWidget* parent) : QWidget(parent) {
    setMinimumHeight(24);
    setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    connect(Host::get(), &Host::sceneChanged, this, qOverload<>(&QWidget::update));
}

std::pair<double, double> SoundStrip::span() const {
    if (range_set) return {min_time, std::max(min_time + 1, max_time)};
    auto q = [](const char* flag) { return ask("playbackOptions", QJsonObject{{"query", true}, {"queried", QJsonArray{flag}}}).toDouble(); };
    double a = q("minTime"), b = q("maxTime");
    return {a, std::max(a + 1, b)};
}

double SoundStrip::frame_at(int x) const {
    auto [a, b] = span();
    return a + double(x - 4) / std::max(1, width() - 8) * (b - a);
}

void SoundStrip::paintEvent(QPaintEvent*) {
    QPainter p(this);
    p.fillRect(rect(), palette().color(QPalette::Window).darker(130));
    auto [a, b] = span();
    const double w = width() - 8;
    if (shown && !sound.isEmpty()) {
        QJsonArray peaks = ask("aztekSoundPeaks", QJsonObject{{"start", a}, {"end", b}, {"count", int(std::max(1.0, w))}, {"sound", sound}}).toArray();
        draw_waveform(p, peaks, QRectF(4, 2, w, height() - 4), waveform, QColor(90, 150, 125));
    }
    double t = state()["time"].toDouble(a);
    if (t >= a && t <= b) {
        double x = 4 + (t - a) / (b - a) * w;
        p.fillRect(QRectF(x - 1, 0, 2, height()), QColor(210, 210, 210, 160));
    }
}

void SoundStrip::mousePressEvent(QMouseEvent* e) {
    emit pressed(frame_at(int(e->position().x())));
}

void SoundStrip::mouseMoveEvent(QMouseEvent* e) {
    if (e->buttons()) emit dragged(frame_at(int(e->position().x())));
}

void SoundStrip::mouseReleaseEvent(QMouseEvent* e) {
    emit released(frame_at(int(e->position().x())));
}

// ---------------------------------------------------------------------------------------------------------------------
// Range slider

RangeSlider::RangeSlider(QWidget* parent) : QWidget(parent) {
    setMinimumHeight(18);
    setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
}

void RangeSlider::set(double ast, double min, double max, double aet) {
    if (ast == ast_ && min == min_ && max == max_ && aet == aet_) return;
    ast_ = ast, min_ = min, max_ = max, aet_ = qMax(ast + 1, aet);
    update();
}

double RangeSlider::x_of(double f) const {
    return 4 + (f - ast_) / (aet_ - ast_) * (width() - 8);
}

double RangeSlider::frame_at(double x) const {
    return ast_ + (x - 4) / qMax(1, width() - 8) * (aet_ - ast_);
}

void RangeSlider::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const auto colors = QApplication::palette();
    p.fillRect(rect(), colors.color(QPalette::Base));
    QRectF bar(x_of(min_), 2, qMax(8.0, x_of(max_) - x_of(min_)), height() - 4);
    p.setRenderHint(QPainter::Antialiasing);
    p.setPen(colors.color(QPalette::Mid));
    p.setBrush(colors.color(QPalette::Shadow));
    p.drawRoundedRect(bar, 3, 3);
    p.setPen(colors.color(QPalette::ToolTipText));
    QFont f = font();
    f.setPointSizeF(qMax(6.5, f.pointSizeF() - 1));
    p.setFont(f);
    p.drawText(bar.adjusted(4, 0, -4, 0), Qt::AlignVCenter | Qt::AlignLeft, QString::number(min_));
    p.drawText(bar.adjusted(4, 0, -4, 0), Qt::AlignVCenter | Qt::AlignRight, QString::number(max_));
}

void RangeSlider::mousePressEvent(QMouseEvent* e) {
    double x = e->position().x();
    double a = x_of(min_), b = x_of(max_);
    grab_ = std::abs(x - a) < 8 ? 0 : std::abs(x - b) < 8 ? 1 : (x > a && x < b ? 2 : -1);
    grab_at_ = frame_at(x);
    grab_min_ = min_, grab_max_ = max_;
}

void RangeSlider::mouseMoveEvent(QMouseEvent* e) {
    if (grab_ < 0) return;
    double d = std::round(frame_at(e->position().x()) - grab_at_);
    double mn = min_, mx = max_;
    if (grab_ == 0) mn = qMin(grab_min_ + d, max_ - 1);
    else if (grab_ == 1) mx = qMax(grab_max_ + d, min_ + 1);
    else {
        d = qBound(ast_ - grab_min_, d, aet_ - grab_max_);
        mn = grab_min_ + d, mx = grab_max_ + d;
    }
    mn = qMax(ast_, mn), mx = qMin(aet_, mx);
    if (mn != min_ || mx != max_) {
        min_ = mn, max_ = mx;
        update();
        emit rangeChanged(min_, max_);
    }
}

void RangeSlider::mouseReleaseEvent(QMouseEvent*) {
    grab_ = -1;
}

// ---------------------------------------------------------------------------------------------------------------------
// Command line

CommandLine::CommandLine(QWidget* parent) : QWidget(parent) {
    auto* h = new QHBoxLayout(this);
    h->setContentsMargins(2, 1, 2, 1);
    h->setSpacing(2);
    lang_ = new QToolButton(this);
    lang_->setText("MEL");
    lang_->setObjectName("cmdLang");
    lang_->setToolTip("Command language: click to switch between MEL and Python");
    connect(lang_, &QToolButton::clicked, this, [this] {
        lang_->setText(lang_->text() == "MEL" ? "Python" : "MEL");
        pos_ = histories_[lang_->text()].size();
    });
    input_ = new QLineEdit(this);
    input_->setObjectName("cmdInput");
    input_->installEventFilter(this);
    result_ = new QLineEdit(this);
    result_->setReadOnly(true);
    result_->setObjectName("cmdResult");
    auto* se = new QToolButton(this);
    se->setIcon(icon("script", 18));
    se->setToolTip("Script Editor");
    connect(se, &QToolButton::clicked, this, &CommandLine::openScriptEditor);
    h->addWidget(lang_);
    h->addWidget(input_, 3);
    h->addWidget(result_, 2);
    h->addWidget(se);
    connect(input_, &QLineEdit::returnPressed, this, [this] {
        QString src = input_->text().trimmed();
        if (src.isEmpty()) return;
        QStringList& hist = histories_[lang_->text()];
        hist.removeAll(src);
        hist.append(src);
        pos_ = hist.size();
        input_->clear();
        if (lang_->text() == "Python")
            python(src);
        else
            mel(src);
    });
}

void CommandLine::show_result(const QString& text, bool error) {
    result_->setText(text);
    result_->setProperty("error", error);
    result_->style()->unpolish(result_);
    result_->style()->polish(result_);
}

bool CommandLine::eventFilter(QObject* o, QEvent* e) {
    if (o == input_ && e->type() == QEvent::KeyPress) {
        auto* k = static_cast<QKeyEvent*>(e);
        const QStringList& hist = histories_[lang_->text()];
        if (k->key() == Qt::Key_Escape) {
            input_->clearFocus();
            return true;
        }
        if (k->key() == Qt::Key_Up && !hist.isEmpty()) {
            pos_ = qBound(0, pos_ - 1, int(hist.size()) - 1);
            input_->setText(hist[pos_]);
            return true;
        }
        if (k->key() == Qt::Key_Down && !hist.isEmpty()) {
            pos_ = qMin(int(hist.size()), pos_ + 1);
            input_->setText(pos_ < hist.size() ? hist[pos_] : QString());
            return true;
        }
    }
    return QWidget::eventFilter(o, e);
}

} // namespace az
