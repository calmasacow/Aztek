// The eight UV mapping options windows, 1:1 with the reference windows: sections, labels, controls, defaults,
// enabled states, sliders and buttons, wired to the actual UV commands.
#include "uvoptions.h"
#include "host.h"
#include "themes.h"

#include <QAbstractButton>
#include <QApplication>
#include <QButtonGroup>
#include <QCheckBox>
#include <QComboBox>
#include <QDialog>
#include <QDoubleSpinBox>
#include <QFrame>
#include <QFontMetrics>
#include <QGridLayout>
#include <QHBoxLayout>
#include <QLabel>
#include <QLineEdit>
#include <QLocale>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QPainter>
#include <QPointer>
#include <QPushButton>
#include <QRadioButton>
#include <QSettings>
#include <QSlider>
#include <QSpinBox>
#include <QVBoxLayout>

#include <algorithm>

namespace az {
namespace {

constexpr int kLabelColumn = 140;

// Aztek Classic is the reference's one fixed look; every other Aztek theme draws its own widgets through the
// application style sheet and palette.
bool classic_look() { return classic_theme(); }

QString optName(const QString& kind, const QString& name) {
    return QStringLiteral("uvOpt_%1_%2").arg(kind, name);
}

int savedInt(QSettings& s, const QString& key, int fallback) { return s.value(key, fallback).toInt(); }
double savedDouble(QSettings& s, const QString& key, double fallback) { return s.value(key, fallback).toDouble(); }
bool savedBool(QSettings& s, const QString& key, bool fallback) { return s.value(key, fallback).toBool(); }
QString savedString(QSettings& s, const QString& key, const QString& fallback) { return s.value(key, fallback).toString(); }

// The reference draws its tick box as a black square with a white tick, not the platform's.
class OptionCheck : public QCheckBox {
public:
    explicit OptionCheck(const QString& text, QWidget* parent = nullptr) : QCheckBox(text, parent) {
        setAttribute(Qt::WA_Hover, true);
    }
    QSize sizeHint() const override {
        const QFontMetrics fm(font());
        return QSize(13 + (text().isEmpty() ? 0 : 8 + fm.horizontalAdvance(text())), qMax(19, fm.height() + 4));
    }
    QSize minimumSizeHint() const override { return sizeHint(); }
protected:
    bool hitButton(const QPoint& p) const override { return rect().contains(p); }
    void paintEvent(QPaintEvent* e) override {
        if (!classic_look()) {
            QCheckBox::paintEvent(e);
            return;
        }
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, false);
        const int top = (height() - 13) / 2;
        const QRect box(0, top, 13, 13);
        p.fillRect(box, isEnabled() ? QColor(0, 0, 0) : QColor(24, 24, 24));
        p.setPen(QPen(QColor(38, 38, 38), 1));
        p.drawRect(box.adjusted(0, 0, -1, -1));
        if (isChecked()) {
            p.setPen(QPen(isEnabled() ? QColor(240, 240, 240) : QColor(150, 150, 150), 2));
            p.drawLine(box.left() + 3, top + 6, box.left() + 5, top + 9);
            p.drawLine(box.left() + 5, top + 9, box.left() + 10, top + 3);
        }
        if (!text().isEmpty()) {
            p.setPen(isEnabled() ? QColor(200, 200, 200) : QColor(133, 133, 133));
            p.drawText(QRect(box.right() + 8, 0, width() - box.right() - 8, height()), Qt::AlignVCenter | Qt::AlignLeft, text());
        }
    }
};

// A filled white disc when chosen and a dark disc when not, as the reference draws its radio buttons.
class OptionRadio : public QRadioButton {
public:
    explicit OptionRadio(const QString& text, QWidget* parent = nullptr) : QRadioButton(text, parent) {
        setAttribute(Qt::WA_Hover, true);
    }
    QSize sizeHint() const override {
        const QFontMetrics fm(font());
        return QSize(11 + (text().isEmpty() ? 0 : 7 + fm.horizontalAdvance(text())), qMax(20, fm.height() + 4));
    }
    QSize minimumSizeHint() const override { return sizeHint(); }
protected:
    bool hitButton(const QPoint& p) const override { return rect().contains(p); }
    void paintEvent(QPaintEvent* e) override {
        if (!classic_look()) {
            QRadioButton::paintEvent(e);
            return;
        }
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, true);
        const QRectF disc(0.5, (height() - 10) / 2.0 + 0.5, 9.0, 9.0);
        if (isChecked()) {
            p.setPen(Qt::NoPen);
            p.setBrush(isEnabled() ? QColor(225, 225, 225) : QColor(150, 150, 150));
        } else {
            p.setPen(QPen(QColor(45, 45, 45), 1));
            p.setBrush(isEnabled() ? QColor(38, 38, 38) : QColor(52, 52, 52));
        }
        p.drawEllipse(disc);
        if (!text().isEmpty()) {
            p.setRenderHint(QPainter::Antialiasing, false);
            p.setPen(isEnabled() ? QColor(200, 200, 200) : QColor(133, 133, 133));
            p.drawText(QRect(18, 0, width() - 18, height()), Qt::AlignVCenter | Qt::AlignLeft, text());
        }
    }
};

// A combo box in the reference's flat grey with its small dropdown triangle.
class OptionCombo : public QComboBox {
public:
    explicit OptionCombo(QWidget* parent = nullptr) : QComboBox(parent) { setFixedHeight(20); }
    QSize sizeHint() const override { return QSize(70, 20); }
    QSize styledSizeHint() const { return QComboBox::sizeHint() + QSize(4, 0); }
protected:
    void paintEvent(QPaintEvent* e) override {
        if (!classic_look()) {
            QComboBox::paintEvent(e);
            return;
        }
        QPainter p(this);
        p.setRenderHint(QPainter::Antialiasing, false);
        const QRect r = rect().adjusted(0, 0, -1, -1);
        p.fillRect(rect(), QColor(93, 93, 93));
        p.setPen(QPen(QColor(58, 58, 58), 1));
        p.drawRect(r);
        p.setPen(isEnabled() ? QColor(208, 208, 208) : QColor(130, 130, 130));
        QRect textR(6, 0, width() - 24, height());
        const QString t = fontMetrics().elidedText(currentText(), Qt::ElideRight, textR.width());
        p.drawText(textR, Qt::AlignVCenter | Qt::AlignLeft, t);
        p.setRenderHint(QPainter::Antialiasing, true);
        p.setPen(Qt::NoPen);
        p.setBrush(QColor(190, 190, 190));
        const qreal cx = width() - 12.0;
        p.drawPolygon(QPolygonF({QPointF(cx - 4.0, height() / 2.0 - 2.0), QPointF(cx + 4.0, height() / 2.0 - 2.0),
                                 QPointF(cx, height() / 2.0 + 2.5)}));
    }
};

// The Classic look draws its own narrow combo; other themes use their own font and padding, so widen to fit.
void fitOptionCombo(OptionCombo* combo, int classicWidth) {
    if (classic_look()) {
        combo->setFixedWidth(classicWidth);
        return;
    }
    combo->ensurePolished();
    combo->setFixedWidth(qMax(classicWidth, combo->styledSizeHint().width()));
}

// The option body: a shade between the window and its button colour, as the reference draws it, following the theme.
class OptionBody : public QWidget {
public:
    explicit OptionBody(QWidget* parent = nullptr) : QWidget(parent) {}
protected:
    void paintEvent(QPaintEvent*) override {
        const QColor a = theme_color("window");
        const QColor b = theme_color("button");
        QPainter p(this);
        if (a.isValid() && b.isValid()) {
            p.fillRect(rect(), QColor(int(a.red() + (b.red() - a.red()) * 0.2 + 0.5),
                                      int(a.green() + (b.green() - a.green()) * 0.2 + 0.5),
                                      int(a.blue() + (b.blue() - a.blue()) * 0.2 + 0.5)));
        } else {
            p.fillRect(rect(), palette().color(QPalette::Window));
        }
    }
};

// A section: the reference's light grey title bar over a darker body, with a two-pixel inset.
class OptionSection : public QWidget {
public:
    explicit OptionSection(const QString& title, QWidget* parent = nullptr) : QWidget(parent) {
        setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
        auto* outer = new QVBoxLayout(this);
        outer->setContentsMargins(0, 0, 0, 0);
        outer->setSpacing(3);
        auto* header = new QLabel(title, this);
        header->setObjectName(QStringLiteral("uvOptionSectionHeader"));
        header->setFixedHeight(22);
        outer->addWidget(header);
        auto* bodyRow = new QHBoxLayout();
        bodyRow->setContentsMargins(2, 0, 2, 0);
        body_ = new OptionBody(this);
        body_->setObjectName(QStringLiteral("uvOptionSectionBody"));
        bodyRow->addWidget(body_);
        outer->addLayout(bodyRow);
        grid_ = new QGridLayout(body_);
        grid_->setContentsMargins(0, 5, 6, 8);
        grid_->setHorizontalSpacing(8);
        grid_->setVerticalSpacing(2);
        grid_->setColumnMinimumWidth(0, kLabelColumn);
        grid_->setColumnStretch(1, 1);
        grid_->setAlignment(Qt::AlignTop);
    }
    QGridLayout* grid() const { return grid_; }
    QWidget* body() const { return body_; }
private:
    QWidget* body_ = nullptr;
    QGridLayout* grid_ = nullptr;
};

QLabel* rowLabel(QWidget* parent, const QString& text) {
    auto* label = new QLabel(text, parent);
    label->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
    label->setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Preferred);
    return label;
}

void addLabel(QGridLayout* grid, QWidget* parent, int row, const QString& text, QLabel** out = nullptr) {
    if (text.isEmpty()) return;
    QLabel* l = rowLabel(parent, text);
    grid->addWidget(l, row, 0, Qt::AlignRight | Qt::AlignVCenter);
    if (out) *out = l;
}

int addRow(QGridLayout* grid, QWidget* parent, const QString& label, QWidget* control, bool stretch = false, QLabel** labelOut = nullptr) {
    const int row = grid->rowCount();
    QLabel* l = nullptr;
    addLabel(grid, parent, row, label, &l);
    if (control) {
        if (l) l->setBuddy(control);
        if (stretch) grid->addWidget(control, row, 1);
        else grid->addWidget(control, row, 1, Qt::AlignLeft | Qt::AlignVCenter);
    }
    if (labelOut) *labelOut = l;
    return row;
}

OptionCheck* makeCheck(const QString& text, const QString& name, QWidget* parent, bool checked = false) {
    auto* c = new OptionCheck(text, parent);
    c->setObjectName(name);
    c->setChecked(checked);
    return c;
}

OptionRadio* makeRadio(const QString& text, const QString& name, QWidget* parent, QButtonGroup* group = nullptr) {
    auto* r = new OptionRadio(text, parent);
    r->setObjectName(name);
    if (group) group->addButton(r);
    return r;
}

QDoubleSpinBox* makeField(const QString& name, QWidget* parent, double value, double lo, double hi, int width = 80) {
    auto* s = new QDoubleSpinBox(parent);
    s->setObjectName(name);
    s->setLocale(QLocale::c());
    s->setButtonSymbols(QAbstractSpinBox::NoButtons);
    s->setDecimals(4);
    s->setRange(lo, hi);
    s->setSingleStep(0.01);
    s->setValue(value);
    s->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
    s->setFixedWidth(width);
    s->setFixedHeight(20);
    return s;
}

QSpinBox* makeIntField(const QString& name, QWidget* parent, int value, int lo, int hi, int width = 68) {
    auto* s = new QSpinBox(parent);
    s->setObjectName(name);
    s->setLocale(QLocale::c());
    s->setButtonSymbols(QAbstractSpinBox::NoButtons);
    s->setRange(lo, hi);
    s->setValue(value);
    s->setAlignment(Qt::AlignLeft | Qt::AlignVCenter);
    s->setFixedWidth(width);
    s->setFixedHeight(20);
    return s;
}

QLineEdit* makeText(const QString& name, QWidget* parent, const QString& value) {
    auto* e = new QLineEdit(value, parent);
    e->setObjectName(name);
    e->setFixedHeight(20);
    return e;
}

QSlider* makeSlider(const QString& name, QWidget* parent, int lo, int hi, int value) {
    auto* s = new QSlider(Qt::Horizontal, parent);
    s->setObjectName(name);
    s->setRange(lo, hi);
    s->setValue(value);
    s->setFixedHeight(20);
    s->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    s->setFocusPolicy(Qt::NoFocus);
    return s;
}

struct LayoutRegion {
    const char* label;
    double u0, u1, v0, v1;
};

const QVector<LayoutRegion>& layout_regions() {
    static const QVector<LayoutRegion> regions{
        {"Full square", 0.0, 1.0, 0.0, 1.0},
        {"Top half", 0.0, 1.0, 0.5, 1.0},
        {"Top left", 0.0, 0.5, 0.5, 1.0},
        {"Top right", 0.5, 1.0, 0.5, 1.0},
        {"Bottom half", 0.0, 1.0, 0.0, 0.5},
        {"Bottom left", 0.0, 0.5, 0.0, 0.5},
        {"Bottom right", 0.5, 1.0, 0.0, 0.5},
        {"Left half", 0.0, 0.5, 0.0, 1.0},
        {"Right half", 0.5, 1.0, 0.0, 1.0},
    };
    return regions;
}

QString setting_string(QSettings& s, const QString& key, const QString& fallback) {
    QString t = s.value(key, fallback).toString();
    if (t.size() >= 2 && t.startsWith('"') && t.endsWith('"')) t = t.mid(1, t.size() - 2);
    return t;
}

double setting_double(QSettings& s, const QString& key, double fallback) {
    QVariant v = s.value(key, fallback);
    bool ok = false;
    const double d = v.toString().toDouble(&ok);
    return ok ? d : v.toDouble();
}

int setting_int(QSettings& s, const QString& key, int fallback) {
    QVariant v = s.value(key, fallback);
    bool ok = false;
    const int i = v.toString().toInt(&ok);
    if (ok) return i;
    return v.toInt();
}

bool setting_bool(QSettings& s, const QString& key, bool fallback) {
    if (!s.contains(key)) return fallback;
    const QString t = s.value(key).toString().trimmed().toLower();
    if (t == "true" || t == "1") return true;
    if (t == "false" || t == "0") return false;
    return s.value(key).toBool();
}

class OptionDialog : public QDialog {
public:
    OptionDialog(QWidget* parent, const QString& kind, const QString& title,
                 std::function<void(const QString&, const QJsonObject&)> runner)
        : QDialog(parent), kind_(kind), title_(title), runner_(std::move(runner)) {
        setObjectName(optName(kind, QStringLiteral("dialog")));
        setProperty("uvMappingOptionKind", kind);
        setWindowTitle(title);
        setAttribute(Qt::WA_DeleteOnClose);

        auto* outer = new QVBoxLayout(this);
        outer->setContentsMargins(0, 0, 0, 0);
        outer->setSpacing(0);
        menuBar_ = new QMenuBar(this);
        menuBar_->setNativeMenuBar(false);
        outer->addWidget(menuBar_);
        editMenu_ = menuBar_->addMenu("Edit");
        helpMenu_ = menuBar_->addMenu("Help");
        auto* content = new QWidget(this);
        auto* contentLayout = new QVBoxLayout(content);
        contentLayout->setContentsMargins(0, 8, 0, 0);
        contentLayout->setSpacing(0);
        sectionsLayout_ = new QVBoxLayout();
        sectionsLayout_->setContentsMargins(9, 0, 5, 0);
        sectionsLayout_->setSpacing(7);
        contentLayout->addLayout(sectionsLayout_, 1);
        outer->addWidget(content, 1);
    }

    QGridLayout* addSection(const QString& title) {
        auto* section = new OptionSection(title, this);
        sectionsLayout_->addWidget(section);
        return section->grid();
    }

    void setSectionSpacing(int px) { sectionsLayout_->setSpacing(px); }

    QGridLayout* addTopGrid() {
        auto* holder = new QWidget(this);
        auto* g = new QGridLayout(holder);
        g->setContentsMargins(9, 4, 5, 8);
        g->setHorizontalSpacing(8);
        g->setVerticalSpacing(2);
        g->setColumnMinimumWidth(0, kLabelColumn);
        g->setColumnStretch(1, 1);
        g->setAlignment(Qt::AlignTop);
        sectionsLayout_->addWidget(holder);
        return g;
    }

    void addDescription(const QString& text) {
        auto* desc = new QLabel(text, this);
        desc->setObjectName(optName(kind_, QStringLiteral("description")));
        desc->setAlignment(Qt::AlignCenter);
        desc->setFixedHeight(60);
        auto* holder = new QHBoxLayout();
        holder->setContentsMargins(9, 0, 5, 0);
        holder->addWidget(desc);
        sectionsLayout_->insertLayout(0, holder);
    }

    void finish(const QString& primaryLabel, std::function<void()> save, std::function<void()> reset,
                std::function<void()> apply) {
        sectionsLayout_->addStretch(1);
        editMenu_->addAction("Save Settings", this, [save] { if (save) save(); });
        editMenu_->addAction("Reset Settings", this, [reset] { if (reset) reset(); });
        helpMenu_->addAction("Help on " + windowTitle(), this, [this] {
            QMessageBox::information(this, windowTitle(), windowTitle());
        });

        auto* buttons = new QWidget(this);
        buttons->setObjectName(QStringLiteral("uvOptionButtons"));
        auto* row = new QHBoxLayout(buttons);
        row->setContentsMargins(4, 4, 4, 7);
        row->setSpacing(3);
        auto makeButton = [buttons, row](const QString& text, const QString& name) {
            auto* b = new QPushButton(text, buttons);
            b->setObjectName(name);
            b->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
            b->setFixedHeight(24);
            row->addWidget(b, 1);
            return b;
        };
        auto* primary = makeButton(primaryLabel, optName(kind_, QStringLiteral("primary")));
        auto* applyButton = makeButton("Apply", optName(kind_, QStringLiteral("apply")));
        auto* closeButton = makeButton("Close", optName(kind_, QStringLiteral("close")));
        connect(primary, &QPushButton::clicked, this, [apply, this] {
            if (apply) apply();
            close();
        });
        connect(applyButton, &QPushButton::clicked, this, [apply] { if (apply) apply(); });
        connect(closeButton, &QPushButton::clicked, this, &QDialog::close);
        auto* outer = qobject_cast<QVBoxLayout*>(layout());
        if (outer) outer->addWidget(buttons);
    }

    void run(const QString& command, const QJsonObject& call) {
        if (runner_) runner_(command, call);
        else {
            az::exec(command, call);
            Host::get()->poke();
        }
    }

    QMenuBar* menuBar() const { return menuBar_; }
    QString kind() const { return kind_; }

private:
    QString kind_, title_;
    std::function<void(const QString&, const QJsonObject&)> runner_;
    QMenuBar* menuBar_ = nullptr;
    QMenu* editMenu_ = nullptr;
    QMenu* helpMenu_ = nullptr;
    QVBoxLayout* sectionsLayout_ = nullptr;
};

void connectUvSet(QCheckBox* create, QLabel* label, QLineEdit* field) {
    auto sync = [create, label, field] {
        const bool on = create->isChecked();
        if (label) label->setEnabled(on);
        field->setEnabled(on);
    };
    sync();
    QObject::connect(create, &QCheckBox::toggled, field, [sync](bool) { sync(); });
}

QGridLayout* addUvSetSection(OptionDialog* d, const QString& kind, const QString& checkLabel, const QString& fieldLabel,
                             QCheckBox*& createOut, QLineEdit*& nameOut, QLabel*& labelOut) {
    QGridLayout* grid = d->addSection("UV Set");
    auto* create = makeCheck(checkLabel, optName(kind, "createNew"), d, false);
    addRow(grid, d, QString(), create);
    QLabel* l = nullptr;
    auto* field = makeText(optName(kind, "uvSetName"), d, "uvSet1");
    field->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    addRow(grid, d, fieldLabel, field, true, &l);
    connectUvSet(create, l, field);
    createOut = create;
    nameOut = field;
    labelOut = l;
    return grid;
}

} // namespace

const QVector<UvMappingDef>& uv_mapping_defs() {
    static const QVector<UvMappingDef> defs{
        {"UVPlanarProjection", "Planar Mapping", "planar", "polyProjection", R"({"type":"planar"})"},
        {"UVAutomaticProjection", "Automatic Mapping", "auto", "polyAutoProjection", "{}"},
        {"UVCylindricProjection", "Cylindrical Mapping", "cylindrical", "polyProjection", R"({"type":"cylindrical"})"},
        {"UVSphericalProjection", "Spherical Mapping", "spherical", "polyProjection", R"({"type":"spherical"})"},
        {"UVCameraBasedProjection", "Camera Based Mapping", "camera", "polyProjection", R"({"type":"planar","mapDirection":"c"})"},
        {"UVNormalBasedProjection", "Normal Based Mapping", "normal", "polyProjection", R"({"type":"planar","mapDirection":"n"})"},
        {"UVContourStretchProjection", "Contour Stretch Mapping", "contour", "polyContourProjection", "{}"},
    };
    return defs;
}

const UvMappingDef* uv_mapping_def(const QString& name) {
    for (const UvMappingDef& d : uv_mapping_defs())
        if (name == d.name) return &d;
    return nullptr;
}

// The call an option window builds from its saved settings. With only_if_saved, an untouched window contributes no
// flags, so the plain command keeps its own defaults (Best plane for Planar, for example). Camera mode resolves the
// current view camera even with fresh preferences, so the plain action matches the option window on the same faces.
QJsonObject uv_mapping_saved_call(const QString& kind, bool only_if_saved) {
    QSettings s;
    s.beginGroup("uvMappingOptions/" + kind);
    if (only_if_saved && s.childKeys().isEmpty() && kind != "camera") return {};
    QJsonObject call;
    const bool create = savedBool(s, "createNewMap", false);
    auto add_uv_set = [&](const QString& fallback) {
        call["createNewMap"] = create;
        if (create) {
            const QString name = savedString(s, "uvSetName", fallback).trimmed();
            call["uvSetName"] = name.isEmpty() ? fallback : name;
        }
    };
    auto camera_name = [] {
        QString cam = ask("lookThru").toString();
        return cam.isEmpty() ? QStringLiteral("persp") : cam;
    };
    if (kind == "auto") {
        call["planes"] = savedInt(s, "planes", 6);
        call["optimize"] = savedInt(s, "optimize", 1);
        call["insertBeforeDeformers"] = savedBool(s, "insertBeforeDeformers", true);
        call["projectBothDirections"] = savedBool(s, "projectBothDirections", false);
        call["loadProjection"] = savedBool(s, "loadProjection", false);
        call["projectionObject"] = savedString(s, "projectionObject", QString()).trimmed();
        call["layout"] = savedInt(s, "layout", 2);
        call["layoutMethod"] = savedInt(s, "layoutMethod", 0);
        call["scaleMode"] = savedInt(s, "scaleMode", 1);
        call["percentageSpace"] = savedDouble(s, "percentageSpace", 0.2);
        add_uv_set("uvSet1");
    } else if (kind == "camera") {
        call["type"] = "planar";
        call["mapDirection"] = "c";
        call["camera"] = camera_name();
        add_uv_set("uvSet1");
    } else if (kind == "contour") {
        call["method"] = savedInt(s, "method", 0);
        for (int i = 0; i < 4; ++i) {
            call[QString("smoothness%1").arg(i)] = savedDouble(s, QString("smoothness%1").arg(i), 0.0);
            call[QString("offset%1").arg(i)] = savedDouble(s, QString("offset%1").arg(i), 0.0);
        }
        call["userDefinedCorners"] = savedBool(s, "userDefinedCorners", false);
        call["insertBeforeDeformers"] = savedBool(s, "insertBeforeDeformers", true);
        add_uv_set("uvSet1");
    } else if (kind == "normal") {
        call["type"] = "planar";
        call["mapDirection"] = "n";
        call["keepImageRatio"] = savedBool(s, "keepRatio", true);
        call["insertBeforeDeformers"] = savedBool(s, "insertBeforeDeformers", true);
        add_uv_set("uvSet");
    } else if (kind == "cylindrical" || kind == "spherical") {
        call["type"] = kind;
        call["smartFit"] = true;
        call["insertBeforeDeformers"] = savedBool(s, "insertBeforeDeformers", true);
        add_uv_set("uvSet1");
    } else if (kind == "planar") {
        call["type"] = "planar";
        if (savedInt(s, "fitTo", 1) == 0) {
            call["mapDirection"] = "b";
        } else {
            const int dir = savedInt(s, "projectFrom", 0);
            const char* md = dir == 1 ? "y" : dir == 2 ? "z" : dir == 3 ? "c" : "x";
            call["mapDirection"] = md;
            if (QString(md) == "c") call["camera"] = camera_name();
        }
        call["keepImageRatio"] = savedBool(s, "keepRatio", false);
        call["insertBeforeDeformers"] = savedBool(s, "insertBeforeDeformers", true);
        add_uv_set("uvSet1");
    }
    call["constructionHistory"] = ask("constructionHistory", QJsonObject{{"query", true}}).toBool();
    return call;
}

QJsonObject uv_layout_saved_call() {
    QSettings s;
    s.beginGroup("options/u3dLayout");
    QString method = setting_string(s, "method", "unfold3D");
    if (method.compare("legacy", Qt::CaseInsensitive) != 0) method = "unfold3D";
    const bool fix = setting_bool(s, "fixNonManifold", false);
    const int resolution = std::clamp(setting_int(s, "resolution", 256), 32, 8192);
    const int iterations = std::clamp(setting_int(s, "mutations", 1), 1, 10);
    const bool separate = setting_bool(s, "multiObject", false);
    const bool stack = setting_bool(s, "stackSimilar", false);
    const int pre_rotate = std::clamp(setting_int(s, "preRotateMode", 0), 0, 5);
    const int pre_scale = std::clamp(setting_int(s, "preScaleMode", 1), 0, 2);
    const bool translate = setting_bool(s, "translate", true);
    bool rotate = setting_bool(s, "rotateShells", s.contains("rotateShells") ? false : setting_double(s, "rotateStep", 90.0) != 0.0);
    const double rotate_step = std::clamp(setting_double(s, "rotateStep", 90.0), 0.0, 360.0);
    const double rotate_min = std::clamp(setting_double(s, "rotateMin", 0.0), 0.0, 360.0);
    const double rotate_max = std::clamp(setting_double(s, "rotateMax", 360.0), 0.0, 360.0);
    if (rotate_step <= 0.0 || rotate_max <= 0.0) rotate = false;
    const int map_size = std::clamp(setting_int(s, "textureMapSize", 1024), 1, 65536);
    const int pad_units = setting_int(s, "paddingUnits", 0) == 1 ? 1 : 0;
    const double shell_padding = setting_double(s, "shellPadding", 0.0);
    const double tile_padding = setting_double(s, "tilePadding", 0.0);
    double spacing;
    double margin;
    if (s.contains("shellPadding")) {
        const double px = pad_units == 0 ? double(map_size) : 1.0;
        spacing = std::max(0.0, shell_padding) / px;
        margin = std::max(0.0, tile_padding) / px;
    } else if (s.contains("shellSpacing")) {
        spacing = std::max(0.0, setting_double(s, "shellSpacing", 0.0039));
        margin = std::max(0.0, setting_double(s, "tileMargin", spacing));
    } else {
        spacing = 0.0;
        margin = 0.0;
    }
    const int assign = std::clamp(setting_int(s, "tileAssignMode", 0), 0, 1);
    const int tile_u = std::clamp(setting_int(s, "tileU", 1), 1, 100);
    const int tile_v = std::clamp(setting_int(s, "tileV", 1), 1, 100);
    int region_i = std::clamp(setting_int(s, "packingRegion", -1), -1, int(layout_regions().size()));
    QJsonArray box;
    if (region_i < 0) {
        // A saved packBox from the older option box, in Umin Umax Vmin Vmax order.
        const QString raw = s.value("packBox").toString();
        QJsonArray parsed = parse(raw).toArray();
        if (parsed.size() != 4 && parsed.size() == 1) parsed = parsed[0].toArray();
        if (parsed.size() == 4) {
            double n[4] = {parsed[0].toDouble(), parsed[1].toDouble(), parsed[2].toDouble(), parsed[3].toDouble()};
            box = QJsonArray{std::min(n[0], n[1]), std::max(n[0], n[1]), std::min(n[2], n[3]), std::max(n[2], n[3])};
        } else {
            region_i = 0;
        }
    }
    if (region_i >= 0 && box.isEmpty()) {
        if (region_i < layout_regions().size()) {
            const LayoutRegion& r = layout_regions()[region_i];
            box = QJsonArray{r.u0, r.u1, r.v0, r.v1};
        } else {
            const double u0 = setting_double(s, "uMin", 0.0);
            const double u1 = setting_double(s, "uMax", 1.0);
            const double v0 = setting_double(s, "vMin", 0.0);
            const double v1 = setting_double(s, "vMax", 1.0);
            box = QJsonArray{std::min(u0, u1), std::max(u0, u1), std::min(v0, v1), std::max(v0, v1)};
        }
    }
    const int scale_mode = std::clamp(setting_int(s, "layoutScaleMode", 1), 0, 2);
    QJsonObject call;
    call["method"] = method;
    call["fixNonManifold"] = fix;
    call["resolution"] = resolution;
    call["mutations"] = iterations;
    call["multiObject"] = separate;
    call["stackSimilar"] = stack;
    call["preRotateMode"] = pre_rotate;
    call["preScaleMode"] = pre_scale;
    call["translate"] = translate;
    call["rotateStep"] = rotate ? rotate_step : 0.0;
    call["rotateMin"] = rotate_min;
    call["rotateMax"] = rotate_max;
    call["shellSpacing"] = spacing;
    call["tileMargin"] = margin;
    call["packBox"] = box;
    call["tileAssignMode"] = assign;
    call["tileU"] = tile_u;
    call["tileV"] = tile_v;
    call["layoutScaleMode"] = scale_mode;
    s.endGroup();
    return call;
}

void uv_run_mapping_name(const QString& name, const QJsonArray& args,
                         std::function<void(const QString&, const QJsonObject&)> runner) {
    const UvMappingDef* d = uv_mapping_def(name);
    if (!d) return;
    QJsonObject call = parse(QString::fromUtf8(d->fixed)).toObject();
    const QJsonObject saved = uv_mapping_saved_call(d->kind, true);
    for (auto it = saved.begin(); it != saved.end(); ++it) call[it.key()] = it.value();
    if (!call.contains("constructionHistory"))
        call["constructionHistory"] = ask("constructionHistory", QJsonObject{{"query", true}}).toBool();
    if (!args.isEmpty()) call["args"] = args;
    if (runner) runner(d->command, call);
    else {
        az::exec(d->command, call);
        Host::get()->poke();
    }
}

bool open_uv_mapping_options(QWidget* parent, const QString& kind, const QPoint& at,
                             std::function<void(const QString&, const QJsonObject&)> runner) {
    QWidget* owner = parent ? parent->window() : main_window_widget();
    auto* d = new OptionDialog(owner, kind, QString(), std::move(runner));
    d->setProperty("uvMappingOptionKind", kind);

    if (kind == "auto") {
        d->setWindowTitle("Automatic Mapping Options");
        QGridLayout* grid = d->addSection("Mapping Settings");

        auto* planes = new OptionCombo(d);
        planes->setObjectName(optName(kind, "planes"));
        for (int n : {3, 4, 5, 6, 8, 12}) planes->addItem(QString::number(n), n);
        fitOptionCombo(planes, 60);
        addRow(grid, d, "Planes:", planes);

        auto* optimizeGroup = new QButtonGroup(d);
        auto* less = makeRadio("Less distortion", optName(kind, "optimizeLess"), d, optimizeGroup);
        auto* fewer = makeRadio("Fewer pieces", optName(kind, "optimizeFewer"), d, optimizeGroup);
        addRow(grid, d, "Optimize for:", less);
        addRow(grid, d, QString(), fewer);

        auto* insertBefore = makeCheck("Insert projection before deformers", optName(kind, "insertBefore"), d, true);
        addRow(grid, d, QString(), insertBefore);

        grid = d->addSection("Projection");
        auto* loadProjection = makeCheck("Load projection", optName(kind, "loadProjection"), d, false);
        addRow(grid, d, QString(), loadProjection);
        QLabel* projectionObjectLabel = nullptr;
        auto* projectionObject = makeText(optName(kind, "projectionObject"), d, QString());
        projectionObject->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
        addRow(grid, d, "Projection object:", projectionObject, true, &projectionObjectLabel);
        auto* projectBoth = makeCheck("Project both directions", optName(kind, "projectBoth"), d, false);
        addRow(grid, d, QString(), projectBoth);
        auto* loadSelected = new QPushButton("Load Selected", d);
        loadSelected->setObjectName(optName(kind, "loadSelected"));
        loadSelected->setFixedSize(185, 24);
        auto* loadRow = new QWidget(d);
        auto* loadLayout = new QHBoxLayout(loadRow);
        loadLayout->setContentsMargins(28, 2, 0, 0);
        loadLayout->addWidget(loadSelected);
        loadLayout->addStretch(1);
        addRow(grid, d, QString(), loadRow, true);

        grid = d->addSection("Layout");
        auto* shellLayout = new OptionCombo(d);
        shellLayout->setObjectName(optName(kind, "shellLayout"));
        for (auto [label, value] : {std::pair{"Overlap", 0}, {"Along U", 1}, {"Into square", 2}, {"Tile", 3}})
            shellLayout->addItem(label, value);
        fitOptionCombo(shellLayout, 100);
        addRow(grid, d, "Shell layout:", shellLayout);
        auto* scaleGroup = new QButtonGroup(d);
        auto* scaleNone = makeRadio("None", optName(kind, "scaleNone"), d, scaleGroup);
        auto* scaleUniform = makeRadio("Uniform", optName(kind, "scaleUniform"), d, scaleGroup);
        auto* scaleStretch = makeRadio("Stretch to square", optName(kind, "scaleStretch"), d, scaleGroup);
        addRow(grid, d, "Scale mode:", scaleNone);
        addRow(grid, d, QString(), scaleUniform);
        addRow(grid, d, QString(), scaleStretch);
        auto* stackGroup = new QButtonGroup(d);
        auto* stackBox = makeRadio("Bounding box", optName(kind, "stackBox"), d, stackGroup);
        auto* stackShape = makeRadio("Shape", optName(kind, "stackShape"), d, stackGroup);
        addRow(grid, d, "Shell stacking:", stackBox);
        addRow(grid, d, QString(), stackShape);

        grid = d->addSection("Shell Spacing");
        auto* spacingPreset = new OptionCombo(d);
        spacingPreset->setObjectName(optName(kind, "spacingPreset"));
        for (auto [label, value] : {std::pair{"32 Map", 3.2}, {"64 Map", 1.6}, {"128 Map", 0.8}, {"256 Map", 0.4},
                                    {"512 Map", 0.2}, {"1024 Map", 0.1}})
            spacingPreset->addItem(label, value);
        fitOptionCombo(spacingPreset, 88);
        addRow(grid, d, "Spacing presets:", spacingPreset);
        auto* spaceField = makeField(optName(kind, "percentageSpace"), d, 0.2, 0.0, 5.0, 62);
        auto* spaceSlider = makeSlider(optName(kind, "percentageSlider"), d, 0, 500, 20);
        auto* spaceRow = new QWidget(d);
        auto* spaceLayout = new QHBoxLayout(spaceRow);
        spaceLayout->setContentsMargins(0, 0, 0, 0);
        spaceLayout->setSpacing(8);
        spaceLayout->addWidget(spaceField);
        spaceLayout->addWidget(spaceSlider, 1);
        addRow(grid, d, "Percentage space:", spaceRow, true);

        QCheckBox* createNew = nullptr;
        QLineEdit* uvSetName = nullptr;
        QLabel* uvSetLabel = nullptr;
        addUvSetSection(d, kind, "Create new UV set", "UV set name:", createNew, uvSetName, uvSetLabel);

        auto defaults = [=] {
            planes->setCurrentIndex(planes->findData(6));
            fewer->setChecked(true);
            insertBefore->setChecked(true);
            loadProjection->setChecked(false);
            projectionObject->clear();
            projectBoth->setChecked(false);
            shellLayout->setCurrentIndex(shellLayout->findData(2));
            scaleUniform->setChecked(true);
            stackBox->setChecked(true);
            spacingPreset->setCurrentIndex(spacingPreset->findData(0.2));
            spaceField->setValue(0.2);
            spaceSlider->setValue(20);
            createNew->setChecked(false);
            uvSetName->setText("uvSet1");
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/auto");
            const int p = s.value("planes", 6).toInt();
            int pi = planes->findData(p);
            if (pi < 0) pi = planes->findData(6);
            planes->setCurrentIndex(pi);
            (s.value("optimize", 1).toInt() == 0 ? less : fewer)->setChecked(true);
            insertBefore->setChecked(s.value("insertBeforeDeformers", true).toBool());
            loadProjection->setChecked(s.value("loadProjection", false).toBool());
            projectionObject->setText(s.value("projectionObject", QString()).toString());
            projectBoth->setChecked(s.value("projectBothDirections", false).toBool());
            const int l = s.value("layout", 2).toInt();
            int li = shellLayout->findData(l);
            shellLayout->setCurrentIndex(li < 0 ? shellLayout->findData(2) : li);
            const int sm = s.value("scaleMode", 1).toInt();
            (sm == 0 ? scaleNone : sm == 2 ? scaleStretch : scaleUniform)->setChecked(true);
            (s.value("layoutMethod", 0).toInt() == 1 ? stackShape : stackBox)->setChecked(true);
            const double preset = s.value("spacingPreset", 0.2).toDouble();
            int si = spacingPreset->findData(preset);
            if (si < 0) si = spacingPreset->findData(0.2);
            spacingPreset->setCurrentIndex(si);
            const double ps = s.value("percentageSpace", 0.2).toDouble();
            spaceField->setValue(ps);
            spaceSlider->setValue(qRound(ps * 100.0));
            createNew->setChecked(s.value("createNewMap", false).toBool());
            uvSetName->setText(s.value("uvSetName", "uvSet1").toString());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/auto");
            s.setValue("planes", planes->currentData().toInt());
            s.setValue("optimize", fewer->isChecked() ? 1 : 0);
            s.setValue("insertBeforeDeformers", insertBefore->isChecked());
            s.setValue("loadProjection", loadProjection->isChecked());
            s.setValue("projectionObject", projectionObject->text());
            s.setValue("projectBothDirections", projectBoth->isEnabled() && projectBoth->isChecked());
            s.setValue("layout", shellLayout->currentData().toInt());
            s.setValue("scaleMode", scaleNone->isChecked() ? 0 : scaleStretch->isChecked() ? 2 : 1);
            s.setValue("layoutMethod", stackShape->isChecked() ? 1 : 0);
            s.setValue("spacingPreset", spacingPreset->currentData().toDouble());
            s.setValue("percentageSpace", spaceField->value());
            s.setValue("createNewMap", createNew->isChecked());
            s.setValue("uvSetName", uvSetName->text());
        };
        auto apply = [=] {
            save();
            d->run("polyAutoProjection", uv_mapping_saved_call("auto", false));
        };

        auto syncProjection = [=] {
            const bool on = loadProjection->isChecked();
            projectionObjectLabel->setEnabled(on);
            projectionObject->setEnabled(on);
            projectBoth->setEnabled(on);
            loadSelected->setEnabled(on);
        };
        QObject::connect(loadProjection, &QCheckBox::toggled, d, [syncProjection](bool) { syncProjection(); });
        QObject::connect(loadSelected, &QPushButton::clicked, d, [projectionObject] {
            const QJsonArray sel = ask("ls", QJsonObject{{"selection", true}, {"objectsOnly", true}}).toArray();
            if (!sel.isEmpty()) projectionObject->setText(sel.first().toString());
        });
        QObject::connect(spacingPreset, QOverload<int>::of(&QComboBox::activated), d, [=](int) {
            spaceField->setValue(spacingPreset->currentData().toDouble());
        });
        QObject::connect(spaceSlider, &QSlider::valueChanged, d, [=](int v) {
            const double val = v / 100.0;
            if (qAbs(spaceField->value() - val) > 0.00005) spaceField->setValue(val);
        });
        QObject::connect(spaceField, QOverload<double>::of(&QDoubleSpinBox::valueChanged), d, [=](double v) {
            const int iv = qRound(v * 100.0);
            if (spaceSlider->value() != iv) spaceSlider->setValue(iv);
        });

        load(true);
        syncProjection();
        d->finish("Project", save, [=] {
            QSettings().remove("uvMappingOptions/auto");
            load(false);
        }, apply);
        d->resize(685, 688);
    } else if (kind == "camera") {
        d->setWindowTitle("Camera-Based UV Options");
        QGridLayout* grid = d->addSection("Settings");
        QCheckBox* createNew = nullptr;
        QLineEdit* uvSetName = nullptr;
        QLabel* uvSetLabel = nullptr;
        createNew = makeCheck("Create new UV Set", optName(kind, "createNew"), d, false);
        addRow(grid, d, QString(), createNew);
        uvSetName = makeText(optName(kind, "uvSetName"), d, "uvSet1");
        uvSetName->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
        QLabel* label = nullptr;
        addRow(grid, d, "UV Set name:", uvSetName, true, &label);
        connectUvSet(createNew, label, uvSetName);
        uvSetLabel = label;

        auto defaults = [=] {
            createNew->setChecked(false);
            uvSetName->setText("uvSet1");
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/camera");
            createNew->setChecked(s.value("createNewMap", false).toBool());
            uvSetName->setText(s.value("uvSetName", "uvSet1").toString());
            uvSetLabel->setEnabled(createNew->isChecked());
            uvSetName->setEnabled(createNew->isChecked());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/camera");
            s.setValue("createNewMap", createNew->isChecked());
            s.setValue("uvSetName", uvSetName->text());
        };
        auto apply = [=] {
            save();
            d->run("polyProjection", uv_mapping_saved_call("camera", false));
        };
        load(true);
        d->finish("Apply and Close", save, [=] {
            QSettings().remove("uvMappingOptions/camera");
            load(false);
        }, apply);
        d->resize(547, 352);
    } else if (kind == "contour") {
        d->setWindowTitle("Contour Stretch Projection Options");
        QGridLayout* grid = d->addSection("Projection Manipulator");
        auto* methodGroup = new QButtonGroup(d);
        auto* walk = makeRadio("Walk Contours", optName(kind, "methodWalk"), d, methodGroup);
        auto* nurbs = makeRadio("NURBS Projection", optName(kind, "methodNurbs"), d, methodGroup);
        addRow(grid, d, "Method:", walk);
        addRow(grid, d, QString(), nurbs);
        QVector<QDoubleSpinBox*> smooth;
        QVector<QDoubleSpinBox*> offset;
        for (int i = 0; i < 4; ++i) {
            auto* f = makeField(optName(kind, QString("smoothness%1").arg(i)), d, 0.0, -1000.0, 1000.0, 80);
            addRow(grid, d, QString("Smoothness %1:").arg(i), f);
            smooth.append(f);
        }
        for (int i = 0; i < 4; ++i) {
            auto* f = makeField(optName(kind, QString("offset%1").arg(i)), d, 0.0, -1000.0, 1000.0, 80);
            addRow(grid, d, QString("Offset %1:").arg(i), f);
            offset.append(f);
        }
        auto* userCorners = makeCheck("User defined corner vertices", optName(kind, "userCorners"), d, false);
        addRow(grid, d, QString(), userCorners);
        auto* insertBefore = makeCheck("Insert projection before deformers", optName(kind, "insertBefore"), d, true);
        addRow(grid, d, QString(), insertBefore);

        QCheckBox* createNew = nullptr;
        QLineEdit* uvSetName = nullptr;
        QLabel* uvSetLabel = nullptr;
        addUvSetSection(d, kind, "Create new UV Set", "UV Set name:", createNew, uvSetName, uvSetLabel);

        auto defaults = [=] {
            walk->setChecked(true);
            for (auto* f : smooth) f->setValue(0.0);
            for (auto* f : offset) f->setValue(0.0);
            userCorners->setChecked(false);
            insertBefore->setChecked(true);
            createNew->setChecked(false);
            uvSetName->setText("uvSet1");
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/contour");
            (s.value("method", 0).toInt() == 1 ? nurbs : walk)->setChecked(true);
            for (int i = 0; i < 4; ++i) {
                smooth[i]->setValue(s.value(QString("smoothness%1").arg(i), 0.0).toDouble());
                offset[i]->setValue(s.value(QString("offset%1").arg(i), 0.0).toDouble());
            }
            userCorners->setChecked(s.value("userDefinedCorners", false).toBool());
            insertBefore->setChecked(s.value("insertBeforeDeformers", true).toBool());
            createNew->setChecked(s.value("createNewMap", false).toBool());
            uvSetName->setText(s.value("uvSetName", "uvSet1").toString());
            uvSetLabel->setEnabled(createNew->isChecked());
            uvSetName->setEnabled(createNew->isChecked());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/contour");
            s.setValue("method", nurbs->isChecked() ? 1 : 0);
            for (int i = 0; i < 4; ++i) {
                s.setValue(QString("smoothness%1").arg(i), smooth[i]->value());
                s.setValue(QString("offset%1").arg(i), offset[i]->value());
            }
            s.setValue("userDefinedCorners", userCorners->isChecked());
            s.setValue("insertBeforeDeformers", insertBefore->isChecked());
            s.setValue("createNewMap", createNew->isChecked());
            s.setValue("uvSetName", uvSetName->text());
        };
        auto apply = [=] {
            save();
            d->run("polyContourProjection", uv_mapping_saved_call("contour", false));
        };
        load(true);
        d->finish("Project", save, [=] {
            QSettings().remove("uvMappingOptions/contour");
            load(false);
        }, apply);
        d->resize(624, 464);
    } else if (kind == "normal") {
        d->setWindowTitle("Normal-Based Projection Options");
        d->addDescription("Creates a planar projection based on the average\n"
                          "vector of the face normals in the active selection.\n"
                          "Avoid backface selections for best results");
        QGridLayout* grid = d->addSection("Settings");
        auto* keepRatio = makeCheck("Keep Ratio", optName(kind, "keepRatio"), d, true);
        auto* insertBefore = makeCheck("Insert projection before deformers", optName(kind, "insertBefore"), d, true);
        addRow(grid, d, QString(), keepRatio);
        addRow(grid, d, QString(), insertBefore);

        QCheckBox* createNew = nullptr;
        QLineEdit* uvSetName = nullptr;
        QLabel* uvSetLabel = nullptr;
        addUvSetSection(d, kind, "Create new UV set", "UV Set name:", createNew, uvSetName, uvSetLabel);
        uvSetName->setText("uvSet");

        auto defaults = [=] {
            keepRatio->setChecked(true);
            insertBefore->setChecked(true);
            createNew->setChecked(false);
            uvSetName->setText("uvSet");
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/normal");
            keepRatio->setChecked(s.value("keepRatio", true).toBool());
            insertBefore->setChecked(s.value("insertBeforeDeformers", true).toBool());
            createNew->setChecked(s.value("createNewMap", false).toBool());
            uvSetName->setText(s.value("uvSetName", "uvSet").toString());
            uvSetLabel->setEnabled(createNew->isChecked());
            uvSetName->setEnabled(createNew->isChecked());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/normal");
            s.setValue("keepRatio", keepRatio->isChecked());
            s.setValue("insertBeforeDeformers", insertBefore->isChecked());
            s.setValue("createNewMap", createNew->isChecked());
            s.setValue("uvSetName", uvSetName->text());
        };
        auto apply = [=] {
            save();
            d->run("polyProjection", uv_mapping_saved_call("normal", false));
        };
        load(true);
        d->finish("Apply and Close", save, [=] {
            QSettings().remove("uvMappingOptions/normal");
            load(false);
        }, apply);
        d->resize(545, 348);
    } else if (kind == "cylindrical" || kind == "spherical") {
        const bool cyl = kind == "cylindrical";
        d->setWindowTitle(cyl ? "Cylindrical Projection Options" : "Spherical Projection Options");
        QGridLayout* grid = d->addSection("Projection Manipulator");
        auto* insertBefore = makeCheck("Insert projection before deformers", optName(kind, "insertBefore"), d, true);
        addRow(grid, d, QString(), insertBefore);
        QCheckBox* createNew = nullptr;
        QLineEdit* uvSetName = nullptr;
        QLabel* uvSetLabel = nullptr;
        addUvSetSection(d, kind, "Create new UV Set", "UV Set name:", createNew, uvSetName, uvSetLabel);

        auto defaults = [=] {
            insertBefore->setChecked(true);
            createNew->setChecked(false);
            uvSetName->setText("uvSet1");
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/" + kind);
            insertBefore->setChecked(s.value("insertBeforeDeformers", true).toBool());
            createNew->setChecked(s.value("createNewMap", false).toBool());
            uvSetName->setText(s.value("uvSetName", "uvSet1").toString());
            uvSetLabel->setEnabled(createNew->isChecked());
            uvSetName->setEnabled(createNew->isChecked());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/" + kind);
            s.setValue("insertBeforeDeformers", insertBefore->isChecked());
            s.setValue("createNewMap", createNew->isChecked());
            s.setValue("uvSetName", uvSetName->text());
        };
        auto apply = [=] {
            save();
            d->run("polyProjection", uv_mapping_saved_call(kind, false));
        };
        load(true);
        d->finish("Project", save, [=] {
            QSettings().remove("uvMappingOptions/" + kind);
            load(false);
        }, apply);
        d->resize(cyl ? 551 : 542, cyl ? 345 : 347);
    } else if (kind == "planar") {
        d->setWindowTitle("Planar Projection Options");
        QGridLayout* grid = d->addSection("Projection Manipulator");
        auto* fitGroup = new QButtonGroup(d);
        auto* fitBest = makeRadio("Best plane", optName(kind, "fitBestPlane"), d, fitGroup);
        auto* fitBox = makeRadio("Bounding box", optName(kind, "fitBoundingBox"), d, fitGroup);
        addRow(grid, d, "Fit projection to:", fitBest);
        addRow(grid, d, QString(), fitBox);
        auto* sep1 = new QFrame(d);
        sep1->setObjectName(QStringLiteral("uvOptionSeparator"));
        sep1->setFrameShape(QFrame::HLine);
        sep1->setFixedHeight(1);
        addRow(grid, d, QString(), sep1, true);
        auto* dirGroup = new QButtonGroup(d);
        auto* dirX = makeRadio("X axis", optName(kind, "dirX"), d, dirGroup);
        auto* dirY = makeRadio("Y axis", optName(kind, "dirY"), d, dirGroup);
        auto* dirZ = makeRadio("Z axis", optName(kind, "dirZ"), d, dirGroup);
        auto* dirCam = makeRadio("Camera", optName(kind, "dirCamera"), d, dirGroup);
        QLabel* dirLabel = nullptr;
        addRow(grid, d, "Project from:", dirX, false, &dirLabel);
        addRow(grid, d, QString(), dirY);
        addRow(grid, d, QString(), dirZ);
        addRow(grid, d, QString(), dirCam);
        auto* sep2 = new QFrame(d);
        sep2->setObjectName(QStringLiteral("uvOptionSeparator"));
        sep2->setFrameShape(QFrame::HLine);
        sep2->setFixedHeight(1);
        addRow(grid, d, QString(), sep2, true);
        auto* keepRatio = makeCheck("Keep image width/height ratio", optName(kind, "keepRatio"), d, false);
        addRow(grid, d, QString(), keepRatio);
        auto* insertBefore = makeCheck("Insert projection before deformers", optName(kind, "insertBefore"), d, true);
        addRow(grid, d, QString(), insertBefore);

        QCheckBox* createNew = nullptr;
        QLineEdit* uvSetName = nullptr;
        QLabel* uvSetLabel = nullptr;
        addUvSetSection(d, kind, "Create new UV Set", "UV Set name:", createNew, uvSetName, uvSetLabel);

        auto syncFit = [=] {
            const bool on = fitBox->isChecked();
            dirLabel->setEnabled(on);
            for (QRadioButton* r : {dirX, dirY, dirZ, dirCam}) r->setEnabled(on);
        };
        QObject::connect(fitBox, &QRadioButton::toggled, d, [syncFit](bool on) { if (on) syncFit(); });
        QObject::connect(fitBest, &QRadioButton::toggled, d, [syncFit](bool on) { if (on) syncFit(); });

        auto defaults = [=] {
            fitBox->setChecked(true);
            dirX->setChecked(true);
            keepRatio->setChecked(false);
            insertBefore->setChecked(true);
            createNew->setChecked(false);
            uvSetName->setText("uvSet1");
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/planar");
            (s.value("fitTo", 1).toInt() == 0 ? fitBest : fitBox)->setChecked(true);
            const int dir = s.value("projectFrom", 0).toInt();
            (dir == 1 ? dirY : dir == 2 ? dirZ : dir == 3 ? dirCam : dirX)->setChecked(true);
            keepRatio->setChecked(s.value("keepRatio", false).toBool());
            insertBefore->setChecked(s.value("insertBeforeDeformers", true).toBool());
            createNew->setChecked(s.value("createNewMap", false).toBool());
            uvSetName->setText(s.value("uvSetName", "uvSet1").toString());
            uvSetLabel->setEnabled(createNew->isChecked());
            uvSetName->setEnabled(createNew->isChecked());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/planar");
            s.setValue("fitTo", fitBox->isChecked() ? 1 : 0);
            s.setValue("projectFrom", dirY->isChecked() ? 1 : dirZ->isChecked() ? 2 : dirCam->isChecked() ? 3 : 0);
            s.setValue("keepRatio", keepRatio->isChecked());
            s.setValue("insertBeforeDeformers", insertBefore->isChecked());
            s.setValue("createNewMap", createNew->isChecked());
            s.setValue("uvSetName", uvSetName->text());
        };
        auto apply = [=] {
            save();
            d->run("polyProjection", uv_mapping_saved_call("planar", false));
        };
        load(true);
        syncFit();
        d->finish("Project", save, [=] {
            QSettings().remove("uvMappingOptions/planar");
            load(false);
            syncFit();
        }, apply);
        d->resize(545, 397);
    } else if (kind == "layout") {
        d->setWindowTitle("Layout UVs Options");
        d->setSectionSpacing(3);
        QGridLayout* top = d->addTopGrid();
        auto* methodGroup = new QButtonGroup(d);
        auto* methodUnfold = makeRadio("Unfold3D", optName(kind, "methodUnfold3D"), d, methodGroup);
        auto* methodLegacy = makeRadio("Legacy", optName(kind, "methodLegacy"), d, methodGroup);
        addRow(top, d, "Method", methodUnfold);
        addRow(top, d, QString(), methodLegacy);

        QGridLayout* grid = d->addSection("Settings");
        auto* fixNonManifold = makeCheck("Fix non-manifold geometry", optName(kind, "fixNonManifold"), d, false);
        fixNonManifold->setToolTip("Clean non-manifold geometry before laying out the UVs.");
        addRow(grid, d, QString(), fixNonManifold);

        grid = d->addSection("Pack Settings");
        auto* resolution = makeIntField(optName(kind, "resolution"), d, 256, 32, 8192, 68);
        auto* resolutionSlider = makeSlider(optName(kind, "resolutionSlider"), d, 32, 8192, 256);
        auto* resolutionRow = new QWidget(d);
        auto* resolutionLayout = new QHBoxLayout(resolutionRow);
        resolutionLayout->setContentsMargins(0, 0, 0, 0);
        resolutionLayout->setSpacing(8);
        resolutionLayout->addWidget(resolution);
        resolutionLayout->addWidget(resolutionSlider, 1);
        QLabel* resolutionLabel = nullptr;
        addRow(grid, d, "Packing Resolution:", resolutionRow, true, &resolutionLabel);
        if (resolutionLabel) resolutionLabel->setBuddy(resolution);
        auto* iterations = makeIntField(optName(kind, "iterations"), d, 1, 1, 10, 68);
        auto* iterationsSlider = makeSlider(optName(kind, "iterationsSlider"), d, 1, 10, 1);
        auto* iterationsRow = new QWidget(d);
        auto* iterationsLayout = new QHBoxLayout(iterationsRow);
        iterationsLayout->setContentsMargins(0, 0, 0, 0);
        iterationsLayout->setSpacing(8);
        iterationsLayout->addWidget(iterations);
        iterationsLayout->addWidget(iterationsSlider, 1);
        QLabel* iterationsLabel = nullptr;
        addRow(grid, d, "Packing Iterations:", iterationsRow, true, &iterationsLabel);
        if (iterationsLabel) iterationsLabel->setBuddy(iterations);
        auto* objectsGroup = new QButtonGroup(d);
        auto* packTogether = makeRadio("Pack Together (non-overlapping)", optName(kind, "packTogether"), d, objectsGroup);
        auto* packSeparate = makeRadio("Pack Separately (overlapping)", optName(kind, "packSeparate"), d, objectsGroup);
        QLabel* objectsLabel = nullptr;
        addRow(grid, d, "Multiple Objects:", packTogether, false, &objectsLabel);
        if (objectsLabel) objectsLabel->setBuddy(packTogether);
        addRow(grid, d, QString(), packSeparate);
        auto* stackSimilar = makeCheck(QString(), optName(kind, "stackSimilar"), d, false);
        addRow(grid, d, "Stack Similar:", stackSimilar);

        grid = d->addSection("Shell Pre-Transform Settings");
        auto* preRotate = new OptionCombo(d);
        preRotate->setObjectName(optName(kind, "preRotateMode"));
        for (auto [label, value] : {std::pair{"Off", 0}, {"Horizontal", 1}, {"Vertical", 2},
                                    {"Align X to V", 3}, {"Align Y to V", 4}, {"Align Z to V", 5}})
            preRotate->addItem(label, value);
        fitOptionCombo(preRotate, 102);
        addRow(grid, d, "Shell Pre-Rotation:", preRotate);
        auto* preScale = new OptionCombo(d);
        preScale->setObjectName(optName(kind, "preScaleMode"));
        for (auto [label, value] : {std::pair{"Off", 0}, {"Preserve 3D Ratios", 1}, {"Preserve UV Ratios", 2}})
            preScale->addItem(label, value);
        fitOptionCombo(preScale, 148);
        addRow(grid, d, "Shell Pre-Scaling:", preScale);

        grid = d->addSection("Shell Transform Settings");
        auto* translate = makeCheck(QString(), optName(kind, "translate"), d, true);
        addRow(grid, d, "Translate Shells:", translate);
        auto* rotate = makeCheck(QString(), optName(kind, "rotate"), d, false);
        addRow(grid, d, "Rotate Shells:", rotate);
        QLabel* stepLabel = nullptr;
        QLabel* minLabel = nullptr;
        QLabel* maxLabel = nullptr;
        auto* rotateStep = makeField(optName(kind, "rotateStep"), d, 90.0, 0.0, 360.0, 68);
        addRow(grid, d, "Rotation Steps:", rotateStep, false, &stepLabel);
        auto* rotateMin = makeField(optName(kind, "rotateMin"), d, 0.0, 0.0, 360.0, 68);
        addRow(grid, d, "Minimum Shell Rotation:", rotateMin, false, &minLabel);
        auto* rotateMax = makeField(optName(kind, "rotateMax"), d, 360.0, 0.0, 360.0, 68);
        addRow(grid, d, "Maximum Shell Rotation:", rotateMax, false, &maxLabel);
        auto* warning = new QLabel("Warning: A small step value will significantly increase packing time.", d);
        warning->setObjectName(optName(kind, "warning"));
        grid->addWidget(warning, grid->rowCount(), 1, Qt::AlignLeft | Qt::AlignVCenter);

        grid = d->addSection("Layout Settings");
        auto* textureMapSize = new OptionCombo(d);
        textureMapSize->setObjectName(optName(kind, "textureMapSize"));
        for (int sz : {32, 64, 128, 256, 512, 1024, 2048, 4096, 8192})
            textureMapSize->addItem(QString::number(sz), sz);
        fitOptionCombo(textureMapSize, 102);
        addRow(grid, d, "Texture Map Size:", textureMapSize);
        auto* paddingGroup = new QButtonGroup(d);
        auto* paddingPixels = makeRadio("Pixels", optName(kind, "paddingPixels"), d, paddingGroup);
        auto* paddingUv = makeRadio("UV", optName(kind, "paddingUv"), d, paddingGroup);
        auto* paddingRow = new QWidget(d);
        auto* paddingLayout = new QHBoxLayout(paddingRow);
        paddingLayout->setContentsMargins(0, 0, 0, 0);
        paddingLayout->setSpacing(26);
        paddingLayout->addWidget(paddingPixels);
        paddingLayout->addWidget(paddingUv);
        paddingLayout->addStretch(1);
        QLabel* paddingLabel = nullptr;
        addRow(grid, d, "Padding Units:", paddingRow, false, &paddingLabel);
        if (paddingLabel) paddingLabel->setBuddy(paddingPixels);
        auto* shellPadding = makeField(optName(kind, "shellPadding"), d, 0.0, 0.0, 100000.0, 68);
        addRow(grid, d, "Shell Padding:", shellPadding);
        auto* tilePadding = makeField(optName(kind, "tilePadding"), d, 0.0, 0.0, 100000.0, 68);
        addRow(grid, d, "Tile Padding:", tilePadding);
        auto* shellDistribution = new OptionCombo(d);
        shellDistribution->setObjectName(optName(kind, "tileAssignMode"));
        shellDistribution->addItem("Distribute", 0);
        shellDistribution->addItem("Shell Centers", 1);
        fitOptionCombo(shellDistribution, 102);
        addRow(grid, d, "Shell Distribution:", shellDistribution);
        auto* tileU = makeIntField(optName(kind, "tileU"), d, 1, 1, 100, 68);
        auto* tileV = makeIntField(optName(kind, "tileV"), d, 1, 1, 100, 68);
        auto* tilesRow = new QWidget(d);
        auto* tilesLayout = new QHBoxLayout(tilesRow);
        tilesLayout->setContentsMargins(0, 0, 0, 0);
        tilesLayout->setSpacing(8);
        tilesLayout->addWidget(tileU);
        auto* vLabel = new QLabel("V:", tilesRow);
        vLabel->setBuddy(tileV);
        tilesLayout->addWidget(vLabel);
        tilesLayout->addWidget(tileV);
        tilesLayout->addStretch(1);
        QLabel* tilesLabel = nullptr;
        addRow(grid, d, "Tiles U:", tilesRow, false, &tilesLabel);
        if (tilesLabel) tilesLabel->setBuddy(tileU);
        auto* packingRegion = new OptionCombo(d);
        packingRegion->setObjectName(optName(kind, "packingRegion"));
        for (int i = 0; i < layout_regions().size(); ++i)
            packingRegion->addItem(layout_regions()[i].label, i);
        packingRegion->addItem("Custom", int(layout_regions().size()));
        fitOptionCombo(packingRegion, 102);
        addRow(grid, d, "Packing Region:", packingRegion);
        auto* uMin = makeField(optName(kind, "uMin"), d, 0.0, -1000.0, 1000.0, 68);
        auto* uMax = makeField(optName(kind, "uMax"), d, 1.0, -1000.0, 1000.0, 68);
        auto* vMin = makeField(optName(kind, "vMin"), d, 0.0, -1000.0, 1000.0, 68);
        auto* vMax = makeField(optName(kind, "vMax"), d, 1.0, -1000.0, 1000.0, 68);
        auto makePairRow = [d](QDoubleSpinBox* a, QDoubleSpinBox* b) {
            auto* row = new QWidget(d);
            auto* h = new QHBoxLayout(row);
            h->setContentsMargins(0, 0, 0, 0);
            h->setSpacing(8);
            h->addWidget(a);
            h->addWidget(b);
            h->addStretch(1);
            return row;
        };
        QLabel* uLabel = nullptr;
        QLabel* vLabel2 = nullptr;
        addRow(grid, d, "U:", makePairRow(uMin, uMax), false, &uLabel);
        addRow(grid, d, "V:", makePairRow(vMin, vMax), false, &vLabel2);
        if (uLabel) uLabel->setBuddy(uMin);
        if (vLabel2) vLabel2->setBuddy(vMin);
        auto* scaleMode = new OptionCombo(d);
        scaleMode->setObjectName(optName(kind, "scaleMode"));
        scaleMode->addItem("Off", 0);
        scaleMode->addItem("Uniform", 1);
        scaleMode->addItem("Non-Uniform", 2);
        fitOptionCombo(scaleMode, 102);
        addRow(grid, d, "Scale Mode:", scaleMode);

        QObject::connect(resolution, QOverload<int>::of(&QSpinBox::valueChanged), d, [resolutionSlider](int v) {
            if (resolutionSlider->value() != v) resolutionSlider->setValue(v);
        });
        QObject::connect(resolutionSlider, &QSlider::valueChanged, d, [resolution](int v) {
            if (resolution->value() != v) resolution->setValue(v);
        });
        QObject::connect(iterations, QOverload<int>::of(&QSpinBox::valueChanged), d, [iterationsSlider](int v) {
            if (iterationsSlider->value() != v) iterationsSlider->setValue(v);
        });
        QObject::connect(iterationsSlider, &QSlider::valueChanged, d, [iterations](int v) {
            if (iterations->value() != v) iterations->setValue(v);
        });

        auto syncRotate = [=] {
            const bool on = rotate->isChecked();
            for (QWidget* w : {static_cast<QWidget*>(rotateStep), static_cast<QWidget*>(rotateMin),
                               static_cast<QWidget*>(rotateMax), static_cast<QWidget*>(stepLabel),
                               static_cast<QWidget*>(minLabel), static_cast<QWidget*>(maxLabel)})
                if (w) w->setEnabled(on);
        };
        QObject::connect(rotate, &QCheckBox::toggled, d, [syncRotate](bool) { syncRotate(); });

        auto syncRegion = [=] {
            const int idx = packingRegion->currentData().toInt();
            const bool custom = idx >= layout_regions().size();
            for (QWidget* w : {static_cast<QWidget*>(uMin), static_cast<QWidget*>(uMax),
                               static_cast<QWidget*>(vMin), static_cast<QWidget*>(vMax),
                               static_cast<QWidget*>(uLabel), static_cast<QWidget*>(vLabel2)})
                if (w) w->setEnabled(custom);
            if (!custom) {
                const LayoutRegion& r = layout_regions().at(idx);
                uMin->setValue(r.u0);
                uMax->setValue(r.u1);
                vMin->setValue(r.v0);
                vMax->setValue(r.v1);
            }
        };
        QObject::connect(packingRegion, QOverload<int>::of(&QComboBox::currentIndexChanged), d,
                         [syncRegion](int) { syncRegion(); });

        auto setCombo = [](OptionCombo* combo, int value, int fallback) {
            int i = combo->findData(value);
            if (i < 0) i = combo->findData(fallback);
            if (i >= 0) combo->setCurrentIndex(i);
        };

        auto defaults = [=] {
            methodUnfold->setChecked(true);
            fixNonManifold->setChecked(false);
            resolution->setValue(256);
            resolutionSlider->setValue(256);
            iterations->setValue(1);
            iterationsSlider->setValue(1);
            packTogether->setChecked(true);
            stackSimilar->setChecked(false);
            setCombo(preRotate, 0, 0);
            setCombo(preScale, 1, 1);
            translate->setChecked(true);
            rotate->setChecked(false);
            rotateStep->setValue(90.0);
            rotateMin->setValue(0.0);
            rotateMax->setValue(360.0);
            setCombo(textureMapSize, 1024, 1024);
            paddingPixels->setChecked(true);
            shellPadding->setValue(0.0);
            tilePadding->setValue(0.0);
            setCombo(shellDistribution, 0, 0);
            tileU->setValue(1);
            tileV->setValue(1);
            setCombo(packingRegion, 0, 0);
            uMin->setValue(0.0);
            uMax->setValue(1.0);
            vMin->setValue(0.0);
            vMax->setValue(1.0);
            setCombo(scaleMode, 1, 1);
            syncRotate();
            syncRegion();
        };
        auto load = [=](bool saved) {
            if (!saved) {
                defaults();
                return;
            }
            QSettings s;
            s.beginGroup("options/u3dLayout");
            const QString method = setting_string(s, "method", "unfold3D");
            (method.compare("legacy", Qt::CaseInsensitive) == 0 ? methodLegacy : methodUnfold)->setChecked(true);
            fixNonManifold->setChecked(setting_bool(s, "fixNonManifold", false));
            resolution->setValue(std::clamp(setting_int(s, "resolution", 256), 32, 8192));
            resolutionSlider->setValue(resolution->value());
            iterations->setValue(std::clamp(setting_int(s, "mutations", 1), 1, 10));
            iterationsSlider->setValue(iterations->value());
            (setting_bool(s, "multiObject", false) ? packSeparate : packTogether)->setChecked(true);
            stackSimilar->setChecked(setting_bool(s, "stackSimilar", false));
            setCombo(preRotate, std::clamp(setting_int(s, "preRotateMode", 0), 0, 5), 0);
            setCombo(preScale, std::clamp(setting_int(s, "preScaleMode", 1), 0, 2), 1);
            translate->setChecked(setting_bool(s, "translate", true));
            rotate->setChecked(setting_bool(s, "rotateShells", false));
            rotateStep->setValue(std::clamp(setting_double(s, "rotateStep", 90.0), 0.0, 360.0));
            rotateMin->setValue(std::clamp(setting_double(s, "rotateMin", 0.0), 0.0, 360.0));
            rotateMax->setValue(std::clamp(setting_double(s, "rotateMax", 360.0), 0.0, 360.0));
            setCombo(textureMapSize, std::clamp(setting_int(s, "textureMapSize", 1024), 32, 8192), 1024);
            (setting_int(s, "paddingUnits", 0) == 1 ? paddingUv : paddingPixels)->setChecked(true);
            shellPadding->setValue(std::clamp(setting_double(s, "shellPadding", 0.0), 0.0, 100000.0));
            tilePadding->setValue(std::clamp(setting_double(s, "tilePadding", 0.0), 0.0, 100000.0));
            setCombo(shellDistribution, std::clamp(setting_int(s, "tileAssignMode", 0), 0, 1), 0);
            tileU->setValue(std::clamp(setting_int(s, "tileU", 1), 1, 100));
            tileV->setValue(std::clamp(setting_int(s, "tileV", 1), 1, 100));
            const int region_count = layout_regions().size();
            const int region = std::clamp(setting_int(s, "packingRegion", 0), 0, region_count);
            setCombo(packingRegion, region, 0);
            uMin->setValue(setting_double(s, "uMin", 0.0));
            uMax->setValue(setting_double(s, "uMax", 1.0));
            vMin->setValue(setting_double(s, "vMin", 0.0));
            vMax->setValue(setting_double(s, "vMax", 1.0));
            setCombo(scaleMode, std::clamp(setting_int(s, "layoutScaleMode", 1), 0, 2), 1);
            s.endGroup();
            syncRotate();
            syncRegion();
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("options/u3dLayout");
            s.setValue("method", methodLegacy->isChecked() ? "legacy" : "unfold3D");
            s.setValue("fixNonManifold", fixNonManifold->isChecked());
            s.setValue("resolution", resolution->value());
            s.setValue("mutations", iterations->value());
            s.setValue("multiObject", packSeparate->isChecked());
            s.setValue("stackSimilar", stackSimilar->isChecked());
            s.setValue("preRotateMode", preRotate->currentData().toInt());
            s.setValue("preScaleMode", preScale->currentData().toInt());
            s.setValue("translate", translate->isChecked());
            s.setValue("rotateShells", rotate->isChecked());
            s.setValue("rotateStep", rotateStep->value());
            s.setValue("rotateMin", rotateMin->value());
            s.setValue("rotateMax", rotateMax->value());
            s.setValue("textureMapSize", textureMapSize->currentData().toInt());
            s.setValue("paddingUnits", paddingUv->isChecked() ? 1 : 0);
            s.setValue("shellPadding", shellPadding->value());
            s.setValue("tilePadding", tilePadding->value());
            s.setValue("tileAssignMode", shellDistribution->currentData().toInt());
            s.setValue("tileU", tileU->value());
            s.setValue("tileV", tileV->value());
            s.setValue("packingRegion", packingRegion->currentData().toInt());
            s.setValue("uMin", uMin->value());
            s.setValue("uMax", uMax->value());
            s.setValue("vMin", vMin->value());
            s.setValue("vMax", vMax->value());
            s.setValue("layoutScaleMode", scaleMode->currentData().toInt());
            s.endGroup();
        };
        auto validate = [=]() -> bool {
            if (rotate->isChecked() && rotateStep->value() <= 0.0) {
                QMessageBox::warning(d, "Layout UVs Options", "Rotation Steps must be greater than 0.");
                return false;
            }
            if (rotate->isChecked() && rotateMin->value() > rotateMax->value()) {
                QMessageBox::warning(d, "Layout UVs Options", "Minimum Shell Rotation must not exceed Maximum Shell Rotation.");
                return false;
            }
            if (packingRegion->currentData().toInt() >= layout_regions().size()
                && (uMin->value() >= uMax->value() || vMin->value() >= vMax->value())) {
                QMessageBox::warning(d, "Layout UVs Options", "Custom packing region ranges need a minimum below the maximum.");
                return false;
            }
            return true;
        };
        auto apply = [=] {
            if (!validate()) return;
            save();
            d->run("u3dLayout", uv_layout_saved_call());
        };
        load(true);
        d->finish("Layout UVs", save, [=] {
            QSettings().remove("options/u3dLayout");
            defaults();
        }, apply);
        d->resize(567, 879);
    } else if (kind == "autoseam") {
        d->setWindowTitle("Auto Seam Options");
        QGridLayout* grid = d->addSection("Settings");
        auto* fixNonManifold = makeCheck("Fix non-manifold geometry", optName(kind, "fixNonManifold"), d, false);
        addRow(grid, d, QString(), fixNonManifold);

        grid = d->addSection("Auto Seams Settings");
        auto* seamGroup = new QButtonGroup(d);
        auto* seamsCut = makeRadio("Cut", optName(kind, "seamsCut"), d, seamGroup);
        auto* seamsSelect = makeRadio("Select", optName(kind, "seamsSelect"), d, seamGroup);
        auto* seamRow = new QWidget(d);
        auto* seamLayout = new QHBoxLayout(seamRow);
        seamLayout->setContentsMargins(0, 0, 0, 0);
        seamLayout->setSpacing(26);
        seamLayout->addWidget(seamsCut);
        seamLayout->addWidget(seamsSelect);
        seamLayout->addStretch(1);
        addRow(grid, d, "Seams:", seamRow);
        auto* methodGroup = new QButtonGroup(d);
        auto* methodAuto = makeRadio("Automatic", optName(kind, "methodAutomatic"), d, methodGroup);
        auto* methodHard = makeRadio("Cut along hard edges", optName(kind, "methodHardEdges"), d, methodGroup);
        auto* methodRow = new QWidget(d);
        auto* methodLayout = new QHBoxLayout(methodRow);
        methodLayout->setContentsMargins(0, 0, 0, 0);
        methodLayout->setSpacing(26);
        methodLayout->addWidget(methodAuto);
        methodLayout->addWidget(methodHard);
        methodLayout->addStretch(1);
        addRow(grid, d, "Method:", methodRow);
        auto* tolerance = makeField(optName(kind, "splitShells"), d, 0.0, 0.0, 1.0, 62);
        auto* toleranceSlider = makeSlider(optName(kind, "splitShellsSlider"), d, 0, 10000, 0);
        auto* toleranceRow = new QWidget(d);
        auto* toleranceLayout = new QHBoxLayout(toleranceRow);
        toleranceLayout->setContentsMargins(0, 0, 0, 0);
        toleranceLayout->setSpacing(8);
        toleranceLayout->addWidget(tolerance);
        toleranceLayout->addWidget(toleranceSlider, 1);
        addRow(grid, d, "Shell Splitting Tolerance:", toleranceRow, true);
        auto* connectHoles = makeCheck(QString(), optName(kind, "connectHoles"), d, true);
        addRow(grid, d, "Connect Holes:", connectHoles);

        auto defaults = [=] {
            fixNonManifold->setChecked(false);
            seamsCut->setChecked(true);
            methodAuto->setChecked(true);
            tolerance->setValue(0.0);
            toleranceSlider->setValue(0);
            connectHoles->setChecked(true);
        };
        auto load = [=](bool saved) {
            if (!saved) { defaults(); return; }
            QSettings s;
            s.beginGroup("uvMappingOptions/autoseam");
            fixNonManifold->setChecked(s.value("fixNonManifold", false).toBool());
            (s.value("seams", 0).toInt() == 1 ? seamsSelect : seamsCut)->setChecked(true);
            (s.value("method", 0).toInt() == 1 ? methodHard : methodAuto)->setChecked(true);
            const double tol = s.value("splitShells", 0.0).toDouble();
            tolerance->setValue(tol);
            toleranceSlider->setValue(qRound(tol * 10000.0));
            connectHoles->setChecked(s.value("connectHoles", true).toBool());
        };
        auto save = [=] {
            QSettings s;
            s.beginGroup("uvMappingOptions/autoseam");
            s.setValue("fixNonManifold", fixNonManifold->isChecked());
            s.setValue("seams", seamsSelect->isChecked() ? 1 : 0);
            s.setValue("method", methodHard->isChecked() ? 1 : 0);
            s.setValue("splitShells", tolerance->value());
            s.setValue("connectHoles", connectHoles->isChecked());
        };
        auto apply = [=] {
            QJsonObject call;
            call["fixNonManifold"] = fixNonManifold->isChecked();
            call["seams"] = seamsSelect->isChecked() ? "select" : "cut";
            call["method"] = methodHard->isChecked() ? "hardEdges" : "automatic";
            call["splitShells"] = tolerance->value();
            call["connectHoles"] = connectHoles->isChecked();
            call["cutPipes"] = connectHoles->isChecked() ? 1 : 0;
            save();
            d->run("u3dAutoSeam", call);
        };
        QObject::connect(toleranceSlider, &QSlider::valueChanged, d, [=](int v) {
            const double val = v / 10000.0;
            if (qAbs(tolerance->value() - val) > 0.00005) tolerance->setValue(val);
        });
        QObject::connect(tolerance, QOverload<double>::of(&QDoubleSpinBox::valueChanged), d, [=](double v) {
            const int iv = qRound(v * 10000.0);
            if (toleranceSlider->value() != iv) toleranceSlider->setValue(iv);
        });

        load(true);
        d->finish("Auto Seams", save, [=] {
            QSettings().remove("uvMappingOptions/autoseam");
            load(false);
        }, apply);
        d->resize(547, 346);
    } else {
        delete d;
        return false;
    }

    if (!at.isNull()) d->move(at);
    d->show();
    d->raise();
    d->activateWindow();
    return true;
}

bool open_uv_layout_options(QWidget* parent, const QPoint& at,
                            std::function<void(const QString&, const QJsonObject&)> runner) {
    return open_uv_mapping_options(parent, "layout", at, std::move(runner));
}

bool uv_open_mapping_options_for_command(QWidget* parent, const QString& command, const QString& title,
                                         const QJsonObject& fixed, const QPoint& at) {
    QString kind;
    if (command == "polyAutoProjection") {
        kind = "auto";
    } else if (command == "polyContourProjection") {
        kind = "contour";
    } else if (command == "u3dAutoSeam") {
        kind = "autoseam";
    } else if (command == "polyPlanarProjection") {
        kind = "planar";
    } else if (command == "polyCylindricalProjection") {
        kind = "cylindrical";
    } else if (command == "polySphericalProjection") {
        kind = "spherical";
    } else if (command == "texNormalProjection") {
        kind = "normal";
    } else if (command == "polyProjection") {
        const QString type = fixed.value("type").toString().toLower();
        const QString dir = fixed.value("mapDirection").toString().toLower();
        const QString lowerTitle = title.toLower();
        if (type == "cylindrical") kind = "cylindrical";
        else if (type == "spherical") kind = "spherical";
        else if (dir == "n" || lowerTitle.contains("normal")) kind = "normal";
        else if (dir == "c" || lowerTitle.contains("camera")) kind = "camera";
        else kind = "planar";
    }
    if (kind.isEmpty()) return false;
    return open_uv_mapping_options(parent, kind, at);
}

bool uv_open_mapping_options_for_name(QWidget* parent, const QString& name, const QPoint& at) {
    QString base = name;
    if (base.endsWith("Options")) base.chop(7);
    const UvMappingDef* d = uv_mapping_def(base);
    return d ? open_uv_mapping_options(parent, d->kind, at) : false;
}

} // namespace az
