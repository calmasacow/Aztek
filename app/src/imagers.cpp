// The imager stack: the imager nodes plugged into the render options' imagers list, in the order they run on the
// rendered beauty, top first. Each can be switched off, moved, removed and edited in place; new ones come from the
// Add menu. The same widget sits in Render Settings and in the Render View. Every edit is a command (createNode,
// connectAttr, setAttr, delete), so it is undoable and shows in the history; the render view runs a changed stack on
// the image it has, with no new render.
#include "renderui.h"
#include "colorchooser.h"
#include "host.h"
#include "panels.h"
#include "icons.h"

#include <QCheckBox>
#include <QComboBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QGroupBox>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMenu>
#include <QMouseEvent>
#include <QPushButton>
#include <QRegularExpression>
#include <QScrollArea>
#include <QSignalBlocker>
#include <QSlider>
#include <QSplitter>
#include <QToolButton>
#include <QVBoxLayout>
#include <algorithm>
#include <cmath>
#include <functional>
#include <memory>

namespace az {

namespace {

const char* kOptions = "defaultHaroldRenderOptions";

struct Kind {
    const char* type;
    const char* label;
};
// The tick an item last showed, so itemChanged tells a tick the user changed from a new text.

// The imagers Harold runs, as the Add menu offers them.
const Kind kKinds[] = {{"aiImagerDenoiserOidn", "Denoiser (OIDN)"}, {"aiImagerColorCorrect", "Color Correct"}, {"aiImagerLensEffects", "Lens Effects"}};

QString label_of(const QString& type) {
    for (const Kind& k : kKinds)
        if (type == k.type) return k.label;
    return type;
}

QJsonObject one(const QString& a) {
    return QJsonObject{{"args", QJsonArray{a}}};
}

double number(const QJsonValue& v) {
    if (v.isBool()) return v.toBool() ? 1 : 0;
    if (v.isArray()) return number(v.toArray().at(0));
    return v.toDouble();
}

QJsonValue get(const QString& plug) {
    return ask("getAttr", one(plug));
}

void set(const QString& plug, const QJsonValue& v) {
    QJsonObject c{{"args", QJsonArray{plug, v}}};
    if (v.isString()) c["type"] = "string";
    exec("setAttr", c);
}

// A slider that goes where it is clicked, as the Attribute Editor's do, rather than a page at a time.
class JumpSlider : public QSlider {
public:
    JumpSlider() : QSlider(Qt::Horizontal) {
        setRange(0, 1000);
        setMinimumWidth(40);
    }

protected:
    void mousePressEvent(QMouseEvent* e) override {
        if (e->button() != Qt::LeftButton) return QSlider::mousePressEvent(e);
        setSliderDown(true);
        emit sliderPressed();
        jump(e);
        e->accept();
    }
    void mouseMoveEvent(QMouseEvent* e) override {
        if (!isSliderDown()) return QSlider::mouseMoveEvent(e);
        jump(e);
        e->accept();
    }
    void mouseReleaseEvent(QMouseEvent* e) override {
        if (!isSliderDown()) return QSlider::mouseReleaseEvent(e);
        setSliderDown(false);
        emit sliderReleased();
        e->accept();
    }

private:
    // While the slider is down, moving it sends sliderMoved.
    void jump(QMouseEvent* e) {
        setSliderPosition(int(std::lround(qBound(0.0, e->position().x() / qMax(1, width()), 1.0) * 1000)));
    }
};

// A number typed without the spin arrows.
QDoubleSpinBox* number_field(double lo, double hi) {
    auto* s = new QDoubleSpinBox();
    s->setRange(lo, hi);
    s->setDecimals(3);
    s->setButtonSymbols(QAbstractSpinBox::NoButtons);
    s->setKeyboardTracking(false);
    s->setFixedWidth(62);
    return s;
}

// setAttr's arguments for a colour: the plug, then red, green and blue.
QJsonArray colour_args(const QString& plug, const QJsonArray& rgb) {
    QJsonArray a{plug};
    for (const QJsonValue& v : rgb) a.append(v);
    return a;
}

// The red, green and blue a plug holds, as exact as it holds them; empty when it has none.
QJsonArray colour_of(const QString& plug) {
    QJsonArray a = get(plug).toArray();
    if (a.size() == 1 && a.at(0).isArray()) a = a.at(0).toArray();
    return a.size() >= 3 ? QJsonArray{a.at(0), a.at(1), a.at(2)} : QJsonArray();
}

// A slider drag previews with quiet commands and ends as one undoable setAttr, as the Attribute Editor's does.
void drag_start() {
    exec("undoInfo", QJsonObject{{"openChunk", true}});
}
void drag_to(const QJsonArray& set_args) {
    exec_quiet("setAttr", QJsonObject{{"args", set_args}});
    Host::get()->poke();
}
void drag_end(const QJsonArray& set_args) {
    exec("setAttr", QJsonObject{{"args", set_args}});
    exec("undoInfo", QJsonObject{{"closeChunk", true}});
}

void connect_plugs(const QString& a, const QString& b) {
    exec("connectAttr", QJsonObject{{"args", QJsonArray{a, b}}, {"force", true}});
}

void disconnect_plugs(const QString& a, const QString& b) {
    exec("disconnectAttr", QJsonObject{{"args", QJsonArray{a, b}}});
}

class ImagerStack : public Panel {
public:
    explicit ImagerStack(QWidget* parent) : Panel(parent) {
        auto* v = new QVBoxLayout(this);
        v->setContentsMargins(0, 0, 0, 0);
        v->setSpacing(3);

        auto* bar = new QHBoxLayout();
        auto* add = new QToolButton(this);
        add->setText("Add");
        add->setToolTip("A new imager at the bottom of the stack");
        add->setPopupMode(QToolButton::InstantPopup);
        auto* menu = new QMenu(add);
        for (const Kind& k : kKinds) {
            QString type = k.type;
            menu->addAction(k.label, this, [this, type] { add_imager(type); });
        }
        add->setMenu(menu);
        auto button = [this, bar](const QString& text, const QString& tip, std::function<void()> f) {
            auto* b = new QToolButton(this);
            b->setText(text);
            b->setToolTip(tip);
            connect(b, &QToolButton::clicked, this, f);
            bar->addWidget(b);
            return b;
        };
        bar->addWidget(add);
        remove_ = button("Remove", "Delete the picked imager", [this] { remove_current(); });
        up_ = button("Up", "Run the picked imager earlier", [this] { move_current(-1); });
        down_ = button("Down", "Run the picked imager later", [this] { move_current(1); });
        select_ = button("Select", "Select the picked imager's node, for the Attribute Editor", [this] {
            if (!current_.isEmpty()) exec("select", one(current_));
        });
        bar->addStretch(1);
        v->addLayout(bar);

        list_ = new QListWidget(this);
        list_->setToolTip("The imagers, run on the beauty from the top down. The button at the right of one turns it off and on.");
        list_->setMinimumHeight(70);
        connect(list_, &QListWidget::currentRowChanged, this, [this](int) {
            QListWidgetItem* it = list_->currentItem();
            current_ = it ? it->data(Qt::UserRole).toString() : QString();
            if (current_ != editor_for_) build_editor();
            update_buttons();
        });

        editor_host_ = new QScrollArea(this);
        editor_host_->setWidgetResizable(true);
        editor_host_->setFrameShape(QFrame::NoFrame);

        auto* split = new QSplitter(Qt::Vertical, this);
        split->addWidget(list_);
        split->addWidget(editor_host_);
        split->setStretchFactor(0, 1);
        split->setStretchFactor(1, 3);
        split->setChildrenCollapsible(false);
        list_->setMaximumHeight(160);
        editor_host_->setMinimumHeight(180);
        v->addWidget(split, 1);
        build_editor();
    }

protected:
    void refresh() override {
        QStringList nodes = stack();
        // An imager selected in the scene (the Outliner, the Select button, a script) is picked here, so its controls
        // show; only when the selection changes, so a pick made in the list stays.
        QJsonArray sel = ask("ls", QJsonObject{{"selection", true}}).toArray();
        QString picked = sel.isEmpty() ? QString() : sel.last().toString();
        if (picked != last_selected_) {
            last_selected_ = picked;
            if (nodes.contains(picked)) current_ = picked;
        }
        {
            // Filling the list says nothing: no tick written, no pick lost to the list being cleared.
            QSignalBlocker quiet(list_);
            if (nodes != shown_) {
                shown_ = nodes;
                list_->clear();
                for (const QString& n : nodes) {
                    auto* it = new QListWidgetItem(list_);
                    it->setData(Qt::UserRole, n);
                    // The row: its name, and at the right the mute button the anim layers have, pressed while the imager
                    // is off. Clicks on the name fall through to the list and pick the row.
                    auto* row = new QWidget(list_);
                    auto* h = new QHBoxLayout(row);
                    h->setContentsMargins(4, 0, 2, 0);
                    h->setSpacing(4);
                    auto* name = new QLabel(row);
                    name->setAttribute(Qt::WA_TransparentForMouseEvents);
                    h->addWidget(name, 1);
                    auto* off = new QToolButton(row);
                    off->setObjectName("imagerOff");
                    off->setCheckable(true);
                    off->setIcon(icon("animLayerMute"));
                    off->setIconSize(QSize(15, 15));
                    off->setFixedSize(20, 20);
                    off->setAutoRaise(true);
                    connect(off, &QToolButton::toggled, this, [this, n](bool muted) {
                        if (loading_) return;
                        if ((number(get(n + ".enable")) != 0) == muted) set(n + ".enable", !muted);
                    });
                    h->addWidget(off, 0, Qt::AlignVCenter);
                    it->setSizeHint(QSize(0, 24));
                    list_->setItemWidget(it, row);
                }
            }
            for (int i = 0; i < list_->count(); ++i) {
                QListWidgetItem* it = list_->item(i);
                QString n = it->data(Qt::UserRole).toString();
                QString type = ask("nodeType", one(n)).toString();
                bool on = number(get(n + ".enable")) != 0;
                it->setToolTip(n);
                if (QWidget* row = list_->itemWidget(it)) {
                    if (auto* name = row->findChild<QLabel*>()) {
                        name->setText(QString("%1   (%2)").arg(n, label_of(type)));
                        name->setEnabled(on);
                    }
                    if (auto* off = row->findChild<QToolButton*>("imagerOff")) {
                        const bool was = loading_;
                        loading_ = true;
                        off->setChecked(!on);
                        loading_ = was;
                        off->setToolTip(on ? "Turn this imager off" : "Turn this imager back on");
                    }
                }
            }
            int k = nodes.indexOf(current_);
            if (k < 0 && !nodes.isEmpty()) k = 0;
            list_->setCurrentRow(k);
            current_ = k >= 0 ? nodes[k] : QString();
        }
        if (current_ != editor_for_) {
            build_editor();
        } else {
            loading_ = true;
            for (auto& r : readers_) r();
            loading_ = false;
        }
        update_buttons();
    }

private:
    // The imager nodes in slot order, with their slots.
    QList<QPair<int, QString>> plugged() const {
        QList<QPair<int, QString>> out;
        QJsonArray c = ask("listConnections", QJsonObject{{"args", QJsonArray{QString(kOptions) + ".imagers"}}, {"source", true}, {"destination", false}, {"connections", true}, {"plugs", true}}).toArray();
        static const QRegularExpression index("\\[(\\d+)\\]");
        for (int i = 0; i + 1 < c.size(); i += 2) {
            QString dst = c.at(i).toString(), src = c.at(i + 1).toString();
            if (!dst.startsWith(kOptions)) std::swap(dst, src);
            auto m = index.match(dst);
            out << qMakePair(m.hasMatch() ? m.captured(1).toInt() : i / 2, src.section('.', 0, 0));
        }
        std::sort(out.begin(), out.end(), [](const auto& a, const auto& b) { return a.first < b.first; });
        return out;
    }

    QStringList stack() const {
        QStringList out;
        for (const auto& s : plugged()) out << s.second;
        return out;
    }

    void update_buttons() {
        int k = list_->currentRow();
        remove_->setEnabled(k >= 0);
        select_->setEnabled(k >= 0);
        up_->setEnabled(k > 0);
        down_->setEnabled(k >= 0 && k + 1 < list_->count());
    }

    void add_imager(const QString& type) {
        int next = 0;
        for (const auto& s : plugged()) next = std::max(next, s.first + 1);
        QString node = exec("createNode", QJsonObject{{"args", QJsonArray{type}}}).toString();
        if (node.isEmpty()) return;
        connect_plugs(node + ".message", QString("%1.imagers[%2]").arg(kOptions).arg(next));
        current_ = node;
        schedule();
    }

    void remove_current() {
        if (current_.isEmpty()) return;
        exec("delete", one(current_));
        current_.clear();
        schedule();
    }

    // Moves the picked imager one place: the stack is plugged in again in its new order, from slot 0.
    void move_current(int by) {
        QList<QPair<int, QString>> s = plugged();
        int k = -1;
        for (int i = 0; i < s.size(); ++i)
            if (s[i].second == current_) k = i;
        int to = k + by;
        if (k < 0 || to < 0 || to >= s.size()) return;
        QStringList order;
        for (const auto& x : s) order << x.second;
        order.swapItemsAt(k, to);
        for (const auto& x : s) disconnect_plugs(x.second + ".message", QString("%1.imagers[%2]").arg(kOptions).arg(x.first));
        for (int i = 0; i < order.size(); ++i) connect_plugs(order[i] + ".message", QString("%1.imagers[%2]").arg(kOptions).arg(i));
        schedule();
    }

    // ---- the picked imager's settings ---------------------------------------------------------------------------

    // A number: the field and a slider from `lo` to `top`. The field takes a value past the slider's end, which then
    // reaches to it. A `whole` number takes whole steps.
    void real(QFormLayout* f, const QString& label, const QString& plug, double lo, double top, double hi = 1e6, bool whole = false) {
        auto* row = new QWidget();
        auto* h = new QHBoxLayout(row);
        h->setContentsMargins(0, 0, 0, 0);
        h->setSpacing(4);
        auto* e = number_field(lo, hi);
        if (whole) e->setDecimals(0);
        auto* sl = new JumpSlider();
        e->setToolTip(plug);
        sl->setToolTip(plug);
        h->addWidget(e);
        h->addWidget(sl, 1);
        auto end = std::make_shared<double>(top);
        auto pos = [lo, end](double x) { return int(std::lround(qBound(0.0, (x - lo) / qMax(1e-9, *end - lo), 1.0) * 1000)); };
        auto at = [lo, end, whole](int p) {
            double x = lo + (*end - lo) * p / 1000.0;
            return whole ? double(std::lround(x)) : x;
        };
        auto show = [e, sl, pos, end, top](double x) {
            *end = std::max(top, x);
            QSignalBlocker b1(e), b2(sl);
            e->setValue(x);
            sl->setValue(pos(x));
        };
        connect(e, &QDoubleSpinBox::valueChanged, this, [this, plug, show](double x) {
            if (loading_) return;
            show(x);
            set(plug, x);
        });
        connect(sl, &QSlider::sliderPressed, this, [] { drag_start(); });
        connect(sl, &QSlider::sliderMoved, this, [e, plug, at](int p) {
            QSignalBlocker b(e);
            e->setValue(at(p));
            drag_to(QJsonArray{plug, at(p)});
        });
        connect(sl, &QSlider::sliderReleased, this, [sl, plug, at] { drag_end(QJsonArray{plug, at(sl->value())}); });
        readers_ << [e, sl, plug, show] {
            if (!e->hasFocus() && !sl->isSliderDown()) show(number(get(plug)));
        };
        f->addRow(label, row);
    }

    // A colour, as the Attribute Editor shows one: a swatch that opens the colour picker and a slider for its value
    // (its brightest part) up to `top`, then its red, green and blue typed, since gains and offsets go past 1 and
    // below 0.
    void triple(QFormLayout* f, const QString& label, const QString& plug, double top) {
        auto* row = new QWidget();
        auto* h = new QHBoxLayout(row);
        h->setContentsMargins(0, 0, 0, 0);
        h->setSpacing(4);
        auto* swatch = new QPushButton();
        swatch->setFixedSize(36, 18);
        swatch->setToolTip(plug);
        auto* sl = new JumpSlider();
        sl->setToolTip(plug);
        h->addWidget(swatch);
        h->addWidget(sl, 1);
        QList<QDoubleSpinBox*> parts;
        for (int c = 0; c < 3; ++c) {
            auto* s = number_field(-1e6, 1e6);
            s->setFixedWidth(50);
            s->setToolTip(plug + QString("RGB").mid(c, 1));
            h->addWidget(s);
            parts << s;
        }
        // What an edit starts from: the plug's own numbers. The fields round to three decimals and are only for showing.
        auto held = [parts, plug] {
            const QJsonArray a = colour_of(plug);
            return a.isEmpty() ? QJsonArray{parts[0]->value(), parts[1]->value(), parts[2]->value()} : a;
        };
        auto end = std::make_shared<double>(top);
        auto paint = [swatch, sl, parts, end, top] {
            double r = parts[0]->value(), g = parts[1]->value(), b = parts[2]->value();
            double m = std::max({r, g, b});
            *end = std::max(top, m);
            QSignalBlocker block(sl);
            sl->setValue(int(std::lround(qBound(0.0, m / *end, 1.0) * 1000)));
            auto ch = [](double x) { return int(std::lround(std::pow(qBound(0.0, x, 1.0), 1.0 / 2.2) * 255)); };
            swatch->setStyleSheet(QString("background: rgb(%1,%2,%3); border: 1px solid palette(dark);").arg(ch(r)).arg(ch(g)).arg(ch(b)));
        };
        // A colour at a value: its hue kept, grey where it has none.
        auto scaled = [end](const QJsonArray& from, int p) {
            double v = *end * p / 1000.0;
            double r = from.at(0).toDouble(), g = from.at(1).toDouble(), b = from.at(2).toDouble();
            double m = std::max({r, g, b});
            if (m <= 1e-9) return QJsonArray{v, v, v};
            return QJsonArray{r / m * v, g / m * v, b / m * v};
        };
        auto put = [parts](const QJsonArray& c) {
            for (int k = 0; k < 3; ++k) {
                QSignalBlocker b(parts[k]);
                parts[k]->setValue(c.at(k).toDouble());
            }
        };
        for (int k = 0; k < 3; ++k)
            connect(parts[k], &QDoubleSpinBox::valueChanged, this, [this, plug, held, paint, k](double x) {
                if (loading_) return;
                QJsonArray c = held();
                c[k] = x;
                paint();
                exec("setAttr", QJsonObject{{"args", colour_args(plug, c)}});
            });
        // The colour a drag began with, and the one it has reached.
        auto from = std::make_shared<QJsonArray>(), reached = std::make_shared<QJsonArray>();
        connect(sl, &QSlider::sliderPressed, this, [held, from, reached] {
            *from = *reached = held();
            drag_start();
        });
        connect(sl, &QSlider::sliderMoved, this, [plug, scaled, put, paint, from, reached](int p) {
            *reached = scaled(*from, p);
            put(*reached);
            paint();
            drag_to(colour_args(plug, *reached));
        });
        connect(sl, &QSlider::sliderReleased, this, [plug, reached] { drag_end(colour_args(plug, *reached)); });
        connect(swatch, &QPushButton::clicked, this, [this, plug, held, put, paint] {
            const QJsonArray before = held();
            ColorDialog d(picker_start(before, true), this, plug);
            if (d.exec() != QDialog::Accepted) return;
            const QJsonArray c = d.over(before, true);
            put(c);
            paint();
            exec("setAttr", QJsonObject{{"args", colour_args(plug, c)}});
        });
        readers_ << [parts, sl, plug, put, paint] {
            if (sl->isSliderDown()) return;
            for (QDoubleSpinBox* s : parts)
                if (s->hasFocus()) return;
            const QJsonArray a = colour_of(plug);
            if (!a.isEmpty()) put(a);
            paint();
        };
        f->addRow(label, row);
    }

    void text(QFormLayout* f, const QString& label, const QString& plug, const QString& tip) {
        auto* e = new QLineEdit();
        e->setToolTip(tip);
        connect(e, &QLineEdit::editingFinished, this, [this, e, plug] {
            if (!loading_ && e->text() != get(plug).toString()) set(plug, e->text());
        });
        readers_ << [e, plug] {
            if (!e->hasFocus()) e->setText(get(plug).toString());
        };
        f->addRow(label, e);
    }

    void build_editor() {
        readers_.clear();
        editor_for_ = current_;
        auto* body = new QWidget();
        auto* v = new QVBoxLayout(body);
        v->setContentsMargins(2, 2, 2, 2);
        if (current_.isEmpty()) {
            auto* none = new QLabel("No imagers. Add one to grade, denoise or add lens effects to the render; it runs on the image the Render View shows and on the images written.", body);
            none->setWordWrap(true);
            none->setStyleSheet("color: palette(mid);");
            v->addWidget(none);
        } else {
            QString n = current_;
            QString type = ask("nodeType", one(n)).toString();
            auto* head = new QLabel(QString("<b>%1</b>  %2").arg(label_of(type).toHtmlEscaped(), n.toHtmlEscaped()), body);
            v->addWidget(head);
            auto* common = new QFormLayout();
            auto* on = new QCheckBox();
            on->setToolTip(n + ".enable");
            connect(on, &QCheckBox::toggled, this, [this, n](bool x) {
                if (!loading_) set(n + ".enable", x);
            });
            readers_ << [on, n] { on->setChecked(number(get(n + ".enable")) != 0); };
            common->addRow("Enable", on);
            text(common, "Layer selection", n + ".layerSelection", "The layers it works on. Harold runs imagers on the beauty (RGBA).");
            v->addLayout(common);
            if (type == "aiImagerColorCorrect") {
                struct B {
                    const char* name;
                    const char* title;
                };
                for (B b : {B{"main", "Main"}, B{"shadows", "Shadows"}, B{"midtones", "Midtones"}, B{"highlights", "Highlights"}}) {
                    auto* box = new QGroupBox(b.title, body);
                    auto* f = new QFormLayout(box);
                    f->setLabelAlignment(Qt::AlignRight);
                    QString p = n + "." + b.name;
                    // The reference's slider ranges: saturation and contrast to 2, gamma to 5, none below 0.
                    real(f, "Saturation", p + "Saturation", 0, 2);
                    real(f, "Contrast", p + "Contrast", 0, 2);
                    real(f, "Gamma", p + "Gamma", 0, 5);
                    triple(f, "Gain", p + "Gain", 2);
                    triple(f, "Offset", p + "Offset", 1);
                    v->addWidget(box);
                }
            } else if (type == "aiImagerLensEffects") {
                // The reference's sections and slider ranges.
                auto* vig = new QGroupBox("Vignetting", body);
                auto* fv = new QFormLayout(vig);
                fv->setLabelAlignment(Qt::AlignRight);
                real(fv, "Vignetting", n + ".vignetting", 0, 100);
                v->addWidget(vig);
                auto* bloom = new QGroupBox("Bloom", body);
                auto* fb = new QFormLayout(bloom);
                fb->setLabelAlignment(Qt::AlignRight);
                real(fb, "Threshold", n + ".bloomThreshold", 0, 10);
                triple(fb, "Tint", n + ".bloomTint", 1);
                real(fb, "Radius", n + ".bloomRadius", 1, 12, 1e6, true);
                real(fb, "Strength", n + ".bloomStrength", 0, 10);
                v->addWidget(bloom);
            } else if (type == "aiImagerDenoiserOidn") {
                auto* f = new QFormLayout();
                text(f, "Output suffix", n + ".outputSuffix", "Kept for the reference's files.");
                auto* device = new QComboBox();
                device->addItems({"Auto", "CPU", "GPU"});
                device->setToolTip(n + ".renderDevice");
                connect(device, &QComboBox::activated, this, [this, n](int i) {
                    if (!loading_) set(n + ".renderDevice", i);
                });
                readers_ << [device, n] { device->setCurrentIndex(int(number(get(n + ".renderDevice")))); };
                f->addRow("Render device", device);
                v->addLayout(f);
                auto* note = new QLabel("Open Image Denoise, which comes with Aztek, guided by the albedo and normals Harold renders for it. Where the library is missing, Harold's own denoiser runs instead.", body);
                note->setWordWrap(true);
                note->setStyleSheet("color: palette(mid);");
                v->addWidget(note);
            }
        }
        v->addStretch(1);
        editor_host_->setWidget(body);
        // It may be called from refresh, which is still filling the list: loading_ is put back as it was.
        bool was = loading_;
        loading_ = true;
        for (auto& r : readers_) r();
        loading_ = was;
    }

    QListWidget* list_ = nullptr;
    QScrollArea* editor_host_ = nullptr;
    QToolButton *remove_ = nullptr, *up_ = nullptr, *down_ = nullptr, *select_ = nullptr;
    QString current_;
    QString last_selected_;
    // The imager the editor shows.
    QString editor_for_;
    QStringList shown_;
    QList<std::function<void()>> readers_;
    bool loading_ = false;
};

} // namespace

QWidget* make_imager_stack(QWidget* parent) {
    return new ImagerStack(parent);
}

} // namespace az
