// Tool Settings pages for the brushes that work on the selected surface (Sculpt Geometry, 3D Paint, Paint Hair Follicles) and
// for the Curve and Surface Editing tools: rows, each a flag of the command that holds the tool's settings.
#include "brushsettings.h"
#include "host.h"

#include <QCheckBox>
#include <QColorDialog>
#include <QComboBox>
#include <QDoubleSpinBox>
#include <QFormLayout>
#include <QHBoxLayout>
#include <QLabel>
#include <QLineEdit>
#include <QPushButton>
#include <QSlider>
#include <QVBoxLayout>
#include <cmath>
#include <memory>

namespace az {
namespace {

// The rows of one page: what sends a flag and what reads each back.
struct Page {
    QString command, context;
    QWidget* w = nullptr;
    QFormLayout* form = nullptr;
    bool loading = false;
    std::vector<std::function<void()>> readers;

    void send(const QString& flag, const QJsonValue& v) {
        if (loading) return;
        QJsonObject c{{"edit", true}, {flag, v}};
        if (!context.isEmpty()) c["args"] = QJsonArray{context};
        exec_quiet(command, c);
        Host::get()->poke();
    }
    QJsonValue read(const QString& flag) const {
        QJsonObject c{{"query", true}, {"queried", QJsonArray{flag}}};
        if (!context.isEmpty()) c["args"] = QJsonArray{context};
        return ask(command, c);
    }
};
using PagePtr = std::shared_ptr<Page>;

PagePtr page(QWidget* parent, const QString& command, const QString& context) {
    auto p = std::make_shared<Page>();
    p->command = command;
    p->context = context;
    p->w = new QWidget(parent);
    p->form = new QFormLayout(p->w);
    p->form->setContentsMargins(0, 0, 0, 0);
    return p;
}

void section(const PagePtr& p, const QString& title) {
    auto* l = new QLabel("<b>" + title + "</b>", p->w);
    p->form->addRow(l);
}

QComboBox* choice(const PagePtr& p, const QString& label, const QString& flag, const QList<QPair<QString, QString>>& items) {
    auto* c = new QComboBox(p->w);
    for (const auto& [text, value] : items) c->addItem(text, value);
    QObject::connect(c, &QComboBox::activated, p->w, [p, c, flag](int) { p->send(flag, c->currentData().toString()); });
    p->readers.push_back([p, c, flag] {
        const int i = c->findData(p->read(flag).toString(), Qt::UserRole, Qt::MatchFixedString);
        if (i >= 0) c->setCurrentIndex(i);
    });
    p->form->addRow(label, c);
    return c;
}

// A number with a slider beside it; the field takes numbers past the slider's end.
void number(const PagePtr& p, const QString& label, const QString& flag, double lo, double hi, double most, int decimals) {
    auto* row = new QWidget(p->w);
    auto* h = new QHBoxLayout(row);
    h->setContentsMargins(0, 0, 0, 0);
    auto* spin = new QDoubleSpinBox(row);
    spin->setDecimals(decimals);
    spin->setRange(lo, most);
    spin->setSingleStep(decimals ? (hi - lo) / 100 : 1);
    spin->setFixedWidth(84);
    auto* slider = new QSlider(Qt::Horizontal, row);
    slider->setRange(0, 1000);
    h->addWidget(spin);
    h->addWidget(slider, 1);
    auto place = [=] {
        const QSignalBlocker b(slider);
        slider->setValue(int((spin->value() - lo) / (hi - lo) * 1000));
    };
    QObject::connect(slider, &QSlider::valueChanged, p->w, [=](int v) { spin->setValue(lo + (hi - lo) * v / 1000.0); });
    QObject::connect(spin, &QDoubleSpinBox::valueChanged, p->w, [=](double x) {
        if (!slider->isSliderDown()) place();
        p->send(flag, decimals ? QJsonValue(x) : QJsonValue(int(std::lround(x))));
    });
    p->readers.push_back([=] {
        if (spin->hasFocus() || slider->isSliderDown()) return;
        spin->setValue(p->read(flag).toDouble());
        place();
    });
    p->form->addRow(label, row);
}

void check(const PagePtr& p, const QString& label, const QString& flag) {
    auto* c = new QCheckBox(label, p->w);
    QObject::connect(c, &QCheckBox::toggled, p->w, [p, flag](bool on) { p->send(flag, on); });
    p->readers.push_back([p, c, flag] {
        const QJsonValue v = p->read(flag);
        c->setChecked(v.isDouble() ? v.toDouble() != 0 : v.toBool());
    });
    p->form->addRow("", c);
}

// Colours go to the command as the linear values shading works in; the button shows them as the screen does.
void color(const PagePtr& p, const QString& label, const QString& flag) {
    auto* b = new QPushButton(p->w);
    b->setFixedSize(84, 22);
    auto to_screen = [](double x) { return x <= 0.0031308 ? x * 12.92 : 1.055 * std::pow(x, 1 / 2.4) - 0.055; };
    auto to_linear = [](double x) { return x <= 0.04045 ? x / 12.92 : std::pow((x + 0.055) / 1.055, 2.4); };
    auto shown = std::make_shared<QColor>(Qt::white);
    auto show = [b, shown] { b->setStyleSheet(QString("background:%1; border:1px solid #222;").arg(shown->name())); };
    QObject::connect(b, &QPushButton::clicked, p->w, [=] {
        const QColor c = QColorDialog::getColor(*shown, b->window(), "Color");
        if (!c.isValid()) return;
        *shown = c;
        show();
        p->send(flag, QJsonArray{to_linear(c.redF()), to_linear(c.greenF()), to_linear(c.blueF())});
    });
    p->readers.push_back([=] {
        const QJsonArray v = p->read(flag).toArray();
        if (v.size() != 3) return;
        auto ch = [&](int i) { return float(std::clamp(to_screen(v[i].toDouble()), 0.0, 1.0)); };
        *shown = QColor::fromRgbF(ch(0), ch(1), ch(2));
        show();
    });
    p->form->addRow(label, b);
}

void buttons(const PagePtr& p, const QList<QPair<QString, std::function<void()>>>& each) {
    auto* row = new QWidget(p->w);
    auto* h = new QHBoxLayout(row);
    h->setContentsMargins(0, 0, 0, 0);
    for (const auto& [text, run] : each) {
        auto* b = new QPushButton(text, row);
        QObject::connect(b, &QPushButton::clicked, p->w, [p, run] {
            run();
            Host::get()->poke();
        });
        h->addWidget(b);
    }
    p->form->addRow(row);
}

// Something the context does: echoed, as it changes the scene.
std::function<void()> action(const PagePtr& p, const QString& flag) {
    return [p, flag] { exec(p->command, QJsonObject{{"args", QJsonArray{p->context}}, {"edit", true}, {flag, true}}); };
}

void note(const PagePtr& p, const QString& text) {
    auto* l = new QLabel(text, p->w);
    l->setWordWrap(true);
    p->form->addRow(l);
}

const QList<QPair<QString, QString>> kProfiles{{"Gaussian", "gaussian"}, {"Soft", "poly"}, {"Solid", "solid"}, {"Square", "square"}};
const QList<QPair<QString, QString>> kAxes{{"X", "x"}, {"Y", "y"}, {"Z", "z"}};

PagePtr putty(QWidget* parent) {
    auto p = page(parent, "artPuttyCtx", "artPuttyContext");
    section(p, "Brush");
    number(p, "Radius:", "radius", 0.001, 10, 1e6, 4);
    number(p, "Opacity:", "opacity", 0, 1, 1, 4);
    choice(p, "Profile:", "stampProfile", kProfiles);
    section(p, "Sculpt Parameters");
    choice(p, "Operation:", "mouldtypemouse", {{"Push", "push"}, {"Pull", "pull"}, {"Smooth", "smooth"}, {"Relax", "relax"}, {"Pinch", "pinch"}, {"Slide", "slide"}, {"Erase", "erase"}});
    check(p, "Auto Smooth", "autosmooth");
    number(p, "Smooth Strength:", "smoothiters", 1, 10, 100, 0);
    number(p, "Strength:", "brushStrength", 1, 100, 100, 1);
    choice(p, "Ref. Vector:", "refvector",
           {{"Normal", "normal"}, {"First Normal", "firstnormal"}, {"View", "view"}, {"X Axis", "xaxis"}, {"Y Axis", "yaxis"}, {"Z Axis", "zaxis"}, {"U", "uisoparm"}, {"V", "visoparm"}, {"UV Vector", "uvvector"}});
    check(p, "Invert Ref. Vector", "invertrefvector");
    number(p, "Max. Displacement:", "maxdisp", 0, 5, 1e6, 4);
    section(p, "Surface");
    check(p, "Reference Srf.: Update on stroke", "refsurface");
    check(p, "Erase Srf.: Update on stroke", "erasesrfupd");
    buttons(p, {{"Flood", action(p, "clear")}, {"Update Reference", action(p, "updaterefsrf")}, {"Update Erase", action(p, "updateerasesrf")}});
    section(p, "Stroke");
    check(p, "Reflection", "reflection");
    choice(p, "Reflection axis:", "reflectionaxis", kAxes);
    note(p, "B drag: radius. Ctrl: push for pull and back. Shift: smooth.");
    return p;
}

PagePtr paint3d(QWidget* parent) {
    auto p = page(parent, "art3dPaintCtx", "art3dPaintContext");
    section(p, "Brush");
    number(p, "Radius:", "radius", 0.001, 10, 1e6, 4);
    choice(p, "Profile:", "stampProfile", kProfiles);
    section(p, "Color");
    color(p, "Color:", "rgbcolor");
    number(p, "Opacity:", "opacity", 0, 1, 1, 4);
    section(p, "Flood");
    color(p, "Color:", "rgbflood");
    number(p, "Opacity:", "floodOpacity", 0, 1, 1, 4);
    buttons(p, {{"Flood Paint", action(p, "clear")}});
    section(p, "Paint Operations");
    choice(p, "Artisan:", "paintoperationtype", {{"Paint", "Paint"}, {"Erase", "Erase"}, {"Clone", "Clone"}, {"Smear", "Smear"}, {"Blur", "Blur"}});
    choice(p, "Blend mode:", "alphablendmode", {{"Constant", "constant"}, {"Lighten", "lighten"}, {"Darken", "darken"}, {"Multiply", "multiply"}, {"Screen", "screen"}});
    check(p, "Accumulate opacity on stroke", "accopacity");
    buttons(p, {{"Set Clone Source", action(p, "selectclonesource")}, {"Set Erase Image", action(p, "updateEraseTex")}});
    section(p, "File Textures");
    choice(p, "Attribute to paint:", "painttxtattr",
           {{"Color", "color"}, {"Transparency", "transparency"}, {"Incandescence", "incandescence"}, {"Bump Map", "bumpMap"}, {"Specular Color", "specularColor"}, {"Diffuse", "diffuse"}, {"Ambient", "ambient"}, {"Roughness", "roughness"}, {"Reflected Color", "reflectedColor"}});
    number(p, "Size X:", "filetxtsizex", 16, 4096, 8192, 0);
    number(p, "Size Y:", "filetxtsizey", 16, 4096, 8192, 0);
    check(p, "Keep aspect ratio", "keepaspectratio");
    choice(p, "Image format:", "fileformat", {{"PNG (png)", "png"}, {"Tiff (tif)", "tif"}, {"Targa (tga)", "tga"}, {"JPEG (jpg)", "jpg"}, {"Windows Bitmap (bmp)", "bmp"}});
    buttons(p, {{"Assign/Edit Textures", action(p, "assigntxt")}});
    check(p, "Extend seam color", "extendFillColor");
    check(p, "Save texture on stroke", "saveonstroke");
    buttons(p, {{"Save Textures", action(p, "savetexture")}, {"Reload File Textures", action(p, "reloadtexfile")}});
    section(p, "Stroke");
    check(p, "Reflection", "reflection");
    choice(p, "Reflection axis:", "reflectionaxis", kAxes);
    note(p, "Press 6 to see textures in the view. B drag: radius. Ctrl: erase. Shift: blur.");
    return p;
}

PagePtr follicles(QWidget* parent) {
    auto p = page(parent, "hairFolliclePaint", "");
    number(p, "Radius:", "radius", 0.001, 10, 1e6, 4);
    choice(p, "Paint Mode:", "mode",
           {{"Create Active Follicles", "active"}, {"Create Passive Follicles", "passive"}, {"Create Static Follicles", "static"}, {"Delete Follicles", "delete"}, {"Edit Follicle Attributes", "edit"}, {"Trim Hairs", "trim"}, {"Extend Hairs", "extend"}});
    choice(p, "Follicle Attribute:", "attribute", {{"Inclination", "inclination"}, {"Polar", "polar"}, {"Simulation Method", "simulationMethod"}, {"Point Lock", "pointLock"}});
    number(p, "Value:", "value", 0, 1, 10, 4);
    number(p, "Follicle Density U:", "uDensity", 1, 100, 1000, 0);
    number(p, "Follicle Density V:", "vDensity", 1, 100, 1000, 0);
    number(p, "Points/Hair:", "pointsPerHair", 2, 40, 200, 0);
    number(p, "Hair Length:", "length", 0.1, 10, 1e6, 4);
    auto* on = new QLineEdit(p->w);
    on->setPlaceholderText("The surface's, or a new one");
    QObject::connect(on, &QLineEdit::editingFinished, p->w, [p, on] { p->send("hairSystem", on->text()); });
    p->readers.push_back([p, on] {
        if (!on->hasFocus()) on->setText(p->read("hairSystem").toString());
    });
    p->form->addRow("Hair System:", on);
    note(p, "Select a NURBS surface or a mesh with UVs, then drag over it. B drag: radius.");
    return p;
}

PagePtr curve_edit(QWidget* parent, bool surface) {
    auto p = page(parent, "curveEditorCtx", surface ? "surfaceEditorContext" : "curveEditorContext");
    number(p, "Tangent Manipulator Size:", "relativeTangentSize", 0.1, 10, 1000, 4);
    note(p, surface ? "Click a point on a surface. Drag the middle to move it, the ends of its tangents to turn and stretch them, the slide handle to pick another point."
                    : "Click a point on a curve. Drag the middle to move it, the ends of its tangent to turn and stretch it, the slide handle to pick another point.");
    return p;
}

} // namespace

QWidget* brush_page(const QString& tool, QWidget* parent, std::function<void()>* refresh) {
    PagePtr p = tool == "putty" ? putty(parent) : tool == "paint3d" ? paint3d(parent) : tool == "follicles" ? follicles(parent) : curve_edit(parent, tool == "surfaceEdit");
    *refresh = [w = std::weak_ptr<Page>(p)] {
        const PagePtr p = w.lock();
        if (!p) return;
        p->loading = true;
        for (const auto& r : p->readers) r();
        p->loading = false;
    };
    // The page lives as long as its widget: the readers hold it, so they go with the widget.
    QObject::connect(p->w, &QObject::destroyed, [p] { p->readers.clear(); });
    return p->w;
}

QString brush_title(const QString& tool) {
    static const QHash<QString, QString> t{{"putty", "Sculpt Geometry Tool"}, {"paint3d", "3D Paint Tool"}, {"follicles", "Paint Hair Follicles"}, {"curveEdit", "Curve Editing Tool"}, {"surfaceEdit", "Surface Editing Tool"}};
    return t.value(tool);
}

} // namespace az
