#include "widgets.h"
#include "aztek.h"
#include "uvoptions.h"
#include <algorithm>
#include <QHelpEvent>
#include <QToolTip>
#include "host.h"
#include "icons.h"
#include "themes.h"

#include <QApplication>
#include <QButtonGroup>
#include <QFrame>
#include <QRadioButton>
#include <QCheckBox>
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
#include <QPainterPath>
#include <QPushButton>
#include <QSet>
#include <QSettings>
#include <QSpinBox>
#include <QStackedWidget>
#include <QToolButton>
#include <QVBoxLayout>
#include <QValidator>
#include <QWheelEvent>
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
// Create Character Set options

void show_create_character_set_options(QWidget* parent) {
    static QPointer<QDialog> open;
    if (open) {
        open->raise();
        open->activateWindow();
        return;
    }
    auto opt_int = [](const char* name, int fallback) {
        if (!mel(QString("optionVar -exists %1;").arg(name)).toBool()) return fallback;
        const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{name}}, {"query", true}});
        return v.isDouble() ? int(v.toDouble()) : v.isBool() ? int(v.toBool()) : fallback;
    };
    auto opt_string = [](const char* name, const QString& fallback) {
        if (!mel(QString("optionVar -exists %1;").arg(name)).toBool()) return fallback;
        const QJsonValue v = ask("optionVar", QJsonObject{{"args", QJsonArray{name}}, {"query", true}});
        return v.isString() ? v.toString() : fallback;
    };
    auto* d = new QDialog(parent);
    open = d;
    d->setAttribute(Qt::WA_DeleteOnClose);
    d->setObjectName("createCharacterSetOptions");
    d->setWindowTitle("Create Character Set Options");
    auto* lay = new QVBoxLayout(d);
    auto* form = new QFormLayout();
    form->setLabelAlignment(Qt::AlignRight);
    lay->addLayout(form);
    auto* name = new QLineEdit(opt_string("createCharacterName", "character1"), d);
    name->setObjectName("createCharacterNameField");
    form->addRow("Name:", name);
    auto* hierarchy = new QWidget(d);
    hierarchy->setObjectName("createCharacterHierarchyGrp");
    auto* hl = new QHBoxLayout(hierarchy);
    hl->setContentsMargins(0, 0, 0, 0);
    auto* selected = new QRadioButton("Selected", hierarchy);
    selected->setObjectName("createCharacterHierarchySelected");
    auto* below = new QRadioButton("Below", hierarchy);
    below->setObjectName("createCharacterHierarchyBelow");
    hl->addWidget(selected);
    hl->addWidget(below);
    (opt_int("createCharacterHierarchy", 1) == 2 ? below : selected)->setChecked(true);
    form->addRow("Hierarchy:", hierarchy);
    auto* attributes = new QWidget(d);
    attributes->setObjectName("createCharacterAttributesGrp");
    auto* al = new QVBoxLayout(attributes);
    al->setContentsMargins(0, 0, 0, 0);
    al->setSpacing(2);
    auto* all = new QRadioButton("All keyable", attributes);
    all->setObjectName("createCharacterAttributesAll");
    auto* channel = new QRadioButton("From Channel Box", attributes);
    channel->setObjectName("createCharacterAttributesChannelBox");
    auto* except = new QRadioButton("All keyable except", attributes);
    except->setObjectName("createCharacterAttributesExcept");
    al->addWidget(all);
    al->addWidget(channel);
    al->addWidget(except);
    const int attr_mode = opt_int("createCharacterAttributes", 1);
    (attr_mode == 2 ? channel : attr_mode == 3 ? except : all)->setChecked(true);
    form->addRow("Attributes:", attributes);
    auto* exclude = new QWidget(d);
    exclude->setObjectName("createCharacterExclude");
    auto* el = new QHBoxLayout(exclude);
    el->setContentsMargins(0, 0, 0, 0);
    auto* ex_t = new QCheckBox("Translate", exclude);
    auto* ex_r = new QCheckBox("Rotate", exclude);
    auto* ex_s = new QCheckBox("Scale", exclude);
    auto* ex_v = new QCheckBox("Visibility", exclude);
    auto* ex_d = new QCheckBox("Dynamic", exclude);
    ex_t->setObjectName("createCharacterExcludeTranslate");
    ex_r->setObjectName("createCharacterExcludeRotate");
    ex_s->setObjectName("createCharacterExcludeScale");
    ex_v->setObjectName("createCharacterExcludeVisibility");
    ex_d->setObjectName("createCharacterExcludeDynamic");
    ex_t->setChecked(opt_int("createCharacterExcludeTranslate", 0) != 0);
    ex_r->setChecked(opt_int("createCharacterExcludeRotate", 0) != 0);
    ex_s->setChecked(opt_int("createCharacterExcludeScale", 0) != 0);
    ex_v->setChecked(opt_int("createCharacterExcludeVisibility", 1) != 0);
    ex_d->setChecked(opt_int("createCharacterExcludeDynamic", 0) != 0);
    for (QCheckBox* c : {ex_t, ex_r, ex_s, ex_v, ex_d}) el->addWidget(c);
    form->addRow("", exclude);
    auto sync_exclude = [=] {
        const bool enabled = except->isChecked();
        exclude->setEnabled(enabled);
    };
    sync_exclude();
    for (QRadioButton* rb : {all, channel, except}) QObject::connect(rb, &QRadioButton::toggled, d, sync_exclude);
    auto* buttons = new QDialogButtonBox(d);
    auto* create = buttons->addButton("Create Character Set", QDialogButtonBox::AcceptRole);
    auto* save = buttons->addButton("Save Settings", QDialogButtonBox::ApplyRole);
    auto* reset = buttons->addButton("Reset", QDialogButtonBox::ResetRole);
    buttons->addButton("Close", QDialogButtonBox::RejectRole);
    lay->addWidget(buttons);
    auto store = [=](bool factory_defaults) {
        const QString n = factory_defaults ? QString("character1") : (name->text().trimmed().isEmpty() ? QString("character1") : name->text().trimmed());
        const int hier = factory_defaults ? 1 : (below->isChecked() ? 2 : 1);
        const int attrs = factory_defaults ? 1 : (channel->isChecked() ? 2 : except->isChecked() ? 3 : 1);
        const int et = factory_defaults ? 0 : int(ex_t->isChecked());
        const int er = factory_defaults ? 0 : int(ex_r->isChecked());
        const int es = factory_defaults ? 0 : int(ex_s->isChecked());
        const int ev = factory_defaults ? 1 : int(ex_v->isChecked());
        const int ed = factory_defaults ? 0 : int(ex_d->isChecked());
        if (factory_defaults) {
            name->setText(n);
            selected->setChecked(true);
            all->setChecked(true);
            ex_t->setChecked(false);
            ex_r->setChecked(false);
            ex_s->setChecked(false);
            ex_v->setChecked(true);
            ex_d->setChecked(false);
            sync_exclude();
        }
        exec_quiet("optionVar", QJsonObject{{"stringValue", QJsonArray{"createCharacterName", n}}});
        for (auto [key, val] : {std::pair{"createCharacterHierarchy", hier}, {"createCharacterAttributes", attrs},
                                {"createCharacterExcludeTranslate", et}, {"createCharacterExcludeRotate", er},
                                {"createCharacterExcludeScale", es}, {"createCharacterExcludeVisibility", ev},
                                {"createCharacterExcludeDynamic", ed}})
            exec_quiet("optionVar", QJsonObject{{"intValue", QJsonArray{key, val}}});
    };
    // Make sure the defaults script sees the same optionVars before first use.
    exec_quiet("optionVar", QJsonObject{{"init", false}, {"category", "Animation.Key.Create Character Set"}});
    QObject::connect(create, &QPushButton::clicked, d, [=] {
        store(false);
        mel("performCreateCharacter 0;");
        d->close();
    });
    QObject::connect(save, &QPushButton::clicked, d, [=] {
        store(false);
        d->close();
    });
    QObject::connect(reset, &QPushButton::clicked, d, [=] { store(true); });
    QObject::connect(buttons, &QDialogButtonBox::rejected, d, &QDialog::close);
    d->resize(380, d->sizeHint().height());
    d->show();
    d->raise();
    d->activateWindow();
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

namespace {

// A theme colour by token, falling back to the palette role for a theme that does not name that part. Painted controls
// read this on every repaint so a runtime theme switch takes effect without rebuilding any widget.
QColor token(const char* key, const QPalette& pal, QPalette::ColorRole role, QPalette::ColorGroup group = QPalette::Active) {
    const QColor c = az::theme_color(QString::fromLatin1(key));
    return c.isValid() ? c : pal.color(group, role);
}

// Timecode counts whole frames at the nominal rate: fractional rates such as 29.97 and 23.976 show and parse at 30
// and 24, and both directions share this rate so a displayed timecode round-trips to the same frame.
int nominal_rate(double fps) {
    if (!std::isfinite(fps) || fps < 1.0) return 1;
    return qMax(1, int(std::llround(fps)));
}

// How many digits a timecode frame field takes: enough for the highest frame, nominal_rate - 1, and at least two
// (24 fps has frames 00-23, 120 fps has 000-119).
int timecode_frame_digits(double fps) {
    return qMax(2, QString::number(qMax(0, nominal_rate(fps) - 1)).size());
}

QValidator::State validate_timecode(const QString& input, double fps) {
    QString s = input.trimmed();
    if (s.startsWith('-')) s.remove(0, 1);
    if (s.isEmpty()) return QValidator::Intermediate;
    for (QChar ch : s)
        if (!ch.isDigit() && ch != ':') return QValidator::Invalid;
    const QStringList parts = s.split(':');
    if (parts.size() > 4) return QValidator::Invalid;
    const int frame_digits = timecode_frame_digits(fps);
    for (int i = 0; i < parts.size(); ++i) {
        const int max_digits = i == 0 ? 4 : i == 3 ? frame_digits : 2;
        if (parts[i].isEmpty() || parts[i].size() > max_digits) return QValidator::Intermediate;
    }
    return parts.size() == 4 ? QValidator::Acceptable : QValidator::Intermediate;
}

QString frame_label(double frame, bool timecode, double fps) {
    if (!timecode) return QString::number(qRound(frame));
    const bool neg = frame < 0;
    qint64 total = qint64(std::llround(std::abs(frame)));
    const qint64 rate = nominal_rate(fps);
    const qint64 ff = total % rate;
    total /= rate;
    const qint64 ss = total % 60;
    total /= 60;
    const qint64 mm = total % 60;
    const qint64 hh = total / 60;
    return QString("%1%2:%3:%4:%5")
        .arg(neg ? "-" : "")
        .arg(hh, 2, 10, QLatin1Char('0'))
        .arg(mm, 2, 10, QLatin1Char('0'))
        .arg(ss, 2, 10, QLatin1Char('0'))
        .arg(ff, 2, 10, QLatin1Char('0'));
}

} // namespace

TimeField::TimeField(QWidget* parent) : QSpinBox(parent) {
    setRange(-100000, 100000);
    setCorrectionMode(QAbstractSpinBox::CorrectToNearestValue);
    setFixedHeight(20);
    resize_for_mode();
}

void TimeField::set_base_width(int w) {
    base_width_ = qMax(10, w);
    resize_for_mode();
}

void TimeField::resize_for_mode() {
    int w = base_width_;
    if (timecode_) w = qMax(w, fontMetrics().horizontalAdvance(QStringLiteral("-00:00:00:00")) + 22);
    setFixedWidth(w);
}

void TimeField::set_timecode(bool on, double fps) {
    const double rate = qMax(1.0, fps);
    if (timecode_ == on && qFuzzyCompare(fps_, rate)) return;
    timecode_ = on;
    fps_ = rate;
    resize_for_mode();
    if (lineEdit()) lineEdit()->setText(textFromValue(value()));
    updateGeometry();
    update();
}

void TimeField::changeEvent(QEvent* e) {
    QSpinBox::changeEvent(e);
    if (e->type() == QEvent::FontChange) resize_for_mode();
}

QString TimeField::textFromValue(int value) const {
    return frame_label(value, timecode_, fps_);
}

int TimeField::valueFromText(const QString& text) const {
    if (!timecode_ || !text.contains(':')) return QSpinBox::valueFromText(text);
    QString body = text.trimmed();
    const bool neg = body.startsWith('-');
    if (neg) body.remove(0, 1);
    const QStringList parts = body.split(':');
    if (parts.size() != 4) return value();
    const int rate = nominal_rate(fps_);
    const int ff = parts[3].toInt();
    const int ss = parts[2].toInt() + ff / rate;
    const int mm = parts[1].toInt() + ss / 60;
    const int hh = parts[0].toInt() + mm / 60;
    const int total = ((hh * 60 + (mm % 60)) * 60 + (ss % 60)) * rate + (ff % rate);
    return neg ? -total : total;
}

QValidator::State TimeField::validate(QString& input, int& pos) const {
    if (!timecode_) return QSpinBox::validate(input, pos);
    return validate_timecode(input, fps_);
}

TimeSlider::TimeSlider(QWidget* parent) : QWidget(parent) {
    // The reference's ruler is compact: the numbered label row and tick band share one 34 px row.
    setFixedHeight(34);
    setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    setObjectName("timeSlider");
    setMouseTracking(true);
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
    if (!enabled_) cancel_drag();
    const QString show = ask("timeControl", QJsonObject{{"query", true}, {"queried", QJsonArray{"showKeys"}}}).toString();
    if (!show.isEmpty()) set_show_keys(show);
    setToolTip(st["annotation"].toString());
    setVisible(st["visible"].toBool(true) && st["manage"].toBool(true));
    update();
}

void TimeSlider::set_show_keys(const QString& mode) {
    if (show_keys_ == mode) return;
    show_keys_ = mode;
    ticks_shown_ = mode != "none";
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

void TimeSlider::set_time(double t, bool clamp_to_view) {
    t = clamp_to_view ? qBound(view_start_, snap_ ? std::round(t) : t, view_end_)
                      : qBound(start_, snap_ ? std::round(t) : t, end_);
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
    if (!zoomed_) {
        view_start_ = start_;
        view_end_ = end_;
    }
    update();
}

void TimeSlider::reset_view() {
    zoomed_ = false;
    view_start_ = start_;
    view_end_ = end_;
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

std::pair<double, double> TimeSlider::selection_bounds() const {
    if (range_a_ == range_b_) return {0.0, 0.0};
    return {qMin(range_a_, range_b_), qMax(range_a_, range_b_)};
}

static QString slider_frame_text(double v) {
    const double r = std::round(v);
    if (std::abs(v - r) < 1e-6) return QString::number(qint64(r));
    QString s = QString::number(v, 'f', 2);
    while (s.contains('.') && s.endsWith('0')) s.chop(1);
    if (s.endsWith('.')) s.chop(1);
    return s;
}

static QString slider_time_text(double v) {
    if (std::abs(v - std::round(v)) < 1e-6) return QString::number(qint64(std::llround(v)));
    return QString::number(v, 'g', 12);
}

QString TimeSlider::selectionLabel() const {
    if (!has_selection()) return QString();
    const auto [lo, hi] = selection_bounds();
    return slider_frame_text(lo) + QStringLiteral(" — ") + slider_frame_text(hi - 1.0);
}

void TimeSlider::notify_selection_range() {
    if (has_selection()) {
        const auto [lo, hi] = selection_bounds();
        ask("timeControl", QJsonObject{{"edit", true}, {"rangeArray", QJsonArray{lo, hi}}});
    } else {
        ask("timeControl", QJsonObject{{"edit", true}, {"rangeArray", QJsonArray{}}});
    }
}

void TimeSlider::clear_selection() {
    range_a_ = range_b_ = 0;
    selecting_ = false;
    drag_ = Drag::None;
    hover_part_ = 0;
    update();
    notify_selection_range();
}

double TimeSlider::snapped_frame(int x) const {
    const double fr = frame_at(x);
    return snap_ ? std::round(fr) : fr;
}

int TimeSlider::hit_part(double x) const {
    if (!has_selection()) return 0;
    const auto [lo, hi] = selection_bounds();
    const double a = x_of(lo), b = x_of(hi);
    if (b - a >= 44.0) {
        if (x >= a - 4.0 && x <= a + 19.0) return 1;
        if (x >= b - 19.0 && x <= b + 4.0) return 3;
        if (x > a && x < b) return 2;
        return 0;
    }
    // Narrow selections show only the edge handles; split at the middle so the right handle always reaches the right
    // edge rather than being swallowed by the left handle's zone.
    const double mid = (a + b) * 0.5;
    if (x >= a - 4.0 && x <= mid) return 1;
    if (x > mid && x <= b + 4.0) return 3;
    return 0;
}

void TimeSlider::refresh_keys() {
    QJsonArray args;
    for (const QJsonValue& v : ask("timeControl", QJsonObject{{"query", true}, {"queried", QJsonArray{"animCurveNames"}}}).toArray()) args.append(v);
    QVector<double> kt, bd;
    if (!args.isEmpty()) {
        QJsonObject tc{{"query", true}, {"queried", QJsonArray{"timeChange"}}, {"args", args}};
        for (const QJsonValue& kv : ask("keyframe", tc).toArray()) kt.append(kv.toDouble());
        if (!kt.isEmpty()) {
            QJsonObject bdc{{"query", true}, {"queried", QJsonArray{"breakdown"}}, {"args", args}};
            for (const QJsonValue& kv : ask("keyframe", bdc).toArray()) bd.append(kv.toDouble());
        }
    }
    auto tidy = [](QVector<double>& v) {
        std::sort(v.begin(), v.end());
        QVector<double> out;
        for (double t : v)
            if (out.isEmpty() || std::abs(out.last() - t) > 1e-6) out.append(t);
        v = out;
    };
    tidy(kt);
    tidy(bd);
    keys_ = kt;
    breakdowns_ = bd;
    update();
}

bool TimeSlider::run_preview(const QString& name, const QJsonObject& call) {
    const quint64 before = aztek_newest_undo_id();
    const QJsonValue r = exec_quiet(name, call);
    return !r.isUndefined() && aztek_newest_undo_id() != before;
}

void TimeSlider::rollback_preview() {
    if (preview_applied_) {
        aztek_retract();
        preview_applied_ = false;
        refresh_keys();
    }
}

QJsonObject TimeSlider::key_call(const char* cmd, double lo, double hi) {
    QJsonObject call{{"time", QString("%1:%2").arg(slider_time_text(lo), slider_time_text(hi))}, {"includeUpperBound", false}};
    QJsonArray args;
    for (const QJsonValue& v : ask("timeControl", QJsonObject{{"query", true}, {"queried", QJsonArray{"animCurveNames"}}}).toArray()) args.append(v);
    if (!args.isEmpty()) call["args"] = args;
    Q_UNUSED(cmd);
    return call;
}

// The bookmark under x, along the slider's top band; part: 1 near its start, 2 near its end, 0 in between.
int TimeSlider::bookmark_at(double x, int* part) const {
    const double w = width(), span = view_end_ - view_start_;
    for (int i = bookmarks_.size() - 1; i >= 0; --i) {
        const Bookmark& b = bookmarks_[i];
        const double a = (b.start - view_start_) / span * w, z = (b.stop + 1 - view_start_) / span * w;
        if (x >= a - 3 && x <= z + 3) {
            if (part) *part = std::abs(x - a) <= 4 ? 1 : std::abs(x - z) <= 4 ? 2 : 0;
            return i;
        }
    }
    return -1;
}

bool TimeSlider::event(QEvent* e) {
    if (e->type() == QEvent::ToolTip && enabled_) {
        auto* h = static_cast<QHelpEvent*>(e);
        if (h->pos().y() <= 8 && bookmarks_shown) {
            const int i = bookmark_at(h->pos().x(), nullptr);
            if (i >= 0) {
                const Bookmark& b = bookmarks_[i];
                QToolTip::showText(h->globalPos(), QString("%1\n%2 - %3").arg(b.name.isEmpty() ? b.node : b.name).arg(b.start).arg(b.stop), this);
                return true;
            }
        }
        if (h->pos().y() > 8 && h->pos().x() >= 0 && h->pos().x() <= width()) {
            const int fr = int(std::round(frame_at(h->pos().x())));
            QToolTip::showText(h->globalPos(), tr("Frame %1").arg(frame_label(fr, timecode_, fps_)), this);
            return true;
        }
        QToolTip::hideText();
        e->ignore();
        return true;
    }
    return QWidget::event(e);
}

QString TimeSlider::range_text() const {
    double a = qMin(range_a_, range_b_), b = qMax(range_a_, range_b_);
    return QString("%1:%2").arg(slider_time_text(a), slider_time_text(b));
}

double TimeSlider::frame_at(int x) const {
    return view_start_ + double(x) / qMax(1, width()) * (view_end_ - view_start_);
}

double TimeSlider::x_of(double frame) const {
    return (frame - view_start_) / (view_end_ - view_start_) * width();
}

void TimeSlider::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const auto colors = QApplication::palette();
    const bool classic = az::classic_theme();
    const QColor well = bg_color_.isValid() ? bg_color_ : token("base", colors, QPalette::Base);
    const QColor border = token("border", colors, QPalette::Shadow);
    const QColor dim_col = token("dim", colors, QPalette::Mid);
    const QColor box_col = token("alt", colors, QPalette::AlternateBase);
    const QColor bright_col = token("bright", colors, QPalette::BrightText);
    const QColor wave_col = classic ? QColor(90, 150, 125) : token("hi", colors, QPalette::Highlight);
    // Key ticks keep fixed colours in every theme: red for keys, light green for breakdowns.
    const QColor key_col(204, 40, 40);
    const QColor breakdown_col(170, 198, 122);
    p.fillRect(rect(), enabled_ ? well : token("window", colors, QPalette::Window));
    p.setPen(border);
    p.drawLine(QPointF(0, height() - 0.5), QPointF(width(), height() - 0.5));
    const double w = width();
    const double span = view_end_ - view_start_;
    const int bm_h = 6;
    const int tick_bottom = height() - 1;
    const bool show_keys = ticks_shown_ && show_keys_ != "none";

    // The sound timeControl shows: its waveform behind the ticks, a column per pixel, the part -waveform asks for.
    {
        QJsonArray peaks = ask("aztekSoundPeaks", QJsonObject{{"start", view_start_}, {"end", view_end_}, {"count", int(std::max(1.0, w))}}).toArray();
        QColor wc = wave_col;
        if (!enabled_) wc = token("disabled", colors, QPalette::Text, QPalette::Disabled);
        else wc.setAlpha(170);
        draw_waveform(p, peaks, QRectF(0, 14, w, height() - 15), waveform_, wc);
    }
    // Bookmarks: a band of each one's colour along the top, its frames lightly tinted below.
    if (bookmarks_shown)
        for (int i = 0; i < bookmarks_.size(); ++i) {
            const Bookmark& b = bookmarks_[i];
            const double by = i == bm_drag_ ? bm_by_ : 0.0;
            const double s0 = b.start + (bm_part_ != 2 || i != bm_drag_ ? by : 0), s1 = b.stop + (bm_part_ != 1 || i != bm_drag_ ? by : 0);
            const double a = x_of(s0), z = x_of(s1 + 1);
            if (z < 0 || a > width()) continue;
            const int g = qGray(b.color.rgb());
            QColor c = enabled_ ? b.color : QColor(g, g, g);
            p.fillRect(QRectF(a, 0, z - a, bm_h), c);
            c.setAlpha(35);
            p.fillRect(QRectF(a, bm_h, z - a, height() - bm_h), c);
        }
    // Ruler labels and major ticks: -tickSpan sets the spacing of the numbered major ticks.
    const double min_px = timecode_ ? 64.0 : 20.0;
    double step = 1;
    for (int s : {1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000,
                  100000, 200000, 500000, 1000000, 2000000, 5000000, 10000000, 50000000})
        if (w / (span / s) >= min_px) {
            step = s;
            break;
        }
    if (w * step / span < min_px) step = std::max(step, std::ceil(span * min_px / qMax(1.0, w)));
    double step_d = step;
    if (tick_span_ > 1) step_d = std::min(1e9, double(tick_span_) * std::max(1.0, std::ceil(step_d / double(tick_span_))));
    QFont f = font();
    f.setPointSizeF(qMax(6.0, f.pointSizeF() - 2));
    p.setFont(f);
    const QFontMetrics fm = p.fontMetrics();
    const QString cur_label = frame_label(time_, timecode_, fps_);
    const double current = x_of(time_);
    const bool visible = time_ >= view_start_ && time_ <= view_end_;
    const QColor tick_col = enabled_ ? dim_col : token("disabled", colors, QPalette::Text, QPalette::Disabled);
    // The playhead is a lighter shaded column over the current frame; labels and ticks stay legible over it.
    const double box_w = qBound(9.0, w / qMax(1.0, span), 16.0);
    double box_left = current - box_w * 0.5;
    if (visible) {
        QColor box = cur_color_.isValid() ? cur_color_ : box_col;
        if (!enabled_) box = token("disabled", colors, QPalette::Text, QPalette::Disabled);
        else if (!cur_color_.isValid() && box == well) box = well.lighter(125);
        box_left = qBound(0.0, box_left, std::max(0.0, w - box_w));
        p.fillRect(QRectF(box_left, 0, box_w, height()), box);
    }
    // The selected time range: a translucent blue overlay spanning the whole Time Slider height, with darker
    // blue edges, as in the reference. It sits over the playhead and waveform; labels and ticks draw on top.
    const bool has_sel = range_a_ != range_b_;
    double sel_lo = 0, sel_hi = 0;
    if (has_sel) {
        sel_lo = qMin(range_a_, range_b_);
        sel_hi = qMax(range_a_, range_b_);
        const double a = x_of(sel_lo), b = x_of(sel_hi);
        QColor fill = classic ? QColor(51, 94, 118, 170) : token("hi", colors, QPalette::Highlight);
        if (!classic) fill.setAlpha(105);
        if (!enabled_) fill.setAlpha(45);
        p.fillRect(QRectF(a, 0, b - a, height()), fill);
        QColor edge = classic ? QColor(22, 60, 84, 235) : token("border", colors, QPalette::Shadow);
        edge.setAlpha(enabled_ ? 235 : 90);
        p.setPen(QPen(edge, 1.4));
        p.drawLine(QPointF(a + 0.5, 0), QPointF(a + 0.5, height()));
        p.drawLine(QPointF(b - 0.5, 0), QPointF(b - 0.5, height()));
    }
    const int label_baseline = fm.ascent() + 1;
    const int tick_top = qMin(height() - 4, fm.height() + 1);
    const QColor sel_text = classic ? QColor(164, 191, 207) : token("bright", colors, QPalette::BrightText);
    for (double m = std::ceil(view_start_ / step_d) * step_d; m <= view_end_; m += step_d) {
        const double x = x_of(m);
        const bool inside = has_sel && m >= sel_lo - 1e-6 && m < sel_hi - 1e-6;
        p.setPen(inside ? sel_text : tick_col);
        p.drawLine(QPointF(x, tick_top), QPointF(x, tick_bottom));
        p.setPen(fg_color_.isValid() ? fg_color_ : (inside ? sel_text : tick_col));
        p.drawText(QPointF(x + 3, label_baseline), frame_label(m, timecode_, fps_));
    }
    // Key ticks span the whole Time Slider height: red for keys, light green for breakdowns, white inside the
    // selection, and dashed when the key's time is fractional.
    const auto is_breakdown = [&](double t) {
        for (double b : breakdowns_)
            if (std::abs(b - t) < 1e-6) return true;
        return false;
    };
    const QColor sel_key = classic ? QColor(238, 252, 255) : token("bright", colors, QPalette::BrightText);
    if (show_keys && enabled_)
        for (double k : keys_) {
            if (k < view_start_ || k > view_end_) continue;
            const double kx = x_of(k);
            const bool sel = has_sel && k >= sel_lo - 1e-6 && k < sel_hi - 1e-6;
            const bool fractional = std::abs(k - std::round(k)) > 1e-6;
            const QColor col = sel ? sel_key : (is_breakdown(k) ? breakdown_col : key_col);
            if (fractional) {
                const double pw = std::max(1.0, double(tick_width_));
                QPen pen(col);
                pen.setWidthF(pw);
                pen.setCapStyle(Qt::FlatCap);
                pen.setDashPattern(QVector<qreal>{4.0 / pw, 2.0 / pw});
                p.setPen(pen);
                p.drawLine(QPointF(kx, 0), QPointF(kx, height() - 1));
            } else {
                const double kw = std::max(1, tick_width_);
                p.fillRect(QRectF(kx - kw * 0.5, 0, kw, height()), col);
            }
        }
    // The current frame number sits in the lower row inside the shaded column, clear of the ruler labels above.
    if (visible) {
        p.setPen(fg_color_.isValid() ? fg_color_ : (enabled_ ? bright_col : token("disabled", colors, QPalette::Text, QPalette::Disabled)));
        const double tw = fm.horizontalAdvance(cur_label);
        double tx = box_left + (box_w - tw) * 0.5;
        tx = qBound(2.0, tx, std::max(2.0, w - tw - 2.0));
        const double ty = height() - fm.descent() - 3;
        p.drawText(QPointF(tx, ty), cur_label);
    }
    // Handles and frame-value badges for the selected range.
    if (has_sel && enabled_) {
        const double a = x_of(sel_lo), b = x_of(sel_hi);
        const double cy = 19.5;
        const bool wide = b - a >= 44.0;
        const double left_cx = wide ? qBound(a + 4.0, a + 8.0, b - 4.0) : a + qMin(4.0, (b - a) * 0.25);
        const double right_cx = wide ? qBound(a + 4.0, b - 8.0, b - 4.0) : b - qMin(4.0, (b - a) * 0.25);
        const double mid_cx = a + (b - a) * 0.5;
        auto draw_handle = [&](double cx, int kind) {
            // kind: 1 left chevron, 2 both chevrons (move), 3 right chevron.
            p.setPen(Qt::NoPen);
            p.setBrush(QColor(18, 54, 78, 105));
            p.drawEllipse(QPointF(cx, cy), 6.8, 6.8);
            QPainterPath path;
            if (kind == 1 || kind == 2) {
                const double ox = kind == 2 ? -2.0 : 0.0;
                path.moveTo(cx + ox + (kind == 2 ? 3.0 : 3.0), cy - 4.0);
                path.lineTo(cx + ox - 2.0, cy);
                path.lineTo(cx + ox + 3.0, cy + 4.0);
            }
            if (kind == 3 || kind == 2) {
                const double ox = kind == 2 ? 2.0 : 0.0;
                path.moveTo(cx + ox - 3.0, cy - 4.0);
                path.lineTo(cx + ox + 2.0, cy);
                path.lineTo(cx + ox - 3.0, cy + 4.0);
            }
            p.setBrush(Qt::NoBrush);
            p.setPen(QPen(QColor(5, 20, 30, 190), 3.2, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
            p.drawPath(path);
            p.setPen(QPen(QColor(246, 252, 255), 1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
            p.drawPath(path);
        };
        draw_handle(left_cx, 1);
        if (wide) draw_handle(mid_cx, 2);
        draw_handle(right_cx, 3);

        QString left_badge, right_badge, center_badge;
        if (selecting_ || drag_ == Drag::Select) {
            left_badge = slider_frame_text(sel_lo);
            right_badge = slider_frame_text(sel_hi - 1.0);
        } else if (drag_ == Drag::ScaleLeft) {
            left_badge = slider_frame_text(sel_lo);
        } else if (drag_ == Drag::ScaleRight) {
            right_badge = slider_frame_text(sel_hi - 1.0);
        } else if (drag_ == Drag::Move) {
            center_badge = selectionLabel();
        } else if (drag_ == Drag::None) {
            if (hover_part_ == 1) left_badge = slider_frame_text(sel_lo);
            else if (hover_part_ == 3) right_badge = slider_frame_text(sel_hi - 1.0);
            else if (hover_part_ == 2) center_badge = selectionLabel();
        }
        auto draw_badge = [&](double cx, const QString& text) {
            if (text.isEmpty()) return;
            QFont bf = font();
            bf.setPointSizeF(qMax(6.0, font().pointSizeF() - 4.5));
            bf.setBold(true);
            const QFontMetrics bfm(bf);
            const double bh = 15.0;
            const double bw = std::max(22.0, bfm.horizontalAdvance(text) + 10.0);
            const double bx = qBound(0.0, cx - bw * 0.5, std::max(0.0, w - bw));
            const QRectF r(bx, 0.0, bw, bh);
            p.setPen(Qt::NoPen);
            p.setBrush(QColor(0, 0, 0, 90));
            p.drawRoundedRect(r.translated(0.0, 1.0), 2.5, 2.5);
            p.setBrush(QColor(250, 250, 250));
            p.setPen(QPen(QColor(80, 80, 80), 0.8));
            p.drawRoundedRect(r, 2.5, 2.5);
            p.setFont(bf);
            p.setPen(QColor(24, 24, 24));
            p.drawText(r, Qt::AlignCenter, text);
        };
        draw_badge(left_cx, left_badge);
        draw_badge(right_cx, right_badge);
        if (wide) draw_badge(mid_cx, center_badge);
    }
}

void TimeSlider::cancel_drag() {
    const bool had_range_drag = drag_ == Drag::Move || drag_ == Drag::ScaleLeft || drag_ == Drag::ScaleRight ||
                                drag_ == Drag::Select || selecting_;
    if (preview_applied_) rollback_preview();
    if (had_range_drag) {
        const double old_a = range_a_, old_b = range_b_;
        range_a_ = orig_lo_;
        range_b_ = orig_hi_;
        if (range_a_ == range_b_) range_a_ = range_b_ = 0.0;
        if (range_a_ != old_a || range_b_ != old_b) {
            update();
            notify_selection_range();
        }
    }
    panning_ = false;
    bm_drag_ = -1;
    bm_by_ = 0;
    selecting_ = false;
    drag_ = Drag::None;
    drag_delta_ = 0;
    hover_part_ = 0;
    unsetCursor();
}

void TimeSlider::mousePressEvent(QMouseEvent* e) {
    if (!enabled_) return;
    if (e->button() == Qt::RightButton) {
        cancel_drag();
        emit contextMenuAt(e->globalPosition().toPoint());
        return;
    }
    const double raw_fr = frame_at(int(e->position().x()));
    const double fr = snap_ ? std::round(raw_fr) : raw_fr;
    if (e->button() == Qt::MiddleButton) {
        panning_ = true;
        pan_press_x_ = int(e->position().x());
        pan_from_ = frame_at(pan_press_x_);
        pan_start_ = view_start_;
        pan_end_ = view_end_;
        setCursor(Qt::ClosedHandCursor);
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
        if (has_selection()) {
            const auto [lo, hi] = selection_bounds();
            orig_lo_ = lo;
            orig_hi_ = hi;
        } else {
            orig_lo_ = orig_hi_ = 0.0;
        }
        selecting_ = true;
        drag_ = Drag::Select;
        range_a_ = fr;
        range_b_ = fr + 1.0;
        hover_part_ = 0;
        update();
        return;
    }
    const int part = hit_part(e->position().x());
    if (has_selection() && part != 0) {
        const auto [lo, hi] = selection_bounds();
        orig_lo_ = drag_lo_ = lo;
        orig_hi_ = drag_hi_ = hi;
        drag_delta_ = 0;
        press_frame_ = raw_fr;
        preview_applied_ = false;
        if (part == 1) {
            drag_ = Drag::ScaleLeft;
            drag_grab_ = lo - raw_fr;
        } else if (part == 3) {
            drag_ = Drag::ScaleRight;
            drag_grab_ = hi - raw_fr;
        } else {
            drag_ = Drag::Move;
        }
        hover_part_ = part;
        update();
        return;
    }
    range_a_ = range_b_ = 0;
    drag_ = Drag::None;
    hover_part_ = 0;
    set_time(fr);
}

void TimeSlider::mouseMoveEvent(QMouseEvent* e) {
    if (!enabled_) return;
    if (panning_) {
        const double span = pan_end_ - pan_start_;
        const double d = double(int(e->position().x()) - pan_press_x_) / qMax(1, width()) * span;
        if (d != 0) zoomed_ = true;
        view_start_ = pan_start_ - d;
        view_end_ = pan_end_ - d;
        update();
        return;
    }
    if (e->buttons() == Qt::NoButton) {
        const int hp = hit_part(e->position().x());
        if (hp != hover_part_) {
            hover_part_ = hp;
            update();
        }
        return;
    }
    const double raw_fr = frame_at(int(e->position().x()));
    const double fr = snap_ ? std::round(raw_fr) : raw_fr;
    if (bm_drag_ >= 0) {
        bm_by_ = fr - bm_from_;
        update();
        return;
    }
    if (drag_ == Drag::Select || selecting_) {
        if (fr >= range_a_) range_b_ = fr + 1.0;
        else range_b_ = fr;
        if (range_b_ == range_a_) range_b_ = range_a_ + 1.0;
        update();
        return;
    }
    if (drag_ == Drag::Move) {
        double delta = raw_fr - press_frame_;
        if (snap_) delta = std::round(delta);
        if (delta != drag_delta_) {
            rollback_preview();
            drag_delta_ = delta;
            if (delta != 0) {
                QJsonObject call = key_call("keyframe", orig_lo_, orig_hi_);
                call["relative"] = true;
                call["timeChange"] = delta;
                preview_applied_ = run_preview("keyframe", call);
                if (preview_applied_) refresh_keys();
            } else {
                refresh_keys();
            }
            range_a_ = orig_lo_ + delta;
            range_b_ = orig_hi_ + delta;
            update();
        }
        return;
    }
    if (drag_ == Drag::ScaleLeft || drag_ == Drag::ScaleRight) {
        double bound = raw_fr + drag_grab_;
        if (snap_) bound = std::round(bound);
        double nlo = orig_lo_, nhi = orig_hi_;
        if (drag_ == Drag::ScaleLeft) {
            nlo = std::min(bound, orig_hi_ - 1.0);
            if (snap_) nlo = std::round(nlo);
        } else {
            nhi = std::max(bound, orig_lo_ + 1.0);
            if (snap_) nhi = std::round(nhi);
        }
        if (nlo != drag_lo_ || nhi != drag_hi_) {
            rollback_preview();
            drag_lo_ = nlo;
            drag_hi_ = nhi;
            if (nlo != orig_lo_ || nhi != orig_hi_) {
                QJsonObject call = key_call("scaleKey", orig_lo_, orig_hi_);
                call["newStartTime"] = nlo;
                call["newEndTime"] = nhi;
                preview_applied_ = run_preview("scaleKey", call);
                refresh_keys();
            } else {
                refresh_keys();
            }
            range_a_ = nlo;
            range_b_ = nhi;
            update();
        }
        return;
    }
    set_time(fr);
}

void TimeSlider::mouseReleaseEvent(QMouseEvent* e) {
    if (!enabled_) {
        cancel_drag();
        return;
    }
    if (panning_) {
        panning_ = false;
        unsetCursor();
        return;
    }
    if (e->button() != Qt::RightButton && e->button() != Qt::MiddleButton) fire("releaseCommand");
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
    if (drag_ == Drag::Select || selecting_) {
        selecting_ = false;
        drag_ = Drag::None;
        update();
        notify_selection_range();
        return;
    }
    if (drag_ == Drag::Move) {
        const double delta = drag_delta_;
        rollback_preview();
        if (delta != 0) {
            QJsonObject call = key_call("keyframe", orig_lo_, orig_hi_);
            call["relative"] = true;
            call["timeChange"] = delta;
            exec("keyframe", call);
            refresh_keys();
        }
        range_a_ = orig_lo_ + delta;
        range_b_ = orig_hi_ + delta;
        drag_ = Drag::None;
        drag_delta_ = 0;
        update();
        notify_selection_range();
        Host::get()->poke();
        return;
    }
    if (drag_ == Drag::ScaleLeft || drag_ == Drag::ScaleRight) {
        const bool changed = drag_lo_ != orig_lo_ || drag_hi_ != orig_hi_;
        rollback_preview();
        if (changed) {
            QJsonObject call = key_call("scaleKey", orig_lo_, orig_hi_);
            call["newStartTime"] = drag_lo_;
            call["newEndTime"] = drag_hi_;
            exec("scaleKey", call);
        }
        range_a_ = drag_lo_;
        range_b_ = drag_hi_;
        drag_ = Drag::None;
        refresh_keys();
        update();
        notify_selection_range();
        Host::get()->poke();
        return;
    }
    drag_ = Drag::None;
    hover_part_ = hit_part(e->position().x());
    notify_selection_range();
    update();
}

void TimeSlider::mouseDoubleClickEvent(QMouseEvent* e) {
    if (!enabled_) return;
    if (e->button() == Qt::LeftButton) reset_view();
}

void TimeSlider::wheelEvent(QWheelEvent* e) {
    if (!enabled_) return;
    // Vertical scroll zooms about the frame under the cursor; middle-drag pans. Double-click or the menu resets to
    // the playback range.
    const int delta = e->angleDelta().y();
    if (delta == 0) return;
    const double anchor = frame_at(int(e->position().x()));
    const double before = view_end_ - view_start_;
    const double factor = std::pow(1.2, delta / 120.0);
    const double span = qBound(1.0, before * factor, 1000000.0);
    const double ratio = (anchor - view_start_) / before;
    view_start_ = anchor - ratio * span;
    view_end_ = view_start_ + span;
    zoomed_ = true;
    update();
    e->accept();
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

static QString range_frame_text(double v, bool timecode, double fps) {
    return timecode ? frame_label(v, true, fps) : slider_frame_text(v);
}

class RangeEditor : public QDoubleSpinBox {
public:
    explicit RangeEditor(QWidget* parent = nullptr) : QDoubleSpinBox(parent) {
        setButtonSymbols(QAbstractSpinBox::NoButtons);
        setAlignment(Qt::AlignCenter);
        setDecimals(6);
        setRange(-100000.0, 100000.0);
        setKeyboardTracking(false);
        setCorrectionMode(QAbstractSpinBox::CorrectToNearestValue);
    }
    void set_timecode(bool on, double fps) {
        const double rate = qMax(1.0, fps);
        if (timecode_ == on && qFuzzyCompare(fps_, rate)) return;
        timecode_ = on;
        fps_ = rate;
        if (lineEdit()) lineEdit()->setText(textFromValue(value()));
    }
protected:
    QString textFromValue(double value) const override {
        if (!timecode_) {
            if (std::abs(value - std::round(value)) < 1e-9) return QString::number(qint64(std::llround(value)));
            QString s = QString::number(value, 'f', 6);
            while (s.contains('.') && s.endsWith('0')) s.chop(1);
            if (s.endsWith('.')) s.chop(1);
            return s;
        }
        return frame_label(value, true, fps_);
    }
    double valueFromText(const QString& text) const override {
        if (!timecode_ || !text.contains(':')) {
            bool ok = false;
            const double v = text.trimmed().toDouble(&ok);
            return ok ? v : value();
        }
        QString body = text.trimmed();
        const bool neg = body.startsWith('-');
        if (neg) body.remove(0, 1);
        const QStringList parts = body.split(':');
        if (parts.size() != 4) return value();
        const int rate = nominal_rate(fps_);
        const int ff = parts[3].toInt();
        const int ss = parts[2].toInt() + ff / rate;
        const int mm = parts[1].toInt() + ss / 60;
        const int hh = parts[0].toInt() + mm / 60;
        const int total = ((hh * 60 + (mm % 60)) * 60 + (ss % 60)) * rate + (ff % rate);
        return neg ? -total : total;
    }
    QValidator::State validate(QString& input, int& pos) const override {
        Q_UNUSED(pos);
        if (timecode_) return validate_timecode(input, fps_);
        QString s = input.trimmed();
        if (s.isEmpty() || s == "-") return QValidator::Intermediate;
        if (s.startsWith('-')) s.remove(0, 1);
        bool dot = false, digit = false;
        for (QChar ch : s) {
            if (ch.isDigit()) {
                digit = true;
            } else if (ch == '.' && !dot) {
                dot = true;
            } else {
                return QValidator::Invalid;
            }
        }
        if (!digit || s.endsWith('.')) return QValidator::Intermediate;
        return QValidator::Acceptable;
    }
private:
    bool timecode_ = false;
    double fps_ = 24;
};

namespace {
QFont range_label_font(const QFont& base) {
    QFont f = base;
    f.setPointSizeF(qMax(6.5, f.pointSizeF() - 1));
    return f;
}
} // namespace

RangeSlider::RangeSlider(QWidget* parent) : QWidget(parent) {
    setMinimumHeight(29);
    setMinimumWidth(70);
    setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    setObjectName("rangeSlider");
    setMouseTracking(true);
    editor_ = new RangeEditor(this);
    editor_->setObjectName("rangeValueEdit");
    editor_->setFixedHeight(24);
    editor_->hide();
    connect(editor_, &QAbstractSpinBox::editingFinished, this, &RangeSlider::commit_editor);
    editor_->installEventFilter(this);
    if (QLineEdit* edit = editor_->findChild<QLineEdit*>()) edit->installEventFilter(this);
}

void RangeSlider::set(double ast, double min, double max, double aet) {
    if (ast == ast_ && min == min_ && max == max_ && aet == aet_) return;
    ast_ = ast, min_ = min, max_ = max, aet_ = qMax(ast + 1, aet);
    update();
}

void RangeSlider::set_timecode(bool on, double fps) {
    fps = qMax(1.0, fps);
    if (timecode_ == on && qFuzzyCompare(fps_, fps)) return;
    timecode_ = on;
    fps_ = fps;
    if (editor_) editor_->set_timecode(on, fps);
    update();
}

double RangeSlider::x_of(double f) const {
    return (f - ast_) / qMax(1.0, aet_ - ast_) * width();
}

double RangeSlider::frame_at(double x) const {
    return ast_ + x / double(qMax(1, width())) * (aet_ - ast_);
}

int RangeSlider::grab_at_x(double x) const {
    const double a = x_of(min_), b = x_of(max_);
    return std::abs(x - a) < 8 ? 0 : std::abs(x - b) < 8 ? 1 : (x > a && x < b ? 2 : -1);
}

QRectF RangeSlider::label_rect(bool start) const {
    const QFontMetrics fm(range_label_font(font()));
    const double a = qBound(0.0, x_of(min_), double(width()));
    const double b = qBound(0.0, x_of(max_), double(width()));
    const double bar_y = 7.0, bar_h = std::max(1.0, height() - 9.0), gw = 10.0;
    const QString text = range_frame_text(start ? min_ : max_, timecode_, fps_);
    const int tw = fm.horizontalAdvance(text);
    if (b - a >= 48) {
        const double x = start ? a + gw + 4 : b - gw - 4 - tw;
        return QRectF(x, bar_y, tw, bar_h);
    }
    // A narrow bar shows one combined label; the nearer half edits its own end.
    const double mid = (a + b) * 0.5;
    return QRectF(start ? a : mid, bar_y, std::max(1.0, (b - a) * 0.5), bar_h);
}

void RangeSlider::open_editor(bool start) {
    if (!editor_) return;
    if (editing_) commit_editor();
    editing_ = true;
    editing_start_ = start;
    const double val = start ? min_ : max_;
    editor_->set_timecode(timecode_, fps_);
    editor_->setValue(val);
    const QFontMetrics fm(range_label_font(font()));
    const int w = qMax(38, fm.horizontalAdvance(range_frame_text(val, timecode_, fps_)) + 26);
    const double a = qBound(0.0, x_of(min_), double(width()));
    const double b = qBound(0.0, x_of(max_), double(width()));
    const int x = start ? int(a + 12) : int(b - w + 10);
    const int cx = std::clamp(x, 0, std::max(0, width() - w));
    editor_->setFixedSize(w, 24);
    editor_->move(cx, std::max(0, (height() - 24) / 2));
    editor_->show();
    editor_->raise();
    editor_->setFocus(Qt::MouseFocusReason);
    editor_->selectAll();
    if (QLineEdit* edit = editor_->findChild<QLineEdit*>()) edit->selectAll();
    update();
}

void RangeSlider::commit_editor() {
    if (!editing_) return;
    editing_ = false;
    const double value = editor_ ? editor_->value() : (editing_start_ ? min_ : max_);
    if (editor_) editor_->hide();
    double mn = min_, mx = max_;
    if (editing_start_)
        mn = std::clamp(value, ast_, std::max(ast_, mx - 1.0));
    else
        mx = std::clamp(value, mn + 1.0, std::max(mn + 1.0, aet_));
    if (mn != min_ || mx != max_) {
        min_ = mn;
        max_ = mx;
        update();
        emit rangeChanged(min_, max_);
    } else {
        update();
    }
}

void RangeSlider::cancel_editor() {
    if (!editing_) return;
    editing_ = false;
    if (editor_) editor_->hide();
    update();
}

bool RangeSlider::eventFilter(QObject* o, QEvent* e) {
    if (editor_ && (o == editor_ || o == editor_->findChild<QLineEdit*>()) && e->type() == QEvent::KeyPress &&
        static_cast<QKeyEvent*>(e)->key() == Qt::Key_Escape) {
        cancel_editor();
        return true;
    }
    return QWidget::eventFilter(o, e);
}

void RangeSlider::paintEvent(QPaintEvent*) {
    QPainter p(this);
    const auto colors = QApplication::palette();
    const bool classic = az::classic_theme();
    const QColor chrome = token("window", colors, QPalette::Window);
    const QColor well = token("base", colors, QPalette::Base);
    const QColor edge = token("border", colors, QPalette::Shadow);
    const QColor fill = classic ? QColor(68, 68, 68) : token("button", colors, QPalette::Button);
    const QColor label = classic ? QColor(225, 225, 225) : token("bright", colors, QPalette::BrightText);
    const QColor grip = classic ? QColor(153, 153, 153) : token("light", colors, QPalette::Light);
    const QColor hi = token("hi", colors, QPalette::Highlight);
    p.fillRect(rect(), chrome);
    // Fine dotted frame marks along the bottom of the range bar.
    p.setPen(token("shadow", colors, QPalette::Dark));
    const int marks = std::min(200, std::max(1, int((aet_ - ast_) / 12)));
    for (int i = 0; i <= marks; ++i) {
        const int x = int(i * width() / marks);
        for (int y = height() - 8; y < height() - 2; y += 3) p.drawPoint(x, y);
    }
    const double a = qBound(0.0, x_of(min_), double(width()));
    const double b = qBound(0.0, x_of(max_), double(width()));
    QRectF bar(0, 7, width(), height() - 9);
    p.setRenderHint(QPainter::Antialiasing);
    const int radius = classic ? 0 : std::max(0, az::active_theme().radius - 1);
    p.setPen(Qt::NoPen);
    p.setBrush(well);
    p.drawRoundedRect(QRectF(0, bar.y(), a, bar.height()), radius, radius);
    p.drawRoundedRect(QRectF(b, bar.y(), width() - b, bar.height()), radius, radius);
    p.setBrush(grab_ >= 0 ? fill.lighter(112) : fill);
    p.drawRect(QRectF(a, bar.y(), b - a, bar.height()));
    // Two vertical grips at the ends of the playback range, with the frame numbers beside them.
    const double gw = 10;
    p.setBrush(grab_ == 0 || grab_ == 2 ? hi : grip);
    p.drawRect(QRectF(a, bar.y(), gw, bar.height()));
    p.setBrush(grab_ == 1 || grab_ == 2 ? hi : grip);
    p.drawRect(QRectF(b - gw, bar.y(), gw, bar.height()));
    const QFont f = range_label_font(font());
    p.setFont(f);
    p.setPen(label);
    const QString start_label = range_frame_text(min_, timecode_, fps_);
    const QString end_label = range_frame_text(max_, timecode_, fps_);
    if (b - a >= 48) {
        if (!(editing_ && editing_start_))
            p.drawText(QRectF(a + gw + 4, bar.y(), b - a - 2 * gw - 8, bar.height()),
                       Qt::AlignVCenter | Qt::AlignLeft, start_label);
        if (!(editing_ && !editing_start_))
            p.drawText(QRectF(a + gw + 4, bar.y(), b - a - 2 * gw - 8, bar.height()),
                       Qt::AlignVCenter | Qt::AlignRight, end_label);
    } else if (!editing_) {
        p.drawText(bar, Qt::AlignVCenter | Qt::AlignCenter, QString("%1 - %2").arg(start_label, end_label));
    }
    p.setPen(edge);
    p.drawLine(QPointF(0, bar.y() - 0.5), QPointF(width(), bar.y() - 0.5));
}

void RangeSlider::mousePressEvent(QMouseEvent* e) {
    if (editing_) commit_editor();
    if (e->button() == Qt::RightButton) {
        grab_ = -1;
        unsetCursor();
        emit contextMenuAt(e->globalPosition().toPoint());
        return;
    }
    const double x = e->position().x();
    grab_ = grab_at_x(x);
    if (grab_ < 0) {
        unsetCursor();
        return;
    }
    grab_at_ = frame_at(x);
    grab_min_ = min_, grab_max_ = max_;
    setCursor(Qt::ClosedHandCursor);
}

void RangeSlider::mouseMoveEvent(QMouseEvent* e) {
    const double x = e->position().x();
    if (grab_ < 0) {
        setCursor(grab_at_x(x) < 0 ? Qt::ArrowCursor : Qt::SizeHorCursor);
        return;
    }
    double d = std::round(frame_at(x) - grab_at_);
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
    unsetCursor();
}

void RangeSlider::mouseDoubleClickEvent(QMouseEvent* e) {
    if (e->button() != Qt::LeftButton) {
        QWidget::mouseDoubleClickEvent(e);
        return;
    }
    if (editing_) commit_editor();
    const double a = qBound(0.0, x_of(min_), double(width()));
    const double b = qBound(0.0, x_of(max_), double(width()));
    const QPointF pos = e->position();
    if (b - a < 48) {
        if (pos.x() >= a - 4 && pos.x() <= b + 4) open_editor(pos.x() < (a + b) * 0.5);
        return;
    }
    if (label_rect(true).adjusted(-5, -6, 5, 6).contains(pos)) {
        open_editor(true);
        return;
    }
    if (label_rect(false).adjusted(-5, -6, 5, 6).contains(pos)) open_editor(false);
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
