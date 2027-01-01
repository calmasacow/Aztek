#include "colorchooser.h"
#include "host.h"

#include <QButtonGroup>
#include <QComboBox>
#include <QDialog>
#include <QDialogButtonBox>
#include <QDoubleSpinBox>
#include <QGridLayout>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QLabel>
#include <QLineEdit>
#include <QMouseEvent>
#include <QPointer>
#include <QPushButton>
#include <QRadioButton>
#include <QSettings>
#include <QSignalBlocker>
#include <QSpinBox>
#include <QVBoxLayout>

#include <algorithm>
#include <cmath>

namespace az {

namespace {

void paint_swatch(QPushButton* b, const QColor& c, bool chosen) {
    b->setStyleSheet(QString("background-color: %1; border: %2;").arg(c.name(), chosen ? QString("2px solid #fff") : QString("1px solid #222")));
}

// A grid of palette swatches that remembers which is chosen.
class PaletteGrid : public QWidget {
public:
    PaletteGrid(int first, int count, int columns, int chosen, QWidget* parent) : QWidget(parent), first_(first), chosen_(chosen) {
        auto* grid = new QGridLayout(this);
        grid->setContentsMargins(0, 0, 0, 0);
        grid->setSpacing(2);
        for (int i = 0; i < count; ++i) {
            int index = first + i;
            auto* b = new QPushButton(this);
            b->setFixedSize(26, 20);
            b->setObjectName("colorSwatch");
            b->setToolTip(first == 0 && index == 0 ? QString("0: no colour") : QString::number(index));
            buttons_.append(b);
            grid->addWidget(b, i / columns, i % columns);
            connect(b, &QPushButton::clicked, this, [this, index] { set_chosen(index); });
        }
        repaint_all();
    }
    int chosen() const { return chosen_; }
    void set_chosen(int index) {
        chosen_ = index;
        repaint_all();
    }

private:
    void repaint_all() {
        for (int i = 0; i < buttons_.size(); ++i) paint_swatch(buttons_[i], palette_color(first_ + i), first_ + i == chosen_);
    }
    int first_, chosen_;
    QList<QPushButton*> buttons_;
};

QPushButton* rgb_button(QColor* value, QWidget* parent) {
    auto* b = new QPushButton(parent);
    b->setFixedSize(56, 20);
    b->setObjectName("colorSwatch");
    paint_swatch(b, *value, false);
    QObject::connect(b, &QPushButton::clicked, b, [b, value] {
        QColor c = pick_color(*value, b->window(), "Color");
        if (!c.isValid()) return;
        *value = c;
        paint_swatch(b, c, false);
    });
    return b;
}

} // namespace

namespace {

const char* const kScaleKey = "colorPicker/bytes";

// Keeps the hue of a grey and the saturation of black, which the colour itself doesn't hold.
void to_hsv(const double* rgb, double* hsv) {
    const double hi = std::max({rgb[0], rgb[1], rgb[2]}), d = hi - std::min({rgb[0], rgb[1], rgb[2]});
    hsv[2] = hi;
    if (hi <= 0.0) return;
    hsv[1] = d / hi;
    if (d <= 0.0) return;
    const double h = hi == rgb[0] ? (rgb[1] - rgb[2]) / d : hi == rgb[1] ? 2.0 + (rgb[2] - rgb[0]) / d : 4.0 + (rgb[0] - rgb[1]) / d;
    hsv[0] = (h < 0.0 ? h + 6.0 : h) / 6.0;
}

void to_rgb(const double* hsv, double* rgb) {
    for (int i = 0; i < 3; ++i) {
        const double k = std::fmod((i == 0 ? 5.0 : i == 1 ? 3.0 : 1.0) + hsv[0] * 6.0, 6.0);
        rgb[i] = hsv[2] * (1.0 - hsv[1] * std::clamp(std::min(k, 4.0 - k), 0.0, 1.0));
    }
}

} // namespace

ColorDialog::ColorDialog(const QColor& start, QWidget* parent, const QString& title, bool alpha) : QColorDialog(parent) {
    setWindowTitle(title);
    // The system's own picker, where there is one, has fields of its own.
    setOption(DontUseNativeDialog, true);
    setOption(ShowAlphaChannel, alpha);
    const QColor c = start.isValid() ? start.toRgb() : QColor(Qt::white);
    const double from[4] = {c.redF(), c.greenF(), c.blueF(), alpha ? c.alphaF() : 1.0};
    std::copy(from, from + 4, value_);
    std::copy(from, from + 3, start_);
    to_hsv(value_, hsv_);
    swap_fields(alpha);
    setCurrentColor(color());
    note_picked();
    show_values();
    connect(this, &QColorDialog::currentColorChanged, this, [this](const QColor& now) {
        if (syncing_) return;
        // Only the channels that moved: the rest keep what 8 bits can't hold.
        const QColor mine = color();
        const int was[4] = {mine.red(), mine.green(), mine.blue(), mine.alpha()};
        const int to[4] = {now.red(), now.green(), now.blue(), now.alpha()};
        for (int i = 0; i < 4; ++i)
            if (to[i] != was[i]) move_channel(i, to[i] / 255.0);
        to_hsv(value_, hsv_);
        take_picked();
        show_values();
        if (preview_) preview_();
    });
}

// Qt's fields are found by the labels they belong to: hue, saturation, value, red, green, blue, alpha. Ones of our own
// take the places of all but hue, and the list goes in the free row above HTML.
void ColorDialog::swap_fields(bool alpha) {
    QList<QPair<QLabel*, QSpinBox*>> theirs;
    for (QLabel* l : findChildren<QLabel*>())
        if (auto* s = qobject_cast<QSpinBox*>(l->buddy())) theirs.append({l, s});
    auto* grid = theirs.size() == 7 ? qobject_cast<QGridLayout*>(theirs[0].second->parentWidget()->layout()) : nullptr;
    if (!grid) return;
    QWidget* box = theirs[0].second->parentWidget();
    qt_[0] = theirs[0].second;
    qt_[1] = theirs[1].second;
    for (QWidget* w : findChildren<QWidget*>())
        if (QByteArray(w->metaObject()->className()).endsWith("QColorPicker")) w->installEventFilter(this);
    connect(theirs[0].second, &QSpinBox::valueChanged, this, [this](int h) {
        if (!syncing_) hsv_[0] = h / 360.0;
    });
    const char* names[6] = {"Sat", "Val", "Red", "Green", "Blue", "Alpha"};
    for (int i = 0; i < (alpha ? 6 : 5); ++i) {
        auto [label, old] = theirs[i + 1];
        int row = 0, col = 0, rows = 1, cols = 1;
        grid->getItemPosition(grid->indexOf(old), &row, &col, &rows, &cols);
        auto* f = field_[i] = new QDoubleSpinBox(box);
        f->setObjectName(QString("color%1").arg(names[i]));
        grid->removeWidget(old);
        grid->addWidget(f, row, col, rows, cols);
        QWidget::setTabOrder(old, f);
        old->hide();
        label->setBuddy(f);
        connect(f, &QDoubleSpinBox::valueChanged, this, [this, i](double v) { edited(i, v / top_); });
        // Typed over with the number already there, which changes nothing here but may in what it was opened for.
        if (i >= 2 && i < 5)
            connect(f->findChild<QLineEdit*>(), &QLineEdit::textEdited, this, [this, i] { touched_[i - 2] = true; });
    }
    auto* scale = new QComboBox(box);
    scale->setObjectName("colorScale");
    scale->addItems({"0 to 1.0", "0 to 255"});
    scale->setToolTip("What the number fields run from and to");
    auto* label = new QLabel("Range:", box);
    label->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
    grid->addWidget(label, 4, 1);
    grid->addWidget(scale, 4, 2, 1, 3);
    const bool bytes = QSettings().value(kScaleKey, true).toBool();
    // As wide in both, so the dialog keeps its size.
    set_scale(false);
    for (QDoubleSpinBox* f : field_)
        if (f) f->setMinimumWidth(f->sizeHint().width());
    scale->setCurrentIndex(bytes);
    set_scale(bytes);
    connect(scale, &QComboBox::currentIndexChanged, this, [this](int i) {
        QSettings().setValue(kScaleKey, i == 1);
        set_scale(i == 1);
        show_values();
    });
}

void ColorDialog::note_picked() {
    for (int i = 0; i < 2; ++i)
        if (qt_[i]) noted_[i] = qt_[i]->value();
}

bool ColorDialog::take_picked() {
    if (!qt_[0]) return false;
    // Black and greys all read hue 0 in Qt's fields, so a pick there counts even when it leaves them as they were.
    const bool colourless = value_[0] == value_[1] && value_[1] == value_[2];
    const bool all = picked_ && colourless;
    const bool hue = all || qt_[0]->value() != noted_[0], sat = all || qt_[1]->value() != noted_[1];
    if (hue) hsv_[0] = qt_[0]->value() / 360.0;
    if (sat) hsv_[1] = qt_[1]->value() / 255.0;
    note_picked();
    return hue || sat;
}

// The square has the mouse first; the fields follow once it has done with it.
bool ColorDialog::eventFilter(QObject* o, QEvent* e) {
    if (e->type() == QEvent::MouseButtonPress || e->type() == QEvent::MouseMove) {
        picked_ = true;
        QMetaObject::invokeMethod(this, [this] {
            if (picked_ && take_picked()) show_values();
            picked_ = false;
        }, Qt::QueuedConnection);
    }
    return QColorDialog::eventFilter(o, e);
}

void ColorDialog::set_scale(bool bytes) {
    top_ = bytes ? 255.0 : 1.0;
    for (QDoubleSpinBox* f : field_) {
        if (!f) continue;
        QSignalBlocker quiet(f);
        // Enough to tell the steps of a 16-bit colour apart.
        f->setDecimals(bytes ? 0 : 6);
        f->setRange(0.0, top_);
        f->setSingleStep(bytes ? 1.0 : 0.01);
    }
}

void ColorDialog::edited(int field, double v) {
    take_picked();
    picked_ = false;
    if (field < 2) {
        hsv_[field + 1] = v;
        double to[3];
        to_rgb(hsv_, to);
        for (int i = 0; i < 3; ++i) move_channel(i, to[i]);
    } else {
        move_channel(field - 2, v);
        if (field < 5) to_hsv(value_, hsv_);
    }
    syncing_ = true;
    setCurrentColor(color());
    syncing_ = false;
    note_picked();
    show_values();
    if (preview_) preview_();
}

bool ColorDialog::edit_attribute(QString plug, QJsonArray held, bool display) {
    auto args = [&](QJsonArray c) {
        c.prepend(plug);
        return QJsonObject{{"args", c}, {"type", "double3"}};
    };
    QJsonArray last = held;
    auto preview = [&](const QJsonArray& c) {
        if (last == c) return;
        // Keep undo in its previous state between events, including while other panels refresh.
        const bool undo = ask("undoInfo", {{"query", true}, {"state", true}}).toBool(true);
        if (undo) exec_quiet("undoInfo", {{"stateWithoutFlush", false}});
        exec_quiet("setAttr", args(c));
        if (undo) exec_quiet("undoInfo", {{"stateWithoutFlush", true}});
        last = c;
    };
    preview_ = [&] { preview(over(held, display)); };
    const bool accepted = exec() == QDialog::Accepted;
    preview_ = {};
    // Restore the exact starting value before recording the final edit.
    preview(held);
    if (accepted) {
        const auto final = over(held, display);
        if (final != held) az::exec("setAttr", args(final));
    }
    return accepted;
}

void ColorDialog::move_channel(int i, double v) {
    if (i < 3 && v != value_[i]) touched_[i] = true;
    value_[i] = v;
}

QJsonArray ColorDialog::over(const QJsonArray& held, bool display) const {
    QJsonArray out;
    for (int i = 0; i < 3; ++i) {
        const double h = held.at(i).toDouble();
        // Back where it started is as it was, unless what is held is past the 0 or 1 the picker showed for it.
        const bool past = h < 0.0 || h > 1.0;
        if (!touched_[i] || (value_[i] == start_[i] && !past)) out.append(held.at(i));
        else out.append(display ? value_[i] : std::pow(value_[i], 2.2));
    }
    return out;
}

QColor picker_start(const QJsonArray& held, bool display) {
    float c[3];
    for (int i = 0; i < 3; ++i) {
        const double x = std::clamp(held.at(i).toDouble(), 0.0, 1.0);
        c[i] = float(display ? x : std::pow(x, 1.0 / 2.2));
    }
    return QColor::fromRgbF(c[0], c[1], c[2]);
}

QColor ColorDialog::color() const {
    return QColor::fromRgbF(float(value_[0]), float(value_[1]), float(value_[2]), float(value_[3]));
}

void ColorDialog::show_values() {
    const double now[6] = {hsv_[1], hsv_[2], value_[0], value_[1], value_[2], value_[3]};
    for (int i = 0; i < 6; ++i) {
        // Not the one being typed in, whose text it would rewrite.
        if (!field_[i] || std::abs(field_[i]->value() - now[i] * top_) < 1e-9) continue;
        QSignalBlocker quiet(field_[i]);
        field_[i]->setValue(now[i] * top_);
    }
}

QColor pick_color(const QColor& start, QWidget* parent, const QString& title, bool alpha, QJsonArray* rgb) {
    ColorDialog d(start, parent, title, alpha);
    if (d.exec() != QDialog::Accepted) return QColor();
    if (rgb) *rgb = d.rgb();
    return d.color();
}

QColor palette_color(int index) {
    QJsonArray c = ask("colorIndex", QJsonObject{{"args", QJsonArray{index}}, {"query", true}}).toArray();
    return QColor::fromRgbF(c.at(0).toDouble(), c.at(1).toDouble(), c.at(2).toDouble());
}

ColorChoice choose_display_color(QWidget* parent, const QString& title, int index, bool use_rgb, const QColor& rgb) {
    QDialog d(parent);
    d.setWindowTitle(title);
    auto* v = new QVBoxLayout(&d);
    auto* by_index = new QRadioButton("Index", &d);
    auto* by_rgb = new QRadioButton("RGB", &d);
    (use_rgb ? by_rgb : by_index)->setChecked(true);
    auto* grid = new PaletteGrid(0, 32, 8, index, &d);
    QColor chosen = rgb;
    auto* swatch = rgb_button(&chosen, &d);
    v->addWidget(by_index);
    v->addWidget(grid);
    auto* row = new QHBoxLayout();
    row->addWidget(by_rgb);
    row->addWidget(swatch);
    row->addStretch(1);
    v->addLayout(row);
    auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel, &d);
    QObject::connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
    QObject::connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
    v->addWidget(buttons);
    ColorChoice out;
    out.accepted = d.exec() == QDialog::Accepted;
    out.use_rgb = by_rgb->isChecked();
    out.index = grid->chosen();
    out.rgb = chosen;
    return out;
}

void show_wireframe_color_window(QWidget* parent) {
    static QPointer<QDialog> window;
    if (window) {
        window->raise();
        window->activateWindow();
        return;
    }
    auto* d = new QDialog(parent);
    window = d;
    d->setObjectName("wireframeColorWindow");
    d->setAttribute(Qt::WA_DeleteOnClose);
    d->setWindowTitle("Wireframe Color");
    auto* v = new QVBoxLayout(d);
    auto* group = new QButtonGroup(d);
    auto* by_user = new QRadioButton("User colors", d);
    auto* by_index = new QRadioButton("Index (Drawing Override)", d);
    auto* by_rgb = new QRadioButton("RGB", d);
    group->addButton(by_user);
    group->addButton(by_index);
    group->addButton(by_rgb);
    by_user->setChecked(true);
    auto* user = new PaletteGrid(24, 8, 8, 24, d);
    auto* grid = new PaletteGrid(0, 32, 8, 13, d);
    auto* rgb = new QColor(255, 0, 0);
    QObject::connect(d, &QObject::destroyed, [rgb] { delete rgb; });
    auto* swatch = rgb_button(rgb, d);
    v->addWidget(by_user);
    v->addWidget(user);
    v->addWidget(by_index);
    v->addWidget(grid);
    auto* row = new QHBoxLayout();
    row->addWidget(by_rgb);
    row->addWidget(swatch);
    row->addStretch(1);
    v->addLayout(row);
    auto* buttons = new QHBoxLayout();
    auto* apply = new QPushButton("Apply", d);
    auto* standard = new QPushButton("Default", d);
    auto* close = new QPushButton("Close", d);
    buttons->addWidget(apply);
    buttons->addWidget(standard);
    buttons->addWidget(close);
    v->addLayout(buttons);
    QObject::connect(apply, &QPushButton::clicked, d, [=] {
        if (by_user->isChecked()) {
            exec("color", QJsonObject{{"userDefined", user->chosen() - 23}});
        } else if (by_rgb->isChecked()) {
            exec("color", QJsonObject{{"rgbColor", QJsonArray{rgb->redF(), rgb->greenF(), rgb->blueF()}}});
        } else {
            for (const QJsonValue& s : state()["selection"].toArray()) {
                exec("setAttr", QJsonObject{{"args", QJsonArray{s.toString() + ".overrideEnabled", true}}});
                exec("setAttr", QJsonObject{{"args", QJsonArray{s.toString() + ".overrideRGBColors", false}}});
                exec("setAttr", QJsonObject{{"args", QJsonArray{s.toString() + ".overrideColor", grid->chosen()}}});
            }
        }
    });
    QObject::connect(standard, &QPushButton::clicked, d, [] { exec("color"); });
    QObject::connect(close, &QPushButton::clicked, d, &QDialog::close);
    d->show();
}

} // namespace az
